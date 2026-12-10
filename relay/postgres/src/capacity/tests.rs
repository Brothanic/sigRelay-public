#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "capacity fixtures and assertions"
)]
use super::*;
use std::sync::Arc;

fn envelope_charge(len: usize) -> u64 {
    let env = vec![0u8; len];
    charge(&crate::round::parts::split(&env).unwrap()).unwrap()
}

#[test]
fn the_design_examples_and_the_wire_maximum() {
    // Design 3.10: a 1-byte envelope 369 bytes, 1 KiB 2,423, 4 KiB 8,344, 16,660 bytes 18,373.
    assert_eq!(envelope_charge(1), 369);
    assert_eq!(envelope_charge(1024), 2_423);
    assert_eq!(envelope_charge(4096), 8_344);
    assert_eq!(envelope_charge(16_660), 18_373);
    // Errata r4 §3.10: the cap is the wire MAX_ENVELOPE 17,888 (three parts: 8,000 + 8,000 + 1,888).
    assert_eq!(envelope_charge(17_888), 8_344 + 8_344 + 4_156);
    // The five wire envelope sizes (ciphertext buckets 256 … 16,384).
    assert_eq!(envelope_charge(1_760), 3_899);
    assert_eq!(envelope_charge(2_528), 5_440);
    assert_eq!(envelope_charge(5_600), 8_344);
    assert_eq!(envelope_charge(9_696), 8_344 + 3_771);
}

#[test]
fn the_half_page_edge() {
    // c = 3,980: F = MAXALIGN(4,080) + 4 = 4,084, exactly half a page: 8,192 heap bytes; one byte more pays a page.
    assert_eq!(footprint(3_980), Some(4_084));
    assert_eq!(part_charge(3_980), Some(8_192 + 152));
    assert_eq!(footprint(3_972), Some(4_076));
    assert!(part_charge(3_972).unwrap() < 8_192 + 152);
    assert_eq!(part_charge(8_000), Some(8_192 + 152));
    // The charge is monotone in the chunk size and at least twice the footprint below half a page.
    let mut last = 0;
    for c in 1..=8_000 {
        let h = part_charge(c).unwrap();
        assert!(h >= last);
        if footprint(c).unwrap() <= 4_084 {
            assert!(h - 152 >= 2 * footprint(c).unwrap());
        }
        last = h;
    }
}

#[test]
fn reserve_refuses_beyond_the_bound_and_never_refunds() {
    let l = Limits {
        s_max: 1_000_000,
        s_fix: 100_000,
    };
    let c = Counter::start(8_192);
    let bound = l.bound().unwrap();
    assert_eq!(bound, 1_000_000 - 100_000 - R_M);
    assert_eq!(bound, 580_512);
    assert_eq!(c.reserve(572_320, bound), Ok(()));
    assert_eq!(c.value(), 580_512);
    assert_eq!(c.reserve(1, bound), Err(Refusal::Full));
    assert_eq!(c.value(), 580_512, "a refusal changes nothing");
    assert!(c.charged());
    // CAPMOVE-D2: a re-anchor never lowers the counter (a smaller measured allocation leaves the charge sum).
    assert_eq!(c.anchor(40_000, l.s_fix), Anchor::Ok);
    assert_eq!(c.value(), 580_512);
    assert!(!c.charged());
    assert_eq!(c.reserve(1, bound), Err(Refusal::Full));
    // A larger measured allocation raises it (within S_fix: no alarm), and admission stays refused.
    assert_eq!(c.anchor(580_512 + 100_000, l.s_fix), Anchor::Ok);
    assert_eq!(c.value(), 680_512);
    assert_eq!(c.reserve(1, bound), Err(Refusal::Full));
}

