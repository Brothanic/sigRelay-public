# M8-023 Strict-Hybrid Provider Parity Gate - 2026-08-01

## Status

`BLOCKED` for future public-material validation and hybrid verification only.
The provider-free Slice 18 component codec is not blocked.

## Finding

The accepted semantic contract requires invalid, noncanonical, and small-order
Ed25519 public keys and signature points to reject. The retained v4 Rust helper
and CIRCL comparator do not prove identical validation at the same boundary:

- Rust public-material validation checks width, tags, nonzero components, and
  `ed25519_dalek::VerifyingKey::from_bytes`, but does not explicitly check RFC/
  NIST canonical Edwards encoding or `is_weak()`;
- the locally cached `ed25519-dalek 3.0.0` documentation describes
  `VerifyingKey::from_bytes` as ZIP-215 validation and says RFC 8032/NIST point
  validation criteria are unsupported;
- later Rust `verify_strict` rejects weak public keys, small-order signature
  points, and noncanonical scalars, so final verification is fail-closed for
  those proven cases, but it does not make the standalone public-material
  validator's stronger claim true;
- CIRCL explicitly requires Edwards `y < 2^255 - 19` and rejects the eight
  encoded small-order points for both public key `A` and signature point `R`
  before Ed25519 verification; and
- noncanonical `A` is therefore a substantive unresolved mismatch, while exact
  Rust/CIRCL parity for noncanonical `R` remains unproven by the retained
  negative set.

The ML-DSA-65 exact-width public-key decode used by the retained Rust helper is
total, so its exact provider-validation/nonclaim boundary must also remain
explicit rather than being described as mathematical validation merely because
decoding returned a value.

## Required correction before provider code

Before runtime public-material validation or strict hybrid verification lands,
write and independently review a focused append-only provider contract that:

1. enforces canonical Edwards encoding for public key `A`;
2. parses `A` and rejects `verifying_key.is_weak()`;
3. enforces canonical Edwards encoding for signature point `R`;
4. retains `verify_strict` for its small-order and scalar checks;
5. exercises all eight small-order encodings in both `A` and `R`;
6. exercises noncanonical `y >= p`, decompression-failing points, and
   noncanonical/out-of-range `S`;
7. proves cross-provider negative parity and one normalized outward hybrid
   authentication failure; and
8. preserves all historical qualification artifacts immutably.

Any dependency landing also requires exact runtime-specific version/features,
lock/archive/source/license closure, locked offline builds for all three target
families, the unaudited-ML-DSA nonclaim, and no opportunistic upgrade of the
core's pinned SHA-384 dependency.

## Authority impact

This finding changes no accepted positive vector, component byte, TBS,
registry assignment, or owner digest. Enforcing the already accepted stronger
canonical/small-order semantics does not require a new wire assignment.

Changing algorithms, versions/features/provider beyond the accepted
development path, assurance claims, stable/ordinary disposition, or release
enablement requires a new collaborative security ReDev/owner decision.
