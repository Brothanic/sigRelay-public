//! Store-history §8.1 oracle through `e`/`y` (plan L3, D-6): the normalized differential's
//! cases (`crate::tests::differential`, itself checked against eae73ef9) replayed through the
//! real records give the same plan as today's lists, record by record. A small case runs in
//! Fast; the counted one is `#[ignore]`d for the store Long items.
use super::*;
use crate::tests::differential::{check, eq, input, snapshot, state, Input, Rng, INDEX_COVER};
use std::collections::BTreeMap;

/// `e`/`y` holding exactly the records of `s` (a logical record with its own fresh pair,
/// since no live frame is logical-only), all staged live at floor 0.
fn build(view: &View, s: &ReceiveState) -> (Dir, ReceiveHeads) {
    let mut dir = Dir::new();
    let empty = log::Head::default();
    let builder = view.at(0);
    let mut heads = ReceiveHeads::default();
    for (n, l) in s.logical.iter().enumerate() {
        let filler = pair_record(500 + n as u64, l.deadline);
        heads = dir
            .stage(&builder, &heads, &empty, Some(l), Some(&filler))
            .unwrap();
    }
    for r in &s.replay {
        heads = dir.stage(&builder, &heads, &empty, None, Some(r)).unwrap();
    }
    (dir, heads)
}

/// The decision of one case through `e`/`y` under the state's own floor, which must equal
/// today's lists and the fixture record by record; then the historical §8.1 checks
/// (`crate::tests::differential::check`, with its documented exceptions) on that segmented
/// plan. Returns the label the historical test tallies.
fn one(
    records: &dyn ReceiveRecords,
    s: &ReceiveState,
    (h, c, a, clock): &Input,
    cover: &mut BTreeMap<&'static str, u32>,
) -> String {
    let lists = receive(&s.core(), s, h, c, *a, *clock, eq);
    let segmented = receive(&s.core(), records, h, c, *a, *clock, eq);
    assert!(
        same_plan(&lists, &segmented),
        "{:?}",
        lists.as_ref().map(|p| p.outcome)
    );
    let fixture = receive(&s.core(), &MemoryRecords::new(s), h, c, *a, *clock, eq);
    assert!(same_plan(&lists, &fixture));
    let plan = segmented.unwrap();
    let applied = s.apply(&plan).unwrap();
    let old = snapshot(s.clone());
    assert!(old.validate().is_ok());
    assert!(crate::validate_successor(&old, &snapshot(applied.clone())).is_ok());
    assert!(plan.next.floor == (*clock).max(s.floor) && plan.next.context == s.context);
    match check(s, h, c, *a, *clock, &plan, &applied, cover) {
        Some(fix) => format!("{fix:?}"),
        None => format!("{:?}", plan.outcome),
    }
}

/// `inputs` generated envelopes on each of `states` generated states.
fn run(
    states: u32,
    inputs: u32,
    seed: u64,
) -> (BTreeMap<String, u32>, BTreeMap<&'static str, u32>) {
    let view = View::new();
    let mut rng = Rng(seed);
    let (mut seen, mut cover) = (BTreeMap::new(), BTreeMap::new());
    for _ in 0..states {
        let s = state(&mut rng);
        let (dir, heads) = build(&view, &s);
        let log = view.at(s.floor);
        let records = log.records(&dir.fs, &heads, &EMPTY);
        for _ in 0..inputs {
            let case = input(&mut rng, &s);
            *seen
                .entry(one(&records, &s, &case, &mut cover))
                .or_insert(0) += 1;
        }
    }
    (seen, cover)
}

#[test]
fn the_differential_through_e_and_y_small() {
    // The historical stream's own first cases (one input per state), then a reused-state run.
    let (seen, _) = run(150, 1, 0x5eed_d1d2);
    assert!(seen.len() >= 4, "{seen:?}");
    let (seen, _) = run(100, 4, 0x5eed_c10a);
    assert!(seen.len() >= 5, "{seen:?}");
}

/// L3-ASTRA-04: the historical §8.1 stream itself (seed, one input per state, in order),
/// replayed through both paths with the historical checks on every segmented plan. The
/// first 30,000 of its 150,000 cases fit the store Long budget in a debug build.
#[test]
#[ignore = "long: the first 30,000 historical differential cases through e/y"]
fn the_differential_through_e_and_y_on_the_historical_stream() {
    let (seen, _) = run(30_000, 1, 0x5eed_d1d2);
    for label in [
        "Processed",
        "Duplicate",
        "Conflict",
        "Expired",
        "Rejected(Policy)",
    ] {
        assert!(
            seen.get(label).copied().unwrap_or(0) >= 100,
            "{label}: {seen:?}"
        );
    }
    println!("historical stream, 30,000 cases through e/y: {seen:?}");
}

/// D-6: the counted differential, 150,000 cases on 10,000 states (fifteen inputs each), with
/// the historical checks on every segmented plan and the historical thresholds: every
/// decision, every listed fix and every index condition at least 100 times.
#[test]
#[ignore = "long: 150,000 differential cases through e/y"]
fn the_differential_through_e_and_y_counted() {
    let (seen, cover) = run(10_000, 15, 0x5eed_d1d2);
    for label in [
        "Processed",
        "Duplicate",
        "Conflict",
        "Expired",
        "Rejected(Policy)",
        "Rejected(Content)",
        "RegressedOrdinal",
        "ImpossibleCount",
        "TimeOverflow",
        "LivePair",
    ] {
        let n = seen.get(label).copied().unwrap_or(0);
        assert!(n >= 100, "{label}: {seen:?}");
    }
    for label in INDEX_COVER
        .into_iter()
        .chain(["CurrentKeyPastCustody", "OldKeyPastRetention"])
    {
        let n = cover.get(label).copied().unwrap_or(0);
        assert!(n >= 100, "{label}: {cover:?}");
    }
    println!("e/y differential over 150,000 cases: {seen:?}");
    println!("index conditions: {cover:?}");
}
