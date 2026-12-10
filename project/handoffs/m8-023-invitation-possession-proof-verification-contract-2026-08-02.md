# M8-023 Invitation-Possession Proof Verification Contract - 2026-08-02

## Status

`ACCEPTED` — the project owner explicitly accepted this exact Slice 22 boundary and
authorized its required independent adversarial review on 2026-08-02.

The decision follows a three-lane read-only seam review at clean synchronized
Slice 21 commit `b105e49`. Slice 22 is an internal composition prerequisite,
not a protocol acceptance path and not an ordinary-runtime enablement claim.

## Accepted Slice 22 boundary

Add one crate-private, wrapper-local verifier for the exact 3,841-byte
`InvitationPossessionProof` authenticated object. The caller supplies:

- the expected `AuthenticatedInvitationCapabilityCore`;
- the expected 400-byte `InvitationPossessionProofInputCore`; and
- the expected invitation attempt identifier.

The verifier must parse and validate the whole proof atomically, recompute the
capability binding and expiry binding from those expected values, reconstruct
the exact 152-byte invitation-possession TBS, verify strict Ed25519 **and** pure
empty-context ML-DSA-65 through Slice 21's indivisible verifier, recompute the
terminal SHA-384 digest, and require byte-for-byte canonical re-encoding.

Success returns only a typed terminal SHA-384 digest. Every malformed,
mismatched, expired-binding, noncanonical, cryptographically invalid, or digest-
mismatched input returns one aggregate crate-private `Rejected` result. The
operation must not expose which internal predicate or signature component
failed.

The exact accepted positive control is the v4 primary invitation proof:

- authenticated object length: `3,841` bytes;
- authenticated object SHA-384:
  `0aa81b74cf2c072e629f826b7f0d0b33cac4f6a1ada15a673f66054bf75c00f58d844decc247515eff1737c88e279edd`;
- signed-core SHA-384:
  `c8c1bdccacf174f5230fff3b371fefc704f61ab67606b14f3ce670d8b757e75aea7d7e1d106ac73aab048be85a036f29`;
- TBS SHA-384:
  `055f488f59ca9bc066e0a587f6a83ae59d4d8626f32989f6e0d1faf432e2e2dbae36ce1804153602c75049c11a3e5e35`; and
- hybrid-signature-set SHA-384:
  `1f547df5c122f15b6a55e9b21064c26cbaf62e24e303281b430212242a63e79a8737dab9aa04ceead2a84841bc319ffb`.

These values anchor the accepted control only. The implementation must validate
the format and supplied expected context generically; it must not hard-code the
positive proof or its key material.

## Required tests and gates

- Exact accepted v4 proof parses, verifies, re-encodes byte-identically, and
  returns its recomputed typed terminal digest.
- Wrong expected capability, signed core, or attempt ID rejects.
- Capability digest, expiry, TBS context, content digest, either signature
  component, terminal digest, prefix/registry/schema/length fields, truncation,
  extension, and trailing bytes reject.
- Cross-proof substitutions reject even when each substituted component is
  structurally valid in isolation.
- Failure remains one aggregate result and no panic occurs on malformed input.
- Public Rust API, FFI source hash/export census, and ordinary/release
  reachability remain unchanged.
- Formatting, locked/offline check and tests, warnings-denied Clippy,
  locked/offline release build, exact retained-vector replay, unchanged FFI
  hash/export census, macOS/arm64, Android/arm64, and Windows/x64 release builds
  are required before landing.

## Explicit locks

Authority lookup, capability issuance/currentness, wall-clock evaluation,
replay handling, parent/bootstrap graph validation, state transitions,
signing/private keys/RNG, HPKE, public or FFI/ABI exposure, wrapper-layer
integration outside this core-local proof, qualification mutation, receiver-
readiness expansion, packaging, and ordinary/release enablement remain locked.

The supplied capability is an already selected expected value; this slice does
not decide who is authoritative or whether that capability is currently usable.
Likewise, the supplied attempt ID is checked for exact binding only; replay and
state ownership remain later reviewed work.

## Rejected alternatives

- A structural codec without authentication postpones the useful atomic
  composition already made safe by Slices 16-21.
- Full bootstrap-graph verification crosses authority, replay, clock, and state
  boundaries that are intentionally still locked.
- Public component getters or standalone component-verification methods would
  weaken the established indivisible hybrid boundary.
