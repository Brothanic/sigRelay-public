# M8 SRBE-1 First-Slice Object Inventory

> **Current v2 design.** [Spec §20](../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments)
> supersedes the earlier ordinary-message authorship, sender-auth key and
> per-message signature rules discussed below. Ordinary v2 chat uses
> authenticated encryption and carries no transferable sender signature.
> Relay records can still link a stored message to the sending account.

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

## Status

This is the symbolic object inventory accepted as the next M8-019 design step
on 2026-07-17 and updated through the accepted SRDS-1 DeviceSet semantic-digest,
`v2` account-grant identity-normalization, SRAA-1 `GrantVerifierDigest`, and
fresh-account two-phase AccountId reservation architecture boundaries on
2026-07-19, plus the exact SRPV-1 provisioning-verifier bundle and exact SRAC-1
capability registry, initial grant proposal, and account-creation profile on
2026-07-20, plus the exact SRAC-1 `AccountCreationIntent` gate accepted later
that day, the backend-private creation-principal binding accepted after it,
the exact AccountId reservation allocation/lifecycle, four capability-state
leaves, revision-0 Genesis, immutable activation topology, and exact preliminary
activation authorization plus fresh-challenger boundary accepted later that
day.
It is a classification artifact with several exact accepted
subregistries, not a complete wire registry or an implementation specification.

The exact initial challenge-issuance, online service-key certificate, online
service-authority checkpoint, and AccountId reservation cores below each
assign only their accepted atomic SRAE object/schema/digest-purpose/evidence-
purpose tuple. The exact outer proof assigns SRAE
`service_frame_type = 0x0003`; the reservation result assigns
`service_frame_type = 0x0004`, reservation object/digest/evidence `0x0004`
with object-local schema `0x0001`, its exact 120-octet core and fixed headers,
and its exact 3,703-octet result layout and acceptance cap. The accepted
digest/TBS/proof/result headers are respectively
`5352414500010001000400010000007e000400000078`,
`5352414500010002000400010000009e`,
`53524145000100030004000100000ddf`, and
`53524145000100040004000100000e67`. Beyond all accepted
SRAE constructions recorded below, no additional SRAE numeric object, frame,
purpose, role, union, collection tag, byte layout, or acceptance cap is
assigned here. The inventory must be complete enough to expose composition and
privacy boundaries before those remaining permanent choices are made.

Separately, SRDS-1 assigns its distinct `device_set_encoding_id = 0x0001` and
`device_set_frame_type = 0x0001`, plus exact object/schema/digest-purpose tuples
`0x0001 / 0x0001 / 0x0001` through `0x0004 / 0x0001 / 0x0004` for the
capability snapshot, complete eligible-device set, messaging-device set, and
relationship-control-device set, plus exact Genesis tuple
`0x0005 / 0x0001 / 0x0005` and its 426-octet core. Link, completed mutations,
exact authorization/consent evidence, suite, service, and SRBE values/layouts
remain open. The accepted activation retry topology additionally defines one
typed nonzero raw 32-octet `InitialAccountActivationId` and one immutable
candidate/challenge slot per reservation without assigning any object, schema,
purpose, evidence, transport, or suite value at that historical gate. The later
accepted preliminary gate now allocates exact SRAE result/object/schema/digest/
evidence `0x0005 / 0x0005 / 0x0001 / 0x0005 / 0x0005`, its 264-octet core and
3,847-octet carrier, plus the distinct fresh challenge identity/decomposition
and independent ten-minute ceiling. Exact fresh HPKE/response tuples remain
open. Focused security, arithmetic/parser/registry, and cross-document reviews
returned `SHIP`; every finding is handled and none is pending or rejected.
The later semantic gate accepts exact fresh challenge/response sizes and
containment. F1 is now the owner-approved exact non-wire qualification
contract. The isolated immutable manifest/vector/provider package and separate
numeric SRAE service-suite package are next, followed by four readiness-input
leaves and only then binding/readiness allocation; no permanent candidate value
is allocated yet.

Separately, SRAA-1 atomically assigns family-local `0x0001` values for its
encoding, `GrantVerifierDigestFrame`, `GrantVerifierCore`, that object's schema,
`GrantVerifierDigest` purpose, `UserDevice` grant type, and strict Ed25519-plus-
ML-DSA-65 verifier profile. Those separate registries do not assign or imply
any SRBE, SRAE, SRDS, service-suite, TBS, proof-wrapper, or evidence-purpose
value.

Separately, SRPV-1 atomically assigns family-local `0x0001` values for its
encoding, `ProvisioningIdentityVerifierBundleDigestFrame`,
`ProvisioningIdentityVerifierBundleCore`, that object's schema, the bundle-
digest purpose, the X-Wing KEM public-key profile, and the strict-hybrid
provisioning-auth verifier profile. Those distinct registries assign no full
HPKE/application suite, service-suite, TBS, proof-wrapper, evidence-purpose, or
unrelated SRBE/SRAE/SRAA/SRDS value.

Separately, SRAC-1 assigns its encoding/common semantic-digest frame as
`0x0001`; dependency-order object/purpose values `0x0001..0x0004`; schema
`0x0001` for each object; capability ids `0x0001..0x0005`; and the exact
registry, initial grant, initial account-creation profile, and compact intent
layouts recorded below. It assigns no account-authority evidence, DeviceSet
core, reservation or activation object, transport representation,
HPKE/application suite, or service-suite value.

Coordinated reset, backend `protocol_schema_epoch` fencing, rollout evidence,
and mixed-version migration remain deployment/migration contracts rather than
first-slice SRBE content objects. They enter this inventory only if a later
decision makes some evidence record part of authenticated canonical bytes.

The accepted hybrid signature notation applies only to peer/relationship roles
already inside the candidate SRBE suite:

- **one role proof**: one fixed `HybridSignatureSet`, meaning strict Ed25519 AND
  ML-DSA-65 verification under one logical hybrid keyset; and
- **multiple role proofs**: two or more independently verified
  `HybridSignatureSet` values under different roles, purposes, or keysets.

Backend account/grant authorization remains a separate evidence family. This
inventory does not silently migrate existing grant signatures into the SRBE
hybrid suite or attach SRBE terminal digests to backend records. Each such entry
is labelled as backend authorization evidence until a separate migration and
encoding decision is accepted.

## Classification Rules

The inventory records orthogonal properties rather than forcing every candidate
into one universal wrapper class:

- **canonical representation** — semantic core, HPKE header core, HPKE plaintext
  core, digest aggregate, complete wrapper, mutable state, or transport DTO;
- **placement and observer visibility** — transmitted peer-visible,
  account-private/backend-visible, embedded, reconstructed, backend-private, or
  local-only;
- **protection/evidence** — hash commitment, HPKE, SRBE hybrid role proof,
  backend grant/capability authorization, exact-object digest, or no independent
  end-to-end proof;
- **proof cardinality** — zero, one, fixed multiple, or unresolved, with roles
  and keysets named rather than inferred;
- **prefix ownership** — accepted existing frame, candidate own prefix, embedded
  under its parent, reconstructed only, or unresolved; and
- **size dependency** — fixed primitive overhead, variable payload/collection,
  device-count multiplier, or unresolved cap.

Each entry's `Representation/protection` line is shorthand, not a wire-layout
decision. Placement, visibility, proof, and dependencies are stated separately
where known. Prefix ownership remains open unless the entry or accepted common
building-block section says otherwise. An embedded core may eventually own a
typed prefix for hashing or HPKE use without becoming a standalone authority-
bearing object. A backend row may store a complete canonical object plus mutable
lifecycle metadata; that metadata is not silently added to authenticated bytes.

Private API containers described as not independently end-to-end signed still
require the documented grant, capability, session, and entitlement checks.
That wording means only that transport metadata cannot replace the contained
end-to-end object or backend authorization evidence.

## Accepted Common SRBE Building Blocks

These already accepted structures are part of the census. Listing them here
does not allocate new values:

### SRBE-1 dispatch prefix

- Canonical representation: the accepted fixed 16-octet prefix carrying magic,
  encoding id, frame type, object type, schema version, and exact body length.
- Prefix ownership: it is the prefix mechanism itself; which candidate objects
  own one remains a later classification/layout decision.

### `ObjectDigestFrame`

- Canonical representation: accepted variable-length digest-input frame,
  `frame_type = 0x0001`.
- Protection: full SHA-384 over the frame produces semantic `content_digest`.

### `SignatureTbsFrame`

- Canonical representation: accepted fixed 152-octet TBS frame,
  `frame_type = 0x0002`.
- Protection: both pure Ed25519 and pure ML-DSA-65 sign the identical bytes for
  one logical SRBE role proof.

### `HpkeInfoFrame`

- Canonical representation: accepted fixed 182-octet HPKE key-schedule input,
  `frame_type = 0x0003`.

### `HpkeAadFrame`

- Canonical representation: accepted fixed 72-octet HPKE AAD input,
  `frame_type = 0x0004`.

### `HybridSignatureSet`

- Canonical representation: accepted fixed 3,377-octet Ed25519-then-ML-DSA-65
  component set for exactly one logical SRBE role/keyset proof.
- Boundary: it does not define backend grant authorization or multi-role wrapper
  composition by itself.

### `final_authenticated_object_digest`

- Canonical representation: required terminal 48-octet SHA-384 exact-object
  digest after the complete schema-defined proof suffix.
- Boundary: it identifies exact bytes and does not prove authority. Direct
  object hashing is accepted; `frame_type = 0x0005` remains unassigned.

## Accepted Service-Authority Types And Component Codec

Service-authority evidence is a separate versioned family; it does not inherit
the accepted SRBE relationship-role framing by implication. Per environment,
the offline protocol root is one logical hybrid keyset containing independently
generated Ed25519 and ML-DSA-65 keys. Every `AccountAccessIssuer` generation and
every `ProvisioningChallenger` generation has its own independently generated
hybrid keyset. Raw keys, seeds, derived keys, and components cannot be reused or
swapped across roles, generations, or environments; no component may be derived
from another component or keyset; and logical keysets cannot share or alias a
keyset id.

Each proof signs one identical canonical `ServiceEvidenceTbs` directly with
pure Ed25519 and pure ML-DSA-65, empty provider contexts, and strict `AND`
verification. Ed25519ph, HashML-DSA, application prehashes, and per-algorithm
TBS variants are forbidden. The expected validated state resolves one typed
keyset id and generation atomically to both public keys. Missing, malformed,
duplicated, assigned to the wrong logical algorithm slot, unknown, stale,
mixed-role, mixed-environment,
mixed-keyset, mixed-generation, invalid, or provider-unavailable components
fail the entire proof.

The service family has three distinct semantic types: `ServiceEvidenceTbs`,
`ServiceHybridSignatureComponents`, and `ServiceAuthorityProof`. They are not
aliases for SRBE relationship types. Every eventual canonical
`ServiceEvidenceTbs` must semantically bind accepted `environment_id`, immutable
service-authority suite id, evidence purpose/domain, signer service role and
identity, complete hybrid keyset id/generation, underlying semantic-core object
and schema identity, and the full canonical semantic-core digest. Each value
must equal caller-validated expected state before authority or key lookup.

`ServiceHybridSignatureComponents` is the exact 3,377-octet raw component
block below:

```text
offset  width  field
0       2      Ed25519 component tag = u16 big-endian 0x0001
2       64     raw Ed25519 signature
66      2      ML-DSA-65 component tag = u16 big-endian 0x0002
68      3309   raw ML-DSA-65 signature
3377    0      end of component block
```

There is no count, component length, algorithm selector, option, extension
slot, key metadata, or provider metadata. Tags are fixed assertions, not
negotiation. Wrong length, tag, offset, or order; reverse, duplicate, unknown,
or omitted components; and trailing octets reject. Only this low-level
untrusted fixed-pair parser/serializer may be shared with the relationship
implementation. Service and relationship families retain distinct newtypes,
dispatch, TBS construction, expected context, key lookup, and verification
entry points. The bare component block has no authority.

`ServiceEvidenceTbs` is not the 152-octet SRBE `SignatureTbsFrame`.
`ServiceAuthorityProof` is a distinct service wrapper and inherits no `SRB1`
prefix, relationship wrapper, SRBE terminal digest, or proposed development
`suite_id = 0x8000`. Component algorithm, order, width, or strict-`AND` policy
changes require a new service-authority suite. Exact retry reuses the complete
persisted wrapper bytes.

The currently accepted closed service-evidence purposes/domains/replay
namespaces are offline-root certification, offline-root checkpoint, issuer
enrollment, issuer activation, challenger capability, initial enrollment
challenge issuance, successor single challenge issuance, and planned dual
challenge issuance. A root proof cannot act as an operational issuer/challenger
proof, and no purpose can substitute for another. Future successor,
compromise-recovery, or lifecycle evidence requires a new reviewed non-
substitutable purpose/domain/replay namespace. Exact retry reuses the complete
persisted proof bytes because ML-DSA-65 may be randomized.

Signature validity alone does not establish current authority. The pinned
environment root and accepted certification, checkpoint, freshness,
revocation, overlap, role, keyset, and generation state remain mandatory. This
is hybrid post-quantum authentication, not organizational independence; the
same-operator and challenger-collusion limitations remain.

The algorithm/composition, semantic type separation, low-level component codec,
and SRAE-1 framing are closed. SRAE-1 begins with an exact 16-octet prefix:
ASCII `SRAE`; unsigned big-endian `u16` service encoding, frame, underlying-core
object, and underlying-core schema values; then unsigned big-endian `u32` exact
body length. Stable encoding `0x0001` identifies SRAE-1. Stable frame `0x0001`
identifies `ServiceSemanticCoreDigestFrame`; stable frame `0x0002` identifies
`ServiceEvidenceTbs`; stable frame `0x0003` identifies
`ServiceAuthorityProof`. The prefix describes the underlying core. Strict lengths,
schema caps before allocation, separate registries/newtypes/dispatch/builders,
and distinct service expected-context and verifier entry points are mandatory.

`ServiceSemanticCoreDigestFrame` is exactly `22 + n` octets: the prefix carries
`body_length = 6 + n`, followed at offset `16` by unsigned big-endian `u16`
digest purpose, at offset `18` by unsigned big-endian `u32 core_length = n`,
and at offset `22` by the exact canonical core. Full SHA-384 covers the complete
frame. It contains no suite id, self-digest, later TBS, signature, wrapper, or
outer digest. Core identity is therefore suite-independent while the signed TBS
binds the suite.

`ServiceEvidenceTbs` is exactly 174 octets: the prefix has `body_length = 158`
and names the digested core; offsets `16`, `18`, and `20` are unsigned big-
endian `u16` suite, evidence-purpose, and signer-role values; offsets `22`,
`54`, and `86` are distinct typed 32-octet `EnvironmentId`, role-specific signer
identity, and hybrid-keyset id values; offset `118` is unsigned big-endian `u64`
keyset generation; and offset `126` is the full 48-octet semantic-core digest.
Both pure signatures cover the identical complete TBS directly with empty
contexts and strict `AND` verification.

The typed 32-octet ids are immutable and all-zero-invalid. The human profile
environment string remains a label; protocol `EnvironmentId` is separate and
is not ad-hoc derived from an endpoint, label, or root fingerprint. Stable role
assignments are `0x0001 OfflineProtocolRoot`, `0x0002 AccountAccessIssuer`, and
`0x0003 ProvisioningChallenger`.

Evidence purpose is the indivisible signature domain and replay-ledger-class
selector; the purpose-specific typed operation id remains in the semantic core.
There is no separate TBS domain, replay namespace, verification policy,
protocol/version, component selector, or duplicate object/schema. Each exact
schema closes the legal `core object/schema × digest purpose × evidence purpose
× signer role` mapping. Every current evidence purpose receives a corresponding
distinct digest purpose, but no permanent core object/schema, digest-purpose,
or evidence-purpose number is assigned before its exact schema and complete
legal tuple are accepted. The required values are then allocated atomically for
that schema, without waiting for a whole-service census batch.

The `u16` service-suite field is fixed, but the numeric service suite remains
unassigned; proposed relationship development value `0x8000` is not activated
for service use. The schema-body/reference profile, first exact initial
provisioning-challenge issuance core, and exact outer-proof construction below
are accepted. The lifecycle/custody profile and exact online service-key
certificate and service-authority checkpoint cores below are also accepted,
along with the client-approved timing/clock/retained-lineage policy. Service-key
successor evidence, policy/profile encoding, profile-fingerprint encoding,
vectors, provider assurance, and platform evidence remain open.

## Accepted SRAE Semantic-Core And Reference Profile

SRAE semantic cores are schema-body-only business semantics. The SRAE prefix
and `ServiceEvidenceTbs` exclusively own core object/schema, `EnvironmentId`,
service suite, signer role/identity, and signer keyset/generation. A core does
not duplicate those signer-context fields. A distinct identity or keyset that
is the subject of the business operation may remain only under an explicit
`subject_*` field name.

Every account-scoped operational core directly contains a typed 32-octet
`AccountId`; all-zero is invalid. It must match every referenced request,
capability, or `DeviceSet` object's account scope. Transitive-only account
scoping is forbidden.

Cross-core references carry the full 48-octet SRAE semantic-core digest, not
randomized outer-proof bytes. The digest is identity only, never authority.
Acceptance separately locates or resolves and verifies an accepted
`ServiceAuthorityProof` for the exact referenced core digest under the expected
environment, purpose, signer role and identity, keyset/generation,
certificate/checkpoint, freshness/revocation, and replay state. A referenced
digest cannot select unrestricted key lookup or advance state. Exact proof-byte
retry/audit identity may later use a separate outer-proof digest/reference, but
semantic dependencies do not depend on randomized ML-DSA proof bytes.

SRAE uses these physical primitives in its own semantic namespace, sharing
only low-level codec shape rather than SRBE registries or types:

- typed ids and nonces: 32 raw octets, all-zero invalid;
- digests: full 48-octet SHA-384;
- revisions, generations, and counters: unsigned big-endian `u64`;
- timestamps: unsigned big-endian `u64` POSIX milliseconds; and
- options and unions: explicit unsigned big-endian `u16` discriminator.

Timestamp trust source, TTL, allowed skew, retry-after-expiry, and replay-
retention behavior remain later per-schema lifecycle semantics. Permanent core-
object, core-schema, digest-purpose, and evidence-purpose numbers remain
unassigned until an exact schema closes, except for the first exact tuple below;
each tuple is allocated atomically with its accepted legal mapping. This
profile changes no suite, outer-wrapper, SRBE, or backend value.

## Exact Initial Provisioning-Challenge Issuance Core

`ProvisioningIdentityPossessionChallengeIssuanceCore` is an account-scoped,
body-only SRAE semantic core with this exact 264-octet body:

```text
offset  width  field
0       32     account_id: typed AccountId
32      48     enrollment_request_content_digest:
                   typed ProvisioningIdentityEnrollmentRequestContentDigest
80      32     challenge_id: typed ChallengeId
112     48     challenge_envelope_digest:
                   typed ProvisioningIdentityPossessionChallengeEnvelopeDigest
160     48     challenger_capability_core_digest:
                   typed ChallengerCapabilityCoreDigest
208     48     device_set_head_digest: typed DeviceSetHeadDigest
256     8      expires_at: u64 POSIX milliseconds
264            end
```

The ids are distinct typed 32-octet values and reject all-zero. Every digest is
a distinct typed full 48-octet SHA-384 value. The digest frame therefore has
`semantic_core_length = 264`, prefix `body_length = 270`, and complete length
286 octets. Any other core length rejects before allocation.

`challenge_id` is the sole replay, idempotency, and HPKE operation id. The core
has no enrollment id, expected revision, `issued_at`, issuance nonce, or second
issuance operation id. Enrollment identity and revision come from the exact
authenticated request and head; issuer-provided `issued_at` is not a trusted
clock.

`device_set_head_digest` is a typed nonzero current-head identity and must
byte-equal the caller-expected authenticated current `DeviceSetGenesis` digest
at revision zero or `DeviceSetLink` digest at a later revision. There is no
absent/zero head. An uninitialized account uses a separate bootstrap. Exact
SRDS framing and the later Genesis tuple/layout are accepted below. The Link
tuple/layout and this existing-account branch's remaining referenced schemas
remain required before vectors or implementation.

The replay ledger key is
`EnvironmentId × InitialEnrollmentChallengeIssuance × ChallengeId`; its record
binds the exact account, core digest, persisted full proof bytes, signer tuple,
and outcome. Reserve and persist before delivery. Exact retry returns stored
bytes; changed reuse conflicts and quarantines. Retain the terminal record until
the dependent response or activation cannot mutate; its exact retention and
cleanup horizons are fixed by the accepted policy below.

Acceptance directly checks account equality across request, capability, and
head; recomputes or resolves every exact typed request, envelope, capability,
and head digest; checks the envelope/header bindings to request digest,
challenge id, capability-core digest, and expiry; checks that the header's
expected predecessor-link/revision state is consistent with the caller-resolved
authenticated current head identified by the issuance core's
`device_set_head_digest`; separately verifies the capability proof under the
expected capability purpose,
environment, challenger signer tuple, certificate/checkpoint, freshness,
revocation, and replay state; separately authenticates the issuance proof before
Base-mode HPKE opening; requires the head current at persistence and activation; and
checks expiry under the accepted trusted clock/TTL/skew policies below and
within the capability validity interval. Digests are identity only, never authority, and
cannot select unrestricted key lookup or state advancement.

The permanent legal tuple is allocated atomically:

- `service_core_object_type = 0x0001` —
  `ProvisioningIdentityPossessionChallengeIssuanceCore`;
- that object's `service_core_schema_version = 0x0001` — this exact 264-octet
  body;
- `service_digest_purpose = 0x0001` —
  `InitialEnrollmentChallengeIssuanceCoreDigest`;
- `service_evidence_purpose = 0x0001` —
  `InitialEnrollmentChallengeIssuance`; and
- legal signer role: already assigned `ProvisioningChallenger = 0x0003`.

These registries are independent; their repeated number implies no equivalence
or ordering and assigns nothing else. The service suite remains unassigned;
SRBE and backend registry values remain unchanged. Downstream exact
header work must use `challenger_capability_core_digest`; downstream semantic
references use the issuance core digest, not randomized proof bytes. Those
downstream layouts remain non-exact/open.

## Exact ServiceAuthorityProof Wrapper And Reference Behavior

Stable `service_frame_type = 0x0003` identifies `ServiceAuthorityProof`; this is
the only new numeric allocation at this gate. The wrapper is exactly 3,567
octets:

```text
offset  width  field
0       16     SRAE-1 prefix: encoding 0x0001, frame 0x0003,
                   underlying core object/schema, body_length = 3551
16      174    exact ServiceEvidenceTbs
190     3377   exact ServiceHybridSignatureComponents
3567           end
```

Outer and nested prefixes must match SRAE encoding and underlying core
object/schema. The nested TBS prefix is frame `0x0002` with `body_length = 158`.
The exact total is enforced as the cap before allocation. The wrapper contains
no semantic core; no redundant core/TBS/proof/component lengths or counts;
no carrier/mode, duplicated signer context, extensions, lifecycle metadata,
routing hints, or terminal digest.

The distinct typed full 48-octet exact-wrapper identity is
`ServiceAuthorityProofDigest = SHA-384(exact 3567 wrapper octets)`; the complete
48-octet output is never appended. The typed SRAE prefix supplies context, so
no digest-purpose or additional frame is allocated. It serves only
immutable lookup, exact retry, audit, deduplication, and caching. It is never
semantic identity, authority, key selection, or a state head.

At the verifier boundary the proof is always the complete canonical wrapper.
Initial challenge issuance requires inline delivery and proof authentication
before Base-mode HPKE open. A later parent schema may instead fix one typed
immutable proof reference, but there is no universal inline/reference carrier
or discriminator. Immutable resolution is scoped by caller-expected
`EnvironmentId × ServiceAuthorityProofDigest`, yields one write-once exact
wrapper, recomputes its digest before parse, and invokes the identical verifier.
Indexes and derived metadata are untrusted; redirects, latest/fallback aliases,
search by core, downgrade, substitution, re-signing, and HPKE open after missing
or mismatched resolution are forbidden. Semantic dependencies continue to use
semantic-core digests, never proof digests or bytes. Certificate, checkpoint,
and capability parent schemas choose their own later delivery form.

Verification checks the outer/reference digest; exact prefix, lengths,
object/schema, TBS, and component layout; every caller-expected TBS context
before key lookup; separately resolved semantic-core digest reconstruction;
exact expected-TBS byte equality; current lifecycle/keyset authority; both
signatures in strict `AND` mode; and replay/current state before advancement.

The signer reserves the operation and atomically persists one exact wrapper,
digest, and replay tuple before emission. A CAS loser or differently randomized
proof is never emitted and conflicts/quarantines if observed. Retries return
the stored bytes and receivers pin its digest. Current lifecycle authority is
re-evaluated on every use rather than inferred from cached signature validity.
Direct same-TBS component signing permits recombination if multiple valid
wrappers for one TBS escape; the outer digest detects changed exact bytes but
does not prevent mixing. Atomic single-emission canonicalization is mandatory
unless a future decision reopens the accepted composition.

## Accepted Service-Authority Lifecycle And Custody Profile

An immutable root-signed online service-key certificate binds one candidate
online role, logical identity, and complete hybrid keyset generation. It is
operationally inert unless its exact semantic-core identity is present in the
locally adopted root-signed checkpoint. Certificate validity is necessary but
insufficient.

Root certification/checkpoint verification resolves the expected root tuple
directly from the selected profile's pinned descriptor, requires the legal
root purpose, and does not require certificate/checkpoint membership. Root
proofs remain non-operational. Issuer/challenger verification instead requires
the exact verified root certificate and current membership of that certificate
core in the locally adopted checkpoint.

The short-lived, monotonically chained checkpoint is the complete current
authority set. The first slice has exactly one active logical identity and one
active generation for each of `AccountAccessIssuer` and
`ProvisioningChallenger`. Routine and emergency rotation atomically replace
that complete set with zero authority overlap per locally adopted checkpoint,
not a globally simultaneous cutover. Every adoptable checkpoint interval is
contained within every active certificate interval. Once the successor is adopted,
old-generation retries and state advancement reject; incomplete operations
restart under fresh operation/replay/idempotency identities. Withholding a
successor from a client on an unexpired predecessor remains a stale or split-
view residual until expiry under the accepted trusted-clock/skew policy below.
If a complete successor with both
required roles is unavailable, none is issued: the predecessor expires and new
service-authorized mutations stop. A zero-role checkpoint or retaining a
suspected key is not an accepted first-slice recovery mechanism.

Protected client state high-water-pins checkpoint sequence, semantic-core
digest, exact proof identity, validity, predecessor, and both role identity/
generation bindings. Rollback, equivocation, wrong predecessor, conflicting
successor, gap, or role-generation conflict fails closed and quarantines;
missing chain elements are fetched and validated before adoption. Fresh/reset
clients cannot detect a hidden newer unexpired checkpoint without out-of-scope
transparency or independent witnesses.

Checkpoint expiry blocks new service-authorized login/provisioning mutations,
not independent local or relationship messaging. There is no global-latest,
instant-revocation, tamper-proof-time, key-erasure, isolated-fork-detection, or
accepted-mutation-rollback claim.

The root stays offline except scheduled or emergency ceremonies. Future
checkpoint batches are not pre-signed, and root custody/backups/ceremony
ledgers retain the exact current head plus exact single-emission artifacts. An
identical restored root backup may resume only after exact head reconciliation.
Issuer and challenger private keys MUST use separate isolated role signers.
Key bytes exist only in dedicated signer protected memory or an exact-suite
external signing device; general backend processes receive only typed signing
requests/results. Keys never enter SpacetimeDB, application configuration/
storage, or general backend processes;
this does not permit server custody of user/device/relationship secrets.

Offline-root replacement always invokes explicit server-profile re-trust under
the same-environment hard-conflict rule. A compromised root has no in-band
self-healing authority.

This lifecycle profile assigns no numeric value by itself. The exact certificate
and checkpoint cores and their separate client-approved timing policy are
accepted below.

## Exact Online Service-Key Certificate Core

