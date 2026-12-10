//! META-042 option B: the permanent slot pool and the metadata pairs, created once by `initialize` (catalog design
//! 3.1 construction (a), 3.6; chunk C4a). From C4b the slots hold all custody (`crate::custody`).
//!
//! Bootstrap runs in several transactions: the pool is too large for one lock table, and VACUUM cannot run in a
//! transaction block. A failure part-way leaves the namespace without complete bootstrap facts, so startup refuses
//! it and `initialize` refuses to run again: the route is a fresh `initdb` (design 3.1, "a crash during bootstrap").
use super::*;
use std::collections::{BTreeMap, BTreeSet};
pub(crate) mod facts;
pub(crate) mod startup;
use crate::sql::Sql;
pub use facts::Report;
use facts::{Header, Page, Row, Rows, Slots};

/// Slots created before the last-page fill: `P_min` plus margin (design 3.3: `P ≥ 8,040`).
pub const P_TARGET: u32 = 8_040;
/// Reloption pad length (design 3.1 step 2).
pub const PAD_LEN: u16 = 128;
const BATCH: u32 = 500;
/// The product retention menu (C2: `round::worklist::PRODUCT_MENU`).
pub const MENU: [i64; 5] = crate::round::worklist::PRODUCT_MENU;
/// Pool relations other than slots, in bootstrap TRUNCATE order (mutable, holding, pairs).
pub(crate) const TABLES: [&str; 14] = [
    "relay.devices",
    "relay.directions",
    "relay.entitlements",
    "relay.replay",
    "relay.bootstrap_releases",
    "relay_maint.h_devices",
    "relay_maint.h_directions",
    "relay_maint.h_entitlements",
    "relay_maint.h_replay",
    "relay_maint.h_bootstrap_releases",
    "relay_maint.round_a",
    "relay_maint.round_b",
    "relay_maint.map_a",
    "relay_maint.map_b",
];
const SLOT_NAMES: [&str; 8] = [
    "seq", "ordinal", "admitted", "expires", "part", "nparts", "queue", "chunk",
];

/// `P_min = Σ_{r∈R} (⌈r/W⌉ + ⌈A/W⌉ + ⌈L/W⌉ + 1) + 1` over the product menu (design 3.3), from C2's work list.
pub fn p_min() -> Option<u64> {
    crate::round::worklist::p_min(&MENU).ok()
}

/// Run `statement(i)` for `range` in batches, one implicit transaction per batch.
fn batches(
    c: &mut Client,
    range: std::ops::Range<u32>,
    statement: impl Fn(u32) -> Sql,
) -> Result<(), Error> {
    let mut start = range.start;
    while start < range.end {
        let end = start.saturating_add(BATCH).min(range.end);
        c.run(sql::batch((start..end).map(&statement).collect())?)
            .map_err(rejected)?;
        start = end;
    }
    Ok(())
}

/// Visible slot heap rows: slot number → ctid.
pub(crate) fn slot_ctids(c: &mut Client) -> Result<Slots, Error> {
    let rows = c.rows(crate::sql::reg::SLOT_CTIDS, &[]).map_err(rejected)?;
    let mut out = Slots::new();
    for r in rows {
        let name: String = r.get(0);
        let i: u32 = name
            .strip_prefix("custody_s")
            .and_then(|s| s.parse().ok())
            .ok_or(Error::Rejected)?;
        let blk = u32::try_from(r.get::<_, i32>(1)).map_err(rejected)?;
        let off = u16::try_from(r.get::<_, i32>(2)).map_err(rejected)?;
        if out.insert(i, (blk, off)).is_some() {
            return Err(Error::Rejected);
        }
    }
    Ok(out)
}

/// The number of slot rows on the last heap-row page, and the most on any page after the first.
fn last_page_fill(slots: &Slots) -> (u32, u32) {
    let mut per: BTreeMap<u32, u32> = BTreeMap::new();
    for (blk, _) in slots.values() {
        let n = per.entry(*blk).or_insert(0);
        *n = n.saturating_add(1);
    }
    let last = per.values().next_back().copied().unwrap_or(0);
    let full = per.values().skip(1).copied().max().unwrap_or(0);
    (last, full)
}

/// Design 3.1 steps 1-2: all slot heaps consecutively, then the last heap-row page filled with further slots.
/// All slot heap rows have one length (`name` is fixed width), so a page is full when it holds as many slot rows
/// as a full page after the first one. The binding raw check later proves the residual rule.
fn create_slots(c: &mut Client, fill: bool) -> Result<u32, Error> {
    batches(c, 0..P_TARGET, sql::slot_table)?;
    let mut p = P_TARGET;
    if !fill {
        return Ok(p);
    }
    for _ in 0..64 {
        let (last, full) = last_page_fill(&slot_ctids(c)?);
        if full > 0 && last >= full {
            return Ok(p);
        }
        c.run(sql::slot_table(p)).map_err(rejected)?;
        p = p.checked_add(1).ok_or(Error::Rejected)?;
    }
    Err(Error::Rejected)
}

