# M8-023 Bootstrap-Reply HPKE Context Contract - 2026-08-02

## Status

`ACCEPTED` — the project owner explicitly accepted this exact Slice 26 boundary on
2026-08-03 and authorized bounded implementation plus independent adversarial
review.

This proposal follows three independent read-only lanes at clean synchronized
Slice 25 checkpoint `472d97e`. All lanes converged on a crate-private,
provider-free bootstrap-reply HPKE context seam and rejected an immediate
secret-bearing open operation. Final adversarial re-review is `SHIP`, with
three draft findings handled and zero pending or rejected.

## Accepted Slice 26 boundary

Add one crate-private, provider-free, bootstrap-reply-specific context
preparer. It accepts four independently caller-selected pre-open cores as raw
exact-width bytes:

- the 222-byte `BootstrapReplyHeaderCore`;
- the original 190-byte `SealedInvitationHeaderCore`;
- the original 2,898-byte `V2BootstrapInvitationCore`; and
- the original 420-byte `RequestAttemptBindingCore`.

The preparer must parse and byte-identically reconstruct every core, then
validate only the relations available before reply decryption:

- the reply-header invitation-attempt ID equals the sealed-header
  invitation-attempt ID;
- the sealed-header and request-binding capability digests equal the
  invitation capability digest;
- the sealed-header and request-binding request-target IDs are equal;
- the request-binding invitation nonce, invitation-attempt replay ID, and
  initiator-prelude commitment equal the corresponding invitation fields;
- the request-binding bootstrap-reply key ID and typed public-key-commitment
  digest equal the invitation's embedded key commitment;
- the reply-header request-binding digest equals the recomputed typed digest
  of the exact request-binding core;
- the reply-header bootstrap-reply key ID and generation equal the invitation's
  embedded key commitment ID and generation, with generation fixed to `1`.

The preparer must then construct exactly one indivisible crate-private context
value containing:

- the exact 182-byte bootstrap-reply `HpkeInfoFrame`; and
- the exact 72-byte bootstrap-reply `HpkeAadFrame`.

There is no serialized 254-byte aggregate wire object. No public or generic
component parser, constructor, field getter, or reusable family resolver is
introduced. Future crate-private provider work may consume the pair only as one
context value.

Every parse, canonicality, tuple, ID, nonce, generation, digest, commitment,
parent-link, or reconstruction mismatch collapses to one crate-private
`Rejected` result. No parsed child, context field, mismatch detail, or partial
success oracle escapes.

## Exact HPKE info construction

The information frame is exactly 182 bytes:

- SRBE frame type `0x0003` (`HpkeInfoFrame`);
- object type `0x8009` (`BootstrapReplyPayloadCore`);
- body length `166`;
- construction tuple family/version/suite `0x0001/0x0002/0x8000`;
- HPKE purpose `0x8001` (`BootstrapReply`);
- scope `0x8000` (`InvitationAttempt`);
- scope ID from the validated reply/sealed invitation-attempt ID;
- direction `0x8302` (`NonRelationshipScoped`);
- operation ID from the reply header's reply-intent ID;
- recipient key role `0x8001` (`OneTimeBootstrapReply`);
- recipient key ID/generation from the validated invitation commitment; and
- binding digest equal to the recomputed typed digest of the exact original
  `V2BootstrapInvitationCore`.

Retained positive-control SHA-384:

`d8ad7c1a81593be6f02c3254eb0058a43442c94b3cd39c86ac8ad01c5da0d578e5a520c550c0c4415efba90ed90bea18`

## Exact HPKE AAD construction

The AAD frame is exactly 72 bytes:

- SRBE frame type `0x0004` (`HpkeAadFrame`);
- object type `0x8008` (`BootstrapReplyHeaderCore`);
- body length `56`;
- construction tuple family/version/suite `0x0001/0x0002/0x8000`;
- AAD purpose `0x8001` (`BootstrapReply`); and
- the recomputed typed digest of the exact reply header.

Retained positive-control SHA-384:

