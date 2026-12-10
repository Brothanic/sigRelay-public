//! META042 C5a: the round attempt in the full work-list order of catalog design 3.3, under the round deadline.
//!
//! 0. in-flight completions: a mutable-rebuild marker resume, then RETIRING slots and the owed FREE head (C8TWIN-D2);
//! 1. mutable phase-marker rebuilds in the accepted lock order (`crate::REWRITE`);
//! 2. expiry canonicalizations (windows with end ≤ `n`, by (end, class));
//! 3. frontier moves by (class, window): T1, then canonicalization of the old slot;
//! 4. the map pair with the round's assignments (rebuilt every round);
//! 5. free freezes (blocks of up to 1,000 FREE slots);
//! 6. data-slot freezes of every ACTIVE and RETIRING slot, outside the gate (decision C5B-D2);
//! 7. catalog quiesce;
//! 8. accepted steps 7-9 (WAL retirement, the MultiXact/subtransaction inventory) and the per-round raw L check,
//!    then `E_verify`;
//! 9. the record pair;
//! 10. the final record transaction (anchor, baseline, `exp_cov_t`, once-only miss evaluation at `E_verify`).
//!
//! The miss write runs before every item until `E_verify` (accepted 2.1 rule 1). Blocks stay unaligned (C5b).
use super::record::{self, Anchor, Final};
use super::*;
use crate::custody::{self, canon, map, Shared};
use crate::round::clock::{self, Reading, Stamp};
use crate::round::marker;
use crate::round::worklist::{self, Key};

/// Record the first failing work-list step's fixed label (diagnostics only: no identifiers or data), then keep the
/// error as `keep_error` does.
macro_rules! step {
    ($self:ident, $result:ident, $label:expr, $e:expr) => {{
        let r = $e;
        let r = $self.note($label, r);
        keep_error(&mut $result, r);
    }};
}
pub(super) use step;

/// A failed mutable block that leaves the marker set is retried immediately, at most this often (design 3.6).
const MARKER_RETRIES: u32 = 2;
/// Off-frontier ACTIVE slots per data-slot freeze statement (outside the gate).
const DATA_FREEZE_BATCH: usize = 500;

/// Labelled test fault injection (`test-hooks` builds only, as C4B-SOL-02). Production builds have no way to set one.
#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inject {
    /// Fail a mutable-rebuild block before phase `phase` of table `table` (a `crate::REWRITE` index) runs, every
    /// time, until cleared (the durable marker stays at `phase − 1`).
    BeforePhase { table: usize, phase: u8 },
    /// Fail one frontier move's block right after its T1 commits (the old slot stays RETIRING); fires once.
    AfterMove,
    /// Fail every canonicalize block (item 0, expiry, and a move's old slot) before Td, until cleared.
    FailCanonicalize,
    /// Before frontier move number `index` (0-based) of the round: advance `E` past the anchor deadline `D` (time
    /// passed during the previous block), run the between-operation miss check, then stop the attempt there (as a
    /// crash at that point would); fires once (C5A-SOL-03).
    CrossBeforeMove { index: usize },
    /// CLOCK (C6 round 2): latch an operator state (the background-worker refusal) right after R1b's miss step, so
    /// the startup baseline write meets a latched state; fires once. No supported path latches one there (R0 clears
    /// the latch, R1b's blocks are not versioning, and the worker latch needs three refused blocks).
    LatchBeforeBaseline,
    /// E1-opus-02: the next tick's read of the effective `restart_after_crash` fails as a statement error on a live
    /// connection would (a cancel or a timeout), without running it; fires once.
    FailRestartRead,
}

/// Where a labelled fault callback runs (exported only in `test-hooks` builds; production never sets a callback).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaultPoint {
    /// An injected mutable-phase fault fired: inside the exclusive hold, before the block returns.
    InsideHold,
    /// The failed block has returned and released the gate; maintenance has not continued yet.
    AfterRelease,
}

/// A labelled callback run at both fault points of the next injected mutable-phase fault (the C5A-SOL-01 release
/// regression queues a serving caller inside the hold and holds maintenance after the release until it is done).
#[cfg(feature = "test-hooks")]
pub type OnFault = std::sync::Arc<dyn Fn(FaultPoint) + Send + Sync>;
/// Production builds: no callback can exist (the type is only named by the always-`None` fault check).
#[cfg(not(feature = "test-hooks"))]
type OnFault = fn(FaultPoint);

/// Test view of the round record (no identifiers; `test-hooks` builds only).
#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordView {
    pub gen: i64,
    pub seq: i64,
    pub missed: i64,
    pub missed_seq: i64,
    /// The durable marker as `(mrb_table, mrb_phase)` (`(0, 0)` for none).
    pub marker: (i16, i16),
    /// The anchor's cut in relay time and `exp_cov_t`.
    pub cov_t: i64,
    pub exp_cov_t: i64,
}

