# M8-023 Atomic Strict-Hybrid Verification Contract - 2026-08-01

## Status

`ACCEPTED` — the project owner explicitly accepted this exact Slice 21 contract and
authorized its required independent adversarial review on 2026-08-01.

Three independent read-only review lanes examined the post-Slice-20 provider,
protocol-composition, and conformance seams at synchronized commit `839d624`.
They agree on the provider mechanics and strict-`AND` boundary. A disagreement
about a separate ML-DSA-only prerequisite is resolved here by making the
ML-DSA parity oracle a required acceptance gate inside the atomic hybrid slice,
without adding any separately callable ML-DSA runtime surface.

## Accepted Slice 21 boundary

Add one crate-private atomic verification operation on
`HybridSigningPublicKey`:

```rust
pub(crate) fn verify_signature_tbs(
    &self,
    tbs: &[u8; 152],
    signatures: &HybridSignatureSet,
) -> Result<(), HybridAuthenticationFailure>
```

`HybridAuthenticationFailure` is crate-private and has exactly one observable
state, `Rejected`.

The primitive is reusable only for accepted SRBE fixed 152-byte signature-TBS
families. It does not select, construct, parse, or validate a TBS family. The
caller must first construct or validate the appropriate typed TBS and resolve
the expected atomic keyset from already validated context. Success establishes
only cryptographic validity under that keyset. It establishes no authority,
purpose, scope, role, keyset identity, generation currentness, replay status,
wrapper validity, or state transition.

The verifier must:

- consume one indivisible `HybridSigningPublicKey`, one complete
  `HybridSignatureSet`, and one identical exact 152-byte message;
- verify strict Ed25519 and pure FIPS 204 ML-DSA-65 independently, then require
  both results;
- fix the ML-DSA provider context internally to `b""` and expose no context,
  mode, digest, or algorithm selector;
- use only `verify_with_context(message, b"", signature)` for ML-DSA;
- forbid `verify_internal`, `verify_mu`, `DigestVerifier`, Ed25519ph,
  HashML-DSA, application prehashing, and per-component messages;
- decode the exact 3,309-byte ML-DSA signature strictly and require its
  decode/re-encode result to equal the original bytes;
- compute both component outcomes before aggregation, without exposing which
  component failed or making a constant-time claim; and
- collapse malformed input, provider error, provider unavailability, decode
  failure, and either invalid component to the single aggregate `Rejected`.

The implementation may split whole key/signature encodings only at the fixed
suite offsets inside the owning module. It must not add public or crate-visible
component getters, component constructors, component result APIs, or a
separately callable ML-DSA verifier. Any ML-DSA implementation helper is module-
private, accepts no caller-selected context or mode, and is used by the atomic
hybrid verifier. A `#[cfg(test)]` oracle adapter must call that exact helper
rather than duplicate the provider invocation.

## Required shared conformance oracle

Add one self-contained, SHA-384-pinned runtime-local oracle consumed by Rust
and the already pinned CIRCL `v1.6.1`. The oracle and comparator must be bound
into the existing private-provider provenance closure and must not read the
sealed M8-022 qualification package at runtime.

The oracle must include:

- multiple distinct retained v4 pure/empty-context positive proofs, including
  invitation possession and other SRBE role-proof families;
- a signature valid under a non-empty ML-DSA context that rejects through the
  empty-only runtime path;
- one FIPS 204 `Verify_internal`-valid ACVP signature that rejects through the
  pure ML-DSA path, without mislabelling it as HashML-DSA evidence;
- message and public-key mutations;
- mutations spanning `c_tilde`, the beginning/middle/end of `z`, hint indices,
  hint cuts, and hint padding;
- non-monotonic or duplicate hint cuts, nonzero unused hint padding, the `z`
  norm boundary, and all-zero key/signature cases; and
- exact-width enforcement before provider verification.

Rust and CIRCL must produce the same ordered `accept`/`reject` result set. No
provider-specific diagnostic becomes protocol or API behavior. CIRCL's raw
handling of trailing bytes is not an oracle: sigRelay must reject truncation,
extension, and trailing data at its exact fixed-width codec boundary before
provider verification.

This gate compensates for two assurance limits found during review: the
retained v4 negative matrix contains only thin generic ML-DSA mutation
coverage, and the packaged `ml-dsa 0.1.1` verification-test macro hard-codes
`MlDsa44`, so its named ML-DSA-65 verification test does not exercise the
ML-DSA-65 groups. Provider parity does not change the recorded fact that
`ml-dsa 0.1.1` is not independently audited.

## Required atomic-hybrid tests

- Exact retained v4 key, TBS, and signature-set controls pass, anchored by
  SHA-384 values `6da0610d…d6adcfd2`, `055f488f…a3e5e35`, and
  `1f547df5…bc319ffb`.
- Ed-valid/ML-invalid, Ed-invalid/ML-valid, and both-invalid cases all return
  the same aggregate `Rejected`.
- Mutations at the beginning, registry/context fields, content digest, and
  final byte of the shared TBS reject.
- The retained 47-case strict-Ed25519 corpus is exercised through the aggregate
  hybrid boundary with a valid paired ML-DSA component.
- Non-empty-context ML-DSA, pure/internal-mode mismatch, malformed signature
  encodings, and nonzero structurally accepted but non-verifying ML public keys
  reject without panic.
- Substituting only either public key or either signature component from a
  second keyset rejects the complete proof.
- At least two valid randomized ML-DSA signatures for the same key/TBS may
  verify, preventing any deterministic-signature-byte assumption.
- Wrong, reversed, duplicated, stripped, truncated, extended, or reordered
  tags/components continue to reject at the existing atomic codec boundaries.
- The public Rust API, FFI source hash/export census, and ordinary/release
  reachability remain unchanged.

## Qualification and provenance gates

- formatting, locked/offline check and tests, warning-free Clippy, and
  locked/offline release build;
- exact shared-oracle Rust/CIRCL equality with offline Go test/vet;
- source, archive, checksum, license, feature, oracle, helper, comparator, and
  accepted-digest provenance closure;
- locked/offline macOS/arm64, Android/arm64, and Windows/x64 release builds;
- unchanged direct SHA-384 pin, FFI source hash, and exported-symbol census;
  and
- byte-for-byte preservation of historical qualification artifacts and
  ordinary/release paths.

## Rejected alternatives

- A separately callable crate-private ML-DSA verifier creates a partial
  component seam and does not prove atomic strict-`AND` behavior. Its useful
  conformance work is retained as the mandatory internal oracle gate above.
- An invitation-specific provider method makes the low-level suite primitive
  select one TBS family and would duplicate the same verifier for later fixed
  152-byte SRBE proof families.
- Storing expanded provider keys inside `HybridSigningPublicKey` changes the
  accepted exact 1,988-byte `Copy` representation and is unnecessary here.
- Combining verification with authenticated wrappers, authority lookup, or
  state would cross multiple still-locked security boundaries.

## Locks and approval boundary

Signing, private keys, RNG, HPKE, authenticated wrappers/graphs, authority
lookup, state, ABI/FFI expansion, qualification mutation, receiver-readiness
expansion, packaging, and ordinary/release enablement remain locked.

The project owner explicitly accepted this exact contract and authorized its required
independent adversarial review on 2026-08-01. Implementation may now begin only
inside this boundary; every lock above remains in force.
