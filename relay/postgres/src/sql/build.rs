//! Statement builders: each is one fixed literal template plus validated parts only (an integer, a relation from a
//! fixed list, a quoted lowercase identifier, a space pad inside a quoted reloption). The exceptions are built
//! here and nowhere else.
use super::registry::{
    BOOTSTRAP_ROLES, BOOTSTRAP_TRUNCATE, BURN_CALL_PREFIX, GUARDED_REINDEX_PREFIX, GUARDED_TRUNCATE,
};
use super::{Exception, Kind, Sql};
use sigrelay_relay_interface::Error;

const SLOT_COLUMNS: [&str; 8] = [
    "seq", "ordinal", "admitted", "expires", "part", "nparts", "queue", "chunk",
];

fn one_of<'a>(name: &str, set: &[&'a str]) -> Result<&'a str, Error> {
    set.iter()
        .copied()
        .find(|v| *v == name)
        .ok_or(Error::Rejected)
}

/// A lowercase catalog identifier, always emitted double-quoted so it can never stand as a keyword.
fn ident(name: &str) -> Result<String, Error> {
    let ok = !name.is_empty()
        && name.len() <= 63
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if ok {
        Ok(format!("\"{name}\""))
    } else {
        Err(Error::Rejected)
    }
}

fn spaces(len: u16) -> String {
    " ".repeat(usize::from(len))
}

/// `ALTER TABLE <configured table> ALTER COLUMN "<column>" SET STATISTICS 0`.
pub fn statistics_zero(table: &str, column: &str) -> Result<Sql, Error> {
    let (table, column) = (one_of(table, &crate::pool::TABLES)?, ident(column)?);
    Ok(Sql(format!(
        "ALTER TABLE {table} ALTER COLUMN {column} SET STATISTICS 0"
    )))
}

/// `roles.sql` exactly: the DO block revoking TEMPORARY, the maintenance-owned helper `relay.schema_bad()` and
/// today's grants. The only adapter statement that creates executable code.
pub fn bootstrap_roles() -> Exception {
    Exception {
        kind: Kind::BootstrapRoles,
        text: BOOTSTRAP_ROLES.to_owned(),
    }
}

/// The bootstrap TRUNCATE of every mutable, holding and pair table (design 3.1 step 4): an exception, accepted only
/// through `run_exception`.
pub fn bootstrap_truncate() -> Exception {
    Exception {
        kind: Kind::BootstrapTruncate,
        text: BOOTSTRAP_TRUNCATE.to_owned(),
    }
}

/// Bootstrap refusal fixture only (FRESH-C4A-03): re-set slot 0's existing reloption, so its `pg_class` row gets a
/// new version and the old one stays dead on the slot page until a VACUUM. Production never runs it.
pub fn fixture_dead_row() -> Sql {
    Sql("ALTER TABLE relay.custody_s0 SET (autovacuum_enabled=false)".to_owned())
}

/// Pool slot heap `i` (design 3.1 step 1): no table CHECK, PLAIN at CREATE.
pub fn slot_table(i: u32) -> Sql {
    Sql(format!(
        "CREATE TABLE relay.custody_s{i} (seq bigint NOT NULL, ordinal bigint NOT NULL, admitted bigint NOT NULL, expires bigint NOT NULL, part relay.part_t NOT NULL, nparts relay.nparts_t NOT NULL, queue bytea STORAGE PLAIN NOT NULL, chunk relay.chunk_t STORAGE PLAIN NOT NULL) WITH (autovacuum_enabled=false);"
    ))
}

/// Statistics target 0 on every column of slot `i`.
pub fn slot_statistics(i: u32) -> Sql {
    let cols: Vec<String> = SLOT_COLUMNS
        .iter()
        .map(|c| format!("ALTER COLUMN {c} SET STATISTICS 0"))
        .collect();
    Sql(format!(
        "ALTER TABLE relay.custody_s{i} {};",
        cols.join(", ")
    ))
}

/// The padded primary key of slot `i` (design 3.1 step 2).
pub fn slot_key(i: u32, pad: u16) -> Sql {
    let pad = spaces(pad);
    Sql(format!(
        "ALTER TABLE relay.custody_s{i} ADD CONSTRAINT custody_s{i}_pkey PRIMARY KEY (queue, seq, part) WITH (fillfactor='{pad}90');"
    ))
}