impl Maintenance {
    pub(super) fn anchor(&self) -> Result<&Anchor, Error> {
        self.anchor.as_ref().ok_or(Error::Rejected)
    }
    fn reading(&self) -> Result<Reading, Error> {
        self.clocks.reading()
    }
    /// Keep the first failing step's label of this cycle (diagnostics).
    pub(super) fn note(&mut self, label: &'static str, r: Result<(), Error>) -> Result<(), Error> {
        self.noted(label, r)
    }
    /// `note` for a step that returns a value (B3-opus-05: the attempt's planning steps).
    fn noted<T>(&mut self, label: &'static str, r: Result<T, Error>) -> Result<T, Error> {
        if r.is_err() && self.failed_step.is_none() {
            self.failed_step = Some(label);
        }
        r
    }
    /// The first failing step of the last cycle, as a fixed label (`test-hooks`; diagnostics without data).
    #[cfg(feature = "test-hooks")]
    pub fn failed_step(&self) -> Option<&'static str> {
        self.failed_step
    }
    /// Labelled test fixture (`test-hooks`): advance this maintenance's elapsed clock `E` by `ms` (deadline and
    /// permit tests).
    #[cfg(feature = "test-hooks")]
    pub fn advance_elapsed(&mut self, ms: i64) {
        self.clocks.advance(ms);
    }
    /// Test view (`test-hooks`, CLOCK): one read of relay time through the installed baseline (or the labelled test
    /// relay clock), as serving reads it.
    #[cfg(feature = "test-hooks")]
    pub fn relay_time(&self) -> Result<i64, Error> {
        self.clocks.relay_time()
    }
    /// Test view (`test-hooks`, CLOCK): a relay-time reader for other threads.
    #[cfg(feature = "test-hooks")]
    pub fn relay_time_reader(&self) -> RelayTime {
        host::RelayTime(self.clocks.clone())
    }
    /// Test view (`test-hooks`, CLOCK item 3): the last attempt's `(c, n, T_max)`; its frontier is
    /// `[c, min(n, T_max)]`.
    #[cfg(feature = "test-hooks")]
    pub fn last_frontier(&self) -> Option<(i64, i64, i64)> {
        self.frontier
    }
    /// Labelled test fixture (`test-hooks`): inject one fault (see [`Inject`]).
    #[cfg(feature = "test-hooks")]
    pub fn inject(&mut self, fault: Option<Inject>) {
        self.inject = fault;
    }
    /// Labelled test fixture (`test-hooks`): run `f` once, when the next injected mutable-phase fault fires.
    #[cfg(feature = "test-hooks")]
    pub fn on_fault(&mut self, f: Option<OnFault>) {
        self.on_fault = f;
    }
    /// The phase fault for `(table, phase)` and the one-shot callback to run with it.
    #[cfg(feature = "test-hooks")]
    fn fault_before_phase(&mut self, table: usize, phase: u8) -> (bool, Option<OnFault>) {
        if self.inject == Some(Inject::BeforePhase { table, phase }) {
            (true, self.on_fault.take())
        } else {
            (false, None)
        }
    }
    #[cfg(not(feature = "test-hooks"))]
    fn fault_before_phase(&mut self, _: usize, _: u8) -> (bool, Option<OnFault>) {
        (false, None)
    }
    #[cfg(feature = "test-hooks")]
    fn fault_canonicalize(&self) -> bool {
        self.inject == Some(Inject::FailCanonicalize)
    }
    #[cfg(not(feature = "test-hooks"))]
    fn fault_canonicalize(&self) -> bool {
        false
    }
    /// The one-shot deadline crossing before move `index`: advances `E` past `D` and says to stop after the check.
    #[cfg(feature = "test-hooks")]
    fn take_cross_before_move(&mut self, index: usize) -> bool {
        if self.inject == Some(Inject::CrossBeforeMove { index }) {
            self.inject = None;
            self.clocks.advance(clock::R_RES_MS.saturating_add(1));
            true
        } else {
            false
        }
    }
    #[cfg(not(feature = "test-hooks"))]
    fn take_cross_before_move(&mut self, _: usize) -> bool {
        false
    }
    /// Labelled test fixture (`test-hooks`, C5A-SOL-R2-03): before the next marker-retry block, advance `E` past the
    /// anchor deadline `D` once (time passed during the failed block).
    #[cfg(feature = "test-hooks")]
    pub fn cross_before_marker_retry(&mut self) {
        self.cross_retry = true;
    }
    #[cfg(feature = "test-hooks")]
    fn take_cross_before_retry(&mut self) {
        if std::mem::take(&mut self.cross_retry) {
            self.clocks.advance(clock::R_RES_MS.saturating_add(1));
        }
    }
    #[cfg(not(feature = "test-hooks"))]
    fn take_cross_before_retry(&mut self) {}
    /// The one-shot `restart_after_crash` read fault (E1-opus-02), taken when read.
    #[cfg(feature = "test-hooks")]
    pub(super) fn take_restart_read_fault(&mut self) -> bool {
        if self.inject == Some(Inject::FailRestartRead) {
            self.inject = None;
            true
        } else {
            false
        }
    }
    #[cfg(not(feature = "test-hooks"))]
    pub(super) fn take_restart_read_fault(&mut self) -> bool {
        false
    }
    /// The one-shot move fault, taken (cleared) when read.
    #[cfg(feature = "test-hooks")]
    fn take_after_move(&mut self) -> bool {
        if self.inject == Some(Inject::AfterMove) {
            self.inject = None;
            true
        } else {
            false
        }
    }
    #[cfg(not(feature = "test-hooks"))]
    fn take_after_move(&mut self) -> bool {
        false
    }
    /// Test view of the authoritative record as maintenance holds it (`test-hooks`).
    #[cfg(feature = "test-hooks")]
    pub fn record_view(&self) -> Option<RecordView> {
        let a = self.anchor.as_ref()?;
        Some(RecordView {
            gen: a.authority.gen,
            seq: a.seq,
            missed: a.missed,
            missed_seq: a.missed_seq,
            marker: match a.marker {
                marker::Marker::None => (0, 0),
                marker::Marker::At { table, phase } => marker::encode(table, phase).ok()?,
            },
            cov_t: a.cov.t_ms,
            exp_cov_t: a.exp_cov_t,
        })
    }
    /// The round bound that replaces `REWRITE_BOUND` (design 6.3): serving is permitted only until the anchor's cut
    /// plus the permit horizon, and every mutable table was rebuilt after that cut.
    pub fn round_bound(&self) -> Duration {
        Duration::from_millis(u64::try_from(self.config.permit_ms).unwrap_or(0))
    }
    /// Each mutable table's last phase-marker rebuild completion (replaces `rewrite_completions()`).
    pub fn round_completions(&self) -> [Option<Instant>; REWRITE.len()] {
        self.completed
    }

    /// Whether this tick runs a round attempt: after a failed attempt (retried every tick), when the anchor is not
    /// from this boot (startup, R5), or when the round period has elapsed since the anchor's cut.
    pub(super) fn round_due(&self, now: Reading) -> Result<bool, Error> {
        if self.retry {
            return Ok(true);
        }
        let a = self.anchor()?;
        if a.cov.boot != now.boot {
            return Ok(true);
        }
        let since = now.e_ms.checked_sub(a.cov.e_ms).ok_or(Error::Rejected)?;
        Ok(since >= self.config.round_ms)
    }

    /// The serving permit's end: the anchor's cut plus the permit horizon, in this boot only (accepted 2.1), as an
    /// `E` value that serving compares with `E` (CLOCK: suspend counts against the permit).
    pub(super) fn permit_deadline(&self, now: Reading) -> Result<(clock::Boot, i64), Error> {
        let a = self.anchor()?;
        let cov = a.cov;
        let ok = clock::serving_permitted(&cov, now).map_err(rejected)?
            && now.e_ms
                <= cov
                    .e_ms
                    .checked_add(self.config.permit_ms)
                    .ok_or(Error::Rejected)?;
        if !ok {
            return Err(Error::Disconnected);
        }
        let end = cov
            .e_ms
            .checked_add(self.config.permit_ms)
            .ok_or(Error::Rejected)?;
        Ok((cov.boot, end))
    }

    /// The frontier bound `T_max` (catalog design 3.3; CLOCK): `hw_t + (cov_e + 45 min − hw_e)` over the baseline
    /// installed at the anchor's success, and at least `hw_t` (see `clock::frontier_t_max`). With the labelled test
    /// relay clock, relay time is the test's injected value, so `T_max` is no bound and the frontier ends at `n`.
    pub(super) fn t_max(&self, n: i64) -> Result<i64, Error> {
        if self.clocks.is_overridden()? {
            return Ok(n);
        }
        let a = self.anchor()?;
        clock::frontier_t_max(&a.hw, &a.cov).map_err(rejected)
    }

    /// Count backward wall steps for the next final transaction.
    pub(super) fn observe_clock(&mut self, now: Reading) -> Result<(), Error> {
        if let Some(last) = self.last_reading {
            if last.boot == now.boot && clock::stepped_back(last, now).map_err(rejected)? {
                self.anomalies = self.anomalies.checked_add(1).ok_or(Error::Rejected)?;
            }
        }
        self.last_reading = Some(now);
        Ok(())
    }

    /// Rule 1 of accepted 2.1 (and design 3.3 `D_T`): while no `E_verify` is recorded, a passed `D` or `D_T` whose
    /// miss is not yet counted is written at once, in its own block (a miss block versions no catalog row).
    pub(super) fn miss_check(&mut self, store: &mut Store) -> Result<(), Error> {
        let a = self.anchor()?.clone();
        let now = self.reading()?;
        let t = self.clocks.relay_time_at(now)?;
        let d = clock::deadline(&a.cov, now).map_err(rejected)?.passed;
        let d_t = t > clock::expiry_deadline(a.exp_cov_t).map_err(rejected)?;
        if a.misses().miss_write(d, d_t).map_err(rejected)?.is_none() {
            return Ok(());
        }
        // C5b: between rounds the miss write is its own one-block attempt at the next segment start.
        let own = self.xids.is_none();
        let reservation_passed = own && self.begin_plan(store, 1)?;
        let mut anchor = a;
        let wrote = self.block(store, false, |c, _| record::miss(c, &mut anchor));
        self.anchor = Some(anchor);
        if own {
            self.end_plan(&mut store.client);
        }
        if wrote? {
            self.stats.misses = self.stats.misses.saturating_add(1);
        }
        if reservation_passed {
            return Err(Error::Rejected);
        }
        Ok(())
    }

    /// R1b (design 3.6 step 2; C6), at startup before any burn: if `D` or `D_T` has passed and the anchor's miss is
    /// not yet counted, the startup miss write (accepted 2.1 rule 3), an UPDATE of the authoritative record under the
    /// pair locks in an unpositioned hold, admitted by the observed-N bound (`admitted`, CLOCK-D4 P1; no gap permit);
    /// its XID is absorbed by the recovery attempt's first burn. No plan is active, so nothing burns here.
    pub(super) fn r1b(&mut self, store: &mut Store) -> Result<(), Error> {
        let out = self.r1b_writes(store);
        if out.is_err() && blocks::connection_lost(&mut store.client) {
            self.permit.gate.close();
            self.reconcile = true;
        }
        out
    }
    /// R1b's two writes in design order (3.6 step 2): the miss write, then the baseline write (CLOCK). Nothing reads
    /// relay time before the baseline is installed, so the miss write's `D_T` uses the startup baseline `T₀`
    /// computed first, at the same reading (the labelled test relay clock's value with that source).
    fn r1b_writes(&mut self, store: &mut Store) -> Result<(), Error> {
        let now = self.reading()?;
        let start = clock::startup_baseline(&self.anchor()?.hw, now).map_err(rejected)?;
        let t = if self.clocks.is_overridden()? {
            self.clocks.relay_time()?
        } else {
            start.baseline.t_ms
        };
        self.r1b_miss(store, now, t)?;
        self.take_latch_before_baseline();
        self.r1b_baseline(store, start)
    }
    #[cfg(feature = "test-hooks")]
    fn take_latch_before_baseline(&mut self) {
        if self.inject == Some(Inject::LatchBeforeBaseline) {
            self.inject = None;
            self.operator = Some(OperatorState::Worker);
        }
    }
    #[cfg(not(feature = "test-hooks"))]
    fn take_latch_before_baseline(&mut self) {}
    /// R1b's startup baseline write (accepted 2.1; CLOCK item 1): `hw := (E_now, β, W_now, T₀)` in an unpositioned
    /// hold under the pair locks, admitted like the miss write (`admitted`, CLOCK-D4 P1); then the install.
    /// The same write counts an adopted forward step or a cross-boot setback.
    /// C6-SOL-02: a latched operator state stops it before its block (as `block` does too); a failure leaves
    /// `reconcile` set (C6-SOL-01: cleared only after R1b succeeded).
    fn r1b_baseline(
        &mut self,
        store: &mut Store,
        start: clock::BaselineUpdate,
    ) -> Result<(), Error> {
        self.stopped()?;
        if self.xids.is_some() {
            return Err(Error::Rejected);
        }
        let mut anchor = self.anchor()?.clone();
        let written = self.admitted(store, |c| record::baseline(c, &mut anchor, &start));
        self.anchor = Some(anchor);
        written?;
        self.clocks.install(start.baseline)?;
        crate::crash::point("r1b.after_baseline")
    }
    fn r1b_miss(&mut self, store: &mut Store, now: Reading, t: i64) -> Result<(), Error> {
        if self.xids.is_some() {
            return Err(Error::Rejected);
        }
        let a = self.anchor()?.clone();
        let d = clock::deadline(&a.cov, now).map_err(rejected)?.passed;
        let d_t = t > clock::expiry_deadline(a.exp_cov_t).map_err(rejected)?;
        if a.misses().miss_write(d, d_t).map_err(rejected)?.is_none() {
            return Ok(());
        }
        let mut anchor = a;
        let wrote = self.admitted(store, |c| record::miss(c, &mut anchor));
        self.anchor = Some(anchor);
        let wrote = wrote?;
        if wrote {
            self.stats.misses = self.stats.misses.saturating_add(1);
            crate::crash::point("r1b.after_miss")?;
        }
        Ok(())
    }

    /// A pre-first-burn startup write (CLOCK-D4 P1; MEMO-SOL-04): R1b's miss and baseline writes and the startup's
    /// single initial sweep. It runs in its own unpositioned exclusive hold (drained, backend-checked; startup keeps
    /// the gate closed), so no serving, control or admin operation can assign an XID meanwhile. Inside the hold a
    /// fresh observation of `N` (registered `NEXT_XID`, no XID) must satisfy `N ≤ att_end − 129`; then `op` runs
    /// its one top-level transaction (no subtransactions; an ambiguous commit is settled by re-reading, never by
    /// replaying the write); then `N ≤ att_end − 128` must hold. No gap permit is taken: these XIDs are bounded by
    /// the observation instead (the proof is in the CLOCK-SOL-02 memo). A failed observation runs no SQL; a refused
    /// admission is `OperatorState::R1bAllowance`; a post-bound overshoot is the fixed unsupported-consumer alarm.
    /// Every new attempt re-admits on a fresh `N`.
    pub(super) fn admitted<R>(
        &mut self,
        store: &mut Store,
        op: impl FnOnce(&mut Client) -> Result<R, Error>,
    ) -> Result<R, Error> {
        let att_end = self.att_end;
        let mut exhausted = false;
        let mut overshoot = false;
        let out = self.block(store, false, |c, _| {
            let n = xids::next_xid(c)?;
            if !crate::round::xid::startup_admits(att_end, n).map_err(rejected)? {
                exhausted = true;
                return Err(Error::Rejected);
            }
            let r = op(c);
            match xids::next_xid(c) {
                Ok(after) => {
                    if crate::round::xid::startup_after_ok(att_end, after).map_err(rejected)? {
                        r
                    } else {
                        overshoot = true;
                        Err(Error::Rejected)
                    }
                }
                Err(e) => r.and(Err(e)),
            }
        });
        if exhausted {
            self.operator = Some(OperatorState::R1bAllowance);
            self.failed_step
                .get_or_insert(OperatorState::R1bAllowance.status());
        }
        if overshoot {
            self.failed_step.get_or_insert("startup:xid_overshoot");
        }
        out
    }

    /// R2's stale-pair completions (design 3.6 step 3; C6), the first in-flight items of the recovery attempt: a
    /// stale record table, then a stale map table, each finished by Q3 alone in its own versioning block.
    fn complete_stale(&mut self, store: &mut Store) -> Result<(), Error> {
        if self.stale_record {
            let anchor = self.anchor()?.clone();
            self.block(store, true, |c, _| record::complete_stale(c, &anchor))?;
            self.stale_record = false;
            self.stats.stale_completions = self.stats.stale_completions.saturating_add(1);
            crate::crash::point("r2.after_stale_record_q3")?;
        }
        if self.stale_map {
            self.block(store, true, |c, shared| {
                let a = shared.with(|live| Ok(live.authority))?;
                custody::map::complete_stale(c, a)
            })?;
            self.stale_map = false;
            self.stats.stale_completions = self.stats.stale_completions.saturating_add(1);
            crate::crash::point("r2.after_stale_map_q3")?;
        }
        Ok(())
    }

    /// One round attempt (design 3.3, 3.4 work list; accepted 2.4). `tick_ok` says whether this tick's own checks
    /// passed: the anchor advances only when they and every item passed.
    pub(super) fn attempt(&mut self, store: &mut Store, tick_ok: bool) -> Result<(), Error> {
        let out = self.attempt_items(store, tick_ok);
        // C5b: the tail gap after the attempt's actual last block.
        self.end_plan(&mut store.client);
        out
    }

    fn attempt_items(&mut self, store: &mut Store, tick_ok: bool) -> Result<(), Error> {
        self.stopped()?;
        self.stats.attempts = self.stats.attempts.saturating_add(1);
        self.retry = true;
        // Step 0, the cut, under the exclusive gate: every operation that read relay time before it has finished.
        // `n` is relay time at the cut's own reading of `E` (CLOCK: from the installed baseline).
        let clocks = self.clocks.clone();
        let cut = self.block(store, false, |_, _| {
            let at = clocks.reading()?;
            Ok((clocks.relay_time_at(at)?, at))
        });
        if cut.is_err() {
            self.failed_step.get_or_insert("item0:cut");
        }
        let (n, at) = cut?;
        let cut = Stamp {
            e_ms: at.e_ms,
            boot: at.boot,
            w_ms: at.w_ms,
            t_ms: n,
        };
        // B3-opus-05: each planning step's failure keeps a fixed label (diagnostics).
        let c = self.anchor().map(|a| a.cov.t_ms);
        let c = self.noted("attempt:anchor", c)?;
        let mut result = Ok(());
        // C5b: B := att_end and the attempt's positions (3.4); a passed reservation is the fixed alarm.
        let t_max = self.t_max(n);
        let t_max = self.noted("attempt:t_max", t_max)?;
        #[cfg(feature = "test-hooks")]
        {
            self.frontier = Some((c, n, t_max));
        }
        let j = self.planned_blocks(c, n, t_max);
        let j = self.noted("attempt:planned_blocks", j)?;
        let passed = self.begin_plan(store, j);
        if self.noted("attempt:begin_plan", passed)? {
            keep_error(&mut result, Err(Error::Rejected));
        }
        // Item 0 (R2 of a recovery attempt, 3.6 step 3): a stale pair's Q3, the marker resume, then RETIRING slots
        // and the owed FREE head (from Td; C8TWIN-D2: every startup's).
        step!(self, result, "miss_check", self.miss_check(store));
        let stale = self.complete_stale(store);
        step!(self, result, "item0:stale_pairs", stale);
        let settled = self.settle_marker(store, n);
        let inflight = match canon::inflight(&self.permit.pool, self.dirty_head, self.startup_head)
        {
            Ok(slots) => {
                // C8TWIN-D2: no FREE slot even after the completions; nothing can hold an aborted copy, so the
                // startup obligation is void (map-derived, not traffic-derived).
                if self.startup_head && !slots.iter().any(|(_, head)| *head) {
                    self.startup_head = false;
                }
                slots
            }
            Err(e) => {
                // FIX-A: the recorded dirty head is no longer the FREE head (fail closed, fixed label).
                step!(self, result, "item0:dirty_head", Err(e));
                return result;
            }
        };
        step!(
            self,
            result,
            "item0:canonicalize",
            self.canonicalize(store, inflight, false)
        );
        // Item 1: the mutable rebuilds in lock order; no new rebuild starts while a marker is set.
        let mut mutables = settled;
        if mutables.is_ok() {
            for table in 0..REWRITE.len() {
                step!(self, result, "miss_check", self.miss_check(store));
                mutables = self.mutable(store, table, n);
                if mutables.is_err() {
                    break;
                }
            }
        }
        step!(self, result, "item1:mutable", mutables);
        // Item 2: expiry.
        step!(self, result, "miss_check", self.miss_check(store));
        let expired = canon::expired(&self.permit.pool, expiry_at(n));
        let expired = self.noted("item2:expired", expired)?;
        let expired: Vec<(u32, bool)> = expired.into_iter().map(|s| (s, false)).collect();
        step!(
            self,
            result,
            "item2:expiry",
            self.canonicalize(store, expired, true)
        );
        // Item 3: frontier moves.
        step!(self, result, "miss_check", self.miss_check(store));
        step!(self, result, "item3:moves", self.moves(store, c, n, t_max));
        if self.reconcile {
            return result;
        }
        // Item 4: the map pair with assignments, every round.
        step!(self, result, "miss_check", self.miss_check(store));
        step!(self, result, "item4:map_pair", self.assign(store, n, true));
        // Items 5-7.
        step!(self, result, "miss_check", self.miss_check(store));
        step!(self, result, "item5:free_freezes", self.free_freezes(store));
        step!(
            self,
            result,
            "item6:data_freezes",
            self.data_freezes(store, n)
        );
        // Item 9, the record pair, runs before the quiesce from C5b (decision C5B-D1): its TRUNCATEs set the round
        // tables' relfrozenxid at this attempt's positions, so step 7's horizons can reach B.
        step!(self, result, "miss_check", self.miss_check(store));
        let rebuilt = self.record_pair(store);
        step!(self, result, "item9:record_pair", rebuilt);
        step!(self, result, "miss_check", self.miss_check(store));
        step!(self, result, "item7:quiesce", self.quiesce(store));
        // Item 8: verification, WAL retirement and the inventory, step 7, the raw L check, then E_verify.
        step!(self, result, "miss_check", self.miss_check(store));
        let verified = self.verify(store);
        let (verify_at, t_verify) = match verified {
            Ok(v) => v,
            Err(e) => {
                step!(self, result, "item8:verify", Err(e));
                return result;
            }
        };
        result?;
        if !tick_ok {
            self.failed_step.get_or_insert("tick_checks");
            return Err(Error::Rejected);
        }
        // B2-D1: a sweep deferred into this attempt must have run and passed.
        if self.deferred.is_some() {
            self.failed_step.get_or_insert("sweep");
            return Err(Error::Rejected);
        }
        self.finalize_round(store, cut, verify_at, t_verify)
    }

    /// Item 10: commit the final record, then publish the confirmed relay-time baseline.
    fn finalize_round(
        &mut self,
        store: &mut Store,
        cut: Stamp,
        verify_at: Reading,
        t_verify: i64,
    ) -> Result<(), Error> {
        let a = self.anchor()?.clone();
        let d_t = clock::expiry_deadline(a.exp_cov_t).map_err(rejected)?;
        // FM-D1 (FM-01): the sweep deleted only replay rows expired at its own reading, before the cut; a window
        // boundary between the two would make `⌊n/W⌋·W` claim rows the round kept. The claim comes from the sweep's
        // reading (never above the cut), which only lowers it.
        let swept = self.swept_at.ok_or(Error::Rejected);
        if swept.is_err() {
            self.failed_step.get_or_insert("item10:sweep_reading");
        }
        let covered = swept?.min(cut.t_ms);
        // CLOCK item 2: the high-water step. The candidate `T_c = max(W_c, T_b + (E_c − E_b))` over the installed
        // baseline at this reading is written with the anchor, and installed only once the commit is confirmed.
        let now = self.reading()?;
        let candidate = self.clocks.baseline()?.candidate(now).map_err(rejected)?;
        let anomalies = self
            .anomalies
            .checked_add(i64::from(candidate.anomaly))
            .ok_or(Error::Rejected)?;
        let f = Final {
            cut,
            hw: candidate.baseline,
            late: clock::late_at_verify(&a.cov, verify_at, t_verify, d_t).map_err(rejected)?,
            anomalies,
            exp_cov_t: clock::exp_cov_t(covered).map_err(rejected)?,
            cov_xid_b: self.plan_b()?,
        };
        let seq = a.seq;
        let mut anchor = a;
        let clocks = self.clocks.clone();
        let done = self.block(store, false, |c, _| {
            record::final_tx(c, &mut anchor, &f)?;
            clocks.install(f.hw)?;
            crate::crash::point("final.after_commit")
        });
        if anchor.seq != seq {
            self.anomalies = 0;
            if candidate.anomaly {
                self.last_reading = Some(now);
            }
        }
        self.anchor = Some(anchor);
        self.note("item10:final", done)?;
        self.retry = false;
        self.stats.rounds = self.stats.rounds.saturating_add(1);
        Ok(())
    }

    /// Run phases `first..=5` of table `table` as one versioning block (the exclusive gate is held through every
    /// phase, so serving never sees M empty); the in-memory marker follows each commit.
    ///
    /// C5A-SOL-01: a failure in phases 1-4 may leave the durable marker at 1-3 (phase 4's commit can also be
    /// ambiguous), so the shared serving permit is cleared **inside the exclusive hold**, before the block's epilogue
    /// releases the gate: a serving caller queued behind the block finds the permit gone and runs no SQL against M.
    fn phases(
        &mut self,
        store: &mut Store,
        table: usize,
        first: u8,
        recovery_cutoff: Option<i64>,
    ) -> Result<(), Error> {
        let mut anchor = self.anchor()?.clone();
        let mut faults = Vec::new();
        for p in first..=5 {
            faults.push(self.fault_before_phase(table, p));
        }
        let deadline = self.permit.deadline.clone();
        let mut fired = None;
        let out = self.block(store, true, |c, _| {
            let mut failed_at = None;
            let run = || {
                for (p, (fault, then)) in (first..=5).zip(faults) {
                    failed_at = Some(p);
                    if fault {
                        if let Some(f) = then {
                            f(FaultPoint::InsideHold);
                            fired = Some(f);
                        }
                        return Err(Error::Rejected);
                    }
                    record::phase(c, &mut anchor, table, p, recovery_cutoff)?;
                }
                Ok(())
            };
            let r = run();
            if r.is_err() && failed_at.is_some_and(|p| p <= 4) {
                if let Ok(mut d) = deadline.lock() {
                    *d = None;
                }
            }
            r
        });
        if let Some(f) = fired {
            f(FaultPoint::AfterRelease);
        }
        if out.is_err() {
            self.healthy = false;
        }
        self.anchor = Some(anchor);
        out?;
        let slot = self.completed.get_mut(table).ok_or(Error::Rejected)?;
        *slot = Some(Instant::now());
        self.stats.mutable_rebuilds = self.stats.mutable_rebuilds.saturating_add(1);
        Ok(())
    }

    /// Item 1 for one table; a failure that leaves the marker set is settled at once.
    fn mutable(&mut self, store: &mut Store, table: usize, cut: i64) -> Result<(), Error> {
        let out = self.phases(store, table, 1, None);
        if out.is_err() {
            self.settle_marker(store, cut)?;
        }
        out
    }

    /// Item 0's marker resume (design 3.6; errata r4: serving stays closed while the durable marker is at phases
    /// 1-3): the permit is revoked first, then the completion is retried immediately within `MARKER_RETRIES`.
    ///
    /// C5A-SOL-R2-03 (in C5b): the miss check also runs before each of these immediate retry blocks, so a deadline
    /// crossed during a failed block is durable before the next one (once-only accounting is unchanged; a failing
    /// check is kept as the result and the retry still runs, since serving stays closed until it succeeds).
    // The recovery cutoff is the round's relay-time cut, which covers its rounded-down expiry frontier.
    fn settle_marker(&mut self, store: &mut Store, cut: i64) -> Result<(), Error> {
        let mut out = Ok(());
        let mut checked = Ok(());
        for _ in 0..=MARKER_RETRIES {
            let Some((table, first)) = marker::resume(self.anchor()?.marker) else {
                return checked;
            };
            if !marker::serving_may_open(self.anchor()?.marker) {
                self.revoke()?;
            }
            self.take_cross_before_retry();
            keep_error(&mut checked, self.miss_check(store));
            out = self.phases(store, table, first, Some(cut));
            if out.is_ok() {
                return checked;
            }
        }
        out
    }

    /// Canonicalize blocks for `slots` (in-flight completions or expiry); a failed block leaves its slot for the
    /// next attempt's re-entry from Td, and the others still run.
    ///
    /// CAPMOVE round 4: a slot whose last `CANON_RETRIES` canonicalize blocks that called Td all failed is not retried
    /// again: every re-entered Td can retain a dead sentinel (tuple or LP_DEAD line pointer, and a key entry) until a
    /// Tv succeeds, and `R` budgets that for a bounded run only. The fixed capacity alarm and the capacity operator
    /// state, so no further block runs until an operator acts and a new startup succeeds. CAPMOVE-D3: a block refused
    /// before Td retains nothing, so it neither counts nor ends the streak.
    fn canonicalize(
        &mut self,
        store: &mut Store,
        slots: Vec<(u32, bool)>,
        expiry: bool,
    ) -> Result<(), Error> {
        let mut result = Ok(());
        for (slot, head) in slots {
            // C8D2-ASTRA-02: the head entry was derived before the RETIRING completions ran; it must be the FREE head
            // now (a RETIRING cleanup that did not release can change it). Fail closed with a fixed label.
            if head && self.permit.pool.with(|live| Ok(live.pool.free_head()))? != Some(slot) {
                step!(self, result, "item0:head_identity", Err(Error::Rejected));
                break;
            }
            // V-astra-01: an operator state latched earlier in this attempt (for example LayoutL at an item-1
            // tripwire) stays the diagnosis: no retry-bound check, so no second latch or capacity alarm.
            if let Err(e) = self.stopped() {
                keep_error(&mut result, Err(e));
                break;
            }
            let before = self.permit.pool.with(|live| Ok(live.pool.state(slot)))?;
            if self.canon_failures.count(slot, before) >= crate::capacity::CANON_RETRIES {
                self.stats.capacity_alarms = self.stats.capacity_alarms.saturating_add(1);
                self.operator = Some(OperatorState::Capacity);
                step!(self, result, "canonicalize_retries", Err(Error::Rejected));
                break;
            }
            // C5A-SOL-03: the miss check runs before every bounded operation until `E_verify`.
            step!(self, result, "miss_check", self.miss_check(store));
            let fault = self.fault_canonicalize();
            // The last step the block reached (E5-opus-02: recorded as a move records it). It keeps this label when the
            // block is refused before the sequence, `canon:*` inside it, and "canon:block_epilogue" once the sequence
            // succeeded: Tm committed and the in-memory map followed, so `released` below ends the streak whatever
            // fails later, and `canon::td_attempted` is not consulted.
            let mut at: &'static str = "canonicalize_block";
            let done = self.block(store, true, |c, shared| {
                if fault {
                    return Err(Error::Rejected);
                }
                custody::canon::canonicalize_traced(c, shared, slot, &mut at)?;
                at = "canon:block_epilogue";
                Ok(())
            });
            // Tm can have published a new FIFO entry even when the block epilogue fails. The in-memory state changes
            // only after Tm's commit: the slot is canonical, so its failure streak ends there whatever fails later
            // (CAPMOVE-SOL-R4-01, ASTRA-R4-01).
            let released = self.permit.pool.with(|live| Ok(live.pool.state(slot)))? != before;
            if released {
                self.canon_failures.released(slot);
                if head {
                    self.dirty_head = None;
                    self.startup_head = false;
                }
            }
            match done {
                Ok(()) => {
                    self.stats.canonicalized = self.stats.canonicalized.saturating_add(1);
                    if expiry {
                        self.stats.expired = self.stats.expired.saturating_add(1);
                    }
                    self.map_dirty = true;
                }
                Err(e) => {
                    if !released && canon::td_attempted(at) {
                        self.canon_failures.failed(slot, before);
                    }
                    step!(self, result, at, Err(e));
                }
            }
        }
        result
    }

    /// A FIFO head canonicalization is still owed: FIX-A's in-process record, or this startup's (C8TWIN-D2).
    pub(super) fn head_owed(&self) -> bool {
        self.dirty_head.is_some() || self.startup_head
    }

    /// The slot of the owed head canonicalization now, if any: FIX-A's recorded slot, or under the startup obligation
    /// the head after the outstanding RETIRING slots (`custody::canon::head_after_retiring`).
    pub(super) fn owed_head(&self) -> Result<Option<u32>, Error> {
        if self.dirty_head.is_some() || !self.startup_head {
            return Ok(self.dirty_head);
        }
        self.permit
            .pool
            .with(|live| canon::head_after_retiring(&live.pool))
    }

    /// Item 3 (design 3.3): every frontier window `⌊(t + r)/W⌋`, `t ∈ [c, min(n, T_max)]`, that holds an ACTIVE slot
    /// and has not ended, by (class, window), whether or not anything was admitted (CLOCK item 3; before CLOCK `[c,
    /// n]`, C5a interpretation 2 and C5A-SOL-04: relay time was the caller's clock). A failed T1 may leave the FREE
    /// head dirty: the remaining moves wait for the next attempt, which canonicalizes the head first.
    ///
    /// C5A-SOL-02: a key whose previous move left its old slot RETIRING (item 0 did not finish it) is not moved again
    /// (at most one RETIRING slot per key, errata r4 3.3): the attempt fails, so the anchor does not advance, and the
    /// other keys still move.
    fn moves(&mut self, store: &mut Store, c: i64, n: i64, t_max: i64) -> Result<(), Error> {
        if self.head_owed() {
            // Item 0 did not finish the pending head. Neither T1 nor Q2 can take it.
            return Err(Error::Rejected);
        }
        let (keys, waiting) = self.permit.pool.with(|live| {
            let mut keys = Vec::new();
            let mut waiting = false;
            let movable =
                worklist::movable(&live.pool, &live.config.menu, c, n, t_max).map_err(rejected)?;
            for key in movable {
                // META042 C7b defect 12 (`test-hooks` only): this class's windows are not moved.
                let skipped = crate::defect::skipped_moves()
                    .is_some_and(|r| live.config.menu.get(key.0) == Some(&r));
                if skipped {
                    continue;
                }
                if retiring(live, key) {
                    waiting = true;
                } else {
                    keys.push(key);
                }
            }
            Ok((keys, waiting))
        })?;
        let mut result = Ok(());
        if waiting {
            step!(self, result, "item3:retiring_wait", Err(Error::Rejected));
        }
        for (index, key) in keys.into_iter().enumerate() {
            step!(self, result, "miss_check", self.miss_check(store));
            if self.take_cross_before_move(index) {
                // The labelled crossing (C5A-SOL-03): check, then stop the attempt here.
                step!(self, result, "miss_check", self.miss_check(store));
                return Err(Error::Rejected);
            }
            let mut commit_started = false;
            let mut published = false;
            // The FREE head T1 started on (only T1 writes to it, so only then can it be left dirty).
            let mut started_on = None;
            // The old slot, once T1 published the handover (its canonicalization follows in this block).
            let mut moved_from = None;
            let gate = self.permit.gate.clone();
            let deadline = self.permit.deadline.clone();
            let fault = self.take_after_move();
            let canon_fault = self.fault_canonicalize();
            // Diagnostics: the fixed label of the step that ran last ("move:start" = refused before the op ran).
            let mut at: &'static str = "move:start";
            let done = self.block(store, true, |c, shared| {
                let handover = move_block(
                    c,
                    shared,
                    key,
                    &mut started_on,
                    &mut commit_started,
                    &mut at,
                );
                if commit_started && handover.is_err() {
                    // A lost COMMIT reply can mean the durable map has already switched.
                    // Close while the hold still excludes readers with the old map.
                    gate.close();
                    if let Ok(mut d) = deadline.lock() {
                        *d = None;
                    }
                }
                let from = handover?;
                published = true;
                moved_from = Some(from);
                crate::crash::point("move.after_T1")?;
                if fault || canon_fault {
                    return Err(Error::Rejected);
                }
                custody::canon::canonicalize_traced(c, shared, from, &mut at)?;
                at = "move:block_epilogue";
                Ok(())
            });
            self.reconcile |= commit_started && !published;
            self.map_dirty |= published;
            // CAPMOVE-SOL-R4-01: the old slot was ACTIVE before T1, so FREE now means its release was published in
            // this block, whatever failed after Tm.
            if let Some(from) = moved_from {
                let state = self.permit.pool.with(|live| Ok(live.pool.state(from)));
                if matches!(state, Ok(Some(worklist::SlotState::Free(_)))) {
                    self.canon_failures.released(from);
                }
            }
            match done {
                Ok(()) => {
                    self.stats.moves = self.stats.moves.saturating_add(1);
                    self.stats.canonicalized = self.stats.canonicalized.saturating_add(1);
                }
                Err(e) => {
                    if commit_started && !published {
                        // Test seam, fenced handover only: the gate has been released with serving closed. Other
                        // failed moves pass no point, so a hook armed for an engine stop is never re-entered here.
                        crate::crash::point("move.after_failed_block")?;
                    }
                    step!(self, result, at, Err(e));
                    if !published {
                        // FIX-A (G1): record the slot itself; a committed handover is reconciled at startup.
                        self.dirty_head = started_on.filter(|_| !commit_started);
                        break;
                    }
                }
            }
        }
        result
    }

    /// Item 5: free freezes, one block per 1,000 FREE slots (no XID).
    fn free_freezes(&mut self, store: &mut Store) -> Result<(), Error> {
        // A FREE head left dirty by a failed T1 waits for its canonicalization (item 0 of the next attempt).
        let skip = self.owed_head()?;
        let free: Vec<u32> = self
            .permit
            .pool
            .with(|live| Ok(live.pool.free_list().filter(|s| Some(*s) != skip).collect()))?;
        let mut result = Ok(());
        for chunk in free.chunks(worklist::FREE_FREEZE_BATCH) {
            step!(self, result, "miss_check", self.miss_check(store));
            let q = sql::slot_freeze(chunk)?;
            keep_error(
                &mut result,
                self.block(store, false, |c, _| c.run(&q).map_err(rejected)),
            );
        }
        if result.is_ok() {
            self.stats.free_freezes = self.stats.free_freezes.saturating_add(1);
        }
        result
    }

    /// Item 6: data-slot freezes of the ACTIVE and RETIRING slots, on the maintenance session between blocks and
    /// outside the gate (design 3.3: no XID; current in-place values on heap-row pages, overwritten next round).
    fn data_freezes(&mut self, store: &mut Store, n: i64) -> Result<(), Error> {
        // C5b (decision C5B-D2): every ACTIVE and RETIRING slot, not only the off-frontier ones, so every
        // relfrozenxid reaches B (step 7). Frontier slots were moved into FREE heads frozen in an earlier attempt; a
        // slot left RETIRING by a failed block would otherwise keep an earlier data freeze's serving-dependent value as
        // the database minimum (datfrozenxid, pg_control's oldestXid).
        let _ = n;
        let slots: Vec<u32> = self.permit.pool.with(|live| {
            let mut slots: Vec<u32> = live
                .pool
                .active()
                .map(|(_, s)| s)
                .chain(live.pool.retiring())
                .collect();
            slots.sort_unstable();
            Ok(slots)
        })?;
        let attempt = self.stats.attempts;
        for chunk in slots.chunks(DATA_FREEZE_BATCH) {
            self.stopped()?;
            self.miss_check(store)?;
            // C7b ASTRA-03: the marks bracket each freeze statement itself, after the miss check (whose own block has
            // its own marks), so no block nested in the freeze phase takes the freeze's WAL.
            crate::crash::mark("data_freeze.start", attempt, None);
            let done = store.client.run(sql::slot_freeze(chunk)?).map_err(rejected);
            crate::crash::mark("data_freeze.end", attempt, None);
            done?;
        }
        self.stats.data_freezes = self.stats.data_freezes.saturating_add(1);
        Ok(())
    }

    /// Item 7: the catalog quiesce (every catalog, shared ones included, frozen without truncation; then the
    /// database statistics), as one block (no XID).
    fn quiesce(&mut self, store: &mut Store) -> Result<(), Error> {
        // META042 C7b defect 7 (d7c, `test-hooks` only): no round-end quiesce.
        if crate::defect::on(crate::defect::Defect::NoQuiesce) {
            return Ok(());
        }
        self.block(store, false, |c, _| pool::catalog_vacuum(c))?;
        self.stats.quiesces = self.stats.quiesces.saturating_add(1);
        Ok(())
    }

    /// Item 8: WAL retirement (accepted 2.4 step 8: the cutoff after the round's last freeze, then switch,
    /// checkpoint, switch, checkpoint, and no older segment may remain), the MultiXact and subtransaction inventory
    /// against that checkpoint (step 9), and the per-round raw L check; then `E_verify` and `T(E_verify)`.
    fn verify(&mut self, store: &mut Store) -> Result<(Reading, i64), Error> {
        self.stopped()?;
        let c = &mut store.client;
        let cutoff: String = c
            .row(crate::sql::reg::WAL_CUTOFF, &[])
            .map_err(rejected)?
            .get(0);
        for q in [
            crate::sql::reg::SWITCH_WAL,
            crate::sql::reg::CHECKPOINT,
            crate::sql::reg::SWITCH_WAL,
            crate::sql::reg::CHECKPOINT,
        ] {
            c.run(q).map_err(rejected)?;
        }
        let oldest: Option<String> = c
            .row(crate::sql::reg::WAL_OLDEST, &[])
            .map_err(rejected)?
            .get(0);
        if oldest.is_none_or(|o| o <= cutoff) {
            return Err(Error::Rejected);
        }
        inventory::engine(c)?;
        // C5b: accepted step 7 (horizons, pg_xact segments, span) after the step-8 checkpoint, so `oldest_xid` is the
        // retired state's.
        self.step7(&mut store.client)?;
        self.raw_check(store)?;
        let at = self.reading()?;
        Ok((at, self.clocks.relay_time_at(at)?))
    }

    /// Item 9: the record-pair rebuild, one versioning block.
    fn record_pair(&mut self, store: &mut Store) -> Result<(), Error> {
        let mut anchor = self.anchor()?.clone();
        let before = anchor.authority;
        let out = self.block(store, true, |c, _| record::rebuild(c, &mut anchor));
        // C6: authority moved at Q2's commit; a failure after it (Q3) leaves a stale table for R2's Q3.
        self.stale_record = out.is_err() && (self.stale_record || anchor.authority != before);
        self.anchor = Some(anchor);
        out?;
        self.stats.record_rebuilds = self.stats.record_rebuilds.saturating_add(1);
        Ok(())
    }
}

