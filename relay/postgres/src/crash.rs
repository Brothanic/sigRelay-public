//! META042 C6: named crash and injection points of the recovery path (catalog design 3.8, 5.3), for this crate's own
//! tests and for C8's crash and failure matrix.
//!
//! A point is a fixed `&'static str` label at a commit boundary (or just before one) of a block, a record write or a
//! startup step. In a `test-hooks` build a test installs one hook per thread ([`set_hook`]); maintenance calls it at
//! every point it passes, on the thread that runs maintenance. The hook decides what happens there: it may stop the
//! cluster with `-m immediate` (a crash: the next statement fails and the in-flight outcome is whatever the engine
//! made durable), record the point (a trace), or do nothing. Returning [`Act::Fail`] makes the caller fail at that
//! point without touching the engine (an in-process failure without restart). A production build has only the no-op
//! [`point`] and no way to install a hook.
//!
//! Points carry no identifiers, payloads or SQL. The full list is [`POINTS`].
use sigrelay_relay_interface::Error;

/// What the code at a point does after the hook returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Continue (a crash hook has already stopped the engine, so the next statement fails).
    Go,
    /// Fail here with `Error::Rejected`, as an injected in-process failure.
    Fail,
}

/// Recovery points in startup and round order (mutable and pair points per table, including failure-only points).
pub const POINTS: &[&str] = &[
    // Startup (3.6): after R1a's read-only validation, after R1b's miss write and its baseline write (CLOCK), after
    // the R2 stale-pair Q3 blocks.
    "startup.after_r1a",
    "r1b.after_miss",
    "r1b.baseline_before_commit",
    "r1b.after_baseline",
    // The tick's sweep (CLOCK-D4: the startup's initial sweep is admitted like R1b's writes).
    "sweep.before_commit",
    "sweep.after_commit",
    "r2.after_stale_record_q3",
    "r2.after_stale_map_q3",
    // Positioned blocks (3.4): before the segment-start pre-burn, after it (before the gate), right after the
    // reservation commits (before the in-gate burn), and after the burn reached t_i.
    "segment.before_preburn",
    "segment.after_preburn",
    "reserve.after_commit",
    "burn.after",
    // The per-block catalog VACUUM of a versioning block (3.5 failure epilogue).
    "block.before_catalog_vacuum",
    // Mutable phase-marker rebuilds: after each phase commits (3.6).
    "mutable.devices.phase1",
    "mutable.devices.phase2",
    "mutable.devices.phase3",
    "mutable.devices.phase4",
    "mutable.devices.phase5",
    "mutable.directions.phase1",
    "mutable.directions.phase2",
    "mutable.directions.phase3",
    "mutable.directions.phase4",
    "mutable.directions.phase5",
    "mutable.entitlements.phase1",
    "mutable.entitlements.phase2",
    "mutable.entitlements.phase3",
    "mutable.entitlements.phase4",
    "mutable.entitlements.phase5",
    "mutable.replay.phase1",
    "mutable.replay.phase2",
    "mutable.replay.phase3",
    "mutable.replay.phase4",
    "mutable.replay.phase5",
    "mutable.bootstrap_releases.phase1",
    "mutable.bootstrap_releases.phase2",
    "mutable.bootstrap_releases.phase3",
    "mutable.bootstrap_releases.phase4",
    "mutable.bootstrap_releases.phase5",
    // Canonicalization (3.7) and a move's T1 (3.3).
    "move.in_T1",
    "move.commit_result",
    "move.destination_allocation",
    "move.after_T1",
    "move.after_failed_block",
    "canon.before_Td",
    "canon.after_Td",
    "canon.in_Tr",
    "canon.after_Tr",
    "canon.after_Tv",
    "canon.after_postcheck",
    "canon.after_Tm",
    // Pair rebuilds (3.6).
    "mappair.after_Q1",
    "mappair.after_Q2",
    "mappair.after_Q3",
    "roundpair.after_Q1",
    "roundpair.after_Q2",
    "roundpair.after_Q3",
    // Record writes (accepted 2.1).
    "miss.after_commit",
    "final.before_commit",
    "final.after_commit",
    // Test-only fault injection, not a phase marker: a replay recovery count mismatch before the phase-4 marker write.
    // Outside the `mutable.` namespace, which recovery checks read as the next phase to resume.
    "fault.replay_recovery_counts",
];

/// The point after phase `phase` (1–5) of mutable table `table` (an index into `crate::REWRITE`).
pub(crate) fn mutable_phase(table: usize, phase: u8) -> &'static str {
    let first = POINTS
        .iter()
        .position(|p| *p == "mutable.devices.phase1")
        .unwrap_or(0);
    let i = table
        .checked_mul(5)
        .and_then(|i| i.checked_add(usize::from(phase)))
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| first.checked_add(i));
    match (phase, i.and_then(|i| POINTS.get(i))) {
        (1..=5, Some(p)) if table < crate::REWRITE.len() => p,
        _ => "mutable.unknown",
    }
}

