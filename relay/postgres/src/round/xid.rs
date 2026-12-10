//! XID planner (catalog design 3.4 with the round-3 reservation order; accepted 2.5 for the span check; 3.5 for
//! the age stop). Pure arithmetic over full (64-bit) transaction IDs; the adapter observes `N` and burns.
//!
//! An attempt (round or recovery pass) starts at `B := att_end` and runs block `i` at
//! `t_i = B + ⌊i/127⌋·2²⁰ + 64 + (i mod 127)·2¹³`. Each segment is reserved by its own segment-start block, inside
//! the gate, after the pre-burn (round 3; P0 reserved before the pre-burn, see the tests).
use super::{add_u, ceil_div_u, mul_u, sub_u, Fault};

/// One pg_xact segment of full XIDs.
pub const SEG: u64 = 1 << 20;
/// In-segment spacing of block positions.
pub const DELTA: u64 = 1 << 13;
/// Offset of the first position in a segment (covers the reserved skip at an epoch start).
pub const MARGIN: u64 = 64;
/// Positions per full segment.
pub const PER_SEG: u64 = 127;
/// Positions in an attempt's last segment.
pub const LAST_SEG_MAX: u64 = 63;
/// Pre-burn reserve `R`: the pre-burn stops at `S − R` and the in-gate burn covers the rest.
pub const RESERVE: u64 = 1 << 13;
/// Margin subtracted from every gap's permit budget.
pub const GAP_MARGIN: u64 = 16;
/// META042 CLOCK (decision CLOCK-D4 P2): the startup XID allowance `A`. A segment start's pre-burn cap leaves it
/// unused, so a crash at `segment.after_preburn` leaves `N ≤ S − 128 − A` for the pre-first-burn startup writes.
pub const R1B_ALLOWANCE: u64 = 256;
/// Remaining permits once a segment-start pre-burn begins (serving's share is this less the maintenance reserve).
pub const PREBURN_PERMITS: u64 = RESERVE - 128 - R1B_ALLOWANCE;
/// META042 CLOCK (decision CLOCK-D4 P1): a pre-first-burn startup write (R1b's miss and baseline writes, the single
/// initial startup sweep) is admitted only while the observed `N ≤ att_end − 129`, inside its exclusive hold.
pub const STARTUP_ADMIT_BELOW: u64 = 129;
/// After it, `N ≤ att_end − 128`; a larger value is the fixed unsupported-consumer alarm.
pub const STARTUP_AFTER_BELOW: u64 = 128;
/// Iteration cap of an in-segment burn.
pub const BLOCK_BURN_CAP: u64 = DELTA + (1 << 12);
/// Iteration cap of a segment-start pre-burn or burn.
pub const SEGMENT_BURN_CAP: u64 = 2 * SEG + (1 << 12);
/// Span bound of accepted 2.5: `B + m·2²⁰ − cov_xid_b ≤ 2³¹`.
pub const SPAN_MAX: u64 = 1 << 31;
/// Age stop: `end − min(relfrozenxid, datfrozenxid) < A_stop`.
pub const A_STOP: u64 = 1_400_000_000;
/// Supported-path bound on the distance from `N₀` to the next attempt's first target, however many crashes.
pub const DISTANCE_MAX: u64 = SEG + RESERVE + MARGIN;

/// The smallest boundary `b` with `N_init ≤ b − 2R`: the initial `att_end`.
pub fn initial_att_end(n_init: u64) -> Result<u64, Fault> {
    mul_u(ceil_div_u(add_u(n_init, 2 * RESERVE)?, SEG)?, SEG)
}

/// `cov_xid_b` at initialization: `⌊N_init / 2²⁰⌋ × 2²⁰` (accepted 2.1).
pub fn initial_cov_xid_b(n_init: u64) -> u64 {
    n_init & !(SEG - 1)
}

/// The smallest boundary strictly above `n`.
pub fn next_boundary_above(n: u64) -> Result<u64, Fault> {
    add_u(n & !(SEG - 1), SEG)
}

/// R1a: `cov_xid_b ≤ N`, `att_end ≥ cov_xid_b`, `N < att_end − 64`, and both values on boundaries.
pub fn validate_record(cov_xid_b: u64, att_end: u64, n: u64) -> Result<(), Fault> {
    let aligned = cov_xid_b.is_multiple_of(SEG) && att_end.is_multiple_of(SEG);
    let ordered = cov_xid_b <= n && att_end >= cov_xid_b;
    let below = att_end.checked_sub(MARGIN).is_some_and(|limit| n < limit);
    if aligned && ordered && below {
        Ok(())
    } else {
        Err(Fault::Record)
    }
}

