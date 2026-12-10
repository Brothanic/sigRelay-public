//! The window map pair in service (catalog design 3.6): Tm's UPDATE of one slot row on the authority, a move's T1
//! (C5a), the guarded TRUNCATE (Rule V, 3.2) and the map-pair rebuild block Q1-Q3 with the round's new assignments
//! (3.3).
//! Every pair transaction first takes `SHARE ROW EXCLUSIVE` on both pairs in fixed order (`PAIR_LOCK`).
use super::*;
use crate::round::canon as rules;

const PAIR_LOCK: &str = crate::sql::reg::PAIR_LOCK;

fn table(b: bool) -> &'static str {
    if b {
        "relay_maint.map_b"
    } else {
        "relay_maint.map_a"
    }
}

/// Td may clear a slot only while its durable role and identity still match the plan. The header of the
/// other table must be older, including while a stale pair awaits Q3. The pair locks cover the check and Td.
pub(super) fn check_release(
    tx: &mut Transaction<'_>,
    a: Authority,
    slot: u32,
    state: SlotState,
) -> Result<i16, Error> {
    tx.run(PAIR_LOCK).map_err(rejected)?;
    let text = if a.b {
        crate::sql::reg::MAP_SLOT_B
    } else {
        crate::sql::reg::MAP_SLOT_A
    };
    let id = i32::try_from(slot).map_err(rejected)?;
    let row = tx.row(text, &[&a.gen, &id]).map_err(rejected)?;
    let expected: (i16, i64, i16, i64) = match state {
        SlotState::Free(q) => (0, i64::try_from(q).map_err(rejected)?, 0, 0),
        SlotState::Active((cls, w)) => (1, 0, i16::try_from(cls).map_err(rejected)?, w),
        SlotState::Retiring((cls, w)) => (2, 0, i16::try_from(cls).map_err(rejected)?, w),
    };
    let durable: (i16, i64, i16, i64) = (row.get(0), row.get(1), row.get(2), row.get(3));
    if durable != expected {
        return Err(Error::Rejected);
    }
    Ok(expected.0)
}

/// Tm: `s → FREE(q)` on the authoritative table, exactly one row, under the pair locks.
pub(super) fn release(
    c: &mut Client,
    a: Authority,
    slot: u32,
    q: u64,
    state: i16,
) -> Result<(), Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(PAIR_LOCK).map_err(rejected)?;
    let text = if a.b {
        crate::sql::reg::MAP_FREE_B
    } else {
        crate::sql::reg::MAP_FREE_A
    };
    let id = i32::try_from(slot).map_err(rejected)?;
    let q = i64::try_from(q).map_err(rejected)?;
    if tx
        .exec(text, &[&a.gen, &id, &q, &state])
        .map_err(rejected)?
        != 1
    {
        return Err(Error::Rejected);
    }
    tx.commit().map_err(rejected)
}

/// The guarded TRUNCATE of one map table (Rule V, `guarded::truncate`).
fn guarded_truncate(c: &mut Client, b: bool) -> Result<(), Error> {
    super::guarded::truncate(c, table(b), |_| Ok(()))
}

/// R2 (design 3.6 step 3; C6): a stale map table left by a crash after Q2 is finished by Q3 alone, the guarded
/// TRUNCATE of the non-authoritative table (one forced XID). Authority is unchanged.
pub(crate) fn complete_stale(c: &mut Client, a: Authority) -> Result<(), Error> {
    guarded_truncate(c, !a.b)
}

/// A move's T1 (design 3.3), one transaction under the pair locks: the FREE head `to` is exactly empty (heap 0 bytes,
/// index 8192) under its own ACCESS EXCLUSIVE lock; the old slot `from` is read under SHARE; every visible row of
/// `from` is copied into `to` with the row-count check (dead rows are not copied, design 3.12); and on the
/// authoritative map `to → ACTIVE(key)`, `from → RETIRING(key)`, exactly two rows.
pub(crate) fn move_window(
    c: &mut Client,
    a: Authority,
    key: Key,
    from: u32,
    to: u32,
    commit_started: &mut bool,
) -> Result<u64, Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(PAIR_LOCK).map_err(rejected)?;
    tx.run(sql::slot_lock(to)).map_err(rejected)?;
    let head = observe(&mut tx, &[to])?
        .remove(&to)
        .ok_or(Error::Rejected)?;
    if head.heap_bytes != 0 || head.index_bytes != rules::EMPTY_INDEX_BYTES {
        return Err(Error::Rejected);
    }
    tx.run(sql::slot_share_lock(from)).map_err(rejected)?;
    let copied = tx.exec(sql::slot_copy(to, from), &[]).map_err(rejected)?;
    let counts = tx.row(sql::slot_counts(to, from), &[]).map_err(rejected)?;
    let (n_to, n_from): (i64, i64) = (counts.get(0), counts.get(1));
    if i64::try_from(copied).ok() != Some(n_from) || n_to != n_from {
        return Err(Error::Rejected);
    }
    let text = if a.b {
        crate::sql::reg::MAP_MOVE_B
    } else {
        crate::sql::reg::MAP_MOVE_A
    };
    let (class, w) = key;
    let class = i16::try_from(class).map_err(rejected)?;
    let ids = (
        i32::try_from(to).map_err(rejected)?,
        i32::try_from(from).map_err(rejected)?,
    );
    if tx
        .exec(text, &[&a.gen, &ids.0, &ids.1, &class, &w])
        .map_err(rejected)?
        != 2
    {
        return Err(Error::Rejected);
    }
    let bytes = phi(&mut tx, &[to])?.remove(&to).ok_or(Error::Rejected)?;
    crate::crash::point("move.in_T1")?;
    // Set before sending COMMIT. Even an error from commit may mean the new map is durable.
    *commit_started = true;
    tx.commit()
        .map_err(rejected)
        .and_then(|()| crate::crash::point("move.commit_result"))?;
    Ok(bytes)
}

