//! Verification of an A.12 certificate against verified local authority.
//! Generation-1 predecessors require A.12a accepted provisioning pins; the
//! release-excluded PROTO fixture uses an explicitly synthetic predecessor.
use super::*;
use crate::hybrid_signing_public_key::HybridSigningPublicKey;
use sigrelay_wire::{codec::Object, contexts::rotation_tbs, HybridSignatureSet};
struct View<'a> {
    device: [u8; 32],
    old: u64,
    new: u64,
    share_id: [u8; 32],
    share_public: [u8; 1216],
    auth_id: [u8; 32],
    auth_public: [u8; 1988],
    core: &'a [u8],
}
fn view(body: &[u8]) -> Result<View<'_>, Rejected> {
    let checkpoint = u16::from_be_bytes(
        body.get(3340..3342)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
    );
    let size = if checkpoint == 1 { 3342 } else { 3390 };
    Ok(View {
        device: body
            .get(8..40)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
        old: u64::from_be_bytes(
            body.get(40..48)
                .ok_or(Rejected)?
                .try_into()
                .map_err(|_| Rejected)?,
        ),
        new: u64::from_be_bytes(
            body.get(48..56)
                .ok_or(Rejected)?
                .try_into()
                .map_err(|_| Rejected)?,
        ),
        share_id: body
            .get(64..96)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
        share_public: body
            .get(96..1312)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
        auth_id: body
            .get(1312..1344)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
        auth_public: body
            .get(1344..3332)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
        core: body.get(..size).ok_or(Rejected)?,
    })
}
/// Previous authority is supplied from verified local state, never from cert.
pub fn verify(
    cert: &[u8],
    previous: &AuthPin,
    previous_binding_revision: u64,
    b: Boundary<'_>,
) -> Result<(SharePin, AuthPin), Rejected> {
    if !provisioning::matches_auth(previous, b)? {
        return Err(Rejected);
    }
    let object = Object::decode(cert, b).map_err(|_| Rejected)?;
    if object.core().kind() != Kind::DeviceRotationCert {
        return Err(Rejected);
    }
    let v = view(object.core().body())?;
    let revision = u64::from_be_bytes(
        v.core
            .get(56..64)
            .ok_or(Rejected)?
            .try_into()
            .map_err(|_| Rejected)?,
    );
    if previous_binding_revision == 0
        || previous_binding_revision.checked_add(1) != Some(revision)
        || v.device != previous.device
        || v.old != previous.generation
    {
        return Err(Rejected);
    }
    let end = cert.len().checked_sub(48).ok_or(Rejected)?;
    if !framing::equal(
        &framing::raw_digest(cert.get(..end).ok_or(Rejected)?),
        cert.get(end..).ok_or(Rejected)?,
    ) {
        return Err(Rejected);
    }
    let core = Core::decode(Kind::DeviceRotationCore, v.core, b).map_err(|_| Rejected)?;
    let digest = framing::digest(&core)?;
    let signatures = object.core().body().get(v.core.len()..).ok_or(Rejected)?;
    let old = HybridSignatureSet::parse_exact(signatures.get(..3377).ok_or(Rejected)?)
        .map_err(|_| Rejected)?;
    let new = HybridSignatureSet::parse_exact(signatures.get(3377..6754).ok_or(Rejected)?)
        .map_err(|_| Rejected)?;
    let old_tbs =
        rotation_tbs(&v.device, &previous.keyset_id, v.old, &digest).map_err(|_| Rejected)?;
    let new_tbs = rotation_tbs(&v.device, &v.auth_id, v.new, &digest).map_err(|_| Rejected)?;
    HybridSigningPublicKey::parse_exact(&previous.public_key)
        .map_err(|_| Rejected)?
        .verify_signature_tbs(&old_tbs, &old)
        .map_err(|_| Rejected)?;
    HybridSigningPublicKey::parse_exact(&v.auth_public)
        .map_err(|_| Rejected)?
        .verify_signature_tbs(&new_tbs, &new)
        .map_err(|_| Rejected)?;
    crate::bundle5_provider::validate_xwing_public_key(&v.share_public).map_err(|_| Rejected)?;
    Ok((
        SharePin {
            device: v.device,
            key_id: v.share_id,
            generation: v.new,
            public_key: v.share_public,
            binding_digest: digest,
            #[cfg(any(feature = "client", feature = "relay-login"))]
            initial_authority: None,
        },
        AuthPin {
            device: v.device,
            keyset_id: v.auth_id,
            generation: v.new,
            public_key: v.auth_public,
            initial_authority: None,
        },
    ))
}
#[cfg(feature = "client")]
pub mod signing {
    use super::*;
    use crate::login::client::LoginSigner;
    /// Sign only the closed A.12 two-proof layout; no raw TBS signer is exported.
    pub fn certificate(
        core: &[u8],
        old: &LoginSigner,
        new: &LoginSigner,
        previous: &AuthPin,
        b: Boundary<'_>,
    ) -> Result<zeroize::Zeroizing<Vec<u8>>, Rejected> {
        let c = Core::decode(Kind::DeviceRotationCore, core, b).map_err(|_| Rejected)?;
        let v = view(c.body())?;
        if old.public_key() != previous.public_key
            || new.public_key() != v.auth_public
            || v.device != previous.device
            || v.old != previous.generation
        {
            return Err(Rejected);
        }
        let digest = framing::digest(&c)?;
        let t0 =
            rotation_tbs(&v.device, &previous.keyset_id, v.old, &digest).map_err(|_| Rejected)?;
        let t1 = rotation_tbs(&v.device, &v.auth_id, v.new, &digest).map_err(|_| Rejected)?;
        let mut body = core.to_vec();
        body.extend(old.0.sign_tbs(&t0).map_err(|_| Rejected)?.encode());
        body.extend(new.0.sign_tbs(&t1).map_err(|_| Rejected)?.encode());
        body.extend([1; 48]);
        let mut cert = framing::object(Kind::DeviceRotationCert, &body, b)?;
        let end = cert.len().checked_sub(48).ok_or(Rejected)?;
        let digest = framing::raw_digest(cert.get(..end).ok_or(Rejected)?);
        cert.get_mut(end..)
            .ok_or(Rejected)?
            .copy_from_slice(&digest);
        Ok(cert)
    }
}
