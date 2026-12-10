#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic XID fixtures and assertions"
)]
use super::*;

fn observed(b: u64, n: u64) -> Observed {
    Observed {
        relations: vec![
            ("r".into(), b % EPOCH),
            ("i".into(), 0),
            ("t".into(), (b + 5) % EPOCH),
            ("v".into(), 0),
        ],
        databases: vec![(b + 7) % EPOCH],
        oldest_xid: (b + 7) % EPOCH,
        pg_xact: vec![format!("{:04X}", segment(b)), format!("{:04X}", segment(n))],
        n,
    }
}

#[test]
fn projection_is_wrap_safe_and_fails_closed() {
    assert_eq!(project(100, 1_000), Ok(100));
    // N in epoch 1 just after the wrap: x near 2³² − 1 is behind it.
    let n = EPOCH + 10;
    assert_eq!(project(EPOCH - 6, n), Ok(EPOCH - 6));
    assert_eq!(project(5, n), Ok(EPOCH + 5));
    // d = 2³¹ − 1 accepted, 2³¹ refused.
    let n = 3 * EPOCH;
    assert_eq!(project(EPOCH - (HALF - 1), n), Ok(n - (HALF - 1)));
    assert_eq!(project(EPOCH - HALF, n), Err(Fault::Horizon));
    for x in [0, 1, 2, EPOCH] {
        assert_eq!(project(x, n), Err(Fault::Horizon), "{x}");
    }
    assert_eq!(relation("r", 0, n), Err(Fault::Horizon));
    assert_eq!(relation("i", 0, n), Ok(None));
    assert_eq!(relation("i", 5, n), Err(Fault::Horizon));
    assert_eq!(relation("m", 5, 100), Ok(Some(5)));
}

#[test]
fn step7_passes_and_each_condition_refuses() {
    let b = 7 * SEG;
    let n = b + 300_000;
    assert_eq!(step7(b, b - SEG, &observed(b, n)), Ok(()));
    assert_eq!(observed(b, n).oldest(), Ok(b));
    let mut o = observed(b, n);
    o.relations.push(("r".into(), b - 1));
    assert_eq!(
        step7(b, b - SEG, &o),
        Err(Fault::Horizon),
        "relfrozenxid below B"
    );
    let mut o = observed(b, n);
    o.databases.push(b - 1);
    assert_eq!(
        step7(b, b - SEG, &o),
        Err(Fault::Horizon),
        "datfrozenxid below B"
    );
    let mut o = observed(b, n);
    o.oldest_xid = b - 1;
    assert_eq!(
        step7(b, b - SEG, &o),
        Err(Fault::Horizon),
        "oldest_xid below B"
    );
    let mut o = observed(b, n);
    o.pg_xact.push(format!("{:04X}", segment(b) - 1));
    assert_eq!(
        step7(b, b - SEG, &o),
        Err(Fault::Horizon),
        "older pg_xact file"
    );
    for name in ["00000", "007g", "07", "pgsql"] {
        let mut o = observed(b, n);
        o.pg_xact.push(name.into());
        assert_eq!(step7(b, b - SEG, &o), Err(Fault::Horizon), "{name}");
    }
    let mut o = observed(b, n);
    o.databases.clear();
    assert_eq!(step7(b, b - SEG, &o), Err(Fault::Horizon));
}

#[test]
fn span_bound_is_exact() {
    let l = 3 * SEG;
    let b = l + HALF - SEG;
    let at = |n| observed(b, n);
    assert_eq!(step7(b, l, &at(l + HALF)), Ok(()));
    assert_eq!(step7(b, l, &at(l + HALF + 1)), Err(Fault::XidSpan));
    assert!(Fault::XidSpan.is_operator_state() && !Fault::Horizon.is_operator_state());
}

/// Accepted 2.5's wrap example: `B` at epoch 2 xid 0 puts `s(B) = 0000`; a leftover `0FFF` is outside the interval
/// and refused, although no name is numerically below `0000`.
#[test]
fn segment_interval_is_circular() {
    let b = 2 * EPOCH;
    let n = b + 3 * SEG + 17;
    assert_eq!(segment(b), 0);
    assert!(in_interval(0, b, n) && in_interval(3, b, n) && !in_interval(4, b, n));
    assert!(!in_interval(0xFFF, b, n));
    let mut o = observed(b, n);
    o.relations = vec![("r".into(), 5)];
    o.databases = vec![5];
    o.oldest_xid = 5;
    o.pg_xact = vec!["0000".into(), "0003".into()];
    assert_eq!(step7(b, b - SEG, &o), Ok(()));
    o.pg_xact.push("0FFF".into());
    assert_eq!(step7(b, b - SEG, &o), Err(Fault::Horizon));
    // An interval crossing 0FFF → 0000.
    let b = 2 * EPOCH - 2 * SEG;
    let n = 2 * EPOCH + SEG;
    assert!(
        in_interval(0xFFE, b, n)
            && in_interval(0xFFF, b, n)
            && in_interval(0, b, n)
            && in_interval(1, b, n)
    );
    assert!(!in_interval(2, b, n) && !in_interval(0xFFD, b, n));
    // Aliasing: N₇ − L above 2³² − 2²⁰ would put an obligated segment's name back inside I; the span refuses first.
    let l = SEG;
    let b = l + EPOCH - 2 * SEG;
    let o = observed(b, b + SEG);
    assert_eq!(step7(b, l, &o), Err(Fault::XidSpan));
}
