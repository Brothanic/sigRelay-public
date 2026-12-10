//! Private atomic hybrid-signing public-key codec.
//!
//! This module deliberately exposes neither component separately. Parsing
//! establishes the exact tagged layout, strict Ed25519 acceptance, nonzero
//! ML-DSA-65 material, and an exact-width ML-DSA decode/re-encode round trip.
//! The ML-DSA codec accepts every exact-width bit pattern, so that round trip
//! does not establish mathematical public-key validity, authority, or proof of
//! possession. The atomic verifier below separately establishes only
//! cryptographic validity under an already selected keyset; authority and all
//! higher-layer claims remain outside this module.

use crate::{
    hybrid_signature::{
        HybridSignatureSet, ED25519_SIGNATURE_COMPONENT_LEN, ML_DSA_65_SIGNATURE_COMPONENT_LEN,
    },
    strict_ed25519::StrictEd25519PublicKey,
    Error,
};
use ml_dsa::{
    EncodedSignature, EncodedVerifyingKey, MlDsa65, Signature as MlDsaSignature,
    VerifyingKey as MlDsaVerifyingKey,
};

const ED25519_PUBLIC_KEY_COMPONENT_LEN: usize = 32;
const ML_DSA_65_PUBLIC_KEY_COMPONENT_LEN: usize = 1_952;
const HYBRID_SIGNING_PUBLIC_KEY_LEN: usize =
    2 + ED25519_PUBLIC_KEY_COMPONENT_LEN + 2 + ML_DSA_65_PUBLIC_KEY_COMPONENT_LEN;

const ED25519_COMPONENT_TAG: [u8; 2] = 0x0001_u16.to_be_bytes();
const ML_DSA_65_COMPONENT_TAG: [u8; 2] = 0x0002_u16.to_be_bytes();
const ED25519_COMPONENT_OFFSET: usize = 2;
const ML_DSA_65_COMPONENT_TAG_OFFSET: usize =
    ED25519_COMPONENT_OFFSET + ED25519_PUBLIC_KEY_COMPONENT_LEN;