/// Freeze slots `range` into the exact FREE state (design 3.1 step 4).
pub fn freeze_slots(range: std::ops::Range<u32>) -> Sql {
    let list: Vec<String> = range.map(|i| format!("relay.custody_s{i}")).collect();
    Sql(format!(
        "VACUUM (FREEZE, SKIP_DATABASE_STATS) {}",
        list.join(", ")
    ))
}

/// Freeze every catalog (`pg_catalog.<name>`, quoted) without truncation (design 3.1 step 4).
pub fn catalog_vacuum(names: &[String]) -> Result<Sql, Error> {
    let list: Vec<String> = names
        .iter()
        .map(|n| ident(n).map(|q| format!("pg_catalog.{q}")))
        .collect::<Result<_, _>>()?;
    if list.is_empty() {
        return Err(Error::Rejected);
    }
    Ok(Sql(format!(
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) {}",
        list.join(", ")
    )))
}

/// META042 C5b: `VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) information_schema."<name>", …` (the quiesce's
/// targeted freeze of the initdb-created `information_schema` tables, accepted 2.4 step 6).
pub fn information_schema_vacuum(names: &[String]) -> Result<Sql, Error> {
    let list: Vec<String> = names
        .iter()
        .map(|n| ident(n).map(|q| format!("information_schema.{q}")))
        .collect::<Result<_, _>>()?;
    if list.is_empty() {
        return Err(Error::Rejected);
    }
    Ok(Sql(format!(
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) {}",
        list.join(", ")
    )))
}

/// `pool-later.sql` with its reloption pad of `pad` spaces (inside quoted reloption values only).
pub fn pool_later(pad: u16) -> Sql {
    Sql(include_str!("../../pool-later.sql").replace("@PAD@", &spaces(pad)))
}

/// The guarded TRUNCATE of a mutable, holding or pair table (Rule V): an exception, accepted only through
/// `run_exception`, built only for the fixed tables of `GUARDED_TRUNCATE`. Returns it with the exact number of
/// indexes its precondition must read.
pub(crate) fn guarded_truncate(table: &str) -> Result<(Exception, usize), Error> {
    let (_, text, indexes) = GUARDED_TRUNCATE
        .iter()
        .find(|(t, _, _)| *t == table)
        .ok_or(Error::Rejected)?;
    Ok((
        Exception {
            kind: Kind::GuardedTruncate,
            text: (*text).to_owned(),
        },
        *indexes,
    ))
}

/// The guarded TRUNCATE's own lock (Rule V: the statement's lock, taken first in its transaction), for the fixed
/// tables of `GUARDED_TRUNCATE` only.
pub fn exclusive_lock(table: &str) -> Result<Sql, Error> {
    let (table, _, _) = GUARDED_TRUNCATE
        .iter()
        .find(|(t, _, _)| *t == table)
        .ok_or(Error::Rejected)?;
    Ok(Sql(format!("LOCK TABLE {table} IN ACCESS EXCLUSIVE MODE")))
}

/// A mutable-rebuild copy phase (design 3.6): phase 2 copies `relay.<t>` into `relay_maint.h_<t>`, phase 4 back.
/// Live and holding columns have the same order, including I2 and I10 lifetime IDs.
pub fn phase_copy(table: &str, to_holding: bool) -> Result<Sql, Error> {
    let t = one_of(table, &crate::REWRITE)?;
    Ok(Sql(if to_holding {
        format!("INSERT INTO relay_maint.h_{t} SELECT * FROM relay.{t}")
    } else {
        format!("INSERT INTO relay.{t} SELECT * FROM relay_maint.h_{t}")
    }))
}

/// A copy phase's row-count check: the rows of `relay.<t>` and of `relay_maint.h_<t>`, in this transaction.
pub fn phase_counts(table: &str) -> Result<Sql, Error> {
    let t = one_of(table, &crate::REWRITE)?;
    Ok(Sql(format!(
        "SELECT (SELECT count(*) FROM relay.{t}),(SELECT count(*) FROM relay_maint.h_{t})"
    )))
}

/// A move's T1 (design 3.3): the old slot `i` is read under `SHARE` (no writer can interleave).
pub fn slot_share_lock(i: u32) -> Sql {
    Sql(format!("LOCK TABLE relay.custody_s{i} IN SHARE MODE"))
}

/// A move's T1: copy every visible row of slot `from` into the FREE head `to` (dead rows are never copied, 3.12).
pub fn slot_copy(to: u32, from: u32) -> Sql {
    Sql(format!(
        "INSERT INTO relay.custody_s{to} SELECT * FROM relay.custody_s{from}"
    ))
}

