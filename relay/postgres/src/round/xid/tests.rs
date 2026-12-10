#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic XID fixtures, an engine model and assertions"
)]
use super::*;

#[test]
fn constants_match_design() {
    assert_eq!(DISTANCE_MAX, 1_056_832);
    const {
        assert!(
            DISTANCE_MAX < SEGMENT_BURN_CAP,
            "supported path never hits the cap"
        )
    };
    // CLOCK-D4 P2: R − 128 − A; serving's share is 7,744 (was 8,000).
    assert_eq!(PREBURN_PERMITS, 7_808);
    const { assert!(DELTA <= RESERVE, "in-segment gaps never need a pre-burn") };
    // The last position of a full segment stays inside it.
    const { assert!(MARGIN + (PER_SEG - 1) * DELTA + 5 < SEG) };
}

#[test]
fn segment_counts_and_capacity() {
    for (j, m) in [
        (0, 1),
        (1, 1),
        (63, 1),
        (64, 2),
        (190, 2),
        (191, 3),
        (780, 7),
    ] {
        assert_eq!(segments(j).unwrap(), m, "J = {j}");
        assert!(capacity(m).unwrap() >= j);
    }
    assert_eq!(capacity(1).unwrap(), 63);
    assert_eq!(capacity(7).unwrap(), 6 * 127 + 63);
}

#[test]
fn initial_values() {
    assert_eq!(initial_att_end(0).unwrap(), SEG);
    assert_eq!(initial_att_end(818).unwrap(), SEG);
    assert_eq!(initial_att_end(SEG - 2 * RESERVE).unwrap(), SEG);
    assert_eq!(initial_att_end(SEG - 2 * RESERVE + 1).unwrap(), 2 * SEG);
    assert_eq!(initial_cov_xid_b(SEG + 5), SEG);
    assert_eq!(next_boundary_above(SEG).unwrap(), 2 * SEG);
    assert_eq!(next_boundary_above(SEG - 1).unwrap(), SEG);
}

#[test]
fn record_validation() {
    assert!(validate_record(SEG, 2 * SEG, SEG + 10).is_ok());
    assert_eq!(validate_record(SEG, 2 * SEG, SEG - 1), Err(Fault::Record)); // cov above N
    assert_eq!(validate_record(2 * SEG, SEG, 3 * SEG), Err(Fault::Record)); // att_end below cov
    assert_eq!(
        validate_record(SEG, 2 * SEG, 2 * SEG - 64),
        Err(Fault::Record)
    ); // N ≥ att_end − 64
    assert!(validate_record(SEG, 2 * SEG, 2 * SEG - 65).is_ok());
    assert_eq!(
        validate_record(SEG + 1, 2 * SEG, SEG + 10),
        Err(Fault::Record)
    ); // unaligned
    assert_eq!(validate_record(0, 0, 0), Err(Fault::Record));
}

#[test]
fn positions_targets_and_caps() {
    let a = plan_attempt(4 * SEG, 3 * SEG, 200, 3 * SEG, 3 * SEG).unwrap();
    assert_eq!((a.b, a.m), (4 * SEG, 3));
    assert_eq!(a.target(0).unwrap(), 4 * SEG + 64);
    assert_eq!(a.target(1).unwrap(), 4 * SEG + 64 + DELTA);
    assert_eq!(a.target(126).unwrap(), 4 * SEG + 64 + 126 * DELTA);
    assert_eq!(a.target(127).unwrap(), 5 * SEG + 64);
    assert_eq!(a.target(254).unwrap(), 6 * SEG + 64);
    assert_eq!(a.target(254 + 62).unwrap(), 6 * SEG + 64 + 62 * DELTA);
    // Beyond the last segment's 63 positions: planning defect, fail closed.
    assert_eq!(a.target(254 + 63), Err(Fault::Positions));
    assert_eq!(a.burn_cap(0).unwrap(), SEGMENT_BURN_CAP);
    assert_eq!(a.burn_cap(1).unwrap(), BLOCK_BURN_CAP);
    assert_eq!(a.burn_cap(127).unwrap(), SEGMENT_BURN_CAP);
    assert!(a.segment_start_plan(1).unwrap().is_none());
    assert_eq!(a.segment_start_plan(127).unwrap().unwrap().start, 5 * SEG);
}