/// Segment count for `J` planned blocks (including the miss reserve): `m = 1 + max(0, ⌈(J − 63)/127⌉)`.
pub fn segments(j: u64) -> Result<u64, Fault> {
    add_u(1, ceil_div_u(j.saturating_sub(LAST_SEG_MAX), PER_SEG)?)
}

/// Block positions available in `m` segments: full segments hold 127, the last one 63.
pub fn capacity(m: u64) -> Result<u64, Fault> {
    add_u(mul_u(sub_u(m, 1)?, PER_SEG)?, LAST_SEG_MAX)
}

/// Accepted 2.5 span pre-check, generalized to `m` segments.
pub fn span_check(b: u64, m: u64, cov_xid_b: u64) -> Result<(), Fault> {
    let end = add_u(b, mul_u(m, SEG)?)?;
    match end.checked_sub(cov_xid_b) {
        Some(span) if span <= SPAN_MAX => Ok(()),
        _ => Err(Fault::XidSpan),
    }
}

#[cfg(feature = "test-hooks")]
std::thread_local! {
    static TEST_AGE_STOP: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// C8-D2 labelled test threshold; None restores the production threshold.
/// Maintenance's synchronous age checks run on the calling test thread.
#[cfg(feature = "test-hooks")]
pub fn set_test_age_stop(stop: Option<u64>) {
    TEST_AGE_STOP.with(|value| value.set(stop));
}

/// Age stop (3.5) for a planned or reserved end: `end − oldest < A_stop`, where `oldest` is the minimum of the
/// projected `relfrozenxid` and `datfrozenxid` as full XIDs. An `oldest` above `end` is an invalid input.
pub fn age_stop(end: u64, oldest: u64) -> Result<(), Fault> {
    #[cfg(feature = "test-hooks")]
    let stop = TEST_AGE_STOP.with(|value| value.get().unwrap_or(A_STOP));
    #[cfg(not(feature = "test-hooks"))]
    let stop = A_STOP;
    match end.checked_sub(oldest) {
        Some(age) if age < stop => Ok(()),
        Some(_) => Err(Fault::XidAge),
        None => Err(Fault::Arithmetic),
    }
}

/// An attempt's XID plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attempt {
    /// First segment start.
    pub b: u64,
    /// Planned segments.
    pub m: u64,
    /// Planned blocks, including one reserve for a miss write.
    pub j: u64,
    /// `N₀ ≥ att_end − 64`: an unsupported consumer passed the reservation. The caller raises the fixed alarm and
    /// discloses the failure; `b` is then the next boundary above `N₀ + 2R`.
    pub reservation_passed: bool,
}

/// `N₀ ≥ att_end − 64`: an unsupported consumer passed the reservation (3.4, the fixed alarm). It depends on the
/// observed `N₀` alone, so the caller decides it before any fallible planning step and a span or age refusal keeps it
/// (META042 audit FIXC-ASTRA-02).
pub fn reservation_passed(att_end: u64, n0: u64) -> bool {
    att_end.checked_sub(MARGIN).is_none_or(|limit| n0 >= limit)
}

/// Attempt start (3.4): `B := att_end`, `m` from `J`, the span pre-check and the age stop for all `m` segments.
/// No reservation is written here; each segment-start block reserves its own segment.
pub fn plan_attempt(
    att_end: u64,
    n0: u64,
    j: u64,
    cov_xid_b: u64,
    oldest: u64,
) -> Result<Attempt, Fault> {
    let passed = reservation_passed(att_end, n0);
    let b = if passed {
        next_boundary_above(add_u(n0, 2 * RESERVE)?)?
    } else {
        att_end
    };
    let m = segments(j)?;
    span_check(b, m, cov_xid_b)?;
    age_stop(add_u(b, mul_u(m, SEG)?)?, oldest)?;
    Ok(Attempt {
        b,
        m,
        j,
        reservation_passed: passed,
    })
}

