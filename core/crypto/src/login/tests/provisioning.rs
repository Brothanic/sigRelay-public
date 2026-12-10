use super::*;
use crate::login::provisioning::{self, AcceptedBindingState, AcceptedDeviceBinding};
struct Accepted {
    body: Vec<u8>,
    newest: u64,
    association: Option<([u8; 32], [u8; 48])>,
}
impl AcceptedBindingState for Accepted {
    fn accepted_binding_core(&self) -> &[u8] {
        &self.body
    }
    fn device_binding(&self) -> Option<AcceptedDeviceBinding> {
        self.association.map(
            |(device_ref, binding_content_digest)| AcceptedDeviceBinding {
                device_ref,
                binding_content_digest,
                newest_certified_generation: self.newest,
            },
        )
    }
}
fn accepted(share: &[u8; 1216], auth: &[u8; 1988]) -> Accepted {
    let mut body = P::TUPLE.to_vec();
    body.extend([1; 32]);
    body.extend(1u64.to_be_bytes());
    body.extend([2; 48]);
    body.extend([3; 48]);
    body.extend([2; 32]);
    body.extend(1u64.to_be_bytes());
    body.extend(provisioning::key_commitment(0x8a00, &[2; 32], share, b()).unwrap());
    body.extend([4; 32]);
    body.extend(1u64.to_be_bytes());
    body.extend(provisioning::key_commitment(0x8a01, &[4; 32], auth, b()).unwrap());
    body.extend(1u16.to_be_bytes());
    body.extend(0u64.to_be_bytes());
    body.extend([5; 32]);
    body.extend([6; 48]);
    let digest =
        framing::digest(&Core::decode(Kind::ProvisioningIdentityBinding, &body, b()).unwrap())
            .unwrap();
    // Synthetic accepted I2 association: DeviceRef deliberately differs from the
    // ProvisioningIdentityId in body[8..40]. No enrollment claim is made.
    Accepted {
        body,
        newest: 1,
        association: Some(([9; 32], digest)),
    }
}
#[test]
fn accepted_generation_one_login_and_exact_key_pins() {
    let (key, old_share, signer, old_auth) = fixtures();
    let state = accepted(&old_share.public_key, &old_auth.public_key);
    let (share, auth) =
        provisioning::pins(&state, &old_share.public_key, &old_auth.public_key, b()).unwrap();
    let mut challenge = Challenge::issue(&share, auth, Zeroizing::new([9; 32]), 100, b()).unwrap();
    let (_, auth) =
        provisioning::pins(&state, &old_share.public_key, &old_auth.public_key, b()).unwrap();
    let proof = open_challenge(challenge.bytes(), &share, &key, 101, b())
        .unwrap()
        .proof(&signer, &auth, &[9; 32], 101, b())
        .unwrap();
    assert!(challenge.verify(&proof, &[9; 32], 102, b()).is_ok());
    let mut changed = old_share.public_key;
    changed[0] ^= 1;
    assert!(provisioning::pins(&state, &changed, &old_auth.public_key, b()).is_err());
    let mut changed = old_auth.public_key;
    changed[0] ^= 1;
    assert!(provisioning::pins(&state, &old_share.public_key, &changed, b()).is_err());
    for newest in [0, 2, 3] {
        let state = Accepted {
            body: state.body.clone(),
            newest,
            association: state.association,
        };
        assert!(
            provisioning::pins(&state, &old_share.public_key, &old_auth.public_key, b()).is_err()
        );
    }
}
#[test]
fn fabricated_or_mutated_generation_one_pins_remain_closed() {
    let (_, mut share, _, auth) = fixtures();
    share.generation = 1;
    assert!(context(
        &LoginHeader {
            device: share.device,
            challenge: [3; 32],
            share_key_id: share.key_id,
            generation: 1,
            expires_at: 100
        },
        &share,
        b()
    )
    .is_err());
    let state = accepted(&share.public_key, &auth.public_key);
    let (mut pin, _) =
        provisioning::pins(&state, &share.public_key, &auth.public_key, b()).unwrap();
    let h = LoginHeader {
        device: pin.device,
        challenge: [3; 32],
        share_key_id: pin.key_id,
        generation: 1,
        expires_at: 100,
    };
    assert!(context(&h, &pin, b()).is_ok());
    pin.binding_digest[0] ^= 1;
    assert!(context(&h, &pin, b()).is_err());
    pin.binding_digest[0] ^= 1;
    pin.public_key[0] ^= 1;
    assert!(context(&h, &pin, b()).is_err());
}

#[test]
fn binding_digest_matches_independent_python_sha384() {
    use sigrelay_wire::codec::DigestFrame;
    for row in include_str!("../../../../../test-vectors/codecs/binding-digests.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        if fields[1] != P::NAME {
            continue;
        }
        let object_row = include_str!("../../../../../test-vectors/codecs/objects.tsv")
            .lines()
            .find(|r| r.starts_with(&format!("{}\t{}\t", fields[0], P::NAME)))
            .unwrap();
        let hex = |s: &str| -> Vec<u8> {
            s.as_bytes()
                .chunks_exact(2)
                .map(|v| u8::from_str_radix(core::str::from_utf8(v).unwrap(), 16).unwrap())
                .collect()
        };
        let bytes = hex(object_row.split('\t').nth(3).unwrap());
        let frame = DigestFrame::decode(&bytes, b()).unwrap();
        assert!(framing::digest(frame.core()).unwrap().as_slice() == hex(fields[2]));
    }
}

