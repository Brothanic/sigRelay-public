#[cfg(feature = "client")]
use crate::{
    hybrid_signature::{HybridSignatureSet, ML_DSA_65_SIGNATURE_COMPONENT_LEN},
    hybrid_signing_public_key::HybridSigningPublicKey,
    private_os_random::{
        ml_dsa_signing_randomness, MlDsaSigningRandomness, OneShotRandomizer, Unavailable,
    },
};
#[cfg(feature = "client")]
use ed25519_dalek::{Signer as _, SigningKey as Ed25519SigningKey};
use hpke::{aead::ChaCha20Poly1305, kdf::HkdfSha256, kem::XWing, Deserializable, Serializable};
#[cfg(feature = "client")]
use ml_dsa::{MlDsa65, Seed as MlDsaSeed, SigningKey as MlDsaSigningKey};
use x25519_dalek::x25519;
#[cfg(feature = "client")]
use zeroize::Zeroizing;
const XWING_PUBLIC_KEY_LEN: usize = 1_216;
#[cfg(any(feature = "client", feature = "relay-login"))]
const XWING_ENCAPSULATION_LEN: usize = 1_120;
const X25519_COMPONENT_LEN: usize = 32;
const XWING_PUBLIC_X25519_OFFSET: usize = 1_184;
#[cfg(any(feature = "client", feature = "relay-login"))]
const XWING_ENCAPSULATION_X25519_OFFSET: usize = 1_088;
type ExactKem = XWing;
type ExactKdf = HkdfSha256;
type ExactAead = ChaCha20Poly1305;
type ExactPublicKey = <ExactKem as hpke::Kem>::PublicKey;
#[cfg(any(feature = "client", feature = "relay-login"))]
type ExactEncapsulation = <ExactKem as hpke::Kem>::EncappedKey;

const _: () = assert!(<ExactKem as hpke::Kem>::KEM_ID == 0x647a);
const _: () = assert!(<ExactKdf as hpke::kdf::Kdf>::KDF_ID == 0x0001);
const _: () = assert!(<ExactAead as hpke::aead::Aead>::AEAD_ID == 0x0003);

pub struct Rejected;
#[allow(
    dead_code,
    reason = "Bundle 5 establishes capability before Bundle 6 consumes it"
)]
pub(crate) struct ValidatedXWingPublicKey(ExactPublicKey);

#[allow(
    dead_code,
    reason = "Bundle 5 establishes capability before Bundle 6 consumes it"
)]
#[cfg(any(feature = "client", feature = "relay-login"))]
pub(crate) struct ValidatedXWingEncapsulation(ExactEncapsulation);

#[cfg(feature = "client")]
pub(super) struct HybridSigningPrivateKey {
    ed25519: Ed25519SigningKey,
    ml_dsa_65: MlDsaSigningKey<MlDsa65>,
    public_key: HybridSigningPublicKey,
}
#[cfg(feature = "client")]
impl HybridSigningPrivateKey {
    pub(crate) fn public_key(&self) -> HybridSigningPublicKey {
        self.public_key
    }
    pub(crate) fn sign_tbs(&self, tbs: &[u8; 152]) -> Result<HybridSignatureSet, Unavailable> {
        self.sign_tbs_with_randomness(tbs, ml_dsa_signing_randomness())
    }
    fn sign_tbs_with_randomness(
        &self,
        tbs: &[u8; 152],
        randomness: Result<MlDsaSigningRandomness, Unavailable>,
    ) -> Result<HybridSignatureSet, Unavailable> {
        let mut randomizer = randomness?.into_one_shot_randomizer();
        self.sign_tbs_with_randomizer(tbs, &mut randomizer)
    }
    fn sign_tbs_with_randomizer(
        &self,
        tbs: &[u8; 152],
        randomizer: &mut OneShotRandomizer,
    ) -> Result<HybridSignatureSet, Unavailable> {
        let ml_dsa_65_signature = self
            .ml_dsa_65
            .expanded_key()
            .sign_randomized(tbs, b"", randomizer)
            .map_err(|_| Unavailable)?;
        let ed25519_signature = self.ed25519.try_sign(tbs).map_err(|_| Unavailable)?;

        let encoded_ml_dsa_65 = ml_dsa_65_signature.encode();
        let mut ml_dsa_65 = [0; ML_DSA_65_SIGNATURE_COMPONENT_LEN];
        ml_dsa_65.copy_from_slice(encoded_ml_dsa_65.as_slice());
        Ok(HybridSignatureSet::from_provider_components(
            ed25519_signature.to_bytes(),
            ml_dsa_65,
        ))
    }
}

