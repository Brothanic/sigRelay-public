#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic clock fixtures and assertions"
)]
use super::*;

const B1: Boot = Boot([1; 16]);
const B2: Boot = Boot([2; 16]);
const S: i64 = 1_000;

fn rd(e: i64, boot: Boot, w: i64) -> Reading {
    Reading {
        e_ms: e,
        boot,
        w_ms: w,
    }
}
fn st(e: i64, boot: Boot, w: i64, t: i64) -> Stamp {
    Stamp {
        e_ms: e,
        boot,
        w_ms: w,
        t_ms: t,
    }
}

/// Accepted 2.1 example: a forward step, a correction, then a restart in the same boot (seconds as ms).
#[test]
fn forward_step_correction_restart_example() {
    let durable = st(0, B1, 0, 0);
    // E = 10: W stepped to 3600; not adopted, T follows E.
    assert_eq!(durable.relay_time(10 * S).unwrap(), 10 * S);
    // E = 12: the final transaction commits the candidate max(3602, 12) and installs it.
    let update = durable.candidate(rd(12 * S, B1, 3602 * S)).unwrap();
    assert!(update.anomaly);
    let installed = update.baseline;
    assert_eq!(installed.t_ms, 3602 * S);
    // E = 13: W corrected to 13; T keeps advancing with E.
    assert_eq!(installed.relay_time(13 * S).unwrap(), 3603 * S);
    // E = 20: restart, W = 20.
    let r = startup_baseline(&installed, rd(20 * S, B1, 20 * S)).unwrap();
    assert_eq!(r.baseline.t_ms, 3610 * S);
    assert!(!r.anomaly);
    // A crash before the commit at E = 12: every returned value was at most 12; startup gives max(20, 0 + 20).
    let r = startup_baseline(&durable, rd(20 * S, B1, 20 * S)).unwrap();
    assert_eq!(r.baseline.t_ms, 20 * S);
}

#[test]
fn relay_time_never_gains_from_backward_steps_and_never_lags_elapsed() {
    let mut b = st(100, B1, 5_000, 9_000);
    for (e, w) in [(150, 1_000), (400, 0), (900, 99_000), (1_000, 2_000)] {
        let c = b.candidate(rd(e, B1, w)).unwrap().baseline;
        // The candidate is never below the current function at E_c, so T never decreases.
        assert!(c.t_ms >= b.relay_time(e).unwrap());
        // No extra lifetime: T advances at least as fast as E.
        assert!(c.t_ms - b.t_ms >= e - b.e_ms);
        b = c; // installed once durable
    }
    assert_eq!(
        b.t_ms, 99_100,
        "the forward step is kept; the backward wall reading is ignored"
    );
    // Readings before the baseline (non-monotonic E) fail closed.
    assert_eq!(b.relay_time(99), Err(Fault::Arithmetic));
    assert_eq!(b.candidate(rd(200, B2, 0)), Err(Fault::Arithmetic));
}

#[test]
fn startup_across_boots_uses_downtime_rule_and_flags_setback() {
    let hw = st(50_000, B1, 1_000_000, 2_000_000);
    // Wall advanced 600 s, uptime 30 s: credit the wall delta.
    let r = startup_baseline(&hw, rd(30_000, B2, 1_600_000)).unwrap();
    assert_eq!(r.baseline.t_ms, 2_600_000);
    assert!(!r.anomaly);
    // Wall set back across the reboot (delta 10 s < uptime 180 s): credit uptime, flag the anomaly.
    let r = startup_baseline(&hw, rd(180_000, B2, 1_010_000)).unwrap();
    assert_eq!(r.baseline.t_ms, 2_180_000);
    assert!(r.anomaly);
    // A forward-stepped wall clock is credited as downtime (items can expire early: availability, not privacy).
    let r = startup_baseline(&hw, rd(1_000, B2, 9_000_000)).unwrap();
    assert_eq!(r.baseline.t_ms, 10_000_000);
    // Same boot with E behind hw_e is an invalid record.
    assert_eq!(startup_baseline(&hw, rd(49_999, B1, 0)), Err(Fault::Record));
}

#[test]
fn deadline_same_boot_is_on_time_exactly_at_d() {
    let cov = st(10_000, B1, 0, 0);
    let at = |e| deadline(&cov, rd(e, B1, 0)).unwrap();
    assert!(!at(10_000 + R_RES_MS).passed);
    assert!(at(10_000 + R_RES_MS + 1).passed);
    // Wall steps do not matter within one boot.
    assert!(!deadline(&cov, rd(20_000, B1, i64::MAX / 2)).unwrap().passed);
}

#[test]
fn deadline_cross_boot() {
    let cov = st(10_000, B1, 5_000_000, 0);
    let at = |e, w| deadline(&cov, rd(e, B2, w)).unwrap();
    assert_eq!(
        at(60_000, 5_000_000 + R_RES_MS),
        DeadlineCheck {
            passed: false,
            anomaly: false
        }
    );
    assert!(at(60_000, 5_000_001 + R_RES_MS).passed);
    // Uptime alone exceeds R_res.
    assert!(at(R_RES_MS + 1, 5_000_000 + R_RES_MS + 2).passed);
    // Wall set back across the reboot: counted as missed.
    let c = at(120_000, 5_060_000);
    assert!(c.passed && c.anomaly);
}

#[test]
fn expiry_coverage_and_deadline() {
    let w = crate::WINDOW_MS;
    assert_eq!(exp_cov_t(0).unwrap(), 0);
    assert_eq!(exp_cov_t(w - 1).unwrap(), 0);
    assert_eq!(exp_cov_t(7 * w + 5).unwrap(), 7 * w);
    assert_eq!(exp_cov_t(-1).unwrap(), -w);
    assert_eq!(expiry_deadline(7 * w).unwrap(), 7 * w + R_RES_MS);
    assert_eq!(expiry_deadline(i64::MAX), Err(Fault::Arithmetic));
}

