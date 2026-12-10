use super::*;
use crate::invitation::{self, Pointer};
use sigrelay_wire::codec::Object;
fn objects() -> (Vec<u8>, Vec<u8>, Pointer) {
    let (_, share, _, auth) = fixtures();
    let mut target = vec![1; 32];
    target.extend([2; 32]);
    target.extend(1u64.to_be_bytes());
    target.extend(share.public_key);
    target.extend([3; 32]);
    let target_digest =
        framing::digest(&Core::decode(Kind::RequestSealTarget, &target, b()).unwrap()).unwrap();
    let mut cap = P::ENVIRONMENT_ID.to_vec();
    cap.extend([4; 32]);
    cap.extend(target_digest);
    cap.extend([5; 32]);
    cap.extend(1u64.to_be_bytes());
    cap.extend(auth.public_key);
    cap.extend(100u64.to_be_bytes());
    cap.extend(200u64.to_be_bytes());
    cap.extend(0x8600u16.to_be_bytes());
    cap.extend([6; 32]);
    let digest =
        framing::digest(&Core::decode(Kind::InvitationCapability, &cap, b()).unwrap()).unwrap();
    (
        framing::object(Kind::InvitationCapability, &cap, b())
            .unwrap()
            .to_vec(),
        framing::object(Kind::RequestSealTarget, &target, b())
            .unwrap()
            .to_vec(),
        Pointer {
            environment: P::ENVIRONMENT_ID,
            fetch_id: [7; 32],
            capability_digest: digest,
        },
    )
}
#[test]
fn pointer_target_environment_and_expiry_are_checked() {
    let (mut cap, mut target, mut pointer) = objects();
    for now in [100, 199, 200, 201, 600_199, 600_200] {
        assert!(invitation::verify(&cap, &target, &pointer, now, b()).is_ok());
    }
    assert!(matches!(
        invitation::verify(&cap, &target, &pointer, 600_201, b()),
        Err(invitation::VerifyError::Expired)
    ));
    pointer.capability_digest[0] ^= 1;
    assert!(invitation::verify(&cap, &target, &pointer, 101, b()).is_err());
    pointer.capability_digest[0] ^= 1;
    pointer.environment[0] ^= 1;
    assert!(invitation::verify(&cap, &target, &pointer, 101, b()).is_err());
    pointer.environment[0] ^= 1;
    target[16] ^= 1;
    assert!(invitation::verify(&cap, &target, &pointer, 101, b()).is_err());
    target[16] ^= 1;
    cap[16] ^= 1;
    assert!(invitation::verify(&cap, &target, &pointer, 101, b()).is_err());
}
#[test]
fn digest_correct_capability_with_substituted_target_is_rejected() {
    let (mut cap, target, mut pointer) = objects();
    cap[16 + 64] ^= 1;
    pointer.capability_digest = framing::digest(Object::decode(&cap, b()).unwrap().core()).unwrap();
    assert!(invitation::verify(&cap, &target, &pointer, 101, b()).is_err());
}

// V2-RELAY-036: expiry must not mask any integrity/structure/key failure.
#[test]
fn expired_invalid_objects_never_receive_the_clock_hint_classification() {
    for offset in [16, 16 + 64, 16 + 152, 16 + 2148] {
        let (mut cap, target, pointer) = objects();
        cap[offset] ^= 1;
        assert!(matches!(
            invitation::verify(&cap, &target, &pointer, 600_201, b()),
            Err(invitation::VerifyError::Integrity)
        ));
    }
    // Re-pin malformed keys and target so digest mismatch cannot hide a key check.
    for signing_key in [true, false] {
        let (mut cap, mut target, mut pointer) = objects();
        if signing_key {
            cap[16 + 154..16 + 186].fill(0);
            cap[16 + 188..16 + 2140].fill(0);
        } else {
            target[16 + 72..16 + 1288].fill(0xff);
            let digest = framing::digest(Object::decode(&target, b()).unwrap().core()).unwrap();
            cap[16 + 64..16 + 112].copy_from_slice(&digest);
        }
        pointer.capability_digest =
            framing::digest(Object::decode(&cap, b()).unwrap().core()).unwrap();
        assert!(matches!(
            invitation::verify(&cap, &target, &pointer, 600_201, b()),
            Err(invitation::VerifyError::Integrity)
        ));
    }
}
#[test]
fn client_tolerance_does_not_overflow_the_clock() {
    let (mut cap, target, mut pointer) = objects();
    cap[16 + 2140..16 + 2148].copy_from_slice(&(u64::MAX - 100).to_be_bytes());
    cap[16 + 2148..16 + 2156].copy_from_slice(&u64::MAX.to_be_bytes());
    pointer.capability_digest = framing::digest(Object::decode(&cap, b()).unwrap().core()).unwrap();
    assert!(invitation::verify(&cap, &target, &pointer, u64::MAX, b()).is_ok());
}
