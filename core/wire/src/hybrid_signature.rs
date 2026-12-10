use crate::Error;

pub const ED25519_SIGNATURE_COMPONENT_LEN: usize = 64;
pub const ML_DSA_65_SIGNATURE_COMPONENT_LEN: usize = 3_309;
pub const HYBRID_SIGNATURE_SET_LEN: usize =
    2 + ED25519_SIGNATURE_COMPONENT_LEN + 2 + ML_DSA_65_SIGNATURE_COMPONENT_LEN;

const ED25519_COMPONENT_TAG: [u8; 2] = 0x0001_u16.to_be_bytes();
const ML_DSA_65_COMPONENT_TAG: [u8; 2] = 0x0002_u16.to_be_bytes();
const ML_DSA_65_COMPONENT_TAG_OFFSET: usize = 2 + ED25519_SIGNATURE_COMPONENT_LEN;

/// Exact fixed-layout Ed25519 plus ML-DSA-65 signature-component bytes.
///
/// This type validates only the complete structural layout and preserves every
/// opaque payload octet. Parsing does not claim component canonicality,
/// signature validity, key authority, authentication, or wrapper validity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct HybridSignatureSet {
    bytes: [u8; HYBRID_SIGNATURE_SET_LEN],
}

impl HybridSignatureSet {
    pub const ENCODED_LEN: usize = HYBRID_SIGNATURE_SET_LEN;

    pub fn parse_exact(input: &[u8]) -> Result<Self, Error> {
        let bytes: [u8; Self::ENCODED_LEN] = input.try_into().map_err(|_| Error::WrongLength {
            expected: Self::ENCODED_LEN,
            actual: input.len(),
        })?;

        if bytes[..2] != ED25519_COMPONENT_TAG
            || bytes[ML_DSA_65_COMPONENT_TAG_OFFSET..ML_DSA_65_COMPONENT_TAG_OFFSET + 2]
                != ML_DSA_65_COMPONENT_TAG
        {
            return Err(Error::NonCanonicalEncoding);
        }

        Ok(Self { bytes })
    }

    pub const fn encode(self) -> [u8; Self::ENCODED_LEN] {
        self.bytes
    }

    pub fn from_provider_components(
        ed25519: [u8; ED25519_SIGNATURE_COMPONENT_LEN],
        ml_dsa_65: [u8; ML_DSA_65_SIGNATURE_COMPONENT_LEN],
    ) -> Self {
        let mut bytes = [0; Self::ENCODED_LEN];
        bytes[..2].copy_from_slice(&ED25519_COMPONENT_TAG);
        bytes[2..ML_DSA_65_COMPONENT_TAG_OFFSET].copy_from_slice(&ed25519);
        bytes[ML_DSA_65_COMPONENT_TAG_OFFSET..ML_DSA_65_COMPONENT_TAG_OFFSET + 2]
            .copy_from_slice(&ML_DSA_65_COMPONENT_TAG);
        bytes[ML_DSA_65_COMPONENT_TAG_OFFSET + 2..].copy_from_slice(&ml_dsa_65);
        Self { bytes }
    }
}