`OnlineServiceKeyCertificateCore` is a body-only SRAE semantic core with this
exact 2,108-octet body:

```text
offset  width  field
0       32     certificate_id: typed CertificateId
32      2      subject_service_role: u16
34      2      subject_service_suite_id: u16
36      32     subject_service_identity_id: typed role-specific identity id
68      32     subject_hybrid_keyset_id: typed ServiceHybridKeysetId
100     8      subject_keyset_generation: u64 big-endian
108     32     subject_ed25519_public_key: raw Ed25519 public key
140     1952   subject_ml_dsa_65_public_key: raw ML-DSA-65 public key
2092    8      not_before: u64 big-endian POSIX milliseconds
2100    8      not_after: u64 big-endian POSIX milliseconds
2108           end
```

The three ids are typed and all-zero-invalid. The role is exactly
`AccountAccessIssuer = 0x0002` or `ProvisioningChallenger = 0x0003`, never
`OfflineProtocolRoot`; the subject identity id uses the corresponding role-
specific type. `subject_service_suite_id` is a distinct subject field and must
equal the accepted first-slice service suite in the certificate proof, while
the numeric suite remains unassigned. Generation starts at 1 and cannot wrap
or be reused.

The embedded keys occupy strict Ed25519 and ML-DSA-65 slots and form one
indivisible hybrid keyset. Validated state binds the exact keys to the subject
identity, keyset id, and generation; a hash-derived keyset id is forbidden.
`not_before < not_after`; the accepted interval ceiling, trusted-clock, and
permitted-skew rules are below. The certificate is inert without current checkpoint
membership, and every checkpoint interval naming it is contained within its
certificate interval.

The semantic-core digest frame has `semantic_core_length = 2108`, prefix
`body_length = 2114`, and exact total length 2,130 octets. The root
`ServiceAuthorityProof` remains the separate existing 3,567-octet wrapper and
is never concatenated with the core into a generic artifact. Checkpoints later
reference the certificate semantic-core digest, never randomized proof bytes or
the proof digest.

`certificate_id` is the sole root-certification replay and idempotency identity.
The ledger key is
`EnvironmentId × OfflineRootOnlineServiceKeyCertification × CertificateId` and
binds the exact core digest, subject tuple, persisted proof bytes and digest,
root signer tuple, and outcome. Reserve and persist before emission. Exact retry
returns the stored artifact; changed reuse conflicts and quarantines. The
retained-lineage rule below gives this record no automatic TTL while the
lineage remains trusted.

The permanent legal tuple is allocated atomically:

- `service_core_object_type = 0x0002` —
  `OnlineServiceKeyCertificateCore`;
- that object's `service_core_schema_version = 0x0001` — this exact 2,108-octet
  body;
- `service_digest_purpose = 0x0002` —
  `OnlineServiceKeyCertificateCoreDigest`;
- `service_evidence_purpose = 0x0002` —
  `OfflineRootOnlineServiceKeyCertification`; and
- legal signer role: already assigned `OfflineProtocolRoot = 0x0001`, resolved
  directly from the pinned profile without certificate/checkpoint membership.

These are independent registries. Repeated numbers imply nothing else and
allocate no suite, frame, checkpoint, SRBE, or backend value. Focused
adversarial review returned `SHIP`, with no pending or rejected finding. The
accepted checkpoint-core gate follows.

## Exact Online Service-Authority Checkpoint Core

`OnlineServiceAuthorityCheckpointCore` is a body-only SRAE semantic core with
the following exact common bytes and schema-local predecessor variants:

```text
offset  width  field
0       32     checkpoint_id: typed CheckpointId
32      8      checkpoint_sequence: u64 big-endian
40      8      not_before: u64 big-endian POSIX milliseconds
48      8      not_after: u64 big-endian POSIX milliseconds
56      48     account_access_issuer_certificate_core_digest:
                   typed AccountAccessIssuerCertificateCoreDigest
104     48     provisioning_challenger_certificate_core_digest:
                   typed ProvisioningChallengerCertificateCoreDigest
152     2      predecessor_variant: u16 big-endian

Genesis variant 0x0001:
154            end

Successor variant 0x0002:
154     48     predecessor_checkpoint_core_digest:
                   typed OnlineServiceAuthorityCheckpointCoreDigest
202            end
```

Genesis has exact core length 154 octets, digest-frame `body_length = 160`, and
exact frame length 176 octets. Successor has exact core length 202 octets,
digest-frame `body_length = 208`, and exact frame length 224 octets. Variant
values are local to this schema, not global service allocations. Unknown
variants, variant/length mismatch, missing or extra predecessor bytes, and
trailing octets reject.

`CheckpointId` is typed and all-zero-invalid; `checkpoint_id` is the sole
replay/idempotency identity. Sequence is `1..2^64-1`, cannot wrap, and advances
exactly by one. Genesis is sequence 1, has no predecessor, requires no existing
head, and is unique per exact trust lineage. Successor is sequence greater than
1 and references the exact locally and ceremony-pinned predecessor semantic-
core digest, with unchanged exact predecessor proof identity retained in
protected state and the ceremony ledger.

The exact trust lineage is caller-expected
`EnvironmentId × service_authority_suite_id × OfflineProtocolRoot`
identity/keyset/generation from the TBS and pinned profile; the core does not
duplicate signer context. Root replacement requires explicit profile re-trust,
and suite migration requires a separately reviewed transition. Neither joins
the old lineage.

The root ceremony atomically compare-and-sets the exact lineage head as core
digest plus exact proof identity. The replay key is
`lineage × OfflineRootOnlineServiceAuthorityCheckpoint × CheckpointId`, with
uniqueness also covering sequence and predecessor. The exact core, proof
wrapper/digest, root tuple, complete role-member resolution, outcome, and
advanced head are persisted before emission. Exact retry returns stored exact
bytes. Changed reuse, a compare-and-set loser, second Genesis, sibling, or same-
sequence successor emits nothing and quarantines. An identical restored root
backup reconciles the exact core-and-proof head, not only sequence.

The two fixed certificate slots are the complete authority set. Each resolves
an exact reviewed online certificate core/proof under the identical lineage and
suite, with exact field-role match and a certificate interval containing the
checkpoint interval. Certificate ids and cross-role identities/keysets are
distinct and non-aliased. A successor retains each exact certificate-core
digest or activates a fresh, never-before-active subject keyset/generation.
Different certificate bytes for the same subject identity/keyset/generation and
retired certificate/subject-tuple reappearance reject. Emergency rotation may
retain the uncompromised role's exact certificate while replacing the other.

`not_before < not_after`; validity is half-open `[not_before, not_after)`.
Overlapping predecessor/successor intervals are allowed, but only the locally
adopted checkpoint authorizes and adoption immediately retires the predecessor.
A gap is fail-closed unavailability. A future checkpoint may be retained but
cannot authorize before validity; an expired checkpoint cannot authorize new
mutations, though an expired intermediate may be structurally verified to
rebuild the chain. The accepted timing, trusted-clock, permitted-skew, and
retained-lineage rules follow this core.

Protected client high-water state is keyed by exact lineage and pins checkpoint
id, sequence, core digest, exact proof digest, interval, predecessor variant/
digest, both certificate-core digests, and resolved role identity/keyset/
generation. Genesis requires no head. Lower sequence, same-sequence different
core/proof, gap, wrong predecessor, sibling, lineage mismatch, or retired-
generation reappearance rejects and quarantines. Certificate and predecessor
references are semantic-core digests only; proof identities remain separate
protected-state/ceremony-ledger bindings. Hidden successors, fresh-client
isolated forks, global-latest, and transparency remain accepted residuals or
nonclaims.

The permanent legal tuple is allocated atomically:

- `service_core_object_type = 0x0003` —
  `OnlineServiceAuthorityCheckpointCore`;
- that object's `service_core_schema_version = 0x0001` — the exact variant
  bodies above;
- `service_digest_purpose = 0x0003` —
  `OnlineServiceAuthorityCheckpointCoreDigest`;
- `service_evidence_purpose = 0x0003` —
  `OfflineRootOnlineServiceAuthorityCheckpoint`; and
- legal signer role: already assigned `OfflineProtocolRoot = 0x0001`, resolved
  directly from the pinned profile without certificate/checkpoint membership.

The registries are independent. Repeated numeric values imply no equivalence
and allocate no service suite, frame, certificate, SRBE, backend, or timing-
policy wire value. Focused adversarial review returned `SHIP`, with no pending
or rejected finding. The numeric service suite remains unassigned.

## Accepted Service-Authority Timing, Clock, And Retained-Lineage Policy

The official first-slice client-approved trust policy uses a 180-day
certificate default/maximum (`C = 15,552,000,000 ms`), a 14-day checkpoint
default/maximum (`P = 1,209,600,000 ms`), a normal day-seven successor target
(`R = 604,800,000 ms` after predecessor `not_before`), and five-minute
permitted skew (`S = 300,000 ms`). A profile may select shorter intervals, an
earlier target, and skew from zero through `Smax = 300,000 ms`. A shorter
checkpoint requires an earlier target with adequate maintenance margin, and
every configured target satisfies checked `0 <= R_profile < P_profile`.

These are pinned client policy, not SRAE/SRBE fields, tags, profile encoding,
suite assignment, runtime negotiation, or backend controls. The server cannot
raise them. Any looser policy requires a separately reviewed successor trust/
security policy and explicit client profile re-trust; ordinary configuration
may only be stricter. The publication target is monitoring/ceremony policy,
not wire validity, pre-signed-batch permission, or global-adoption evidence.

Certificate turnover uses fresh role keysets/generations and new certificates,
never same-tuple reissuance. It begins no later than configured checkpoint
maximum plus normal publication-target margin before certificate expiry:
officially 21 days (`1,814,400,000 ms`). Raw checkpoint intervals remain
inside both raw certificate intervals without skew.

Per exact profile/environment/root lineage, protected client state keeps clock
floor `F`. Process initialization samples platform UTC `W0` and monotonic `M0`,
fails distinctly as `clock_untrusted` when checked `W0 + S < F`, and otherwise
sets `A = max(W0, F)`. Each authority decision samples UTC `W` and monotonic
`M`, fails on overflow/discontinuity or checked `W + S < F`, and otherwise
uses:

```text
effective_now = max(W, F, A + monotonic_elapsed(M0, M))
```

The monotonic anchor lasts only for the process instance and creates no
durable/suspend/tamper-proof claim. Platform UTC is the first-slice time trust
assumption. Backend/API time is advisory and cannot affect floor or validity.
Fresh/reset clients and stale whole-device restores lack lost prior floor/high-
water knowledge; that limitation remains accepted.

No authority decision runs while `clock_untrusted`. Recovery freshly samples
UTC `Wr` and monotonic `Mr`; only checked `Wr + S >= F` atomically sets
`A = max(Wr, F)`, replaces `M0` with `Mr`, and exits the state. Failure or
overflow changes neither state nor floor. Process reinitialization uses the
same transition.

The active checkpoint and every named certificate independently require:

```text
effective_now + S >= not_before
effective_now - S < not_after
```

Before freshness validation, checked raw duration MUST satisfy
`0 < not_after - not_before <= C_profile` for each certificate and
`0 < not_after - not_before <= P_profile` for the checkpoint; violations
reject. Arithmetic is checked. Exactly `S` early is accepted; exactly `S` late is
rejected. With official skew, a maximum encoded 14-day checkpoint can have a
14-day-and-10-minute skew-expanded acceptance span; 14 days is not an exact
exposure ceiling. Certificates expand similarly but remain inert without a
checkpoint. Skew never changes raw interval containment.

Successful checkpoint adoption or service-authorized action atomically commits
`F' = max(F, effective_now)` with its high-water/action result; no success is
reported without that commit. Failures, including far-future expiry failures,
do not ratchet. A clock later returning within floor tolerance can unblock when
the chain validates. A successful forward-clock ratchet requires waiting for
real time or explicit destructive profile deletion/re-trust with fresh-client
rollback risk; ordinary repair is not a clock-reset button.

One successor is published by target. A miss may recover before expiry. After
expiry, login/provisioning remains fail-closed until the exact next sequence
references the expired head and is issued, distributed, valid, and adopted;
independent messaging continues.

Every root ceremony exports exact cores, proof bytes/digests, replay outcomes,
head, and retired certificate/keyset tombstones. Root restore reconciles the
complete retained lineage; missing/conflicting state freezes it for explicit
root re-trust. Controlled client backup import monotonically merges the highest
compatible checkpoint, maximum floor, and union of retired tuples without
replacing newer state.

Exact root certificate/checkpoint artifacts, digests, replay outcomes, heads,
and retired tombstones have no automatic TTL for the full trusted-lineage
lifetime. Changed `CertificateId`/`CheckpointId` reuse conflicts for that
lifetime. Clients retain high-water/floor/retired state until explicit profile
deletion/re-trust. Expired artifacts remain available for audit, exact retry,
and structural reconstruction but never authorize. This is not user-message or
readable-history retention. Focused timing-policy adversarial review returned
`SHIP`, with no pending or rejected finding.

## Accepted Initial Challenge TTL And Operational Replay Policy

This section applies only to the accepted existing-account enrollment ceremony
whose exact 264-octet issuance core requires a nonzero current DeviceSet head.
Its existing `ChallengeId`, lease, retry, abort, expiry, drift, and fresh-
ceremony rules neither govern nor allocate the fresh-bootstrap challenger
identity/topology. Fresh bootstrap follows the separate single-candidate gate
below and still needs its own exact schema.

The official initial `ProvisioningIdentityPossessionChallenge` TTL is the
default and client/server ceiling `T = 600,000 ms`, exactly ten minutes.
Profiles/deployments may choose only checked `0 < T_profile <= 600,000` under
this policy. A longer
value requires a separately reviewed successor trust/security policy and
explicit client profile re-trust. No wire/profile/suite/registry value or
negotiation is allocated, and the numeric service suite remains unassigned.

Challenger, issuer, final-CAS, and cleanup decisions share one environment-
scoped linearizable backend time authority ordered with replay/account CAS
state. Each transaction locks protected floor `BF`, samples trusted UTC `WB`,
fails `backend_clock_untrusted` when checked `WB + S < BF`, otherwise uses
`B = max(WB, BF)`, and atomically persists `BF' = max(BF, B)` with success.
Client time is forbidden as input. Backend active checks use checked
`B - S < expires_at`; cleanup uses the same ordered `B`. Clock failure freezes
issuance, activation, and cleanup, and a node cannot accept below a cleanup
node's committed floor.

Before reservation the challenger authenticates/validates the preliminary
authorization, request, head, policy, and exact challenger capability,
including its required policy binding and its signer's current service
identity/keyset/generation, certificate, and adopted checkpoint. It reserves
the operation, records `C = B`, and fixes
`expires_at = min(checked C + T_profile, preliminary enrollment authorization
expiry, challenger capability expiry)`. It then durably persists the exact
challenge and issuance proof before delivery. `C` is private operational
metadata, not trusted wire `issued_at`; a `ChallengeId` is never extended or
assigned a later expiry.

Initial receipt and every use with accepted `effective_now = N` and skew `S`
require checked `N - S < expires_at`; initial receipt also requires
`expires_at <= N + T_profile + S`. Exactly `S` late rejects. Far-future expiry,
overflow, or any failed predicate rejects without a clock-floor ratchet. The
remaining cap proves no original age because the core has no trusted issue
time. Official `T = 10m`, `S = 5m` allows honest actionability up to 15 minutes
and recipient-only first-observation evidence up to `T + 2S = 20m`; ten minutes
is not an exact exposure ceiling.

Receipt, response acceptance, final proof issuance, and final activation CAS
independently recheck challenge, preliminary/final authorization, capability,
head, policy, expiry, and currentness. Final activation authorization expires
no later than challenge and preliminary authorization. Nothing extends another
artifact; request/head/policy drift requires a fresh existing-account enrollment
ceremony and fresh existing-account identities.

Reservation uses a fenced `reserved_unemitted` lease with backend operational
default `60,000 ms`. Reservation records a fresh fence generation and checked
`lease_expires_at = B + 60,000`. Only the current matching fence with checked
`B < lease_expires_at` may complete the exact durably committed unemitted
artifact. One linearizable CAS chooses `reserved_unemitted -> issued` or, at
`B >= lease_expires_at`, `reserved_unemitted -> aborted_before_emit`; stale
workers cannot commit/emit, and abort requires a fresh existing-account
enrollment challenge id. Emission
before durable commit is forbidden. Unauthenticated garbage does not consume a typed
challenge; abuse/observability controls are separate operational policy. A
persisted/deduplicated response mutates no account state. Only final activation
CAS atomically consumes challenge/one-use authorizations and mutates the grant,
DeviceSet, security event, binding, reachability, and terminal result. CAS
failure mutates no account state, though it may terminalize the attempt.

Clients persist exact envelope/proof/response bytes before send and retry only
those bytes/ids. After active validation, checked
`usable_remaining = expires_at - (N - S)` must be at least `120,000 ms` to
begin or continue expensive response/activation; equality is permitted. This
is liveness advice only and replaces no authority/expiry check. Otherwise the
client obtains a fresh existing-account enrollment challenge. Restart resumes
an exact persisted valid attempt; offline expiry requires a fresh existing-
account enrollment challenge. A protected proposed
keyset/request may be reused only when request/head/policy are unchanged. No old expiry extension or
re-signing is legal.

Retention uses checked arithmetic from `expires_at`, never cleans before
`mutation_impossible_at = checked expires_at + S`, and never cleans while a dependent
CAS can mutate. All deadlines are computed before emission; overflow rejects
with no emission, while restored invalid/overflow deadlines freeze and retain
indefinitely pending repair. Nonterminal states terminalize before TTL cleanup. Minimum
horizons, which ordinary configuration may lengthen but not shorten, apply
independently to every typed issuer/challenger replay record in this initial
ceremony:

- exact ordinary terminal failure/rejected/expired/stale/aborted bytes through
  `expires_at + 86,400,000 ms` (24 hours);
- every exact authenticated success input/output byte needed to recognize a
  retry and return its stored terminal result through
  `expires_at + 604,800,000 ms` (seven days); and
- a backend-private state-dependent compact typed tombstone for every terminal
  category through
  `expires_at + 15,552,000,000 ms` (180 days), binding environment, purpose,
  operation id, outcome, and tagged-present/absent authenticated-bytes digest,
  signer tuple, and result digest. Success requires all present;
  `aborted_before_emit` requires all absent; other outcomes retain each value
  actually constructed/verified and an absent result marker when needed. These
  markers allocate no wire value.

Genuine id-reuse/proof-conflict/quarantine compact tombstones have no automatic
TTL while the account/profile exists. Exact conflicts remain encrypted/private
for at least 180 days or through reviewed incident resolution, whichever is
later. Repeated conflict submissions aggregate without extending retention or
creating unbounded rows. These are not message/history, security-event,
DeviceSet, or root-lineage retention rules.

After expiry, an authenticated exact retry may return stored terminal success
only when activation committed while all predicates were valid. It is
non-mutating result recovery with no new authority, revalidation, side effect,
or state advance. Otherwise the attempt terminalizes expired and requires a
fresh full existing-account enrollment ceremony/operation identity set, subject
only to unchanged protected
keyset/request reuse.

Full-byte GC requires protected authoritative time beyond the horizon, a
terminal record, no CAS lease/outbox/dependency/exact-result reference, and a
durably replicated compact tombstone. Deadlines never shorten, unresolved
conflicts never auto-delete, and sensitive full material deletes first when
allowed.

Replay ledgers/exact emitted artifacts/results and authoritative CAS account
state are one backend-private backup/PITR reconciliation unit. Monotonic restore
merge uses exact environment/purpose/operation id: terminal dominates
nonterminal; matching records keep the later deadline/result; digest/outcome
mismatch quarantines; expired restored nonterminal state terminalizes; and old
backup cannot erase tombstones, shorten retention, reopen operations, lower
floors, or overwrite activation. Missing live dependencies freeze the ceremony
for fresh existing-account enrollment identities. If account state proves activation but success is
missing, reconstruct only a non-mutating success tombstone/reference from the
exact DeviceSet/security event; otherwise freeze provisioning for explicit
repair and never treat the id as unused. A terminal-success row without
matching account/DeviceSet/security-event commit evidence also quarantines and
freezes; it cannot be returned, mutate, or make the id appear unused. Recovery
requires bidirectional commit evidence.

Focused challenge/replay adversarial review returned `SHIP`, with no pending or
rejected finding. The accepted SRDS-1 framing boundary follows; exact DeviceSet
schemas remain open.

## Accepted SRDS-1 DeviceSet Semantic-Digest Family

SRDS-1 is limited to DeviceSet state and DeviceSet mutation semantic cores. Its
exact `DeviceSetSemanticDigestFrame` is:

```text
offset  width  field
0       4      magic: ASCII `SRDS` = 53 52 44 53 hex
4       2      device_set_encoding_id: u16 big-endian = 0x0001
6       2      device_set_frame_type: u16 big-endian = 0x0001
8       2      core_object_type: u16 big-endian
10      2      core_schema_version: u16 big-endian
12      4      body_length: u32 big-endian = 6 + core_length
16      2      digest_purpose: u16 big-endian
18      4      core_length: u32 big-endian = n
22      n      exact canonical DeviceSet semantic-core bytes
22+n           end
```

The prefix is exactly 16 octets; the body is exactly
`digest_purpose || core_length || core`; and the complete digest input is
exactly `22 + n` octets. `DeviceSet semantic digest` is full 48-octet SHA-384
over every frame octet. Checked arithmetic is mandatory. Parsing verifies the
magic, encoding/frame ids, caller-expected object/schema/purpose, equality of
the body/core/available lengths, the schema-specific cap before attacker-
controlled allocation, canonical core parsing, and no trailing bytes.

The frame has no suite id, proof bytes or digest, signer/actor context,
environment/account duplicate outside the schema core, algorithm selector,
extension, option, or negotiation. Suite omission deliberately keeps semantic-
head identity stable across separately reviewed external authorization-proof
suite migration. The digest is identity only, never authority: acceptance
separately resolves and verifies the complete current-grant or account-access
proof under caller-expected current suite, policy, actor, and capability, and
retains exact proof identity beside the semantic head in CAS/audit/replay
state. Another suite never silently reauthorizes the digest.

SRDS has separate registries, newtypes, builders, parsers, and verifier paths
from suite-bound SRBE relationship/application framing and service-specific
SRAE. Only strict low-level binary primitives and SHA-384 implementation may be
shared. Incompatible future encoding/hash/frame semantics require a new
family/version/frame and an explicit reviewed bridge or migration; existing
bytes are never reinterpreted.

Only `device_set_encoding_id = 0x0001` and
`device_set_frame_type = 0x0001` are allocated, in new distinct registries.
No Genesis/Link object, schema, digest purpose, mutation class, exact layout,
suite, service, or SRBE value was allocated by this framing gate. The later
exact gate accepts Genesis object/schema/purpose and layout; Link remains open.
`DeviceSetHeadDigest` is a typed byte-preserving projection of a separately
validated Genesis or Link digest, never an untyped raw-digest alias.

`ProvisioningIdentityEnrollmentRequestCore` is a proposal rather than the
completed current-grant enrollment mutation. A later completed enrollment
mutation core is required, and authorization-proof bytes remain outside the
semantic head. At this framing-only gate, the exact `CapabilitySnapshotDigest`,
complete eligible-set commitment, messaging-capability commitment, and
relationship-control-capability commitment still had to close before
Genesis/Link. The later exact capability-state gate now accepts all four, and
the exact Genesis gate below accepts Genesis; Link remains open. The account-
grant verifier dependency is accepted below. The two-phase fresh-account
AccountId reservation architecture is also accepted below. A later dependency
correction required a reusable provisioning verifier bundle plus account-free
initial grant/profile leaves before the compact intent; all three and the exact
intent are now accepted below. Reservation SRAE and fresh-account
Genesis/bootstrap activation follow that intent.
Enrollment-request and challenge-envelope constructions follow.
The numeric service suite remains unassigned. Sibling 360/382-octet
Genesis/Link, 3,604-octet request, and 1,484-
octet envelope proposals and their tags remain recommendations or revised
drafts, not accepted layouts. Focused SRDS-1 adversarial review returned
`SHIP`, with no pending or rejected finding.

## Accepted V2 Account-Grant Identity Normalization

Backend grant authority uses four distinct, non-interchangeable,
all-zero-invalid raw 32-octet typed identifiers: `EnvironmentId`, `AccountId`,
`GrantId`, and `GrantAuthorizationKeyId`. A legacy 16-octet hex/base64url
identifier is never hashed, padded, widened, decoded into, or otherwise
reinterpreted as one of them. Existing development state later receives fresh
authenticated `v2` identities or is reset during the coordinated cutover; no
silent migration exists. Account-bound verifier digests are constructed only
after the real `AccountId` is allocated, never with zero, absence, or a
provisional non-account scope.

`grant_generation` starts at `1` and advances exactly by one when the
`GrantAuthorizationKeyId`, accepted verifier profile, or exact canonical
verifier bytes change. Capability, enablement/status, replay,
provisioning-binding, and metadata changes do not advance it. A disabled
generation is terminal. Re-enablement requires fresh credentials and a fresh
generation, preferably under a fresh `GrantId`; the disabled generation is
never made current again. Earlier symbolic `signer_key_generation` fields for
backend grant authority are this same `grant_generation`, not a second counter.
Unrelated service, provisioning, relationship, HPKE, sender-auth, receive, and
other key generations are unchanged.

The exact verifier profile and digest framing are now accepted in the SRAA-1
gate below. This identity gate itself allocated no digest family, object,
purpose, suite, schema, frame, or wire value. Focused adversarial recheck
returned `SHIP`, with no pending or rejected finding.

## Accepted SRAA-1 GrantVerifier Digest Family

`GrantVerifierCore` is an exact 2,124-octet account-authority semantic core:

```text
offset  width  field
0       32     environment_id: typed EnvironmentId
32      32     account_id: typed AccountId
64      32     grant_id: typed GrantId
96      2      grant_type: u16 big-endian
98      32     grant_authorization_key_id: typed GrantAuthorizationKeyId
130     8      grant_generation: u64 big-endian
138     2      grant_verifier_profile_id: u16 big-endian
140     32     ed25519_public_key: raw 32-octet encoding
172     1952   ml_dsa_65_public_key: raw 1,952-octet encoding
2124           end
```

The exact digest frame is:

```text
offset  width  field
0       4      magic: ASCII `SRAA` = 53 52 41 41 hex
4       2      account_authority_encoding_id: u16 big-endian = 0x0001 SRAA-1
6       2      account_authority_frame_type: u16 big-endian = 0x0001
                   GrantVerifierDigestFrame
8       2      core_object_type: u16 big-endian = 0x0001 GrantVerifierCore
10      2      core_schema_version: u16 big-endian = 0x0001
12      4      body_length: u32 big-endian = 2,130
16      2      digest_purpose: u16 big-endian = 0x0001 GrantVerifierDigest
18      4      core_length: u32 big-endian = 2,124
22      2124   exact canonical GrantVerifierCore bytes
2146           end
```

`GrantVerifierDigest` is full 48-octet SHA-384 over all exact 2,146 frame
octets. Checked construction/parsing verifies the complete caller-expected
family/frame/object/schema/purpose tuple, fixed body/core/available lengths,
canonical core, and absence of trailing bytes. Public-key component tags are
absent because the schema and fixed verifier profile already disambiguate both
unequal-width slots.

The gate atomically assigns `0x0001` in seven distinct family-local registries:
SRAA-1 encoding, `GrantVerifierDigestFrame`, `GrantVerifierCore`, its schema,
`GrantVerifierDigest`, grant type `UserDevice`, and verifier profile
`StrictEd25519AndMlDsa65`. Repeated numbers across different registries confer
no equivalence or dispatch compatibility. SRAA has separate registries,
newtypes, builders, parsers, and verifier paths from SRBE, SRAE, and SRDS.

