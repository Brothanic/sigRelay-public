# M8-023 Responder Semantic-Projection Validation Contract - 2026-08-02

## Status

`ACCEPTED` — the project owner explicitly accepted this exact Slice 25 boundary on
2026-08-02 and authorized bounded implementation plus independent adversarial
review.

The proposal follows three independent read-only lanes at clean landed Slice
24 commit `209373c`, plus the separately landed Slice 24 provenance correction
at `3d4203e`. The lanes agreed that transcript work is premature and that a
full bootstrap-reply HPKE operation would introduce too many new provider,
secret-handling, and cross-object obligations at once. They disagreed between
an HPKE info/AAD constructor, an immediate receive-only HPKE operation, and a
responder seed-to-completed-object semantic validator.

The semantic validator is recommended because the accepted v4 contract
explicitly states that typed child-digest equality is insufficient and makes
semantic projection a prerequisite before downstream authenticated and HPKE
objects are trusted. Slice 24 deliberately did not prove that relation.

## Accepted Slice 25 boundary

Add one crate-private, provider-free atomic validator for the responder
seed-to-completed-object projection. The caller independently preselects:

- the exact responder `BootstrapPreludeSeedCore`;
- the exact completed responder `BootstrapPreludeCore`;
- the exact `ResponderContributionCommitmentSeedCore`;
- the exact completed responder `ContributionCore`;
- the exact role-mapped `BootstrapInstanceCore`; and
- the exact `InvitationPossessionProofInputCore`.

Parsed input must never select the expected participant, role, child, binding,
or authority context.

The validator must:

- require byte-identical canonical reconstruction of every supplied core;
- require the completed prelude to equal only the exact 72-byte seed followed
  by the request- and reply-attempt-binding digests used by the completed
  contribution, bootstrap instance, and proof input;
- recompute the typed digests of the completed responder prelude and
  contribution and require exact equality with the proof-input digest fields;
- select the responder entry only from the caller-supplied canonical
  `BootstrapInstanceCore` role map, require its role to be exactly responder,
  and require its nonce to equal the seed role nonce;
- require the selected responder prelude digest and both ordered P0/P1 prelude
  digests to match the completed responder object and exact bootstrap-instance
  role map without swapping or role inference from parsed proof input;
- require the completed contribution bootstrap-instance ID, request/reply
  bindings, transcript role, outgoing/incoming directions, and ordered P0/P1
  prelude digests to match the caller-selected role map;
- require direct semantic equality from the responder contribution seed into
  the completed contribution for the construction tuple, contribution ID and
  nonce, outgoing sender-control keyset ID/generation/public keys, and incoming
  direction-context plus receive-control keyset ID/generation/public keys;
- require the proof-input bootstrap-instance ID and request/reply bindings to
  match the same completed context; and
- return only the recomputed existing
  `Digest<InvitationPossessionProofInputCoreDigest>` after every relation
  succeeds, without assigning a new wire object or digest domain.

Every parse, canonicality, role, direction, nonce, binding, ID, keyset,
projection, or digest mismatch returns the same crate-private aggregate
`Rejected` result. No parsed child, projection marker, field getter, mismatch
detail, or partial-validation oracle may escape.

## Required focused tests

- The retained responder tuple validates under each canonical role map and
  returns the exact typed proof-input digest.
- Seed/completed-prelude substitution rejects even when later digest carriers
  are repaired.
- Every directly projected contribution field rejects when substituted alone
  and when outer digests are repaired.
- Responder role nonce detachment from either the prelude seed or selected
  bootstrap-instance entry rejects.
- Initiator/responder role swaps, wrong transcript role, wrong outgoing or
  incoming direction, and swapped ordered P0/P1 prelude digests reject.
- Request/reply-binding or bootstrap-instance-ID detachment rejects.
- A completed child mutation with repaired proof-input digest rejects unless
  it remains the exact caller-selected semantic projection.
- An alternate internally valid seed/completed-object tuple rejects against
  the original caller-selected context.
- Every failure exposes only `Rejected` and malformed input never panics.

Portable formatting, locked/offline tests/check/Clippy/release, exact retained
controls and provenance, unchanged FFI hash/export census, macOS/arm64,
Android/arm64, and Windows/x64 release gates remain required before landing.
Independent adversarial review must have no pending or rejected finding.

## Explicit locks and nonclaims

Success proves only the caller-selected responder semantic projection through
the exact completed prelude, bootstrap role map, completed contribution, and
proof input. It does not prove the contribution proof signatures, invitation
proof signatures, capability authority/currentness, bootstrap-control public-
material or transcript projection, HPKE key validity, encryption/decryption,
replay status, state eligibility, or receiver readiness.

Public Rust API, ABI/FFI, application/package integration, qualification
mutation/record/verify, authority lookup, clock, replay, graph/state, signing,
private keys, RNG, HPKE provider/dependencies, ordinary/release enablement, and
receiver-readiness expansion remain locked.

## Reviewed alternatives

- A provider-free 182-byte HPKE info plus 72-byte AAD context constructor is
  technically feasible but parked. It would create a partial HPKE-context seam
  while leaving the mandatory semantic projection unresolved.
- An atomic receive-only bootstrap-reply HPKE open/validate operation is
  meaningful but parked until this projection lands and the new HPKE provider,
  X-Wing validation, secret zeroization, dependency provenance, and aggregate
  failure contract receive their own review.
- An info-only constructor, structural envelope parser, raw decapsulation/open
  primitive, transcript-first slice, public API, ABI/FFI operation, or combined
  projection-plus-provider-plus-open slice is rejected or parked as partial,
  misleading, out of dependency order, or too broad.
