//! META042 C5b: XID alignment of the attempt's blocks (catalog design 3.4, 3.5; accepted 2.4 step 7 and 2.5).
//!
//! An attempt (a round attempt, or the one-block attempt of a miss write between rounds) takes `B := att_end` after
//! the cut and plans `J` positioned blocks; block `i` runs at `t_i` (C2 `round::xid`). Around C3's hold
//! (`blocks::Align`):
//! - a segment-start block caps the gap's remaining permits at `R − 128 − A` (CLOCK-D4: `A` the startup allowance)
//!   and pre-burns to `S − R` outside the gate; under the gate it requires `N ≤ S − 127`, commits the reservation
//!   `att_end := S + 2²⁰` (no gap permit, C5B-SOL-01: its one XID lies in the segment start's slack), repeats the age
//!   stop for that end and burns to `S + 64`;
//! - every block burns to `t_i`, requires `N = t_i`, forces each transaction's XID to `t_i + k` (`sql::Db`), requires
//!   `N = t_i + c_b` afterwards, and releases into the next gap with its budget: in-segment, before a segment start,
//!   or the tail up to the durable `att_end`.
//!
//! Any XID check failure (overshoot, cap exhaustion, a forced or end-of-block mismatch, an exceeded position) is
//! the fixed alarm and fails the attempt: no further block of it runs. The XID-span and XID-age refusals are
//! operator states (no burn, serving closed, anchor kept).
use super::*;
use crate::custody::Authority;
use crate::round::{horizon, xid, Fault};
use std::time::Instant;

/// Failed mutable blocks retried within one attempt (`attempt::MARKER_RETRIES` plus the first try), as planned
/// reserve positions.
const MARKER_TRIES: u64 = 3;

/// An attempt's XID plan in service.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plan {
    pub att: xid::Attempt,
    /// The next block's index.
    pub i: u64,
    /// The minimum projected `relfrozenxid`/`datfrozenxid` at attempt start (the age stop's input).
    pub oldest: u64,
    /// `N` sampled at the release of this attempt's last positioned block where its hold restarted the gap's count
    /// (an aligned block: `under` ran under the held gate). `None` before the first block, and after a block that left
    /// no such sample (its drain, request or pre-burn failed, or the release sample failed): the tail is then budgeted
    /// from a fresh sample at a clean boundary (`Gate::rebase`, GR-ASTRA-02).
    pub gap_start: Option<u64>,
    /// An XID check failed: no further block of this attempt runs.
    pub failed: bool,
}

/// Labelled test view (`test-hooks` builds only) of one positioned block, for C9's `postgres-maint-load` (block
/// timing and the permit headroom left during a segment-start pre-burn). No identifiers.
#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockTiming {
    /// Block index in its attempt, its target `t_i` and its `c_b`.
    pub index: u64,
    pub target: u64,
    pub c_b: u64,
    /// XIDs burned outside the gate (segment start) and under it.
    pub preburned: u64,
    pub burned: u64,
    /// Microseconds of the pre-burn and of the exclusive hold (from the burn to the release).
    pub preburn_us: u64,
    pub hold_us: u64,
    /// Permits the gap could still grant when the pre-burn finished (`None` outside a segment start).
    pub headroom: Option<u64>,
    /// B2-opus-02: the budget the block's release published for the next gap (`Pos::release`), `None` without one.
    pub budget: Option<u64>,
}

/// Retained timings (newest last).
#[cfg(feature = "test-hooks")]
const TIMINGS: usize = 4096;

