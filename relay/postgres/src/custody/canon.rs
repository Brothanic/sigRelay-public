//! The canonicalize block (catalog design 3.3, 3.7): Td, Tr, Tv, post-check, Tm. A slot that expired (window end
//! ≤ `n`), a RETIRING slot, or the FREE head owed one at startup (C8TWIN-D2) runs the whole sequence from Td, as a new
//! block; it is never resumed mid-sequence. Any failure leaves the map unchanged (the slot keeps its state) and
//! the next attempt re-enters from Td. The block's catalog VACUUM, tripwire and re-anchor are the caller's
//! (`maintenance`), inside the same exclusive hold.
use super::*;
use crate::round::canon::{self as rules, ReindexCheck};

/// Td: `DELETE` everything, insert and delete one fixed sentinel row, in one transaction (the sentinel gives Tv a
/// page to truncate even for an empty slot, so its lock XID is taken on every path).
fn td(c: &mut Client, a: Authority, slot: u32, state: SlotState) -> Result<i16, Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    let role = map::check_release(&mut tx, a, slot, state)?;
    tx.run(sql::slot_clear(slot)).map_err(rejected)?;
    tx.commit().map_err(rejected)?;
    Ok(role)
}

/// Whether another backend holds an `xmin` or an XID (the fixed helper; the block session itself is exempt).
fn foreign_snapshot(c: &mut impl Exec) -> Result<bool, Error> {
    let rows = c
        .rows(crate::sql::reg::BACKEND_SAMPLE, &[])
        .map_err(rejected)?;
    Ok(rows
        .iter()
        .any(|r| !r.get::<_, bool>(6) && (r.get::<_, bool>(4) || r.get::<_, bool>(5))))
}

fn one(c: &mut impl Exec, slot: u32) -> Result<rules::SlotObservation, Error> {
    observe(c, &[slot])?.remove(&slot).ok_or(Error::Rejected)
}

/// Tr, the guarded REINDEX (Rule V, 3.2): under the slot's ACCESS EXCLUSIVE lock in one transaction, zero live
/// rows, no other backend with an `xmin` or XID, and the index row exactly (1, 0) or (0, −1); then `REINDEX TABLE`,
/// and the new index is exactly its metapage. The build is serial (CANON-128): from a heap of
/// `min_parallel_table_scan_size` (8 MB) PostgreSQL would plan a parallel build, whose participants always write a
/// temporary tape (`tuplesort.c` "Parallel workers must still dump out tuples to tape"), and the maintenance role's
/// `temp_file_limit = 0` refuses it. A serial build of the proved-empty spool stays in memory.
fn tr(c: &mut Client, slot: u32) -> Result<(), Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(sql::slot_lock(slot)).map_err(rejected)?;
    let live_rows: bool = tx.row(sql::slot_live(slot), &[]).map_err(rejected)?.get(0);
    let check = ReindexCheck {
        live_rows,
        foreign_snapshot: foreign_snapshot(&mut tx)?,
        index: one(&mut tx, slot)?.index,
    };
    rules::reindex_precondition(&check)
        .inspect_err(|_| {
            crate::defect::refused(if check.live_rows {
                "tr:live_rows"
            } else if check.foreign_snapshot {
                "tr:foreign_snapshot"
            } else {
                "tr:index_row_not_reset"
            })
        })
        .map_err(rejected)?;
    tx.run(crate::sql::reg::SERIAL_INDEX_BUILD)
        .map_err(rejected)?;
    tx.run_exception(&sql::guarded_reindex(slot))
        .map_err(rejected)?;
    if one(&mut tx, slot)?.index_bytes != rules::EMPTY_INDEX_BYTES {
        return Err(Error::Rejected);
    }
    crate::crash::point("canon.in_Tr")?;
    tx.commit().map_err(rejected)
}

fn next_xid(c: &mut Client) -> Result<i64, Error> {
    c.row(crate::sql::reg::NEXT_XID, &[])
        .map_err(rejected)
        .map(|r| r.get(0))
}

/// A labelled one-shot test hook (`test-hooks` builds only): run on this thread between Tv's two `N` samples
/// (C5A-SOL-R2-05: a foreign XID between them must be refused by the exact one-XID check).
#[cfg(feature = "test-hooks")]
thread_local! {
    static TV_HOOK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}