const ML_DSA_65_COMPONENT_OFFSET: usize = ML_DSA_65_COMPONENT_TAG_OFFSET + 2;
const ED25519_SIGNATURE_COMPONENT_OFFSET: usize = 2;
const ML_DSA_65_SIGNATURE_COMPONENT_OFFSET: usize =
    ED25519_SIGNATURE_COMPONENT_OFFSET + ED25519_SIGNATURE_COMPONENT_LEN + 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HybridAuthenticationFailure {
    Rejected,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct HybridSigningPublicKey {
    bytes: [u8; HYBRID_SIGNING_PUBLIC_KEY_LEN],
}

impl HybridSigningPublicKey {
    pub(crate) const ENCODED_LEN: usize = HYBRID_SIGNING_PUBLIC_KEY_LEN;

    pub(crate) fn parse_exact(input: &[u8]) -> Result<Self, Error> {
        let bytes: [u8; Self::ENCODED_LEN] = input.try_into().map_err(|_| Error::WrongLength {
            expected: Self::ENCODED_LEN,
            actual: input.len(),
        })?;

        if bytes[..ED25519_COMPONENT_OFFSET] != ED25519_COMPONENT_TAG
            || bytes[ML_DSA_65_COMPONENT_TAG_OFFSET..ML_DSA_65_COMPONENT_OFFSET]
                != ML_DSA_65_COMPONENT_TAG
        {
            return Err(Error::NonCanonicalEncoding);
        }

        let ed25519_bytes: &[u8; ED25519_PUBLIC_KEY_COMPONENT_LEN] = bytes
            [ED25519_COMPONENT_OFFSET..ML_DSA_65_COMPONENT_TAG_OFFSET]
            .try_into()
            .map_err(|_| Error::NonCanonicalEncoding)?;
        StrictEd25519PublicKey::parse(ed25519_bytes).map_err(|_| Error::NonCanonicalEncoding)?;

        let ml_dsa_65_bytes = &bytes[ML_DSA_65_COMPONENT_OFFSET..];
        if ml_dsa_65_bytes.iter().all(|byte| *byte == 0) {
            return Err(Error::NonCanonicalEncoding);
        }
        let encoded_ml_dsa_65 = EncodedVerifyingKey::<MlDsa65>::try_from(ml_dsa_65_bytes)
            .map_err(|_| Error::NonCanonicalEncoding)?;
        let decoded_ml_dsa_65 = MlDsaVerifyingKey::<MlDsa65>::decode(&encoded_ml_dsa_65);
        if decoded_ml_dsa_65.encode().as_slice() != ml_dsa_65_bytes {
            return Err(Error::NonCanonicalEncoding);
        }

        Ok(Self { bytes })
    }

    #[cfg(feature = "client")]
    pub(crate) const fn encode(self) -> [u8; Self::ENCODED_LEN] {
        self.bytes
    }

    #[cfg(feature = "client")]
    pub(crate) fn from_provider_components(
        ed25519: [u8; ED25519_PUBLIC_KEY_COMPONENT_LEN],
        ml_dsa_65: [u8; ML_DSA_65_PUBLIC_KEY_COMPONENT_LEN],
    ) -> Result<Self, Error> {
        let mut bytes = [0; Self::ENCODED_LEN];
        bytes[..ED25519_COMPONENT_OFFSET].copy_from_slice(&ED25519_COMPONENT_TAG);
        bytes[ED25519_COMPONENT_OFFSET..ML_DSA_65_COMPONENT_TAG_OFFSET].copy_from_slice(&ed25519);
        bytes[ML_DSA_65_COMPONENT_TAG_OFFSET..ML_DSA_65_COMPONENT_OFFSET]
            .copy_from_slice(&ML_DSA_65_COMPONENT_TAG);
        bytes[ML_DSA_65_COMPONENT_OFFSET..].copy_from_slice(&ml_dsa_65);
        Self::parse_exact(&bytes)
    }

    /// Verifies one complete strict-hybrid signature set over one exact SRBE TBS.
    ///
    /// Success establishes only cryptographic validity under this already
    /// selected atomic keyset. It makes no authority, purpose, role, replay,
    /// wrapper, generation-currentness, or state-transition claim.
    pub(crate) fn verify_signature_tbs(
        &self,
        tbs: &[u8; 152],
        signatures: &HybridSignatureSet,
    ) -> Result<(), HybridAuthenticationFailure> {
        let signature_bytes = signatures.encode();
        let ed25519_public_key: &[u8; ED25519_PUBLIC_KEY_COMPONENT_LEN] = self.bytes
            [ED25519_COMPONENT_OFFSET..ML_DSA_65_COMPONENT_TAG_OFFSET]
            .try_into()
            .map_err(|_| HybridAuthenticationFailure::Rejected)?;
        let ed25519_signature: &[u8; ED25519_SIGNATURE_COMPONENT_LEN] = signature_bytes
            [ED25519_SIGNATURE_COMPONENT_OFFSET
                ..ED25519_SIGNATURE_COMPONENT_OFFSET + ED25519_SIGNATURE_COMPONENT_LEN]
            .try_into()
            .map_err(|_| HybridAuthenticationFailure::Rejected)?;
        let ml_dsa_65_public_key: &[u8; ML_DSA_65_PUBLIC_KEY_COMPONENT_LEN] = self.bytes
            [ML_DSA_65_COMPONENT_OFFSET..]
            .try_into()
            .map_err(|_| HybridAuthenticationFailure::Rejected)?;
        let ml_dsa_65_signature: &[u8; ML_DSA_65_SIGNATURE_COMPONENT_LEN] = signature_bytes
            [ML_DSA_65_SIGNATURE_COMPONENT_OFFSET..]
            .try_into()
            .map_err(|_| HybridAuthenticationFailure::Rejected)?;

        // Compute both independent component outcomes before exposing only the
        // aggregate strict-AND result. This deliberately makes no timing claim.
        let ed25519_accepted = StrictEd25519PublicKey::parse(ed25519_public_key)
            .and_then(|key| key.verify(tbs, ed25519_signature))
            .is_ok();
        let ml_dsa_65_accepted =
            verify_ml_dsa_65_empty_context(ml_dsa_65_public_key, tbs, ml_dsa_65_signature);

        if ed25519_accepted & ml_dsa_65_accepted {
            Ok(())
        } else {
            Err(HybridAuthenticationFailure::Rejected)
        }
    }
}

/// Pure FIPS 204 ML-DSA-65 verification with sigRelay's context fixed to empty.
///
/// This helper is intentionally module-private: callers cannot select context,
/// mode, digest handling, or a separately observable component result.
fn verify_ml_dsa_65_empty_context(
    public_key: &[u8; ML_DSA_65_PUBLIC_KEY_COMPONENT_LEN],
    message: &[u8],
    signature: &[u8; ML_DSA_65_SIGNATURE_COMPONENT_LEN],
) -> bool {
    let encoded_public_key = match EncodedVerifyingKey::<MlDsa65>::try_from(public_key.as_slice()) {
        Ok(encoded) => encoded,
        Err(_) => return false,
    };
    let verifying_key = MlDsaVerifyingKey::<MlDsa65>::decode(&encoded_public_key);

    let encoded_signature = match EncodedSignature::<MlDsa65>::try_from(signature.as_slice()) {
        Ok(encoded) => encoded,
        Err(_) => return false,
    };
    let decoded_signature = match MlDsaSignature::<MlDsa65>::decode(&encoded_signature) {
        Some(signature) => signature,
        None => return false,
    };
    if decoded_signature.encode().as_slice() != signature.as_slice() {
        return false;
    }

    verifying_key.verify_with_context(message, b"", &decoded_signature)
}

#[cfg(all(test, feature = "client"))]
#[path = "hybrid_signing_public_key_tests.rs"]
mod tests;
