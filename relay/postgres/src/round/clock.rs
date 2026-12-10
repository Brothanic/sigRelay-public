//! Clock contract (accepted design 2.1; catalog design 3.3 `T_max`, `exp_cov_t`, `D_T`).
//!
//! Four clocks: elapsed `E` (monotonic, counts suspend, comparable only within one boot `β`), wall `W`, and
//! relay time `T`, a high-water clock over a durable baseline. These functions take readings as inputs; the
//! adapter reads the host clocks and persists the record.
use super::{add_i, floor_div_i, mul_i, sub_i, Fault};

/// `R_res`: the one-hour cleanup bound.
pub const R_RES_MS: i64 = 3_600_000;
/// Serving is permitted until the anchor's cut plus 45 minutes (accepted 2.1 timeline).
pub const PERMIT_MS: i64 = 2_700_000;
/// The next round is due 30 minutes after the anchor's cut.
pub const ROUND_MS: i64 = 1_800_000;
/// Clock-divergence threshold: `τ = 2 s + 1000 ppm × ΔE`.
pub const TAU_FIXED_MS: i64 = 2_000;

/// Boot identity `β` (Linux `boot_id`, macOS `kern.bootsessionuuid`); opaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boot(pub [u8; 16]);

/// One reading of `E` and `W` in boot `β`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub e_ms: i64,
    pub boot: Boot,
    pub w_ms: i64,
}

/// A reading with its relay time: the anchor `cov_*`, the cut `r_k`, or the durable baseline `hw_*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub e_ms: i64,
    pub boot: Boot,
    pub w_ms: i64,
    pub t_ms: i64,
}

impl Stamp {
    /// Relay time at elapsed `e_ms` in the same boot: `T = T_b + (E − E_b)`. A reading before the baseline (a
    /// non-monotonic `E`) fails closed.
    pub fn relay_time(&self, e_ms: i64) -> Result<i64, Fault> {
        add_i(self.t_ms, self.elapsed_since(e_ms)?)
    }

    fn elapsed_since(&self, e_ms: i64) -> Result<i64, Fault> {
        let elapsed = sub_i(e_ms, self.e_ms)?;
        if elapsed < 0 {
            return Err(Fault::Arithmetic);
        }
        Ok(elapsed)
    }

    /// The high-water candidate at reading `now` (same boot): `T_c = max(W_c, T_b + (E_c − E_b))`.
    /// An adopted wall advance beyond the drift tolerance counts in the same transaction as the baseline.
    pub fn candidate(&self, now: Reading) -> Result<BaselineUpdate, Fault> {
        if now.boot != self.boot {
            return Err(Fault::Arithmetic);
        }
        let elapsed = self.elapsed_since(now.e_ms)?;
        let projected = add_i(self.t_ms, elapsed)?;
        let anomaly = exceeds_tolerance(sub_i(now.w_ms, projected)?, elapsed)?;
        Ok(BaselineUpdate::new(now, projected, anomaly))
    }
}

/// A high-water update and whether it detected a clock anomaly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaselineUpdate {
    pub baseline: Stamp,
    pub anomaly: bool,
}

impl BaselineUpdate {
    fn new(now: Reading, projected: i64, anomaly: bool) -> Self {
        Self {
            baseline: Stamp {
                e_ms: now.e_ms,
                boot: now.boot,
                w_ms: now.w_ms,
                t_ms: now.w_ms.max(projected),
            },
            anomaly,
        }
    }
}

/// Same boot: use the ordinary high-water update. Different boot:
/// `T₀ = max(W_now, hw_t + max(W_now − hw_w, E_now))`, with an anomaly on a cross-boot setback.
pub fn startup_baseline(hw: &Stamp, now: Reading) -> Result<BaselineUpdate, Fault> {
    if now.boot == hw.boot {
        if now.e_ms < hw.e_ms {
            return Err(Fault::Record);
        }
        return hw.candidate(now);
    }
    let wall = sub_i(now.w_ms, hw.w_ms)?;
    let projected = add_i(hw.t_ms, wall.max(now.e_ms))?;
    Ok(BaselineUpdate::new(now, projected, wall < now.e_ms))
}

/// Whether the anchor deadline `D = cov + R_res` has passed at `now`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeadlineCheck {
    pub passed: bool,
    /// Cross-boot wall clock set back (`W_now − cov_w < E_now`); the obligation then counts as missed.
    pub anomaly: bool,
}

/// Same boot: passed when `E_now > cov_e + R_res` (a reading exactly at `D` is on time). Different boot:
/// `elapsed = max(W_now − cov_w, E_now)`, passed when `elapsed > R_res`, and always passed on an anomaly.
pub fn deadline(cov: &Stamp, now: Reading) -> Result<DeadlineCheck, Fault> {
    if now.boot == cov.boot {
        let d = add_i(cov.e_ms, R_RES_MS)?;
        return Ok(DeadlineCheck {
            passed: now.e_ms > d,
            anomaly: false,
        });
    }
    let wall = sub_i(now.w_ms, cov.w_ms)?;
    let anomaly = wall < now.e_ms;
    Ok(DeadlineCheck {
        passed: anomaly || wall.max(now.e_ms) > R_RES_MS,
        anomaly,
    })
}