#[test]
fn t_max_and_serving_permit() {
    // Anchor cut at E = 1000 s; baseline installed at success E = 1010 s with T = 5000 s.
    let cov = st(1_000 * S, B1, 0, 4_990 * S);
    let base = st(1_010 * S, B1, 0, 5_000 * S);
    assert_eq!(
        t_max(&base, &cov).unwrap(),
        5_000 * S + (1_000 * S + PERMIT_MS - 1_010 * S)
    );
    assert_eq!(t_max(&st(0, B2, 0, 0), &cov), Err(Fault::Record));
    assert!(serving_permitted(&cov, rd(1_000 * S + PERMIT_MS, B1, 0)).unwrap());
    assert!(!serving_permitted(&cov, rd(1_000 * S + PERMIT_MS + 1, B1, 0)).unwrap());
    assert!(!serving_permitted(&cov, rd(0, B2, 0)).unwrap());
}

#[test]
fn divergence_threshold_is_exact() {
    let a = rd(0, B1, 0);
    // ΔE = 60 s: τ = 2 s + 60 ms.
    let base = st(0, B1, 0, 0);
    for (wall, anomaly) in [(62_060, false), (62_061, true)] {
        let reading = rd(60_000, B1, wall);
        assert_eq!(base.candidate(reading).unwrap().anomaly, anomaly);
        assert!(!stepped_back(a, reading).unwrap());
    }
    assert!(!stepped_back(a, rd(60_000, B1, 57_940)).unwrap());
    assert!(stepped_back(a, rd(60_000, B1, 57_939)).unwrap());
    assert_eq!(stepped_back(a, rd(60_000, B2, 0)), Err(Fault::Arithmetic));
    assert_eq!(stepped_back(rd(5, B1, 0), a), Err(Fault::Arithmetic));
}

#[test]
fn miss_accounting_is_once_only() {
    let m = Misses {
        seq: 7,
        missed: 2,
        missed_seq: 5,
    };
    assert_eq!(m.miss_write(false, false).unwrap(), None);
    let w = m.miss_write(true, false).unwrap().unwrap();
    assert_eq!(
        w,
        Misses {
            seq: 7,
            missed: 3,
            missed_seq: 7
        }
    );
    // Second crossing, or startup after a counted miss: nothing more.
    assert_eq!(w.miss_write(true, true).unwrap(), None);
    // D_T alone also triggers.
    assert!(m.miss_write(false, true).unwrap().is_some());
    // Discharge after a counted miss does not count again; the anchor advances.
    assert_eq!(
        w.discharge(true).unwrap(),
        Misses {
            seq: 8,
            missed: 3,
            missed_seq: 7
        }
    );
    // Discharge late without a prior write counts once.
    assert_eq!(
        m.discharge(true).unwrap(),
        Misses {
            seq: 8,
            missed: 3,
            missed_seq: 7
        }
    );
    // On-time discharge.
    assert_eq!(
        m.discharge(false).unwrap(),
        Misses {
            seq: 8,
            missed: 2,
            missed_seq: 5
        }
    );
}

/// A crash while reporting rolls back the miss write: the same obligation is evaluated again against the same
/// `D` and cannot become an on-time discharge.
#[test]
fn crash_during_miss_write_cannot_turn_on_time() {
    let cov = st(0, B1, 0, 0);
    let m = Misses {
        seq: 3,
        missed: 0,
        missed_seq: 0,
    };
    let after = rd(R_RES_MS + 5, B1, 0);
    assert!(deadline(&cov, after).unwrap().passed);
    // The write is lost; startup in a new boot re-evaluates with the cross-boot rule.
    let restart = rd(1_000, B2, R_RES_MS + 10);
    assert!(deadline(&cov, restart).unwrap().passed);
    assert!(m.miss_write(true, false).unwrap().is_some());
    assert!(late_at_verify(&cov, restart, 0, i64::MAX).unwrap());
}

#[test]
fn late_at_verify_checks_both_deadlines() {
    let cov = st(0, B1, 0, 0);
    let on_time = rd(R_RES_MS, B1, 0);
    assert!(!late_at_verify(&cov, on_time, 100, 100).unwrap());
    assert!(late_at_verify(&cov, on_time, 101, 100).unwrap());
    assert!(late_at_verify(&cov, rd(R_RES_MS + 1, B1, 0), 0, 100).unwrap());
}

#[test]
fn frontier_t_max_is_the_anchor_bound_and_never_below_the_baseline() {
    // CLOCK item 3. In service: `hw` is the baseline installed at the anchor's success.
    let cov = st(1_000, B1, 50, 10_000);
    let hw = st(1_200, B1, 60, 10_300);
    assert_eq!(
        frontier_t_max(&hw, &cov).unwrap(),
        t_max(&hw, &cov).unwrap()
    );
    assert_eq!(
        frontier_t_max(&hw, &cov).unwrap(),
        10_300 + 1_000 + PERMIT_MS - 1_200
    );
    // The final transaction came more than 45 minutes after the cut: serving could no longer read, so `hw_t`.
    let late = st(1_000 + PERMIT_MS + 5, B1, 60, 10_000 + PERMIT_MS + 5);
    assert_eq!(frontier_t_max(&late, &cov).unwrap(), late.t_ms);
    // After a startup write in another boot: `hw_t = T₀` bounds every earlier read.
    let restarted = st(7, B2, 90_000, 20_000);
    assert_eq!(frontier_t_max(&restarted, &cov).unwrap(), 20_000);
}
