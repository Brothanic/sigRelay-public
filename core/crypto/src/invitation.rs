//! Client integrity checks for V2-RELAY-036. No serving or retention policy.
use crate::{boxes::Rejected, framing, hybrid_signing_public_key::HybridSigningPublicKey};
use sigrelay_wire::codec::{Boundary, Kind, Object};
/// Trusted locally imported invitation pointer. Fetch id selects the request;
/// the content digest, not relay-supplied identifiers, authenticates its result.
pub struct Pointer {
    pub environment: [u8; 32],
    pub fetch_id: [u8; 32],
    pub capability_digest: [u8; 48],
}
/// V2-RELAY-036: client-only grace; the relay still enforces exact expiry.
pub const CLIENT_CLOCK_TOLERANCE_MS: u64 = 600_000;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerifyError {
    Integrity,
    Expired,
}
impl From<Rejected> for VerifyError {
    fn from(_: Rejected) -> Self {
        Self::Integrity
    }
}
/// Only produced after digest, environment, target and expiry validation.
pub struct Verified<'a> {
    capability: Object<'a>,
    target: Object<'a>,
}
impl<'a> Verified<'a> {
    pub fn capability(&self) -> &Object<'a> {
        &self.capability
    }
    pub fn seal_target(&self) -> &Object<'a> {
        &self.target
    }
}
pub fn verify<'a>(
    capability: &'a [u8],
    target: &'a [u8],
    pointer: &Pointer,
    clock: u64,
    b: Boundary<'_>,
) -> Result<Verified<'a>, VerifyError> {
    let capability = Object::decode(capability, b).map_err(|_| Rejected)?;
    let target = Object::decode(target, b).map_err(|_| Rejected)?;
    if capability.core().kind() != Kind::InvitationCapability
        || target.core().kind() != Kind::RequestSealTarget
        || pointer.environment.as_slice() != b.environment_id
        || pointer.fetch_id.iter().all(|v| *v == 0)
        || !framing::equal(
            &framing::digest(capability.core())?,
            &pointer.capability_digest,
        )
    {
        return Err(VerifyError::Integrity);
    }
    let body = capability.core().body();
    let expires = u64::from_be_bytes(
        body.get(2148..2156)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
    );
    if body.get(..32) != Some(pointer.environment.as_slice())
        || !framing::equal(
            &framing::digest(target.core())?,
            body.get(64..112).ok_or(Rejected)?,
        )
    {
        return Err(VerifyError::Integrity);
    }
    HybridSigningPublicKey::parse_exact(body.get(152..2140).ok_or(Rejected)?)
        .map_err(|_| Rejected)?;
    let public = target.core().body().get(72..1288).ok_or(Rejected)?;
    crate::bundle5_provider::validate_xwing_public_key(public).map_err(|_| Rejected)?;
    // V2-RELAY-036: classify expiry only after all structure, integrity and key checks.
    // Saturation models a mathematical deadline beyond the representable clock.
    if clock > expires.saturating_add(CLIENT_CLOCK_TOLERANCE_MS) {
        return Err(VerifyError::Expired);
    }
    Ok(Verified { capability, target })
}
