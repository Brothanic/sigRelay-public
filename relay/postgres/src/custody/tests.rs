#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "in-memory pool fixtures and assertions"
)]
use super::*;

const W: i64 = crate::WINDOW_MS;
const DAY: i64 = 86_400_000;

/// A six-slot pool: slot 0 ACTIVE (class 0, window 144), slot 1 ACTIVE (class 1, window 432), slot 2 RETIRING
/// (class 0, window 143), slots 3-5 FREE with FIFO numbers 7, 5, 9 (head: slot 4).
fn shared() -> Shared {
    let states = [
        (0, SlotState::Active((0, 144))),
        (1, SlotState::Active((1, 432))),
        (2, SlotState::Retiring((0, 143))),
        (3, SlotState::Free(7)),
        (4, SlotState::Free(5)),
        (5, SlotState::Free(9)),
    ];
    let config = Config {
        limits: Limits {
            s_max: 1_000_000,
            s_fix: 100_000,
        },
        ..Config::default()
    };
    let live = Live {
        pool: Pool::from_rows(&states, config.menu.len()).unwrap(),
        config,
        authority: Authority { b: false, gen: 1 },
        counters: (0..6).map(|_| Counter::start(8_192)).collect(),
        index: Mutex::new(Index::default()),
    };
    let s = Shared::default();
    s.install(Some(live)).unwrap();
    s
}

#[test]
fn reserve_resolves_the_window_slot_and_refuses_without_one() {
    let s = shared();
    // T = 100: ⌊(100 + 1 day) / W⌋ = 144 → slot 0; a 3-day retention → window 432 → slot 1.
    assert_eq!(s.reserve(DAY, 100, 1_000), Ok(0));
    assert_eq!(s.reserve(3 * DAY, 100, 1_000), Ok(1));
    // No slot for window 145 yet: the fixed retryable refusal; a retention outside the menu is rejected.
    assert_eq!(s.reserve(DAY, W, 1_000), Err(Error::Disconnected));
    assert_eq!(s.reserve(2 * DAY, 100, 1_000), Err(Error::Rejected));
    // The bound is S_max − S_fix − R = 580,512: 8,192 + 1,000 charged so far.
    assert_eq!(s.reserve(DAY, 100, 571_320), Ok(0));
    assert_eq!(s.reserve(DAY, 100, 1), Err(Error::Disconnected));
    assert_eq!(s.counter(0), Some((580_512, false)));
}

#[test]
fn the_view_marks_free_slots_and_window_ends() {
    let s = shared();
    s.with(|live| {
        assert_eq!(
            live.view(0),
            Some(SlotView {
                free: false,
                window_end: 145 * W
            })
        );
        assert_eq!(
            live.view(2),
            Some(SlotView {
                free: false,
                window_end: 144 * W
            })
        );
        assert!(live.view(4).unwrap().free);
        assert_eq!(live.view(6), None);
        Ok(())
    })
    .unwrap();
}

#[test]
fn inflight_lists_retiring_slots_then_the_owed_head_and_expired_lists_ended_windows_by_end_and_class(
) {
    let s = shared();
    // C5a splits the work list: item 0 (RETIRING slots, then the owed FREE head) and item 2 (ended windows).
    assert_eq!(canon::inflight(&s, None, false).unwrap(), vec![(2, false)]);
    assert_eq!(
        canon::inflight(&s, Some(4), false).unwrap(),
        vec![(2, false), (4, true)]
    );
    // FIX-A (G1): a recorded dirty head that is no longer the FREE head refuses instead of drifting.
    assert!(canon::inflight(&s, Some(2), false).is_err());
    // C8TWIN-D2: the startup obligation canonicalizes the head after the RETIRING completions (slot 4 here; slot 2
    // goes to the FIFO tail), never twice when FIX-A's record is also set.
    assert_eq!(
        canon::inflight(&s, None, true).unwrap(),
        vec![(2, false), (4, true)]
    );
    assert_eq!(
        canon::inflight(&s, Some(4), true).unwrap(),
        vec![(2, false), (4, true)]
    );
    // At n = 145·W window 144 (slot 0) has ended; window 432 has not.
    assert_eq!(canon::expired(&s, 145 * W).unwrap(), vec![0]);
    assert_eq!(canon::expired(&s, 144 * W).unwrap(), Vec::<u32>::new());
    assert_eq!(canon::expired(&s, 433 * W).unwrap(), vec![0, 1]);
}