/// Epoch start: `B mod 2³² = 0`. The engine never assigns `B`, `B+1`, `B+2`; the margin of 64 covers the skip
/// and the burn loops on the observed `N`, so the target is still reached exactly.
#[test]
fn epoch_start_boundary() {
    let epoch = 1u64 << 32;
    let a = plan_attempt(epoch, epoch - 3 * RESERVE, 10, epoch - SEG, epoch - SEG).unwrap();
    let t = a.target(0).unwrap();
    assert_eq!(t, epoch + 64);
    // Model the engine's advance with the reserved skip; loop on observed N.
    let mut n = epoch - 5;
    let mut iterations = 0;
    while n < t {
        n += 1;
        if n % epoch < 3 {
            n = (n / epoch) * epoch + 3;
        }
        iterations += 1;
    }
    assert_eq!(n, t);
    assert!(iterations < SEGMENT_BURN_CAP);
    assert!(check_start(n, t).is_ok());
}

#[test]
fn span_and_age_stops() {
    assert!(span_check(SEG, 1, 0).is_ok());
    let b = SPAN_MAX - SEG;
    assert!(span_check(b, 1, 0).is_ok());
    assert_eq!(span_check(b, 2, 0), Err(Fault::XidSpan));
    assert_eq!(span_check(SEG, 1, 3 * SEG), Err(Fault::XidSpan)); // cov above the end: invalid, refused
    assert!(age_stop(A_STOP, 1).is_ok());
    assert_eq!(age_stop(A_STOP, 0), Err(Fault::XidAge));
    assert_eq!(age_stop(5, 6), Err(Fault::Arithmetic));
    // plan_attempt applies both to the full m.
    assert_eq!(plan_attempt(SEG, 0, 64, 0, 0).unwrap().m, 2);
    assert_eq!(
        plan_attempt(A_STOP - SEG, 0, 64, A_STOP - 2 * SEG, A_STOP - 2 * SEG).map(|a| a.m),
        Ok(2)
    );
    assert_eq!(
        plan_attempt(A_STOP + 2 * SEG, A_STOP, 64, A_STOP, 4 * SEG),
        Err(Fault::XidAge)
    );
    assert!(Fault::XidAge.is_operator_state() && Fault::XidSpan.is_operator_state());
}

/// V3: on the normal path `B` never depends on `N₀`.
#[test]
fn base_is_att_end_whatever_n0() {
    for n0 in [0, 1, SEG / 2, 3 * SEG, 5 * SEG - 65] {
        let a = plan_attempt(5 * SEG, n0, 10, 0, 0).unwrap();
        assert_eq!(a.b, 5 * SEG, "N0 = {n0}");
        assert!(!a.reservation_passed);
    }
}

/// META042 audit FIXC-ASTRA-02: a passed reservation and the age stop together. The planner refuses with the
/// operator state `XidAge` (it never returns an `Attempt`), so the adapter records the alarm from
/// `reservation_passed(att_end, N₀)`, decided from the observed `N₀` alone, before planning.
#[test]
fn a_passed_reservation_is_decided_before_the_age_stop() {
    let att_end = 1_400 * SEG;
    let (cov, oldest) = (1_000 * SEG, 2 * SEG);
    // N₀ ≥ att_end − 64: the replacement end (B = att_end + 2²⁰) is ≥ A_STOP past `oldest`, the span still fits.
    let n0 = att_end - 10;
    assert!(reservation_passed(att_end, n0));
    assert!(span_check(att_end + SEG, 1, cov).is_ok());
    assert_eq!(
        plan_attempt(att_end, n0, 10, cov, oldest),
        Err(Fault::XidAge)
    );
    // Below the threshold: the same age refusal, without the alarm.
    assert!(!reservation_passed(att_end, att_end - 65));
    assert_eq!(
        plan_attempt(att_end, att_end - 65, 10, cov, oldest),
        Err(Fault::XidAge)
    );
    // The boundaries of the threshold itself.
    assert!(reservation_passed(att_end, att_end - 64));
    assert!(
        reservation_passed(MARGIN - 1, 0),
        "att_end below the margin always counts as passed"
    );
}

