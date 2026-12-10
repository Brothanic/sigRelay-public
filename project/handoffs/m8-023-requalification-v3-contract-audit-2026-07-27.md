# M8-023 requalification-v3 contract audit

Date: 2026-07-27

Status: `OWNER_ASSIGNMENT_APPROVED`

## Outcome

Two independent read-only audits returned `REVISE`. The approved append-only
recovery remains the correct path, but the accepted v2 package is not a valid
typed runtime-conformance source.

The v2 package proves deterministic regeneration and cryptographic operations
over its bytes. It does not prove that those bytes form one coherent typed
protocol graph. All historical and v2 package/evidence bytes remain untouched.

## Independently confirmed inherited defects

- `AuthenticatedInvitationCapabilityCore.reuse_policy` emits `0x8000` instead
  of assigned `SINGLE_ACTIVE_ATTEMPT = 0x8600`.
- `SenderAuthHead` and `ReceiveEpochManifest` emit predecessor-absent
  `0x8000` instead of literal `0x0000`.
- `BootstrapControlCarrierHeaderCore` emits sender and recipient as `P0` and
  labels a `PinAck` plaintext as `CONTRIBUTION` instead of `PIN_ACK`.
- Five families—not four—have signed-core/TBS direction mismatches:
  `RelationshipReadiness`, `ActivationProposal`, `ActivationArmed`,
  `ActivationCommit`, and `ActivationCommitAck`.
- `RelationshipReadiness` omits its assigned sender/receiver readiness role and
  does not materialize the required four ordered instances.
- Every authenticated TBS uses synthetic per-slot scope and signer-keyset IDs
  rather than exact IDs from the signed core and validated scenario state.
- All five HPKE rows use synthetic scope, operation, recipient-key, and binding
  values rather than exact header and authorizing-object values.
- HPKE lengths/buckets are inconsistent with the encrypted bytes:
  - sealed invitation: 2,898 bytes requires bucket 4,096;
  - bootstrap reply: 9,622 bytes requires bucket 16,384;
  - bootstrap-control `PinAck`: 7,036 bytes requires bucket 8,192;
  - receive-key possession: 442 bytes requires bucket 1,024;
  - established-message header declares 32 ciphertext bytes but emits 364.
- Core and authenticated-object digest fields frequently contain unrelated
  deterministic nonzero placeholders rather than digests of typed child bytes.
- `EstablishedEpochEnvelope` authenticates a second unrelated HPKE fixture
  rather than the same established-message instance.
- Required participant, endpoint, role-map, relationship-direction, and
  public-key-material variants are not exhaustively materialized.
- `SenderAuthHead`, `ReceiveEpochManifest`, and
  `RelationshipOpenFinalization` encode zero-length `[1,1)` intervals.
- Candidate registry/census/commitment/limit inputs are largely hashed rather
  than semantically executed; role negatives and twenty advertised structural
  negatives are labels rather than executable rejection tests.
- Unknown fields, roles, scopes, directions, and scalar descriptions often
  fall through to valid values instead of failing closed.

The original and v2 vector trees are byte-identical for all 72 core files, 55
HPKE files, four role files, and all fourteen authenticated signed cores. V2
corrected the earlier signed-core object-type/TBS mapping but inherited the
broader generator defects.

## Required v3 typed coverage

The successor must build one coherent dependency graph and then independently
parse, semantically validate, and byte-identically re-encode every emitted
object.

Required authenticated coverage is fourteen families, twenty-nine positive
instances, and thirty-seven proof slots:

- both P0 and P1 contribution, transcript-confirmation, and `PinAck` instances;
- both directions for heads, manifests, possession responses, all four
  activation families, and established envelopes;
- exactly four ordered readiness instances;
- both endpoint finalization instances;
- exact scope, direction, role, keyset, generation, object/schema, purpose, and
  content-digest equality across signed core, TBS, and validated state.

Required HPKE coverage includes exact header/info/AAD/key/binding coupling,
actual lengths and assigned covering buckets, both relationship directions,
both transcript-role orientations for every allowed bootstrap-control content
mapping, and exact child/predecessor digest recomputation.

The generator must use exhaustive typed registry lookups and explicit
per-object encoders. Unknown names, fields, annotations, variants, tuples,
roles, directions, or registry values reject. No generic `0x8000`, string-
substring, index-parity, or arbitrary-digest fallback is permitted.

## Historical immutability and successor boundary

At baseline `de65110`:

- original qualification tree:
  `671e5679674ac83ba91463c9154df5bdc5cd6511` (356 files);
- v2 successor tree:
  `4065939f90a2d3f05f6145b6b49008141d5d1cc6` (359 files);
- accepted original allocation digest:
  `a8dfb8e8…c2c22da8`;
- accepted v2 evidence digest:
  `5b7fb340…220bdfb`.

The worker may create only
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/**`. Both prior trees,
owner inputs, manifests, seals, receipts, platform evidence, and accepted
digests remain byte-for-byte historical facts and are not accepted runtime
conformance alternates.

The v3 combiner must bind both prior tree OIDs/inventories and accepted digests,
the exact assignment rows, the 29-instance/37-slot census, the correction and
supersession matrices, ordinary-runtime rejection, and six fresh ordered roots.
It must pin an exact Git baseline, use `git --no-replace-objects`, and retain
the previous canonical/path/symlink/tamper/replacement-ref self-tests.

## Owner assignment

The immutable 179-row M8-022 package does not assign:

- `RequestAttemptBindingCore.request_protocol_family`;
- `RequestAttemptBindingCore.request_envelope_version`.

The existing legacy JSON request envelope's numeric version is not authority
for a new typed registry. The v2 bytes `0x8000 / 0x8000` came from a generic
fallback and are not currently assigned.

Recommended exact append-only rows:

1. registry `request_protocol_family`, label
   `M8_022_REQUEST_INBOX_HPKE`, value `0x8000`;
2. registry `request_envelope_version`, label
   `M8_022_REQUEST_ENVELOPE_V1`, value `0x8000`.

Both rows use assignment class `IMMUTABLE_DEVELOPMENT_ASSIGNMENT`, proposed
state `IMMUTABLE_DEVELOPMENT_ASSIGNED`, and ordinary-runtime disposition
`REJECT`. They are independent registries; equal numeric values convey no
equivalence. This yields a 181-row append-only successor assignment package:
the exact original 179 rows in order plus these two rows. It does not rewrite
the accepted 179-row owner input or digest, and it does not promote the legacy
request envelope or enable any ordinary runtime.

Alternative: choose different exact development-range `u16` values and labels
for either independent registry. This creates more byte churn without adding a
security property, so it is not recommended.

## Owner decision

The project owner explicitly approved both recommended rows on 2026-07-27:

1. `request_protocol_family / M8_022_REQUEST_INBOX_HPKE / 0x8000`;
2. `request_envelope_version / M8_022_REQUEST_ENVELOPE_V1 / 0x8000`.

Both are immutable development assignments with ordinary-runtime `REJECT`.
Their equal numeric values remain independent registry-local assignments and
convey no equivalence.

This decision authorizes the 181-row append-only successor assignment package:
the exact historical 179 rows in their original order followed by these two
rows. It does not mutate the accepted 179-row owner input or digest, promote the
legacy request envelope, enable any ordinary runtime, or accept a future v3
evidence digest.

The owner-assignment gate is closed. The exhaustive typed v3 successor may now
be implemented and independently requalified. Crypto Wave 2 runtime work
remains stopped until the complete successor evidence chain is independently
`SHIP` and the project owner separately accepts its exact canonical digest.