#[test]
fn missing_or_mismatched_device_association_fails_closed() {
    let (_, share, _, auth) = fixtures();
    let mut state = accepted(&share.public_key, &auth.public_key);
    let (pin, auth_pin) =
        provisioning::pins(&state, &share.public_key, &auth.public_key, b()).unwrap();
    assert!(pin.device == [9; 32] && auth_pin.device == [9; 32]);
    let association = state.association;
    state.association = None;
    assert!(provisioning::pins(&state, &share.public_key, &auth.public_key, b()).is_err());
    state.association = association;
    state.body[8] ^= 1; // Still structurally valid; exact binding association differs.
    assert!(provisioning::pins(&state, &share.public_key, &auth.public_key, b()).is_err());
    state.body[8] ^= 1;
    if let Some((_, digest)) = state.association {
        state.association = Some(([0; 32], digest));
    }
    assert!(provisioning::pins(&state, &share.public_key, &auth.public_key, b()).is_err());
}

fn first_certificate(signer: &LoginSigner, previous: &AuthPin) -> Vec<u8> {
    let (_, share, next, auth) = fixtures();
    let mut core = P::TUPLE.to_vec();
    core.extend(previous.device);
    core.extend(1u64.to_be_bytes());
    core.extend(2u64.to_be_bytes());
    core.extend(2u64.to_be_bytes());
    core.extend(share.key_id);
    core.extend(share.public_key);
    core.extend(auth.keyset_id);
    core.extend(next.public_key());
    core.extend(100u64.to_be_bytes());
    core.extend(1u16.to_be_bytes());
    rotation::signing::certificate(&core, signer, &next, previous, b())
        .unwrap()
        .to_vec()
}
#[test]
fn first_certificate_requires_accepted_auth_commitment() {
    let (_, share, signer, auth) = fixtures();
    let state = accepted(&share.public_key, &auth.public_key);
    let (_, mut pin) =
        provisioning::pins(&state, &share.public_key, &auth.public_key, b()).unwrap();
    let cert = first_certificate(&signer, &pin);
    assert!(rotation::verify(&cert, &pin, 1, b()).is_ok());
    // A well-formed attacker key signs a valid two-proof certificate. Only its
    // mismatch with the accepted auth commitment should prevent verification.
    let rogue = LoginSigner::from_seed(Zeroizing::new([19; 64])).unwrap();
    pin.public_key = rogue.public_key();
    let cert = first_certificate(&rogue, &pin);
    assert!(rotation::verify(&cert, &pin, 1, b()).is_err());
    pin.public_key = auth.public_key;
    pin.keyset_id[0] ^= 1;
    let cert = first_certificate(&signer, &pin);
    assert!(rotation::verify(&cert, &pin, 1, b()).is_err());
    let mut unbound = AuthPin::certified(pin.device, auth.keyset_id, 2, auth.public_key).unwrap();
    unbound.generation = 1;
    let cert = first_certificate(&signer, &unbound);
    assert!(rotation::verify(&cert, &unbound, 1, b()).is_err());
    assert!(AuthPin::certified(pin.device, auth.keyset_id, 1, auth.public_key).is_err());
}
#[test]
fn generation_one_login_rejects_mismatched_auth_commitment() {
    let (_, share, _, auth) = fixtures();
    let state = accepted(&share.public_key, &auth.public_key);
    let rogue = LoginSigner::from_seed(Zeroizing::new([19; 64])).unwrap();
    for mutation in 0..4 {
        let (share, mut pin) =
            provisioning::pins(&state, &share.public_key, &auth.public_key, b()).unwrap();
        match mutation {
            0 => pin.public_key = rogue.public_key(),
            1 => pin.keyset_id[0] ^= 1,
            2 => pin.device[0] ^= 1,
            _ => pin.initial_authority = None,
        }
        assert!(Challenge::issue(&share, pin, Zeroizing::new([9; 32]), 100, b()).is_err());
    }
}

#[test]
fn client_generation_one_proof_requires_accepted_auth_authority() {
    // V2-WIRE-026: isolate the client guard; the relay sees the valid pin first.
    let (key, share, signer, auth) = fixtures();
    let state = accepted(&share.public_key, &auth.public_key);
    let (share, pin) =
        provisioning::pins(&state, &share.public_key, &auth.public_key, b()).unwrap();
    let challenge = Challenge::issue(&share, pin, Zeroizing::new([9; 32]), 100, b()).unwrap();
    let (_, mut pin) =
        provisioning::pins(&state, &share.public_key, &auth.public_key, b()).unwrap();
    pin.initial_authority = None;
    assert!(open_challenge(challenge.bytes(), &share, &key, 101, b())
        .unwrap()
        .proof(&signer, &pin, &[9; 32], 101, b())
        .is_err());
}