/// One positioned block in flight (the `blocks::Align` of `Maintenance::block`).
pub(super) struct Pos {
    pub t: u64,
    i: u64,
    plan: Plan,
    start: Option<xid::SegmentStart>,
    att_end: u64,
    authority: Authority,
    reserved: Option<u64>,
    age_refused: bool,
    fault: bool,
    /// `under` completed (the reservation at a segment start, the burn, `N = t_i`). A block whose drain, server check
    /// or `under` failed never reserved or reached its position, so the attempt fails there (META042 audit V3-1).
    aligned: bool,
    n_end: Option<u64>,
    preburned: u64,
    burned: u64,
    preburn_us: u64,
    hold_from: Option<Instant>,
    hold_us: u64,
    headroom: Option<u64>,
    /// The next gap's budget `release` published (test view only).
    budget: Option<u64>,
}

/// A labelled one-shot test hook (`test-hooks` builds only): run on this thread right after a positioned block's
/// burn reached `t_i` and before its backend check (C5A-SOL-R2-05: a foreign XID lands inside the block).
#[cfg(feature = "test-hooks")]
pub type BurnHook = Box<dyn FnOnce()>;
#[cfg(feature = "test-hooks")]
thread_local! {
    static BURN_HOOK: std::cell::RefCell<Option<BurnHook>> = const { std::cell::RefCell::new(None) };
}
/// Labelled test fixture (`test-hooks`): set the one-shot after-burn hook for maintenance run on this thread.
#[cfg(feature = "test-hooks")]
pub fn set_burn_hook(f: Option<BurnHook>) {
    BURN_HOOK.with(|h| *h.borrow_mut() = f);
}
#[cfg(feature = "test-hooks")]
fn run_burn_hook() {
    if let Some(f) = BURN_HOOK.with(|h| h.borrow_mut().take()) {
        f();
    }
}
#[cfg(not(feature = "test-hooks"))]
fn run_burn_hook() {}

/// A labelled one-shot test hook (`test-hooks` builds only): run on this thread when the segment-start block with
/// this index begins, before its permit cap and pre-burn (C5B-SOL-01: serving exhausts the gap right there).
#[cfg(feature = "test-hooks")]
thread_local! {
    static PREBURN_HOOK: std::cell::RefCell<Option<(u64, BurnHook)>> = const { std::cell::RefCell::new(None) };
}
/// Labelled test fixture (`test-hooks`): set the one-shot hook for the segment-start block with index `i`.
#[cfg(feature = "test-hooks")]
pub fn set_segment_start_hook(i: u64, f: Option<BurnHook>) {
    PREBURN_HOOK.with(|h| *h.borrow_mut() = f.map(|f| (i, f)));
}
#[cfg(feature = "test-hooks")]
fn run_segment_start_hook(i: u64) {
    let due = PREBURN_HOOK.with(|h| {
        let mut h = h.borrow_mut();
        if h.as_ref().is_some_and(|(at, _)| *at == i) {
            h.take().map(|(_, f)| f)
        } else {
            None
        }
    });
    if let Some(f) = due {
        f();
    }
}
#[cfg(not(feature = "test-hooks"))]
fn run_segment_start_hook(_: u64) {}

fn micros(since: Instant) -> u64 {
    u64::try_from(since.elapsed().as_micros()).unwrap_or(u64::MAX)
}

/// The next full XID, without assigning one.
pub(super) fn next_xid(c: &mut Client) -> Result<u64, Error> {
    let n: i64 = c
        .row(crate::sql::reg::NEXT_XID, &[])
        .map_err(rejected)?
        .get(0);
    u64::try_from(n).map_err(rejected)
}

/// Iterations per burn procedure call (C5B-D3): about a quarter second, far inside `statement_timeout`.
const CALL_CHUNK: u64 = 1 << 18;

/// One burn step toward `target` (C5B-D3): the fixed procedure loops on the observed `N` server-side, one XID-only
/// transaction per iteration, at most `k` iterations; it never passes `target` itself.
fn burn_step(c: &mut Client, target: u64, k: u64) -> Result<(), Error> {
    c.run_exception(&crate::sql::burn_call(target, k.min(CALL_CHUNK))?)
        .map_err(rejected)
}

