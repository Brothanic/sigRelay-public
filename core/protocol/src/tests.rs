#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "production panic restrictions do not apply to test fixtures and assertions"
)]
use super::*;

#[test]
fn role_derivation_completed_tuple_order_and_equality() {
    let low = Nonce::<RoleNonce>::new([0x7f; 32]).unwrap_or_else(|_| panic!("ROLE nonce"));
    let high = Nonce::<RoleNonce>::new([0x80; 32]).unwrap_or_else(|_| panic!("ROLE nonce"));
    let a =
        Digest::<BootstrapPreludeDigest>::new([0xf0; 48]).unwrap_or_else(|_| panic!("ROLE digest"));
    let b =
        Digest::<BootstrapPreludeDigest>::new([0x01; 48]).unwrap_or_else(|_| panic!("ROLE digest"));
    assert!(
        derive_bootstrap_transcript_role(&low, &a, &high, &b) == Ok(TranscriptRole::P0),
        "ROLE unsigned less"
    );
    assert!(
        derive_bootstrap_transcript_role(&high, &b, &low, &a) == Ok(TranscriptRole::P1),
        "ROLE unsigned greater"
    );
    assert!(
        derive_bootstrap_transcript_role(&low, &a, &low, &b).is_err(),
        "ROLE equal nonce rejects"
    );
    assert!(
        derive_bootstrap_transcript_role(&low, &a, &high, &a).is_err(),
        "ROLE equal digest rejects"
    );
    assert!(
        derive_bootstrap_transcript_role(&low, &a, &low, &a).is_err(),
        "ROLE equal tuple rejects"
    );
    let mut later = [0x7f; 32];
    later[31] = 0x80;
    let later = Nonce::<RoleNonce>::new(later).unwrap_or_else(|_| panic!("ROLE nonce"));
    assert!(
        derive_bootstrap_transcript_role(&low, &a, &later, &b) == Ok(TranscriptRole::P0),
        "ROLE late byte less"
    );
    assert!(
        derive_bootstrap_transcript_role(&later, &b, &low, &a) == Ok(TranscriptRole::P1),
        "ROLE late byte greater"
    );
}

// V2-CRATE-002: the current wire validator and pure selector share role order.
#[test]
fn wire_instance_agrees_with_protocol_role_selection() {
    use sigrelay_wire::{
        codec::{Boundary, Core, Kind},
        SelectedWireProfile as P,
    };
    let boundary = Boundary {
        relationship_route: true,
        next_entry_is_envelope: true,
        environment_id: &P::ENVIRONMENT_ID,
        relay_namespace: P::RELAY_NAMESPACE,
    };
    let mut late = [127; 32];
    late[31] = 128;
    let nonces = [[1; 32], [127; 32], [128; 32], [255; 32], late];
    for a in nonces {
        for b in nonces {
            for da in [1, 128] {
                for db in [1, 128] {
                    let first = Nonce::new(a).unwrap();
                    let second = Nonce::new(b).unwrap();
                    let first_digest = Digest::new([da; 48]).unwrap();
                    let second_digest = Digest::new([db; 48]).unwrap();
                    let expected = derive_bootstrap_transcript_role(
                        &first,
                        &first_digest,
                        &second,
                        &second_digest,
                    ) == Ok(TranscriptRole::P0);
                    for (p0, p1) in [(0x8100u16, 0x8101u16), (0x8101, 0x8100)] {
                        let mut body = P::TUPLE.to_vec();
                        body.extend([1; 32]);
                        body.extend(p0.to_be_bytes());
                        body.extend(first.as_bytes());
                        body.extend(first_digest.as_bytes());
                        body.extend(p1.to_be_bytes());
                        body.extend(second.as_bytes());
                        body.extend(second_digest.as_bytes());
                        body.extend([3; 48]);
                        body.extend([4; 48]);
                        assert_eq!(
                            Core::decode(Kind::BootstrapInstance, &body, boundary).is_ok(),
                            expected
                        );
                        body[122..124].copy_from_slice(&p0.to_be_bytes());
                        assert!(Core::decode(Kind::BootstrapInstance, &body, boundary).is_err());
                    }
                }
            }
        }
    }
}
