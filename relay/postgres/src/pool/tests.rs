#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic pool and page fixtures and assertions"
)]
use super::*;

#[test]
fn pool_bound_matches_design_and_target_exceeds_it() {
    // Design 3.3: Σ⌈r/W⌉ = 7,920, plus 5 × (6 + 4 + 1) = 55, plus 1.
    assert_eq!(p_min(), Some(7_976));
    assert!(u64::from(P_TARGET) >= p_min().unwrap_or(u64::MAX));
}

#[test]
fn bootstrap_truncate_names_exactly_the_pool_tables() {
    let truncate = crate::sql::bootstrap_truncate();
    let (verb, list) = truncate.as_str().split_once(' ').unwrap();
    assert_eq!(verb.len(), 8);
    let listed: Vec<&str> = list.split(", ").collect();
    assert_eq!(listed, TABLES.to_vec());
    assert!(!listed.iter().any(|t| t.contains("custody")));
}

#[test]
fn last_page_fill_counts_rows_after_the_first_page() {
    let mut slots = Slots::new();
    // First page shared with initdb rows: 3 slots; pages 11 and 12 full with 4; page 13 has 2.
    let layout = [(10, 3), (11, 4), (12, 4), (13, 2)];
    let mut i = 0;
    for (blk, n) in layout {
        for off in 0..n {
            slots.insert(i, (blk, off + 1));
            i += 1;
        }
    }
    assert_eq!(last_page_fill(&slots), (2, 4));
    slots.insert(i, (13, 3));
    slots.insert(i + 1, (13, 4));
    assert_eq!(last_page_fill(&slots), (4, 4));
    assert_eq!(last_page_fill(&Slots::new()), (0, 0));
}
