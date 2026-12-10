#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic pair fixtures and assertions"
)]
use super::*;

/// Every combination of contents over generations {g−2 … g+2}, empty and mixed: exactly the documented cases
/// yield authority.
#[test]
fn authority_over_every_combination() {
    let g = 10u64;
    let mut all = vec![Contents::Empty, Contents::Mixed];
    all.extend((g - 2..=g + 2).map(Contents::Gen));
    let mut accepted = 0;
    for &a in &all {
        for &b in &all {
            let got = authority(a, b);
            let want = match (a, b) {
                (Contents::Gen(x), Contents::Empty) => Some((Side::A, x, None)),
                (Contents::Empty, Contents::Gen(y)) => Some((Side::B, y, None)),
                (Contents::Gen(x), Contents::Gen(y)) if y == x + 1 => {
                    Some((Side::B, y, Some(Side::A)))
                }
                (Contents::Gen(x), Contents::Gen(y)) if x == y + 1 => {
                    Some((Side::A, x, Some(Side::B)))
                }
                _ => None,
            };
            match want {
                Some((side, gen, stale)) => {
                    accepted += 1;
                    assert_eq!(got, Ok(Authority { side, gen, stale }), "{a:?} {b:?}");
                }
                None => assert_eq!(got, Err(Fault::PairAuthority), "{a:?} {b:?}"),
            }
        }
    }
    // 5 single-table cases per side, 4 adjacent pairs per order.
    assert_eq!(accepted, 5 + 5 + 4 + 4);
    assert!(Fault::PairAuthority.is_operator_state());
}

#[test]
fn contents_summary() {
    assert_eq!(Contents::of(&[]), Contents::Empty);
    assert_eq!(Contents::of(&[4, 4, 4]), Contents::Gen(4));
    assert_eq!(Contents::of(&[4, 5]), Contents::Mixed);
    assert_eq!(
        authority(Contents::Gen(u64::MAX), Contents::Gen(0)),
        Err(Fault::PairAuthority)
    );
}

#[test]
fn record_pair_requires_one_row() {
    assert_eq!(record_authority(&[3], &[]).unwrap().side, Side::A);
    assert_eq!(record_authority(&[3, 3], &[]), Err(Fault::PairAuthority));
    assert_eq!(record_authority(&[3], &[4]).unwrap().stale, Some(Side::A));
    assert_eq!(record_authority(&[3], &[4, 4]), Err(Fault::PairAuthority));
}
