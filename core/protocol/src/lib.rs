#![forbid(unsafe_code)]
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
use sigrelay_wire::{BootstrapPreludeDigest, Digest, Error, Nonce, RoleNonce, TranscriptRole};
/// Derive the first endpoint's role from completed, bound preludes (V2-CRATE-001).
pub fn derive_bootstrap_transcript_role(
    first_nonce: &Nonce<RoleNonce>,
    first_digest: &Digest<BootstrapPreludeDigest>,
    second_nonce: &Nonce<RoleNonce>,
    second_digest: &Digest<BootstrapPreludeDigest>,
) -> Result<TranscriptRole, Error> {
    if first_nonce == second_nonce || first_digest == second_digest {
        return Err(Error::NonCanonicalEncoding);
    }
    let first = first_nonce.as_bytes().iter().chain(first_digest.as_bytes());
    let second = second_nonce
        .as_bytes()
        .iter()
        .chain(second_digest.as_bytes());
    match first.cmp(second) {
        core::cmp::Ordering::Less => Ok(TranscriptRole::P0),
        core::cmp::Ordering::Greater => Ok(TranscriptRole::P1),
        core::cmp::Ordering::Equal => Err(Error::NonCanonicalEncoding),
    }
}

#[cfg(test)]
mod tests;

pub mod messaging;
