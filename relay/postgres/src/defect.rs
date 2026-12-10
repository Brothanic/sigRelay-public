//! META042 C7b: the design's injected defects (catalog design 5.2, "one test-only switch each") for the twin oracle's
//! sensitivity self-tests (`tests/oracle_defects.rs`). Each switch removes or delays one step of the production
//! mechanism so the oracle must refuse at the stated check.
//!
//! The switches exist only in `test-hooks` builds (this crate's own tests). A production build has only the constant
//! `false` [`on`], so no production behaviour depends on this module. Switches are thread-local: both twins run their
//! maintenance on the test's thread, so one setting applies to both (identical builds, design 5.2).
//!
//! Defects that are traffic or harness actions (2's storage change, 3, 4, 6, 10, 13–15) need no switch here; the
//! harness performs them. Defect 9 is withdrawn (owner LSN exception).

/// One injected defect of the production mechanism (design 5.2 table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defect {
    /// Defect 1: blocks run unpositioned (no pre-burn, reservation, burn or XID checks; step 7 is skipped with them).
    NoAlign,
    /// Defect 2 (with the harness's EXTERNAL column): the storage inventory (`schema_bad()`) and the L facts checks
    /// (R1a, the online tripwire and the per-round raw check) are not run, so the changed slot is accepted.
    NoStorageChecks,
    /// Defect 5: Td deletes without inserting and deleting the sentinel row.
    NoSentinel,
    /// Defect 7: no per-block catalog VACUUM (the 3.5 epilogue).
    NoBlockVacuum,
    /// Defect 7 (d7c): the round-end catalog quiesce (item 7) is also skipped.
    NoQuiesce,
    /// Defect 8: the asserted freeze-age settings are not checked and the XID age stop is off, so a lowered
    /// `autovacuum_freeze_max_age` forces anti-wraparound autovacuum workers.
    ForcedAutovacuum,
    /// Defect 8, second stage: the per-block backend and worker check is not run.
    NoBackendCheck,
    /// Defect 11: expiry canonicalization (item 2) is delayed one round beyond `R_res`: its expiry set is computed
    /// at `n − (R_res + W)`, so a window is canonicalized only after its deadline `end + R_res` has passed.
    LateExpiry,
    /// Defect 12: frontier moves of the windows of retention class `.0` (milliseconds) are skipped; the harness gives
    /// that class only an aborted admission.
    SkipMoves(i64),
}

#[cfg(feature = "test-hooks")]
thread_local! {
    static ACTIVE: std::cell::RefCell<Vec<Defect>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Labelled test fixture (`test-hooks`): the defects active for maintenance run on this thread (empty clears).
#[cfg(feature = "test-hooks")]
pub fn set(defects: &[Defect]) {
    ACTIVE.with(|a| *a.borrow_mut() = defects.to_vec());
}

/// Whether `d` is active on this thread.
#[cfg(feature = "test-hooks")]
pub(crate) fn on(d: Defect) -> bool {
    ACTIVE.with(|a| a.borrow().contains(&d))
}

/// Production builds: no defect can be active.
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn on(_: Defect) -> bool {
    false
}

#[cfg(feature = "test-hooks")]
thread_local! {
    static REFUSAL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// META042 C7b ASTRA-08 (`test-hooks`): the guard that refused last on this thread (a fixed label), so a self-test can
/// tell the intended precondition from another error in the same step. Cleared by [`clear_refusal`].
#[cfg(feature = "test-hooks")]
pub fn last_refusal() -> Option<&'static str> {
    REFUSAL.with(std::cell::Cell::get)
}

/// Labelled test fixture (`test-hooks`): forget the last refusal on this thread.
#[cfg(feature = "test-hooks")]
pub fn clear_refusal() {
    REFUSAL.with(|r| r.set(None));
}

/// Note that guard `label` refused (no effect in production builds).
#[cfg(feature = "test-hooks")]
pub(crate) fn refused(label: &'static str) {
    REFUSAL.with(|r| r.set(Some(label)));
}
#[cfg(not(feature = "test-hooks"))]
pub(crate) fn refused(_: &'static str) {}

/// The retention class whose frontier moves defect 12 skips, if active.
#[cfg(feature = "test-hooks")]
pub(crate) fn skipped_moves() -> Option<i64> {
    ACTIVE.with(|a| {
        a.borrow().iter().find_map(|d| match d {
            Defect::SkipMoves(r) => Some(*r),
            _ => None,
        })
    })
}

#[cfg(not(feature = "test-hooks"))]
pub(crate) fn skipped_moves() -> Option<i64> {
    None
}