/// V3 alarm path: `N₀ ≥ att_end − 64`.
#[test]
fn reservation_passed_uses_failure_derived_boundary() {
    let a = plan_attempt(2 * SEG, 2 * SEG - 64, 10, SEG, SEG).unwrap();
    assert!(a.reservation_passed);
    assert_eq!(
        a.b,
        next_boundary_above(2 * SEG - 64 + 2 * RESERVE).unwrap()
    );
    assert_eq!(a.b, 3 * SEG);
    let a = plan_attempt(2 * SEG, 2 * SEG - 65, 10, SEG, SEG).unwrap();
    assert!(!a.reservation_passed);
    assert_eq!(a.b, 2 * SEG);
}

#[test]
fn segment_start_protocol_values() {
    let s = SegmentStart::at(5 * SEG).unwrap();
    assert_eq!(s.preburn_target, 5 * SEG - RESERVE);
    assert_eq!(s.burn_target, 5 * SEG + 64);
    assert_eq!(s.permit_cap, RESERVE - 128 - R1B_ALLOWANCE);
    assert_eq!(s.reservation(5 * SEG).unwrap(), Some(6 * SEG));
    assert_eq!(s.reservation(6 * SEG).unwrap(), None);
    assert_eq!(s.gate_bound().unwrap(), 5 * SEG - 127);
}

/// Bound at the gate (3.4 step 2): with the gap budget `(S − R) − N_gap_start − 16` and the cap `R − 128` once the
/// pre-burn starts, any interleaving of serving XIDs and pre-burn steps leaves `N ≤ S − 127` when the gate is
/// taken, the reservation XID below `S`, and at most `R + 64` XIDs for the in-gate burn.
#[test]
fn preburn_interleavings_keep_n_below_gate_bound() {
    let s = SegmentStart::at(9 * SEG).unwrap();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for trial in 0..100 {
        let n_gap_start = 8 * SEG + 64 + 62 * DELTA + 5 + (rnd() % 1000);
        let mut permits = Permits::new(gap_before_segment_start(s.start, n_gap_start).unwrap());
        let mut n = n_gap_start;
        // Serving before the pre-burn begins.
        let early = (rnd() % (permits.budget + 2)).min(permits.budget);
        permits.used += early;
        n += early;
        assert!(n <= s.start - RESERVE - 16);
        permits.cap_remaining(s.permit_cap);
        // Pre-burn loop on the observed N, interleaved with serving takes.
        let mut iterations = 0;
        loop {
            for _ in 0..(rnd() % 4) {
                if permits.take() {
                    n += 1;
                }
            }
            if n >= s.preburn_target || iterations >= SEGMENT_BURN_CAP {
                break;
            }
            // Several loop iterations with no serving XID in between.
            let step = (1 + rnd() % 5_000).min(s.preburn_target - n);
            n += step;
            iterations += step;
        }
        // Serving keeps going until the drain (trial-dependent amount).
        for _ in 0..(trial * 50) {
            if permits.take() {
                n += 1;
            }
        }
        assert!(n <= s.gate_bound().unwrap(), "trial {trial}: N = {n}");
        let x_r = n; // the reservation takes the next XID under the gate
        n += 1;
        assert!(x_r < s.start);
        assert!(burn_length(n, s.burn_target).unwrap() <= RESERVE + 64);
    }
}

#[test]
fn gap_budgets_burst_preburn_and_tail() {
    let a = plan_attempt(4 * SEG, 3 * SEG, 30, 3 * SEG, 3 * SEG).unwrap();
    // In-segment gap after a 5-XID move at position 3: Δ − 5 − 16.
    let budget = a.gap_after(3, 5, After::NextBlock, 5 * SEG).unwrap();
    assert_eq!(budget, DELTA - 5 - 16);
    // A 9,000-write burst between blocks: the budget admits exactly that many; the rest wait.
    let mut p = Permits::new(budget);
    let granted = (0..9_000).filter(|_| p.take()).count() as u64;
    assert_eq!(granted, DELTA - 21);
    assert_eq!(9_000 - granted, 829);
    // A burst during a pre-burn: after the cap, at most R − 128 more.
    let mut p = Permits::new(gap_before_segment_start(5 * SEG, 4 * SEG + 64 + 29 * DELTA).unwrap());
    for _ in 0..100 {
        assert!(p.take());
    }
    p.cap_remaining(PREBURN_PERMITS);
    let more = (0..20_000).filter(|_| p.take()).count() as u64;
    assert_eq!(more, PREBURN_PERMITS);
    // Tail after an attempt whose last block is at the last segment's position 62 (c = 1, final): exactly
    // (att_end − R) − (t_62 + 1) − 16 = 2²⁰ − 64 − 62·Δ − c − R − 16 (errata r4 §3.4).
    let full = plan_attempt(4 * SEG, 3 * SEG, 63, 3 * SEG, 3 * SEG).unwrap();
    let tail = full.gap_after(62, 1, After::LastBlock, 5 * SEG).unwrap();
    // No block follows the last capacity position: asking for a next-block gap is a planning defect.
    assert_eq!(
        full.gap_after(62, 1, After::NextBlock, 5 * SEG),
        Err(Fault::Positions)
    );
    assert_eq!(tail, SEG - 64 - 62 * DELTA - 1 - RESERVE - 16);
    assert_eq!(tail, 532_416 - 1 - 16);
    // Tail exhaustion: every further write waits.
    let mut p = Permits::new(tail);
    assert_eq!((0..600_000).filter(|_| p.take()).count() as u64, tail);
    assert!(!p.take());
    // A gap with no room left has a zero budget.
    assert_eq!(
        gap_before_segment_start(5 * SEG, 5 * SEG - RESERVE).unwrap(),
        0
    );
}

