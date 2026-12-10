# M8-022 Minimal Isolated `v2_dev` Wire Profile

> **Current v2 design.** [Spec §20](../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments)
> supersedes the earlier ordinary-message authorship, sender-auth key and
> per-message signature rules discussed below. Ordinary v2 chat uses
> authenticated encryption and carries no transferable sender signature.
> Relay records can still link a stored message to the sending account.

Status: assigned immutable development profile; ordinary-runtime `REJECT`
preserved

This document freezes the exact application-facing schema boundary used by the
M8-022 qualification package. The project owner approved the exact indivisible 179-row
assignment package on 2026-07-23 against evidence baseline
`0eb1f55d0e9d8da4b9002c35274de94fe4124e00` and reviewed allocation-bundle
SHA-384
`a8dfb8e8fdc0c6d57c931bb86b9b710bb0b40079a2ab5e318b315a5e01b8fed05d4033f33ce8943e8967ebacc2c22da8`.
The assignment contains two immutable stable family/version rows and 177
immutable development rows. Every row remains rejected by ordinary runtime,
persistence, transport, and production dispatch.

## Fixed construction tuple

- protocol family: immutable stable assignment `0x0001` (`RELATIONSHIP_V2`)
- protocol version: immutable stable assignment `0x0002` (`V2_DEV_1`)
- suite id: immutable development assignment `0x8000`
  (`M8-022-MINIMAL-V2-DEV`)
- canonical encoding: assigned SRBE-1 `0x0001`
- HPKE: Base mode, `draft-ietf-hpke-pq-05` plus
  `draft-irtf-cfrg-concrete-hybrid-kems-04` `MLKEM768-X25519`,
  HKDF-SHA-256, ChaCha20-Poly1305
- hybrid authentication: pure RFC 8032 Ed25519 plus pure FIPS 204 ML-DSA-65,
  both over the identical 152-octet `SignatureTbsFrame`, empty provider
  contexts, strict `AND`
- application digest: complete SHA-384, 48 octets
- all integers: unsigned big-endian

The exact provider/draft provenance is owned by the separate M8-022 provider
qualification lane. This file fixes application bytes and acceptance rules,
not provider approval.

## Reusable canonical types

| Type | Exact encoding and validity |
|---|---|
| `Registry<K>` | `u16`; caller-expected namespace `K`; `0x0000`, `0xFFFF`, unknown, and unassigned values reject |
| `Id<K>` | 32 raw octets; all-zero rejects; namespace `K` is not interchangeable |
| `Digest<K>` | 48 raw SHA-384 octets; all-zero rejects unless a schema explicitly names a typed empty digest (none in this profile) |
| `Generation<K>` | `u64`; initial generation is exactly 1; zero and wrap reject |
| `TimestampMs` | `u64` POSIX milliseconds; authority is schema-specific |
| `Nonce<K>` | 32 raw octets; all-zero rejects; fresh per named operation |
| `XWingPublicKey` | 1,216 raw octets |
| `XWingEncapsulation` | 1,120 raw octets |
| `Ed25519PublicKey` | 32 raw octets; strict canonical key validation |
| `MlDsa65PublicKey` | 1,952 raw octets; strict FIPS 204 encoding validation |
| `HybridSigningPublicKeyMaterial` | `0x0001 || Ed25519PublicKey[32] || 0x0002 || MlDsa65PublicKey[1952]`; exactly 1,988 octets |
| `HybridSignatureSet` | `0x0001 || Ed25519Signature[64] || 0x0002 || MlDsa65Signature[3309]`; exactly 3,377 octets |
| `VarBytes<N>` | `u32 length || bytes[length]`; `length <= N`; no trailing bytes |
| `FixedList<T,N>` | `u16 count || count*T`; exact schema order; `count <= N` |

Every SRBE object begins with the accepted 16-octet prefix
`"SRB1" || encoding_id:u16 || frame_type:u16 || object_type:u16 ||
schema_version:u16 || body_length:u32`. The prefix length must equal the exact
remaining body before any attacker-sized allocation.

## Phase roles and transcript roles