/// The rows of the authoritative table at its generation.
fn rows_at(tx: &mut Transaction<'_>, a: Authority) -> Result<i64, Error> {
    let q = if a.b {
        crate::sql::reg::COUNT_MAP_B
    } else {
        crate::sql::reg::COUNT_MAP_A
    };
    let r = tx.row(q, &[]).map_err(rejected)?;
    let (n, lo, hi): (i64, i64, i64) = (r.get(0), r.get(1), r.get(2));
    if lo != a.gen || hi != a.gen {
        return Err(Error::Rejected);
    }
    Ok(n)
}

/// The caller's follow-up at Q2's commit: the new authority and each assigned slot's `Φ` measured inside Q2.
pub(crate) type Moved<'a> = dyn FnMut(Authority, &BTreeMap<u32, u64>) -> Result<(), Error> + 'a;

/// The map-pair rebuild (3.6): Q1 `TRUNCATE S`; Q2 `INSERT INTO S SELECT …, gen + 1 FROM A` with the new
/// assignments (each a FREE slot becoming `ACTIVE(class, window)`), checked row for row; Q3 `TRUNCATE A`.
/// Authority moves at Q2's commit; the returned authority is the new one, which the caller installs in memory
/// right after Q2 (a failure at Q3 leaves a stale pair that the next rebuild's Q1 empties), together with each
/// assigned slot's allocation `Φ`, measured inside Q2 under its ACCESS EXCLUSIVE lock (B1-opus-02, the FIX-A shape
/// of T1: no read after the commit can fail and leave an assigned slot serving from counter 0; errata A5).
pub(crate) fn rebuild(
    c: &mut Client,
    a: Authority,
    assign: &[(u32, Key)],
    moved: &mut Moved<'_>,
    fail_q3: bool,
) -> Result<(), Error> {
    guarded_truncate(c, !a.b)?;
    crate::crash::point("mappair.after_Q1")?;
    let mut ids = Vec::new();
    let mut classes = Vec::new();
    let mut windows = Vec::new();
    for (slot, (class, w)) in assign {
        ids.push(i32::try_from(*slot).map_err(rejected)?);
        classes.push(i16::try_from(*class).map_err(rejected)?);
        windows.push(*w);
    }
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(PAIR_LOCK).map_err(rejected)?;
    let slots: Vec<u32> = assign.iter().map(|(slot, _)| *slot).collect();
    for slot in &slots {
        tx.run(sql::slot_lock(*slot)).map_err(rejected)?;
    }
    if !slots.is_empty()
        && observe(&mut tx, &slots)?
            .values()
            .any(|o| !o.is_free_canonical())
    {
        return Err(Error::Rejected);
    }
    let n = rows_at(&mut tx, a)?;
    let (copy, check) = if a.b {
        (
            crate::sql::reg::MAP_COPY_B_TO_A,
            crate::sql::reg::MAP_ASSIGNED_A,
        )
    } else {
        (
            crate::sql::reg::MAP_COPY_A_TO_B,
            crate::sql::reg::MAP_ASSIGNED_B,
        )
    };
    let next = a.gen.checked_add(1).ok_or(Error::Rejected)?;
    let copied = tx
        .exec(copy, &[&a.gen, &ids, &classes, &windows])
        .map_err(rejected)?;
    let assigned: i64 = tx
        .row(check, &[&next, &ids, &classes, &windows])
        .map_err(rejected)?
        .get(0);
    if i64::try_from(copied).ok() != Some(n) || usize::try_from(assigned).ok() != Some(ids.len()) {
        return Err(Error::Rejected);
    }
    let measured = if slots.is_empty() {
        BTreeMap::new()
    } else {
        phi(&mut tx, &slots)?
    };
    tx.commit().map_err(rejected)?;
    moved(Authority { b: !a.b, gen: next }, &measured)?;
    crate::crash::point("mappair.after_Q2")?;
    if fail_q3 {
        // Labelled test fault (`test-hooks` builds only, C4B-SOL-03): Q3 fails after Q2 committed.
        return Err(Error::Rejected);
    }
    guarded_truncate(c, a.b)?;
    crate::crash::point("mappair.after_Q3")
}
