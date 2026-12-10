#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic canonicalization fixtures and assertions"
)]
use super::*;

fn obs(heap_bytes: i64, index_bytes: i64, heap: Stats, index: Stats) -> SlotObservation {
    SlotObservation {
        heap_bytes,
        index_bytes,
        heap,
        index,
    }
}
const FREE: SlotObservation = SlotObservation {
    heap_bytes: 0,
    index_bytes: EMPTY_INDEX_BYTES,
    heap: FREE_HEAP,
    index: FREE_INDEX,
};

#[test]
fn guarded_truncate_accepts_only_exact_after_truncate_values() {
    assert!(truncate_precondition(&TRUNCATED, &[TRUNCATED, TRUNCATED]).is_ok());
    // A vacuumed mutable table (counted values (0, 0)) is refused: the fixture of design 5.1.
    let vacuumed = Stats::new(0, 0.0, 0, 0);
    assert_eq!(
        truncate_precondition(&vacuumed, &[TRUNCATED]),
        Err(Fault::Precondition)
    );
    assert_eq!(
        truncate_precondition(&TRUNCATED, &[FREE_INDEX]),
        Err(Fault::Precondition)
    );
    // Round 2's index value (1, 0) is not the after-TRUNCATE value (P0-2).
    assert_eq!(
        truncate_precondition(&TRUNCATED, &[Stats::new(1, 0.0, 0, 0)]),
        Err(Fault::Precondition)
    );
    // −0.0 is not 0.0 and a near value is not exact.
    assert_eq!(
        truncate_precondition(&Stats::new(0, -0.999_999, 0, 0), &[]),
        Err(Fault::Precondition)
    );
    assert!(!Stats::new(0, -0.0, 0, 0).is(&FREE_HEAP));
}

#[test]
fn reindex_precondition_accepts_exactly_two_index_values() {
    let ok = |index| ReindexCheck {
        live_rows: false,
        foreign_snapshot: false,
        index,
    };
    assert!(reindex_precondition(&ok(FREE_INDEX)).is_ok());
    assert!(reindex_precondition(&ok(REINDEXED_INDEX)).is_ok());
    for bad in [
        Stats::new(1, -1.0, 0, 0),
        Stats::new(0, 0.0, 0, 0),
        Stats::new(2, 0.0, 0, 0),
        Stats::new(1, 5.0, 0, 0),
    ] {
        assert_eq!(
            reindex_precondition(&ok(bad)),
            Err(Fault::Precondition),
            "{bad:?}"
        );
    }
    let mut c = ok(FREE_INDEX);
    c.live_rows = true;
    assert_eq!(reindex_precondition(&c), Err(Fault::Precondition));
    let mut c = ok(FREE_INDEX);
    c.foreign_snapshot = true; // RECENTLY_DEAD rows could be built
    assert_eq!(reindex_precondition(&c), Err(Fault::Precondition));
}

/// Re-entry after a crash at every canonicalization point (3.7): the whole sequence from Td, always, and the
/// index-row value it then meets is one the Tr precondition accepts.
#[test]
fn reentry_from_every_crash_point() {
    let data = Stats::new(12, 300.0, 12, 12);
    // (crash point, observation of the RETIRING slot, index row Tr will meet)
    let points = [
        ("after T1 (move)", obs(98_304, 40_960, data, FREE_INDEX)),
        ("after Td", obs(106_496, 40_960, data, FREE_INDEX)),
        ("after Tr", obs(106_496, 0, data, REINDEXED_INDEX)),
        (
            "mid Tv before truncation",
            obs(106_496, 8_192, data, REINDEXED_INDEX),
        ),
        (
            "mid Tv after truncation",
            obs(0, 8_192, Stats::new(13, 0.0, 0, 0), REINDEXED_INDEX),
        ),
        ("after post-check", FREE),
    ];
    for (name, o) in points {
        assert_eq!(
            reentry(MapState::Retiring, &o).unwrap(),
            Reentry::Canonicalize,
            "{name}"
        );
        let tr = ReindexCheck {
            live_rows: false,
            foreign_snapshot: false,
            index: o.index,
        };
        assert!(reindex_precondition(&tr).is_ok(), "{name}");
    }
}

#[test]
fn free_slots_head_and_non_head() {
    // C8TWIN-D2: the startup head is canonicalized whatever its observation: exactly canonical, aborted T1 tuples
    // (a crash inside a move's T1) or stale statistics alike, so the choice cannot follow traffic.
    let aborted = obs(16_384, 16_384, FREE_HEAP, FREE_INDEX);
    let stale_stats = obs(0, 8_192, Stats::new(0, 0.0, 0, 0), REINDEXED_INDEX);
    for o in [FREE, aborted, stale_stats] {
        assert_eq!(
            reentry(MapState::Free { head: true }, &o).unwrap(),
            Reentry::Canonicalize
        );
    }
    assert_eq!(
        reentry(MapState::Free { head: false }, &FREE).unwrap(),
        Reentry::Keep
    );
    // Anywhere else it is an operator state.
    assert_eq!(
        reentry(MapState::Free { head: false }, &aborted),
        Err(Fault::FreeSlotDirty)
    );
    assert!(Fault::FreeSlotDirty.is_operator_state());
    // Exact FREE values are part of the canonical state.
    assert_eq!(
        reentry(MapState::Free { head: false }, &stale_stats),
        Err(Fault::FreeSlotDirty)
    );
    assert_eq!(reentry(MapState::Active, &aborted).unwrap(), Reentry::Keep);
}

#[test]
fn post_checks_and_tv() {
    assert!(post_check(&FREE).is_ok());
    assert_eq!(
        post_check(&obs(8_192, 8_192, FREE_HEAP, FREE_INDEX)),
        Err(Fault::NotCanonical)
    );
    assert_eq!(
        post_check(&obs(0, 16_384, FREE_HEAP, FREE_INDEX)),
        Err(Fault::NotCanonical)
    );
    assert_eq!(
        post_check(&obs(0, 8_192, FREE_HEAP, REINDEXED_INDEX)),
        Err(Fault::NotCanonical)
    );
    assert!(tv_truncated(1).is_ok());
    assert_eq!(tv_truncated(0), Err(Fault::NotCanonical)); // refused truncation: honest failed block
    assert_eq!(tv_truncated(2), Err(Fault::NotCanonical));
    assert!(free_head_empty(0, 8_192).is_ok());
    assert_eq!(free_head_empty(8_192, 8_192), Err(Fault::NotCanonical));
    assert_eq!(free_head_empty(0, 0), Err(Fault::NotCanonical));
    assert!(!Fault::NotCanonical.is_operator_state());
}
