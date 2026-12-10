#![forbid(unsafe_code)]
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
mod canonical;
pub mod codec;
mod error;
pub mod hybrid_signature;
#[cfg(kani)]
mod kani_proofs;
pub mod kdf_info;
mod profile;
mod registry;
pub use canonical::{Digest, Generation, Id, Nonce, TimestampMs, XWingPublicKeyBytes};
pub use error::Error;
pub use hybrid_signature::{
    HybridSignatureSet, ED25519_SIGNATURE_COMPONENT_LEN, HYBRID_SIGNATURE_SET_LEN,
    ML_DSA_65_SIGNATURE_COMPONENT_LEN,
};
pub use profile::{ProfileError, SelectedWireProfile};
pub use registry::TranscriptRole;
/// Namespaces of the nonces and prelude digests compared by protocol bootstrap role derivation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RoleNonce {}
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum BootstrapPreludeDigest {}
/// Public historical primitive fixtures used by provider conformance tests only.
#[cfg(any(test, feature = "test-fixtures"))]
pub mod test_fixtures;

pub mod contexts;