/// Burn to exactly `t` under the gate, at most `cap` XIDs (3.4 check 1). Returns the XIDs burned.
fn burn(c: &mut Client, t: u64, cap: u64) -> Result<u64, Error> {
    let mut burned = 0u64;
    loop {
        let n = next_xid(c)?;
        match xid::burn_batch(n, t, burned, cap).map_err(rejected)? {
            None => return Ok(burned),
            Some(_) => {
                let left = cap.saturating_sub(burned);
                burn_step(c, t, left)?;
                let after = next_xid(c)?;
                burned = burned.saturating_add(after.saturating_sub(n).max(1));
            }
        }
    }
}

/// Pre-burn to `target` outside the gate (3.4 step 2), looping on the observed `N`, at most `cap` XIDs (serving's
/// concurrent consumption is counted against the cap too: conservative).
fn preburn(c: &mut Client, target: u64, cap: u64) -> Result<u64, Error> {
    let mut burned = 0u64;
    loop {
        let n = next_xid(c)?;
        match xid::preburn_batch(n, target, burned, cap).map_err(rejected)? {
            None => return Ok(burned),
            Some(_) => {
                let left = cap.saturating_sub(burned);
                burn_step(c, target, left)?;
                let after = next_xid(c)?;
                burned = burned.saturating_add(after.saturating_sub(n).max(1));
            }
        }
    }
}

/// Labelled test entry (`test-hooks` builds only, C5B-SOL-02): the adapter's in-gate burn loop on a caller's session.
#[cfg(feature = "test-hooks")]
pub fn burn_on(c: &mut postgres::Client, t: u64, cap: u64) -> Result<u64, Error> {
    burn(&mut crate::sql::Db::borrow(c), t, cap)
}

/// Labelled test entry (`test-hooks` builds only, C5B-SOL-02): the adapter's pre-burn loop on a caller's session.
#[cfg(feature = "test-hooks")]
pub fn preburn_on(c: &mut postgres::Client, target: u64, cap: u64) -> Result<u64, Error> {
    preburn(&mut crate::sql::Db::borrow(c), target, cap)
}

/// The reservation (3.4 step 4): `att_end := end` on the authoritative record, one short transaction under the pair
/// locks, exactly one row, committed synchronously below the segment start.
fn reserve(c: &mut Client, a: Authority, end: u64) -> Result<(), Error> {
    let end = i64::try_from(end).map_err(rejected)?;
    let text = if a.b {
        crate::sql::reg::RECORD_RESERVE_B
    } else {
        crate::sql::reg::RECORD_RESERVE_A
    };
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(crate::sql::reg::PAIR_LOCK).map_err(rejected)?;
    if tx.exec(text, &[&a.gen, &end]).map_err(rejected)? != 1 {
        return Err(Error::Rejected);
    }
    tx.commit().map_err(rejected)
}

fn number_u(v: i64) -> Result<u64, Error> {
    u64::try_from(v).map_err(rejected)
}

/// One observation of the horizons (accepted 2.5 order: the 32-bit values first, `N` last).
pub(super) fn observe(c: &mut Client) -> Result<horizon::Observed, Error> {
    let mut relations = Vec::new();
    for r in c
        .rows(crate::sql::reg::XID_RELATIONS, &[])
        .map_err(rejected)?
    {
        relations.push((r.get::<_, String>(0), number_u(r.get(1))?));
    }
    let mut databases = Vec::new();
    for r in c
        .rows(crate::sql::reg::XID_DATABASES, &[])
        .map_err(rejected)?
    {
        databases.push(number_u(r.get(0))?);
    }
    let oldest_xid = number_u(
        c.row(crate::sql::reg::XID_CONTROL, &[])
            .map_err(rejected)?
            .get(0),
    )?;
    let mut pg_xact = Vec::new();
    for r in c.rows(crate::sql::reg::XID_FILES, &[]).map_err(rejected)? {
        pg_xact.push(r.get::<_, String>(0));
    }
    let n = next_xid(c)?;
    Ok(horizon::Observed {
        relations,
        databases,
        oldest_xid,
        pg_xact,
        n,
    })
}

