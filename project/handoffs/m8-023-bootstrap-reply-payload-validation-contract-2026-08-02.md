# M8-023 Bootstrap-Reply-Payload Validation Contract - 2026-08-02

## Status

`ACCEPTED` — the project owner explicitly accepted this exact Slice 24 boundary and
authorized its required independent adversarial review on 2026-08-02.

The decision follows three independent read-only lanes at clean synchronized
Slice 23 commit `0f66e5a`. Two lanes initially preferred transcript-first
work, then corrected that recommendation against the accepted v4 dependency
order. All three lanes converged on the atomic reply-payload validator. A
structural-only codec was reviewed and parked because it would leave a partial-
authentication seam.

## Accepted Slice 24 boundary

Add one crate-private atomic validator for the exact retained 9,622-byte
`BootstrapReplyPayloadCore`. The caller independently preselects the exact
responder prelude seed, responder contribution seed, reserved logical-message
ID, exact 51-byte chat commitment, authenticated capability,
`InvitationPossessionProofInputCore`, and invitation-attempt ID. Input bytes
must never select expected context.

The validator must:

- require the exact fixed layout: responder prelude seed `0..72`, its
  recomputed typed digest `72..120`, responder contribution seed `120..5602`,
  its recomputed typed digest `5602..5650`, reserved logical-message ID
  `5650..5682`, exact chat commitment `5682..5733`, its recomputed typed digest
  `5733..5781`, and complete nested 3,841-byte invitation proof `5781..9622`;
- recompute every child digest from the caller-selected child value;
- invoke the landed aggregate invitation-possession verifier over the complete
  nested wrapper and caller-selected capability, signed core, and attempt ID;
- require byte-for-byte canonical reconstruction of the complete payload;
- construct the exact 9,650-byte typed ObjectDigestFrame for object/purpose
  `0x8009`; and
- return only `Digest<BootstrapReplyPayloadCoreDigest>`.

Every length, component, expected-context, nested-proof, digest, or
canonicality failure returns the same crate-private aggregate `Rejected`
result. No parsed payload, child getter, nested-proof result, mismatch detail,
or partial verification oracle may escape.

## Accepted positive controls

- exact core length: `9,622` bytes;
- exact core SHA-384:
  `98a545e3df4d952f36f83ec5fb83dc65edf2a6f2205f224085a05919668d2efd21cb2b01e646cdc5ccda92a1af5d91a1`;
- exact typed content-digest bytes and digest-frame SHA-384:
  `e2b064c6d4bca7581e8e35029e6bb04965c6ef2d00cdc265c01b819e7c0365febb9a43e7fb161238d8c1ba2b9633ccbf`;
- exact content-digest-file SHA-384:
  `69e561a68e1427a3ede290dd9b111f640b1618b2e4c3769804fd39b6f87badca2520a7945fda4c6500f0fbc995cce2c3`.

These values anchor accepted controls only. Runtime source and Cargo metadata
must not read, include, or depend on the qualification tree.

## Required tests and landing gates

- The accepted payload validates, reconstructs byte-identically, and returns
  its recomputed typed payload digest.
- Every truncation `0..9621`, extension, and trailing byte rejects.
- Every caller-selected child mismatch and every stored child-digest mutation
  rejects, including after repairing later digests where applicable.
- Nested invitation-proof mutations, context substitutions, and repaired
  terminal framing still reject through the same aggregate result.
- Malformed input never panics and no child or mismatch oracle escapes.
- Formatting, locked/offline check and tests, warnings-denied Clippy,
  locked/offline release build, exact retained-vector/provenance replay,
  unchanged FFI hash/export census, macOS/arm64, Android/arm64, and Windows/x64
  release builds pass before landing.
- Independent adversarial review has no pending or rejected finding.

## Explicit locks and nonclaims

Success proves only exact canonical composition, recomputed child digests,
validity of the nested invitation proof under caller-selected context, and the
typed payload digest. It does not establish header/HPKE coupling,
authority/currentness, seed-to-completed-object projection, parent/bootstrap
graph validity, replay status, transcript validity, or state eligibility.

Authority lookup/selection, currentness, clock, replay, graph/state, signing,
private keys, RNG, HPKE, public Rust API, ABI/FFI, Dart/application/package
integration, qualification mutation/record/verify, ordinary/release
enablement, and receiver-readiness expansion remain locked.