The profile pins pure Ed25519 raw public key/signature widths of 32/64 octets
and pure FIPS 204 ML-DSA-65 widths of 1,952/3,309 octets. Independently
generated components verify the identical caller-validated canonical TBS with
empty contexts in fixed slots and strict `AND`. Ed25519ph, HashML-DSA,
application prehash, per-component TBS values, fallback, negotiation, optional
components, provider metadata, and substitution are forbidden. The profile
selects key encoding and component verification only; it selects no TBS family,
evidence purpose, proof wrapper, capability, operation authority, or
authorization suite.

Ed25519 keys/signatures receive strict canonical validation, including invalid,
noncanonical, and small-order point rejection and canonical scalar rules.
ML-DSA-65 receives exact-width and strict FIPS 204 decoding. Malformed,
missing, mixed-profile/key-id/generation, provider-unavailable, decode-failing,
or trailing-byte inputs reject.

Every core identifier is all-zero-invalid. Generation is `1..2^64-1` without
wrap. One key id owns one indivisible independently generated hybrid pair. Any
profile, key-id, or canonical verifier-byte change requires a fresh key id,
both fresh components, and generation plus exactly one; component reuse,
carryover, and partial rotation reject. Legacy Ed25519-only state is never
upgraded or reinterpreted as SRAA-1 hybrid state.

Digest identity never grants authority. Acceptance separately requires the
expected environment/account/current enabled grant/type/capability, DeviceSet,
replay/counter, operation, canonical TBS, and complete proof checks. Historical
disabled verifiers are audit-only. Lookup requires expected environment,
account, grant, grant type, key id, generation, profile, and digest as one
composite context, never key id, digest, public key, or public-key index alone.
Capabilities, status, replay/counters, DeviceSet, provisioning bindings,
timestamps, signatures/proofs/outcomes, private material, provider metadata,
and transport fields are excluded.

This gate allocates no account-authority TBS family, proof wrapper, evidence
purpose, retry codec, vectors/provider evidence, service suite, or unrelated
family value. Focused adversarial recheck returned `SHIP`, with no pending or
rejected finding. The reservation architecture required before construction of
an account-bound verifier digest is accepted below.

## Accepted Fresh-Account AccountId Reservation Architecture

This gate selects architecture and dependency order only. It allocates no
SRAE object, schema, digest purpose, evidence purpose, service-suite value, or
exact semantic-core layout.

The ceremony is limited to fresh-account creation. Existing-account login and
device enrollment already have an allocated `AccountId` and use the distinct
DeviceSet Link branch. They never allocate another account id or substitute a
Link for fresh-account Genesis.

The client persist-before-submit creates one typed, nonzero, raw 32-octet
`AccountCreationAttemptId` and the exact canonical `AccountCreationIntent`
bytes/digest. That attempt id is the sole reservation replay/idempotency
identity; no `AllocationId` or equivalent alias exists. The intent excludes
`AccountId`. Its compact exact schema follows the reusable provisioning
verifier bundle and account-free initial grant/profile leaves defined by the
dependency correction below, without using a zero, absent, or provisional
account scope.

Only `AccountAccessIssuer` may authorize and sign a reservation. It
authenticates the creation principal, enforces creation policy and abuse
controls, and authorizes the exact attempt and intent. Under that authorization,
the allocation ledger and isolated signer use the accepted `PREPARED_BURNED ->
SIGNER_ESCROWED -> ALLOCATED_RELEASE_PENDING -> SIGNER_RELEASE_WITNESSED ->
ISSUED_DELIVERY_ENABLED` fence below. The ledger permanently burn-fences one CSPRNG-generated,
collision-checked, nonzero candidate before the signer escrows one exact proof;
an allocation-ledger CAS makes the id real but not issued; the signer durably
witnesses that exact commit/currentness; and a later issue CAS enables delivery
before signer export. The backend cannot independently
authorize a reservation, and no transaction spans the ledger and signer.
Candidate collisions are internal and invisible. Burn-fenced and allocated ids
never recycle, even after expiry, abandonment, reset, restore, failed
activation, or incomplete cross-domain work.

While the reservation remains valid, exact retry for the same principal,
attempt id, and intent returns the same persisted proof/result bytes. Changed
reuse conflicts and quarantines. A stale issuer/signing attempt, failed commit,
compare-and-set loser, or emission-fence loser emits nothing. The reservation
creates no account, grant, alias, DeviceSet head,
reachability, discoverable record, challenge authority, bearer authority, or
other active state. It stays backend-private and unobservable outside the
authenticated owner flow.

The client verifies the exact issuer proof and current complete authority chain
before constructing the AccountId-bound `GrantVerifierDigest`. The reservation
proof never authorizes a possession challenge. `ProvisioningChallenger` never
authorizes or executes AccountId allocation and may issue the later challenge
only under a separate current typed issuer authorization bound to the exact
reservation/attempt, intent, allocated AccountId, and eventual bootstrap
context; its exact schema remains a later gate. Neither the offline root nor a
backend coordinator may independently authorize the reservation. The
coordinator may execute the issuer-authorized backend transaction but cannot
return an unsigned or TLS-only allocation.

A distinct typed `InitialAccountActivationId` names the final fresh-account
compare-and-set. It consumes the reservation and complete final issuer,
challenger, and bootstrap evidence and atomically creates the active account,
enabled generation-1 grant, DeviceSet Genesis at revision `0`, capability and
eligible/messaging/control commitments, provisioning binding and readiness,
private reachability, owner-private security event, and persisted exact
terminal result. Failure creates none of these. Fresh creation therefore needs
a separately typed Genesis/bootstrap branch; it never fabricates the nonzero
current head required by existing-account challenge/Link flows.

Reservation lifetime defaults to and is capped at 30 minutes, configurable only
shorter and additionally capped by the authenticated session and issuer-
authority validity. It is never extended. After expiry, the same attempt or
stored proof cannot regain authority or continue creation/activation; any
continuation requires a fresh attempt, intent, and AccountId while the expired
id remains permanently reserved. Whether authenticated same-attempt lookup may
return a strictly nonmutating terminal result after expiry remains a replay-
schema decision; it can never extend validity or authorize mutation. Exact core
fields, SRAE tuple, boundary/skew behavior, replay retention, garbage
collection, restore reconciliation, and precise expiry behavior remain for the
reservation-schema gate unless a general accepted authority rule already fixes
them.

Client-selected ids, deterministic derivation, one-step creation, and unsigned
or TLS-only reservation are rejected. The current v1 `provisionAccount`
ordering also does not satisfy this architecture: it generates `accountId` in
the transaction that immediately creates account/grant/endpoint/alias/inbox
state, while `clientProvisioningId` is only checked as nonblank and is not used
for replay/idempotency lookup. V2 uses a coordinated reset and new two-phase
namespace instead of reinterpreting either behavior.

The reservation architecture's focused adversarial recheck returned `SHIP`,
with no pending or rejected finding. Its construction order is refined by the
dependency correction below.

## Accepted Account-Creation Intent Dependency Order

The compact intent depends on reusable semantic leaves and closes only in this
order:

1. Define `ProvisioningIdentityVerifierBundleCore` in a new provisioning
   semantic-digest family, now fixed below as `SRPV-1`. One indivisible bundle
   binds the exact X-Wing KEM public-key profile and 1,216-octet public verifier
   plus the exact
   provisioning-auth Ed25519-plus-ML-DSA-65 profile and public verifier. The
   bundle is reusable by fresh creation, existing enrollment, challenges,
   rotation/recovery, and private package recipients.
2. Define an account-free initial grant proposal and initial account-creation
   profile in a separate account-creation semantic-digest family,
   provisionally `SRAC-1`. Together they bind the capability template/registry,
   fresh Genesis/prospective boundary, and account-multiplicity policy while
   excluding credential fields, client slots, private abuse-control state, and
   account-scoped material that cannot exist before AccountId allocation.
3. Define the compact unsigned/inert `AccountCreationIntentCore`. At this
   historical dependency checkpoint, the 208-octet target below was not yet an
   accepted canonical layout:

```text
offset  width  field
0       32     environment_id: typed EnvironmentId
32      32     account_creation_attempt_id: typed AccountCreationAttemptId
64      48     initial_grant_proposal_digest
112     48     provisioning_verifier_bundle_digest
160     48     initial_account_creation_profile_digest
208            end
```

4. Define reservation SRAE, followed by fresh-account Genesis/bootstrap
   activation.

The exact canonical child bytes accompany the intent in the same authenticated
attempt/request context, outside the compact core when necessary. Every
validator parses those bytes and locally recomputes and compares the child
digests; digest-only validation and global or external resolver lookup are
forbidden. The fenced backend atomically persists the validated child bytes
with attempt/reservation replay state before any emission. Exact transport and
container schema remain a later gate. Neither the unsigned intent nor a child
digest grants authority or proves possession; later typed evidence does both
independently. Operational protocol, request-
inbox, prekey, reachability, alias, endpoint, credential/client-slot, and
private abuse-control material stays outside these pre-account leaves and is
created only after AccountId readiness or activation under its owning contract.

Expiry or abandonment regenerates every identifier, key identifier, initial-
generation tuple, and public/private keyset carried by either child leaf,
including the attempt id, AccountId, grant keyset, and provisioning HPKE/auth
keysets. No proposal, bundle, grant, provisioning, or other child identity is
reused across abandoned attempts or accounts. The roughly 5.6 KiB monolithic-
intent alternative is rejected as
duplicative and lifecycle-coupling. This historical dependency-order gate
assigned no family/object/schema/profile/purpose/frame/service-suite number and
did not itself lock either the candidate bundle layout or the 208-octet target
layout. Independent adversarial review
returned `REVISE` with two major findings: validator-complete child custody and
generic all-fresh child identity/key regeneration. Both are handled above; the
same independent reviewer returned `SHIP`, with no pending or rejected finding.

## Accepted SRPV-1 Provisioning Verifier Bundle

The owner-approved canonical `ProvisioningIdentityVerifierBundleCore` is
exactly 3,356 octets:

```text
offset  width  field
0       32     environment_id: typed EnvironmentId
32      32     provisioning_identity_id: typed ProvisioningIdentityId
64      8      identity_binding_revision: u64 big-endian
72      32     provisioning_hpke_key_id: typed ProvisioningHpkeKeyId
104     8      provisioning_hpke_key_generation: u64 big-endian
112     2      provisioning_hpke_kem_public_key_profile_id: u16 big-endian
114     1216   provisioning_hpke_public_key
1330    32     provisioning_auth_keyset_id: typed ProvisioningAuthKeysetId
1362    8      provisioning_auth_keyset_generation: u64 big-endian
1370    2      provisioning_auth_verifier_profile_id: u16 big-endian
1372    32     provisioning_auth_ed25519_public_key
1404    1952   provisioning_auth_ml_dsa_65_public_key
3356           end
```

Its exact 3,378-octet semantic-digest frame is:

```text
offset  width  field
0       4      magic: ASCII `SRPV`
4       2      provisioning_encoding_id = 0x0001 SRPV-1
6       2      provisioning_frame_type = 0x0001
                   ProvisioningIdentityVerifierBundleDigestFrame
8       2      core_object_type = 0x0001
                   ProvisioningIdentityVerifierBundleCore
10      2      core_schema_version = 0x0001
12      4      body_length: u32 big-endian = 3,362
16      2      digest_purpose = 0x0001
                   ProvisioningIdentityVerifierBundleDigest
18      4      core_length: u32 big-endian = 3,356
22      3356   exact canonical bundle-core bytes
3378           end
```

The digest is full SHA-384 over all exact 3,378 octets. Parsers check the
caller-expected tuple, fixed lengths, canonical core, checked arithmetic, and
no trailing bytes. The gate atomically assigns family-local `0x0001` in seven
separate registries: SRPV encoding, frame, object, schema, digest purpose,
X-Wing KEM public-key profile, and provisioning-auth verifier profile. Equal
values imply no equivalence with each other or with SRBE/SRAE/SRAA/SRDS values.

The X-Wing profile pins `draft-ietf-hpke-pq-05` section 4 at commit
`6433c8fce0b8b749dfc86c1095081a88698ccfab`, KEM id `0x647a`, and normative
`draft-irtf-cfrg-concrete-hybrid-kems-03` section 4.2. The public key is exact
`pk_M || pk_X`: 1,184 octets of ML-KEM-768 encapsulation key followed by a
32-octet X25519 little-endian u-coordinate. `pk_M` passes the FIPS 203 section
7.2 encapsulation-key check and parse/re-encodes byte-identically. `pk_X` is
parsed without RFC 7748 high-bit masking or reduction, requires
`u < 2^255 - 19`, and rejects any canonical `u` for which X25519 with fixed
test scalar `09 || 00^31` returns 32 zero octets. Providers never normalize
rejected input; this public-key canonicality test is distinct from later
operational KEM shared-secret checks.

Pinned `GenerateKeyPair` expands one fresh 32-octet X-Wing decapsulation seed
to derive both component keypairs and emits `pk_M || pk_X`. The complete X-Wing
keypair is generated independently from the auth hybrid keyset; its inner
components are never separately generated, rotated, substituted, or reused.
Any specification revision, mapping, codec, order/width, `GenerateKeyPair`
algorithm, or reject-rule change requires a new profile id. The profile pins
KEM public-key generation,
encoding, and validation, not a complete HPKE suite; mode, KDF, AEAD, `info`,
AAD, envelope, purpose, and service-suite selection remain later gates.

The auth profile pins independent pure Ed25519 and pure FIPS 204 ML-DSA-65
components, fixed slots, empty contexts, and strict `AND` over one identical
caller-selected canonical TBS. It forbids prehash modes, per-component TBS,
fallback, negotiation, optional components, provider metadata, and
substitution. Ed25519 rejects invalid/noncanonical/small-order public keys and
points, noncanonical signatures, and noncanonical scalar encodings. ML-DSA
uses exact widths and strict decoding. Missing providers, malformed input,
mixed profiles/ids/generations, decode failure, or trailing bytes reject. The
profile selects no TBS family, proof wrapper, authority, evidence purpose, or
application suite.

All ids are all-zero-invalid. A fresh identity starts at binding revision `1`,
and its two initial key ids start at generation `1`; numeric generation `1` may
recur in another distinct fresh identity lineage. Successors advance binding
revision exactly once and rotate one or both complete families. Carried tuples
exactly equal their immediate predecessor; rotated tuples have fresh ids and
complete key material and use predecessor generation plus one. Partial
component rotation, cross-revision mixing, fallback, retired-tuple reactivation,
and ambiguous carry-forward reject.

The account- and attempt-free core cannot prove global freshness. Producers
keep protected local never-reuse state. The authoritative backend keeps
environment-private exact-byte indexes and permanent tombstones across
attempts/accounts for identity ids, HPKE key bytes/ids, auth-pair bytes/keyset
ids, and bundle bytes/digest/revision. A domain-separated internal SHA-384
fingerprint is permitted only with exact-byte collision confirmation and never
becomes protocol identity. Ordinary clients verify authenticated lineage
visible to them, not a global cross-account index. Exact same-attempt retries
may return only persisted exact bytes. Changed or cross-attempt/account reuse,
collision, or incomplete indexes conflict and quarantine. Tombstones survive
abandonment, expiry, garbage collection, and restore. Successors stay in the
same authenticated identity/account lineage: identity id is fixed, carried
tuples equal the predecessor, and rotated ids/bytes/fingerprints/tuples are
environment-globally fresh. Complete tuple, bundle, fingerprint, and key-
material reuse is forbidden; a bare numeric generation under a distinct fresh
identity lineage is not.

The digest identifies the verifier bundle only. It grants no authority and
proves no possession. Account, attempt, grant, capability, DeviceSet, proof,
private-key, provider, transport, time, replay, and outcome fields are excluded.
Typed authenticated binding and possession/authorization evidence remain
mandatory. No full HPKE/application suite, service suite id, evidence purpose,
proof frame, or operation schema is assigned.

Owner approval is recorded. Focused independent reviews returned `SHIP`, with
no pending or rejected findings. The exact account-free `SRAC-1` leaves and
capability-registry assignment/commitment are now accepted below. In this
historical gate context, the compact 208-octet intent still followed those
leaves; it is now accepted below. Reservation SRAE and fresh-account Genesis/
bootstrap activation still followed at this historical checkpoint.

## Accepted Immutable Capability-Registry Prerequisite

Before SRAC numeric allocation, the first-slice capability vocabulary is fixed
to exactly five immutable, client-pinned entries:

- `account.alias.default.regenerate`;
- `device.provisioning.enroll`;
- `device_set_management`;
- `messaging_participation`; and
- `relationship_control`.

Each entry will have one canonical numeric capability id, but this prerequisite
does not assign those values. Capability manifests encode only canonical ids
in strictly increasing order with no duplicates. The textual names are
normative review vocabulary, not alternate wire values or a backend-controlled
resolution layer.

Clients pin the complete registry and its later exact commitment locally.
Backend reinterpretation, aliases, fallback, wildcard semantics, unknown-id
acceptance, and network-only capability resolution are forbidden. Unknown ids,
noncanonical order, duplicates, missing local registry state, or disagreement
with the pinned registry/commitment fail closed. A semantic change requires a
separately reviewed successor registry/profile and explicit client acceptance;
an existing id never changes meaning.

For v2, `device.provisioning.enroll` replaces legacy add-device authority and
`device_set_management` subsumes trusted-device disable and private-inventory
operations. Account-credential recovery, readable-history recovery/access,
account deletion, remote wipe, debug/inspection authority, controller/external-
action powers, and any new standalone recovery capability remain outside the
first-slice registry and are not implied by another entry. The already accepted
`explicit_lost_signer_recovery` operation remains under
`device_set_management`. This capability-registry prerequisite assigns no other
recovery flow, authority rule, or capability name to these five capabilities;
all previously accepted, open, or deferred recovery statuses remain unchanged.
This decision creates no new recovery capability and broadens no recovery
authority.

The initial account-creation multiplicity mode is `FreshDistinctAccount`.
The reservation commit permanently allocates and makes real one fresh
`AccountId`; successful activation creates one new independent account under
that already allocated id. No lookup, merge, adoption, or reuse of an existing
account occurs. Reset remains local-only and may later be followed by creation
of another independent account; it does not affect or reopen the prior account.

Capability manifests and creation profiles may be reusable immutable policy
constants. Grant ids and verifier keysets, provisioning identities and keysets,
and proposal instances remain fresh per attempt. Reusing policy bytes never
permits cross-attempt/account identity or key reuse.

This prerequisite itself assigned no capability id, capability-registry
commitment object, schema, digest or frame, SRAC value/layout, wire field, or
service suite. The following owner gate assigns that exact registry and the two
account-free SRAC leaves atomically.

Focused independent protocol/security and cross-document consistency reviews
returned `SHIP`. All findings are handled; none is pending or rejected.

## Accepted SRAC-1 Capability Registry and Account-Creation Leaves

The project owner accepted this exact gate on 2026-07-20. SRAC semantic identity uses
one common `22 + n`-octet SHA-384 frame:

```text
offset  width  field
0       4      magic: ASCII `SRAC`
4       2      account_creation_encoding_id = 0x0001 SRAC-1
6       2      account_creation_frame_type = 0x0001
                   AccountCreationSemanticDigestFrame
8       2      core_object_type: u16 big-endian
10      2      core_schema_version: u16 big-endian = 0x0001
12      4      body_length: u32 big-endian = 6 + core_length
16      2      digest_purpose: u16 big-endian
18      4      core_length: u32 big-endian = n
22      n      exact canonical core bytes
22+n           end
```

The full 48-octet SHA-384 output over every exact frame octet is the semantic
digest. The family-local dependency-order object/purpose assignments are
`0x0001 CapabilityRegistryCore/CapabilityRegistryCommitment`, `0x0002
InitialGrantProposalCore/InitialGrantProposalDigest`, and `0x0003
InitialAccountCreationProfileCore/InitialAccountCreationProfileDigest`. Every
object's schema is `0x0001`. Equal values across separate registries imply no
shared dispatch or semantics.

The numeric-only `CapabilityRegistryCore` is exactly 14 octets:

```text
offset  width  field
0       2      capability_registry_profile_id = 0x0001
2       2      capability_count = 5
4       2      capability_id[0] = 0x0001
6       2      capability_id[1] = 0x0002
8       2      capability_id[2] = 0x0003
10      2      capability_id[3] = 0x0004
12      2      capability_id[4] = 0x0005
14             end
```

Those ids map in order to `account.alias.default.regenerate`,
`device.provisioning.enroll`, `device_set_management`,
`messaging_participation`, and `relationship_control`. Names are specification
vocabulary only, never wire strings. The exact 36-octet frame has body length
`20`, core length `14`, and this complete encoding:

```text
5352414300010001000100010000001400010000000e0001000500010002000300040005
```

Its `CapabilityRegistryCommitment` is:

```text
0cbbb2f5db48990a14bd4cd46978281fa147cfea749fb8ec4c944aebbfb4a474560661db173ad8a2c0d1dbe24a7854af
```

`InitialGrantProposalCore` is exactly 2,152 octets:

```text
offset  width  field
0       32     environment_id
32      32     grant_id
64      2      grant_type = 0x0001 UserDevice
66      32     grant_authorization_key_id
98      8      grant_generation = 1
106     2      grant_verifier_profile_id = 0x0001
108     32     Ed25519 public key
140     1952   ML-DSA-65 public key
2092    48     capability_registry_commitment
2140    2      capability_manifest_count = 5
2142    10     capability ids = [0x0001, 0x0002, 0x0003, 0x0004, 0x0005]
2152           end
```

Its exact frame is 2,174 octets: body length `2,158 = 6 + 2,152`, purpose and
object `0x0002`, schema `0x0001`, core length `2,152`. All ids are typed and
nonzero, the environment matches the parent, the grant/keyset are fresh, the
generation-1 verifier satisfies the strict SRAA-1 Ed25519-plus-ML-DSA-65
profile, and the commitment and exact sorted manifest match the pinned
registry. No AccountId, credential, proof, DeviceSet state, provisioning
verifier, recovery authority, private key, or post-account field appears.

The proposal has no separate proposal/attempt id. The parent intent binds the
typed `AccountCreationAttemptId` and exact proposal digest. The exact child
bytes accompany it in the same authenticated context outside the compact core
when necessary; this gate allocates no transport. Validators parse and
recompute those bytes locally. After verified AccountId reservation, a typed
builder inserts the allocated `AccountId` and reconstructs the SRAA-1
`GrantVerifierCore` from validated semantic fields; it never reinterprets SRAC
bytes as SRAA bytes.

`InitialAccountCreationProfileCore` is exactly 96 octets:

```text
offset  width  field
0       32     environment_id
32      48     capability_registry_commitment
80      2      account_multiplicity_profile_id = 0x0001 FreshDistinctAccount
82      2      initial_device_set_profile_id = 0x0001
                   FreshGenesisFromActivatedInitialGrant
84      2      initial_grant_boundary_profile_id = 0x0001
                   ProspectiveFromActivation
86      2      eligible_capability_selector_count = 2
88      4      eligible capability ids = [0x0004, 0x0005]
92      2      messaging_capability_id = 0x0004
94      2      relationship_control_capability_id = 0x0005
96             end
```

Its exact frame is 118 octets: body length `102 = 6 + 96`, purpose and object
`0x0003`, schema `0x0001`, core length `96`. It requires the exact parent
environment and pinned commitment. Fresh Genesis exists only through later
successful activation; the grant is prospective from activation. Eligibility
is messaging **or** relationship control, while ids `0x0004` and `0x0005`
remain distinct later commitments.

The backend atomically claims the parent intent and exact child bytes before
reservation emission. Exact same-attempt retry returns persisted exact bytes.
The grant proposal's grant id, grant-authorization key id, canonical verifier
bytes, complete core, and digest receive permanent cross-attempt/account reuse
indexes or tombstones that survive expiry, abandonment, GC, and restore. The
registry and profile are reusable immutable policy constants; proposal, grant,
provisioning, and key material are not.

Capability id `0x0003` does not broaden recovery. Only the already accepted
`explicit_lost_signer_recovery` remains under `device_set_management`;
account-credential recovery, readable-history recovery/access, a standalone
recovery capability, and every other excluded/deferred authority remain
outside this gate.

This gate allocates no account-authority TBS/proof/evidence; no capability-
snapshot commitment, eligible-set commitment, messaging-capability commitment,
or relationship-control-capability commitment; and no DeviceSet object,
reservation/activation object, transport, HPKE or service suite, recovery
policy, or vector. At this leaf gate, the next gate was the exact compact
208-octet `AccountCreationIntentCore` and SRAC digest tuple, which is accepted
immediately below, followed by reservation SRAE and fresh-account
Genesis/bootstrap activation.

## Accepted SRAC-1 AccountCreationIntent

The project owner accepted this exact gate on 2026-07-20. The unsigned and inert
`AccountCreationIntentCore` is exactly 208 octets:

```text
offset  width  field
0       32     environment_id: typed EnvironmentId
32      32     account_creation_attempt_id: typed AccountCreationAttemptId
64      48     initial_grant_proposal_digest:
                   typed InitialGrantProposalDigest
112     48     provisioning_identity_verifier_bundle_digest:
                   typed ProvisioningIdentityVerifierBundleDigest
160     48     initial_account_creation_profile_digest:
                   typed InitialAccountCreationProfileDigest
208            end
```

Its exact SRAC object/schema/purpose tuple is
`0x0004 / 0x0001 / 0x0004` for `AccountCreationIntentCore`, schema version one,
and `AccountCreationIntentDigest`. Under the accepted SRAC-1 common semantic-
digest frame, the body is 214 octets (`6 + 208`) and the complete frame is 230
octets (`22 + 208`). The exact fixed 22-octet header is:

```text
535241430001000100040001000000d60004000000d0
```

The digest is full SHA-384 over all exact 230 frame octets. Strict construction
and parsing verifies checked lengths, the complete caller-expected SRAC tuple,
canonical core, and no trailing bytes. Both core identifiers are typed and
nonzero. The environment equals the caller-expected environment and the
environment parsed from every child artifact.

Exactly one canonical child artifact per role accompanies the intent in the
same authenticated creation context outside the compact core. Validators
require the exact typed child tuples `SRAC 0x0002 / 0x0001 / 0x0002` for
`InitialGrantProposalDigest`, `SRPV 0x0001 / 0x0001 / 0x0001` for
`ProvisioningIdentityVerifierBundleDigest`, and
`SRAC 0x0003 / 0x0001 / 0x0003` for
`InitialAccountCreationProfileDigest`. Each artifact is strictly parsed in its
own family, its canonical core and same environment are validated, its full
semantic digest is locally recomputed, and that typed digest is compared with
the corresponding intent slot. Wrong-family or wrong-role substitution,
missing/duplicate roles, raw digest acceptance, digest-only acceptance, and
global/external resolver or lookup acceptance fail closed.

The client durably persists the exact intent and exact three-child tuple before
submission. Before reservation emission, the fenced backend validates and
binds principal, environment, attempt, exact intent bytes and digest, exact
child bytes and digests, and replay custody in the authoritative prepared
allocation record. Exact live retry
requires identical principal, environment, typed `AccountCreationAttemptId`,
intent bytes, and child bytes and returns only the persisted exact result.
Changed or cross-attempt/account reuse conflicts and quarantines; stale,
losing, failed-commit, or emission-fence-losing attempts emit nothing.

Expired or abandoned attempts are terminal. Continuation uses a fresh attempt,
intent, fresh grant/provisioning identifier/generation tuples, and all-fresh
grant/provisioning keysets. Permanent proposal, provisioning-identity,
verifier-tuple, canonical-child, and digest indexes/tombstones survive expiry,
abandonment, GC, and restore. Only immutable registry/profile policy constants
are reusable. A later terminal lookup cannot extend validity or restore
authority.

The intent carries no `AccountId`, authority, proof, signature, possession,
private key, credential, expiry, reservation outcome, DeviceSet/capability/
activation state, or transport metadata. It is proposal identity only: it
creates no active state, grants no authority, proves no possession, and cannot
authorize reservation or any later operation.

