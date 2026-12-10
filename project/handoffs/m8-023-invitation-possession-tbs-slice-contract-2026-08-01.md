# M8-023 Invitation-Possession TBS Slice Contract - 2026-08-01

## Decision

Three independent read-only reviews converge on `SHIP` for one provider-free,
core-only implementation-sequence item-3 slice: the exact typed
`InvitationPossessionProof` signature-TBS construction and caller-expected
context validation.

This slice does **not** authenticate anything. It must not add signature
components, public-key parsing, cryptographic verification, authenticated
wrappers, providers, private keys, RNG, state, FFI, qualification mutation, or
ordinary/release wiring.

No new owner decision is required. The accepted v4 assignment and owner digest
already fix every byte in this bounded TBS contract; later wrapper and provider
work remain separate locked gates.

## Exact typed contract

Add one family-specific type named
`InvitationPossessionProofSignatureTbsFrame`. Do not add a generic TBS parser
that lets attacker-controlled bytes select policy, scope, role, generation, or
key authority.

The frame is exactly 152 bytes: a 16-byte SRBE prefix followed by a fixed
136-byte body.

Prefix:

- magic `SRB1`;
- canonical encoding `0x0001`;
- frame type `0x0002`;
- signed-core object type `0x800A`, never wrapper type `0x8018`;
- schema `0x8000`; and
- body length `136`.

Body:

- protocol family `0x0001` at `16..18`;
- protocol version `0x0002` at `18..20`;
- application suite `0x8000` at `20..22`;
- verification policy `0x8000` at `22..24`;
- signature purpose `0x8400` at `24..26`;
- scope kind `0x8000` at `26..28`;
- typed `Id<InvitationAttemptId>` at `28..60`;
- direction `0x8302` at `60..62`;
- signer role `0x8500` at `62..64`;
- typed `Id<InvitationAuthKeysetId>` at `64..96`;
- typed `Generation<InvitationAuthKeysetGeneration>`, exactly `1`, at
  `96..104`; and
- typed `Digest<InvitationPossessionProofInputCoreDigest>` at `104..152`.

Construction must take the expected invitation-attempt ID, invitation-auth
keyset ID and generation, plus the exact
`InvitationPossessionProofInputCore`. It must recompute the content digest
internally with `digest_invitation_possession_proof_input`; callers must not
supply an arbitrary digest.

Validation must take the same caller-expected typed context and exact signed
core, reconstruct the canonical frame, and require byte equality. Parsed bytes
must never choose the keyset or authority. The invitation-attempt scope ID and
the signed core's invitation-attempt replay ID are distinct typed namespaces
and must not be interchanged. The wider graph later proves the request/reply
header attempt IDs agree; this slice accepts only the already-selected expected
typed ID.

## Accepted v4 constant

The accepted frame has:

- exact length `152`;
- exact SHA-384
  `055f488f59ca9bc066e0a587f6a83ae59d4d8626f32989f6e0d1faf432e2e2dbae36ce1804153602c75049c11a3e5e35`;
- invitation-attempt scope ID
  `d2a3293844ca0c0002b45c4a5c0b761ead67995abb5ab68e33b5f1461544bf8e`;
- invitation-auth keyset ID
  `20c92ed6b9e9f402cfc572580f6f76f36d5bc30506d8189ec4a0af88ba3c4ed5`;
- generation `1`; and
- content digest
  `f48a131479e6642e02cf63a7895e29dc97079d1f4be6f651b7b5ef5fb843e1cf5ea7cf39d6766ff2f6ae020690cf141e`.

The v3 predecessor TBS differs at only `104..152` because it binds the
superseded v3 signed-core digest. It remains predecessor evidence and must
reject when validation expects the accepted v4 signed core.

Runtime source and Cargo metadata must not read, include, or depend on the v4
qualification tree. Accepted bytes are used only by an external conformance
gate.

## Owned files

- new `native/v2_dev_application_suite/crates/core/src/signature_tbs.rs`;
- narrow exports in `native/v2_dev_application_suite/crates/core/src/lib.rs`;
- new focused
  `native/v2_dev_application_suite/crates/core/tests/invitation_possession_proof_tbs.rs`; and
- `native/v2_dev_application_suite/crates/core/src/error.rs` only if a precise
  context-mismatch error is necessary.

Do not modify `srbe.rs`, registries, profiles, Cargo metadata/lock, FFI,
qualification artifacts, payload/wrapper code, loaders, packaging, or release
paths unless implementation finds and reports an unavoidable contract reason
before broadening scope.

## Required negatives and gates

Focused tests must cover exact accepted bytes and SHA-384; constructor digest
recomputation; byte-identical parse/validation; truncation, extension and
trailing bytes; every prefix field; every fixed body registry field; legal but
wrong assigned values; zero/mismatched scope ID and keyset ID; generation zero
and non-one; mismatched expected context; wrong signed core/content digest;
wrapper object `0x8018`; the v3 predecessor TBS; and typed separation of scope
ID from replay ID.

Manager gates are formatting, locked check/test, Clippy with warnings denied,
locked release build, exact external v4 byte replay, unchanged FFI source hash
and exported-symbol census, and diff/reference audits for fixture coupling,
qualification, ordinary, and release paths.

## Review finding disposition

- **Handled by the contract:** generic/self-authorizing TBS parsing,
  caller-supplied content digest, scope/replay ID confusion, wrapper-versus-
  signed-core object identity, and any implication that canonical parsing is
  cryptographic verification.
- **Pending for separately reviewed later slices:** exact 3,377-byte signature
  component codec, atomic 1,988-byte public material validation, strict
  Ed25519-and-ML-DSA-65 verification over the same TBS, complete wrapper/graph
  validation, provider dependencies, and public failure normalization.
- **Rejected from this slice:** generic all-family TBS APIs, partial verifier
  exposure, signature fallback/selector semantics, wrapper acceptance, key
  lookup, providers, secrets, RNG, state, ABI, qualification mutation, and
  ordinary/release enablement.

## Implementation outcome

Slice 17 is complete and independently final `SHIP`. The implementation changed
only the new TBS module, narrow core exports, and ten focused integration tests.
It reproduces the exact accepted 152-byte frame and SHA-384
`055f488f59ca9bc066e0a587f6a83ae59d4d8626f32989f6e0d1faf432e2e2dbae36ce1804153602c75049c11a3e5e35`.

Manager and independent adversarial gates pass 105 core unit tests, 81 core
integration tests, eight unchanged FFI tests, formatting, locked check/test,
warning-free Clippy, locked release build, external v4 replay, unchanged FFI
SHA-384, empty release exported-symbol census, and diff/reference hygiene. The
review returned zero findings: none are pending, rejected, or handled.
