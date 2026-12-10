# M8-023 Hybrid-Signature-Set Slice Contract - 2026-08-01

## Decision

Three independent read-only reviews converge on `SHIP` for one provider-free,
core-only Slice 18: the exact fixed 3,377-byte `HybridSignatureSet` codec.

This slice proves only complete byte layout and preservation. It does not prove
component canonicality, signature validity, key authority, authentication, or
wrapper validity. No new owner or collaborative ReDev decision is required:
the accepted v4 authority already fixes every byte and this slice changes no
cryptographic semantic.

## Exact byte contract

`HybridSignatureSet` is exactly:

- `0..2`: fixed big-endian Ed25519 component tag `0x0001`;
- `2..66`: 64 opaque Ed25519 signature octets;
- `66..68`: fixed big-endian ML-DSA-65 component tag `0x0002`;
- `68..3377`: 3,309 opaque ML-DSA-65 signature octets; and
- `3377`: end.

There is no SRBE prefix, count, component length, algorithm selector, option,
extension arm, key metadata, provider metadata, or trailing data. Tags are
fixed assertions of suite-defined positions, never negotiation.

The accepted v4 invitation-possession component block has exact SHA-384
`1f547df5c122f15b6a55e9b21064c26cbaf62e24e303281b430212242a63e79a8737dab9aa04ceead2a84841bc319ffb`.
Its separately reconstructed TBS remains the exact Slice 17 value at SHA-384
`055f488f59ca9bc066e0a587f6a83ae59d4d8626f32989f6e0d1faf432e2e2dbae36ce1804153602c75049c11a3e5e35`.

## Codec boundary and API

Add one opaque public `HybridSignatureSet` type. Its public API is limited to:

- `parse_exact(&[u8]) -> Result<Self, Error>`;
- canonical whole-value `encode()` and/or `into_bytes()`; and
- exact encoded-length constants.

Do not publicly expose component getters or a component-wise constructor.
Component access remains a later crate-internal provider concern, and raw
component construction remains locked with signing. Do not add a generic
algorithm registry, variable component list, selector, or partial-verifier API.

`parse_exact` validates only exact total width and both fixed tags, then
preserves every signature payload byte. Wrong tags may return the existing
`NonCanonicalEncoding`; no new error is required.

The profile assigns all-zero rejection to typed IDs, digests, and nonces, not
to raw signature encodings. Tag-correct all-zero or otherwise mathematically
invalid payloads therefore remain structurally parseable and byte-preserving.
Only the later strict provider may reject them cryptographically. Selective
mathematical checks in this codec would create a misleading partial verifier.

## Owned files

- new `native/v2_dev_application_suite/crates/core/src/hybrid_signature.rs`;
- narrow exports in `native/v2_dev_application_suite/crates/core/src/lib.rs`;
  and
- new focused
  `native/v2_dev_application_suite/crates/core/tests/hybrid_signature_set.rs`.

No Cargo/lock, error, TBS, leaf-codec/public-material, provider, FFI, wrapper,
state, qualification, loader, packaging, ordinary, or release file may change.

## Required negatives and gates

Focused tests must cover:

- exact accepted v4 bytes, length, SHA-384, parse, and byte-identical re-encode;
- exact tag offsets and component widths;
- empty, 3,376-byte, 3,378-byte, oversized, truncated, extended, and trailing
  inputs;
- zero, unknown, reserved, reversed, duplicated, reordered, and shifted tags;
- removed, duplicated, or reordered component blocks and inserted count/length
  words;
- arbitrary mutations inside either payload remaining structurally parseable
  and byte-preserving; and
- all-zero Ed25519, all-zero ML-DSA-65, and both all-zero payloads remaining
  structurally parseable when tags are correct.

Manager gates are formatting, locked check/test, Clippy with warnings denied,
locked release build, external accepted-v4 byte replay without fixture
coupling, unchanged Cargo/lock and FFI source hash/export census, and diff/
reference audits for qualification and ordinary/release paths.

## Future strict-provider gate

Provider verification remains blocked on a focused Rust/CIRCL Ed25519
canonicality-parity correction recorded in
`m8-023-strict-hybrid-provider-parity-gate-2026-08-01.md`. That finding does not
change any accepted positive byte, registry assignment, TBS, component layout,
or owner digest, and does not block this opaque codec.

The later verifier must receive one caller-selected expected atomic hybrid
keyset and the exact caller-selected TBS, verify pure Ed25519 plus empty-context
pure ML-DSA-65 over the identical 152 bytes, require strict `AND`, forbid
fallback or per-component TBS/context, and expose only an aggregate normalized
authentication result.

## Finding disposition

- **Handled by this contract:** component stripping, reordering, duplication,
  tag negotiation, trailing bytes, selective codec-level signature checks,
  public component-composition surfaces, false authentication claims, and
  qualification-fixture coupling.
- **Pending but non-blocking for Slice 18:** Rust/CIRCL Ed25519 canonicality
  parity, atomic 1,988-byte public-material validation, exact provider
  dependency/provenance closure, strict hybrid verification, wrapper/graph
  authentication, and public failure normalization.
- **Rejected from this slice:** all-zero-only “validation,” public component
  getters/construction, signing, key lookup, provider dependencies, verification,
  wrappers, state, ABI, qualification mutation, `BootstrapReplyPayloadCore`,
  receiver-readiness expansion, and ordinary/release enablement.

## Implementation outcome

Slice 18 is complete and independently final `SHIP`:

- the opaque `HybridSignatureSet` enforces only the exact 3,377-byte width and
  fixed tags at offsets `0` and `66`, preserving every payload octet;
- the public API is limited to exact parsing, whole-value encoding, and exact
  length constants, with no component getter, constructor, provider, or
  authentication surface;
- the accepted v4 component block replays byte-identically at SHA-384
  `1f547df5c122f15b6a55e9b21064c26cbaf62e24e303281b430212242a63e79a8737dab9aa04ceead2a84841bc319ffb`;
- all focused structural negatives and tag-correct arbitrary/all-zero payload
  preservation cases pass; and
- formatting, locked check/test, 105 core unit tests, 87 core integration tests
  including six focused tests, eight unchanged FFI tests, warning-free Clippy,
  locked release build, external byte replay, unchanged FFI SHA-384, empty
  release symbol census, and diff/reference hygiene pass.

Independent adversarial review returned `SHIP` with zero findings: none are
pending, rejected, or handled for this slice. The separate Rust/CIRCL provider-
parity gate remains pending and blocks only later public-material validation
and cryptographic verification.