This gate allocates no reservation SRAE tuple, service suite, authority-proof
or retry construction, DeviceSet/capability-commitment or activation object,
recovery policy, vector, implementation schema, or transport representation.
The exact container/API representation carrying the intent and three child
artifacts remains unallocated. The atomic isolated-signer/allocation fence is
accepted below, as is the structural result-carrier boundary. Next allocate
the exact result frame, reservation core, and atomic tuple, then close TTL,
skew/boundary, replay, retention, GC, restore, and terminal-result behavior
before fresh-account Genesis/bootstrap activation.

## Accepted Backend-Private Creation-Principal Binding

The project owner accepted this privacy boundary on 2026-07-20. The authenticated
fresh-account creation principal, session, policy decision, and abuse-control
binding remain encrypted or opaque backend-private replay/custody state. They
are not portable protocol semantics and do not appear in, or contribute an
opaque commitment to, the reservation semantic core or proof. Backend policy
may use that private state for same-principal equality and authorized exact-
result recovery, but portable validators do not consume it.

The portable reservation proof claim is limited to the current
`AccountAccessIssuer` authorizing the exact environment, attempt, intent,
allocated `AccountId`, and expiry under separately verified current issuer
authority. It attests neither a portable principal/policy identity nor account
control. Fresh-account control derives later from possession of the intent-
bound grant and provisioning private keys and successful atomic activation.

Retain the private principal-equality binding only while same-principal exact-
result recovery or dependent activation is supported. Delete it after the full
result is garbage-collected. Permanent attempt, intent, child-artifact, and
allocated-`AccountId` indexes/tombstones survive expiry, abandonment, GC, and
restore to reject reuse, but retain no principal-derived token.

A future client-verifiable principal or creation-policy attestation requires a
separately privacy-reviewed `FreshAccountCreationAuthorizationCore` and typed
digest under a new owner gate. An opaque or unverifiable digest is not inserted
into this reservation.

The proposed 120-octet reservation-core direction is preserved, but no exact
length/layout, SRAE object/schema/digest/evidence tuple, proof wrapper, or
result carrier is accepted or allocated by this privacy choice. The atomic
isolated-signer/allocation fence and structural result carrier are accepted
below. Next allocate the exact result frame, core, and tuple; then decide TTL,
replay/retention/GC, restore reconciliation, and terminal-result behavior. The
current construction review remains `REVISE` pending those choices; the earlier
architecture-only `SHIP` result does not close them.

## Accepted AccountId Reservation Prepare-Sign-Finalize Fence

The project owner accepted this two-durability-domain model on 2026-07-20. The
allocation ledger and isolated signer journal are independent; no transaction
spans them. A linearizable ledger prepare CAS binds the exact environment,
attempt, intent and children, candidate core and TBS, operation/store/fence
generations, and pinned current issuer role/keyset/signer-generation/
certificate/checkpoint tuple. It inserts a permanent candidate-burn/no-reuse
entry for exactly one CSPRNG-generated, collision-checked, nonzero `AccountId`
before signing. That backend burn is not yet a portable allocation.

The signer independently verifies all canonical prepared inputs, current
authority, and generations/fences, then durably journals exactly one canonical
proof wrapper, its digest, and sealed export state. A signer-side exact retry
reuses only the same sealed escrow record/handle within the signer boundary and
never exposes proof bytes before `ISSUED_DELIVERY_ENABLED`; it never
regenerates a randomized equivalent. Mismatch or stale authority/generation/
fence quarantines; no principal-derived value enters the signer journal.

The accepted states are `PREPARED_BURNED -> SIGNER_ESCROWED ->
ALLOCATED_RELEASE_PENDING -> SIGNER_RELEASE_WITNESSED ->
ISSUED_DELIVERY_ENABLED`. A linearizable allocation-ledger CAS enters
`ALLOCATED_RELEASE_PENDING`: it revalidates every binding/currentness
predicate, makes the id real, and stores exact proof/result identity and replay,
but does not issue or arm an outbox. The signer then independently confirms the
exact allocation commit plus current authority/fences and durably records a
backend-private release witness bound to operation, proof digest, commit,
authority, and generations. That enters `SIGNER_RELEASE_WITNESSED`; the witness
is not carrier semantics. A later linearizable issue CAS verifies the exact
witness/currentness, enters `ISSUED_DELIVERY_ENABLED`, and arms the exact
outbox. Only after independently observing that state may the signer export.
Pre-issue retry emits no proof; post-issue retry redelivers the identical
result. Activation requires the wrapper and exact matching issued backend
record.

Crash, partition, ambiguous absence, rollback, or mismatch freezes or
quarantines; it never re-signs, substitutes a successor generation, reuses an
id, or applies automatic newest-wins repair. Authority or store-fence change
before `ISSUED_DELIVERY_ENABLED` strands the operation without emission and
keeps the candidate burned. After issue, retry uses only the pinned exact
issued record. Restore reconciles ledger, signer journal, issued state,
and outbox bidirectionally. Exact forward repair requires complete matching
evidence for preparation, proof escrow/digest, allocation commit, signer
release witness, issue commit, authority tuple, and generations;
`ALLOCATED_RELEASE_PENDING` never advances without the exact release witness.
Mismatch quarantines. Permanent burns/tombstones and monotonic
generation/high-water state survive point-in-time restore. Operator repair is
forward-only, dual-controlled, and audited.

Authorized users can still grind across fresh attempts; backend-private abuse
policy mitigates that behavior, so no absolute anti-grinding property is
claimed. This gate allocates no core layout/length, SRAE tuple, result-carrier
numeric representation, TTL/skew/retention value, service suite, or
implementation technology. The
120-octet core remains an unaccepted/unallocated proposal. Focused post-edit
privacy/security, adversarial state-machine, and cross-document consistency
reviews returned `SHIP`. All findings are handled; none is pending or rejected.
The broader construction review remains `REVISE` pending its remaining owner
choices. The structural first-delivery/result-carrier boundary is accepted
below; exact frame/core/tuple allocation is next, then TTL/replay/restore and
fresh-account Genesis/bootstrap activation.

## Accepted AccountId Reservation Result-Carrier Structure

The project owner accepted this structural boundary on 2026-07-20. One dedicated,
schema-owned, non-universal SRAE `AccountIdReservationResult` frame is the
portable first-delivery and retry artifact. Its body is exactly the raw
canonical `AccountIdReservationCore` followed by exactly one inline complete
`ServiceAuthorityProof`, in that order. Both components are mandatory and
all-or-nothing. There is no absent component, duplicate, list, reference,
mode, discriminator, extension, trailing field, or top-level digest.

The result frame is protocol syntax independent of HTTP, JSON, API transport,
routing, and acknowledgements. It is neither a generic concatenation nor a
typed-pair or universal-carrier rule. The proof binds the raw core through the
locally reconstructed semantic digest frame. Outer framing contributes only
canonical parsing and one immutable exact-byte retry/storage/restore identity;
it contributes no authority.

The verifier caller-fixes expected environment, later-allocated result frame
and core object/schema tuple, digest/evidence purposes, service suite, and
`AccountAccessIssuer` role/keyset/signer-generation/certificate/checkpoint
tuple. Before authority/key lookup or activation, outer-result, proof, and
nested-TBS prefixes must each byte-match the caller-expected underlying core
object/schema, and TBS `EnvironmentId` must byte-match caller-expected
environment. The verifier reconstructs the semantic digest frame locally from
raw core under the later accepted core schema and expected tuple/digest purpose,
hashes it, compares it with the TBS content digest, and reconstructs the
expected TBS. It never trusts a transmitted semantic digest frame. Only then
may authority/key lookup restricted to the caller-pinned tuple and current
issuer-chain, proof, replay, and currentness verification proceed. Activation
additionally requires the exact matching `ISSUED_DELIVERY_ENABLED` backend
record.

The exact outer size cap and core/proof split, and every attempt-, intent-,
allocated-output-, and expiry-related core field and binding, are parsed and
validated only under the later accepted reservation-core schema and timing
policy. This structural gate assigns none and implies no raw-core environment
field.

Proof-only, core-only, transmitted-digest-frame, digest-only, generic-
concatenation, proof-reference, typed-pair, fallback/latest-alias, and universal-
carrier forms fail closed. Pre-issue exposes no carrier or component. Post-
issue retry returns the identical complete carrier bytes. Once materialized,
those bytes are pinned in result storage, outbox, and client protected state.
Restore may rematerialize only from the complete exact matching core, signer
wrapper, and accepted five-state fence evidence, and never re-signs.

At this structural checkpoint no frame number, prefix/header, body/total
length, core length/layout, or SRAE object/schema/digest/evidence tuple was
allocated. Those exact values are accepted immediately below. The service
suite, TTL/skew/retention policy, and transport codec remain unassigned.
Focused post-edit privacy/security, canonical parser/protocol, and cross-
document consistency reviews returned `SHIP`; all findings are handled and
none is pending or rejected. The broader reservation-construction review
remains `REVISE` pending the remaining owner choices.

## Accepted Exact AccountId Reservation Core, Result, And SRAE Tuple

The project owner accepted this exact atomic allocation on 2026-07-20.
`AccountIdReservationCore` is exactly 120 octets:

```text
offset  width  field
0       32     account_id: typed nonzero AccountId
32      32     account_creation_attempt_id: typed nonzero AccountCreationAttemptId
64      48     account_creation_intent_digest: typed SRAC AccountCreationIntentDigest
112     8      expires_at: u64, big-endian POSIX milliseconds
120            end
```

The environment remains exclusively in the signed TBS and exact environment-
bound SRAC intent, not in the core. The following closed legal SRAE tuple is
allocated atomically:

- result `service_frame_type = 0x0004` — `AccountIdReservationResult`;
- `service_core_object_type = 0x0004` — `AccountIdReservationCore`;
- object-local schema `0x0001` — the exact 120-octet body;
- digest purpose `0x0004` — `AccountIdReservationCoreDigest`;
- evidence purpose `0x0004` — `FreshAccountIdReservation`; and
- sole signer role: existing `AccountAccessIssuer = 0x0002`.

The registries are independent. Repeated `0x0004` values imply no equivalence
and assign nothing in SRAC, SRBE, capability, service-suite, or backend
registries.

The exact 142-octet semantic-core digest input has fixed 22-octet header:

```text
5352414500010001000400010000007e000400000078
```

The exact 174-octet TBS, 3,567-octet proof, and 3,703-octet result use these
respective fixed prefixes:

```text
5352414500010002000400010000009e
53524145000100030004000100000ddf
53524145000100040004000100000e67
```

The result has `body_length = 3687` and this exact layout:

```text
offset  width  field
0       16     exact SRAE-1 result prefix
16      120    exact raw AccountIdReservationCore
136     3567   exact inline ServiceAuthorityProof
3703            end
```

Nested result offsets are proof prefix `136..151`, TBS `152..325`, and hybrid
components `326..3702`; the nested TBS prefix is `152..167`. All prefixes carry
the same reservation-core object/schema.

Enforce the exact 3,703-octet cap before allocation and the fixed 120/3,567
split. Exact prefixes, order, widths, lengths, and no trailing bytes are
mandatory. The caller pins the full legal tuple, suite, issuer authority tuple,
and environment. Strict verification recomputes the exact accepted 230-octet
SRAC intent and its exact typed children, requires the core intent digest to
byte-equal that full recomputed SRAC digest, matches core/intent/expected/
prepared/issued attempt ids, matches TBS/caller/intent environments, locally
reconstructs and hashes the exact 142-octet digest frame, reconstructs the
exact TBS, and applies strict hybrid and current-authority verification. The
core AccountId first equals the exact `PREPARED_BURNED` candidate. Only the
`ALLOCATED_RELEASE_PENDING` promotion makes that same value the permanently
allocated AccountId; it must then equal the issued record and later activation
AccountId. A prepared candidate or `SIGNER_ESCROWED` proof alone is not an
allocation. Exact result bytes must equal the
`ISSUED_DELIVERY_ENABLED` record.

Digest-only/global resolution, key-selected context, transmitted digest frame,
fallback/latest aliases, partial carriers, alternative encodings, and trailing
bytes reject. The inert core/proof/result do not independently authorize
activation, login, challenge issuance, discovery, or mutation.

This gate closes only syntax and registries; `expires_at` is syntax-only `u64`
here. Operational proof construction, issuance, result delivery, and activation
are forbidden until both the numeric suite/provider/vector gate and the
complete reservation-lifecycle gate close. The latter fixes trusted clock,
TTL/skew/boundary, post-expiry lookup, replay retention/GC/restore horizon, and
terminal-result policy. The architecture-approved 30-minute default and
maximum are only a high-level constraint until then. Transport/API and
activation schemas remain open. Focused post-edit privacy/security, byte-
arithmetic/canonical-parser, and cross-document consistency reviews of this
allocation returned `SHIP`; all findings are handled and none is pending or
rejected. At this historical allocation checkpoint, the broader construction
review remained `REVISE` pending lifecycle, activation, and other open gates;
TTL/skew plus replay/retention/restore still followed before fresh-account
Genesis/bootstrap activation. The lifecycle is accepted immediately below.

## Accepted Fresh AccountId Reservation Lifecycle

The project owner accepted the complete lifecycle on 2026-07-20. Reservation
`Tmax = 1,800,000 ms` and the official/default `T = 1,800,000 ms` (30
minutes). A pinned profile permits only checked `0 < T_profile <= Tmax`; a
longer value requires separately reviewed trust policy and explicit re-trust.
The official/default skew is `S = 300,000 ms` and profiles require
`0 <= S <= 300,000`; a larger value has the same review/re-trust requirement.
The prepared operation pins profile/version, `T_profile`, `S`, creation-session
tuple, issuer certificate/checkpoint, and relevant store/signer generations.

Reservation reuses the accepted environment-scoped protected backend time
authority. Each transaction locks floor `BF`, samples trusted UTC `WB`, enters
`CLOCK_UNTRUSTED` when checked `WB + S < BF`, otherwise uses
`B = max(WB, BF)`, and atomically commits `BF' = max(BF, B)` with each
successful time-sensitive transition. At `PREPARED_BURNED`, record private
`C = B` and fix exactly:

```text
expires_at = min(
    checked C + T_profile,
    creation-session absolute hard expiry H,
    pinned issuer certificate.not_after,
    pinned checkpoint.not_after
)
mutation_impossible_at = checked expires_at + S
```

Require checked arithmetic, `C < expires_at`, and a nonempty raw current
session/authority intersection. No retry, refresh, restart, restore, or reauth
changes expiry. The original session remains current through activation unless
a separately typed, same-principal, non-extending authorization is later
accepted. Every active sign, allocation, release, issue, export, delivery,
ordinary retry, and activation CAS rechecks checked `B - S < expires_at` plus
current session, policy, issuer, state, generations, and fences. Equality at
`B = expires_at + S` rejects; active delivery/activation may remain legal
through `B = expires_at + S - 1` when every predicate holds. Only checked
`B >= mutation_impossible_at = expires_at + S` may run the authority-ending
terminalization CAS shared with activation; cleanup is never earlier.

Clients reuse the accepted protected clock `N`. Every use requires checked
`N - S < expires_at`; first receipt also requires
`expires_at <= N + T_profile + S`, with equality allowed only on that far-
future cap. The raw TTL is 30 minutes, skew-expanded use may reach 35 minutes,
and recipient-only first-observation evidence may span 40 minutes. No exact
30-minute exposure ceiling is claimed. `CLOCK_UNTRUSTED` freezes signing,
finalization, release, issue, export/delivery/recovery, activation,
terminalization, and GC and returns no result bytes until trusted time recovers.

Lifecycle reconstruction uses monotonic exact facts and byte-identical union,
not timestamps, newest-wins, or generic terminal dominance. Facts include
candidate burn, allocation commit, signer escrow/digest, release witness,
issue/outbox, activation commit, quarantine, clock/generation highs, and GC/
erasure markers. Legal projections are source-state-specific
`ABORTED_BEFORE_ISSUE`, `ISSUED_EXPIRED_UNACTIVATED`,
`ACTIVATION_COMMITTED`, plus a `CONFLICT_QUARANTINED` overlay. A pre-issue
stranded fact plus an issue fact quarantines. Activation and authority-ending
terminalization share one linearizable CAS at that checked boundary; success
requires bidirectional evidence and remains success after terminalization.

At checked `B >= mutation_impossible_at`, that CAS first disarms mutation and
delivery/outbox and creates the uniquely supported terminal projection. Raw
`expires_at` alone never disarms or terminalizes. Byte deletion and compaction
wait for reconciliation and strict passage of their later deadlines.

Ordinary delivery/retry continues while active. After authority-ending
terminalization, only a valid `ACTIVATION_COMMITTED` attempt may recover the
identical 3,703-octet carrier through the seven-day success horizon, with exact
same-principal, environment, attempt, intent, and child equality. It is
explicitly expired/inert and causes no current-authority validation or
substitution, extension, outbox rearm, state advance, or second activation.
Issued-unactivated and pre-issue attempts return only
generic `expired / fresh attempt required`; their proof remains private for
reconciliation. Quarantine never auto-returns. After GC/equality-token
deletion, return only generic `gone / fresh attempt required`.

Checked retention from `expires_at`, with deletion only at protected
`B > deadline`, is:

- ordinary failure/stranded and issued-expired-unactivated exact private bytes:
  through `expires_at + 86,400,000 ms` (24 hours);
- activated exact authenticated inputs/result: through
  `expires_at + 604,800,000 ms` (seven days);
- ordinary compact typed terminal tombstone: through
  `expires_at + 15,552,000,000 ms` (180 days) minimum; and
- conflict/quarantine exact encrypted evidence: at least 180 days or reviewed
  incident resolution, whichever is later; its compact marker has no auto TTL.

Permanent/no-TTL anchors are candidate burns, allocated AccountId bindings,
attempt/intent/child/AccountId no-reuse indexes, activation/issue binding,
store/signer highs, quarantine digest marker, and principal-binding-erased and
result-GCed markers. Production restore includes these monotonic anchors;
old-only restore is forbidden. One canonical encrypted carrier blob is stored.
Acknowledgement may remove the outbox reference earlier; otherwise only the
authority-ending CAS at checked `B >= mutation_impossible_at` disarms/removes
it. Activated recovery uses the result record. Unissued wrapper bytes remain
ordinary stranded evidence through `expires_at + 86,400,000 ms`; only first
eligible GC with checked `B` strictly greater than that deadline, after
reconciliation/anchor replication, erases them while retaining digest and
permanent erasure marker.

Failure/pre-issue/issued-unactivated principal-equality state may erase earlier
once neither recovery nor activation depends on it. Activated principal-
equality state remains through the seven-day recovery horizon and erases only
at first eligible GC with checked `B > expires_at + 604,800,000`; its permanent
marker prevents stale-backup resurrection. Other policy/abuse retention remains
separate.

Authority-ending terminalization disarms first. GC reconciles every durability
domain, replicates terminal/permanent anchors, and removes leases/outbox. It
deletes 24-hour/seven-day sensitive bytes and compacts 180-day ordinary state
only at first eligible GC with checked `B` strictly greater than each deadline;
equality never suffices. Permanent and conflict state is never automatically
deleted. Restore merges monotonic highs/facts before evaluating time; missing
means unknown. Forward repair needs
complete matching evidence and dual control/audit and never re-signs, infers a
witness, substitutes authority, extends expiry, deletes burns, lowers floors,
or resurrects erased bytes. Mismatch quarantines.

The numeric service suite/provider/vector remains a separate operational
blocker, as do transport/API and activation schemas. This lifecycle closes the
second required reservation blocker but does not permit operational issuance
until the suite gate closes too. At this lifecycle checkpoint the exact
capability snapshot plus separate complete eligible-device, messaging-device,
and relationship-control commitments were next and had to precede revision-0
Genesis; the later exact capability-state gate now accepts them.

Focused post-edit timing/security, privacy/retention/GC, and adversarial
restore/cross-document consistency reviews returned `SHIP`; all findings are
handled and none is pending or rejected. Broader construction remains
`REVISE` pending activation and other open gates. No exact exposure/erasure/
anti-grinding, cross-domain transaction, or missing-anchor recovery claim is
made.

## Accepted Fresh-Account Activation Dependency Order

The project owner accepted this dependency correction on 2026-07-20. It is ordering
only. The remaining definition gates close in this order:

1. exact capability snapshot and separate complete eligible-device, messaging-
   device, and relationship-control commitments;
2. exact revision-0 `DeviceSetGenesis` and the prospective initial-grant
   possession/consent boundary;
3. fresh-account-specific preliminary issuer authorization and challenger
   ceremony;
4. exact provisioning binding and persist-before-sign readiness commitment;
5. final activation aggregate, current-issuer authorization, exact result, and
   one all-or-nothing CAS.

Step 2 defines the prospective proof contract; proof production still follows
its challenge and readiness inputs. The runtime DAG is:

```text
accepted intent and exact child artifacts
-> issued reservation
-> derived account-bound SRAA GrantVerifierDigest
-> exact capability snapshot plus complete eligible-device,
   messaging-device, and relationship-control commitments
-> exact SRDS DeviceSetGenesis revision 0
-> preliminary fresh-bootstrap issuer authorization
-> fresh-only challenger issuance and possession
-> provisioning binding and persist-before-sign readiness
-> InitialGrantGenesisConsentProof
-> final activation aggregate and current-issuer authorization
-> one all-or-nothing CAS
```

The accepted 264-octet existing-account enrollment challenge-issuance core
requires a nonzero current DeviceSet head. A fresh account has no current head
before Genesis, so that construction cannot be reused and no zero, absent, or
synthetic head is valid. A separate fresh-only challenger construction remains
open.

The initial grant cannot authorize its own creation. Its eventual strict-
hybrid proof is only possession and consent for the exact prospective grant/
Genesis target and remains inert until current-issuer final authorization and
the winning CAS. The reservation proof remains inert. Before that CAS, no
active or committed account, discovery, reachability, grant, or Genesis state
is published or externally visible. Privately staged artifacts needed for
challenge and readiness may exist only inside the authenticated creation flow;
they are inert, unpublished, and grant no authority. Publication dispatch
occurs only from the outbox committed by the winning CAS.

This correction assigns no commitment layout/digest, Genesis tuple/layout,
activation/challenge/binding/readiness schema, identifier, purpose, result,
suite, or transport value. The numeric suite/provider/vector requirement stays
a separate operational blocker. Activation architecture review is `REVISE`
until the prerequisites close. Focused post-edit security, protocol/DAG, and
cross-document consistency reviews returned `SHIP`; both substantive findings
and editorial cleanup are handled, and none is pending or rejected. Broader
M8-019 remains `REVISE`.

## Accepted Exact Capability Snapshot And Role Commitments

The project owner approved this capability-state gate on 2026-07-20. Under accepted
SRDS-1 encoding/frame `0x0001 / 0x0001`, schema `0x0001` is allocated for each
of four objects. Object-type and digest-purpose registries remain independent:

```text
object  purpose  exact core / typed digest
0x0001  0x0001   CapabilitySnapshotCore / CapabilitySnapshotDigest
0x0002  0x0002   CompleteEligibleDeviceSetCore /
                  CompleteEligibleDeviceSetCommitment
0x0003  0x0003   MessagingDeviceSetCore / MessagingDeviceSetCommitment
0x0004  0x0004   RelationshipControlDeviceSetCore /
                  RelationshipControlDeviceSetCommitment
```

Repetition across registries conveys no substitutability. Each digest is the
full 48-octet SHA-384 output over the exact SRDS frame and is accepted only
under its caller-expected typed tuple.

`CapabilitySnapshotCore` is exactly:

```text
offset  width       field
0       32          EnvironmentId
32      32          AccountId
64      48          CapabilityRegistryCommitment
112     4           entry_count: u32 big-endian
116     variable    entries[entry_count]

entry:
0       32          GrantId
32      32          GrantAuthorizationKeyId
64      8           grant_generation: u64 big-endian
72      2           verifier_profile_id: u16 big-endian
74      48          GrantVerifierDigest
122     2           capability_count: u16 big-endian
124     2*c         strictly increasing capability_ids: u16 big-endian
```

Each entry is `124 + 2*c` octets and the core is
`116 + sum(124 + 2*c)`. The fresh singleton includes exactly the accepted
generation-1 initial grant, its account-bound SRAA descriptor/digest, and all
five capabilities `0x0001..0x0005`. Its core/body/frame lengths are
250/256/272 octets and the exact frame header is:

```text
535244530001000100010001000001000001000000fa
```

The later non-Genesis zero-entry snapshot has `entry_count = 0`, exact
core/body/frame lengths 116/122/138, and exact header:

```text
5352445300010001000100010000007a000100000074
```

It is typed empty state, never absence or zero. Nonempty entries are strictly
increasing by raw `GrantId`. A leaf claims a candidate enabled-grant vector;
leaf parsing alone does not prove authoritative completeness or currentness.

`CompleteEligibleDeviceSetCore` is exactly:

```text
0       32          EnvironmentId
32      32          AccountId
64      48          CapabilityRegistryCommitment
112     2           selector_count: u16 big-endian = 2
114     4           capability ids [0x0004, 0x0005]
118     4           member_count: u32 big-endian
122     32*m        strictly increasing GrantId members
```

Its length is `122 + 32*m`; fresh core/body/frame lengths are 154/160/176
octets and its exact frame header is:

```text
535244530001000100020001000000a000020000009a
```

`MessagingDeviceSetCore` is exactly EnvironmentId, AccountId,
CapabilityRegistryCommitment, `capability_id = 0x0004` as u16, `member_count`
as u32, then strictly increasing 32-octet `GrantId` members. Its length is
`118 + 32*m`; fresh core/body/frame lengths are 150/156/172 octets and its
exact frame header is:

```text
5352445300010001000300010000009c000300000096
```

`RelationshipControlDeviceSetCore` has that identical layout and length under
its distinct tuple with `capability_id = 0x0005`. Fresh lengths are likewise
150/156/172 octets and its exact frame header is:

```text
5352445300010001000400010000009c000400000096
```

The three lists are mechanically derived entitlements: eligible is capability
`0x0004 OR 0x0005`, messaging is `0x0004`, and relationship control is
`0x0005`. Eligible MUST equal the exact union; messaging/control overlap is
legal. Fresh Genesis has the same singleton `GrantId` in all three typed
commitments.

Leaf validation requires exact raw cores. It resolves and reparses every exact
SRAA child under its full composite context, recomputes the verifier digest,
validates the immutable registry and each supplied manifest, derives all three
lists, reconstructs all cores/frames, and recomputes every typed root. This
proves canonical/internal identity and cross-leaf consistency only. A digest,
list, or backend assertion alone is insufficient. Fresh Genesis later derives
and byte-compares its singleton from the accepted intent/initial grant, real
AccountId, and account-bound SRAA. Link later derives and byte-compares the full
next snapshot and projections from the authenticated predecessor plus exact
authorized mutation under CAS. An arbitrary backend replacement is forbidden.
Counts are u32 and per-entry
capability counts are u16; checked arithmetic, schema caps before allocation,
and streaming validation are mandatory. The 20/at-least-200 support tiers are
not protocol maxima. Unknown, duplicate, or unsorted ids; duplicate `GrantId`,
grant-key id, or verifier digest; wrong type/family/registry; orphaned or
unresolvable children; projection/length mismatch; overflow; or trailing bytes
fail closed. With no enabled grants, canonical eligible core/body/frame lengths
are 122/128/144 and messaging/control lengths are each 118/124/140. These typed
empties are never absent/zero; Genesis requires the exact singleton.

These are pure content-addressed leaves. They omit chain/head/revisions, the
snapshot digest from role cores, provisioning fields, nonce/time/evidence,
suite, and transport. A later Genesis/Link parent atomically binds chain and
revisions plus all four digests. A bare root is identity only, never currentness,
capability, or authority. Only a separately authorized validator possessing all
four canonical raw leaves may bind the authenticated current or frozen head and
recompute projections, preventing mix-and-match. Root-only or opaque-view
consumers MUST NOT infer or revalidate membership and gain no entitlement or
currentness from a root. Later authenticated scoped evidence or raw-leaf access
is deferred to the consumer or Genesis/Link contract. An unchanged role vector
may reuse its content root; parent revisions prevent rollback.