/// A move's row-count check: the rows of slot `to` and of slot `from`, in T1's transaction.
pub fn slot_counts(to: u32, from: u32) -> Sql {
    Sql(format!(
        "SELECT (SELECT count(*) FROM relay.custody_s{to}),(SELECT count(*) FROM relay.custody_s{from})"
    ))
}

/// Free freezes and data-slot freezes (design 3.3 items 5 and 6): no truncation, no index cleanup, no database
/// statistics, so no XID. 1 to `round::worklist::FREE_FREEZE_BATCH` slots.
pub fn slot_freeze(slots: &[u32]) -> Result<Sql, Error> {
    if slots.is_empty() || slots.len() > crate::round::worklist::FREE_FREEZE_BATCH {
        return Err(Error::Rejected);
    }
    let list: Vec<String> = slots
        .iter()
        .map(|i| format!("relay.custody_s{i}"))
        .collect();
    Ok(Sql(format!(
        "VACUUM (FREEZE, INDEX_CLEANUP OFF, TRUNCATE OFF, SKIP_DATABASE_STATS, PARALLEL 0) {}",
        list.join(", ")
    )))
}

/// The guarded REINDEX of slot `i` (Rule V; canonicalization's Tr): an exception keyed to exactly this slot.
pub(crate) fn guarded_reindex(i: u32) -> Exception {
    Exception {
        kind: Kind::GuardedReindex(i),
        text: format!("{GUARDED_REINDEX_PREFIX}{i}"),
    }
}

/// Admission's insert of one part into slot `i` (design 3.10); the domain columns take their base types.
pub fn slot_insert(i: u32) -> Sql {
    Sql(format!(
        "INSERT INTO relay.custody_s{i} VALUES($1,$2,$3,$4,$5::int2,$6::int2,$7,$8::bytea)"
    ))
}

/// Td of canonicalization (design 3.3): delete everything, then insert and delete one fixed sentinel row.
pub fn slot_clear(i: u32) -> Sql {
    // META042 C7b defect 5 (`test-hooks` only): no sentinel row.
    if crate::defect::on(crate::defect::Defect::NoSentinel) {
        return Sql(format!("DELETE FROM relay.custody_s{i}"));
    }
    Sql(format!(
        "DELETE FROM relay.custody_s{i}; INSERT INTO relay.custody_s{i} VALUES(0,0,0,0,0,1,decode('00','hex'),decode('00','hex')); DELETE FROM relay.custody_s{i}"
    ))
}

/// Tr's lock (design 3.2: the guarded statement's own lock, in its transaction).
pub fn slot_lock(i: u32) -> Sql {
    Sql(format!(
        "LOCK TABLE relay.custody_s{i} IN ACCESS EXCLUSIVE MODE"
    ))
}

/// Tr's pre-build check: whether slot `i` has a live row.
pub fn slot_live(i: u32) -> Sql {
    Sql(format!("SELECT EXISTS(SELECT 1 FROM relay.custody_s{i})"))
}

/// Tv of canonicalization (design 3.3): the truncating VACUUM of slot `i`.
///
/// TV-FREEZE (E5-opus-01): `FREEZE` sets every freeze age to 0, so the VACUUM is aggressive with `FreezeLimit` =
/// `OldestXmin`. Every tuple Td left has an XID below it, so a page whose cleanup lock is busy is waited for
/// (`LockBufferForCleanup`, bounded by `statement_timeout`) instead of skipped with its dead tuple. The checkpointer
/// and the background writer pin each buffer they write, and a skipped page kept the heap from truncating to 0 pages.
/// Freezing assigns no XID, so the truncation lock's XID stays Tv's only one.
pub fn slot_vacuum(i: u32) -> Sql {
    Sql(format!(
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE ON) relay.custody_s{i}"
    ))
}

/// `UNION ALL` of one part per slot, for 1 to 64 slots.
fn union(slots: &[u32], part: impl Fn(u32, usize) -> String) -> Result<String, Error> {
    if slots.is_empty() || slots.len() > crate::round::fetch::BATCH {
        return Err(Error::Rejected);
    }
    let parts: Vec<String> = slots.iter().enumerate().map(|(k, i)| part(*i, k)).collect();
    Ok(parts.join(" UNION ALL "))
}