/// Labelled test fixture (`test-hooks`): set the one-shot Tv hook for maintenance run on this thread.
#[cfg(feature = "test-hooks")]
pub fn set_tv_hook(f: Option<Box<dyn FnOnce()>>) {
    TV_HOOK.with(|h| *h.borrow_mut() = f);
}
#[cfg(feature = "test-hooks")]
fn run_tv_hook() {
    if let Some(f) = TV_HOOK.with(|h| h.borrow_mut().take()) {
        f();
    }
}
#[cfg(not(feature = "test-hooks"))]
fn run_tv_hook() {}

// A labelled one-shot test fault (`test-hooks` builds only, B3-opus-03): the next Tv on this thread does not run its
// VACUUM, as a VACUUM that does not attempt truncation (design 3.7: failsafe, or a nonempty last page). It takes no
// truncation-lock XID and leaves the heap, so the block fails its post-check. PostgreSQL 18.6 assigns the lock XID
// before it even tries the conditional truncation lock (`lock.c` 967-974), so a held lock cannot produce this case.
#[cfg(feature = "test-hooks")]
thread_local! {
    static TV_SKIP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Labelled test fixture (`test-hooks`): skip the VACUUM of the next Tv run on this thread (see `TV_SKIP`).
#[cfg(feature = "test-hooks")]
pub fn skip_next_tv_vacuum() {
    TV_SKIP.with(|s| s.set(true));
}
#[cfg(feature = "test-hooks")]
fn tv_vacuum_skipped() -> bool {
    TV_SKIP.with(|s| s.replace(false))
}
#[cfg(not(feature = "test-hooks"))]
fn tv_vacuum_skipped() -> bool {
    false
}

/// Tv: the truncating VACUUM, which must take exactly its one lock XID; then the post-check of the exact FREE state.
fn tv(c: &mut Client, slot: u32) -> Result<(), Error> {
    let before = next_xid(c)?;
    run_tv_hook();
    if !tv_vacuum_skipped() {
        c.run(sql::slot_vacuum(slot)).map_err(rejected)?;
    }
    let after = next_xid(c)?;
    let used = after
        .checked_sub(before)
        .and_then(|d| u64::try_from(d).ok())
        .ok_or(Error::Rejected)?;
    // C5b: Tv's truncation-lock XID is a positioned XID taken outside a transaction (design 3.3, `c_b` = 4).
    c.account(used);
    if used == 0 {
        // B3-opus-03 (design 3.7): no lock XID, so truncation was never attempted (the failsafe, or too small an empty
        // suffix, for example a nonempty last page). A refused truncation lock still takes its XID: PostgreSQL assigns
        // it before the conditional attempt (18.6 `lock.c` 967-974), so that case fails only the post-check below.
        // The block's XID count is not its design `c_b`, which check 5 flags (the fixed alarm; no further positioned
        // block of the attempt). A foreign XID between the samples (2) stays counted and aligned (C5A-SOL-R2-05).
        c.mismatch();
    }
    crate::crash::point("canon.after_Tv")?;
    rules::tv_truncated(used).map_err(rejected)?;
    rules::post_check(&one(c, slot)?).map_err(rejected)?;
    crate::crash::point("canon.after_postcheck")
}

/// The statements of one canonicalize block for `slot`, up to and including Tm. On success the in-memory map,
/// index and counter follow (after Tm's commit, still under the exclusive gate). `at` is left holding the fixed
/// label of the step that ran last (diagnostics: no data).
pub(crate) fn canonicalize_traced(
    c: &mut Client,
    shared: &Shared,
    slot: u32,
    at: &mut &'static str,
) -> Result<(), Error> {
    *at = "canon:plan";
    let (authority, state, q) = shared.with(|live| {
        let state = live.pool.state(slot).ok_or(Error::Rejected)?;
        if matches!(state, SlotState::Free(_)) && live.pool.free_head() != Some(slot) {
            return Err(Error::Rejected);
        }
        let mut next = live.pool.clone();
        Ok((live.authority, state, next.release(slot).map_err(rejected)?))
    })?;
    crate::crash::point("canon.before_Td")?;
    // CAPMOVE-D3: from here Td was attempted (`td_attempted`), even if its transaction then rolls back: an aborted Td
    // still leaves its sentinel tuple and key entry until a Tv succeeds.
    *at = "canon:td";
    let role = td(c, authority, slot, state)?;
    crate::crash::point("canon.after_Td")?;
    *at = "canon:tr";
    tr(c, slot)?;
    crate::crash::point("canon.after_Tr")?;
    *at = "canon:tv";
    tv(c, slot)?;
    *at = "canon:tm";
    map::release(c, authority, slot, q, role)?;
    *at = "canon:memory";
    shared.with_mut(|live| {
        if live.pool.release(slot).map_err(rejected)? != q {
            return Err(Error::Rejected);
        }
        live.index
            .lock()
            .map_err(|_| Error::Disconnected)?
            .drop_slot(slot);
        let counter = live
            .counters
            .get_mut(usize::try_from(slot).map_err(rejected)?)
            .ok_or(Error::Rejected)?;
        *counter = crate::capacity::Counter::start(0);
        Ok(())
    })?;
    // C6: after Tm's commit and the in-memory map (an injected failure here leaves memory equal to the map).
    crate::crash::point("canon.after_Tm")
}

/// CAPMOVE-D3 (B1-opus-01, B3-opus-01): whether a canonicalize block whose last step label (from
/// [`canonicalize_traced`]) is `at` called Td. Only such a block can retain a dead sentinel, so only it counts toward
/// `capacity::CANON_RETRIES`; a block refused before Td (its gate, alignment, backend check, a failed XID plan, the
/// plan step) neither counts nor ends the streak. The caller's `canon:block_epilogue` (the sequence succeeded, so a
/// failure came from the block's epilogue) is not listed either: by then the release is published and the slot
/// retains nothing, so the caller ends the streak (`released`) before it would ask (TV-FREEZE E5-opus-02).
pub(crate) fn td_attempted(at: &str) -> bool {
    matches!(
        at,
        "canon:td" | "canon:tr" | "canon:tv" | "canon:tm" | "canon:memory"
    )
}

/// C8TWIN-D2 (C8D2-ASTRA-02): the FIFO head once every RETIRING slot of `pool` is released in item 0's order (each
/// goes to the FIFO tail at its Tm). With no FREE slot and one RETIRING slot this is that slot. Chosen from the map
/// alone; `None` when no slot can be FREE after the completions.
pub(crate) fn head_after_retiring(pool: &Pool) -> Result<Option<u32>, Error> {
    let mut after = pool.clone();
    let retiring: Vec<u32> = after.retiring().collect();
    for slot in retiring {
        after.release(slot).map_err(rejected)?;
    }
    Ok(after.free_head())
}

/// In-flight completions (work-list item 0, 3.3/3.7): every outstanding RETIRING slot (the old slot of a move whose
/// canonicalization did not finish; at most one per key, several only after earlier failed cleanups), then at most
/// one head canonicalization (marked `true`): FIX-A's recorded slot, which must still be the FREE head (anything else
/// refuses: it is never canonicalized as a head while it holds another role), or else, under the startup obligation
/// (C8TWIN-D2), [`head_after_retiring`]. The executor checks the head's identity again before its block.
pub(crate) fn inflight(
    shared: &Shared,
    dirty_head: Option<u32>,
    startup_head: bool,
) -> Result<Vec<(u32, bool)>, Error> {
    shared.with(|live| {
        let mut out: Vec<(u32, bool)> = live.pool.retiring().map(|s| (s, false)).collect();
        if let Some(slot) = dirty_head {
            if live.pool.free_head() != Some(slot) {
                return Err(Error::Rejected);
            }
            out.push((slot, true));
        } else if startup_head {
            if let Some(slot) = head_after_retiring(&live.pool)? {
                out.push((slot, true));
            }
        }
        Ok(out)
    })
}

/// Expiry canonicalizations (work-list item 2, 3.3): ACTIVE windows with end ≤ `n`, by (end, class).
pub(crate) fn expired(shared: &Shared, n: i64) -> Result<Vec<u32>, Error> {
    shared.with(|live| {
        let mut expired = Vec::new();
        for ((class, w), slot) in live.pool.active() {
            let end = worklist::window_end(w).map_err(rejected)?;
            if end <= n {
                expired.push((end, class, slot));
            }
        }
        expired.sort_unstable();
        Ok(expired.into_iter().map(|(_, _, s)| s).collect())
    })
}