/// Design 3.1 step 3: slot primary keys after every slot heap (`relhasindex` is set in place), then the
/// mutable, holding and pair tables, their statistics targets and today's grants.
fn create_later(c: &mut Client, p: u32, pad: u16) -> Result<(), Error> {
    batches(c, 0..p, sql::slot_statistics)?;
    batches(c, 0..p, |i| sql::slot_key(i, pad))?;
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(sql::pool_later(pad)).map_err(rejected)?;
    for table in TABLES {
        configure(&mut tx, table)?;
    }
    tx.run_exception(&sql::bootstrap_roles())
        .map_err(rejected)?;
    tx.commit().map_err(rejected)
}

/// Design 3.1 step 4: every slot frozen into the exact FREE state; every mutable, holding and pair table truncated
/// once into the exact after-TRUNCATE state (never vacuumed); then a catalog VACUUM of every catalog.
fn canonical_start(c: &mut Client, p: u32) -> Result<(), Error> {
    let mut start = 0;
    while start < p {
        let end = start.saturating_add(BATCH).min(p);
        c.run(sql::freeze_slots(start..end)).map_err(rejected)?;
        start = end;
    }
    c.run_exception(&sql::bootstrap_truncate())
        .map_err(rejected)?;
    catalog_vacuum(c)
}

pub(crate) fn catalog_vacuum(c: &mut Client) -> Result<(), Error> {
    let rows = c
        .rows(crate::sql::reg::CATALOG_NAMES, &[])
        .map_err(rejected)?;
    let names: Vec<String> = rows.iter().map(|r| r.get::<_, String>(0)).collect();
    c.run(sql::catalog_vacuum(&names)?).map_err(rejected)?;
    // C5b: the information_schema tables too, so no relfrozenxid stays at initdb's value (step 7).
    let info: Vec<String> = c
        .rows(crate::sql::reg::INFO_SCHEMA_NAMES, &[])
        .map_err(rejected)?
        .iter()
        .map(|r| r.get::<_, String>(0))
        .collect();
    if !info.is_empty() {
        c.run(sql::information_schema_vacuum(&info)?)
            .map_err(rejected)?;
    }
    c.run(crate::sql::reg::DATABASE_STATS).map_err(rejected)
}

/// Visible `pg_class` rows on the given pages, by ctid.
pub(crate) fn rows_on(c: &mut impl Exec, pages: &[i32]) -> Result<Rows, Error> {
    let rows = c
        .rows(crate::sql::reg::ROWS_ON, &[&pages])
        .map_err(rejected)?;
    let mut out = Rows::new();
    for r in rows {
        let key = (
            u32::try_from(r.get::<_, i32>(0)).map_err(rejected)?,
            u16::try_from(r.get::<_, i32>(1)).map_err(rejected)?,
        );
        let row = Row {
            oid: u32::try_from(r.get::<_, i64>(2)).map_err(rejected)?,
            slot: r.get(3),
            xmax: u32::try_from(r.get::<_, i64>(4)).map_err(rejected)?,
        };
        out.insert(key, row);
    }
    Ok(out)
}

/// The raw heap-row pages, read by the fixed helper after a CHECKPOINT.
pub(crate) fn read_pages(c: &mut Client) -> Result<Vec<Page>, Error> {
    c.run(crate::sql::reg::CHECKPOINT).map_err(rejected)?;
    helper_pages(c)
}

/// The helper's pages (the map pair's page rows, as the caller's snapshot sees them).
fn helper_pages(c: &mut impl Exec) -> Result<Vec<Page>, Error> {
    let rows = c
        .rows(crate::sql::reg::HEAP_ROW_PAGES, &[])
        .map_err(rejected)?;
    rows.iter()
        .map(|r| {
            let fields = [r.get(1), r.get(2), r.get(3), r.get(4)];
            Page::from_helper(r.get(0), fields, r.get(5), r.get::<_, &[u8]>(6))
        })
        .collect()
}

/// `MAXALIGN` of the smallest pool `pg_class` tuple other than a slot heap row (slot keys, mutable, holding and
/// pair heaps and indexes).
fn min_later(c: &mut impl Exec) -> Result<u16, Error> {
    let n: i32 = c
        .row(crate::sql::reg::MIN_LATER, &[])
        .map_err(rejected)?
        .get(0);
    facts::maxalign(u16::try_from(n).map_err(rejected)?).ok_or(Error::Rejected)
}

