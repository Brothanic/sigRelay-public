# M8-023 Bundle 3 transport-successor owner decision

Date: 2026-08-05

Status: `OWNER_APPROVED_SOURCE_WORK`

## Owner decision

The project owner approved the reconciled Bundle 3 repair after blind independent reviewer
and independent reviewer seam reviews found the same accepted-v4 reachability gaps.
The repair is one immutable append-only qualification successor; accepted v4
bytes, evidence, roots, and owner output remain historical facts and MUST NOT
be edited or reinterpreted in place.

The successor must add exactly two bootstrap-control content candidates:

- `RECEIVE_MANIFEST`, using the next free candidate value `0x800B`;
- `RECEIVER_READINESS`, using the next free candidate value `0x800C`.

Those numeric values are authorized only as source-stage successor candidates.
They do not become accepted assignments or runtime authority until a fresh
complete successor package passes every required gate and the project owner separately
accepts its exact canonical owner-evidence digest.

Ordinary and release runtimes continue to reject the development profile.

## Exact topology delta

The source-stage successor targets exactly:

- assignment rows: `181 -> 183`;
- bootstrap-control content values: `11 -> 13`;
- bootstrap-control carriers: `22 -> 26`;
- HPKE instances: `28 -> 32`;
- authenticated families: unchanged at `14`;
- authenticated instances: unchanged at `29`;
- proof slots: unchanged at `37`;
- object census: unchanged at `64` entries;
- assigned object types: unchanged at `42`;
- canonical/reconstructed core layouts: unchanged at `24`.

No new authenticated family, object type, schema version, signature purpose,
signer role, HPKE purpose, HPKE AAD purpose, recipient-key role, readiness role,
frame type, or construction-tuple value is authorized.

The exact four added carriers are:

- `p0_to_p1_receive_manifest` transports
  `ReceiveEpochManifest/p1_to_p0`;
- `p1_to_p0_receive_manifest` transports
  `ReceiveEpochManifest/p0_to_p1`;
- `p0_to_p1_receiver_readiness` transports
  `RelationshipReadiness/p1_to_p0_receiver`;
- `p1_to_p0_receiver_readiness` transports
  `RelationshipReadiness/p0_to_p1_receiver`.

The opposite-direction mapping is intentional. A participant sends the
receive-controlled manifest and receiver-readiness object for that
participant's incoming relationship direction. Same-direction substitution
must reject.

Every accepted v4 vector path must remain present and byte-identical. The
projected successor adds exactly four standalone header-core instances and four
HPKE rows: `72` new vector files, `969` vector files total, `974` manifest
artifact records, and `976` complete package files including manifest and
package digest. These are source-contract targets, not accepted evidence.

## Immutable predecessor and evidence boundary