/// A labelled crash hook (`test-hooks` builds only): called with every point maintenance passes on this thread.
#[cfg(feature = "test-hooks")]
pub type Hook = Box<dyn FnMut(&'static str) -> Act>;

#[cfg(feature = "test-hooks")]
thread_local! {
    static HOOK: std::cell::RefCell<Option<Hook>> = const { std::cell::RefCell::new(None) };
}

/// Labelled test fixture (`test-hooks`): install (or clear) the crash hook for maintenance run on this thread.
#[cfg(feature = "test-hooks")]
pub fn set_hook(f: Option<Hook>) {
    HOOK.with(|h| *h.borrow_mut() = f);
}

/// Pass point `name`: the hook's verdict (always `Go` in production builds).
#[cfg(feature = "test-hooks")]
pub(crate) fn point(name: &'static str) -> Result<(), Error> {
    debug_assert!(POINTS.contains(&name), "unlisted crash point");
    // The hook is taken out while it runs, so a hook that itself drives maintenance cannot re-enter it.
    let hook = HOOK.with(|h| h.borrow_mut().take());
    let Some(mut f) = hook else {
        return Ok(());
    };
    let act = f(name);
    HOOK.with(|h| {
        let mut h = h.borrow_mut();
        if h.is_none() {
            *h = Some(f);
        }
    });
    match act {
        Act::Go => Ok(()),
        Act::Fail => Err(Error::Rejected),
    }
}
#[cfg(not(feature = "test-hooks"))]
#[inline(always)]
pub(crate) fn point(_: &'static str) -> Result<(), Error> {
    Ok(())
}

/// META042 C7b: a WAL attribution mark (`test-hooks` builds only), for the twin oracle's crash provenance (design 5.2:
/// each classified page names the maintenance block or freeze whose LSN range holds its image). Not a crash point: it
/// is not in [`POINTS`] and has its own hook, so crash matrices over `POINTS` are unchanged. Maintenance passes
/// `block.start` once a block has passed its gate, alignment and backend checks and before any of its statements,
/// `block.end` after its epilogue (VACUUM, tripwire, re-anchor), and `data_freeze.start`/`.end` around item 6.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub kind: &'static str,
    /// The round attempt counter (`PoolStats::attempts`) when the mark was passed.
    pub attempt: u64,
    /// The block's XID position `t_i`, if positioned.
    pub target: Option<u64>,
}

/// A labelled mark hook (`test-hooks` builds only).
#[cfg(feature = "test-hooks")]
pub type MarkHook = Box<dyn FnMut(Mark)>;

#[cfg(feature = "test-hooks")]
thread_local! {
    static MARK_HOOK: std::cell::RefCell<Option<MarkHook>> = const { std::cell::RefCell::new(None) };
    static ACTIVE: std::cell::Cell<Option<(u64, Option<u64>)>> = const { std::cell::Cell::new(None) };
}

/// META042 C7b ASTRA-03 (`test-hooks`): the block running on this thread now, as `(attempt, position)`: set at
/// `block.start`, cleared at `block.end`, whether or not a mark hook is installed. A crash hook reads it at the named
/// point, so the interrupted block is bound where the crash happens, not inferred from recorded marks.
#[cfg(feature = "test-hooks")]
pub fn active_block() -> Option<(u64, Option<u64>)> {
    ACTIVE.with(std::cell::Cell::get)
}

/// Labelled test fixture (`test-hooks`): install (or clear) the mark hook for maintenance run on this thread.
#[cfg(feature = "test-hooks")]
pub fn set_mark_hook(f: Option<MarkHook>) {
    MARK_HOOK.with(|h| *h.borrow_mut() = f);
}

/// Pass a mark (no effect without a hook, and none in production builds).
#[cfg(feature = "test-hooks")]
pub(crate) fn mark(kind: &'static str, attempt: u64, target: Option<u64>) {
    match kind {
        "block.start" => ACTIVE.with(|a| a.set(Some((attempt, target)))),
        "block.end" => ACTIVE.with(|a| a.set(None)),
        _ => {}
    }
    let hook = MARK_HOOK.with(|h| h.borrow_mut().take());
    if let Some(mut f) = hook {
        f(Mark {
            kind,
            attempt,
            target,
        });
        MARK_HOOK.with(|h| {
            let mut h = h.borrow_mut();
            if h.is_none() {
                *h = Some(f);
            }
        });
    }
}
#[cfg(not(feature = "test-hooks"))]
#[inline(always)]
pub(crate) fn mark(_: &'static str, _: u64, _: Option<u64>) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn points_are_unique_and_mutable_phases_resolve_in_order() {
        let set: std::collections::BTreeSet<_> = POINTS.iter().collect();
        assert_eq!(set.len(), POINTS.len());
        for (t, name) in crate::REWRITE.iter().enumerate() {
            for p in 1..=5u8 {
                assert_eq!(
                    mutable_phase(t, p),
                    format!("mutable.{name}.phase{p}").as_str()
                );
            }
        }
        assert_eq!(mutable_phase(0, 0), "mutable.unknown");
        assert_eq!(mutable_phase(4, 1), "mutable.bootstrap_releases.phase1");
        assert_eq!(mutable_phase(5, 1), "mutable.unknown");
    }
}