/// independent reviewer C2-F1: the tail follows the attempt's **actual** last block, chosen by the executor, never inferred from
/// `J` (which includes the optional miss position) or from segment capacity.
#[test]
fn tail_follows_the_actual_last_block() {
    // J = 30: 29 planned blocks (positions 0-28) plus the miss reserve; durable att_end 5·SEG after the attempt.
    let a = plan_attempt(4 * SEG, 3 * SEG, 30, 3 * SEG, 3 * SEG).unwrap();
    let att_end = 5 * SEG;
    let tail = |i: u64, c: u64| (att_end - RESERVE) - (a.target(i).unwrap() + c) - GAP_MARGIN;
    // Miss reserve unused: the final block (c = 1) at position 28 is the last.
    assert_eq!(
        a.gap_after(28, 1, After::LastBlock, att_end).unwrap(),
        810_927
    );
    assert_eq!(tail(28, 1), 810_927);
    // Treating it as an ordinary in-segment gap would leave serving 8,175 permits until the next attempt.
    assert_eq!(
        a.gap_after(28, 1, After::NextBlock, att_end).unwrap(),
        DELTA - 1 - 16
    );
    // Miss reserve consumed: the final block moves to position 29.
    assert_eq!(
        a.gap_after(29, 1, After::LastBlock, att_end).unwrap(),
        tail(29, 1)
    );
    assert_eq!(tail(29, 1), 810_927 - DELTA);
    // A short attempt ending well before position 62.
    let short = plan_attempt(4 * SEG, 3 * SEG, 5, 3 * SEG, 3 * SEG).unwrap();
    assert_eq!(
        short.gap_after(3, 1, After::LastBlock, att_end).unwrap(),
        (att_end - RESERVE) - (4 * SEG + 64 + 3 * DELTA + 1) - 16
    );
    // A failed attempt abandoning its unused positions: a move failing after two of its five XIDs at position
    // 10; the tail starts at the observed N.
    let n = a.target(10).unwrap() + 2;
    assert_eq!(
        a.gap_after(10, 5, After::Failed { n_observed: n }, att_end)
            .unwrap(),
        (att_end - RESERVE) - n - 16
    );
}

/// Segment transition, and failures at a segment start before and after its reservation.
#[test]
fn segment_transition_and_segment_start_failures() {
    let a = plan_attempt(4 * SEG, 3 * SEG, 150, 3 * SEG, 3 * SEG).unwrap();
    assert_eq!(a.m, 2);
    // Block 126 is followed by the segment start at 5·SEG: the gap ends at S − R.
    let t = a.target(126).unwrap();
    assert_eq!(
        a.gap_after(126, 5, After::NextBlock, 5 * SEG).unwrap(),
        (5 * SEG - RESERVE) - (t + 5) - 16
    );
    // Block 127 fails during its pre-burn, before the reservation: att_end stays 5·SEG.
    let n = 5 * SEG - RESERVE - 100;
    assert_eq!(
        a.gap_after(127, 4, After::Failed { n_observed: n }, 5 * SEG)
            .unwrap(),
        84
    );
    // It fails after the reservation committed: att_end is 6·SEG.
    let n = 5 * SEG - 120;
    assert_eq!(
        a.gap_after(127, 4, After::Failed { n_observed: n }, 6 * SEG)
            .unwrap(),
        (6 * SEG - RESERVE) - n - 16
    );
    // No room left: zero permits, never an underflow.
    assert_eq!(tail_gap(5 * SEG, 5 * SEG).unwrap(), 0);
}