The successor must be a distinct sibling, provisionally
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/`. It must pin these exact
accepted-v4 anchors rather than resolving mutable current paths:

- owner-evidence digest:
  `f9addb4acf3fdd9bf8ddbf50a8753a4d991e13a15b42aa1724c2effe606549fdb1fc7544a1deff9d005dcb114b96e41d`;
- package root:
  `f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`;
- canonical output commit: `ebc935260cc066b54d7d557cef2c72a6086212fa`;
- six-root baseline: `83e99313ce013970f2e10d8e4e7ec3b4a5d49239`;
- canonical v4 tree: `2666b7e24b60737904c56567a2973b85aafaa5bf`;
- artifact tree: `d1702ae4cf813f56b977907febcf1555f3f03fee`;
- owner-acceptance handoff blob:
  `aef121e3d4754293addb753b4d4c09c269c809f1`; and
- the exact ordered first `181` assignment rows.

Accepted v4 provider sources, deterministic inputs, authenticated objects,
proof slots, canonical cores, and harness architecture may be reused only as
historical inputs. The v4 Rust package/provenance root, CIRCL receipt, platform
evidence, combiner output, and owner digest are not successor acceptance
evidence. The successor requires fresh Rust/CIRCL/provenance, macOS, Android,
Windows, six-root combiner, full-successor review, and separate exact-digest
owner acceptance.

The first implementation checkpoint is source-only:

- create the distinct successor source scaffold and comparator;
- pin immutable v4 authority and its exact `181`-row prefix;
- add only the two candidate rows and exact four carrier mappings;
- assert the target censuses and byte-identical v4 vector subset;
- reject changed/deleted/reordered v4 paths, extra rows or paths,
  same-direction receive-object mapping, and content-tag substitution;
- leave generated artifacts, receipts, platform evidence, owner output,
  runtime, ABI/Dart, packaging, ordinary loaders, and release paths absent.

Stop for independent adversarial review before generating successor bytes.

## Bundle 3 private runtime boundary

Bundle 3 remains provider-free and consumes the complete Bundle 2 terminal by
value. Before parsing a Bundle 3 relationship object, the private continuation
must retain a complete nine-entry prior-key collision set:

- four prior X-Wing roles: request seal, one-time bootstrap reply, P0
  bootstrap control, and P1 bootstrap control;
- five prior hybrid roles: invitation authentication plus the two directional
  sender-control and two directional receiver-control roles.

Each entry retains its nominal role, typed ID, generation, and complete public
material rather than only a digest. Cross-role reuse rejects on equal raw key
ID or equal complete public material even when the schema positions use
distinct typed namespaces. Typed namespaces still reject substitution; they do
not make deliberate raw-ID reuse acceptable.

Bundle 3 then closes five internal checkpoints:

1. continuation enrichment and exhaustive prior-key collision tests;
2. both sender heads and both receive manifests;
3. both receive-possession responses plus two typed unresolved envelope
   obligations;
4. all four readiness objects and both proposal/armed/commit/ack lanes;
5. both endpoint finalizations and one private conditional terminal.

The terminal is not open, transport-complete, or otherwise usable as an
unconditional result. It owns exactly two nominally direction-typed unresolved
receive-possession-envelope obligations and is consumable only by Bundle 4.
No obligation may be copied, discharged separately, or replaced by a caller
digest.

## Bundle 3 / Bundle 4 sequencing

Each possession response already authenticates the challenge plaintext digest
and final challenge-envelope digest. Therefore Bundle 4 MUST NOT generate new
challenge plaintext, encapsulation, ciphertext, or other randomized envelope
bytes after the response signature exists.

The envelope candidate and its canonical challenge header/plaintext semantic
pair already exist before response validation. Bundle 3 authenticates the
complete relationship graph and treats the response-bound envelope digest as
an authenticated claim, not yet as a proven HPKE fact. Each private obligation
retains the exact canonical header/plaintext pair, fixed HPKE tuple, manifest
binding, receive public key, claimed envelope digest, and response terminal.

Bundle 3 reconstructs and canonically validates each challenge header and
plaintext core, recomputes both typed core digests, and requires the
response-authenticated `challenge_plaintext_digest` to equal the recomputed
plaintext digest. Each nominally typed obligation owns the exact two core byte
strings, both typed core digests, authenticated manifest terminal digest,
receive-key ID/generation/public key, fixed HPKE tuple, response-authenticated
envelope digest, and response terminal. None may be replaced at Bundle 4 input.

Provider-free Bundle 4 atomically consumes the complete Bundle 3 conditional
terminal plus both exact envelope candidates. It validates exact envelope
framing, final/ciphertext digests, fixed purpose/info/AAD/operation/key/binding
topology, and equality to the response-authenticated envelope claims. It
cannot authenticate/decrypt X-Wing HPKE and therefore does not return an
unconditional possession result. Instead it returns one private structural
terminal carrying exactly two nominally typed `PendingHpkeAuthentication`
obligations. One valid and one invalid structural obligation publishes
nothing.

Bundle 5 supplies only the reviewed provider and OS-randomness capability.
Bundle 6 is the first boundary allowed to consume the complete structural
terminal with exact private state, authenticate/open both HPKE envelopes,
compare both recovered plaintexts to the retained canonical plaintext cores,
and atomically discharge both pending obligations into one unconditional
result. Caller-supplied relationship, direction, key, proof, predecessor,
plaintext, or envelope-digest authority remains forbidden throughout.

## Nonclaims and stop conditions

This decision does not accept successor bytes, evidence, roots, a digest, or
runtime implementation. It does not alter v4, enable an ordinary/release
runtime, add providers/state/ABI/Dart, or claim transport/open closure.

Stop if implementation would:

- mutate or reinterpret any accepted v4 byte;
- add an authenticated family/object/proof assignment or construction value;
- generate randomized challenge-envelope bytes after response authentication;
- omit the exact challenge semantic pair from either typed obligation;
- expose a conditional/structural terminal as open, claim provider-free HPKE
  authentication, or discharge one obligation alone;
- accept caller-selected authority-bearing fields or digests; or
- require currentness/deadline claims from timing provenance not privately
  retained by the prior terminal.