Each role root changes exactly when its derived `GrantId` membership changes.
A change only to capabilities `0x0001..0x0003`, or to verifier/key/generation
data, changes the snapshot but not a role root unless membership changes. Exact
`eligible_set_revision` advancement is deferred to Genesis/Link. Consumers of
non-role changes fence the authenticated head and snapshot, never a role root
or revision alone. Role membership is entitlement, not provisioning readiness
or live private-key possession.

Provisioning verifier bundles, bindings, possession, readiness, HPKE, and
provisioning-auth data are excluded. Exact binding/readiness remains a later
dependency and is separately required for provisioning use and final
activation. Provisioning rotation MUST NOT churn these roots.

Raw leaves are account-private and access-gated at this gate, not public or
generally owner-device-readable. Typed roots may appear only in authenticated
owner-private DeviceSet head/state as later required, creating no standalone
retrieval right. Owner-device or other validator raw-leaf access requires later
purpose/capability-scoped authorization. Provisioning producers retain only the
accepted attempt-scoped opaque slot/count view, never raw sibling grant/key/
verifier ids or sibling manifests. Cores and roots are forbidden from
discovery, reachability, relationship/public tables, ordinary APIs, safe
inspector, logs, telemetry, and errors. Roots are correlation handles. Any
later peer-visible use requires a typed relationship/transcript-scoped wrapper.
Canonical roots have no random salt, Merkle tree, proof, or selective-disclosure
value.

The next gate at this checkpoint was exact revision-0 `DeviceSetGenesis` plus
the prospective initial-grant possession/consent boundary. The gate below now
accepts the exact Genesis allocation and consent split. Focused reviews of the
capability leaves returned `SHIP`; all findings are handled, and none is
pending or rejected.

### Exact revision-0 DeviceSet Genesis accepted - 2026-07-20

The project owner approved SRDS tuple object/schema/purpose
`0x0005 / 0x0001 / 0x0005` for `DeviceSetGenesisCore` under accepted encoding/
frame `0x0001 / 0x0001`. These are independent registries.

```text
offset  width  field
0       32     EnvironmentId
32      32     AccountId
64      32     DeviceSetChainId
96      8      device_set_revision:u64 = 0
104     8      eligible_set_revision:u64 = 0
112     32     initial_grant_id: GrantId
144     32     initial_grant_authorization_key_id
176     8      initial_grant_generation:u64 = 1
184     2      initial_grant_verifier_profile_id:u16 = 0x0001
186     48     initial_grant_verifier_digest
234     48     capability_snapshot_digest
282     48     complete_eligible_device_set_commitment
330     48     messaging_device_set_commitment
378     48     relationship_control_device_set_commitment
426            end
```

Profile `0x0001` is `StrictEd25519AndMlDsa65`. Core/body/frame sizes are
426/432/448 octets. The exact 22-octet header is:

```text
535244530001000100050001000001b00005000001aa
```

The typed Genesis digest is full SHA-384 over the exact frame.
`DeviceSetHeadDigest` is only a typed byte-preserving projection after complete
tuple/schema validation and becomes current only inside the winning activation
CAS. A staged Genesis MUST NOT populate current-head state. The Link arm and
tuple remain unallocated.

`DeviceSetChainId` is a distinct all-zero-invalid raw 32-octet namespace. After
verified reservation, the creating client locally CSPRNG-generates and durably
persists it before Genesis/preliminary proof; exact retries reuse it and the
exact bytes. Reservation/session verification grants no backend staging or
fencing authority. The first backend candidate/chain-id fence occurs only
atomically under a later exact preliminary current-`AccountAccessIssuer`
authorization binding environment/account, reservation/attempt/intent lineage,
chain id, Genesis digest, candidate identity, and cutoff. That schema is not
allocated; operational server staging/fencing remains forbidden until it
closes.

The id is not derived from AccountId, attempt, reservation, roots, or digest
and grants no authority. The later authorized transition enforces
`EnvironmentId x DeviceSetChainId` uniqueness; client/protocol reuse after
failure or abandonment is forbidden. One AccountId commits one Genesis. A
colliding presenting flow is generically rejected and quarantined without
mutating, quarantining, or leaking the accepted incumbent. Mismatches and
sibling candidates quarantine the presenting flow, never newest-wins. There is
no separate Genesis nonce/id.

The later preliminary-authorized fence creates a permanent/no-TTL monotonic
`EnvironmentId x DeviceSetChainId -> candidate/Genesis` anchor; the winning
activation CAS separately creates the permanent
`AccountId -> winning Genesis/activation` anchor. Storage carriers remain
deferred. Restore/merge accepts byte-identical compatible facts only; missing
means unknown/freeze, conflict quarantines, old-only restore is forbidden, and
abandonment/failure never permits GC or reuse. Client CSPRNG use is normative,
but malicious unbiasedness is unverifiable. No authority, winner, partition,
routing, policy, or other outcome depends on numeric properties of the chain id
or Genesis digest; first-candidate binding does not prove randomness or no
grinding.

Validation starts with the exact reservation environment/account and accepted
creation intent/children. It derives the real account-bound SRAA verifier and
reconstructs from raw leaves the exact singleton snapshot and three role
projections, then byte-compares every typed root. The Genesis initial-grant
composite equals the sole snapshot entry; each role leaf is the same singleton
GrantId; revisions are zero, generation is one, profile is exact, and every id
is typed/nonzero. Digest-only validation or backend replacement state is
forbidden. The schema fixes `UserDevice`; `grant_type` is not duplicated.

Genesis is private/inert before CAS and creates no account, grant, head,
discovery, reachability, challenger, publication, or other authority. The
one-winner CAS later makes the complete account/grant/Genesis/head/leaves state
current together under final issuer authorization. The core deliberately omits
duplicate schema, attempt/intent/reservation/activation lineage, issuer/
challenge/readiness/provisioning data, proof/TBS/signature/replay/counter/suite,
time/expiry/evidence/result/event/outbox/transport/CAS state. Historical
360/382-octet candidates omit the snapshot root and cannot be revived; the old
Genesis nonce and signer terminology are not current semantics.

Before and after CAS, the raw Genesis core/frame, typed head digest, chain id,
and embedded roots remain account-private/access-gated. They are forbidden from
discovery, reachability, relationship-public/public tables, ordinary APIs,
safe inspector, logs, telemetry, errors, and publication-outbox payloads.
Chain ids/roots/digests are correlation handles with no standalone lookup or
retrieval right. Later peer/device-visible use requires a separately authorized
purpose-scoped projection or wrapper.

`InitialGrantGenesisConsentProof` is accepted as an evidence name only. It
will use strict Ed25519 AND ML-DSA-65 under the exact prospective raw SRAA
verifier and prove key possession plus consent to the completed Genesis/
bootstrap target only. It grants no current-grant, creation, challenger,
publication, or CAS authority and performs no current-head/counter lookup. It
is produced only after fresh challenge, provisioning binding, and persist-
before-sign readiness. Its later TBS must bind typed environment/account, full
prospective grant context, Genesis digest, one later activation replay identity,
exact reservation/attempt/intent lineage, preliminary issuer and fresh
challenge/response evidence, provisioning binding/readiness, and final expiry/
cutoff. No consent core/TBS/wrapper/purpose/id/suite is allocated here.

The symbolic `DeviceSetGenesisAuthorization` is retired/reserved for later
final current-`AccountAccessIssuer` authorization. A prospective grant cannot
self-authorize; final issuer authorization plus the winning CAS is sole
creation authority. Focused security/non-circular-authority, byte-arithmetic/
canonical-parser, and privacy/state/cross-document consistency reviews returned
`SHIP`; all findings are handled, and none is pending or rejected. Broader
activation/M8-019 remain `REVISE`. At this Genesis-gate checkpoint, the next
owner gate was activation retry topology before exact preliminary authorization,
challenger, consent, and final-activation schemas. The preferred but unaccepted
direction was one immutable `InitialAccountActivationId` candidate per
reservation with exact retries; subordinate attempts would require sibling
terminalization.
Numeric suite/provider/vector remains a separate blocker. The topology is
accepted immediately below.

## Accepted Fresh-Account Activation Retry Topology

The project owner approved this first-slice topology on 2026-07-20. One issued
reservation has exactly one immutable activation/Genesis candidate, one
`InitialAccountActivationId`, and one challenge slot. There are no subordinate
or sibling attempts, replacement challenges, generation counters, or
deterministic challenge sequences. Candidate grant/provisioning keys, chain and
Genesis, and all four roots are immutable under the reservation. Any
deterministic second challenge is a forbidden subordinate attempt.

`InitialAccountActivationId` is a distinct typed nonzero raw 32-octet client-
CSPRNG id. After verified reservation the client durably persists it with the
exact `DeviceSetChainId`, Genesis bytes/digest, and complete immutable local
candidate before requesting preliminary authorization. It is not derived from
another id or digest and is not a bearer, lookup, currentness, or authority
token. Exact retry reuses it. Client-local persistence alone mutates nothing on
the backend. The later authorized fence enforces uniqueness of
`(EnvironmentId, InitialAccountActivationId)`. CSPRNG generation is normative,
but unbiasedness is unverifiable. No authority, winner, policy, partition,
shard, routing, cutoff, delay, response, or other outcome depends on numeric id
or digest properties. Collisions are internal/generic with no incumbent effect
or leak. Absolute anti-grinding is not claimed.

The first exact preliminary current-`AccountAccessIssuer` fence must
atomically/permanently bind the issued reservation and attempt/intent/children,
allocated AccountId, activation id, prospective grant, chain/Genesis, four
roots, provisioning-verifier tuple, and immutable cutoff inputs. It establishes
the reservation-to-sole-candidate and chain-to-candidate anchors. Reservation,
session, local persistence, and reservation proof cannot fence. Operational
backend fencing/staging is forbidden until that preliminary schema is accepted.

The conceptual milestones are local candidate, preliminary fenced, challenge
issued, possession accepted, readiness committed, consent accepted, final
authorized, and activation committed/result. No enum value is allocated. Every
server stage is an append-only zero-or-one single-assignment slot. Exact-byte
retry returns identical committed bytes, or uses an idempotent provider
operation proven to return those already committed bytes. After durable
operation-identity reservation, RNG/sign/encrypt/random-wrapper work never
reruns. Changed bytes conflict and quarantine the presenting flow. Missing
committed bytes before the retention deadline freeze/quarantine. Only a proven wholly
pre-durable empty slot permits first construction. Randomized bytes persist
before egress; uncertain durable state freezes and reconciles.

The sole challenge slot has conceptual reservation/burn, exact committed-but-
unemitted artifact, issued/emission-witness, and aborted-before-emit facts; no
enum is allocated. Only issued witness permits delivery/redelivery. A committed-
unemitted artifact transitions exactly once under the valid live fence to
issued or abort. Abort is never deliverable and terminalizes the activation.
Unresolved provider/network ambiguity freezes/reconciles and never opens a
slot. Definitive abort/failure yields the failed terminal; only actual conflict
adds quarantine.

Only one fresh-only challenge identity, whose exact identifier/type is
deferred, may ever be durably reserved. Before reservation/burn, provider call,
or emission, the challenger validates authenticated creation principal/session
and exact current preliminary authorization bound to reservation, activation,
candidate, and cutoff. Handles alone are insufficient. Wrong-principal, stale,
malformed, unbound, expired, or invalid input returns the same generic non-
mutating response and consumes nothing. A retry fills an empty slot only when
linearizable evidence proves no identity/fact/emission can exist; provider
failure follows the same rule. Once reservation/burn exists, abort-before-emit,
expiry, definitive invalidity/rejection, drift, or ambiguity consumes the slot.
Unauthenticated garbage does not. Only the exact persisted issued challenge may
redeliver while live. A fresh challenge requires fresh attempt/intent and every
child artifact; grant/provisioning ids, generations, and public/private keysets;
reservation/AccountId; activation id; and chain id. Only immutable registry/
profile constants carry; old identifiers remain burned.

One shared linearizable nonterminal/live fence gates every stage mutation,
emission, redelivery, and acceptance—challenge reserve/commit/issue, response,
readiness, consent, final authorization, CAS—and every abandon, expiry,
definitive fail/reject, or success terminal projection. Terminalization first
disarms all stage work. Explicit abandon is authenticated, exact-candidate-
bound, and single-assignment under the accepted creation principal/session or a
later exact non-extending authority. Disconnect, id knowledge, and unauthenticated
input cannot abandon.

Issued reservation expiry is the outer ceiling. Define `E = min(issued
reservation expires_at, every accepted child cutoff)` and checked `M = E + S`.
Every stage/challenge/emission/redelivery/acceptance/final authorization/CAS
independently requires `B - S < E`. At `B = E + S`, active work rejects;
time-derived expiry terminalization requires `B >= M`. Explicit authenticated
abandon, aborted-before-emit, definitive evidence-based fail/reject, conflict,
and success use their own accepted predicates/currentness and shared live fence
without waiting for `M`; success still requires `B - S < E`. Every cause
disarms mutation/emission first. Overflow freezes/rejects before emission. No
action extends/rebases `E`. `CLOCK_UNTRUSTED` freezes all stage transitions;
all abandon/reject/fail/conflict/expiry/success terminalization; all delivery,
redelivery, recovery, and reconciliation; and GC. It returns no bytes until
protected time recovers. A dead challenge cannot restart within remaining
outer time.

Only a proven wholly pre-durable empty slot permits first construction. Network
loss redelivers exact persisted issued bytes. Lost protected local candidate/
keys requires fresh creation. Concurrent identical work returns committed
bytes; different bytes/ids/roots reject and quarantine
only the presenting flow without modifying or disclosing the incumbent.
Ambiguous CAS outcome is reconciled from exact bidirectional evidence, never by
starting a sibling.

Preliminary and final issuer authorizations use distinct purposes and replay
domains. Preliminary only fences the candidate/permanent chain association and
permits one fresh challenger ceremony; it creates no account/grant/head/
publication. `InitialGrantGenesisConsentProof` remains possession/consent only.
Final authorization binds the exact completed aggregate and intended poststate
after all children and rechecks every currentness/cutoff predicate. No silent
newer-issuer substitution, re-signing, or extension is allowed; exact rotation
policy remains later. Final current-issuer authorization plus CAS is sole
creation authority.

The winning CAS atomically consumes the sole activation right, challenge,
final one-use current-issuer authorization, readiness, and consent and creates
the account, enabled
grant, four leaves, Genesis/head, provisioning binding/readiness, private
reachability, owner-private security event, terminal result, and publication
outbox. None exists or publishes before commit. The outbox excludes private
Genesis/head/chain/roots/activation-child evidence. Exact-success retry returns
the stored result; a changed aggregate conflicts. Ambiguity/result recovery
requires permanent winning activation/transaction identity plus bidirectional
agreement of the complete atomic output aggregate: account, enabled grant, four
leaves, Genesis/head, provisioning binding/readiness, private reachability,
security event, terminal-result digest/presence, publication-outbox identity/
state, and every other required output. Missing freezes; mismatch quarantines;
no result is synthesized. Present result bytes match their permanent digest.
Missing result is legal only with authenticated result-GCed marker and returns
generic gone.

Symbolic terminal classes are explicit abandoned-unactivated,
expired-unactivated, definitive rejected/failed-unactivated, activation
committed, plus conflict quarantine overlay. No value/storage enum is assigned.
Responses are generic and non-oracular.

Permanent/no-TTL logical anchors cover reservation to sole activation/
candidate; environment and activation id to reservation/account/chain/Genesis/
outcome; chain to candidate/Genesis; account to winner; and every later child
operation id to activation/exact digest/outcome. No-reuse, quarantine, clock/
generation high-water, result-GCed, and erasure facts are monotonic. Restore
merges byte-identical compatible facts only; missing is unknown/freeze,
mismatch quarantines, old-only cannot reopen/sibling, and success must match
the complete atomic output aggregate bidirectionally. Storage schemas remain
deferred.

Accepted reservation retention minima are inherited as lower bounds: failed
exact bytes remain through at least issued reservation expiry plus 24 hours,
successful exact inputs/results through at least issued reservation expiry plus
seven days, ordinary compact tombstones through at least issued reservation
expiry plus 180 days, and conflicts have no
automatic TTL. Exact activation-result schema and stage deadlines remain open.

All activation/child ids, candidate/Genesis/roots, challenge/binding/stage
digests/results are account-private and access-gated with no standalone
retrieval. They are forbidden from discovery, reachability, relationship-
public/public tables, ordinary APIs, safe inspector, logs, telemetry, errors,
and publication payloads. A later scoped wrapper is required. Responses remain
generic. The topology makes no anti-grinding claim across completely fresh
creation attempts.

The serialized fixed-candidate subordinate-child alternative is explicitly
deferred/rejected for the first slice. It would require parent/child ids,
supersession, sibling terminalization, budgets, additional restore facts, and
oracle controls. Dogfood may reopen it; implementation cannot introduce it
silently.

This gate allocates only the typed `InitialAccountActivationId` namespace and
topology semantics. It allocates no object/schema/purpose/evidence enum,
preliminary/challenge/response/readiness/consent/aggregate/result layout, TBS,
wrapper, child proof-id field, transport/API, suite, provider, or vector value.
Focused post-edit replay/lifecycle/restore, authority/privacy, and cross-
document consistency reviews returned `SHIP`; all findings are handled, and
none is pending or rejected. Broader activation/M8-019 remain
`REVISE`. Exact preliminary current-issuer authorization and fresh-only
challenger schema(s) are next; numeric suite/provider/vector stays a separate
blocker.

## Accepted Preliminary Activation Authorization And Fresh Challenger

The project owner approved this split on 2026-07-20. The exact preliminary current-
issuer object is allocated now; fresh challenger identity, decomposition, and
timing are accepted while exact HPKE/response tuples and numeric cryptographic
qualification remain deferred.

`InitialAccountActivationPreliminaryAuthorizationCore` is exactly 264 octets:

```text
offset  width  field
0       32     account_id: typed AccountId
32      48     account_id_reservation_core_digest:
                   typed AccountIdReservationCoreDigest
80      32     initial_account_activation_id:
                   typed InitialAccountActivationId
112     48     device_set_genesis_digest: typed DeviceSetGenesisDigest
160     48     provisioning_identity_verifier_bundle_digest:
                   typed ProvisioningIdentityVerifierBundleDigest
208     48     required_challenger_certificate_core_digest:
                   typed ProvisioningChallengerCertificateCoreDigest
256     8      expires_at: u64 POSIX milliseconds, big-endian
264            end
```

Its atomic SRAE result/object/schema/digest/evidence allocation is
`0x0005 / 0x0005 / 0x0001 / 0x0005 / 0x0005`; the signer is existing
`AccountAccessIssuer = 0x0002`. The exact 286-octet digest frame has fixed
22-octet header `5352414500010001000500010000010e000500000108`; the TBS and proof prefixes
are `5352414500010002000500010000009e` and
`53524145000100030005000100000ddf`. The dedicated result prefix is
`53524145000100050005000100000ef7`. Its 3,831-octet body is raw 264-octet core
then one inline 3,567-octet proof; total 3,847 octets. Exact offsets are result
prefix `0..15`, core `16..279`, proof `280..3846`, nested TBS `296..469`, and
strict-hybrid components `470..3846`. It has no optional/reference/generic-
pair/digest-only/alternate/trailing form.

Validation closes over exact raw artifacts: issued reservation plus intent and
three children, derived account-bound SRAA grant, four capability-state leaves,
Genesis, SRPV provisioning bundle, and one exact required challenger
certificate. Every typed digest is locally recomputed and byte-matched; the
reservation also matches its exact `ISSUED_DELIVERY_ENABLED` record. Handles,
global resolvers, same-width substitution, digest-only acceptance, and backend-
selected replacement state fail closed.

The certificate digest pins one exact current `ProvisioningChallenger`
certificate rather than one checkpoint. Preliminary issue and every challenge
operation require that same certificate in the current adopted checkpoint. A
successor checkpoint may retain it; any certificate substitution forces a
fully fresh creation attempt/candidate. The fixed `expires_at` is no later than
reservation/session, issuer certificate/checkpoint, required challenger-
certificate, and child cutoffs. No separate preliminary TTL is allocated and
nothing extends, refreshes, or substitutes it. Protected clock/skew,
same-principal/session, exact currentness, shared-fence, and the accepted two-
durability-domain exact-byte issuance discipline apply throughout. Preliminary
authority only permanently fences the sole candidate/chain and permits its one
fresh challenge; it creates none of the final account state.

The fresh-only challenge identity is distinct typed nonzero raw 32-octet
challenger-CSPRNG `FreshAccountActivationChallengeId`, never existing-account
`ChallengeId`. It is the sole permanent HPKE/challenge/issuance/response replay
slot, burned before randomized construction and never replaced after abort,
expiry, rejection, drift, or ambiguity.

The accepted fresh construction has separate header, fixed 64-octet plaintext
(32-octet secret plus independent 32-octet nonce), canonical Base-mode HPKE
envelope under the intent-bound X-Wing provisioning key, distinct
`ProvisioningChallenger` issuance core/proof, and distinct provisioning-auth
response core plus strict Ed25519-AND-ML-DSA-65 proof. HPKE alone does not
authenticate the challenger. The response proves the KEM private key through
plaintext recovery and both provisioning-auth private keys through the hybrid
proof, but grants no account/Genesis/activation authority. No current head is
invented, and no challenger-capability/profile object is introduced; exact
pinned-certificate/current-checkpoint validation fixes challenger policy.

Fresh challenge default/maximum is independently
`T = Tmax = 600,000 ms`; checked profiles may only shorten it. A longer value
requires separately reviewed trust policy and explicit re-trust. Expiry is
fixed no later than creation plus selected TTL, preliminary/reservation/session,
and exact challenger certificate/current checkpoint. Every later stage and CAS
rechecks the challenge, fence, membership, and accepted clock/skew predicates;
every client use requires checked `N - S < expires_at`, and first receipt also
requires checked `expires_at <= N + T_profile + S`, with equality allowed only
for that cap. Overflow/failure rejects without advancing the client floor. Ten
minutes is not an exact exposure ceiling under five-minute skew.

All preliminary/challenge/result state remains account-private and forbidden
from discovery, public/relationship/reachability state, ordinary APIs,
inspector, logs, telemetry, errors, and publication payloads. This gate assigns
no fresh HPKE/envelope/result, challenge-issuance or response numeric tuple,
proof wrapper, suite, provider, vector, transport, readiness, consent, final-
authorization, aggregate/result, or storage-enum value. Those remain later
gates. Focused security/authority/privacy, byte-arithmetic/canonical-parser/
registry, and cross-document reviews returned `SHIP`; every finding is handled,
with none pending or rejected. Exact provisioning binding and persist-before-
sign readiness are next, then consent and final activation.

## Accepted Binding/Readiness Dependency Correction

The project owner approved this correction on 2026-07-20 after usage-limit recovery and
three clean read-only design lanes. Fresh creation retains two separate future
objects: an immutable deterministic backend-private initial provisioning
binding, and a provisioning-auth-signed logged-in-readiness assertion. Both are
inert before final current-issuer authorization and the winning CAS.

Exact allocation is not yet safe. Provisional binding candidates of 336, 440,
and 456 octets disagreed because fresh challenge/response typed digests, client
provisioning-auth proof framing, and four readiness-input schemas are still
unallocated. None of those provisional sizes, fields, SRPV/SRDS/new-family
placements, frames, objects, schemas, purposes, or headers is accepted.

The corrected object-definition order is:

1. exact fresh challenge header/plaintext/HPKE envelope, challenger issuance
   core/proof, and provisioning-auth response core/proof;
2. exact canonical readiness leaves for protected initial-grant authority
   state, fresh account/profile/bootstrap state, device protocol/request-inbox
   public material, and pending private trusted-device reachability;
3. exact provisioning binding and readiness cores, family/tuples, and client
   provisioning-auth proof carrier;
4. initial-grant Genesis consent; and
5. final aggregate/current-issuer authorization/result/CAS.

The eventual binding strictly closes over raw recomputed environment/account/
activation, initial grant, SRPV bundle/revision/key generations, preliminary
authorization, fresh issuance/response, revision-0 Genesis, all four raw
capability-state leaves, and shared cutoff facts. Server-visible children are
recomputed and Genesis transitively rederives/byte-compares all four leaves.
Proof bytes stay external. It includes no readiness/consent/final
state, event/result/outbox, Link/current-head, or current-grant authority and
grants no authority.

Possession response proves only X-Wing plaintext recovery and strict Ed25519-
AND-ML-DSA-65 provisioning-auth key control at response time. It does not prove
persistence, continued possession, hardware properties, honest software, one
controller, or activation authority.

Readiness inputs are canonical semantic projections, never hashes of encrypted
stores, randomized storage ciphertext, private keys, labels, low-entropy
profile data, platform paths/handles, or serializer output. The earlier
existing-account sketch's symbolic `protected_local_authority_persist_ack_digest`
is not imported into fresh creation as a remote durability claim. A versioned
readiness profile instead specifies an honest-client persist/reopen/readback
procedure. `InitialAccountActivationId`
already names the sole binding/readiness slots, so no readiness nonce/id or
mutation id is added. Actual platform handles/provider state are local readback
inputs and never portable fields/digests. A compromised client can lie about
readiness; the signature is not remote durability evidence.

The client atomically persists complete pending state, exact binding, leaves,
retry lineage, and one readiness-sign reservation; reopens and validates them
from protected storage; signs once; persists exact randomized proof bytes
before egress; and retries only those bytes. Ambiguity after reservation
freezes/terminalizes and never re-signs. Backend staging is inert/write-once.
Submission uses only a later dedicated authenticated fresh-activation endpoint
bound to creation principal/session and activation lineage, with no standalone
listing/lookup. Login is exposed only after exact CAS-result recovery and
durable local pending-to-active transition and claims no hardware backing,
forensic durability, non-exportability, or future availability.

The client reopens/recomputes local-only leaves. Final issuer/CAS verifies their
signed typed digests/profile/proof without receiving private contents and
recomputes every server-visible raw child; it rejects wrong family, server-
visible digest-only substitution, mixed/retired key tuples, stale challenge, certificate/checkpoint drift,
expired fence, untrusted clock, changed projection/retry bytes, reachability
conflict, missing proof, partial output, or pre-CAS publication. No default
hardware/platform attestation is added; it would be a separate cross-platform
privacy/vendor-root/linkability/availability/recovery contract.

All artifacts remain account-private/non-oracular and inherit accepted
backend retention/restore/permanent-anchor rules where applicable. Local-only
leaf contents/handles/receipts remain protected-local state, are never uploaded,
and do not inherit retention merely from a backend tombstone. This correction
allocates no bytes, family/registry value, child schema, TBS/proof/carrier, readiness profile,
suite/provider/vector, transport, storage enum, consent, final authorization,
or result. Exact fresh challenge issuance/response evidence is next, then the
four readiness leaves. Focused authority/storage/lifecycle, dependency/DAG/
cross-document, and adversarial privacy/product-claims reviews returned `SHIP`;
every finding is handled, with none pending or rejected.

## HPKE Purpose Matrix

`HPKE header` means visible to the observers of that placement, not globally or
peer-visible. Provisioning and epoch-share AAD may contain account-private
identifiers that remain forbidden from contact-visible or public surfaces.

### Sealed invitation

- Header core: `SealedInvitationHeaderCore` — symbolic placeholder not yet laid
  out.
- Plaintext core: `V2BootstrapInvitation`.
- Envelope/container: `SealedInvitationEnvelope`.
- Recipient-key binding: `RequestSealTarget` from the shared invitation.
- Operation identity: invitation attempt/replay id.
- Producer authentication: none at sealed-envelope opening. Base-mode HPKE does
  not authenticate the initiator. The responder's later
  `InvitationPossessionProof` authenticates the invitation-key holder and reply,
  while the initiator's later role-key possession proofs authenticate newly
  presented bootstrap state; neither retroactively signs this envelope.
- Lifecycle: `InvitationAttemptReplayRecord` plus request custody/expiry state.

### Bootstrap reply

- Header core: `BootstrapReplyHeaderCore` — symbolic placeholder.
- Plaintext core: `BootstrapReplyPayload`, containing responder prelude and
  contribution material plus the invitation possession proof.