/// Every slot row's `pg_column_size` equals its raw line-pointer length, which validates `min_later`'s measure.
fn row_lengths_match(c: &mut impl Exec, pages: &[Page], slots: &Slots) -> Result<bool, Error> {
    let r = c
        .row(crate::sql::reg::SLOT_ROW_LENGTHS, &[])
        .map_err(rejected)?;
    let (min, max): (i32, i32) = (r.get(0), r.get(1));
    let by_blk: BTreeMap<u32, &Page> = pages.iter().map(|p| (p.blk, p)).collect();
    Ok(min == max
        && slots.values().all(|(blk, off)| {
            by_blk
                .get(blk)
                .and_then(|p| p.item(*off))
                .is_some_and(|it| i32::from(it.len) == min)
        }))
}

/// FRESH-C4A-03 (design 5.1): raw L right after CREATE and before the repair-capable catalog VACUUM, with the same
/// rules as the binding check after bootstrap (`facts::check_pages`: no dead or foreign item, redirect or prune hint,
/// and the residual rule; slot row lengths equal their line pointers). The fixed helper reads only the map pair's
/// page rows, so the slot pages are listed in `map_a` inside one transaction that is rolled back: the map is
/// unchanged (and `canonical_start` truncates it anyway). Any finding refuses the bootstrap.
fn observe_before_vacuum(c: &mut Client) -> Result<(), Error> {
    let slots = slot_ctids(c)?;
    let pages: BTreeSet<i32> = slots
        .values()
        .map(|(blk, _)| i32::try_from(*blk).map_err(rejected))
        .collect::<Result<_, _>>()?;
    let pages: Vec<i32> = pages.into_iter().collect();
    c.run(crate::sql::reg::CHECKPOINT).map_err(rejected)?;
    let mut tx = c.transaction().map_err(rejected)?;
    tx.exec(crate::sql::reg::INITIAL_MAP_PAGES, &[&pages])
        .map_err(rejected)?;
    let raw = helper_pages(&mut tx)?;
    let visible = rows_on(&mut tx, &pages)?;
    let min_later = min_later(&mut tx)?;
    let lengths = row_lengths_match(&mut tx, &raw, &slots)?;
    // Dropping the transaction rolls the page rows back.
    drop(tx);
    let observed: BTreeSet<u32> = raw.iter().map(|pg| pg.blk).collect();
    let listed = pages
        .iter()
        .all(|b| u32::try_from(*b).is_ok_and(|b| observed.contains(&b)));
    if listed && lengths && facts::check_pages(&raw, &visible, min_later).clean() {
        Ok(())
    } else {
        Err(Error::Rejected)
    }
}

/// Design 3.1 steps 1-5. Production passes `PAD_LEN` and `fill = true`. The labelled refusal fixtures pass another
/// pad (refused by the closed schema's exact reloptions), skip the last-page fill (refused by L's residual rule) or
/// leave a dead slot `pg_class` row version before the catalog VACUUM (refused by the pre-vacuum observation).
pub(crate) fn bootstrap(
    c: &mut Client,
    now: crate::round::clock::Stamp,
    pad_len: u16,
    fill: bool,
    dead_before_vacuum: bool,
) -> Result<(), Error> {
    c.run(SCHEMA).map_err(rejected)?;
    let p = create_slots(c, fill)?;
    create_later(c, p, pad_len)?;
    if dead_before_vacuum {
        c.run(sql::fixture_dead_row()).map_err(rejected)?;
    }
    observe_before_vacuum(c)?;
    canonical_start(c, p)?;
    let slots = slot_ctids(c)?;
    if u32::try_from(slots.len()).ok() != Some(p) {
        return Err(Error::Rejected);
    }
    startup::write_initial(c, &slots, now)?;
    let pages = read_pages(c)?;
    let blocks: Vec<i32> = pages
        .iter()
        .map(|pg| i32::try_from(pg.blk).map_err(rejected))
        .collect::<Result<_, _>>()?;
    let min_later = min_later(c)?;
    let report = facts::check_pages(&pages, &rows_on(c, &blocks)?, min_later);
    // Design 3.1 step 5: bootstrap refuses unless every heap-row page satisfies L.
    if !report.clean() || !row_lengths_match(c, &pages, &slots)? {
        return Err(Error::Rejected);
    }
    let header = Header {
        p,
        min_later,
        max_residual: pages
            .iter()
            .map(Page::residual)
            .max()
            .ok_or(Error::Rejected)?,
        pad: pad_len,
    };
    startup::record_facts(c, &header, &pages)
}

#[cfg(test)]
mod tests;