#[test]
fn the_maintenance_reserve_keeps_every_state_below_s_max() {
    // CAPMOVE round 3: R = 39 pages, separate from S_fix: forks 8 (7 FSM + 1 VM), T1's copy allowance 24 (heap 6,
    // key constant pages 6, key split window 12), Td 6 (sentinel heap page, sentinel key split of a leaf, at most 3
    // internal levels and a new root), Tr 1.
    assert_eq!(R_M, 319_488);
    assert_eq!(R_M, (8 + (6 + 6 + 12) + (1 + 5) + 1) * 8_192);
    // The key split window: at most 6 bytes per large part's entry beyond 152, for at most B / 8,344 large parts.
    assert!((Limits::default().bound().unwrap() / 8_344) * 6 <= 12 * 8_192);
    // Td's split propagation: 16,384 key pages with at least 50 downlinks per internal page need at most 3
    // internal levels (16,384 / 50 ≤ 328, / 50 ≤ 7, / 50 ≤ 1).
    assert_eq!((S_MAX / 8_192).div_ceil(50).div_ceil(50).div_ceil(50), 1);
    // CAPMOVE round 4: a failure chain's retained sentinels (at most CANON_RETRIES + 1, 68 bytes each unpruned) fit
    // one fresh heap page (8,168 bytes) and one key leaf after its split (at least 3,596 bytes free).
    let chain = u64::from(CANON_RETRIES) + 1;
    assert_eq!(chain, 51);
    assert!(chain * 68 <= 8_168, "heap page");
    assert!(chain * 68 <= 3_596, "split key leaf");
    // FSM: 4,069 leaf slots per page, depth 3; at most 16,385 heap pages need leaves 0..=4, so 3 + 4 = 7 pages.
    assert_eq!((S_MAX / 8_192) / 4_069 + 3, 7);
    let l = Limits::default();
    let bound = l.bound().unwrap();
    assert_eq!(bound, 132_849_664);
    assert_eq!(S_MAX - bound, S_FIX + R_M);
    // The serving model's largest allocation, then maintenance's uncharged pages: exactly S_max.
    assert_eq!(bound + S_FIX, 133_898_240);
    assert_eq!(
        l.ceiling(),
        Some(bound + S_FIX),
        "the startup physical precondition"
    );
    assert_eq!(bound + S_FIX + R_M, S_MAX);
    // Most parts of each size a slot admits (C9 fills by these row counts).
    assert_eq!(bound / part_charge(1).unwrap(), 360_026);
    assert_eq!(bound / part_charge(4_096).unwrap(), 15_921);
    assert_eq!(bound / envelope_charge(17_888), 6_373);
    assert_eq!(bound / envelope_charge(1_760), 34_072);
    // The arithmetic edge: a 1-byte part (369) fits exactly at the bound; one byte more is refused.
    let c = Counter::start(bound - 369);
    assert_eq!(c.reserve(369, bound), Ok(()));
    assert_eq!(c.value(), bound);
    assert_eq!(c.reserve(1, bound), Err(Refusal::Full));
    let c = Counter::start(bound - 368);
    assert_eq!(c.reserve(369, bound), Err(Refusal::Full));
    assert_eq!(c.value(), bound - 368);
    // A counter above the bound (a slot measured at the serving model's maximum) admits nothing.
    let c = Counter::moved(bound + S_FIX, &Counter::start(0));
    assert_eq!(c.reserve(1, bound), Err(Refusal::Full));
    // Limits that leave no room for S_fix and R give no bound (admission refuses).
    assert_eq!(
        Limits {
            s_max: S_FIX + R_M - 1,
            s_fix: S_FIX
        }
        .bound(),
        None
    );
    assert_eq!(
        Limits {
            s_max: S_FIX + R_M,
            s_fix: S_FIX
        }
        .bound(),
        Some(0)
    );
    assert_eq!(Limits { s_max: 1, s_fix: 2 }.bound(), None);
}

#[test]
fn a_model_violation_blocks_the_slot() {
    let c = Counter::start(0);
    c.reserve(1_000, u64::MAX).unwrap();
    assert_eq!(c.anchor(1_000 + 4_096, 4_096), Anchor::Ok);
    c.reserve(1_000, u64::MAX).unwrap();
    assert_eq!(c.anchor(5_096 + 1_000 + 4_097, 4_096), Anchor::Violation);
    assert!(c.blocked());
    assert_eq!(c.reserve(1, u64::MAX), Err(Refusal::Blocked));
}

#[test]
fn simultaneous_reservations_at_the_boundary_admit_exactly_k() {
    // Room for exactly k = 5 charges of 1,000: 40 threads race, 5 win.
    let c = Arc::new(Counter::start(0));
    let barrier = Arc::new(std::sync::Barrier::new(40));
    let wins: Vec<_> = (0..40)
        .map(|_| {
            let (c, b) = (c.clone(), barrier.clone());
            std::thread::spawn(move || {
                b.wait();
                c.reserve(1_000, 5_000).is_ok()
            })
        })
        .collect();
    let won = wins
        .into_iter()
        .map(|h| h.join().unwrap())
        .filter(|w| *w)
        .count();
    assert_eq!(won, 5);
    assert_eq!(c.value(), 5_000);
}

#[test]
fn a_move_keeps_the_windows_block_and_carries_its_counter() {
    // META042 C5a: the block follows the window into the move's new slot.
    let old = Counter::start(10);
    assert_eq!(old.anchor(100, 0), Anchor::Violation);
    let moved = Counter::moved(40, &old);
    // CAPMOVE-D2: the new slot carries the old counter (here 100 > its own 40), never less than its allocation.
    assert_eq!(moved.value(), 100);
    assert!(moved.blocked() && !moved.charged());
    let fresh = Counter::moved(400, &Counter::start(0));
    assert_eq!(fresh.value(), 400);
    assert!(!fresh.blocked());
    let charged = Counter::start(0);
    charged.reserve(5_000, u64::MAX).unwrap();
    assert_eq!(Counter::moved(3_000, &charged).value(), 5_000);
}