/// After the block's statements: take the forced-XID cursor back and check 5, `N = t_i + c_b`, with no forced
/// mismatch. `Ok(None)` for an unpositioned block.
pub(super) fn end_check(c: &mut Client, t: Option<u64>) -> Result<Option<(bool, u64)>, Error> {
    let forced = c.position(None);
    let (Some(t), Some(f)) = (t, forced) else {
        return Ok(None);
    };
    let n = next_xid(c)?;
    Ok(Some((
        !f.mismatch && t.checked_add(f.next) == Some(n),
        f.next,
    )))
}

impl blocks::Align for Pos {
    fn before(&mut self, c: &mut Client, gate: &gate::Gate) -> Result<(), Error> {
        let Some(ss) = self.start else {
            return Ok(());
        };
        run_segment_start_hook(self.i);
        if let Err(e) = crate::crash::point("segment.before_preburn") {
            self.fault = true;
            return Err(e);
        }
        // Step 1: the gap's remaining permits are capped when the pre-burn begins; step 2: pre-burn to S − R.
        gate.cap_gap(ss.permit_cap);
        let from = Instant::now();
        let out = preburn(c, ss.preburn_target, xid::SEGMENT_BURN_CAP);
        self.preburn_us = micros(from);
        let s = gate.stats();
        self.headroom = s.budget.map(|b| b.saturating_sub(s.used));
        match out {
            Ok(burned) => {
                self.preburned = burned;
                crate::crash::point("segment.after_preburn").inspect_err(|_| self.fault = true)
            }
            Err(e) => {
                self.fault = true;
                Err(e)
            }
        }
    }
    fn under(&mut self, c: &mut Client, _gate: &gate::Gate) -> Result<(), Error> {
        self.hold_from = Some(Instant::now());
        let out = (|| {
            if let Some(ss) = self.start {
                // Step 3 holds the gate; N ≤ S − 127 or an unsupported consumer passed the cap.
                if next_xid(c)? > ss.gate_bound().map_err(rejected)? {
                    return Err(Error::Rejected);
                }
                // Steps 4-5: the reservation below S, then the age stop for the reserved end.
                // C5B-SOL-01: the reservation takes no permit of the gap. Its one XID lies in the segment start's
                // proven slack (CLOCK-D4 correction of the former `S − 144`): the pre-burn raises `N` to `S − R`;
                // after the cap at most `R − 128 − A − M` newly admitted serving permits and at most `C = 16`
                // permits taken before the cap whose XIDs are still outstanding can follow, and no sweep runs during
                // the pre-burn; so `N ≤ S − 128 − A` at the gate on the supported path (`N ≤ S − 128` after a
                // startup's admitted writes, serving closed). The check above refuses anything above `S − 127`, so
                // `x_r ≤ S − 127 < S`. Charging it to the gap let serving's last permit strand every later attempt.
                if let Some(end) = ss.reservation(self.att_end).map_err(rejected)? {
                    reserve(c, self.authority, end)?;
                    self.att_end = end;
                    self.reserved = Some(end);
                    crate::crash::point("reserve.after_commit")?;
                    if xid::age_stop(end, self.plan.oldest).is_err()
                        && !crate::defect::on(crate::defect::Defect::ForcedAutovacuum)
                    {
                        self.age_refused = true;
                        return Err(Error::Rejected);
                    }
                }
            } else {
                // V3-1 defence in depth: an in-segment block burns only inside a segment its own segment start
                // reserved, so no burn passes the durable `att_end`.
                let (s, _) = self.plan.att.position(self.i).map_err(rejected)?;
                let reserved = self
                    .plan
                    .att
                    .segment_start(s)
                    .ok()
                    .and_then(|start| start.checked_add(xid::SEG));
                if reserved.is_none_or(|end| self.att_end < end) {
                    return Err(Error::Rejected);
                }
            }
            // Step 6 / check 1: burn to t_i; check 2: N = t_i exactly.
            let cap = self.plan.att.burn_cap(self.i).map_err(rejected)?;
            self.burned = burn(c, self.t, cap)?;
            xid::check_start(next_xid(c)?, self.t).map_err(rejected)?;
            run_burn_hook();
            crate::crash::point("burn.after")?;
            Ok(())
        })();
        self.aligned = out.is_ok();
        out
    }
    fn release(&mut self, c: &mut Client) -> blocks::Release {
        if let Some(from) = self.hold_from {
            self.hold_us = micros(from);
        }
        let Ok(n) = next_xid(c) else {
            self.fault = true;
            return blocks::Release::Gap(0);
        };
        self.n_end = Some(n);
        let att = self.plan.att;
        let budget = if !self.aligned {
            xid::tail_gap(self.att_end, n)
        } else {
            match self.i.checked_add(1).map(|next| (next, att.position(next))) {
                Some((_, Ok((s, 0)))) => att
                    .segment_start(s)
                    .and_then(|start| xid::gap_before_segment_start(start, n)),
                Some((next, Ok(_))) => att.target(next).and_then(|t| xid::gap_in_segment(t, n)),
                _ => xid::tail_gap(self.att_end, n),
            }
        };
        match budget {
            Ok(b) => {
                self.budget = Some(b);
                blocks::Release::Gap(b)
            }
            Err(_) => {
                self.fault = true;
                blocks::Release::Gap(0)
            }
        }
    }
}