/// The startup rebuild scan (design 3.10; CAPMOVE round 3, decision on AUDIT-STARTUP-GROUPBY): every live row's
/// `(slot, queue, seq, chunk length)` from a plain scan of each slot, joined by `UNION ALL` (an Append: no hash, sort
/// or temporary file at any queue cardinality). The caller aggregates the per-queue bounds and the live charges.
pub fn slot_rows(slots: &[u32]) -> Result<Sql, Error> {
    union(slots, |i, _| {
        format!("SELECT {i}::int4,queue,seq,octet_length(chunk) FROM relay.custody_s{i}")
    })
    .map(Sql)
}

/// Fetch step 3 (design 3.10): per slot, its part-0 identities of queue `$1` above `$2` with `expires ≥ $3` (at
/// most `$4`, kind 0), and visible bounds for the queue (kind 1, NULL when it has none).
/// Both branches exclude appends beyond the captured head `$5`.
pub fn fetch_probe(slots: &[u32]) -> Result<Sql, Error> {
    union(slots, |i, _| {
        format!("(SELECT {i}::int4,0::int2,seq,NULL::int8 FROM relay.custody_s{i} WHERE queue=$1 AND seq>$2 AND seq<=$5 AND expires>=$3 AND part=0 ORDER BY seq LIMIT $4) UNION ALL (SELECT {i}::int4,1::int2,min(seq),max(seq) FROM relay.custody_s{i} WHERE queue=$1 AND seq<=$5)")
    })
    .map(Sql)
}

/// Fetch step 5 (design 3.10): all parts of the selected identities of queue `$1`, slot `k` taking its sequence
/// array from parameter `$(k + 2)`, ordered by `(seq, part)`.
pub fn fetch_parts(slots: &[u32]) -> Result<Sql, Error> {
    let body = union(slots, |i, k| {
        let p = k.saturating_add(2);
        format!("SELECT seq,part::int2,nparts::int2,ordinal,admitted,expires,chunk::bytea FROM relay.custody_s{i} WHERE queue=$1 AND seq=ANY(${p})")
    })?;
    Ok(Sql(format!("SELECT * FROM ({body}) u ORDER BY 1,2")))
}

/// High water's backlog (design 3.10 has no rule; C4b): the messages of queue `$1` with `ordinal > $2`,
/// `$3 < seq ≤ $5` and `expires ≥ $4` over the slots, counted by their part 0.
/// The earliest expiry certifies the count against the second clock sample.
pub fn backlog_count(slots: &[u32]) -> Result<Sql, Error> {
    let body = union(slots, |i, _| {
        format!("SELECT expires FROM relay.custody_s{i} WHERE queue=$1 AND ordinal>$2 AND seq>$3 AND expires>=$4 AND seq<=$5 AND part=0")
    })?;
    Ok(Sql(format!(
        "SELECT count(*), min(expires) FROM ({body}) u"
    )))
}

/// Several complete builder statements, each ending in `;`, sent as one batch: no token can span two of them.
pub fn batch(parts: Vec<Sql>) -> Result<Sql, Error> {
    if parts.iter().any(|p| !p.0.ends_with(';')) {
        return Err(Error::Rejected);
    }
    let text: Vec<String> = parts.into_iter().map(|p| p.0).collect();
    Ok(Sql(text.join("\n")))
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;

/// META042 C5b burn batch (design 3.4): `k` XID-only top-level transactions in one simple query, `k` in
/// `1..=round::xid::BURN_BATCH`. Each repetition assigns exactly one XID (`BEGIN; SELECT pg_current_xact_id();
/// COMMIT;`); no subtransaction, no procedural code.
pub fn burn(k: u64) -> Result<Sql, Error> {
    if !(1..=crate::round::xid::BURN_BATCH).contains(&k) {
        return Err(Error::Rejected);
    }
    let k = usize::try_from(k).map_err(|_| Error::Rejected)?;
    Ok(Sql("BEGIN;SELECT pg_current_xact_id();COMMIT;".repeat(k)))
}

/// META042 C5b (pending decision C5B-D3): the burn procedure's call, `CALL relay.relay_burn(<target>, <cap>)`, with
/// two validated non-negative `int8` literals; exception `Burn`, accepted only through `run_exception`.
pub fn burn_call(target: u64, cap: u64) -> Result<Exception, Error> {
    if i64::try_from(target).is_err() || i64::try_from(cap).is_err() {
        return Err(Error::Rejected);
    }
    Ok(Exception {
        kind: Kind::Burn(target, cap),
        text: format!("{BURN_CALL_PREFIX}{target}, {cap})"),
    })
}