- Envelope/container: `BootstrapReplyEnvelope`.
- Recipient-key binding: the one-time reply-key record committed by
  `V2BootstrapInvitation` and the request-attempt binding.
- Operation identity: bootstrap-reply intent id.
- Producer authentication: embedded `InvitationPossessionProof` over the exact
  request/reply bindings.
- Lifecycle: `ReplyIntentReservationRecord` and responder replay/outbox state.

### Initial receive-key possession challenge

- Header core: `ReceiveKeyPossessionChallengeHeaderCore`.
- Plaintext core: `ReceiveKeyPossessionChallengePlaintext`.
- Envelope/container: `ReceiveKeyPossessionChallengeEnvelope`.
- Recipient-key binding: verified initial `ReceiveEpochManifest`.
- Operation identity: receive-key challenge id.
- Producer authentication: no challenge-sender proof is currently selected;
  only the role-correct signed response advances readiness.
- Lifecycle: challenge outbox/replay state and
  `ReceiveKeyPossessionResponse`.

### Provisioning-identity single successor challenge

- Header core: `ProvisioningIdentitySuccessorSingleHpkeChallengeHeaderCore`.
- Plaintext core:
  `ProvisioningIdentitySuccessorSingleHpkeChallengePlaintext`.
- Envelope/container:
  `ProvisioningIdentitySuccessorSingleHpkeChallengeEnvelope`.
- Closed profiles:
  - auth-only normal/recovery uses purpose/role
    `carried_hpke_possession`, the exact carried HPKE tuple, and the verified
    successor-request `content_digest` as its pending binding;
  - HPKE-unavailable/compromised and total-device future-only recovery uses
    purpose/role `future_only_successor_hpke_possession`, the exact proposed new
    HPKE tuple, and that same successor-request binding.
- Operation identity: one typed successor challenge id under the replacement id.
- Producer authentication: one post-envelope
  `ProvisioningIdentitySuccessorSingleChallengeIssuanceAuthorization`; Base-mode
  HPKE alone does not authenticate the challenger.
- Response: exactly one `ProvisioningIdentitySuccessorResponse`; every planned
  dual-response object is forbidden.
- Visibility/lifecycle: owner/backend-private pending challenge, expiry,
  one-use/replay, outbox, response, CAS, and tombstone state; never peer-visible.

### Planned provisioning-identity HPKE rotation challenge set

- Header core: `ProvisioningIdentitySuccessorHpkeChallengeHeaderCore`.
- Plaintext core: `ProvisioningIdentitySuccessorHpkeChallengePlaintext`.
- Envelope/container: exactly two
  `ProvisioningIdentitySuccessorHpkeChallengeEnvelope` values.
- Closed profiles/order:
  1. `predecessor_hpke_continuity` targets the trusted predecessor tuple and
     uses the verified predecessor-binding `content_digest`;
  2. `successor_hpke_possession` targets the proposed successor tuple and uses
     the verified successor-request `content_digest`.
- Operation identity: distinct typed challenge ids under one challenge-set and
  replacement id; purposes/roles and Info/AAD are non-interchangeable.
- Producer authentication: one post-envelope
  `ProvisioningIdentitySuccessorDualChallengeIssuanceAuthorization` over the
  ordered pair; Base-mode HPKE alone does not authenticate the challenger.
- Response: exactly one
  `ProvisioningIdentitySuccessorDualChallengeResponse`; all single-response
  evidence is forbidden.
- Visibility/lifecycle: owner/backend-private paired outbox, expiry, one-use/
  replay, response, CAS, and tombstone state; never peer-visible.

### Device provisioning package

- Header core: `ProvisioningPackageHeaderCore`.
- Plaintext core: `ProvisioningRolePayload`.
- Envelope/container: `ProvisioningPackage`.
- Recipient-key binding: complete verified `ProvisioningIdentityBinding` or
  successor binding record.
- Operation identity: provisioning package id under attempt/batch identity.
- Producer authentication: accepted dual evidence over the final attempt
  digest: current grant authorization plus the enrolled producer's strict
  hybrid provisioning-auth proof. Private package-membership delivery remains
  open; Base-mode HPKE itself does not identify the producer.
- Lifecycle: attempt/batch state, package custody/list/download/install,
  receipt, expiry, and cleanup records.

### Ordinary established message

- Header core: `EstablishedEnvelopeOuterHeaderCore`.
- Plaintext core: `EncryptedContentCore` containing one `TypedPayload`.
- Envelope/container: `EstablishedEpochEnvelope`.
- Recipient-key binding: verified active `ReceiveEpochManifest`.
- Operation identity: logical message id with client submission id as its
  distinct retry/submission binding.
- Producer authentication: one relationship-scoped sender-auth SRBE role proof.
- Lifecycle: send intent/outbox, replay/payload binding, custody, entitlement,
  listing, processed acknowledgement, cursor, and retention state.

### Epoch share package

- Header core: `EpochSharePackageHeaderCore`.
- Plaintext core: `EpochSharePayload`.
- Envelope/container: `EpochSharePackage`.
- Recipient-key binding: complete verified `ProvisioningIdentityBinding` or
  successor binding record.
- Operation identity: epoch-share package id.
- Producer authentication: provisionally reuses the accepted dual-evidence
  provisioning-attempt pattern; exact epoch-share authorization and private
  inclusion packaging remain open.
- Lifecycle: `EpochShareCustodyRow`, `EpochShareListRequest`,
  `EpochShareListPage`, `EpochShareInstallReceipt`, and local install/replay
  state.

## Invitation And Reciprocal Bootstrap

### `RequestSealTarget`

- Representation/protection: semantic core.
- Purpose/placement: exact first-contact HPKE target, embedded in the shared
  invitation capability and independently digest-referenced.
- Protection: hashed; not independently signed.
- Dependencies/open points: exact X-Wing public-key width and target lifecycle;
  needs one canonical name rather than existing target-token aliases.

### `AuthenticatedInvitationCapability`

- Representation/protection: standalone shared semantic object, authenticated later by possession
  of its invitation-auth key rather than by an embedded signature.
- Purpose/placement: out-of-band payload/link/QR carrying the exact seal target,
  invitation-auth public keyset, generation, expiry, and reuse policy.
- Visibility: contact-shared; never backend-public discovery material.
- Dependencies/open points: large hybrid public keys make inline QR unsuitable;
  link/payload/QR are encodings of one object, not separate object types.

### `InvitationCapabilityLifecycleRecord`

- Representation/protection: backend-private canonical object/state.
- Purpose: owner-authorized activation, retirement, expiry, revocation, revision,
  and predecessor history for an invitation capability.
- Proofs: account/grant authorization; the grant suite migration boundary is
  still open.

### `InvitationAttemptReplayRecord`

- Representation/protection: local protected state.
- Purpose: bind capability digest, attempt replay id, request/reply bindings,
  exact reply-envelope identity, and terminal outcome.
- Open points: retention, cleanup, and conflict/quarantine representation.

### `BootstrapPreludeSeed`

- Representation/protection: semantic core.
- Purpose: role-free participant seed committed before request/reply bindings
  and later incorporated into a completed bootstrap prelude.
- Placement: initiator seed encrypted in the invitation; responder seed revealed
  in the encrypted reply.

### `ResponderContributionCommitmentSeed`

- Representation/protection: semantic core.
- Purpose: commit responder contribution ids/nonces, initial control public
  keysets, and incoming context before final role assignment.
- Open points: exact keyset ids/generations and public-key ordering.

### `V2BootstrapInvitation`

- Representation/protection: HPKE plaintext core embedded in the existing sealed-request envelope.
- Purpose: carry attempt ids, capability digest, initiator seed/commitment, and
  the one-time bootstrap-reply HPKE key.
- Open points: integration between existing request framing and SRBE-1.

### `SealedInvitationHeaderCore`

- Representation/protection: symbolic HPKE header-core placeholder.
- Placement/visibility: request-route visible under the approved request privacy
  boundary, not public discovery metadata.
- Open points: exact authoritative fields, size bucket, and AAD purpose.

### `SealedInvitationEnvelope`

- Representation/protection: HPKE transport container.
- Purpose: transmit the encrypted `V2BootstrapInvitation` through the existing
  request route.
- Protection: HPKE Info/AAD/ciphertext integrity; no transport metadata may
  become contact authority.
- Open points: exact v2 header, key-binding object, purposes, and size cap.

### `RequestAttemptBinding`

- Representation/protection: reconstructed digest aggregate.
- Purpose: bind the capability, request envelope, reply key, invitation nonce,
  replay id, and exact sealed-envelope digest.
- Placement: reconstructed locally; later objects carry its digest.

### `ReplyIntentReservationRecord`

- Representation/protection: local protected state.
- Purpose: atomically reserve one reply intent, message id, payload id, and
  payload digest before the relationship opens.

### `ReplyAttemptBinding`

- Representation/protection: reconstructed digest aggregate.
- Purpose: bind the request attempt, reserved reply, responder prelude, and
  responder contribution commitment.

### `BootstrapReplyEnvelope`

- Representation/protection: HPKE transport container with a dedicated plaintext core.
- Purpose: return responder prelude/contribution material, invitation possession
  proof, and reserved human-reply binding to the one-time reply key.
- Open points: exact visible header/plaintext schemas, Info/AAD mapping, and
  sender-authentication policy.

### `BootstrapReplyHeaderCore`

- Representation/protection: symbolic HPKE header-core placeholder.
- Placement/visibility: visible only on the reciprocal bootstrap reply route.
- Open points: reply operation identity, request binding, expiry, and size
  bucket.

### `BootstrapReplyPayload`

- Representation/protection: symbolic HPKE plaintext core.
- Purpose: contain responder prelude/contribution material,
  `InvitationPossessionProof`, and the reserved human-reply binding.
- Open points: exact child order, inline/digest rules, and cap.

### `InvitationPossessionProofInput`

- Representation/protection: semantic core matching the contract's existing
  logical proof-input construction.
- Purpose: bind both attempt bindings, responder commitments, reply channel,
  construction tuple, expiry, and replay id.

### `InvitationPossessionProof`

- Representation/protection: one invitation-auth SRBE role proof over
  `InvitationPossessionProofInput`; exact embedded wrapper naming remains open.
- Placement/visibility: carried inside `BootstrapReplyPayload` and verified by
  the invitation initiator.

### `BootstrapPreludeCore`

- Representation/protection: semantic core.
- Purpose: completed participant prelude containing the seed plus request/reply
  bindings; later referenced by digest.

### `BootstrapInstanceCore`

- Representation/protection: reconstructed digest aggregate.
- Purpose: ordered commitment to both preludes/nonces, both attempt bindings,
  and the construction tuple; produces `bootstrap_instance_id`.

### `ContributionCore`

- Representation/protection: field-only semantic core.
- Purpose: bind one participant's role-assigned control public keysets and
  contribution context.

### `ContributionProofBundle`

- Representation/protection: candidate fixed multi-role proof wrapper around
  one `ContributionCore`.
- Proofs: outgoing sender-control possession plus incoming receive-control
  possession under distinct expected keysets/purposes.
- Placement/visibility: carried in encrypted bootstrap control traffic.
- Prefix ownership: unresolved; the core and complete wrapper identities must
  remain distinct.

### `BootstrapTranscriptCore`

- Representation/protection: reconstructed digest aggregate.
- Purpose: ordered commitment to invitation/possession proof, preludes,
  contributions, role-proof identities, bindings, contexts, and all initial
  control public keysets.

### `BootstrapTranscriptConfirmation`

- Representation/protection: multi-proof authenticated object.
- Purpose: participant confirmation of the exact transcript digest, roles, and
  contribution ids.
- Proofs: the participant's outgoing sender-control and incoming receive-control
  roles.

### `LocalRelationshipPinState`

- Representation/protection: local protected state.
- Purpose: atomically persist both direction pins, transcript/instance,
  construction tuple, replay state, manual-verification state, and closed lanes.

### `PinAck`

- Representation/protection: multi-proof authenticated object.
- Purpose: attest only that one endpoint completed its local atomic pin commit.
- Proofs: that endpoint's outgoing sender-control and incoming receive-control
  roles.

## Initial Heads, Possession, Readiness, And Opening

### `SenderAuthHead`

- Representation/protection: single-proof authenticated object.
- Purpose: certify the current relationship-scoped sender-auth hybrid public
  keyset and lifecycle for one canonical direction.
- Proofs: that direction's sender-control role.
- Aliases: initial sender-auth state/head, sender-auth manifest/certificate, and
  routine successor should be one family unless field differences require
  explicit variants.
- Open points: exact field list, activation/expiry, predecessor, rotation, and
  new-key possession rules.

### `ReceiveEpochManifest`

- Representation/protection: single-proof authenticated object.
- Purpose: certify one directional receive epoch, hybrid HPKE public key,
  generation, predecessor, activation/cutoff, expiry/usage ceilings, rotation
  class, and sender-auth policy.
- Proofs: that direction's receive-control role.
- Aliases: epoch manifest, receive manifest/head, initial receive head, and
  routine receive successor are one family unless explicit variants are needed.

### `RelationshipHeadPinRecord`

- Representation/protection: local protected state.
- Purpose: retain highest accepted receive, sender-auth, and control heads plus
  fork/quarantine state for each canonical direction.

### `ReceiveKeyPossessionChallengeHeaderCore`

- Representation/protection: HPKE header core.
- Purpose: bind transcript, direction, initial receive-head/key binding,
  challenge identity, and approved visible control metadata.

### `ReceiveKeyPossessionChallengePlaintext`

- Representation/protection: HPKE plaintext core.
- Purpose: carry the transcript-bound challenge nonce and exact head/PinAck
  context to the initial receive key.

### `ReceiveKeyPossessionChallengeEnvelope`

- Representation/protection: HPKE transport container.
- Purpose: prove only that a challenge was encrypted to the advertised receive
  key; successful opening is established by the separately signed response.
- Open points: no sender signature is currently specified; exact abuse and
  operation-id policy remains open.

### `ReceiveKeyPossessionResponse`

- Representation/protection: single-proof authenticated object.
- Purpose: prove decryption while binding the exact challenge, plaintext,
  encapsulation, heads, and retry identity.
- Proofs: the direction's receive-control role.

### `RelationshipReadiness`

- Representation/protection: single-proof authenticated object with a closed role/direction matrix.
- Instances: exactly four ordered instances: sender and receiver readiness for
  each canonical relationship direction.
- Purpose: bind transcript, heads, possession challenge/response, PinAcks,
  complete provisioning attempt/batches, expiry rule, and device/capability
  fence before activation.
- Open points: exact binding for attempts containing multiple batches.

### `ActivationProposal`

- Representation/protection: single-proof authenticated object.
- Purpose: sender proposes opening one direction after all four readiness
  objects exist.
- Proofs: direction sender-control role.

### `ActivationArmed`

- Representation/protection: single-proof authenticated object.
- Purpose: receiver proves the incoming state was durably armed before commit.
- Proofs: direction receive-control role.

### `ActivationCommit`

- Representation/protection: single-proof authenticated object.
- Purpose: sender commits opening after verifying the armed object.
- Proofs: direction sender-control role.

### `ActivationCommitAck`

- Representation/protection: single-proof authenticated object.
- Purpose: receiver acknowledges only after the incoming state is durably open.
- Proofs: direction receive-control role.

### `RelationshipOpenFinalization`

- Representation/protection: multi-proof authenticated object.
- Purpose: bind both committed directional lanes into one endpoint's final
  relationship-open decision.
- Proofs: the endpoint's outgoing sender-control and incoming receive-control
  roles.
- Proof cardinality: each finalization has exactly two role proofs.
- Exchange cardinality: exactly two endpoint-specific finalization objects under
  one schema, one produced by each endpoint. Exact cross-object ordering and
  digest membership remain open.
- Open points: exact fixed multi-proof slot composition; endpoint-specific cores
  and complete wrapper identities remain distinct even when the schema is
  shared.

### `LocalRelationshipOpenRecord`

- Representation/protection: local protected state.
- Purpose: atomically pair matching local and peer finalizations before exposing
  ordinary chat.

### `ReservedFirstReplyEnvelope`

- Alias rule: this is the earlier reserved human reply instantiated exactly once
  as an ordinary established envelope after local open, not a new wire type.

## Device-Set And Provisioning-Identity State

### `ProvisioningIdentityEnrollmentRequestCore`

- Representation/protection: backend-private semantic core plus separately
  versioned authority-selected enrollment authorization.
- Purpose: bind one current or proposed grant and exact DeviceSet/capability
  snapshot to one proposed logical provisioning identity containing an X-Wing
  HPKE key and an independently generated Ed25519 plus ML-DSA-65 auth keyset.
- Mutation boundary: this request is a proposal, not the completed current-
  grant enrollment mutation. A later distinct completed-enrollment mutation
  core must bind the accepted outcome; proof bytes remain outside its SRDS
  semantic head.
- Binding rule: the complete request names both key ids, generations, exact
  SRPV KEM-public-key/auth-verifier profiles and public-key bytes, proposed
  identity/binding revision, predecessor state, and nonce. The full application
  HPKE suite and auth proof/TBS framing remain later gates. Later objects resolve
  the pair through its accepted binding digest, never through two independently
  selected current-key lookups.
- Open points: exact backend grant-signature migration/encoding and numeric
  schema layout.

### `FutureOnlyUserDeviceGrantRequestCore`

- Representation/protection: backend-private semantic core referenced by a
  separately versioned account-access authorization.
- Purpose: bind one proposed `user_device` grant verifier, the exact versioned
  default capability template, complete provisioning-enrollment request, frozen
  DeviceSet head, retry identity, and explicit
  `future_only_per_relationship` boundary.
- Authority boundary: this request is not an enabled grant, bearer session,
  predecessor proof, relationship-continuity proof, history/backup entitlement,
  controller grant, or general grant-management power.
- Grant-identity boundary: its account, grant, and authorization-key ids use the
  accepted distinct raw 32-octet typed values, and its proposed generation uses
  the accepted backend `grant_generation` rules and exact SRAA-1 strict-hybrid
  verifier core/profile/digest framing. The exact AccountId allocation ceremony
  and complete account-authority TBS/proof/evidence contracts remain open.

### `AccountAccessFutureOnlyEnrollmentAuthorizationCore`

- Representation/protection: backend-private semantic core. The issuer role and
  strict service hybrid algorithm/composition are closed; exact service
  framing, exact certificate/checkpoint cores, and lifecycle/custody profile
  are closed; the suite id and numeric lifecycle values remain open.
  Credential factors and recovery policy belong to the separately versioned
  account-access contract.
- Purpose: bind one successful authentication event/session and exact
  `AccountAccessIssuer` identity/key/generation and authentication/security-
  policy revisions to one future-only grant request,
  frozen DeviceSet state, owner-verifiable policy checkpoint, locally accepted
  capability-template registry, required challenger record/policy, activation
  mode, time bounds, and one-use nonce.
- Default rule: `default_immediate` requires no active sigRelay device,
  preserved session, relationship secret, or cooling-off delay; `issued_at` is
  present and `not_before` is the canonical absent marker.
- Hardened rule: `policy_hardened` may require prior opt-in co-approval, delay,
  or staged capabilities. Downgrade resistance is conditional on the separate
  account-access contract supplying an owner-verifiable issuer trust anchor and
  authenticated monotonic policy checkpoint.

### `AccountAccessFutureOnlyEnrollmentAuthorization`

- Representation/protection: opaque, domain-separated
  `AccountAccessIssuerEnrollmentProof` over the exact authorization core;
  M8-019 does not define passwords, passkeys, MFA,
  credential storage, anti-abuse, discovery, or recovery by implication.
- Algorithm/composition: the issuer generation uses its dedicated strict
  Ed25519-and-ML-DSA-65 service hybrid keyset over one identical canonical
  service-evidence TBS under the closed issuer-enrollment purpose.
- Purpose: authorize exactly one credential-authenticated future-only device
  activation without circular dependence on an existing `user_device` grant.
- Fail-closed boundary: cannot authorize entitlement preservation, arbitrary
  links or capabilities, predecessor evidence, old relationship roles,
  package/history retrieval, controller power, or recovery-factor management.

### `CredentialFutureOnlyDeviceActivation`

- Representation/protection: backend-private activation aggregate referenced by
  the closed DeviceSet mutation class.
- Purpose: commit the exact grant request, account-access authorization,
  challenge issuance/response, complete provisioning binding, logged-in
  readiness, pending private reachability, resulting commitments, and mutation
  id consumed by one atomic CAS.
- Atomicity: failure or drift leaves no enabled grant, binding, partially
  consumed authorization, or capability-selected post-state.
- Security event: the same CAS must durably create one immutable owner-private
  event as an exact deterministic projection of the authenticated activation.
  Its fixed class is
  `credential_authenticated_future_only_user_device_activated`; its required
  fields are the event id, activation content digest, grant-request digest,
  provisioning-binding digest, readiness and pending-reachability digests,
  expected/resulting DeviceSet and eligible-set revisions, resulting eligible-
  set and capability commitments, activation cutoff, and mutation id. Empty,
  omitted, caller-selected, relabelled, or later rewritten event contents
  reject. The construction is acyclic because the activation carries only the
  predetermined event id, not the projected body or digest. Notification
  delivery is asynchronous and cannot gate, roll back, or invalidate the
  accepted activation.

### `AccountAccessFutureOnlyActivationAuthorizationCore`

- Representation/protection: backend-private semantic core binding the
  `AccountAccessIssuer` identity/key/generation, preliminary enrollment-
  authorization digest, exact completed activation aggregate, exact next
  DeviceSet-link content digest including its nonce, and the unchanged account
  security-policy revision.
- Purpose: close the authorization gap between a preliminary future-only grant
  request and the final post-challenge DeviceSet state without a digest cycle.

### `AccountAccessFutureOnlyActivationAuthorization`

- Representation/protection: opaque, domain-separated
  `AccountAccessIssuerActivationProof` over the final activation-authorization
  core, external to the DeviceSet link it authenticates.
- Algorithm/composition: the expected issuer generation uses the same dedicated
  logical hybrid keyset but the distinct closed issuer-activation purpose and
  replay namespace; enrollment proof bytes cannot substitute.
- Purpose: authorize exactly one final
  `credential_authenticated_future_only_grant_enable` link; the preliminary
  enrollment authorization alone cannot append.
- Replay boundary: any different challenge, binding, post-state commitment,
  link nonce, policy revision, or DeviceSet branch rejects.

### `FutureOnlyLoggedInReadinessCommitment`

- Representation/protection: strict-hybrid provisioning-auth proof over one
  persist-before-sign device-local readiness core, bound into the final
  activation authorization and CAS.
- Purpose: bind durable protected local grant state, recovered account/profile
  state, device-owned protocol/request-inbox public material, pending private
  reachability, and the complete provisioning binding before the app reports
  login success.
- UX boundary: technical retry may remain in automatic setup, but default mode
  cannot ask for another device or a second human approval. Grant/provisioning
  activation alone is not a truthful logged-in state.

### `ProvisioningChallengerCapabilityRecord`

- Representation/protection: pre-existing backend-private typed
  `ProvisioningChallenger` record authenticated by the closed challenger role
  and strict service hybrid algorithm/composition using the fixed component
  codec. Exact SRAE-1 dispatch, semantic-core digest framing, and the 174-octet
  TBS plus the outer wrapper and lifecycle/custody profile are closed;
  the exact certificate and checkpoint cores plus timing/clock/retained-lineage
  policy are closed; remaining canonical service-core schema/purpose
  assignments, numeric suite id, and policy/profile encoding remain open.
- Purpose: bind challenger identity/key/generation, allowed challenge profile,
  a tagged enrollment-authority reference, exact enrollment request and
  predecessor state, required challenger policy, validity interval, and nonce.
- Credential branch: the account-access enrollment authorization binds this
  exact record/core and policy; the final activation authorization binds the
  resulting challenge-issuance core digest and separately verifies its exact
  proof.
- Acyclicity: the credential authority reference contains the preassigned
  enrollment-authorization id and request digest, not the authorization digest.
  The completed record digest may therefore be bound by that preliminary
  authorization. The current-grant arm may use its pre-existing grant-
  capability authorization digest.
- Closed topology: this role's identity, key/keyset, generation, proof type and
  domain, authorization path, and replay namespace are distinct from
  `AccountAccessIssuer`. Both roles may be sigRelay-operated, which is
  separation of duties rather than organizational independence.
- Algorithm/composition: the expected challenger generation uses its own
  independently generated strict Ed25519-and-ML-DSA-65 service hybrid keyset
  under the closed challenger-capability purpose. Root proof and challenge-
  issuance purposes cannot substitute.
- Trust bootstrap: resolves through the selected profile's immutable typed
  `EnvironmentId` and pinned protocol root. TLS endpoint authentication is a
  separate cumulative check. Environment mismatch rejects before challenger,
  authority, state, replay, or key lookup.
- Open points: exact remaining service-core schemas and purpose assignments,
  service suite id, key-successor evidence, and policy/profile encoding.

### `ServerTrustProfile` / `ServerProfileTrustProposal`

- Representation/protection: client-local public trust configuration and one
  typed public file/link/QR import proposal; neither is an SRBE wire object,
  account secret, grant, or relationship authority.
- Purpose: select configured HTTPS/WSS endpoints, a human-readable environment
  label, immutable typed 32-octet protocol `EnvironmentId`, and a pinned offline
  protocol-root descriptor/fingerprint before account discovery, lookup,
  authentication, or session resumption. The protocol id is all-zero-invalid
  and is not ad-hoc derived from an endpoint, label, or root fingerprint.
- Built-in/custom rule: the official profile cannot be shadowed or replaced;
  explicitly reviewed custom profiles are supported, and custom distributions
  may preinstall them but are optional.
- State boundary: account identity, credentials, sessions, grants, DeviceSet,
  protected state, caches, replay/idempotency state, and derived namespaces are
  profile/environment scoped.
- Import/conflict rule: proposals contain no account secrets and require review
  of endpoint, environment, and root fingerprint. Contact/invitation payloads
  cannot install profiles. The same environment with another root is a hard
  conflict requiring explicit re-trust, never automatic update.
- Authority rule: TLS and protocol-root checks are distinct and cumulative.
  Authority artifacts bind the environment directly or through one
  unambiguous authenticated chain without contradictory duplicate fields;
  mismatch rejects before lookup.
- Federation boundary: multiple profiles are client-side multi-tenancy only.
- Open points: remaining exact service-core schemas/purpose assignments,
  service suite id, service-key successor evidence, policy/profile encoding,
  import/export encoding and fingerprint format,
  custom TLS CA/development-endpoint policy, profile storage/sync/CRUD/UI/
  switching, account discovery, owner-controlled hardened checkpoints, and
  federation.

### `ProvisioningIdentityPossessionChallengeHeaderCore`

- Representation/protection: backend-private HPKE header core.
- Purpose: bind a fresh one-use challenge to the complete enrollment-request
  digest, exact proposed HPKE key, `challenger_capability_core_digest`, expected
  predecessor state, expiry, and plaintext-length bucket.
- Acyclicity: the challenger-capability record is persisted first and its
  digest excludes this challenge header, envelope, and response.
- HPKE binding: the complete verified enrollment request supplies the proposed
  recipient-key binding; challenge-only use is distinct from active package or
  epoch-share encryption.
- Open points: exact challenger semantic-core schema/purpose assignments,
  service suite id, and exact Info/AAD profile and layout. The outer service-
  proof wrapper and initial TTL/replay policy are closed elsewhere above.
- Default availability: the credential-login branch permits an online
  `ProvisioningChallenger` selected through the exact account-access-
  authorization binding and never requires another user device. Enrollment
  authorization and challenge issuance are non-interchangeable claims under
  distinct typed identities, keys/keysets, generations, proof types/domains,
  authorization paths, and replay namespaces. Same-operator separation is not
  malicious-service independence, so the possession claim retains the
  challenger-collusion residual.

### `ProvisioningIdentityPossessionChallengePlaintext`

- Representation/protection: HPKE plaintext core containing a fresh 256-bit
  secret and no key material.
- Purpose: supply a value recoverable through the proposed X-Wing private key;
  this is not exclusive knowledge because the challenger created it.