impl Maintenance {
    /// The positioned block the next `block` call runs, if an attempt's plan is active. A failed plan refuses every
    /// further block; a block beyond the planned positions (a planning defect) fails the attempt closed.
    pub(super) fn position(&mut self) -> Result<Option<Pos>, Error> {
        // META042 C7b defect 1 (`test-hooks` only): every block runs unpositioned.
        if crate::defect::on(crate::defect::Defect::NoAlign) {
            return Ok(None);
        }
        let Some(plan) = self.xids else {
            return Ok(None);
        };
        if plan.failed {
            return Err(Error::Rejected);
        }
        let i = plan.i;
        let planned = plan
            .att
            .target(i)
            .and_then(|t| plan.att.segment_start_plan(i).map(|s| (t, s)));
        let Ok((t, start)) = planned else {
            self.fail_plan();
            return Err(Error::Rejected);
        };
        Ok(Some(Pos {
            t,
            i,
            plan,
            start,
            att_end: self.att_end,
            authority: self.anchor()?.authority,
            reserved: None,
            age_refused: false,
            fault: false,
            aligned: false,
            n_end: None,
            preburned: 0,
            burned: 0,
            preburn_us: 0,
            hold_from: None,
            hold_us: 0,
            headroom: None,
            budget: None,
        }))
    }

    fn fail_plan(&mut self) {
        if let Some(p) = self.xids.as_mut() {
            p.failed = true;
        }
        self.stats.xid_failures = self.stats.xid_failures.saturating_add(1);
    }