`INITIATOR` and `RESPONDER` are pre-order bootstrap phase roles.
`P0` and `P1` are post-order transcript roles. They occupy disjoint registries,
typed model fields, parsers, and expected-context tables.

The sealed invitation contains exactly one `INITIATOR` bootstrap-control receive
key commitment. The encrypted reply contains exactly one `RESPONDER`
commitment. Each commitment includes the phase role, a distinct typed
`BootstrapControlReceiveKeyId`, generation 1, the complete 1,216-octet public
key, and a fresh key nonce. The later HPKE
`recipient_key_binding_content_digest` mapping is exact and acyclic:
`INITIATOR` uses `digest<V2BootstrapInvitationCore>`, while `RESPONDER` uses
`digest<ResponderContributionCommitmentSeedCore>`. No reply-envelope,
post-order transcript, or later control object enters either binding preimage.

After both completed `BootstrapPreludeCore` values are authenticated, each side
constructs these fixed 80-octet unsigned-byte comparison tuples:

```text
role_nonce[32] || bootstrap_prelude_core_content_digest[48]
```

The lower tuple maps to `P0`; the higher maps to `P1`. Equality of either
complete tuple, either role nonce, or either prelude digest rejects the attempt.
`BootstrapInstanceCore` records `p0_phase_role`, `p1_phase_role`, and the two
ordered prelude digests, thereby making the mapping explicit. The two phase
roles must be distinct and exhaustive. After that core is accepted:

- every transcript-role field accepts only `P0` or `P1`;
- every phase-role field accepts only `INITIATOR` or `RESPONDER`;
- a phase-role numeric value in a transcript-role field, or vice versa, rejects;
- directions are derived only from transcript roles (`P0_TO_P1` or
  `P1_TO_P0`), never from invitation/reply order.

## Assigned M8-022 registries

All values in this section are immutable assignments inside the isolated
M8-022 package. Separate registries may reuse a number because the schema
position selects the namespace. Numeric equality across registries conveys no
equivalence.

| Registry | Assigned values |
|---|---|
| phase role | `0x8100 INITIATOR`, `0x8101 RESPONDER` |
| transcript role | `0x8200 P0`, `0x8201 P1` |
| direction | `0x8300 P0_TO_P1_RELATIONSHIP`, `0x8301 P1_TO_P0_RELATIONSHIP`, `0x8302 NON_RELATIONSHIP_SCOPED` |
| verification policy | `0x8000 STRICT_ED25519_AND_ML_DSA_65` |
| scope kind | `0x8000 INVITATION_ATTEMPT`, `0x8001 BOOTSTRAP_INSTANCE`, `0x8002 RELATIONSHIP`, `0x8003 RELATIONSHIP_DIRECTION` |
| HPKE purpose | `0x8000 SEALED_INVITATION`, `0x8001 BOOTSTRAP_REPLY`, `0x8002 BOOTSTRAP_CONTROL`, `0x8003 RECEIVE_KEY_POSSESSION`, `0x8004 ESTABLISHED_EPOCH_MESSAGE` |
| HPKE AAD purpose | same order and values as HPKE purpose, but in its independent registry |
| recipient HPKE key role | `0x8000 REQUEST_SEAL`, `0x8001 ONE_TIME_BOOTSTRAP_REPLY`, `0x8002 BOOTSTRAP_CONTROL_RECEIVE`, `0x8003 RELATIONSHIP_RECEIVE_EPOCH` |
| content schema | `0x8000 CHAT_TEXT_V1` |
| custody class | `0x8000 BOUNDED_EPOCH_CUSTODY` |
| readiness variant | `0x8000 ZERO_SIBLING_SCAFFOLD` |
| bootstrap-control content | `0x8000 CONTRIBUTION`, `0x8001 TRANSCRIPT_CONFIRMATION`, `0x8002 PIN_ACK`, `0x8003 INITIAL_HEADS`, `0x8004 RECEIVE_POSSESSION_RESPONSE`, `0x8005 READINESS`, `0x8006 ACTIVATION_PROPOSAL`, `0x8007 ACTIVATION_ARMED`, `0x8008 ACTIVATION_COMMIT`, `0x8009 ACTIVATION_COMMIT_ACK`, `0x800A OPEN_FINALIZATION` |