#[test]
fn block_checks() {
    assert_eq!(burn_length(10, 15).unwrap(), 5);
    assert_eq!(burn_length(16, 15), Err(Fault::Overshoot));
    assert!(check_start(15, 15).is_ok());
    assert_eq!(check_start(14, 15), Err(Fault::BurnCap)); // the burn stopped at its cap
    assert_eq!(check_start(16, 15), Err(Fault::Overshoot));
    assert!(check_forced(17, 15, 2).is_ok());
    assert_eq!(check_forced(18, 15, 2), Err(Fault::XidMismatch));
}

/// P0 F3 attempt arithmetic, ported (`p0/results-d6s_d7r5_f4r_f2_f3-all_f3-seg.json`, case `f3-seg`). These
/// values agree with round 3: `m` from `J` and the span over all `m` segments.
/// DIVERGENCE V3 (design 5.1): P0 chose `B = max(next boundary above N₀, att_end)` (`relay.py:633`); round 3
/// uses `B := att_end` (with the alarm fallback), so only rows where `att_end` was the larger term are ported.
/// The all-segments reservation variant (V4, `f3-all`) is withdrawn and not ported.
#[test]
fn p0_f3_attempt_arithmetic() {
    // (att_end, N0, J, cov_xid_b) -> (B, m, span)
    let rows: [(u64, u64, u64, u64, u64, u64, u64); 5] = [
        (SEG, 818, 51, 0, SEG, 1, 2_097_152),
        (2 * SEG, 1_450_049, 780, SEG, 2_097_152, 7, 8_388_608),
        (3 * SEG, 1_450_050, 780, SEG, 3_145_728, 7, 9_437_184),
        (4 * SEG, 2_297_921, 780, SEG, 4_194_304, 7, 10_485_760),
        (11 * SEG, 10_616_897, 16, 4 * SEG, 11_534_336, 1, 8_388_608),
    ];
    for (att_end, n0, j, cov, b, m, span) in rows {
        let a = plan_attempt(att_end, n0, j, cov, cov).unwrap();
        assert_eq!((a.b, a.m), (b, m));
        assert_eq!(a.b + a.m * SEG - cov, span);
        assert!(!a.reservation_passed);
    }
}