    /// After a positioned block: the next index, the gap start, a committed reservation, and the XID outcome.
    pub(super) fn positioned(
        &mut self,
        p: Pos,
        forced: Option<Result<Option<(bool, u64)>, Error>>,
    ) -> Result<(), Error> {
        let Some(plan) = self.xids.as_mut() else {
            return Err(Error::Rejected);
        };
        plan.i = plan.i.checked_add(1).ok_or(Error::Rejected)?;
        // GR-ASTRA-02: an unaligned block's release sample may follow a drain that never held the gate, so the gap's
        // count did not restart there.
        plan.gap_start = p.n_end.filter(|_| p.aligned);
        if let Some(end) = p.reserved {
            self.att_end = end;
        }
        // `None`: the statements never ran (refused before them); otherwise check 5 must hold.
        let (ended, c_b) = match forced {
            None => (true, 0),
            Some(Ok(Some((ok, c_b)))) => (ok, c_b),
            Some(Ok(None)) | Some(Err(_)) => (false, 0),
        };
        #[cfg(feature = "test-hooks")]
        {
            if self.timings.len() >= TIMINGS {
                self.timings.remove(0);
            }
            self.timings.push(BlockTiming {
                index: p.i,
                target: p.t,
                c_b,
                preburned: p.preburned,
                burned: p.burned,
                preburn_us: p.preburn_us,
                hold_us: p.hold_us,
                headroom: p.headroom,
                budget: p.budget,
            });
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = (
            c_b,
            p.preburned,
            p.burned,
            p.preburn_us,
            p.hold_us,
            p.headroom,
            p.budget,
        );
        if p.age_refused {
            // The XID-age refusal (3.5): an operator state; no further burn or attempt.
            self.operator = Some(OperatorState::XidAge);
            self.revoke()?;
        }
        // A failed drain or server check can skip `under` entirely, leaving the segment unreserved.
        if !p.aligned || p.fault || !ended {
            self.fail_plan();
            return Err(Error::Rejected);
        }
        self.stats.positioned = self.stats.positioned.saturating_add(1);
        Ok(())
    }

    /// Attempt start (3.4): `B := att_end`, `m` from `J` planned blocks (the miss reserve included), the span
    /// pre-check and the age stop for all `m` segments. `Ok(true)` is the fixed alarm of a passed reservation
    /// (`N₀ ≥ att_end − 64`): the attempt runs at failure-derived positions and fails.
    pub(super) fn begin_plan(&mut self, store: &mut Store, j: u64) -> Result<bool, Error> {
        self.stopped()?;
        let o = observe(&mut store.client)?;
        // FIXC-ASTRA-02: the passed reservation is decided from the observed N₀ before any fallible planning step, so
        // a horizon error or a span or age refusal (an operator state, kept below) still records the alarm.
        let passed = xid::reservation_passed(self.att_end, o.n);
        if passed {
            self.failed_step.get_or_insert("xid:reservation_passed");
            self.stats.xid_failures = self.stats.xid_failures.saturating_add(1);
        }
        let oldest = o.oldest().map_err(rejected)?;
        let cov = self.anchor()?.cov_xid_b;
        match xid::plan_attempt(self.att_end, o.n, j, cov, oldest) {
            Ok(att) => {
                self.xids = Some(Plan {
                    att,
                    i: 0,
                    oldest,
                    // GR-ASTRA-02: N₀ is no gap restart; an attempt that ends before its first block rebases the tail.
                    gap_start: None,
                    failed: false,
                });
                self.stats.xid_plans = self.stats.xid_plans.saturating_add(1);
                Ok(passed)
            }
            Err(f) => {
                if f.is_operator_state() {
                    // The XID-span or XID-age refusal: no burn, no attempt, serving closed, anchor kept.
                    self.operator = Some(OperatorState::from_fault(f));
                    self.revoke()?;
                }
                Err(Error::Rejected)
            }
        }
    }

    /// Attempt end: the gap since the last positioned block is the tail up to the durable `att_end` (errata r4 §3.4:
    /// `(att_end − R) − N_gap_start − 16`, after the attempt's actual last block, early or failed exits included).
    pub(super) fn end_plan(&mut self, c: &mut Client) {
        if let Some(p) = self.xids.take() {
            let att_end = self.att_end;
            match p.gap_start {
                // The gap's count restarted at this sample under the held gate (no permit outstanding then), and
                // set_budget keeps the count since, so every permit of the gap stays counted.
                Some(n) => self
                    .permit
                    .gate
                    .set_budget(xid::tail_gap(att_end, n).unwrap_or(0)),
                // No such sample (a burn may have committed before a failed one): FIXC-ASTRA-03 and GR-ASTRA-01, the
                // tail from a fresh N at a clean boundary (positive grants closed, admitted writes drained), so no
                // write admitted under the old budget consumes the new tail. `false`: positive grants stay closed until
                // the next gap (fail closed).
                None => {
                    let _published = self.permit.gate.rebase(|| {
                        next_xid(c)
                            .ok()
                            .and_then(|n| xid::tail_gap(att_end, n).ok())
                    });
                }
            }
        }
    }

    /// B2-D1 (B2-opus-01): run this tick's deferred sweep, once, right after the attempt's first positioned block
    /// succeeded and released into an in-segment gap (about 8,170 permits after a segment start): an unpositioned
    /// exclusive hold (the plan is set aside, so the block wrapper takes no position) whose transaction is charged to
    /// that gap, with the sweep's original cutoff. Its outcome decides whether the round may finalize.
    pub(super) fn deferred_sweep(&mut self, store: &mut Store) {
        let Some(Deferred::Owed(cutoff)) = self.deferred else {
            return;
        };
        let in_segment = self
            .xids
            .is_some_and(|p| !p.failed && p.att.position(p.i).is_ok_and(|(_, k)| k > 0));
        if !in_segment {
            return;
        }
        let plan = self.xids.take();
        let gate = self.permit.gate.clone();
        let swept = self.block(store, false, |c, _| {
            if !gate.charge(1) {
                return Err(Error::Disconnected);
            }
            sweep(c, cutoff)
        });
        self.xids = plan;
        if swept.is_ok() {
            self.deferred = None;
            self.swept_at = Some(cutoff);
        } else {
            self.deferred = Some(Deferred::Failed);
            self.failed_step.get_or_insert("sweep");
        }
    }

    /// The first segment start `B` of the active plan.
    pub(super) fn plan_b(&self) -> Result<u64, Error> {
        self.xids.map(|p| p.att.b).ok_or(Error::Rejected)
    }

    /// Accepted 2.4 step 7 at the plan's `B` and the anchor's `L = cov_xid_b`; the span refusal is an operator state.
    pub(super) fn step7(&mut self, c: &mut Client) -> Result<(), Error> {
        // META042 C7b defect 1: without positions there is no `B` for the horizons to reach.
        if crate::defect::on(crate::defect::Defect::NoAlign) {
            return Ok(());
        }
        let b = self.plan_b()?;
        let l = self.anchor()?.cov_xid_b;
        let o = observe(c)?;
        match horizon::step7(b, l, &o) {
            Ok(()) => Ok(()),
            Err(Fault::XidSpan) => {
                self.operator = Some(OperatorState::XidSpan);
                self.revoke()?;
                Err(Error::Rejected)
            }
            Err(_) => Err(Error::Rejected),
        }
    }

    /// The first gap at startup (serving is closed): the tail from the observed `N` to the durable `att_end`.
    pub(super) fn startup_gap(&mut self, store: &mut Store) -> Result<(), Error> {
        let n = next_xid(&mut store.client)?;
        self.permit
            .gate
            .set_gap(xid::tail_gap(self.att_end, n).map_err(rejected)?);
        Ok(())
    }

    /// `J` for an attempt with anchor cut `c`, cut `n` and frontier bound `t_max` (3.4): an upper bound on its
    /// positioned blocks in work-list order, plus the miss reserve. Over-planning only abandons positions;
    /// under-planning fails closed. The accounting is [`planned_j`] (C8D2-ASTRA-05: the tested routine).
    pub(super) fn planned_blocks(&self, c: i64, n: i64, t_max: i64) -> Result<u64, Error> {
        let marker = crate::round::marker::resume(self.anchor()?.marker).is_some();
        // C6: R2's stale-pair Q3 blocks.
        let stale = u64::from(self.stale_record).saturating_add(u64::from(self.stale_map));
        // C8TWIN-D2 (C8D2-ASTRA-02): the owed head is the map's head after the RETIRING completions (with no FREE
        // slot, the first released RETIRING slot), exactly what item 0 executes.
        let head = self.owed_head()?.is_some();
        self.permit.pool.with(|live| {
            let count = |n: usize| u64::try_from(n).map_err(rejected);
            let mut expired = 0u64;
            for (key, _) in live.pool.active() {
                if crate::round::worklist::window_end(key.1).map_err(rejected)? <= n {
                    expired = expired.saturating_add(1);
                }
            }
            Ok(planned_j(&PlanCounts {
                stale,
                marker,
                retiring: count(live.pool.retiring().count())?,
                head,
                expired,
                frontier: count(
                    crate::round::worklist::movable(&live.pool, &live.config.menu, c, n, t_max)
                        .map_err(rejected)?
                        .len(),
                )?,
                free: count(live.pool.free_list().count())?,
            }))
        })
    }

    /// Labelled test view (`test-hooks`): the retained positioned-block timings (C9's block timing and pre-burn
    /// permit headroom).
    #[cfg(feature = "test-hooks")]
    pub fn block_timings(&self) -> Vec<BlockTiming> {
        self.timings.clone()
    }

    /// Labelled test view (`test-hooks`): the durable `att_end` and the anchor's `cov_xid_b` as maintenance holds them.
    #[cfg(feature = "test-hooks")]
    pub fn xid_record(&self) -> Option<(u64, u64)> {
        Some((self.att_end, self.anchor.as_ref()?.cov_xid_b))
    }
}

/// The counts [`Maintenance::planned_blocks`] reads at attempt start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlanCounts {
    /// R2's stale-pair Q3 blocks (0-2).
    pub stale: u64,
    /// A mutable marker resume is due.
    pub marker: bool,
    /// Outstanding RETIRING slots: at most one per key, several only after earlier failed cleanups (C8D2-ASTRA-07).
    pub retiring: u64,
    /// One head canonicalization is owed (C8TWIN-D2 startup obligation or FIX-A).
    pub head: bool,
    /// ACTIVE windows already ended (item 2).
    pub expired: u64,
    /// Movable frontier windows (item 3).
    pub frontier: u64,
    /// FREE slots now.
    pub free: u64,
}

