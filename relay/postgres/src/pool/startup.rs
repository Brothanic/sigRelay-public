//! The metadata pairs at bootstrap and R1a, read-only startup validation (catalog design 3.6): pair authority,
//! record and map validation, the pool inventory, and layout invariant L, binding in full from C4b (3.1, 6.3).
//!
//! Pair authority, the marker encoding, the initial XID fields and `P_min` come from C2's `round::{pair, marker,
//! xid, worklist}`; the record's `N < att_end − 64` bound waits for C5b (see `record_ok`).
use super::*;
use std::collections::BTreeSet;

const SEG: i64 = 1 << 20;
const PAIR_LOCK: &str = crate::sql::reg::PAIR_LOCK;
/// Map row kinds.
const HEADER: i16 = 0;
const SLOT: i16 = 1;
const PAGE: i16 = 2;
/// Slot states in the map.
const FREE: i16 = 0;
const ACTIVE: i16 = 1;
const RETIRING: i16 = 2;

/// The next full transaction ID, without assigning one.
fn next_xid(c: &mut impl Exec) -> Result<i64, Error> {
    c.row(crate::sql::reg::NEXT_XID, &[])
        .map_err(rejected)
        .map(|r| r.get(0))
}

/// Initial `cov_xid_b = ⌊N/2²⁰⌋·2²⁰` and `att_end`, the smallest boundary `b` with `N ≤ b − 2R` (C2 `round::xid`).
pub(crate) fn initial_xids(n: i64) -> Option<(i64, i64)> {
    let n = u64::try_from(n).ok()?;
    let cov = i64::try_from(crate::round::xid::initial_cov_xid_b(n)).ok()?;
    let att = i64::try_from(crate::round::xid::initial_att_end(n).ok()?).ok()?;
    Some((cov, att))
}

/// Generation 1 of both pairs: the record row in `round_a`, and in `map_a` the (incomplete) header, one FREE row
/// per slot with FIFO number `i` and its heap row's ctid, and one row per heap-row page. Bootstrap-only INSERTs:
/// every later pair write is an UPDATE of the authority (3.6).
pub(crate) fn write_initial(
    c: &mut Client,
    slots: &Slots,
    now: crate::round::clock::Stamp,
) -> Result<(), Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(PAIR_LOCK).map_err(rejected)?;
    let (cov, att) = initial_xids(next_xid(&mut tx)?).ok_or(Error::Rejected)?;
    let exp = now
        .t_ms
        .checked_div_euclid(WINDOW_MS)
        .and_then(|w| w.checked_mul(WINDOW_MS))
        .ok_or(Error::Rejected)?;
    // CLOCK: the anchor and the baseline are the host reading at initialization (accepted 2.1; C5a interpretation
    // 14 no longer applies: the first startup in the same boot uses the same-boot rule).
    let boot = now.boot.0.as_slice();
    tx.exec(
        crate::sql::reg::INITIAL_ROUND,
        &[&now.e_ms, &boot, &now.w_ms, &now.t_ms, &cov, &att, &exp],
    )
    .map_err(rejected)?;
    let mut ids = Vec::new();
    let mut blks = Vec::new();
    let mut offs = Vec::new();
    for (i, (blk, off)) in slots {
        ids.push(i32::try_from(*i).map_err(rejected)?);
        blks.push(i32::try_from(*blk).map_err(rejected)?);
        offs.push(i16::try_from(*off).map_err(rejected)?);
    }
    let pages: BTreeSet<i32> = blks.iter().copied().collect();
    let pages: Vec<i32> = pages.into_iter().collect();
    tx.exec(crate::sql::reg::INITIAL_MAP_SLOTS, &[&ids, &blks, &offs])
        .map_err(rejected)?;
    tx.exec(crate::sql::reg::INITIAL_MAP_PAGES, &[&pages])
        .map_err(rejected)?;
    tx.exec(crate::sql::reg::INITIAL_MAP_HEADER, &[])
        .map_err(rejected)?;
    tx.commit().map_err(rejected)
}

/// Record the raw page facts and then the header, which marks the bootstrap complete.
pub(crate) fn record_facts(c: &mut Client, header: &Header, pages: &[Page]) -> Result<(), Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(PAIR_LOCK).map_err(rejected)?;
    let blks: Vec<i32> = pages
        .iter()
        .map(|p| i32::try_from(p.blk).map_err(rejected))
        .collect::<Result<_, _>>()?;
    let facts: Vec<Vec<u8>> = pages.iter().map(Page::encode).collect();
    let n = tx
        .exec(crate::sql::reg::FACTS_PAGES, &[&blks, &facts])
        .map_err(rejected)?;
    let h = tx
        .exec(crate::sql::reg::FACTS_HEADER, &[&header.encode()])
        .map_err(rejected)?;
    if usize::try_from(n).ok() != Some(pages.len()) || h != 1 {
        return Err(Error::Rejected);
    }
    tx.commit().map_err(rejected)
}

