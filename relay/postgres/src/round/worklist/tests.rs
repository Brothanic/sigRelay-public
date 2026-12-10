#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic window-map fixtures and assertions"
)]
use super::*;

const W: i64 = crate::WINDOW_MS;
const S: i64 = 1_000;
/// P0's labelled menu: a 20-minute test class plus the product menu (`p0/relay.py` CLASSES).
const P0_MENU: [i64; 6] = [
    1_200 * S,
    DAY_MS,
    3 * DAY_MS,
    7 * DAY_MS,
    14 * DAY_MS,
    30 * DAY_MS,
];

#[test]
fn pool_bound() {
    assert_eq!(p_min(&PRODUCT_MENU).unwrap(), 7_976);
    assert_eq!(p_min(&P0_MENU).unwrap(), 7_976 + 2 + 11);
    assert!(assert_pool_bound(8_044, &PRODUCT_MENU).is_ok());
    assert!(assert_pool_bound(7_976, &PRODUCT_MENU).is_ok());
    assert_eq!(
        assert_pool_bound(7_975, &PRODUCT_MENU),
        Err(Fault::PoolBound)
    );
    assert_eq!(p_min(&[]).unwrap(), 1);
    assert_eq!(p_min(&[-1]), Err(Fault::Arithmetic));
}

fn free_pool(p: u32) -> Pool {
    let rows: Vec<_> = (0..p).map(|s| (s, SlotState::Free(u64::from(s)))).collect();
    Pool::from_rows(&rows, 6).unwrap()
}

#[test]
fn map_validation() {
    assert!(Pool::from_rows(
        &[(0, SlotState::Free(3)), (1, SlotState::Active((0, 9)))],
        1
    )
    .is_ok());
    let bad: [&[(u32, SlotState)]; 6] = [
        &[(0, SlotState::Free(1)), (0, SlotState::Free(2))], // slot twice
        &[(0, SlotState::Free(1)), (2, SlotState::Free(2))], // slot 1 missing
        &[(0, SlotState::Free(1)), (1, SlotState::Free(1))], // FIFO number twice
        &[
            (0, SlotState::Active((0, 4))),
            (1, SlotState::Active((0, 4))),
        ], // two ACTIVE for a key
        &[
            (0, SlotState::Retiring((0, 4))),
            (1, SlotState::Retiring((0, 4))),
        ],
        &[(0, SlotState::Active((1, 4)))], // class outside the menu
    ];
    for rows in bad {
        assert_eq!(Pool::from_rows(rows, 1), Err(Fault::Pool), "{rows:?}");
    }
    assert!(Fault::Pool.is_operator_state());
    // A move leaves one ACTIVE and one RETIRING slot for the same key: valid.
    assert!(Pool::from_rows(
        &[
            (0, SlotState::Retiring((0, 4))),
            (1, SlotState::Active((0, 4)))
        ],
        1
    )
    .is_ok());
}

#[test]
fn fifo_order() {
    let mut pool = free_pool(4);
    assert_eq!(pool.free_head(), Some(0));
    assert_eq!(pool.take_head(SlotState::Active((0, 1))).unwrap(), 0);
    assert_eq!(pool.take_head(SlotState::Active((0, 2))).unwrap(), 1);
    // Released slots go to the tail with fresh numbers.
    assert_eq!(pool.release(0).unwrap(), 4);
    assert_eq!(pool.free_list().collect::<Vec<_>>(), vec![2, 3, 0]);
    let (from, to) = pool.move_window((0, 2)).unwrap();
    assert_eq!((from, to), (1, 2));
    assert_eq!(pool.state(1), Some(SlotState::Retiring((0, 2))));
    assert_eq!(pool.retiring().collect::<Vec<_>>(), vec![1]);
    pool.release(1).unwrap();
    assert_eq!(pool.free_list().collect::<Vec<_>>(), vec![3, 0, 1]);
    // Empty free list: the fixed alarm and a failed block, never a reused non-canonical slot.
    let mut tiny = free_pool(1);
    tiny.take_head(SlotState::Active((0, 1))).unwrap();
    assert_eq!(
        tiny.take_head(SlotState::Active((0, 2))),
        Err(Fault::FreeListEmpty)
    );
    assert_eq!(tiny.move_window((0, 1)), Err(Fault::FreeListEmpty));
    // FIFO numbering after a restart with no FREE slot restarts at 1 but stays unique.
    let mut all_active = Pool::from_rows(&[(0, SlotState::Active((0, 1)))], 1).unwrap();
    assert_eq!(all_active.release(0).unwrap(), 1);
}

#[test]
fn frontier_coverage() {
    let menu = [DAY_MS];
    let c = 1_000 * W;
    // Normal round: cut 30 min after the anchor.
    let f = frontier(&menu, c, c + 1_800 * S, c + 2_700 * S).unwrap();
    assert_eq!(f, (0..=3).map(|k| (0, 1_000 + 144 + k)).collect::<Vec<_>>());
    // Downtime of a day: bounded by T_max (serving stopped at cov + 45 min), not by n.
    let f = frontier(&menu, c, c + DAY_MS, c + 2_700 * S).unwrap();
    assert_eq!(f.len(), 5);
    assert!(f.len() as i64 <= frontier_bound(c, c + DAY_MS, c + 2_700 * S).unwrap());
    // Forward clock adoption: T_max far ahead, bounded by n.
    let f = frontier(&menu, c, c + 1_800 * S, c + 10 * DAY_MS).unwrap();
    assert_eq!(f.len(), 4);
    // Failed attempts keep c, so the next attempt covers their windows too.
    let first = frontier(&menu, c, c + 1_800 * S, c + 2_700 * S).unwrap();
    let retry = frontier(&menu, c, c + 2_400 * S, c + 2_700 * S).unwrap();
    assert!(first.iter().all(|k| retry.contains(k)));
    // About 12 windows per class at most (45 + 30 min plus two boundaries).
    let max = frontier(&P0_MENU, c + 1, c + 1 + 4_500 * S, c + 1 + 4_500 * S).unwrap();
    for class in 0..P0_MENU.len() {
        assert!(max.iter().filter(|k| k.0 == class).count() <= 12);
    }
    assert!(frontier(&menu, c, c - 1, c).unwrap().is_empty());
}

#[test]
fn assignable_windows() {
    let n = 1_000 * W;
    let a = assignable(&[DAY_MS], n).unwrap();
    // ⌊(n + r)/W⌋ … ⌊(n + 55 min + r)/W⌋.
    assert_eq!(a.first(), Some(&(0, 1_144)));
    assert_eq!(a.last(), Some(&(0, 1_149)));
}