Object types, schema versions, digest purposes, and signature purposes use the
ordered assigned tables frozen in
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_qualification/schema/candidate_registry.json`.
Every schema version is development assignment `0x8000`. A known value in an
unlisted tuple
is illegal.

## Frozen 64-entry census

The profile has exactly 64 entries and no extensible `other` arm. The earlier
61-entry count was discovery, not a frozen or owner-approved census; exact-byte
work added the two already-required typed commitment preimages and one typed
public-key-material digest preimage rather than reusing an unrelated object
type or hashing naked bytes:

- 24 canonical cores or reconstructed digest aggregates;
- 3 purpose-specific HPKE envelopes;
- 14 fixed-proof SRBE authenticated objects;
- 1 generic post-reply bootstrap-control carrier;
- 1 ordinary routing container;
- 3 private API DTOs;
- 8 local protected-state records;
- 9 backend-private records; and
- 1 alias.

The ordered names and classifications are machine-readable in
`schema/object_census.json`. Unknown names, objects outside the census, fake
provisioning objects, object `0x0006`, SRPA, DeviceSet, recovery, rotation, and
successor objects reject this profile.

## Exact core layouts

The fields below are encoded in the listed order. `content_digest(X)` always
means full SHA-384 of the accepted `ObjectDigestFrame` for exact canonical
bytes of `X`. Aggregates are encoded and digested exactly like semantic cores;
their bytes are reconstructed rather than transmitted.

1. `RequestSealTargetCore`: `request_target_id:Id`, `request_seal_key_id:Id`,
   `request_seal_key_generation:u64=1`, `request_seal_public_key:XWingPublicKey`,
   `target_nonce:Nonce`.
2. `AuthenticatedInvitationCapabilityCore`: `environment_id:Id`,
   `invitation_capability_id:Id`, `request_seal_target_digest:Digest`,
   `invitation_auth_keyset_id:Id`, `invitation_auth_keyset_generation:u64=1`,
   `invitation_auth_public_keys:HybridSigningPublicKeyMaterial`,
   `issued_at:u64`, `expires_at:u64`, `reuse_policy:u16=SINGLE_ACTIVE_ATTEMPT`,
   `capability_nonce:Nonce`. Exactly seven days maximum lifetime.
3. `BootstrapPreludeSeedCore`: construction tuple (four `u16`),
   `role_nonce:Nonce`, `bootstrap_nonce:Nonce`.
4. `ResponderContributionCommitmentSeedCore`: construction tuple,
   `responder_role_nonce:Nonce`, `contribution_id:Id`,
   `contribution_nonce:Nonce`, `outgoing_sender_control_keyset_id:Id`,
   `outgoing_sender_control_generation:u64=1`,
   `outgoing_sender_control_public_keys:HybridSigningPublicKeyMaterial`,
   `incoming_direction_context_id:Id`, `incoming_receive_control_keyset_id:Id`,
   `incoming_receive_control_generation:u64=1`,
   `incoming_receive_control_public_keys:HybridSigningPublicKeyMaterial`,
   `phase_role=RESPONDER`, responder bootstrap-control receive key
   id/generation/public key, and `bootstrap_control_key_nonce:Nonce`. The
   responder-contribution commitment therefore covers the responder's control
   key before `ReplyAttemptBinding` and `InvitationPossessionProof` exist.
5. `V2BootstrapInvitationCore`: `invitation_nonce:Nonce`,
   `invitation_attempt_replay_id:Id`, `capability_digest:Digest`, complete
   `initiator_prelude_seed_core`, `initiator_prelude_commitment:Digest`,
   complete `BootstrapReplyPublicKeyCommitmentCore` and its typed `Digest`,
   `phase_role=INITIATOR`, bootstrap-control receive key id/generation/public
   key, and `bootstrap_control_key_nonce:Nonce`. The bootstrap-control key id,
   public key, and nonce must all differ from the one-time reply key tuple;
   cross-role key reuse rejects even if both public keys are otherwise valid.
6. `SealedInvitationHeaderCore`: construction tuple,
   `invitation_attempt_id:Id`, `request_target_id:Id`,
   `capability_digest:Digest`, `request_seal_target_digest:Digest`,
   `client_created_at:u64`, `capability_expires_at:u64`,
   `plaintext_length:u32`, `plaintext_bucket:u16`. Only the request route may
   carry the outer target token; no account/device/grant id is allowed.
7. `RequestAttemptBindingCore`: `capability_digest`, request family/version,
   typed request target id, request-seal key id, `sender_conversation_ref:Id`,
   `request_client_message_id:Id`, invitation nonce/replay id,
   initiator-prelude commitment, reply key id/commitment, and exact sealed
   invitation envelope digest.
8. `ReplyAttemptBindingCore`: `request_attempt_binding:Digest`,
   `reply_intent_id:Id`, `reply_payload_digest:Digest`, responder-prelude
   commitment, and responder-contribution commitment.
9. `BootstrapReplyHeaderCore`: construction tuple, `invitation_attempt_id:Id`,
   request/reply attempt bindings, reply intent id, one-time reply key id and
   generation, `reply_deadline:u64`, `plaintext_length:u32`,
   `plaintext_bucket:u16`.
10. `BootstrapReplyPayloadCore`: complete responder prelude seed,
    responder-prelude commitment, complete responder-contribution commitment
    seed, responder-contribution commitment, `phase_role=RESPONDER`, responder
    bootstrap-control receive key id/generation/public key/key nonce, reserved
    logical message id, complete `ChatTextPayloadCommitmentCore`, its typed
    `reply_payload_digest`, and complete `InvitationPossessionProof`.
11. `InvitationPossessionProofInputCore`: capability digest, request-attempt
    binding digest, reply-attempt binding digest, responder-prelude digest,
    responder-contribution digest, typed bootstrap-reply key id, typed
    `BootstrapReplyPublicKeyCommitmentCore` digest, bootstrap instance id,
    construction tuple, capability-expiry `u64`, and typed invitation-attempt
    replay id in that order. No free-form domain string is encoded; the digest
    and signature purpose registries supply the domain.
12. `BootstrapPreludeCore`: complete prelude seed followed by
    `request_attempt_binding:Digest` and `reply_attempt_binding:Digest`.
13. `BootstrapInstanceCore`: construction tuple, `bootstrap_instance_id:Id`,
    `p0_phase_role`, `p0_role_nonce`, `p0_prelude_digest`, `p1_phase_role`,
    `p1_role_nonce`, `p1_prelude_digest`, request and reply attempt bindings.
14. `ContributionCore`: construction tuple, bootstrap instance id, ordered P0
    and P1 prelude digests, `transcript_role`, contribution id/nonce, request
    and reply bindings, outgoing direction and sender-control keyset tuple,
    incoming direction/context and receive-control keyset tuple. Direction must
    match the transcript role.
15. `BootstrapTranscriptCore`: construction tuple, bootstrap instance id,
    capability digest, invitation-possession-proof final digest, request/reply
    bindings, ordered P0/P1 prelude, contribution, contribution-proof digests,
    `p0_phase_role`, `p1_phase_role`, both phase-owned bootstrap-control receive
    key ids/generations/public-key-material digests/enclosing binding digests,
    ordered direction context ids, and the four ordered relationship-control
    keyset ids, generations, and public-key-material digests.
16. `ReceiveKeyPossessionChallengeHeaderCore`: construction tuple,
    bootstrap instance id, transcript digest, relationship-direction context
    id, direction, epoch id and generation, receive-manifest final digest,
    sender-auth-head final digest, ordered P0/P1 `PinAck` digests, challenge id,
    recipient receive-epoch key id/generation, expires_at, and plaintext bucket.
    It contains no relationship id or exact plaintext length.
17. `ReceiveKeyPossessionChallengePlaintextCore`: bootstrap instance id,
    transcript digest, relationship-direction context id, direction, epoch
    id/generation, receive-manifest digest, sender-auth-head digest, ordered
    P0/P1 `PinAck` digests, challenge id, `challenge_secret:Nonce`, and
    `challenge_plaintext_nonce:Nonce`.
18. `EstablishedEnvelopeOuterHeaderCore`: construction tuple,
    relationship-direction context id, direction, epoch id/generation,
    receive-manifest final digest, sender-auth-head final digest, logical message
    id, client submission id, custody class, client-created time,
    epoch-not-after, payload bucket, and ciphertext length. It contains no
    relationship id or exact plaintext length; the exact payload length exists
    only inside `EncryptedContentCore`.
19. `EncryptedContentCore`: content schema, logical payload id,
    `payload_digest:Digest`, exact `payload_length:u32`, bucket id,
    `padded_payload:VarBytes<16384>`. The variable-byte length must equal the
    selected bucket exactly; bytes after payload length are all zero.
20. `CiphertextDigestCore`: `hpke_encapsulation:XWingEncapsulation`,
    `ciphertext_length:u32`, exact ciphertext bytes capped by the applicable
    object, and no other fields.
21. `BootstrapControlCarrierHeaderCore`: construction tuple, bootstrap instance
    id, sender transcript role, recipient transcript role, control content type,
    control operation id, recipient bootstrap-control key id/generation,
    recipient enclosing key-binding digest, attempt deadline, and plaintext
    bucket. It contains no relationship id, relationship direction, phase role,
    or exact plaintext length.
22. `BootstrapReplyPublicKeyCommitmentCore`: construction tuple,
    invitation-attempt replay id, one-time bootstrap-reply key id, generation
    1, complete 1,216-octet public key, and fresh reply-key nonce. Its typed
    `ObjectDigestFrame` digest is the only
    `bootstrap_reply_public_key_commitment` value.
23. `ChatTextPayloadCommitmentCore`: construction tuple, content schema
    `CHAT_TEXT_V1`, logical payload id, exact payload length, and exactly that
    many unpadded valid UTF-8 octets. Its typed `ObjectDigestFrame` digest is
    the pre-envelope `reply_payload_digest` for the reserved reply and the
    `payload_digest` carried by `EncryptedContentCore`.
24. `PublicKeyMaterialCommitmentCore`: construction tuple, material kind,
    logical key or keyset id, generation, exact material length, and complete
    public-key bytes. The material-kind branch fixes X-Wing at 1,216 octets or
    hybrid signing material at 1,988 octets. No other length or branch exists.

`ChatTextV1` is the `0x8000` content-schema arm inside
`EncryptedContentCore`, not a separately framed object. It accepts 1 through
16,384 exact valid UTF-8 octets with no BOM insertion, normalization,
line-ending rewrite, or implicit split.

`BootstrapTranscriptCore` carries each mapped bootstrap-control key id,
generation, enclosing typed binding-core digest, and typed
`PublicKeyMaterialCommitmentCore` digest. Relationship-control material uses
the same typed commitment core. The transcript contains no naked or ad-hoc
raw-public-key digest.

## HPKE envelopes and bootstrap-control carrier

Each purpose-specific HPKE envelope is:

```text
SRBE prefix
exact visible header core
XWingEncapsulation[1120]
ciphertext_length:u32
ciphertext[ciphertext_length]
ciphertext_digest:Digest<CiphertextDigestCore>
final_envelope_digest:SHA-384(all preceding exact envelope bytes)
```

The three envelope schemas are `SealedInvitationEnvelope`,
`BootstrapReplyEnvelope`, and `ReceiveKeyPossessionChallengeEnvelope`. Their
plaintext/header/info/AAD/key-role tuple is fixed by the matrix below.

`BootstrapControlCarrier` has the same envelope shape, but its visible header
is fixed as: construction tuple, bootstrap instance id, sender transcript role,
recipient transcript role, control content type, control operation id,
recipient bootstrap-control receive key id/generation, recipient enclosing
key-binding digest, attempt deadline, and plaintext bucket. It contains no
relationship id, relationship direction, phase role, or exact plaintext
length. It accepts only a bootstrap-control content type listed in this
profile. The recipient key is selected by the post-order mapping while its
binding digest resolves exactly to `V2BootstrapInvitationCore` for the phase
`INITIATOR` key or `ResponderContributionCommitmentSeedCore` for the phase
`RESPONDER` key. Its `HpkeInfoFrame` uses
`BOOTSTRAP_INSTANCE` scope and `NON_RELATIONSHIP_SCOPED` direction; transcript
roles in its header select the ordered participant, but bootstrap control does
not impersonate an established relationship direction.

## Fixed-proof authenticated objects

Each authenticated object is exact `SRBE prefix || SignedCoreBytes || fixed
proof slots || final_authenticated_object_digest[48]`. The terminal digest is
SHA-384 of all preceding exact object bytes. There is no proof count, optional
proof, extension arm, or transmitted TBS. Each proof slot is one 3,377-octet
`HybridSignatureSet`; its expected TBS tuple is caller-fixed.

| Object | Exact proof slots, in order | Scope/direction |
|---|---|---|
| `InvitationPossessionProof` | invitation-auth keyset | invitation attempt / non-relationship |
| `ContributionProofBundle` | participant outgoing sender-control; participant incoming receive-control | bootstrap instance / each slot's canonical relationship direction |
| `BootstrapTranscriptConfirmation` | participant outgoing sender-control; participant incoming receive-control | bootstrap instance / each slot's canonical relationship direction |
| `PinAck` | participant outgoing sender-control; participant incoming receive-control | bootstrap instance / each slot's canonical relationship direction |
| `SenderAuthHead` | direction sender-control | relationship direction / exact direction |
| `ReceiveEpochManifest` | direction receiver-control | relationship direction / exact direction |
| `ReceiveKeyPossessionResponse` | direction receiver-control | relationship direction / exact direction |
| `RelationshipReadiness` | exactly one direction-role proof per instance; four ordered instances: P0→P1 sender, P0→P1 receiver, P1→P0 sender, P1→P0 receiver | relationship direction / exact direction |
| `ActivationProposal` | direction sender-control | one instance per direction / exact direction |
| `ActivationArmed` | direction receive-control | one instance per direction / exact direction |
| `ActivationCommit` | direction sender-control | one instance per direction / exact direction |
| `ActivationCommitAck` | direction receive-control | one instance per direction / exact direction |
| `RelationshipOpenFinalization` | endpoint outgoing sender-control; endpoint incoming receive-control | exactly two endpoint-specific objects, each with two local proofs |
| `EstablishedEpochEnvelope` | direction sender-auth keyset | relationship direction / exact direction |

All signed cores start with the fixed construction tuple and bind the exact
bootstrap instance or relationship, relevant predecessor/final digests,
operation id, transcript role where applicable, and a fresh operation nonce.
The machine-readable fixed field sequences and legal TBS tuples are in
`schema/legal_tuple_matrix.json`; omission or slot reordering rejects.

## Caps and terminal policy

- complete `SealedInvitationEnvelope`: 32,768 octets
- complete `BootstrapReplyEnvelope`: 32,768 octets
- complete `ReceiveKeyPossessionChallengeEnvelope`: 8 KiB
- complete `BootstrapControlCarrier`: 32,768 octets
- complete `EstablishedEpochEnvelope`: 32,768 octets
- bootstrap-control decrypted payload: 24,576 octets
- `ChatTextV1`: 1..16,384 UTF-8 octets
- payload buckets: 256, 1,024, 4,096, 8,192, 16,384 octets
- epoch per direction: earliest of 86,400,000 milliseconds, 1,024 uniquely
  admitted logical messages, or 4,194,304 exact authenticated ciphertext octets
- invitation: 7 days; request/reply: 24 hours bounded by capability expiry;
  post-reply open: 15 minutes bounded by capability expiry
- zero overlap, grace, successor, late-old acceptance, or automatic healing

Exact retry reuses all bytes and increments no counter. Any same typed operation
id with different bytes, deadline expiry, bound drift, role-map contradiction,
clock rollback, or ambiguous persisted state freezes the whole relationship and
requires isolated reset/re-pair.

An operation that brings a counter exactly to 1,024 messages or 4,194,304
ciphertext octets is admitted atomically and immediately terminalizes the
direction. Any operation that would exceed either limit rejects without message
or byte increment and without custody insertion. The reserved first reply is an
ordinary uniquely admitted logical message and counts once toward both limits.

## Closed HPKE tuple matrix

| HPKE purpose | Plaintext core | Visible header | Scope | Direction | Operation id kind | Recipient key role | Binding object |
|---|---|---|---|---|---|---|---|
| sealed invitation | `V2BootstrapInvitationCore` | `SealedInvitationHeaderCore` | invitation attempt | non-relationship | invitation attempt id | request seal | `RequestSealTargetCore` |
| bootstrap reply | `BootstrapReplyPayloadCore` | `BootstrapReplyHeaderCore` | invitation attempt | non-relationship | reply intent id | one-time bootstrap reply | `V2BootstrapInvitationCore` |
| bootstrap control | one allowlisted authenticated control object | `BootstrapControlCarrierHeaderCore` | bootstrap instance | non-relationship | control operation id | bootstrap-control receive | `INITIATOR → V2BootstrapInvitationCore`; `RESPONDER → ResponderContributionCommitmentSeedCore`, selected through the verified role map |
| receive possession | `ReceiveKeyPossessionChallengePlaintextCore` | `ReceiveKeyPossessionChallengeHeaderCore` | relationship direction | exact relationship direction | challenge id | relationship receive epoch | `ReceiveEpochManifest` |
| established message | `EncryptedContentCore` | `EstablishedEnvelopeOuterHeaderCore` | relationship direction | exact relationship direction | logical message id | relationship receive epoch | `ReceiveEpochManifest` |

Known values in any other combination fail before HPKE setup/open. In
particular, invitation/reply order never selects a relationship direction.

## Private/state census boundaries

The three private DTOs are `EpochMessageListRequest`, `EpochMessageListPage`,
and `ProcessedAcknowledgement`. The page cap is 64 envelopes or 1 MiB canonical
bytes, whichever occurs first. The acknowledgement is accepted only after one
atomic local commit of verified replay binding, allowlisted payload, and exact
ack outbox; it is not sender-visible authority.

The eight local protected records are `InvitationAttemptReplayRecord`,
`ReplyIntentReservationRecord`, `LocalRelationshipPinState`,
`RelationshipHeadPinRecord`, `LocalRelationshipOpenRecord`,
`OrdinaryEnvelopeOutboxRecord`, `TransportReplayAndPayloadBindingRecord`, and
`ProcessedCommitAndAckOutboxRecord`.

The nine backend-private records are `InvitationCapabilityLifecycleRecord`,
`IsolatedAttemptState`, `PrivateEligibilitySnapshot`, `FinalOpenCasState`,
`EpochCiphertextCustodyRow`, `DeviceEpochEntitlementInterval`,
`ProcessedCursorRecord`, `CustodyRetentionState`, and
`RedactedConflictRecord`.

`ReservedFirstReplyEnvelope` is the sole alias. It is an ordinary
`EstablishedEpochEnvelope` whose logical message/payload ids and payload digest
equal the durable reply reservation. It has no distinct object or content tag.

## Required structural vectors

The qualification fixture set must include, at minimum:

- initiator tuple lower than responder maps initiator to P0;
- responder tuple lower maps responder to P0;
- equal tuple, equal nonce, equal prelude digest, duplicate phase role, missing
  phase role, and non-exhaustive mapping reject;
- any `INITIATOR`/`RESPONDER` value in transcript-role fields rejects;
- any `P0`/`P1` value in phase-role fields rejects;
- post-order control encryption selects the mapped recipient key while binding
  the exact pre-order invitation/reply core digest;
- swapped control key ids, generations, public keys, phase roles, or binding
  digests reject;
- wrong object/schema/purpose/scope/direction/role tuple, proof omission,
  proof reordering, truncation, extension, trailing bytes, wrong length,
  over-cap allocation, invalid UTF-8, nonzero padding, and illegal bucket reject;
- exact retry is byte-identical; same operation id with changed bytes rejects;
- 1,024-message, 4-MiB, and 24-hour boundaries independently terminate;
- assigned M8-022 values reject outside an explicitly selected,
  release-excluded development runtime.

These vectors are structural qualification evidence only. They do not by
themselves claim provider interoperability, platform execution, or runtime
enablement. The separate digest-bound owner decision is the sole registry
assignment authority.