/// Pair authority (3.6) by C2's `round::pair::authority` over table contents summarized as `(rows, min gen, max
/// gen)`. Returns (side is `b`, gen).
pub(crate) fn authority(a: (i64, i64, i64), b: (i64, i64, i64)) -> Result<(bool, i64), Error> {
    use crate::round::pair::{Contents, Side};
    let contents = |(n, lo, hi): (i64, i64, i64)| match n {
        0 => Ok(Contents::Empty),
        _ if lo == hi && lo > 0 => u64::try_from(lo).map(Contents::Gen).map_err(rejected),
        _ if lo > 0 => Ok(Contents::Mixed),
        _ => Err(Error::Rejected),
    };
    let auth = crate::round::pair::authority(contents(a)?, contents(b)?).map_err(rejected)?;
    Ok((
        auth.side == Side::B,
        i64::try_from(auth.gen).map_err(rejected)?,
    ))
}

/// The round record's fields, as read from the authoritative table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub seq: i64,
    pub cov: [i64; 3],
    pub cov_boot: Vec<u8>,
    pub cov_xid_b: i64,
    pub hw: [i64; 3],
    pub hw_boot: Vec<u8>,
    pub missed: i64,
    pub missed_seq: i64,
    pub clock_anomalies: i64,
    pub att_end: i64,
    pub exp_cov_t: i64,
    pub marker: (i16, i16),
}

/// R1a record validation (3.6 step 1): well-formed fields; `cov_xid_b ≤ N`, `att_end ≥ cov_xid_b`, both on segment
/// boundaries, and `N < att_end − 64` (asserted from C5b, which reserves every segment before burning into it);
/// `hw` consistent with `cov`; `missed_seq ≤ seq`; marker in range.
pub(crate) fn record_ok(r: &Record, n: i64) -> bool {
    let [cov_e, cov_w, cov_t] = r.cov;
    let [hw_e, hw_w, hw_t] = r.hw;
    let times = r.cov.iter().chain(r.hw.iter()).all(|v| *v >= 0);
    let boots = r.cov_boot.len() == 16 && r.hw_boot.len() == 16;
    let xids = r.cov_xid_b >= 0
        && r.cov_xid_b % SEG == 0
        && r.att_end % SEG == 0
        && r.cov_xid_b <= n
        && r.att_end >= r.cov_xid_b
        && r.att_end.checked_sub(64).is_some_and(|limit| n < limit);
    let clock = hw_t >= cov_t && (r.hw_boot != r.cov_boot || (hw_e >= cov_e && hw_w >= 0));
    let expiry = r.exp_cov_t >= 0 && r.exp_cov_t % WINDOW_MS == 0 && r.exp_cov_t <= cov_t;
    let counts = r.seq >= 0
        && r.missed >= 0
        && r.clock_anomalies >= 0
        && (-1..=r.seq).contains(&r.missed_seq);
    let marker = crate::round::marker::decode(r.marker.0, r.marker.1).is_ok();
    times && boots && xids && clock && expiry && counts && marker && cov_w >= 0
}

/// One map row: (kind, id, state, fifo, cls, win, ctid block, ctid offset, facts).
pub(crate) type MapRow = (i16, i32, i16, i64, i16, i64, i32, i16, Vec<u8>);

/// The validated map: header, recorded pages, slot ctids and slot states.
pub(crate) struct Map {
    pub header: Header,
    pub pages: Vec<Page>,
    pub slots: Slots,
    pub states: Vec<(u32, crate::round::worklist::SlotState)>,
}

/// A well-formed slot state over a menu of `classes` retention classes.
fn slot_state(
    state: i16,
    fifo: i64,
    cls: i16,
    win: i64,
    classes: usize,
) -> Option<crate::round::worklist::SlotState> {
    use crate::round::worklist::SlotState;
    let key = || {
        let c = usize::try_from(cls).ok().filter(|c| *c < classes)?;
        (fifo == 0 && win >= 0).then_some((c, win))
    };
    match state {
        FREE if cls == 0 && win == 0 => u64::try_from(fifo).ok().map(SlotState::Free),
        ACTIVE => key().map(SlotState::Active),
        RETIRING => key().map(SlotState::Retiring),
        _ => None,
    }
}

