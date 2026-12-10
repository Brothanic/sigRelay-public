//! Private strict-Ed25519 parity seam for the development application suite.
//!
//! This module intentionally exposes no public provider API. Its acceptance
//! predicate is kept aligned with the retained CIRCL verifier by the shared
//! runtime-local conformance oracle exercised below.

use ed25519_dalek::{Signature as Ed25519Signature, VerifyingKey};

const ED25519_FIELD_MODULUS: [u8; 32] = [
    0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StrictEd25519Failure {
    Rejected,
}

pub(crate) struct StrictEd25519PublicKey {
    verifying_key: VerifyingKey,
}

impl StrictEd25519PublicKey {
    pub(crate) fn parse(encoded: &[u8; 32]) -> Result<Self, StrictEd25519Failure> {
        if !has_canonical_edwards_y(encoded) {
            return Err(StrictEd25519Failure::Rejected);
        }

        let verifying_key =
            VerifyingKey::from_bytes(encoded).map_err(|_| StrictEd25519Failure::Rejected)?;
        if verifying_key.is_weak() {
            return Err(StrictEd25519Failure::Rejected);
        }

        Ok(Self { verifying_key })
    }

    pub(crate) fn verify(
        &self,
        message: &[u8],
        signature: &[u8; 64],
    ) -> Result<(), StrictEd25519Failure> {
        let encoded_r: &[u8; 32] = signature[..32]
            .try_into()
            .map_err(|_| StrictEd25519Failure::Rejected)?;
        if !has_canonical_edwards_y(encoded_r) {
            return Err(StrictEd25519Failure::Rejected);
        }

        let signature = Ed25519Signature::from_bytes(signature);
        self.verifying_key
            .verify_strict(message, &signature)
            .map_err(|_| StrictEd25519Failure::Rejected)
    }
}

fn has_canonical_edwards_y(encoded: &[u8; 32]) -> bool {
    let mut y = *encoded;
    if let Some(last) = y.last_mut() {
        *last &= 0x7f;
    }

    for (byte, limit) in y.iter().zip(ED25519_FIELD_MODULUS.iter()).rev() {
        match byte.cmp(limit) {
            core::cmp::Ordering::Less => return true,
            core::cmp::Ordering::Greater => return false,
            core::cmp::Ordering::Equal => {}
        }
    }
    false
}

#[cfg(test)]
#[path = "strict_ed25519_tests.rs"]
pub(crate) mod tests;