// ---------------------------------------------------------------------------------------------- engine model
/// A deterministic model of the engine's XID behaviour across an immediate stop: synchronous WAL-writing commits
/// (reservations and block transactions) are durable; burn commits are asynchronous and may be lost. After
/// recovery NextXID is above every durable XID (scratch check 8.5) and is otherwise as low as possible here,
/// which is the worst case for the recovery distance.
struct Engine {
    n: u64,
    durable: u64,
    att_end: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Crash {
    None,
    /// During the pre-burn, before the reservation commits.
    PreBurn,
    /// Right after the reservation commits, before the in-gate burn.
    AfterReserve,
    /// Midway through the in-gate burn.
    MidBurn,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    /// Round 3: pre-burn outside the gate, then reserve inside the gate below `S`.
    Round3,
    /// P0 `reserve = segment`: reserve at the segment start before the pre-burn.
    P0,
}

impl Engine {
    fn burn_to(&mut self, t: u64) {
        self.n = self.n.max(t);
    }
    fn commit_durable(&mut self) -> u64 {
        let x = self.n;
        self.n += 1;
        self.durable = self.durable.max(x);
        x
    }
    fn crash(&mut self) {
        self.n = self.n.min(self.durable + 1);
    }
    /// One attempt's first segment start. Returns the distance `B − N₀` the attempt started with.
    fn segment_start(&mut self, order: Order, crash: Crash) -> u64 {
        let a = plan_attempt(self.att_end, self.n, 10, 0, 0).unwrap();
        assert!(!a.reservation_passed);
        let distance = a.b - self.n;
        let s = a.segment_start_plan(0).unwrap().unwrap();
        let reserve = |e: &mut Engine| {
            if let Some(end) = s.reservation(e.att_end).unwrap() {
                let x_r = e.commit_durable();
                assert!(x_r < s.start || order == Order::P0);
                e.att_end = end;
            }
        };
        if order == Order::P0 {
            reserve(self);
        }
        if crash == Crash::PreBurn {
            self.burn_to((self.n + s.preburn_target) / 2);
            self.crash();
            return distance;
        }
        self.burn_to(s.preburn_target);
        if order == Order::Round3 {
            assert!(self.n <= s.gate_bound().unwrap());
            reserve(self);
        }
        if crash == Crash::AfterReserve {
            self.crash();
            return distance;
        }
        if crash == Crash::MidBurn {
            self.burn_to(s.start);
            self.crash();
            return distance;
        }
        self.burn_to(s.burn_target);
        check_start(self.n, a.target(0).unwrap()).unwrap();
        for k in 0..4 {
            check_forced(self.commit_durable(), s.burn_target, k).unwrap();
        }
        distance
    }
}

/// V2 (design 5.1) and design 5.3 XID reservation crash cases, at the round-3 order: every crash point, the same crash five times in
/// a row, and mixed sequences. The next attempt's distance stays at most `2²⁰ + R + 64` and positions depend only
/// on the crash point (the durable `att_end`), never on how far a burn got.
#[test]
fn round3_order_bounds_distance_under_repeated_crashes() {
    let sequences: [&[Crash]; 6] = [
        &[Crash::AfterReserve; 5],
        &[Crash::PreBurn; 5],
        &[Crash::MidBurn; 5],
        &[
            Crash::AfterReserve,
            Crash::MidBurn,
            Crash::PreBurn,
            Crash::AfterReserve,
            Crash::MidBurn,
        ],
        &[
            Crash::PreBurn,
            Crash::AfterReserve,
            Crash::AfterReserve,
            Crash::PreBurn,
            Crash::AfterReserve,
        ],
        &[],
    ];
    for seq in sequences {
        let mut e = Engine {
            n: 1_450_049,
            durable: 1_450_048,
            att_end: 2 * SEG,
        };
        for (k, &c) in seq.iter().chain([Crash::None].iter()).enumerate() {
            let before = e.att_end;
            let d = e.segment_start(Order::Round3, c);
            assert!(
                d <= DISTANCE_MAX,
                "crash {k} ({c:?}) of {seq:?}: distance {d}"
            );
            match c {
                Crash::PreBurn => assert_eq!(e.att_end, before),
                Crash::None => {}
                _ => assert_eq!(e.att_end, before + SEG),
            }
        }
    }
}

/// DIVERGENCE V2 (design 5.1; review round 3, finding 4): P0's order (`relay.py:297-305`) (reserve before the pre-burn) was measured correct for one crash
/// after reserving plus one mid-burn crash. Under repeated crash-after-reserve its distance grows by about one
/// segment per crash; round 3's order removes that growth (previous test).
#[test]
fn p0_order_distance_grows_under_repeated_crash_after_reserve() {
    let mut e = Engine {
        n: 1_450_049,
        durable: 1_450_048,
        att_end: 2 * SEG,
    };
    let mut distances = Vec::new();
    for _ in 0..5 {
        distances.push(e.segment_start(Order::P0, Crash::AfterReserve));
    }
    assert!(
        distances.windows(2).all(|w| w[1] >= w[0] + SEG - 1),
        "{distances:?}"
    );
    assert!(*distances.last().unwrap() > DISTANCE_MAX);
}

/// Cap exhaustion: a burn that cannot reach its target before the cap fails the block before any catalog
/// write; the burned XIDs stay consumed and the next attempt starts at `att_end` again.
#[test]
fn cap_exhaustion_fails_before_writes_and_keeps_att_end() {
    let a = plan_attempt(9 * SEG, SEG, 10, SEG, SEG).unwrap();
    let t = a.target(0).unwrap();
    let cap = a.burn_cap(0).unwrap();
    let n = SEG + cap; // the burn stopped at its cap
    assert!(n < t);
    assert_eq!(check_start(n, t), Err(Fault::BurnCap));
    let again = plan_attempt(9 * SEG, n, 10, SEG, SEG).unwrap();
    assert_eq!(again.b, 9 * SEG);
}

/// META042 C5b: burn batches reach the exact target, stop at the cap, never cross an epoch start in one batch
/// (the engine skips xids 0–2 there), and refuse an overshoot; the pre-burn tolerates concurrent consumption.
#[test]
fn burn_batches_are_exact_capped_and_epoch_safe() {
    assert_eq!(burn_batch(10, 10, 0, 5), Ok(None));
    assert_eq!(burn_batch(11, 10, 0, 5), Err(Fault::Overshoot));
    assert_eq!(burn_batch(0, 10_000, 0, 50_000), Ok(Some(BURN_BATCH)));
    assert_eq!(burn_batch(9_000, 10_000, 0, 50_000), Ok(Some(1_000)));
    assert_eq!(burn_batch(0, 10_000, 49_990, 50_000), Ok(Some(10)));
    assert_eq!(burn_batch(0, 10_000, 50_000, 50_000), Err(Fault::BurnCap));
    let epoch = 1u64 << 32;
    assert_eq!(burn_batch(epoch - 5, epoch + 64, 0, 10_000), Ok(Some(5)));
    // Model the engine: loop on the observed N, as the adapter does.
    let (mut n, t, mut burned) = (epoch - 700, epoch + 64, 0);
    while let Some(k) = burn_batch(n, t, burned, SEGMENT_BURN_CAP).unwrap() {
        for _ in 0..k {
            n += 1;
            if n % epoch < 3 {
                n = (n / epoch) * epoch + 3;
            }
        }
        burned += k;
    }
    assert_eq!(n, t);
    assert_eq!(preburn_batch(20, 10, 0, 1), Ok(None));
    assert_eq!(preburn_batch(0, 10, 0, 4), Ok(Some(4)));
    assert_eq!(preburn_batch(0, 10, 4, 4), Err(Fault::BurnCap));
}

/// CLOCK-D4 (MEMO-SOL-02): permits taken before the cap whose XIDs are still outstanding (at most `C = 16`: the
/// supported 17 connections less the maintenance session) plus every serving permit after the cap still leave
/// `N ≤ S − 128 − A` once the pre-burn has reached `S − R`, whatever the order; so a crash at
/// `segment.after_preburn` leaves the startup allowance of at least `A` one-XID admissions below `S − 129`.
#[test]
fn outstanding_permits_and_the_cap_leave_the_startup_allowance() {
    const C: u64 = 16;
    let s = SegmentStart::at(9 * SEG).unwrap();
    let m = 64;
    for early in [0, 1, 500, 2_000] {
        let n_gap_start = 8 * SEG + 64 + 62 * DELTA + 5;
        let budget = gap_before_segment_start(s.start, n_gap_start).unwrap();
        // `early` permits used before the cap, `C` of them taken but not yet allocated.
        let used = early.max(C);
        let allocated_before = used - C;
        let mut n = n_gap_start + allocated_before;
        assert!(used <= budget && n <= s.start - RESERVE - 16);
        let capped = budget.min(used + s.permit_cap);
        // Serving's share after the cap: up to `capped − M`; the sweep cannot run during the pre-burn.
        let serving_after = (capped - m).saturating_sub(used);
        n = n.max(s.preburn_target);
        n += C + serving_after;
        assert!(n <= s.start - 128 - R1B_ALLOWANCE, "early {early}: N = {n}");
        let admissions = (n..)
            .take_while(|&x| startup_admits(s.start, x).unwrap())
            .count() as u64;
        assert!(admissions >= R1B_ALLOWANCE, "early {early}: {admissions}");
    }
}

#[test]
fn startup_admission_boundaries() {
    let att_end = 5 * SEG;
    assert!(startup_admits(att_end, att_end - 129).unwrap());
    assert!(!startup_admits(att_end, att_end - 128).unwrap());
    assert!(startup_after_ok(att_end, att_end - 128).unwrap());
    assert!(!startup_after_ok(att_end, att_end - 127).unwrap());
    // From the crash bound, exactly A admissions through the post-state S − 128.
    let from = att_end - 128 - R1B_ALLOWANCE;
    let n = (from..)
        .take_while(|&x| startup_admits(att_end, x).unwrap())
        .count() as u64;
    assert_eq!(n, R1B_ALLOWANCE);
    // R5's first gate check still passes after the last admission.
    let gate = SegmentStart::at(att_end).unwrap().gate_bound().unwrap();
    assert!(att_end - 128 <= gate);
    // An `att_end` below the bound is a fault, never an admission.
    assert!(startup_admits(100, 0).is_err());
}
