//! Layout invariant L in service (catalog design 3.1, binding from C4b): the online SQL tripwire after every
//! versioning block and the per-round raw header and line-pointer check, both against the bootstrap facts.
use super::*;
use crate::pool::facts::{self, Page, Slots};

/// The recorded bootstrap facts (the map pair's header and page rows).
#[derive(Clone, Debug)]
pub(crate) struct Facts {
    pub pages: Vec<Page>,
    pub slots: Slots,
    pub min_later: u16,
}

impl Facts {
    fn blocks(&self) -> Result<Vec<i32>, Error> {
        self.pages
            .iter()
            .map(|p| i32::try_from(p.blk).map_err(rejected))
            .collect()
    }
}

/// The online SQL tripwire (inside the block, under the gate): the slot heap rows' ctids equal the bootstrap facts,
/// and every visible `pg_class` row on a heap-row page is a slot heap row or an initdb row. It catches any
/// versioning of a slot heap row, not invisible dead tuples (those are the raw check's). `Ok(false)` is a finding.
pub(crate) fn tripwire(c: &mut Client, f: &Facts) -> Result<bool, Error> {
    // META042 C7b defect 2 (`test-hooks` only): the L facts checks are not run.
    if crate::defect::on(crate::defect::Defect::NoStorageChecks) {
        return Ok(true);
    }
    if pool::slot_ctids(c)? != f.slots {
        return Ok(false);
    }
    let rows = pool::rows_on(c, &f.blocks()?)?;
    let foreign = rows
        .values()
        .any(|r| !r.slot && r.oid >= facts::FIRST_NORMAL_OID);
    let slot_rows = rows.values().filter(|r| r.slot).count();
    Ok(!foreign && slot_rows == f.slots.len())
}

/// The raw check (3.1, once per round after the round's checkpoint): every recorded heap-row page's header and
/// line-pointer digest equals the bootstrap facts and the full page rules hold (no dead, foreign or redirected
/// item, no prune hint, the residual rule). A torn read is retried once after another checkpoint; a persistent
/// mismatch (`Ok(false)`) is the operator state.
pub(crate) fn raw_check(c: &mut Client, f: &Facts) -> Result<bool, Error> {
    if crate::defect::on(crate::defect::Defect::NoStorageChecks) {
        return Ok(true);
    }
    let blocks = f.blocks()?;
    for _ in 0..2 {
        let pages = pool::read_pages(c)?;
        let mut report = facts::check_pages(&pages, &pool::rows_on(c, &blocks)?, f.min_later);
        report.changed = facts::changed_pages(&f.pages, &pages);
        if report.clean() && pages.len() == f.pages.len() {
            return Ok(true);
        }
    }
    Ok(false)
}