impl Attempt {
    /// Segment `s` start `S_s = B + s·2²⁰`.
    pub fn segment_start(&self, s: u64) -> Result<u64, Fault> {
        add_u(self.b, mul_u(s, SEG)?)
    }
    /// Segment and in-segment index of block `i`, failing closed beyond the planned positions.
    pub fn position(&self, i: u64) -> Result<(u64, u64), Fault> {
        let s = i / PER_SEG;
        let p = i % PER_SEG;
        let last = sub_u(self.m, 1)?;
        if s > last || (s == last && p >= LAST_SEG_MAX) {
            return Err(Fault::Positions);
        }
        Ok((s, p))
    }
    /// Target `t_i = S_s + 64 + p·Δ`.
    pub fn target(&self, i: u64) -> Result<u64, Fault> {
        let (s, p) = self.position(i)?;
        add_u(add_u(self.segment_start(s)?, MARGIN)?, mul_u(p, DELTA)?)
    }
    /// The burn iteration cap of block `i`.
    pub fn burn_cap(&self, i: u64) -> Result<u64, Fault> {
        let (_, p) = self.position(i)?;
        Ok(if p == 0 {
            SEGMENT_BURN_CAP
        } else {
            BLOCK_BURN_CAP
        })
    }
    /// The segment-start protocol of block `i`, or `None` for an in-segment block.
    pub fn segment_start_plan(&self, i: u64) -> Result<Option<SegmentStart>, Fault> {
        let (s, p) = self.position(i)?;
        if p != 0 {
            return Ok(None);
        }
        SegmentStart::at(self.segment_start(s)?).map(Some)
    }
    /// Permit budget of the gap that opens when block `i` ends. The executor states how the attempt continues;
    /// the planner never infers it from `J` (which includes the optional miss position) or from segment capacity:
    /// - [`After::NextBlock`]: block `i + 1` runs next at its position, so the gap ends at its target (in-segment:
    ///   `t_{i+1} − (t_i + c_i) − 16`), or at `S − R` before a segment start. Block `i + 1` must exist.
    /// - [`After::LastBlock`]: block `i` completed and was the attempt's last; the tail runs to the next attempt's
    ///   first segment start `S' = att_end_after` (errata r4 §3.4): `(att_end − R) − (t_i + c_i) − 16`.
    /// - [`After::Failed`]: the attempt stopped at or in block `i` (an early or failed exit, abandoning its unused
    ///   positions); the tail starts at the observed `N`: `(att_end − R) − N − 16`.
    pub fn gap_after(
        &self,
        i: u64,
        c_i: u64,
        after: After,
        att_end_after: u64,
    ) -> Result<u64, Fault> {
        let completed = add_u(self.target(i)?, c_i)?;
        match after {
            After::NextBlock => {
                let next = add_u(i, 1)?;
                match self.position(next)? {
                    (s, 0) => gap_before_segment_start(self.segment_start(s)?, completed),
                    _ => gap_in_segment(self.target(next)?, completed),
                }
            }
            After::LastBlock => tail_gap(att_end_after, completed),
            After::Failed { n_observed } => tail_gap(att_end_after, n_observed),
        }
    }
}

/// How an attempt continues after a block, chosen by the executor when the block ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// The next planned block runs.
    NextBlock,
    /// The block completed and was the attempt's last (the miss reserve unused or already consumed).
    LastBlock,
    /// The attempt failed or stopped early; `n_observed` is the next XID read after the failure.
    Failed { n_observed: u64 },
}

/// Tail budget up to the next attempt's first segment start `S' = att_end` (the durable value after this attempt):
/// `(att_end − R) − N_gap_start − 16`, zero when no room is left.
pub fn tail_gap(att_end: u64, n_gap_start: u64) -> Result<u64, Fault> {
    gap_before_segment_start(att_end, n_gap_start)
}

/// The segment-start block (3.4 steps 1-7) at `S`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentStart {
    pub start: u64,
    /// Step 2: pre-burn outside the gate to `S − R`, capped at [`SEGMENT_BURN_CAP`] iterations.
    pub preburn_target: u64,
    /// Step 1: the gap's remaining serving permits when the pre-burn begins.
    pub permit_cap: u64,
    /// Step 6: burn under the gate to `S + 64`.
    pub burn_target: u64,
}

impl SegmentStart {
    pub fn at(start: u64) -> Result<Self, Fault> {
        Ok(SegmentStart {
            start,
            preburn_target: sub_u(start, RESERVE)?,
            permit_cap: PREBURN_PERMITS,
            burn_target: add_u(start, MARGIN)?,
        })
    }
    /// Step 4: the reservation to commit inside the gate, below the boundary, after the pre-burn: `Some(S + 2²⁰)`
    /// when `att_end < S + 2²⁰`. The caller repeats the age stop for this end (step 5).
    pub fn reservation(&self, att_end: u64) -> Result<Option<u64>, Fault> {
        let end = add_u(self.start, SEG)?;
        Ok((att_end < end).then_some(end))
    }
    /// The bound at the gate: `N ≤ S − 127`. A larger observation means an unsupported consumer; the reservation
    /// must still commit below `S` (its XID is the next one), so the caller fails the block before writing.
    pub fn gate_bound(&self) -> Result<u64, Fault> {
        sub_u(self.start, 127)
    }
}

/// D4 P1: whether a pre-first-burn startup write may run at the observed `n` (one XID, so afterwards
/// `N ≤ att_end − 128`, which keeps R5's first segment-start gate check `N ≤ att_end − 127`).
pub fn startup_admits(att_end: u64, n: u64) -> Result<bool, Fault> {
    Ok(n <= sub_u(att_end, STARTUP_ADMIT_BELOW)?)
}

