#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
use super::*;
#[test]
fn uncertain_admission_is_never_rejected() {
    for (code, expected) in [
        (1u32, "null"),
        (2, "true"),
        (3, "false"),
        (4, "false"),
        (5, "false"),
        (0, "null"),
    ] {
        let mut reply = vec![0; 64];
        reply[4..8].copy_from_slice(&code.to_le_bytes());
        assert!(admission(Some(&reply)) == expected);
    }
    assert!(admission(None) == "null");
    assert!(admission(Some(&[])) == "null");
}

#[test]
fn transient_answers_are_distinct_from_rejection() {
    for (code, expected) in [
        (2u32, "admitted"),
        (3, "stale_refresh"),
        (4, "try_later"),
        (5, "rejected"),
        (1, "unknown"),
        (0, "unknown"),
    ] {
        let mut reply = vec![0; 64];
        reply[4..8].copy_from_slice(&code.to_le_bytes());
        assert!(answer(Some(&reply)) == expected);
    }
    assert!(answer(None) == "unknown");
    assert!(answer(Some(&[])) == "unknown");
}

mod hostwire;

#[test]
fn truncated_success_reply_is_not_a_plausible_measurement() {
    assert!(send_metadata(Some(&[0; 47])).is_err());
    assert!(send_metadata(None).is_ok_and(|(canary, seq)| canary.is_empty() && seq == 0));
    assert!(send_metadata(Some(&[0; 48])).is_ok_and(|(canary, seq)| canary.len() == 64 && seq == 0));
}