/// R1a map validation: complete header, every slot `0 … P−1` exactly once with a well-formed state, unique FIFO
/// numbers, at most one ACTIVE and one RETIRING slot per (class, window), every page row decodable, and every
/// slot's recorded ctid on a recorded page. Slot contents are not validated here (3.6).
pub(crate) fn map_ok(rows: &[MapRow], classes: usize) -> Result<Map, Error> {
    let mut header = None;
    let (mut pages, mut slots, mut states) = (Vec::new(), Slots::new(), Vec::new());
    let (mut fifo, mut keys) = (BTreeSet::new(), BTreeSet::new());
    for (kind, id, state, q, cls, win, blk, off, facts) in rows {
        match *kind {
            HEADER if *id == 0 && header.is_none() => header = Some(Header::decode(facts)?),
            PAGE => pages.push(Page::decode(u32::try_from(*id).map_err(rejected)?, facts)?),
            SLOT => {
                let unique = if *state == FREE {
                    fifo.insert(*q)
                } else {
                    keys.insert((*state, *cls, *win))
                };
                let at = (
                    u32::try_from(*blk).map_err(rejected)?,
                    u16::try_from(*off).map_err(rejected)?,
                );
                let slot = u32::try_from(*id).map_err(rejected)?;
                let parsed = slot_state(*state, *q, *cls, *win, classes);
                if !unique || slots.insert(slot, at).is_some() {
                    return Err(Error::Rejected);
                }
                states.push((slot, parsed.ok_or(Error::Rejected)?));
            }
            _ => return Err(Error::Rejected),
        }
    }
    let header = header.ok_or(Error::Rejected)?;
    let blocks: BTreeSet<u32> = pages.iter().map(|p| p.blk).collect();
    let complete = u32::try_from(slots.len()).ok() == Some(header.p)
        && slots.keys().next_back().copied() == header.p.checked_sub(1)
        && p_min().is_some_and(|m| u64::from(header.p) >= m)
        && blocks.len() == pages.len()
        && !pages.is_empty()
        && slots.values().collect::<BTreeSet<_>>().len() == slots.len()
        && slots.values().all(|(blk, _)| blocks.contains(blk));
    if !complete || header.pad != PAD_LEN {
        return Err(Error::Rejected);
    }
    Ok(Map {
        header,
        pages,
        slots,
        states,
    })
}

/// The fixed slot column signature checked by `pool-inventory.sql`.
fn slot_signature() -> String {
    let types = [
        "bigint",
        "bigint",
        "bigint",
        "bigint",
        "relay.part_t",
        "relay.nparts_t",
        "bytea",
        "relay.chunk_t",
    ];
    let cols: Vec<String> = SLOT_NAMES
        .iter()
        .zip(types)
        .map(|(n, t)| format!("{n} {t} p true"))
        .collect();
    cols.join(",")
}

/// The pair tables. Every statement over them is a complete literal, chosen by table (no assembled SQL).
#[derive(Clone, Copy)]
enum Pair {
    RoundA,
    RoundB,
    MapA,
    MapB,
}

fn counts(tx: &mut Transaction<'_>, table: Pair) -> Result<(i64, i64, i64), Error> {
    let q = match table {
        Pair::RoundA => crate::sql::reg::COUNT_ROUND_A,
        Pair::RoundB => crate::sql::reg::COUNT_ROUND_B,
        Pair::MapA => crate::sql::reg::COUNT_MAP_A,
        Pair::MapB => crate::sql::reg::COUNT_MAP_B,
    };
    let r = tx.row(q, &[]).map_err(rejected)?;
    Ok((r.get(0), r.get(1), r.get(2)))
}

fn read_record(
    tx: &mut Transaction<'_>,
) -> Result<(Record, crate::custody::Authority, bool), Error> {
    let (a, other) = (counts(tx, Pair::RoundA)?, counts(tx, Pair::RoundB)?);
    let (b, gen) = authority(a, other)?;
    let stale = a.0 > 0 && other.0 > 0;
    let q = if b {
        crate::sql::reg::RECORD_B
    } else {
        crate::sql::reg::RECORD_A
    };
    let rows = tx.rows(q, &[&gen]).map_err(rejected)?;
    let [r] = rows.as_slice() else {
        return Err(Error::Rejected);
    };
    let record = Record {
        seq: r.get(0),
        cov: [r.get(1), r.get(2), r.get(3)],
        cov_boot: r.get(4),
        cov_xid_b: r.get(5),
        hw: [r.get(6), r.get(7), r.get(8)],
        hw_boot: r.get(9),
        missed: r.get(10),
        missed_seq: r.get(11),
        clock_anomalies: r.get(12),
        att_end: r.get(13),
        exp_cov_t: r.get(14),
        marker: (r.get(15), r.get(16)),
    };
    Ok((record, crate::custody::Authority { b, gen }, stale))
}