#[cfg(feature = "client")]
pub(super) fn derive_hybrid_signing_keypair_from_seeds(
    ed25519_seed: &[u8; 32],
    ml_dsa_65_seed: &[u8; 32],
) -> Result<HybridSigningPrivateKey, Rejected> {
    let ed25519 = Ed25519SigningKey::from_bytes(ed25519_seed);
    let mut provider_ml_dsa_65_seed = Zeroizing::new(MlDsaSeed::default());
    provider_ml_dsa_65_seed.copy_from_slice(ml_dsa_65_seed);
    let ml_dsa_65 = MlDsaSigningKey::<MlDsa65>::from_seed(&provider_ml_dsa_65_seed);

    let ed25519_public = ed25519.verifying_key().to_bytes();
    let encoded_ml_dsa_65_public = ml_dsa_65.as_ref().encode();
    let mut ml_dsa_65_public = [0; 1_952];
    ml_dsa_65_public.copy_from_slice(encoded_ml_dsa_65_public.as_slice());
    let public_key =
        HybridSigningPublicKey::from_provider_components(ed25519_public, ml_dsa_65_public)
            .map_err(|_| Rejected)?;

    Ok(HybridSigningPrivateKey {
        ed25519,
        ml_dsa_65,
        public_key,
    })
}

/// Validate a client receive key with the same canonical/component checks as HPKE.
/// This checks public material only; it does not authenticate its owner or key id.
pub fn check_xwing_public_key(bytes: &[u8]) -> Result<(), Rejected> {
    validate_xwing_public_key(bytes).map(|_| ())
}

pub(crate) fn validate_xwing_public_key(bytes: &[u8]) -> Result<ValidatedXWingPublicKey, Rejected> {
    if bytes.len() != XWING_PUBLIC_KEY_LEN {
        return Err(Rejected);
    }
    validate_x25519_component(bytes.get(XWING_PUBLIC_X25519_OFFSET..).ok_or(Rejected)?)?;
    let parsed = ExactPublicKey::from_bytes(bytes).map_err(|_| Rejected)?;
    if parsed.to_bytes().as_slice() != bytes {
        return Err(Rejected);
    }
    Ok(ValidatedXWingPublicKey(parsed))
}

#[cfg(any(feature = "client", feature = "relay-login"))]
pub(crate) fn validate_xwing_encapsulation(
    bytes: &[u8],
) -> Result<ValidatedXWingEncapsulation, Rejected> {
    if bytes.len() != XWING_ENCAPSULATION_LEN {
        return Err(Rejected);
    }
    validate_x25519_component(
        bytes
            .get(XWING_ENCAPSULATION_X25519_OFFSET..)
            .ok_or(Rejected)?,
    )?;
    let parsed = ExactEncapsulation::from_bytes(bytes).map_err(|_| Rejected)?;
    if parsed.to_bytes().as_slice() != bytes {
        return Err(Rejected);
    }
    Ok(ValidatedXWingEncapsulation(parsed))
}

fn validate_x25519_component(bytes: &[u8]) -> Result<(), Rejected> {
    let coordinate: [u8; X25519_COMPONENT_LEN] = bytes.try_into().map_err(|_| Rejected)?;
    if !is_canonical_x25519_u(&coordinate) {
        return Err(Rejected);
    }

    let mut fixed_validation_scalar = [0; X25519_COMPONENT_LEN];
    fixed_validation_scalar[0] = 9;
    if x25519(fixed_validation_scalar, coordinate)
        .iter()
        .all(|byte| *byte == 0)
    {
        return Err(Rejected);
    }
    Ok(())
}

fn is_canonical_x25519_u(bytes: &[u8; X25519_COMPONENT_LEN]) -> bool {
    if bytes.last().is_none_or(|last| last & 0x80 != 0) {
        return false;
    }
    let mut modulus = [0xff; X25519_COMPONENT_LEN];
    if let Some(first) = modulus.first_mut() {
        *first = 0xed;
    }
    if let Some(last) = modulus.last_mut() {
        *last = 0x7f;
    }
    for (byte, limit) in bytes.iter().zip(modulus.iter()).rev() {
        if byte < limit {
            return true;
        }
        if byte > limit {
            return false;
        }
    }
    false
}

#[cfg(all(test, feature = "client"))]
pub(crate) mod tests;
