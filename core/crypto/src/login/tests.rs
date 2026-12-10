#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic login fixtures"
)]
use super::*;
use crate::boxes::XWingSecret;
use client::{open_challenge, LoginSigner, OpenedLogin};
use relay::Challenge;
use sigrelay_wire::SelectedWireProfile as P;
use zeroize::Zeroizing;
fn b() -> Boundary<'static> {
    Boundary {
        environment_id: &P::ENVIRONMENT_ID,
        relay_namespace: P::RELAY_NAMESPACE,
        relationship_route: true,
        next_entry_is_envelope: true,
    }
}
fn fixtures() -> (XWingSecret, SharePin, LoginSigner, AuthPin) {
    let key = XWingSecret::from_seed(Zeroizing::new([7; 32]));
    let share = SharePin {
        device: [1; 32],
        key_id: [2; 32],
        generation: 2,
        public_key: key.public_key().unwrap(),
        binding_digest: [3; 48],
        initial_authority: None,
    };
    let signer = LoginSigner::from_seed(Zeroizing::new([8; 64])).unwrap();
    let auth = AuthPin {
        device: [1; 32],
        keyset_id: [4; 32],
        generation: 2,
        public_key: signer.public_key(),
        initial_authority: None,
    };
    (key, share, signer, auth)
}
#[test]
fn login_proof_body_keeps_its_initial_allocation() {
    let (key, share, signer, auth) = fixtures();
    let challenge =
        Challenge::issue(&share, auth.clone(), Zeroizing::new([9; 32]), 100, b()).unwrap();
    let opened = open_challenge(challenge.bytes(), &share, &key, 101, b()).unwrap();
    let mut body = OpenedLogin::proof_buffer();
    let allocation = (body.as_ptr(), body.capacity());
    opened
        .encode_proof_body(&signer, &auth, &[9; 32], b(), &mut body)
        .unwrap();
    assert_eq!(body.len(), 3609);
    assert!(allocation == (body.as_ptr(), body.capacity()));
}
#[test]
fn login_exact_length_single_use_and_connection_binding() {
    let (key, share, signer, auth) = fixtures();
    let mut challenge = Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).unwrap();
    let opened = open_challenge(challenge.bytes(), &share, &key, 101, b()).unwrap();
    let pin = AuthPin {
        device: [1; 32],
        keyset_id: [4; 32],
        generation: 2,
        public_key: signer.public_key(),
        initial_authority: None,
    };
    let proof = opened.proof(&signer, &pin, &[9; 32], 101, b()).unwrap();
    assert!(proof.len() == 3625);
    assert!(challenge.verify(&proof, &[9; 32], 102, b()).is_ok());
    assert!(challenge.verify(&proof, &[9; 32], 102, b()).is_err());
    let (_, _, _, auth) = fixtures();
    let mut other = Challenge::issue(&share, auth, Zeroizing::new([10; 32]), 100, b()).unwrap();
    assert!(other.verify(&proof, &[10; 32], 102, b()).is_err());
}
#[test]
fn both_signature_components_and_expected_context_are_mandatory() {
    for mutation in [186, 252, 104, 152, 120] {
        let (key, share, signer, auth) = fixtures();
        let mut challenge =
            Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).unwrap();
        let auth = AuthPin {
            device: [1; 32],
            keyset_id: [4; 32],
            generation: 2,
            public_key: signer.public_key(),
            initial_authority: None,
        };
        let mut proof = open_challenge(challenge.bytes(), &share, &key, 101, b())
            .unwrap()
            .proof(&signer, &auth, &[9; 32], 101, b())
            .unwrap();
        // Body offset; signature slots follow the 184-byte core. Recompute the
        // unkeyed final digest so these test the auth checks, not just that digest.
        proof[16 + mutation] ^= 1;
        let end = proof.len() - 48;
        let dg = framing::raw_digest(&proof[..end]);
        proof[end..].copy_from_slice(&dg);
        assert!(challenge.verify(&proof, &[9; 32], 102, b()).is_err());
    }
}
#[test]
fn budget_expired_malformed_and_wrong_share_binding_fail_closed() {
    let (key, mut share, signer, auth) = fixtures();
    let mut challenge = Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).unwrap();
    assert!(open_challenge(challenge.bytes(), &share, &key, 60101, b()).is_err());
    share.binding_digest = [11; 48];
    assert!(open_challenge(challenge.bytes(), &share, &key, 101, b()).is_err());
    share.binding_digest = [3; 48];
    let mut altered = challenge.bytes().to_vec();
    altered[168] ^= 1;
    assert!(open_challenge(&altered, &share, &key, 101, b()).is_err());
    let auth = AuthPin {
        device: [1; 32],
        keyset_id: [4; 32],
        generation: 2,
        public_key: signer.public_key(),
        initial_authority: None,
    };
    let proof = open_challenge(challenge.bytes(), &share, &key, 101, b())
        .unwrap()
        .proof(&signer, &auth, &[9; 32], 101, b())
        .unwrap();
    assert!(challenge.verify(&proof, &[9; 32], 60101, b()).is_err());
}
#[test]
fn wrong_connection_exporter_never_authenticates() {
    let (key, share, signer, auth) = fixtures();
    let mut challenge = Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).unwrap();
    let auth = AuthPin {
        device: [1; 32],
        keyset_id: [4; 32],
        generation: 2,
        public_key: signer.public_key(),
        initial_authority: None,
    };
    let proof = open_challenge(challenge.bytes(), &share, &key, 101, b())
        .unwrap()
        .proof(&signer, &auth, &[10; 32], 101, b())
        .unwrap();
    assert!(challenge.verify(&proof, &[9; 32], 102, b()).is_err());
}

