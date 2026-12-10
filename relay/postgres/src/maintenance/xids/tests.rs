#![allow(
    clippy::unwrap_used,
    clippy::arithmetic_side_effects,
    reason = "estimate fixtures and assertions"
)]
use super::*;

fn rewrite() -> u64 {
    u64::try_from(REWRITE.len()).unwrap()
}

fn batch() -> u64 {
    u64::try_from(crate::round::worklist::FREE_FREEZE_BATCH).unwrap()
}

#[test]
fn c8twin_d2_the_owed_head_adds_one_block_and_at_a_batch_boundary_one_freeze() {
    // C8D2-ASTRA-05: the production estimate (`planned_blocks` passes this to `begin_plan`) with and without the
    // head obligation. Away from a FREE_FREEZE_BATCH boundary the head adds its own block only.
    let off = PlanCounts {
        free: 3 * batch() + 5,
        ..PlanCounts::default()
    };
    let with = |c: PlanCounts| PlanCounts { head: true, ..c };
    assert_eq!(planned_j(&with(off)), planned_j(&off) + 1);
    // At the boundary the counted head also needs one more freeze block (conservative: rotating the head keeps the
    // FREE count, but the estimate counts it again).
    let edge = PlanCounts {
        free: 3 * batch(),
        ..PlanCounts::default()
    };
    assert_eq!(planned_j(&with(edge)), planned_j(&edge) + 2);
    // The exact value for a fresh startup with ten FREE slots and the head owed: the head, the mutable rebuilds and
    // their retry allowance, item 4, one freeze block, and the four closing blocks (quiesce, record pair, final, the
    // miss reserve).
    let fresh = PlanCounts {
        free: 10,
        head: true,
        ..PlanCounts::default()
    };
    assert_eq!(planned_j(&fresh), 1 + rewrite() + MARKER_TRIES + 1 + 1 + 4);
}

#[test]
fn c8twin_d2_every_outstanding_retiring_slot_and_one_head_are_counted() {
    // C8D2-ASTRA-07: two keys' old slots outstanding (after an earlier failed cleanup) and the head obligation:
    // three item-0 canonicalizations, and the three released slots in the freezes. C8D2-ASTRA-02: with no FREE slot
    // the head is the first released RETIRING slot, still one block.
    let none = PlanCounts::default();
    let two = PlanCounts {
        retiring: 2,
        head: true,
        ..PlanCounts::default()
    };
    assert_eq!(planned_j(&none), rewrite() + MARKER_TRIES + 1 + 4);
    assert_eq!(planned_j(&two), planned_j(&none) + 3 + 1);
    let one = PlanCounts {
        retiring: 1,
        head: true,
        ..PlanCounts::default()
    };
    assert_eq!(planned_j(&one), planned_j(&none) + 2 + 1);
    // A marker resume and both stale pairs add their own blocks on top.
    let all = PlanCounts {
        stale: 2,
        marker: true,
        ..two
    };
    assert_eq!(planned_j(&all), planned_j(&two) + 2 + MARKER_TRIES);
}
