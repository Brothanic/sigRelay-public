//! A.12a pin derivation from accepted local state, not an enrollment verifier.
//! The caller is the authority boundary, as for rotation::verify's predecessor.
//! No received record becomes accepted merely by decoding or hashing it.
use super::*;
use crate::hybrid_signing_public_key::HybridSigningPublicKey;
use sigrelay_wire::SelectedWireProfile as P;
/// Implement only on verified local state after possession verification, atomic
/// challenge consumption + DeviceSet activation, and immutable-id enforcement.
/// Never implement on an untrusted wire record. The newest generation must come
/// from certified local state, including every accepted rotation certificate.
pub struct AcceptedDeviceBinding {
    pub device_ref: [u8; 32],
    pub binding_content_digest: [u8; 48],
    pub newest_certified_generation: u64,
}
pub trait AcceptedBindingState {
    fn accepted_binding_core(&self) -> &[u8];
    /// I2 association to this exact accepted binding; absent means no authority.
    fn device_binding(&self) -> Option<AcceptedDeviceBinding>;
}
#[cfg(any(feature = "client", feature = "relay-login"))]
#[derive(Clone)]
pub(super) struct InitialAuthority {
    device: [u8; 32],
    key_id: [u8; 32],
    commitment: [u8; 48],
    digest: [u8; 48],
}
#[derive(Clone)]
pub(super) struct InitialAuthAuthority {
    device: [u8; 32],
    keyset_id: [u8; 32],
    commitment: [u8; 48],
}
/// W core 24 commits the tuple, branch, id, generation and complete public bytes.
pub fn key_commitment(
    material: u16,
    id: &[u8; 32],
    public: &[u8],
    b: Boundary<'_>,
) -> Result<[u8; 48], Rejected> {
    let mut body = P::TUPLE.to_vec();
    body.extend(material.to_be_bytes());
    body.extend(id);
    body.extend(1u64.to_be_bytes());
    body.extend(
        u32::try_from(public.len())
            .map_err(|_| Rejected)?
            .to_be_bytes(),
    );
    body.extend(public);
    framing::digest(&Core::decode(Kind::PublicKeyMaterial, &body, b).map_err(|_| Rejected)?)
}
fn field<const N: usize>(body: &[u8], start: usize) -> Result<[u8; N], Rejected> {
    body.get(start..start.checked_add(N).ok_or(Rejected)?)
        .ok_or(Rejected)?
        .try_into()
        .map_err(|_| Rejected)
}
/// Acceptance and newest-generation provenance come exclusively from `state`.
/// Re-run when certified local state changes; stale pins must be discarded.
pub fn pins(
    state: &impl AcceptedBindingState,
    share_public: &[u8; 1216],
    auth_public: &[u8; 1988],
    b: Boundary<'_>,
) -> Result<(SharePin, AuthPin), Rejected> {
    let record = state.device_binding().ok_or(Rejected)?;
    if record.newest_certified_generation != 1 || record.device_ref.iter().all(|v| *v == 0) {
        return Err(Rejected);
    }
    let body = state.accepted_binding_core();
    let core = Core::decode(Kind::ProvisioningIdentityBinding, body, b).map_err(|_| Rejected)?;
    // V2-REG-003: ProvisioningIdentityId is not a DeviceRef. I2 supplies
    // the accepted association, checked against the complete binding digest.
    let device = record.device_ref;
    let key_id = field(body, 144)?;
    let auth_id = field(body, 232)?;
    let commitment = key_commitment(0x8a00, &key_id, share_public, b)?;
    if !framing::equal(&commitment, &field::<48>(body, 184)?)
        || !framing::equal(
            &key_commitment(0x8a01, &auth_id, auth_public, b)?,
            &field::<48>(body, 272)?,
        )
    {
        return Err(Rejected);
    }
    crate::bundle5_provider::validate_xwing_public_key(share_public).map_err(|_| Rejected)?;
    HybridSigningPublicKey::parse_exact(auth_public).map_err(|_| Rejected)?;
    let digest = framing::digest(&core)?;
    if !framing::equal(&digest, &record.binding_content_digest) {
        return Err(Rejected);
    }
    Ok((
        SharePin {
            device,
            key_id,
            generation: 1,
            public_key: *share_public,
            binding_digest: digest,
            #[cfg(any(feature = "client", feature = "relay-login"))]
            initial_authority: Some(InitialAuthority {
                device,
                key_id,
                commitment,
                digest,
            }),
        },
        AuthPin {
            device,
            keyset_id: auth_id,
            generation: 1,
            public_key: *auth_public,
            initial_authority: Some(InitialAuthAuthority {
                device,
                keyset_id: auth_id,
                commitment: field(body, 272)?,
            }),
        },
    ))
}
#[cfg(any(feature = "client", feature = "relay-login"))]
pub(super) fn matches(pin: &SharePin, b: Boundary<'_>) -> Result<bool, Rejected> {
    let Some(a) = &pin.initial_authority else {
        return Ok(false);
    };
    Ok(pin.device == a.device
        && pin.key_id == a.key_id
        && pin.binding_digest == a.digest
        && framing::equal(
            &key_commitment(0x8a00, &pin.key_id, &pin.public_key, b)?,
            &a.commitment,
        ))
}

pub(super) fn matches_auth(pin: &AuthPin, b: Boundary<'_>) -> Result<bool, Rejected> {
    if pin.generation != 1 {
        return Ok(pin.generation >= 2);
    }
    let Some(a) = &pin.initial_authority else {
        return Ok(false);
    };
    Ok(pin.device == a.device
        && pin.keyset_id == a.keyset_id
        && framing::equal(
            &key_commitment(0x8a01, &pin.keyset_id, &pin.public_key, b)?,
            &a.commitment,
        ))
}
#[cfg(all(feature = "proto-fixtures", debug_assertions))]
impl AuthPin {
    /// Synthetic predecessor only; never accepted provisioning authority.
    pub fn proto_fixture_generation_one(
        device: [u8; 32],
        keyset_id: [u8; 32],
        public_key: [u8; 1988],
        b: Boundary<'_>,
    ) -> Result<Self, Rejected> {
        Ok(Self {
            device,
            keyset_id,
            generation: 1,
            public_key,
            initial_authority: Some(InitialAuthAuthority {
                device,
                keyset_id,
                commitment: key_commitment(0x8a01, &keyset_id, &public_key, b)?,
            }),
        })
    }
}

#[cfg(all(feature = "proto-fixtures", not(debug_assertions)))]
compile_error!("PROTO auth pin fixtures are release-excluded");
