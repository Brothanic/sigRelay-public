#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "public development-authority format fixture"
)]
use super::*;
#[test]
fn version_one_layout_and_exact_length_are_frozen() {
    let record = DevelopmentAuthority(Zeroizing::new([0; 384]));
    let bytes = record.encode();
    assert!(bytes.len() == 394 && bytes.get(..10) == Some(b"SRDEVKEY\0\x01"));
    assert!(bytes.get(10..).unwrap().iter().all(|b| *b == 0));
    let decoded = DevelopmentAuthority::decode(&bytes).unwrap();
    assert!(decoded.0.iter().all(|b| *b == 0));
    let mut changed = bytes.clone();
    changed[9] = 2;
    assert!(DevelopmentAuthority::decode(&changed).is_err());
    changed = bytes.clone();
    changed.push(0);
    assert!(DevelopmentAuthority::decode(&changed).is_err());
    assert!(DevelopmentAuthority::decode(&bytes[..393]).is_err());
}