`8d10ec907947c39d79a89df64b3b1f43a1cf8b3a55b3541ae0655ed047bf12136dee58d0171c8301be7167da5e76472a`

## Claims and nonclaims

Success proves only canonical bootstrap-reply HPKE info/AAD construction and
the exact pre-open parent/key coupling listed above.

It does not prove:

- payload validity or responder semantic projection;
- invitation-proof or contribution-proof authentication;
- X-Wing mathematical key or encapsulation validity;
- possession, custody, or consumption of a private key;
- HPKE seal, decapsulation, open, AEAD authentication, or plaintext validity;
- ciphertext or envelope integrity;
- authority, currentness, deadline eligibility, replay eligibility, graph or
  state eligibility; or
- receiver readiness.

The reply-intent ID, reply-binding digest, and reply deadline remain remote
authenticated claims at this seam. Constructing context from them is not an
authority/currentness decision.

Public Rust API, ABI/FFI, application/package integration, qualification
mutation/record/verify, generic HPKE codecs, provider dependencies, private
keys, RNG, zeroization/state, transcript/public-material projection,
ordinary/release enablement, and receiver-readiness expansion remain locked.

## Required focused tests and gates

- Exact retained 182-byte info and 72-byte AAD replay and SHA-384 comparison.
- Every input truncation and extension rejects without panic.
- The constructed frames contain the exact fixed SRBE frame/object/body tuple
  and fixed purpose, scope, direction, and key-role constants. Tests assert
  those constructed bytes directly without adding a caller-controlled context
  parser merely to mutate constants that the API does not accept.
- Caller-controlled parent mutations that detach operation, recipient,
  generation, or binding fields from the listed parent relations reject.
- Every cross-object capability, request-target, invitation-attempt, nonce,
  replay ID, initiator-prelude, request-binding, reply-key ID, generation, and
  commitment mismatch rejects independently, including repaired outer
  digests where relevant.
- Mixing any alternate internally valid core with the original caller-selected
  parents rejects. A wholly alternate coherent parent set may construct its
  own distinct context; that remains construction, not authority acceptance.
- Every failure exposes only `Rejected`; no public/generic info or AAD parser,
  constructor, getter, or partial context value appears.
- Runtime-local public controls and provenance are exact; runtime source never
  reads qualification artifacts.
- Formatting, locked/offline tests/check/Clippy/release, unchanged dependency
  and FFI hash/export census, macOS/arm64, Android/arm64, Windows/x64, and diff
  hygiene gates all pass before landing.
- Independent adversarial review must have no pending or rejected finding.

## Reviewed alternatives

- A header-plus-invitation-only constructor was judged too narrow because it
  leaves the pre-open request-binding and original invitation parent links
  unchecked.
- `InvitationPossessionProofInputCore` as a context input was rejected during
  reconciliation because it is inside the encrypted reply payload and is not
  available before HPKE open.
- A bare scalar, info-only, AAD-only, generic HPKE frame parser, or separate
  returned info/AAD value is rejected as detachable partial context.
- Transcript validation is parked because the accepted v4 order places it
  downstream of bootstrap-reply HPKE.
- An atomic receive-only open/validate operation is parked pending a separate
  protected one-time reply-secret custody/consumption decision, X-Wing
  private/public and encapsulation validation, zeroization, aggregate provider
  failure semantics, and exact runtime provider provenance/parity review.
- Sender seal and RNG remain parked. A future receive operation must never
  expose raw plaintext; it must atomically open and validate the payload and
  semantic projection, returning only a typed terminal result.

## Future provider gate

This provider-free slice adds no Cargo dependency. A later secret-bearing open
must separately pin and review Base-mode X-Wing KEM `0x647A`, HKDF-SHA-256
`0x0001`, ChaCha20-Poly1305 `0x0003`, the exact runtime provider feature and
transitive closure, archive/source/checksum/license provenance, Rust/CIRCL
positive and negative parity, 1,120-byte encapsulation, 9,638-byte ciphertext,
secret zeroization, and one aggregate rejection contract. Qualification
provider evidence must not silently substitute for runtime provenance.