### `ProvisioningIdentityPossessionChallengeEnvelope`

- Representation/protection: Base-mode HPKE transport aggregate over the exact
  challenge header/plaintext, encapsulation, ciphertext, and terminal envelope
  digest.
- Boundary: Base-mode HPKE does not authenticate the challenger; exact issuer
  authentication is supplied separately after this envelope digest exists.

### `ProvisioningIdentityPossessionChallengeIssuanceCore`

- Representation/protection: backend-private, account-scoped, body-only SRAE
  semantic core outside the HPKE envelope; its exact accepted body is 264
  octets and its complete semantic-core digest frame is 286 octets.
- Purpose: bind the exact completed challenge-envelope digest to the exact
  enrollment request, direct typed `AccountId`, `challenge_id`, pre-existing
  `challenger_capability_core_digest`, current typed `DeviceSetHeadDigest`, and
  expiry. `challenge_id` is the sole replay/idempotency/HPKE operation id.
- Acyclicity: constructed only after the envelope digest; the envelope does not
  include this core or its authorization.
- Registry tuple: core object `0x0001`, schema `0x0001`, digest purpose
  `0x0001`, evidence purpose `0x0001`, legal signer role
  `ProvisioningChallenger = 0x0003`; the four `0x0001` values are independent
  registry assignments.
- Lifecycle: the trusted clock, initial TTL/skew, and operational replay-
  retention policy is accepted above. SRDS-1 framing and the later exact
  DeviceSet Genesis tuple/layout are accepted; the referenced request/envelope
  and DeviceSet Link tuple remain required for vectors and implementation.

### `ProvisioningIdentityPossessionChallengeIssuanceAuthorization`

- Representation/protection: domain-separated
  `ProvisioningChallengerIssuanceProof` by the authorized
  `ProvisioningChallenger` over the exact issuance core.
- Algorithm/composition: strict Ed25519-and-ML-DSA-65 service hybrid proof under
  the closed initial-enrollment-challenge-issuance purpose; it cannot be
  replaced by a challenger-capability, successor-issuance, or root proof.
- Purpose: authenticate who issued this exact Base-mode HPKE envelope before the
  proposed device decrypts or signs a response.
- Delivery: this initial challenge-issuance proof is supplied inline and
  authenticated before Base-mode HPKE open.
- Open points: service suite id, key-successor evidence, and policy/profile
  encoding.

### `ProvisioningIdentityPossessionResponseCore`

- Representation/protection: backend-private semantic signed core.
- Purpose: bind the decrypted challenge/plaintext digest, exact challenge
  envelope, complete enrollment request, both proposed key identities and
  generations, exact challenge-issuance core digest, and response nonce; the
  accepted issuance proof is separately resolved and verified.

### `ProvisioningIdentityPossessionResponse`

- Representation/protection: one provisioning-auth authenticated object.
- Proof: strict Ed25519 **AND** ML-DSA-65 over one identical typed TBS under the
  proposed auth keyset. Missing, reordered, duplicated, mismatched-generation,
  unknown, or invalid components fail closed; exact retry reuses persisted
  bytes.
- Security claim: against a non-colluding authorized challenger, demonstrates
  joint protocol control of both private-key families during the ceremony. A
  challenger can disclose the plaintext to an auth-key holder, and cooperating
  holders can relay it, so this is not unconditional possession proof or proof
  of hardware co-residency, non-exportability, honest software, one human
  controller, or continued possession.
- Boundary: this backend-private evidence must receive an explicitly versioned
  schema and must not inherit relationship-role SRBE framing by implication.

### `ProvisioningIdentityBinding`

- Representation/protection: immutable backend-private accepted binding and
  DeviceSet mutation target.
- Purpose: pair the complete request and possession-response digests with both
  exact key families and the accepted DeviceSet/grant/capability state.
- Activation: one CAS consumes the challenge, appends the authorized DeviceSet
  mutation, and activates the exact pair. State drift requires a fresh ceremony;
  reused identities with different bytes conflict/quarantine.
- Acyclicity: names the accepted predecessor-head digest, predetermined
  effective DeviceSet revision, and activating mutation id, not the resulting
  DeviceSet-link digest. The link commits the completed activation/binding.
- Lifecycle: one monotonic binding revision contains independently versioned
  complete HPKE/auth tuples. A carried tuple is byte-identical; only a rotated
  family's generation advances, and every change creates a new complete binding.

### `ProvisioningIdentitySuccessorRequestCore`

- Representation/protection: backend-private semantic signed core.
- Purpose: bind the exact predecessor, complete old/new HPKE and auth tuples,
  carry/rotate actions, changed-family bitmap, transition/reason class,
  entitlement mode, DeviceSet/capability snapshot, grant generation/capability,
  counter/mutation identity, and nonce.
- Invariants: successor binding revision is exactly predecessor plus one; a
  carried tuple is identical; a rotated tuple has a fresh id/public key and
  generation exactly plus one; at least one family changes; suite migration is
  a separately typed transition.
- Matrix: normal auth-only rotation carries HPKE and rotates auth; auth loss/
  compromise also requires that pair; HPKE loss/compromise requires HPKE
  rotation and future-only; total-device loss/compromise rotates both and is
  future-only. Planned HPKE rotation requires a current unfenced, trusted,
  available predecessor, HPKE rotation, the complete dual-challenge proof, and
  preserved entitlement.
  A declared unavailable/compromised family cannot carry, the changed bitmap
  must equal the actions, and every unlisted combination fails closed.
- Evidence schema matrix: auth-only transitions select exactly the single
  carried-HPKE family; HPKE/total future-only transitions select exactly the
  single new-HPKE family; planned rotation selects exactly the dual family.
  Authorization directly names that selected family and exact response/evidence
  digests; the binding directly names the family/response and commits evidence
  transitively through the authorization-core digest. Every cross-family object
  or digest rejects.

### `ProvisioningIdentitySuccessorSingleHpkeChallengeHeaderCore`

- Representation/protection: backend-private HPKE header core selected only by
  a non-dual successor transition.
- Purpose: bind either `carried_hpke_possession` or
  `future_only_successor_hpke_possession` to the complete successor request,
  exact target tuple, predecessor/DeviceSet state, challenger capability,
  expiry, and challenge id.

### `ProvisioningIdentitySuccessorSingleHpkeChallengePlaintext`

- Representation/protection: HPKE plaintext core containing one fresh 256-bit
  secret and nonce.

### `ProvisioningIdentitySuccessorSingleHpkeChallengeEnvelope`

- Representation/protection: Base-mode HPKE aggregate over the exact selected
  single-challenge header/plaintext, encapsulation, ciphertext, and envelope
  digest.
- Cardinality: exactly one; every dual envelope/response family is forbidden.

### `ProvisioningIdentitySuccessorSingleChallengeIssuanceCore`

- Representation/protection: backend-private semantic signed core created only
  after the single envelope digest exists.
- Purpose: bind the exact role/envelope to the request, predecessor/DeviceSet
  state, challenger capability, expiry, and issuance nonce without a cycle.

### `ProvisioningIdentitySuccessorSingleChallengeIssuanceAuthorization`

- Representation/protection: domain-separated
  `ProvisioningChallengerIssuanceProof` over the exact complete
  `ProvisioningIdentitySuccessorSingleChallengeIssuanceCore`.
- Algorithm/composition: strict Ed25519-and-ML-DSA-65 service hybrid proof under
  the closed successor-single-challenge-issuance purpose and replay namespace.
- Purpose: authenticate the exact Base-mode HPKE envelope before decrypt/sign.

### `ProvisioningIdentitySuccessorHpkeChallengeHeaderCore`

- Representation/protection: backend-private HPKE header core.
- Purpose: bind one role-labelled predecessor-continuity or successor-
  possession challenge to the same replacement/request, exact recipient HPKE
  tuple/binding, DeviceSet head, challenger capability, expiry, and challenge
  set.
- HPKE binding: predecessor uses the recomputed `content_digest` of the complete
  accepted predecessor binding; successor uses the verified grant-authorized
  successor-request `content_digest` as a pending challenge-only binding.
  Distinct roles/operation ids enter Info/AAD.

### `ProvisioningIdentitySuccessorHpkeChallengePlaintext`

- Representation/protection: HPKE plaintext core containing one fresh 256-bit
  secret and nonce.
- Independence: predecessor and successor values plus HPKE randomness are
  generated independently; equality or reuse rejects the challenge set.

### `ProvisioningIdentitySuccessorHpkeChallengeEnvelope`

- Representation/protection: Base-mode HPKE aggregate over one exact role-
  labelled header/plaintext, encapsulation, ciphertext, and envelope digest.
- Cardinality: planned rotation requires exactly two envelopes in fixed
  predecessor-then-successor order; missing, extra, duplicate, reversed, or
  cross-request/binding entries fail closed.

### `ProvisioningIdentitySuccessorDualChallengeIssuanceCore`

- Representation/protection: backend-private semantic signed core created only
  after both envelope digests exist.
- Purpose: atomically bind the exact ordered pair, challenge set/request,
  predecessor/DeviceSet state, challenger capability, expiry, and nonce.
- Acyclicity: neither envelope contains this later issuance core/proof.

### `ProvisioningIdentitySuccessorDualChallengeIssuanceAuthorization`

- Representation/protection: domain-separated
  `ProvisioningChallengerIssuanceProof` over the exact complete
  `ProvisioningIdentitySuccessorDualChallengeIssuanceCore`.
- Algorithm/composition: strict Ed25519-and-ML-DSA-65 service hybrid proof under
  the closed planned-dual-challenge-issuance purpose and replay namespace.
- Purpose: authenticate one exact old/new challenge pair; two unrelated issuer
  proofs cannot be spliced into a continuity ceremony.

### `ProvisioningIdentitySuccessorDualChallengeResponseCore`

- Representation/protection: planned-rotation backend-private semantic signed
  core.
- Purpose: bind the complete successor request, predecessor binding, successor
  tuples/revision, preserved-continuity policy, atomic dual-issuance core digest,
  and both role-labelled envelope/plaintext digests in fixed predecessor-then-
  successor order; the accepted issuance proof remains separately mandatory.

### `ProvisioningIdentitySuccessorDualChallengeResponse`

- Representation/protection: strict-hybrid proof by the proposed successor auth
  keyset over the complete dual-response core.
- Evidence boundary: current grant authority and trusted predecessor-auth
  authority remain separately mandatory; this proof substitutes for neither.
- Security claim: coordinated protocol access to both HPKE keys and successor
  auth only against a non-colluding challenger, not exclusive possession,
  secure deletion, hardware continuity, or historical-data availability.

### `ProvisioningIdentitySuccessorResponseCore`

- Representation/protection: backend-private semantic signed core.
- Purpose: bind the complete successor request, predecessor binding, successor
  tuples/revision, continuity policy, exact single-issuance core digest, and the
  one transition-selected envelope/plaintext evidence record; the accepted
  issuance proof remains separately mandatory.

### `ProvisioningIdentitySuccessorResponse`

- Representation/protection: strict-hybrid proof by the proposed successor auth
  keyset over one identical typed TBS.
- Auth-only rule: a fresh challenge targets the exact carried HPKE tuple and the
  proposed new auth keyset signs the response; historical enrollment proof is
  insufficient.
- Future-only rule: the fresh challenge targets the exact proposed new HPKE
  tuple and the successor auth key signs the same closed single-response schema.
- Boundary: challenger disclosure/collusion remains the previously recorded
  residual.

### `ProvisioningIdentitySuccessorAuthorizationCore`

- Representation/protection: backend-private common authorization core created
  after the successor response.
- Purpose: bind the request/response/challenge evidence, predecessor/successor
  revisions, continuity mode, matrix-selected evidence-family discriminator and
  exact response/evidence digests, exact DeviceSet/capability state, grant/
  counter/retry identity, and nonce without including its own proof digests.
- Evidence: current grant authorization is always required. Normal rotation
  also requires predecessor-auth proof; auth-unavailable/compromised recovery
  requires one canonical absent marker, no predecessor-proof bytes, and
  separately typed recovery-capable grant authority. A trusted predecessor auth
  tuple requires its exact proof digest; arbitrary ignored proof bytes fail.

### `ProvisioningIdentitySuccessorBinding`

- Representation/protection: immutable accepted successor record referenced by
  the corresponding DeviceSet mutation.
- Purpose: commit the complete successor tuples and all request/response/
  authorization digests plus the transition-selected evidence family under one
  new binding revision.
- Acyclicity: names the predetermined DeviceSet revision and mutation id but not
  the resulting link digest; the link commits this completed binding digest.
- CAS: consumes every challenge, advances the grant counter, fixes the cutoff,
  fences the predecessor, and activates one successor. Concurrent/crossed
  successors never merge.

### `ProvisioningIdentityRecoveryFence`

- Representation/protection: separately typed current-grant-authorized
  DeviceSet mutation and state transition.
- Purpose: immediately disable a binding suspected of auth, HPKE, or total-
  device compromise, affected by HPKE unavailability, or affected by total-
  device loss, before successor construction; repair may proceed with no
  active provisioning binding.
- Binding: the later successor request names the exact fenced DeviceSet head
  and predecessor binding digest. The fence is not bypassed or folded into a
  delayed activation that leaves compromised authority live.

### `ProvisioningIdentityReplacement`

- Alias rule: lifecycle operation composed from the successor request,
  challenge/response evidence, authorization core/proofs, accepted binding, and
  DeviceSet CAS state; not an additional cryptographic object.
- Auth-only continuity: may preserve the existing entitlement only when the
  complete HPKE tuple is carried unchanged, freshly challenged with the new
  auth keyset, the exact authority path succeeds, and any suspected compromise
  is scoped to auth. Old-binding packages remain inert and must be freshly
  reissued to the new binding.
- Planned HPKE continuity: may preserve the boundary only through the complete
  atomic old/new dual-challenge set. Failure of either half tombstones that
  branch; it cannot be rewritten or partially reused as future-only recovery.
- Reauthentication/recovery authority proves permission to replace, not old-key
  control or destruction. Missing/suspect predecessor HPKE starts a fresh
  fenced future-only operation with fresh identities and evidence.
- HPKE loss/compromise and total-device loss/compromise: always future-only.
- Open points: exact normal-versus-recovery current-grant capability names and
  independence, the separately typed recovered-account authorization contract,
  exact challenger semantic-core schemas, suite id and lifecycle evidence,
  TTL/replay
  retention, and package-reissue entitlement snapshot. Challenger role identity
  and strict hybrid algorithm/composition are closed.

### `ProvisioningIdentityRevocation`

- Representation/protection: backend-private authority record.
- Purpose: fence one complete identity binding from future production, list,
  retrieval, install, rejection, and receipt operations.
- Backend evidence: current capable grant authorization under the separately
  versioned grant-signature contract.

### `DeviceSetGenesis`

- Representation/protection: exact 426-octet backend-private SRDS-1 semantic
  core; object/schema/purpose tuple `0x0005 / 0x0001 / 0x0005`, body/frame
  432/448 octets, exact header
  `535244530001000100050001000001b00005000001aa`.
- Purpose: establish a fresh chain id at revision zero, eligible-set revision
  zero, the complete generation-one initial-grant verifier descriptor, and all
  four exact capability-state roots. It is inert until the winning activation
  CAS makes its validated typed digest the current `DeviceSetHeadDigest`.
- Evidence: later preliminary/final issuer and fresh challenger evidence plus
  `InitialGrantGenesisConsentProof`; their exact schemas remain unallocated.

### `DeviceSetGenesisAuthorization`

- Status: retired/reserved symbolic name for later final current-
  `AccountAccessIssuer` authorization. The historical initial-grant self-
  authorization meaning is rejected.
- Boundary: final issuer authorization plus the winning activation CAS is the
  sole creation authority; no suite, core, TBS, wrapper, or value is allocated.

### `InitialGrantGenesisConsentProof`

- Representation/protection: accepted evidence name only; later strict
  Ed25519 AND ML-DSA-65 proof under the exact prospective raw SRAA verifier.
- Purpose: prove prospective key possession and consent to the exact completed
  Genesis/bootstrap target, never account/grant/Genesis creation authority.
- Open points: exact TBS/core/wrapper/purpose/id and topology-bound fields,
  preliminary/final issuer and challenger children, provisioning binding/
  readiness, final expiry/cutoff, and numeric suite/provider/vectors.

### `DeviceSetLink`

- Representation/protection: backend-private semantic link plus mutation-
  specific backend authorization/proof evidence. Its semantic core will use
  SRDS-1; its object/schema/purpose tuple and exact layout remain unallocated.
- Purpose: append exactly one mutation while advancing chain revision,
  commitments, eligible-set revision, and signer diagnostics under CAS.
- Evidence: ordinary links use `DeviceSetLinkAuthorization`; signer transfer and
  lost-signer recovery require additional explicitly versioned evidence.

### `DeviceSetLinkAuthorization`

- Representation/protection: closed authority union of current-grant evidence
  over exact next-link bytes or the separately typed account-access future-only
  activation authorization over that same link plus its activation aggregate.
- Boundary: the account-access arm is valid only for
  `credential_authenticated_future_only_grant_enable`; it cannot authorize any
  other link or continuity/history power. Current-grant signature semantics and
  the account-access proof suite both remain separate from accepted SRBE hybrid
  relationship-role proof slots.
- Actor shape: a current-grant link carries its grant signer/key/generation and
  per-grant counter. The account-access link instead carries the exact account-
  access issuer/operation identity and canonical absence of every acting-grant
  field; generic CAS checks are branch-specific rather than circularly requiring
  a grant that is being created.
- Trust boundary: policy/capability downgrade and malicious-backend fork
  resistance remain conditional on the separate account-access contract's
  owner-verifiable issuer/checkpoint semantics. A compromised sole issuer can
  mint or fork prospective enrollment state, though it cannot reconstruct old
  relationship secrets.

### `DeviceSetMutationCore`

- Representation/protection: embedded SRDS-1 semantic-core family referenced
  by `DeviceSetLink` digest; authorization evidence remains external.
- Provisional named variants: `GrantEnableMutationCore`,
  `GrantDisableMutationCore`, `CapabilityChangeMutationCore`,
  a later exact completed provisioning-identity enrollment mutation core,
  `CredentialFutureOnlyDeviceActivation`,
  `ProvisioningIdentitySuccessorBinding`, `ProvisioningIdentityRecoveryFence`,
  `ProvisioningIdentityRevocation`,
  `SignerTransferMutationCore`, and
  `LostSignerRecoveryMutationCore`.
- Open points: exact fields, variant discrimination, and whether the
  provisioning-identity records are embedded cores or digest-referenced complete
  authority records. The enrollment request itself cannot fill the completed-
  mutation slot.

### `SignerTransferProofBundle`

- Representation/protection: embedded multi-proof aggregate.
- Purpose: old signer approval, new signer approval, and new-key possession.
- Open points: proof ordering and overlap with the link append authorization.

### `LostSignerRecoveryProof`

- Representation/protection: backend-private user-approved proof object.
- Purpose: recover diagnostic signing without backend-invented authority.
- Open points: signer set, user-presence evidence, and exact state fence.

### `DeviceSetSnapshotCore`

- Representation/protection: backend-private semantic/digest core.
- Purpose: define exact device-set head, eligible-set revision, capability
  snapshot, role entitlements, and complete eligible-set commitments used by a
  provisioning attempt.

### `DeviceSetCasState`

- Representation/protection: backend-private state.
- Purpose: current chain/head/revision; the selected actor variant's per-grant
  counter or one-use account-access operation identity; winning result; exact
  duplicate handling; and conflict/quarantine evidence.

## Provisioning Attempt, Package, And Receipt

### `ProvisioningAttemptCore`

- Representation/protection: backend-private semantic core.
- Purpose: freeze bootstrap/transcript, DeviceSet snapshot, entitlement boundary,
  capability fence, expiry, counts, and attempt identity before packages exist.

### `ProvisioningAttemptAuthorizationCore`

- Representation/protection: backend-private semantic signed core constructed
  only after the final attempt digest exists.
- Purpose: bind the completed attempt/batch/package commitment, frozen DeviceSet
  and capability snapshot, producer identity binding/auth keyset, current grant
  generation/capability, counter, mutation/retry identity, and nonce.
- Acyclicity: it signs the completed attempt digest and remains outside that
  digest.

### `ProvisioningAttemptAuthorization`

- Representation/protection: dual-evidence backend-private authenticated
  aggregate over one identical `ProvisioningAttemptAuthorizationCore`.
- Evidence 1: separately versioned current-grant authorization proves present
  typed account capability and authorizes backend mutation.
- Evidence 2: strict Ed25519-and-ML-DSA-65 provisioning-auth proof identifies
  the enrolled producer identity. Neither evidence substitutes for the other.
- Verification: an offline sibling verifies the producer binding and DeviceSet
  chain, both evidence classes, final attempt digest, its package membership,
  its exact recipient identity binding, then current state immediately before
  installation.
- Open points: exact backend grant suite/layout and private inclusion packaging;
  ordered digest lists alone reveal sibling count and other package digests.

### `ProvisioningBatchCore`

- Representation/protection: backend-private semantic core.
- Purpose: define one indexed bounded batch under the exact attempt snapshot.

### `ProvisioningPackageHeaderCore`

- Representation/protection: HPKE header core.
- Purpose: bind opaque recipient slot, complete recipient provisioning-identity
  binding digest plus exact HPKE generation, snapshot fence, pins/heads,
  entitlement, role allowlist, expiry, suite, and plaintext-length bucket.
- Visibility: backend/account-private, never peer-public.

### `ProvisioningRolePayload`

- Representation/protection: HPKE plaintext core.
- Purpose: carry only allowlisted relationship-local roles: pins, replay state,
  sender-auth/receive-epoch state, and permitted sender/receive control roles.
- Open points: role-entry order, duplicate rejection, inline objects versus
  digest references, padding, and package cap.

### `ProvisioningPackage`

- Representation/protection: HPKE transport object/aggregate.
- Purpose: deliver one encrypted role bundle to one opaque recipient slot.
- Protection: Base-mode HPKE integrity and exact package/ciphertext digests.
- Producer authentication: supplied only by the complete
  `ProvisioningAttemptAuthorization` and authenticated package-membership proof;
  HPKE Base mode itself does not identify the producer.
- Remaining blocker: choose a private inclusion/proof package or a direct
  per-package producer proof without leaking sibling membership/count.

### `ProvisioningBatch`

- Representation/protection: ordered digest aggregate of complete package digests.
- Purpose: bounded package grouping; current 20-package default is operational
  policy, not the wire maximum.

### `ProvisioningAttempt`

- Representation/protection: ordered digest aggregate of complete batch digests.
- Purpose: complete atomic CAS/readiness unit.
- Open points: zero-package/zero-batch semantics and private inclusion packaging.

### `ProvisioningInstallReceipt`

- Representation/protection: `Installed | Rejected` semantic core plus one
  strict-hybrid provisioning-auth proof by the exact recipient binding.
- Purpose: authenticate the enrolled recipient auth-key holder's atomic-install
  assertion or bounded rejection of one exact authorized package.
- Required bindings: receipt kind, attempt-authorization and package digests,
  complete recipient identity binding and both key generations, DeviceSet/
  capability fence, role/boundary claims where applicable, nonce, and retry
  identity.
- Limitation: the signature alone does not prove contemporaneous HPKE
  decryption, honest software, or truthful durable installation.
- Open point: whether `Installed` also signs a fresh secret carried only inside
  the exact HPKE plaintext. `Rejected` cannot make that joint-possession claim.

### `ProvisioningReceiptAcceptance`

- Representation/protection: backend-private state/API acknowledgement not
  independently end-to-end signed.
- Purpose: exact-idempotent backend acceptance keyed by package, package digest,
  and receipt digest; not a second device proof.

### `ProvisioningListRequest` / `ProvisioningListPage`

- Representation/protection: private API transport not independently
  end-to-end signed; current grant/capability authorization remains mandatory.
- Purpose: capability-fenced, cursor-idempotent discovery of opaque packages.
- Open points: cursor token, snapshot consistency, stale-cursor fencing, and
  exact request authorization.

### `ProvisioningDownloadRecord`

- Representation/protection: local protected state.
- Purpose: persist exact downloaded bytes before parsing/verification/install.

### `ProvisioningRepairReport`

- Representation/protection: backend-private grant-authorized object.
- Purpose: report a lost provisioning-identity key family without forging an
  old-binding receipt; trigger the separately accepted replacement/continuity
  or future-only successor path.

### Provisioning lifecycle records

- Representation/protection: local/backend-private state, not peer objects.
- Required records: producer attempt lifecycle, recipient install lifecycle,
  expiry terminalization, dependent readiness/opening invalidation, receipt and
  expiry safety windows, cleanup cursor/event, and owner-visible reprovision
  requirement.

## Established Messaging And Custody

### `EstablishedEnvelopeOuterHeaderCore`

- Representation/protection: HPKE header core.
- Purpose: visible authoritative envelope/protocol tuple, relationship
  direction, epoch/head identity, message/submission ids, custody class,
  client-created time, and plaintext-length bucket.
- Open points: exact separation from the sender-scoped CRDH routing container.

### `EncryptedContentCore`

- Representation/protection: HPKE plaintext core.
- Purpose: content type/schema, payload id/digest, and exact payload bytes.

### `TypedPayload`

- Representation/protection: embedded semantic child.
- Purpose: one allowlisted content schema; unknown schemas remain inert and are
  never rendered, processed, acknowledged, or coerced.
- Registry status: even the initial ordinary chat/reserved-reply content schema
  has not received an exact symbolic schema body or numeric content tag. The
  first-slice content registry remains blocked rather than inferred from `v1`
  chat text.

### `CiphertextDigestCore`

- Representation/protection: reconstructed digest core.
- Purpose: bind exact encapsulation, ciphertext length, and ciphertext bytes for
  sender authentication and final object identity.
- Open point: canonical name/frame and relationship to the containing signed
  core.

### `EstablishedEpochEnvelope`

- Representation/protection: single-proof authenticated HPKE object.
- Purpose: one complete ordinary encrypted message.
- Proofs: relationship-scoped sender-auth keyset.
- Children: outer header, encapsulation/ciphertext, ciphertext digest, fixed
  signature set, and terminal exact-object digest.
- Alias rule: `envelope_digest` should mean the accepted terminal
  `final_authenticated_object_digest` unless a distinct typed commitment is
  explicitly justified.

### `OrdinaryRoutingContainer`

- Representation/protection: transport container not independently end-to-end
  signed; the contained envelope supplies peer authorship.
- Purpose: carry sender-scoped CRDH/opaque route plus the complete envelope.
- Boundary: raw account, relationship, route, device, grant, alias, and key
  identifiers remain excluded from peer/backend-visible v2 routing.

### `OrdinarySendIntent` / `OrdinaryEnvelopeOutboxRecord`

- Representation/protection: local protected state; likely one atomic record.
- Purpose: persist operation identity, payload binding, head generation, exact
  envelope bytes, and retry outcome before first send.

### `TransportReplayRecord` / `LogicalPayloadBindingRecord`

- Representation/protection: local protected state; may share one store with distinct typed keys.
- Purpose: exact-replay idempotency and one-payload-id-to-one-byte-sequence
  binding.

### `EpochCiphertextCustodyRow`

- Representation/protection: backend-private custody state containing the original exact envelope.
- Purpose: bounded retained-ciphertext catch-up; retained ciphertext is not a
  second cryptographic object.

### `DeviceEpochEntitlementInterval`

- Representation/protection: backend-private authorization state.
- Purpose: bind which device/key generation may retrieve which direction/epoch
  from which activation boundary.

### `EpochMessageListRequest` / `EpochMessageListPage`

- Representation/protection: private API transport not independently
  end-to-end signed; entitlement/capability authorization remains mandatory.
- Purpose: bounded entitled retrieval of exact envelopes; backend page order or
  cursors do not become end-to-end authority.

### `ProcessedAcknowledgement`

- Representation/protection: private API mutation/backend state.
- Purpose: record that one entitled device verified/decrypted an envelope,
  committed replay state, and reconciled a supported payload.
- Boundary: no first-slice sender-visible delivery/read receipt.

### `ProcessedCursorRecord`