/// `J` from `c` (3.4; C8D2-ASTRA-05): item 0 (stale-pair Q3 blocks, the marker resume with its retries, every
/// outstanding RETIRING slot, the owed head), item 1 (one block per mutable table plus the retries after a failure),
/// items 2-5, the free freezes, quiesce, record pair, final and the miss reserve. The free freezes cover every slot
/// that can be FREE during the attempt in `FREE_FREEZE_BATCH` batches: the FREE slots now plus every slot item 0, 2
/// and 3 release. The rotated head is counted again although rotating it keeps the FREE count (conservative: one
/// extra freeze block at most, only at a batch boundary).
pub(crate) fn planned_j(c: &PlanCounts) -> u64 {
    let head = u64::from(c.head);
    let batch = u64::try_from(crate::round::worklist::FREE_FREEZE_BATCH).unwrap_or(u64::MAX);
    let freeing = c
        .free
        .saturating_add(c.retiring)
        .saturating_add(head)
        .saturating_add(c.expired)
        .saturating_add(c.frontier);
    let freezes = freeing.div_ceil(batch.max(1));
    let mutable = u64::try_from(REWRITE.len()).unwrap_or(u64::MAX);
    c.stale
        .saturating_add(u64::from(c.marker).saturating_mul(MARKER_TRIES))
        .saturating_add(c.retiring)
        .saturating_add(head)
        .saturating_add(mutable)
        .saturating_add(MARKER_TRIES)
        .saturating_add(c.expired)
        .saturating_add(c.frontier)
        .saturating_add(1)
        .saturating_add(freezes)
        .saturating_add(4)
}

#[cfg(test)]
mod tests;
