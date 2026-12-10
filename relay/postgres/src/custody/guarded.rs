//! The guarded TRUNCATE (Rule V, catalog design 3.2) of a mutable, holding or pair table: in one transaction, the
//! pair locks (every caller writes a pair in the same transaction or truncates a pair table), the table's own ACCESS
//! EXCLUSIVE lock, then the precondition under that lock (the heap row exactly (0, −1, 0, 0) and each of its exact
//! number of index rows exactly (0, −1)), the TRUNCATE, and the caller's writes (a marker or nothing) before COMMIT.
use super::*;
use crate::round::canon::{self as rules, Stats};

/// Truncate `table` (one of `sql::registry::GUARDED_TRUNCATE`) after its precondition, running `then` in the same
/// transaction before COMMIT.
pub(crate) fn truncate(
    c: &mut Client,
    table: &str,
    then: impl FnOnce(&mut Transaction<'_>) -> Result<(), Error>,
) -> Result<(), Error> {
    let (statement, expected) = sql::guarded_truncate(table)?;
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(crate::sql::reg::PAIR_LOCK).map_err(rejected)?;
    tx.run(sql::exclusive_lock(table)?).map_err(rejected)?;
    let rows = tx
        .rows(crate::sql::reg::REL_STATS, &[&table])
        .map_err(rejected)?;
    let mut heap = None;
    let mut indexes = Vec::new();
    for r in rows {
        let s = Stats::new(
            i64::from(r.get::<_, i32>(1)),
            f64::from(r.get::<_, f32>(2)),
            i64::from(r.get::<_, i32>(3)),
            i64::from(r.get::<_, i32>(4)),
        );
        match r.get::<_, String>(0).as_str() {
            "r" if heap.is_none() => heap = Some(s),
            "i" => indexes.push(s),
            _ => return Err(Error::Rejected),
        }
    }
    let heap = heap.ok_or(Error::Rejected)?;
    if indexes.len() != expected {
        return Err(Error::Rejected);
    }
    rules::truncate_precondition(&heap, &indexes)
        .inspect_err(|_| crate::defect::refused("guarded_truncate:stats_not_reset"))
        .map_err(rejected)?;
    tx.run_exception(&statement).map_err(rejected)?;
    then(&mut tx)?;
    tx.commit().map_err(rejected)
}