- Representation/protection: backend-private progress state.
- Purpose: private per-device catch-up position; cursor state never substitutes
  for local replay safety.

### `CustodyRetentionState`

- Representation/protection: backend-private lifecycle state.
- Purpose: enforce bounded TTL independently of acknowledgements and prevent
  client-backdated expiry.

## Epoch Shares, Rotation, Removal, And Control Successors

### `EpochSharePackageHeaderCore`

- Representation/protection: HPKE header core.
- Purpose: bind recipient account/relationship/grant key, direction, manifest,
  share version, activation boundary, and recipient key generation.

### `EpochSharePayload`

- Representation/protection: HPKE plaintext core.
- Purpose: carry fresh receive private material and the exact state needed for
  authorized future reception.

### `EpochSharePackage`

- Representation/protection: HPKE transport object.
- Purpose: independently wrap receive material to each eligible sibling device.
- Open points: whether it reuses provisioning package/list/receipt machinery,
  producer authorization, install acknowledgement, expiry, and cleanup.

### `EpochShareCustodyRow`

- Representation/protection: backend-private custody state containing one exact
  opaque epoch-share package plus mutable lifecycle metadata.

### `EpochShareListRequest` / `EpochShareListPage`

- Representation/protection: private API transport not independently
  end-to-end signed; current grant/key/capability authorization is mandatory.

### `EpochShareInstallReceipt`

- Representation/protection: unresolved recipient install/rejection semantic
  object; proof type depends on the provisioning identity decision.
- Open point: reuse the provisioning receipt family or define a distinct
  epoch-share receipt schema explicitly.

### `EpochShareInstallState`

- Representation/protection: local protected install/replay state.
- Open point: reuse versus a separate package lifecycle must be explicit.

### `RelationshipTransitionAuthorization`

- Representation/protection: backend-private grant-authorization evidence.
- Purpose: capable grant authorizes an expected-head relationship transition
  without exposing account/grant details to the peer.
- Boundary: its signature-suite migration, SRBE prefix ownership, and terminal
  digest rules are not inferred from relationship-role proof objects.
- Open point: one authorization versus a transaction-level expected vector for
  atomic multi-role replacement.

### `ControlReplacementTransactionCore`

- Representation/protection: digest aggregate/transaction semantic core.
- Purpose: bind the complete predecessor vector, ordered successor set, fence,
  and effective boundary.

### `ControlKeySuccessor`

- Representation/protection: multi-proof authenticated object.
- Purpose: replace one sender-control or receive-control role.
- Proofs: old-key authorization plus new-key possession under distinct keysets.

### `ControlSuccessorAdoptionAck`

- Representation/protection: single-proof authenticated object.
- Purpose: role-correct peer acknowledgement of one successor.

### `ControlReplacementAdoptionAckSet`

- Representation/protection: ordered digest aggregate.
- Purpose: prove completeness only after every referenced full ack was locally
  verified; digest equality alone grants no authority.

### `RelationshipReplacementCasState`

- Representation/protection: backend-private state.
- Purpose: serialize predecessor vectors, winning transactions, exact retries,
  losing proposals, and conflict evidence.

### Routine receive/sender successors and adoption

- Alias rule: routine receive rotation reuses `ReceiveEpochManifest`; routine
  sender-auth rotation reuses `SenderAuthHead` unless a real field difference
  requires variants.
- Missing objects are named provisionally below; control-replacement ack
  semantics cannot silently be reused.

### `ReceiveEpochAdoptionAck`

- Representation/protection: unresolved role-correct peer proof object.
- Purpose: acknowledge adoption of one exact successor `ReceiveEpochManifest`
  before its terminal cutoff is claimed.
- Open points: signer role, predecessor set, activation/cutoff semantics, and
  whether it shares a schema with sender-auth adoption.

### `SenderAuthAdoptionAck`

- Representation/protection: unresolved role-correct peer proof object.
- Purpose: acknowledge adoption of one exact successor `SenderAuthHead` before
  old authorship is treated as cut off.
- Open points: signer role, predecessor set, and cutoff semantics.

### `DeviceRemovalMutation`

- Alias rule: backend retrieval revocation is a `DeviceSetLink` grant-disable or
  capability mutation; it does not by itself complete relationship receive,
  sender-auth, or control cutoff.

### `RemovalProgressRecord`

- Representation/protection: owner-visible backend/local state.
- Purpose: track four distinct cutoffs: backend retrieval, incoming receive
  confidentiality, outgoing sender-auth, and relationship control.

### `DelayedOldEpochCustodyOrderProof`

- Representation/protection: unresolved authenticated ordering/cutoff evidence.
- Purpose: prove without client backdating that an old-epoch envelope entered
  accepted custody before terminal cutoff.
- Blocker: signer/authority, log/commitment construction, and exact object are
  entirely undefined; without it delayed old-epoch objects quarantine/reject.

### `EpochOverlapState`

- Representation/protection: local/backend-private state derived from authenticated transitions.
- Purpose: old/new acceptance, retention, and cutoff during in-flight overlap.
- Open points: overlap duration, stale-head age, key retention, and exact rules.

## Rebootstrap, Forks, Quarantine, And Local Safety State

### `RelationshipRebootstrapProposal`

- Representation/protection: inert control payload/object.
- Purpose: propose fresh unrelated relationship state after continuity loss;
  canonical-route delivery is explicitly not old cryptographic continuity.

### `RelationshipRebootstrapAcceptance`

- Representation/protection: unresolved peer/user-consent object plus local consent state.
- Purpose: explicit acceptance of lost continuity before fresh state opens.
- Open points: proof roles when old keys are unavailable and exact anti-replay
  binding.

### `FreshRebootstrapTranscript`

- Representation/protection: bootstrap-family aggregate.
- Purpose: reuse fresh preludes, contributions, confirmations, pins, heads,
  readiness, activation, and finalization under a distinct rebootstrap purpose
  and fresh continuity generation.
- Open point: replacement for invitation-possession authentication.

### `RelationshipContinuitySupersessionRecord`

- Representation/protection: local protected state.
- Purpose: mark fresh state as superseding inert old state without merge or
  rollback and clear manual verification.

### `ForkConflictRecord`

- Representation/protection: local protected quarantine evidence.
- Purpose: retain complete verified incompatible objects/digests and bounded
  reasons without allowing either branch to advance silently.

### `InertQuarantineItem`

- Representation/protection: local container around exact received bytes.
- Purpose: hold ambiguous manifests, shares, envelopes, or payloads without
  rendering, processing, installing, or acknowledging them.

### `LosingBranchRepresentation`

- Representation/protection: unresolved local history state.
- Purpose: retain provenance for messages processed on a later-losing branch
  without letting that branch alter current protocol state.

### `PeerHeadEcho`

- Representation/protection: embedded signed field or separate control object, undecided.
- Purpose: best-effort fork tripwire comparing the peer's view of current heads.

### `ManualVerificationCore` / `ManualVerificationBadge`

- Representation/protection: reconstructed digest core plus local-only badge.
- Purpose: out-of-band comparison of transcript/control pins; never protocol
  authorization. Control replacement or rebootstrap clears the badge.

### `RedactedDiagnosticEvent`

- Representation/protection: local-only diagnostics state.
- Purpose: bounded phase/reason/outcome evidence with no raw keys, signatures,
  nonces, complete digests, stable ids, inventories, or count/churn oracles.

## Alias And Identity Rules To Resolve

- One `ReceiveEpochManifest` family should cover initial and successor receive
  heads unless an exact field difference requires variants.
- One `SenderAuthHead` family should cover initial and successor sender-auth
  state unless an exact field difference requires variants.
- `transcript_digest` and `bootstrap_transcript_digest` should be one typed
  field; `attempt_id` and `provisioning_attempt_id` should be one typed id.
- Every plural such as `pin_ack_digests`, `head_digests`, or readiness digests
  must specify exact ordered membership.
- `envelope_digest` should alias the accepted terminal exact-object digest.
- `package_digest`, `batch_digest`, `attempt_digest`, `successor_digest`, and
  `complete_ack_set_digest` must each be classified as content identity,
  complete exact-object identity, or collection/construction commitment. They
  cannot remain interchangeable naked 48-byte values.
- Exact retry always means the same persisted bytes, never a new object type.
- Storage names such as package row, batch manifest, attempt manifest, or
  retained ciphertext do not create new cryptographic objects.
- Contact payload/link/QR are carriers for one invitation capability.
- Installed/rejected are fixed variants of one receipt family.
- Account-level delivery/read receipts and readable-history backup objects are
  not part of the first-slice epoch transport.

## Size Driver Register

This register records what must be measured before schema caps are accepted. It
does not turn current review parameters into wire maxima:

- each SRBE relationship-role proof contributes one fixed 3,377-octet
  `HybridSignatureSet`;
- each service-authority proof contributes one distinct fixed 3,377-octet
  `ServiceHybridSignatureComponents` block before still-open service-wrapper
  overhead;
- each complete authenticated object contributes one terminal 48-octet exact-
  object digest after all schema-defined proof slots;
- each candidate hybrid signing public keyset contributes 32 Ed25519 public-key
  octets plus 1,952 ML-DSA-65 public-key octets before ids and metadata;
- each candidate X-Wing/`MLKEM768-X25519` HPKE public key contributes 1,216
  octets and each encapsulation contributes 1,120 octets;
- ChaCha20-Poly1305 adds its suite-fixed authentication-tag overhead to every
  ciphertext, while the plaintext length and any padding/bucket expansion remain
  purpose-specific;
- every variable byte string adds an accepted `u32` length prefix and remains
  subject to a much smaller schema cap;
- ordered digest aggregates add one full 48-octet child digest per entry plus
  fixed collection framing; multiple role proofs multiply the 3,377-octet proof
  cost rather than sharing one set;
- invitation payload/link/QR size is dominated by one X-Wing public key and one
  hybrid signing public keyset, so inline QR remains blocked on measured
  replacement design;
- ordinary-message fixed overhead is dominated by one X-Wing encapsulation, one
  role proof, final digest, canonical headers, ciphertext digest, and AEAD tag;
- provisioning package size is dominated by encrypted role material and the
  current 64 KiB value remains a review parameter, not an accepted cap;
- provisioning/epoch-share aggregate storage and work scale with eligible
  device count, while batch/page defaults of 20 and support at 20/at least 200
  devices remain operating/validation tiers rather than protocol cutoffs; and
- relationship finalization, control successors, contribution proofs, and other
  multi-role structures must be measured with every fixed proof slot present.

## Blocking Composition Decisions Exposed By The Inventory

These are real design blockers, not fields delegated to implementation:

1. **Service-proof and recovery authority details:** independent subkey
   lifecycle, auth-only continuity, planned dual-challenge HPKE continuity,
   future-only HPKE loss, the default credential-authenticated future-only
   enrollment seam, and the distinct `AccountAccessIssuer` versus
   `ProvisioningChallenger` topology are accepted. Both roles may be operated by
   sigRelay; that same-operator arrangement is closed as separation of duties,
   not organizational independence or malicious-service resistance. The
   environment-scoped official/custom server-profile bootstrap is accepted.
   The strict Ed25519-plus-ML-DSA-65 service-authority algorithm/composition,
   distinct service semantic types, and exact 3,377-octet low-level component
   codec, exact SRAE-1 dispatch, `22 + n`-octet typed SHA-384 semantic-core
   digest frame, stable service roles, and exact 174-octet service-evidence TBS
   plus the SRAE schema-body/reference/primitive profile are accepted. The exact
   264-octet initial provisioning-challenge issuance core and its atomic
   `0x0001` object/schema/digest-purpose/evidence-purpose tuple, exact 3,567-
   octet outer proof under frame `0x0003`, external proof digest, and delivery/
   reference behavior and lifecycle/custody profile are also accepted. The exact
   2,108-octet online service-key certificate and its atomic `0x0002` tuple are
   accepted; focused adversarial review returned `SHIP` with no pending or
   rejected finding. The exact 154-octet Genesis / 202-octet Successor online
   service-authority checkpoint core and atomic `0x0003` tuple are accepted,
   and focused adversarial review returned `SHIP` with no pending or rejected
   finding. The client-approved timing/clock/retained-lineage policy is accepted
   and focused adversarial review returned `SHIP` with no pending or rejected
   finding. The initial challenge TTL/operational replay policy is owner-
   approved and focused adversarial review returned `SHIP` with no pending or
   rejected finding. The separate SRDS-1 `22 + n`-octet DeviceSet semantic-
   digest frame, encoding id `0x0001`, and frame type `0x0001` are accepted;
   focused SRDS-1 review returned `SHIP` with no pending or rejected finding.
   That historical framing gate allocated no DeviceSet core tuple, mutation
   class, layout, or authority-proof value. The later exact capability-state
   gate now allocates four pure-leaf object/schema/purpose tuples and layouts;
   the later exact gate also allocates Genesis tuple/layout and splits the
   consent-only prospective evidence. Link, completed mutation, and exact
   authorization/evidence values remain open; the single-candidate activation
   topology and preliminary evidence are accepted, while its remaining exact
   evidence schemas stay open.
   The distinct raw 32-octet `v2` account-grant identifiers and
   single backend `grant_generation` counter are accepted; focused adversarial
   recheck returned `SHIP`, with no pending or rejected finding. The exact
   SRAA-1 `GrantVerifierCore`, digest frame, atomic family-local tuple, and
   strict hybrid profile are owner-approved; focused adversarial recheck
   returned `SHIP`, with no pending or rejected finding. The fresh-account
   two-phase AccountId reservation architecture is owner-approved; focused
   adversarial recheck returned `SHIP`, with no pending or rejected finding.
   The historical follow-on account-creation-intent dependency correction is
   owner-approved. Its two major review findings are handled; the same
   independent reviewer returned `SHIP`, with no pending or rejected finding.
   Exact SRPV-1 is owner-approved; focused
   independent reviews returned `SHIP` with no pending or rejected findings.
   The immutable client-pinned five-entry capability-registry prerequisite and
   `FreshDistinctAccount` boundary are accepted. The exact SRAC-1 registry
   assignment/commitment and account-free initial grant/profile leaf layouts
   are also accepted. The exact 208-octet intent, 230-octet SRAC frame, and
   object/schema/purpose tuple `0x0004 / 0x0001 / 0x0004` are accepted with
   strict typed child validation and atomic exact-byte custody. The creation-
   principal/session/policy/abuse binding is accepted as backend-private state,
   not portable proof semantics. The two-durability-domain reservation fence is
   accepted with `PREPARED_BURNED -> SIGNER_ESCROWED ->
   ALLOCATED_RELEASE_PENDING -> SIGNER_RELEASE_WITNESSED ->
   ISSUED_DELIVERY_ENABLED`: allocation makes the id real but not issued, the
   signer records the exact private release witness, and a later issue CAS arms
   delivery before signer export. Failures and restore ambiguity freeze or quarantine rather than re-
   sign, substitute generations, or reuse an id. The exact 120-octet
   reservation core, 142-octet digest input, atomic family-local object/schema/
   digest/evidence `0x0004 / 0x0001 / 0x0004 / 0x0004` tuple, result frame
   `0x0004`, fixed prefixes, and exact 3,703-octet result are accepted.
   Structural result carriage is one dedicated non-universal frame containing
   raw core then one complete inline proof. Focused post-edit privacy/security,
   byte-arithmetic/canonical-parser, and cross-document consistency reviews of
   this exact allocation returned `SHIP`; all findings are handled and none is
   pending or rejected. The complete lifecycle is also accepted with protected
   30-minute/five-minute TTL/skew enforcement, monotonic terminal facts,
   activated-only inert result recovery, 24-hour/seven-day/180-day retention,
   permanent anchors, ordered GC, and exact forward-only restore. Focused post-
   edit timing/security, privacy/retention/GC, and adversarial restore/cross-
   document consistency reviews returned `SHIP`; all findings are handled and
   none is pending or rejected. The broader construction remains `REVISE`
   pending activation and other open gates. The accepted activation dependency
   correction is now advanced by the owner-approved exact capability snapshot
   and separate complete eligible-device, messaging-device, and relationship-
   control commitments. Focused security/privacy, byte-arithmetic/canonical-
   parser, and cross-document consistency reviews returned `SHIP`; all findings
   are handled, and none is pending or rejected. Revision-0 Genesis tuple/
   layout, chain lifecycle, and the `InitialGrantGenesisConsentProof` boundary
   are now accepted. Focused security/non-circular-authority, byte-arithmetic/
   canonical-parser, and privacy/state/cross-document consistency reviews
   returned `SHIP`; all findings are handled and none is pending or rejected.
   The single-candidate activation topology and exact preliminary current-
   issuer tuple/carrier are accepted, together with the pinned challenger-
   certificate boundary, distinct fresh challenge identity/decomposition, and
   independent ten-minute ceiling. Exact fresh HPKE/response tuples and the
   numeric suite/provider/vector gate remain explicit operational blockers;
   the accepted dependency correction requires exact fresh challenge/response
   evidence and four readiness leaves before binding/readiness allocation,
   followed by the
   remaining exact schemas and service suite id,
   service-key successor evidence, policy/profile encoding,
   typed current-grant rotate/recover authorities,
   entitlement-preserving auth-recovery authority, separately typed recovered-
   account future-only authority, hardened recovery factor/delay/policy
   semantics, and exact layouts. A vague
   `reauthenticated` boolean is not an accepted proof.
2. **Private provisioning producer-proof delivery:** attempt authorization now
   requires both current grant authorization and the enrolled producer's
   strict-hybrid auth proof over the final attempt digest. Choose direct
   per-package producer proofs or a padded private inclusion construction so an
   offline sibling can verify its package without learning sibling count or
   other package digests. Base-mode HPKE alone does not identify the producer.
3. **SRBE single-role versus multi-role proof composition:** define fixed proof
   slots and terminal digest rules for contributions, confirmations, PinAcks,
   finalization, and control successors. Backend enrollment/replacement,
   DeviceSet genesis/link, and signer transfer use separately versioned
   authorization evidence and must not inherit SRBE HybridSignatureSet rules by
   implication.
4. **Per-class signed-core boundary:** decide whether each semantic core is body-
   only, prefix-owning, embedded, or shared across multiple proof wrappers.
   There is no safe universal wrapper rule before this classification.
5. **Digest identity taxonomy:** distinguish semantic `content_digest`, final
   exact-object digest, collection digest, transcript/construction commitment,
   and backend idempotency references.
6. **Routine successor adoption:** define receive-epoch and sender-auth adoption
   proofs rather than silently borrowing control-successor semantics.
7. **Delayed old-epoch custody order:** define non-backdateable cutoff evidence
   or retain quarantine/reject behavior.
8. **Fresh rebootstrap authentication:** define the fresh consent/authentication
   chain without claiming old continuity.
9. **Private API authorization:** define package/message listing, retrieval,
   receipt/processed acknowledgement, cursors, repair, expiry, and cleanup
   schemas without making backend metadata peer-visible authority.

## Recommended Next Gate

The one-immutable-candidate/one-challenge activation retry topology and exact
preliminary current-issuer tuple/carrier are accepted. The pinned exact
challenger-certificate boundary, distinct fresh challenge identity/decomposition,
and independent ten-minute ceiling are also accepted while exact fresh HPKE and
response-family tuples remain deferred. Focused security, arithmetic/parser/
registry, and cross-document reviews returned `SHIP`; every finding is handled
and none is pending or rejected. The accepted dependency correction makes exact
fresh challenge issuance/response evidence the next gate, then four canonical
readiness-input leaves, then binding/readiness allocation before
allocating consent or final activation schemas. Keep the numeric service-suite/
provider/vector package as an explicit parallel operational blocker. The exact 120-
octet core, 142-octet digest input, atomic SRAE object/schema/digest/evidence
tuple, result frame `0x0004`, fixed prefixes, and 3,703-octet result are owner-
approved. The exact
208-octet `AccountCreationIntentCore`, 230-octet SRAC frame, and tuple
`0x0004 / 0x0001 / 0x0004` are owner-approved, as are the five-entry registry,
`FreshDistinctAccount` boundary, exact 2,152/96-octet SRAC leaves, and exact
SRPV-1 bundle. Strict typed child validation and atomic exact-byte custody are
part of that accepted intent gate; the transport representation remains
unallocated. The private creation-principal equality binding is deleted after
full result GC; any other backend-private session, policy, or abuse retention
remains server-side policy and never becomes portable-proof semantics. The
portable proof is limited to current issuer authorization of the exact
environment, attempt, intent, AccountId, and expiry. The accepted prepare,
sign, and finalize fence spans two independent durability domains without
claiming a cross-domain transaction: pre-sign candidate burns are permanent,
the signer escrows one exact wrapper, allocation CAS makes the id real
but not issued, signer witness is durable backend-private state, and a later
issue CAS arms delivery before export. Exact forward restore repair requires
complete matching evidence and never promotes release-pending without the
exact witness; ambiguity freezes or
quarantines. The structural carrier is accepted as exactly raw canonical core
then one inline complete proof in the dedicated non-universal SRAE result
frame. The complete lifecycle now fixes the protected 30-minute default/maximum
TTL, five-minute default/maximum skew, no-extension session/authority
intersection, fail-closed clock boundaries, monotonic terminal facts,
activated-only inert recovery, 24-hour failure/seven-day success/180-day
tombstone minima, permanent no-reuse/high-water/erasure anchors, ordered GC,
and exact forward-only restore. Focused post-edit timing/security, privacy/
retention/GC, and adversarial restore/cross-document consistency reviews
returned `SHIP`; all findings are handled and none is pending or rejected. The
numeric service suite/provider/vector package and transport codec remain
unassigned. Focused post-edit privacy/security, byte-arithmetic/
canonical-parser, and cross-document consistency reviews of the exact
allocation returned `SHIP`; all findings are handled and none is pending or
rejected. The broader reservation-construction review remains `REVISE` pending
activation and other open gates. Exact revision-0 Genesis and the prospective
consent-only boundary are accepted. Focused security/non-circular-authority,
byte-arithmetic/canonical-parser, and privacy/state/cross-document consistency
reviews returned `SHIP`; all findings are handled and none is pending or
rejected. The activation retry topology is accepted; focused replay/lifecycle/
restore, authority/privacy, and cross-document consistency reviews returned
`SHIP`; all findings are handled, and none is pending or rejected. The exact
preliminary tuple/carrier and fresh challenger identity/decomposition are also
accepted. The exact semantic challenge/response sizes are accepted, and F1 is
the owner-approved non-wire qualification contract. Build and review its
isolated immutable manifest/vector/provider package plus the separate numeric
SRAE service-suite package next; only then proceed to the four readiness-input
leaves, binding/readiness, consent, and final activation aggregate/
authorization/result/CAS. The
accepted challenge/replay, timing-policy, and exact certificate/checkpoint
schema reviews and the focused SRDS-1 review retain `SHIP` with no pending or
rejected findings. Focused grant-identity-normalization review also returned
`SHIP`, with no pending or rejected finding. The SRAA-1 owner gate is accepted
and its focused adversarial recheck returned `SHIP`, with no pending or rejected
finding. The reservation architecture is owner-approved and focused adversarial
recheck returned `SHIP`, with no pending or rejected finding. The historical
account-creation-intent dependency correction is owner-approved; its two major
findings are handled, and the same independent reviewer returned `SHIP` with no
pending or rejected finding. The focused post-edit privacy/security,
adversarial state-machine, and cross-
document consistency reviews of the durability fence returned `SHIP`. All
findings are handled; none is pending or rejected. The current reservation-
construction review remains `REVISE` pending its remaining owner choices. Keep
the numeric service suite unassigned until the complete suite/vector/provider
gate closes.

The strict Ed25519-plus-ML-DSA-65 composition, distinct service semantic types,
fixed 3,377-octet component codec, exact SRAE-1 dispatch/digest/TBS framing,
stable service roles, environment-scoped server-profile bootstrap, and distinct
`AccountAccessIssuer` and `ProvisioningChallenger` roles, their non-
interchangeable authorization/replay paths, default online availability, and
the same-operator non-independence limit are already closed. Then close
service-key successor rules, typed current-grant
rotate/recover authorities, entitlement-preserving auth-recovery authority,
separately typed recovered-account future-only authority, hardened recovery
factor/delay/policy semantics, and exact layouts. None may claim that
authentication reconstructs old secrets or proves
destruction of old keys.

The outer-proof gate assigns only SRAE frame `0x0003` and no unrelated service-
core object/schema or purpose value. The accepted `0x0001` tuple does not
authorize any other SRAE, SRBE,
backend-evidence, single-proof, or multi-proof registry assignment; those retain
their own owner gates.

## F1 fresh-activation qualification overlay - 2026-07-21

The project owner approved the exact F1 fresh-activation framing and closed-purpose
matrix as a non-wire qualification contract. Its candidate SRBE header,
plaintext, envelope, typed digests, 182-octet Info, and 72-octet AAD are fixed
only for the isolated manifest/vector/provider package recorded in
`../project/handoffs/m8-019-f1-non-wire-qualification-contract-2026-07-21.md`.

This overlay allocates no permanent SRBE object, schema, digest purpose, HPKE
purpose, AAD purpose, scope, direction, recipient role, suite, or prefix value.
Every candidate-only value remains rejected by ordinary registries, parsers,
runtimes, fixtures, persistence, and transport. The application HPKE suite,
SRAE service-authority suite, and distinct SRPA provisioning-auth suite use
separate manifest namespaces and cannot alias or select one another.

Permanent allocation remains blocked on the immutable manifest, complete
deterministic/cross-provider positive and negative vectors, normalized
fail-closed provider behavior, live macOS/Windows/Android evidence, replay and
state-machine conformance, and the separate numeric SRAE service-suite gate.

The first executable provider-free skeleton now lives at
`ref/m8-023-step3-frozen:tools/m8_019_f1_qualification`. It constructs the fixed F1 frame and carrier
bytes and verifies an ordered artifact set, exact canonical manifest, acyclic
vector/package digests, and convenience container. Its algorithm-shaped byte
slots are explicitly synthetic placeholders, not cryptographic outputs. The
manifest keeps provider execution, independent interoperability, native error
normalization, live platforms, closed-purpose negatives, raw authority closure,
challenge-ledger/state/retry, and retained-certificate successor evidence
`incomplete`; none of those gates is satisfied by framing/package tests. An
adversarial manifest-claim finding was fixed with regression coverage and the
follow-up correctness recheck returned `SHIP`, with no pending or rejected
findings.

The following local-provider checkpoint replaces the skeleton's synthetic
algorithm slots with deterministic Rust outputs for HPKE Base/X-Wing,
HKDF-SHA-256, ChaCha20-Poly1305, pure Ed25519, and empty-context ML-DSA-65. It
binds the accepted draft/spec identifiers and validates both X-Wing X25519
suffixes before provider parsing. Twelve tests and all local gates pass, and the
final adversarial verdict is `SHIP`. Evidence remains `partial` until immutable
provider/build provenance exists; cross-provider, native/live-platform,
authority, replay/state, retry/checkpoint, and the separate numeric SRAE suite
remain incomplete.

The isolated CIRCL v1.6.1 companion now provides bidirectional byte-identical
HPKE and proof evidence on darwin/arm64. A separate acyclic v2 evidence package
binds the base package, comparator source/provenance, nine output vectors, six
successful directions, fifteen normalized negatives, the CIRCL receipt, Rust
strict-verification receipt, and external final digest. The base manifest
correctly stays `incomplete`; the bound adjacent package is partial execution
evidence only. Initial review's unbound-receipt defect is fixed and final review
returned `SHIP` with no pending or rejected findings.

The local Rust build-content companion now binds the base package, six fixed
sources, all 65 locked packages, the 59-package active release closure (58
registry dependencies), lock-matching archives and extracted sources,
dependency licenses, 78 normalized build records, selected tools/SDK/OS, one
allowlist-only environment, two byte-identical clean builds, and the retained
binary's exact verify/regenerate results. An initial unbound
`CARGO_ENCODED_RUSTFLAGS` defect was reproduced, fixed, and regression-tested;
final review returned `SHIP`. This remains unsigned same-host content evidence,
not independent/cross-host/hermetic/native/live/production qualification.