#[test]
fn generation_one_login_requires_accepted_provisioning_authority() {
    let (_, mut share, _, auth) = fixtures();
    share.generation = 1;
    assert!(Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).is_err());
    let h = LoginHeader {
        device: share.device,
        challenge: [4; 32],
        share_key_id: share.key_id,
        generation: 1,
        expires_at: 100,
    };
    assert!(context(&h, &share, b()).is_err());
}

mod provisioning;

mod invitations;

mod a6;

// Client elapsed time never compares with the relay timestamp.
#[test]
fn budget_boundary_and_relay_issuance_estimate() {
    let (key, share, signer, auth) = fixtures();
    for relay_clock in [0, 100, 864_000_000, u64::MAX - CHALLENGE_LIFETIME_MS] {
        let mut challenge = Challenge::issue(
            &share,
            auth.clone(),
            Zeroizing::new([9; 32]),
            relay_clock,
            b(),
        )
        .unwrap();
        assert!(open_challenge(challenge.bytes(), &share, &key, 60_000, b()).is_err());
        let opened = open_challenge(challenge.bytes(), &share, &key, 59_999, b()).unwrap();
        assert!(opened.proof(&signer, &auth, &[9; 32], 60_000, b()).is_err());
        let proof = open_challenge(challenge.bytes(), &share, &key, 59_999, b())
            .unwrap()
            .proof(&signer, &auth, &[9; 32], 59_999, b())
            .unwrap();
        let object = sigrelay_wire::codec::Object::decode(&proof, b()).unwrap();
        assert!(object.core().body().get(112..120) == Some(relay_clock.to_be_bytes().as_slice()));
        assert!(challenge.verify(&proof, &[9; 32], relay_clock, b()).is_ok());
    }
}

#[test]
fn relay_preserves_deadline_single_use_and_tls_binding() {
    let (key, share, signer, auth) = fixtures();
    for (verify_clock, exporter, accepted) in [
        (75_000, [9; 32], true),
        (75_001, [9; 32], false),
        (15_000, [10; 32], false),
    ] {
        let mut challenge =
            Challenge::issue(&share, auth.clone(), Zeroizing::new([9; 32]), 15_000, b()).unwrap();
        let proof = open_challenge(challenge.bytes(), &share, &key, 0, b())
            .unwrap()
            .proof(&signer, &auth, &[9; 32], 0, b())
            .unwrap();
        assert!(
            challenge
                .verify(&proof, &exporter, verify_clock, b())
                .is_ok()
                == accepted
        );
        assert!(challenge.verify(&proof, &[9; 32], 15_000, b()).is_err());
    }
}

#[test]
fn impossible_issuance_and_relay_expiry_overflow_reject() {
    let (key, share, _, auth) = fixtures();
    assert!(Challenge::issue(
        &share,
        auth.clone(),
        Zeroizing::new([9; 32]),
        u64::MAX - CHALLENGE_LIFETIME_MS + 1,
        b()
    )
    .is_err());
    // Seal the impossible header correctly so HPKE cannot mask a missing
    // checked subtraction in the client's issuance estimate.
    let header = LoginHeader {
        device: share.device,
        challenge: [4; 32],
        share_key_id: share.key_id,
        generation: share.generation,
        expires_at: 59_999,
    };
    let (info, aad) = context(&header, &share, b()).unwrap();
    let mut plaintext = Zeroizing::new(P::TUPLE.to_vec());
    plaintext.extend(header.challenge);
    plaintext.extend([6; 32]);
    let plaintext = framing::object(Kind::LoginSharePlaintext, &plaintext, b()).unwrap();
    let (enc, ct) = crate::boxes::seal(&share.public_key, &info, &aad, &plaintext, None).unwrap();
    let mut body = header.challenge_fields(b()).unwrap().to_vec();
    body.extend(enc);
    body.extend(ct);
    let bytes = framing::object(Kind::LoginChallenge, &body, b()).unwrap();
    assert!(open_challenge(&bytes, &share, &key, 0, b()).is_err());
}

mod hpke_aad;