fn read_map(
    tx: &mut Transaction<'_>,
    classes: usize,
) -> Result<(Map, crate::custody::Authority, bool), Error> {
    let (a, other) = (counts(tx, Pair::MapA)?, counts(tx, Pair::MapB)?);
    let (b, gen) = authority(a, other)?;
    let stale = a.0 > 0 && other.0 > 0;
    let q = if b {
        crate::sql::reg::MAP_B
    } else {
        crate::sql::reg::MAP_A
    };
    let rows: Vec<MapRow> = tx
        .rows(q, &[&gen])
        .map_err(rejected)?
        .iter()
        .map(|r| {
            (
                r.get(0),
                r.get(1),
                r.get(2),
                r.get(3),
                r.get(4),
                r.get(5),
                r.get(6),
                r.get(7),
                r.get(8),
            )
        })
        .collect();
    Ok((
        map_ok(&rows, classes)?,
        crate::custody::Authority { b, gen },
        stale,
    ))
}

/// What R1a validated (C4b: L binding in full).
pub(crate) struct Validated {
    pub report: Report,
    pub map: Map,
    pub authority: crate::custody::Authority,
    /// Both map tables are non-empty (a rebuild stopped after Q2); the next rebuild's Q1 empties the stale one.
    pub stale_map: bool,
    /// The authoritative round record and its table (C5a: maintenance writes it; a stale record table left by a
    /// crash after Q2 is emptied by the next record-pair rebuild's Q1).
    pub record: Record,
    pub record_authority: crate::custody::Authority,
    /// Both record tables are non-empty (a record-pair rebuild stopped after Q2): R2 finishes it with Q3 (C6).
    pub stale_record: bool,
}

/// R1a (3.6 step 1): pair authority and record and map validation in one read-only snapshot, the pool inventory,
/// then L, binding in full (3.1; design 6.3 from C4b): the slot rows' SQL ctids equal the recorded ones with no
/// versioned slot row, and on the raw pages every recorded page's header and line-pointer digest is unchanged and
/// the page rules hold. A torn read is retried once after another checkpoint. Read-only apart from CHECKPOINT.
pub(crate) fn validate(c: &mut Client, classes: usize) -> Result<Validated, Error> {
    let mut tx = c.snapshot().map_err(rejected)?;
    tx.run(inventory::SCAN_WORK_MEM).map_err(rejected)?;
    let (record, record_authority, stale_record) = read_record(&mut tx)?;
    if !record_ok(&record, next_xid(&mut tx)?) {
        return Err(Error::Rejected);
    }
    let (map, authority, stale_map) = read_map(&mut tx, classes)?;
    let p = i64::from(map.header.p);
    let bad: bool = tx
        .row(
            crate::sql::reg::POOL_INVENTORY,
            &[&p, &slot_signature(), &i32::from(PAD_LEN)],
        )
        .map_err(rejected)?
        .get(0);
    tx.commit().map_err(rejected)?;
    let versioned: bool = c
        .row(crate::sql::reg::POOL_EXTRA_SLOT, &[])
        .map_err(rejected)?
        .get(0);
    if bad || versioned || slot_ctids(c)? != map.slots {
        return Err(Error::Rejected);
    }
    let blocks: Vec<i32> = map
        .pages
        .iter()
        .map(|pg| i32::try_from(pg.blk).map_err(rejected))
        .collect::<Result<_, _>>()?;
    for _ in 0..2 {
        let pages = read_pages(c)?;
        let mut report = facts::check_pages(&pages, &rows_on(c, &blocks)?, map.header.min_later);
        report.changed = facts::changed_pages(&map.pages, &pages);
        if report.clean() && pages.len() == map.pages.len() {
            return Ok(Validated {
                report,
                map,
                authority,
                stale_map,
                record,
                record_authority,
                stale_record,
            });
        }
    }
    Err(Error::Rejected)
}

#[cfg(test)]
mod tests;