/// `exp_cov_t := ⌊n/W⌋·W` (3.3, N4): every item with an expiry below it is physically removed by the round.
pub fn exp_cov_t(cut_t_ms: i64) -> Result<i64, Fault> {
    mul_i(floor_div_i(cut_t_ms, crate::WINDOW_MS)?, crate::WINDOW_MS)
}

/// The outstanding expiry obligation's deadline `D_T = exp_cov_t(old) + R_res`, in relay time.
pub fn expiry_deadline(exp_cov_t_ms: i64) -> Result<i64, Fault> {
    add_i(exp_cov_t_ms, R_RES_MS)
}

/// `T_max = hw_t + (cov_e + 45 min − hw_e)` (3.3): the largest relay time any serving operation could have read
/// since the anchor, from the baseline installed at the anchor's success (same boot as `cov`).
pub fn t_max(baseline_at_anchor: &Stamp, cov: &Stamp) -> Result<i64, Fault> {
    if baseline_at_anchor.boot != cov.boot {
        return Err(Fault::Record);
    }
    let horizon = add_i(cov.e_ms, PERMIT_MS)?;
    add_i(
        baseline_at_anchor.t_ms,
        sub_i(horizon, baseline_at_anchor.e_ms)?,
    )
}

/// The frontier bound the attempt uses (catalog design 3.3; META042 CLOCK interpretation): [`t_max`] over the durable
/// baseline `hw` when it is in the anchor's boot, and never below `hw_t`. Between the anchor's success and the next
/// startup, `hw` is the baseline installed at that success, so this is 3.3's `T_max` (or `hw_t` when the final
/// transaction came more than 45 minutes after the cut, when serving could no longer read). After a startup write,
/// `hw_t = T₀` is at least every value any earlier read returned (restart-safe, accepted 2.1), and serving stays
/// closed until the next success, so `hw_t` bounds every read since the anchor; in the anchor's boot the formula over
/// that `hw` is larger still. Larger is conservative: more moves, never fewer.
pub fn frontier_t_max(hw: &Stamp, cov: &Stamp) -> Result<i64, Fault> {
    if hw.boot != cov.boot {
        return Ok(hw.t_ms);
    }
    Ok(hw.t_ms.max(t_max(hw, cov)?))
}

/// Serving containment: permitted only until `cov_e + 45 min`, in the anchor's boot. In another boot serving is
/// closed until a new attempt succeeds (R5), so this returns false.
pub fn serving_permitted(cov: &Stamp, now: Reading) -> Result<bool, Fault> {
    Ok(now.boot == cov.boot && now.e_ms <= add_i(cov.e_ms, PERMIT_MS)?)
}

/// Count backward steps at ticks. Forward steps are counted when a baseline adopts them.
pub fn stepped_back(last: Reading, now: Reading) -> Result<bool, Fault> {
    if last.boot != now.boot {
        return Err(Fault::Arithmetic);
    }
    let elapsed = sub_i(now.e_ms, last.e_ms)?;
    if elapsed < 0 {
        return Err(Fault::Arithmetic);
    }
    let wall = sub_i(now.w_ms, last.w_ms)?;
    exceeds_tolerance(sub_i(elapsed, wall)?, elapsed)
}

fn exceeds_tolerance(gap_ms: i64, elapsed_ms: i64) -> Result<bool, Fault> {
    // For integer milliseconds, gap > τ is equivalent to gap > floor(τ).
    Ok(gap_ms > add_i(TAU_FIXED_MS, floor_div_i(elapsed_ms, 1_000)?)?)
}

/// The miss-accounting fields of the round record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Misses {
    pub seq: i64,
    pub missed: i64,
    pub missed_seq: i64,
}

impl Misses {
    /// Rules 1 and 3 (between bounded steps, and at startup before anything else): when `D` or `D_T` has passed
    /// and this anchor's miss is not yet counted, return the record values of the miss write. Between steps this
    /// runs only until `E_verify` is recorded; after that, only [`Misses::discharge`] evaluates.
    pub fn miss_write(&self, d_passed: bool, d_t_passed: bool) -> Result<Option<Misses>, Fault> {
        if !(d_passed || d_t_passed) || self.missed_seq == self.seq {
            return Ok(None);
        }
        Ok(Some(Misses {
            seq: self.seq,
            missed: add_i(self.missed, 1)?,
            missed_seq: self.seq,
        }))
    }

    /// Rule 2, atomic with discharge in the final record transaction: `missed += late AND missed_seq ≠ seq_old`,
    /// `missed_seq` accordingly, and `seq := seq_old + 1`.
    pub fn discharge(&self, late: bool) -> Result<Misses, Fault> {
        let count = late && self.missed_seq != self.seq;
        Ok(Misses {
            seq: add_i(self.seq, 1)?,
            missed: if count {
                add_i(self.missed, 1)?
            } else {
                self.missed
            },
            missed_seq: if count { self.seq } else { self.missed_seq },
        })
    }
}

/// `late := E_verify > D OR T(E_verify) > D_T` (3.3, N4), with the cross-boot rule for `D` evaluated at
/// `E_verify`.
pub fn late_at_verify(
    cov: &Stamp,
    verify: Reading,
    t_verify_ms: i64,
    d_t_ms: i64,
) -> Result<bool, Fault> {
    Ok(deadline(cov, verify)?.passed || t_verify_ms > d_t_ms)
}

#[cfg(test)]
mod tests;
