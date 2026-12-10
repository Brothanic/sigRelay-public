use super::*;
use crate::invitations::{self, FetchError};
use sigrelay_crypto::invitation::Pointer;
use sigrelay_wire::{
    codec::{Core, Kind},
    SelectedWireProfile as P,
};
#[test]
fn capability_misses_are_generic_and_bound_to_the_outstanding_request() {
    let pointer = Pointer {
        environment: P::ENVIRONMENT_ID,
        fetch_id: [2; 32],
        capability_digest: [3; 48],
    };
    for (status, error) in [
        (0x9204u16, FetchError::Miss),
        (0x9203, FetchError::TryLater),
    ] {
        let mut body = P::TUPLE.to_vec();
        body.extend(P::ENVIRONMENT_ID);
        body.extend([1; 32]);
        body.extend(status.to_be_bytes());
        body.extend(0u16.to_be_bytes());
        let mut bytes = vec![0; body.len() + 16];
        Core::decode(Kind::RelayResponse, &body, boundary())
            .unwrap()
            .encode_into(&mut bytes)
            .unwrap();
        assert!(
            matches!(invitations::fetched(&bytes, &[1;32], &pointer, 100), Err(e) if e == error)
        );
        assert!(matches!(
            invitations::fetched(&bytes, &[2; 32], &pointer, 100),
            Err(FetchError::Integrity)
        ));
    }
    assert!(FetchError::Miss.message() == Some("Invitation not found. It may have expired. Ask the person who shared it to send you a new one."));
}

#[test]
fn every_unusable_link_has_one_neutral_state_and_only_expiry_has_a_hint() {
    use crate::host::{Event, Outcome};
    for error in [
        FetchError::Integrity,
        FetchError::Miss,
        FetchError::Expired,
        FetchError::Rejected,
    ] {
        assert!(error.message() == Some("Invitation not found. It may have expired. Ask the person who shared it to send you a new one."));
        assert!(error.clock_hint().is_some() == (error == FetchError::Expired));
        let event = Event::invitation_failure(error).encode().unwrap();
        assert!(
            u32::from_le_bytes(event[4..8].try_into().unwrap()) == Outcome::InvitationMiss as u32
        );
        assert!(
            u32::from_le_bytes(event[60..64].try_into().unwrap())
                == if error == FetchError::Expired { 4 } else { 0 }
        );
        assert!(event.len() == 64);
    }
    // A relay TRY_LATER is not an unusable link: its own outcome, no neutral text, no hint.
    assert!(FetchError::TryLater.message().is_none());
    assert!(FetchError::TryLater.clock_hint().is_none());
    let event = Event::invitation_failure(FetchError::TryLater)
        .encode()
        .unwrap();
    assert!(u32::from_le_bytes(event[4..8].try_into().unwrap()) == Outcome::TryLater as u32);
    assert!(u32::from_le_bytes(event[60..64].try_into().unwrap()) == 0);
}

fn hit() -> (Vec<u8>, Pointer) {
    use sigrelay_crypto::{login::client::LoginSigner, XWingSecret};
    let key = XWingSecret::from_seed(Zeroizing::new([7; 32]));
    let signer = LoginSigner::from_seed(Zeroizing::new([8; 64])).unwrap();
    let mut target = vec![1; 32];
    target.extend([2; 32]);
    target.extend(1u64.to_be_bytes());
    target.extend(key.public_key().unwrap());
    target.extend([3; 32]);
    let target_digest =
        digest(&Core::decode(Kind::RequestSealTarget, &target, boundary()).unwrap()).unwrap();
    let mut cap = P::ENVIRONMENT_ID.to_vec();
    cap.extend([4; 32]);
    cap.extend(target_digest);
    cap.extend([5; 32]);
    cap.extend(1u64.to_be_bytes());
    cap.extend(signer.public_key());
    cap.extend(100u64.to_be_bytes());
    cap.extend(200u64.to_be_bytes());
    cap.extend(0x8600u16.to_be_bytes());
    cap.extend([6; 32]);
    let digest =
        digest(&Core::decode(Kind::InvitationCapability, &cap, boundary()).unwrap()).unwrap();
    let cap = object(Kind::InvitationCapability, &cap, boundary()).unwrap();
    let target = object(Kind::RequestSealTarget, &target, boundary()).unwrap();
    let mut body = P::TUPLE.to_vec();
    body.extend(P::ENVIRONMENT_ID);
    body.extend([1; 32]);
    body.extend(0x9200u16.to_be_bytes());
    body.extend(2u16.to_be_bytes());
    for entry in [&cap, &target] {
        body.extend(u32::try_from(entry.len()).unwrap().to_be_bytes());
        body.extend(entry.iter());
    }
    let response = object(Kind::RelayResponse, &body, boundary())
        .unwrap()
        .to_vec();
    (
        response,
        Pointer {
            environment: P::ENVIRONMENT_ID,
            fetch_id: [7; 32],
            capability_digest: digest,
        },
    )
}
#[test]
fn fetched_boundary_and_tampered_expired_hit_mapping() {
    let (bytes, mut pointer) = hit();
    assert!(invitations::fetched(&bytes, &[1; 32], &pointer, 600_200).is_ok());
    assert!(matches!(
        invitations::fetched(&bytes, &[1; 32], &pointer, 600_201),
        Err(FetchError::Expired)
    ));
    pointer.capability_digest[0] ^= 1;
    assert!(matches!(
        invitations::fetched(&bytes, &[1; 32], &pointer, 600_201),
        Err(FetchError::Integrity)
    ));
    assert!(matches!(
        invitations::fetched(&[], &[1; 32], &pointer, 600_201),
        Err(FetchError::Integrity)
    ));
}

fn digest(core: &Core<'_>) -> Result<[u8; 48], sigrelay_wire::Error> {
    use sha2::{Digest as _, Sha384};
    let mut bytes = vec![0; core.body().len() + 28];
    core.encode_digest_into(&mut bytes)?;
    Ok(Sha384::digest(&bytes).into())
}
fn object(
    kind: Kind,
    body: &[u8],
    b: sigrelay_wire::codec::Boundary<'_>,
) -> Result<Vec<u8>, sigrelay_wire::Error> {
    let core = Core::decode(kind, body, b)?;
    let mut bytes = vec![0; body.len() + 16];
    core.encode_into(&mut bytes)?;
    Ok(bytes)
}