/// A move's T1 for `key` (FREE head ← the ACTIVE slot), then the in-memory map, index and the new slot's counter
/// follow, still under the exclusive gate. Returns the old (now RETIRING) slot after publication.
fn move_block(
    c: &mut Client,
    shared: &Shared,
    key: Key,
    started_on: &mut Option<u32>,
    commit_started: &mut bool,
    at: &mut &'static str,
) -> Result<u32, Error> {
    // Defence in depth for C5A-SOL-02: never a second RETIRING slot for one key.
    *at = "move:retiring";
    if shared.with(|live| Ok(retiring(live, key)))? {
        return Err(Error::Rejected);
    }
    *at = "move:plan";
    let (from, to, authority) = shared.with(|live| {
        let from = live.pool.active_slot(key).ok_or(Error::Rejected)?;
        let to = live.pool.free_head().ok_or(Error::Rejected)?;
        Ok((from, to, live.authority))
    })?;
    *at = "move:t1";
    *started_on = Some(to);
    let bytes = map::move_window(c, authority, key, from, to, commit_started)?;
    *at = "move:memory";
    // Test-only failure at the former post-commit allocation read.
    crate::crash::point("move.destination_allocation")?;
    shared
        .with_mut(|live| {
            if live.pool.move_window(key).map_err(rejected)? != (from, to) {
                return Err(Error::Rejected);
            }
            live.index
                .lock()
                .map_err(|_| Error::Disconnected)?
                .rekey(from, to);
            let next = crate::capacity::Counter::moved(
                bytes,
                live.counters
                    .get(usize::try_from(from).map_err(rejected)?)
                    .ok_or(Error::Rejected)?,
            );
            let counter = live
                .counters
                .get_mut(usize::try_from(to).map_err(rejected)?)
                .ok_or(Error::Rejected)?;
            *counter = next;
            Ok(from)
        })
        .inspect(|_| *at = "move:published")
}

/// Whether `key` still has a RETIRING slot (a previous move's unfinished canonicalization).
fn retiring(live: &custody::Live, key: Key) -> bool {
    live.pool
        .retiring()
        .any(|s| live.pool.state(s) == Some(worklist::SlotState::Retiring(key)))
}

/// The round time whose expired windows item 2 canonicalizes: `n` itself. META042 C7b defect 11 (`test-hooks` only):
/// a window is canonicalized one round (window) after its deadline `end + R_res` instead of at the first round after
/// its end.
fn expiry_at(n: i64) -> i64 {
    if crate::defect::on(crate::defect::Defect::LateExpiry) {
        n.saturating_sub(clock::R_RES_MS.saturating_add(crate::WINDOW_MS))
    } else {
        n
    }
}