/// D4 P1: the post-write bound `N ≤ att_end − 128`.
pub fn startup_after_ok(att_end: u64, n: u64) -> Result<bool, Fault> {
    Ok(n <= sub_u(att_end, STARTUP_AFTER_BELOW)?)
}

/// In-segment gap before block `i`: `t_i − (t_{i−1} + c_{i−1}) − 16` permits (no pre-burn and no cap).
pub fn gap_in_segment(t_i: u64, n_gap_start: u64) -> Result<u64, Fault> {
    Ok(t_i
        .checked_sub(n_gap_start)
        .ok_or(Fault::XidMismatch)?
        .saturating_sub(GAP_MARGIN))
}

/// Gap before a segment start `S` (and the tail before the next attempt's first segment):
/// `(S − R) − N_gap_start − 16` permits, zero when no room is left.
pub fn gap_before_segment_start(start: u64, n_gap_start: u64) -> Result<u64, Fault> {
    Ok(sub_u(start, RESERVE)?
        .saturating_sub(n_gap_start)
        .saturating_sub(GAP_MARGIN))
}

/// The pure permit counter of one gap. C3 owns the real counter with waiting and the retryable refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Permits {
    pub budget: u64,
    pub used: u64,
}

impl Permits {
    pub fn new(budget: u64) -> Self {
        Permits { budget, used: 0 }
    }
    /// Take one permit; `false` means the writer waits for the next gap (then `Disconnected`).
    pub fn take(&mut self) -> bool {
        match self.used.checked_add(1) {
            Some(used) if used <= self.budget => {
                self.used = used;
                true
            }
            _ => false,
        }
    }
    /// Step 1 of a segment start: cap the remaining permits at `cap`.
    pub fn cap_remaining(&mut self, cap: u64) {
        let limit = self.used.saturating_add(cap);
        self.budget = self.budget.min(limit);
    }
}

/// Burn length to reach `t` from the observed `n`; an observation above the target is an overshoot.
pub fn burn_length(n: u64, t: u64) -> Result<u64, Fault> {
    t.checked_sub(n).ok_or(Fault::Overshoot)
}

/// XIDs per burn batch: one simple query of this many XID-only top-level transactions (`sql::burn`, META042 C5b).
pub const BURN_BATCH: u64 = 1024;

/// The next burn batch toward an exact target `t` (3.4 check 1), from the observed `n` after `burned` XIDs of this
/// burn: `None` once `n = t`. It never goes past `t`, the remaining cap, [`BURN_BATCH`] or the next epoch start (the
/// engine skips the reserved xids 0–2 there, so the burn re-reads `N` after crossing). `n > t` is an overshoot; a
/// spent cap before `t` is cap exhaustion (3.4: the attempt fails before any catalog write of the block).
pub fn burn_batch(n: u64, t: u64, burned: u64, cap: u64) -> Result<Option<u64>, Fault> {
    match n.cmp(&t) {
        std::cmp::Ordering::Equal => Ok(None),
        std::cmp::Ordering::Greater => Err(Fault::Overshoot),
        std::cmp::Ordering::Less => batch(n, t, burned, cap).map(Some),
    }
}

/// The next pre-burn batch toward `S − R` (3.4 step 2), outside the gate: serving may consume concurrently, so the
/// pre-burn loops on the observed `n` and stops at or past its target (`None`); it is bounded by its own cap.
pub fn preburn_batch(n: u64, target: u64, burned: u64, cap: u64) -> Result<Option<u64>, Fault> {
    if n >= target {
        return Ok(None);
    }
    batch(n, target, burned, cap).map(Some)
}

fn batch(n: u64, t: u64, burned: u64, cap: u64) -> Result<u64, Fault> {
    let left = cap
        .checked_sub(burned)
        .filter(|l| *l > 0)
        .ok_or(Fault::BurnCap)?;
    let epoch_end = add_u(n | 0xFFFF_FFFF, 1)?;
    Ok(sub_u(t, n)?
        .min(left)
        .min(BURN_BATCH)
        .min(sub_u(epoch_end, n)?))
}

/// Check 2: after the burn, `N = t_i` exactly. Below means the burn stopped at its cap; above, an overshoot.
pub fn check_start(n: u64, t: u64) -> Result<(), Fault> {
    match n.cmp(&t) {
        std::cmp::Ordering::Equal => Ok(()),
        std::cmp::Ordering::Less => Err(Fault::BurnCap),
        std::cmp::Ordering::Greater => Err(Fault::Overshoot),
    }
}

/// Check 4: the block's `k`-th forced XID equals `t_i + k`.
pub fn check_forced(xid: u64, t: u64, k: u64) -> Result<(), Fault> {
    if xid == add_u(t, k)? {
        Ok(())
    } else {
        Err(Fault::XidMismatch)
    }
}

#[cfg(test)]
mod tests;