#[test]
fn widen_keeps_the_superset_and_an_empty_shared_pool_refuses() {
    let s = shared();
    s.widen([1; 32], 0, 7).unwrap();
    s.widen([1; 32], 0, 3).unwrap();
    s.with(|live| {
        let e = live.index.lock().unwrap().entry(&[1; 32], 0).unwrap();
        assert_eq!((e.a, e.b), (3, 7));
        Ok(())
    })
    .unwrap();
    let empty = Shared::default();
    assert_eq!(empty.reserve(DAY, 100, 1), Err(Error::Disconnected));
    assert_eq!(empty.widen([1; 32], 0, 1), Err(Error::Disconnected));
}

/// A pool over `states` (no counters needed by item 0's list).
fn shared_with(states: &[(u32, SlotState)]) -> Shared {
    let config = Config::default();
    let n = states.len();
    let live = Live {
        pool: Pool::from_rows(states, config.menu.len()).unwrap(),
        config,
        authority: Authority { b: false, gen: 1 },
        counters: (0..n).map(|_| Counter::start(0)).collect(),
        index: Mutex::new(Index::default()),
    };
    let s = Shared::default();
    s.install(Some(live)).unwrap();
    s
}

#[test]
fn c8twin_d2_the_startup_head_is_derived_after_the_retiring_completions() {
    // C8D2-ASTRA-02: no FREE slot and one RETIRING slot (a handover into the last FREE destination, then a crash
    // before the old slot's Tm). Item 0 canonicalizes the RETIRING slot, which becomes the FIFO head, and the startup
    // obligation then canonicalizes that same slot: two entries, both counted by the estimate.
    let s = shared_with(&[
        (0, SlotState::Active((0, 144))),
        (1, SlotState::Retiring((0, 143))),
    ]);
    s.with(|live| {
        assert_eq!(canon::head_after_retiring(&live.pool).unwrap(), Some(1));
        Ok(())
    })
    .unwrap();
    assert_eq!(
        canon::inflight(&s, None, true).unwrap(),
        vec![(1, false), (1, true)]
    );
    // C8D2-ASTRA-07: two keys' old slots outstanding (after an earlier failed cleanup), then the head (slot 3, the
    // FREE head; both released slots go to the tail behind it).
    let s = shared_with(&[
        (0, SlotState::Active((0, 144))),
        (1, SlotState::Retiring((0, 143))),
        (2, SlotState::Retiring((1, 431))),
        (3, SlotState::Free(4)),
        (4, SlotState::Active((1, 432))),
    ]);
    assert_eq!(
        canon::inflight(&s, None, true).unwrap(),
        vec![(1, false), (2, false), (3, true)]
    );
    // No FREE slot even after the completions: nothing can hold an aborted copy, so there is no head entry (the
    // caller voids the obligation).
    let s = shared_with(&[
        (0, SlotState::Active((0, 144))),
        (1, SlotState::Active((1, 432))),
    ]);
    assert_eq!(canon::inflight(&s, None, true).unwrap(), vec![]);
    s.with(|live| {
        assert_eq!(canon::head_after_retiring(&live.pool).unwrap(), None);
        Ok(())
    })
    .unwrap();
}

#[test]
fn only_a_block_that_called_td_counts_toward_the_retry_streak() {
    // CAPMOVE-D3: the labels `canonicalize_traced` leaves from Td on; refused before Td (the caller's initial label,
    // or the plan step) is not counted.
    for at in [
        "canon:td",
        "canon:tr",
        "canon:tv",
        "canon:tm",
        "canon:memory",
    ] {
        assert!(canon::td_attempted(at), "{at}");
    }
    // TV-FREEZE E5-opus-02: past the sequence the release is published, and the caller's streak ends there.
    for at in [
        "canonicalize_block",
        "canon:plan",
        "move:start",
        "canon:block_epilogue",
        "",
    ] {
        assert!(!canon::td_attempted(at), "{at}");
    }
}
