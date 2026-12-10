# M8-023 Bundle 6B endpoint-local operation and lifecycle contract

## Status, authority, and disposition

- Candidate disposition: `CONTRACT_CANDIDATE_PENDING_INDEPENDENT_REVIEW`
- Frozen implementation predecessor:
  `32fdc6b533986bfa4689652e1e548c8b4751ede3`
- Owner direction: the project owner's 2026-08-29 approval of endpoint-local custody,
  typed initialize/abandon/retire lifecycle operations, validated-content-only
  opens, and one coarse authenticated-state-conflict disposition
- Scope: private native-core operation, lifecycle, provider-call, and
  `EncryptedContentCore` authority only
- Delivery disposition: `DEVELOPMENT_ONLY_NOT_DELIVERABLE`
- Ordinary runtime: `REJECT`

This candidate changes no assigned SRBE bytes, registry value, algorithm,
provider, ABI, Dart/app surface, loader, package, release, delivery, backend,
or upstream path. Accepted v5 remains byte authority only for the unaffected
byte-identical families. The accepted v6 successor is the sole authority for
`EstablishedEpochEnvelope`, `EstablishedEnvelopeOuterHeaderCore`,
`EncryptedContentCore`, their cross-layer smallest-bucket rule, and their
affected vectors. It does not authorize implementation until a fresh
independent review accepts the complete contract with no pending finding.

The accepted Bundle 6A `SRV2SECR` version-1 codec remains byte-for-byte
authoritative. Bundle 6B may use its private parse, fixed-slot ownership,
provider-derived public comparison, and consume-to-encode machinery; it may
not change the format, role union, generation, cap, collision rules,
zeroization claim, or structural acceptance of all 2,048 canonical subsets.

## Scope and explicit nonclaims

Bundle 6B freezes:

- one endpoint-local state input and one endpoint-local state result for each
  production operation;
- three private lifecycle operations;
- one closed result taxonomy;
- seventeen typed transport families, each with an atomic seal and open;
- exact private role requirements and transitions;
- provider and randomness ownership;
- complete `EncryptedContentCore` encode/open validation; and
- a qualification-only discharge of Bundle 4's paired pending topology.

It does not own protected storage, clocks, replay ledgers, counters, lifecycle
records, outboxes, readable history, custody rows, acknowledgements,
relationship-state progression, crash recovery, rollback detection, or
freeze/quarantine persistence. Those remain M8-025. Relay admission, request
routing, ciphertext custody, listing, processed cursors, and backend-private
conflict records remain M8-024. ABI/Dart and release-excluded binding work
remain Bundle 7; packaging and live selection remain M8-026.

The native core validates cryptographic and canonical authority supplied to an
operation. It does not decide that a user-visible workflow phase is current,
that a deadline source is trusted, that an outbox row was committed, or that a
relationship is safe to expose. No successful Bundle 6B operation by itself
means `relationship_open`, `message_processed`, durable retry, delivery, or
cross-device synchronization.

## Endpoint-local private authority

### Closed role notation

The eleven Bundle 6A roles are abbreviated only in this document:

- `RS` = `REQUEST_SEAL / 0x8000` (X-Wing);
- `OR` = `ONE_TIME_BOOTSTRAP_REPLY / 0x8001` (X-Wing);
- `BC` = `BOOTSTRAP_CONTROL_RECEIVE / 0x8002` (X-Wing);
- `RE` = `RELATIONSHIP_RECEIVE_EPOCH / 0x8003` (X-Wing);
- `IA` = `INVITATION_AUTH / 0x8500` (hybrid signing);
- `S01`, `R01` = P0-to-P1 sender-control and receiver-control;
- `S10`, `R10` = P1-to-P0 sender-control and receiver-control; and
- `A01`, `A10` = P0-to-P1 and P1-to-P0 sender-auth.

Every role has generation exactly 1. Role names select distinct typed ID
namespaces even where Bundle 6A uses the same 32-octet entry representation.

### Exact endpoint role maps

The authenticated transcript role, never initiator/responder order, fixes
directional private ownership:

- P0 owns local outgoing `S01`, local incoming `R10`, local outgoing `A01`,
  and local incoming `RE` for direction P1-to-P0.
- P1 owns local outgoing `S10`, local incoming `R01`, local outgoing `A10`,
  and local incoming `RE` for direction P0-to-P1.

`RE` has one wire role tag because one endpoint state contains only its own
incoming direction. Complete retained typed public authority supplies the
direction, context, epoch ID, and key ID that disambiguate it. A state without
that authority is structurally valid but operation-ineligible.

`RS` and `IA` are the reusable capability pair and belong only to the
capability-owning/responder endpoint. `OR` belongs only to the initiator and
only to one invitation attempt. Each endpoint owns one `BC` for the attempt.
No production inventory contains a peer's private role.

### Production inventories

An operation accepts only the exact inventory needed for its current local
phase, optionally plus the complete reusable capability pair `{RS, IA}` when
the same endpoint owns that capability. It rejects an isolated half-pair,
opposite-role private material, an unexpected same-kind key, or a role whose
typed ID, generation, or provider-derived public material differs from the
retained authenticated graph.

The valid phase inventories are:

1. exact empty state means only one of: not initialized capability storage,
   fresh initiator attempt before invitation seal, or abandoned initiator
   attempt after cleanup. The separately supplied typed workflow authority
   selects which meaning; empty bytes alone select none;
2. capability idle: exactly `{RS, IA}`;
3. initiator after invitation seal and before reply open: exactly `{OR, BC}`;
4. responder after invitation open and before reply seal: exactly `{RS, IA}`;
5. responder after reply seal: `{RS, IA, BC}` plus its exact local control
   pair (`{S01, R10}` for P0 or `{S10, R01}` for P1);
6. initiator after authenticated reply open: `{BC}` plus its exact local
   control pair; `OR` is absent;
7. post-head endpoint: the applicable inventory above plus the local outgoing
   `A01` or `A10` after `INITIAL_HEADS` seal and plus local incoming `RE` after
   `RECEIVE_MANIFEST` seal; and
8. established endpoint after the peer finalization is opened and atomically
   persisted: its local control pair, local outgoing sender-auth, and local
   incoming `RE`, optionally plus `{RS, IA}` for a capability owner. `BC` is
   absent and may not reappear.

These are operation inventories, not new encoded state variants. The codec
continues to parse every canonical subset. An operation must not infer phase
from a subset alone; its complete typed authority input and M8-025's later
workflow state select the operation.

## Private operation result taxonomy

Every lifecycle, seal, and open returns exactly one private result variant.
State has exactly one owner:

```text
Completed<T> {
  updated_secret_state: Zeroizing<Box<[u8]>>,
  typed_result: T
}
RejectedUnauthenticated
AuthenticatedStateConflict
ProviderUnavailable
InternalFailure

SealResult<F> = Completed<Sealed<F>> | RejectedUnauthenticated |
                AuthenticatedStateConflict | ProviderUnavailable | InternalFailure
OpenResult<F> = Completed<Opened<F>> | RejectedUnauthenticated |
                AuthenticatedStateConflict | ProviderUnavailable | InternalFailure
```

`Sealed<F>` and `Opened<F>` never contain, borrow, alias, or provide a second
copy of secret state. `Completed<T>` is the sole state owner. Every sensitive
member of either result, including opened control payloads, human reply bytes,
challenge material while it is needed internally, and validated chat text,
uses an exact-size `Zeroizing<Box<[u8]>>`-backed nominal owner. Sensitive owners
implement none of `Clone`, `Copy`, `Debug`, `Display`, formatting, serde,
hashing, equality, deref/borrow/as-ref, indexing that exposes bytes, or raw
getters. Public envelope bytes and public typed digests may use non-secret
owners only after complete success. A `Completed`, `Sealed`, or `Opened` type
containing any sensitive owner inherits the same trait and observation bans.

- `Completed` publishes one complete canonical state and one complete typed
  result together. Neither member may be observed independently.
- `RejectedUnauthenticated` covers malformed, noncanonical, truncated,
  extended, over-cap, wrong tuple/profile/type/purpose/scope/direction/role,
  digest, proof, signature, HPKE, padding, UTF-8, or other failure while no
  schema-applicable peer/role authentication chain has completed. It returns
  no plaintext, parsed field, state, offset, cause, or diagnostic. Later
  discovery never changes this classification by itself. Only a contradiction
  in facts covered by the exact C1--C17 proof chain, or in independently
  trusted local protected state, is conflict-eligible; the C1--C17 matrix is
  the sole candidate classification authority.
- `AuthenticatedStateConflict` covers a candidate only when the exact C1--C17
  row's chain succeeds and a fact covered by that chain contradicts retained
  authenticated authority. It also covers independently trusted local
  protected state that is malformed, incomplete for the selected operation,
  opposite-role, collision-bearing, missing an expected secret, unexpectedly
  retaining a retired secret, or unequal to its authenticated public binding.
  It is the sole Bundle 6B return that implies freeze/quarantine. It carries no
  crypto, key-role, field, phase, or conflict detail. It is not M8-025's sole
  freeze source: M8-025 independently freezes for local clock rollback,
  storage binding, fork, expiry, ambiguous durable state, replay, and other
  accepted state-machine conditions that Bundle 6B neither observes nor
  returns.
- `ProviderUnavailable` covers only genuine local OS entropy, key-generation,
  signing, or sealing unavailability. It publishes no state, key, signature,
  ciphertext, or partial typed result and is not evidence of a peer conflict.
- `InternalFailure` covers contained invariant failure or panic. It publishes
  nothing and exposes no diagnostic through this private result.

Authentication ordering is normative. An unauthenticated candidate cannot
cause `AuthenticatedStateConflict` merely by containing bytes that appear to
contradict local state. Candidate-independent local-state validation may return
the conflict before candidate processing. After local state is valid, wire
authentication precedes classification of a candidate-derived conflict, and
complete typed validation precedes success. Base-mode HPKE authenticity alone
does not prove peer authorship where the family requires an invitation or
role-signature chain. The production API exposes no parser error enum or
secret-dependent branch detail.

Protected-state parsing retains typed internal failure provenance until the
coarse result is selected: malformed/colliding protected bytes, wrong local
inventory, or authenticated public-binding mismatch are
`AuthenticatedStateConflict`; deterministic seed-to-public derivation failure,
provider panic, impossible invariant, or contained unwind is `InternalFailure`;
only genuine local entropy, key-generation, signing, or sealing unavailability
is `ProviderUnavailable`. Attacker-controlled public-key, encapsulation,
signature, decapsulation, AEAD-tag, or open failure is always
`RejectedUnauthenticated`, never provider unavailability.

Seal operations have no attacker-authentication stage. Invalid typed authority,
wrong phase inventory, reused/colliding caller-bound identity, or retained graph
contradiction maps to `AuthenticatedStateConflict`; malformed byte containers
that have not established typed authority map to `RejectedUnauthenticated`.

## Atomic publication and retry/crash ownership

The core constructs state and output under private owners, performs every
check, and moves both into `Completed` only at the final publication point.
Failure drops and zeroizes all Rust-owned secret candidates and leaves no
published replacement state or output. An unchanged state is still re-encoded
and returned in `Completed`; callers never recover a consumed input from a
failure result.

This is in-memory atomic publication, not durable atomicity. M8-025 must:

- persist a seal's updated protected state, exact complete envelope, operation
  identity, replay binding, and outbox row in one transaction before emission;
- retry by replaying those exact persisted bytes, never by invoking seal again;
- persist an open's updated protected state, authenticated replay binding,
  complete typed result/readable payload, and any acknowledgement outbox in
  one transaction before acknowledging or rendering;
- only when an exact duplicate has a persisted `Completed` terminal record,
  return that stored successful result without invoking open again; failure
  repetition follows its per-disposition rule below; and
- freeze on the coarse conflict disposition without asking Bundle 6B for a
  diagnostic.

The disposition-to-durability contract is exact:

- `Completed`: M8-025 commits the one returned state and complete typed result
  in the family-specific transaction described here. A later exact duplicate
  is answered from that persisted terminal record; Bundle 6B is not invoked.
- `RejectedUnauthenticated`: commit no protocol state, replay success, payload,
  acknowledgement, or peer inference. Ordinary bounded outer redelivery is
  allowed, but there is no universally persisted duplicate result for this or
  any other failure.
- `AuthenticatedStateConflict`: commit only M8-025's coarse freeze/quarantine
  record and no candidate payload, state replacement, or success artifact.
- `ProviderUnavailable`: durable protocol state remains unchanged. A bounded
  outer retry is legal and is a fresh construction/open attempt under the
  crash/identity rules below; Bundle 6B performs no internal retry.
- `InternalFailure`: durable protocol state remains unchanged, no peer fault is
  inferred, and the caller performs at most one bounded same-version recovery
  attempt before surfacing a local implementation/storage fault for operator
  handling. Repetition never becomes peer conflict or automatic reset.

A crash before M8-025 commits a returned value makes that returned value
nonexistent. Recovery reuses every durable caller-bound intent/reservation ID
that M8-025 had already committed before the call, but Bundle 6B regenerates
every uncommitted native-generated ID, nonce, key, signature randomizer, and
HPKE encapsulation. This is a fresh construction, not a byte retry, because no
complete output/state transaction existed. Once M8-025 has committed a
`Completed` terminal record, recovery and an exact duplicate use only that
stored exact state/bytes/typed result and do not invoke the operation again. A
repeated failure has no such success record and follows only its assigned
disposition rule. Bundle 6B keeps no hidden retry cache, counter, handle,
clock, or persistence metadata.

## Identity and nonce ownership

The caller/native ownership matrix is closed. “Caller-bound” means a typed
M8-025 value durably reserved before the call and therefore reused after a
pre-result crash. “Native” means generated inside Bundle 6B and durable only as
part of `Completed`.

| Owner | Exact identities/nonces | Crash rule |
|---|---|---|
| M8-024/M8-025 authority | `EnvironmentId`, `RequestTargetId`, capability issue/expiry, current relationship/direction/epoch/head IDs and generations | Re-supply unchanged; Bundle 6B never generates or replaces them. |
| M8-025 request intent | `SenderConversationRef`, `RequestClientMessageId`, and any request/attempt workflow identity already present in the durable typed request record | Reuse the durable value; changed reuse is conflict. |
| M8-025 reply intent | `ReplyIntentId`, reserved-first-reply `LogicalMessageId`, reserved `LogicalPayloadId`, and its durable `ClientSubmissionId`/reservation identity | Reuse unchanged. Bundle 6B never regenerates any of them. |
| M8-025 ordinary send intent | ordinary `LogicalMessageId`, `LogicalPayloadId`, `ClientSubmissionId`, and exact payload bytes/digest intent | Reuse unchanged. A changed identity/payload binding is conflict. |
| M8-025 control transition | activation/finalization/readiness/head workflow IDs already fixed by the durable predecessor graph | Reuse unchanged; native envelope construction cannot replace them. |
| Bundle 6B key creation | `InvitationCapabilityId`, all generated HPKE key IDs, and all generated hybrid keyset IDs | Each typed ID uses one independent 32-byte draw. Each X-Wing seed uses its own independent 32-byte draw; each hybrid seed uses one atomic 64-byte draw. Regenerate only if no `Completed` transaction existed. |
| Bundle 6B invitation/bootstrap crypto | `RequestTargetNonce`, `InvitationCapabilityNonce`, `InvitationAttemptId`, `InvitationAttemptReplayId`, `InvitationNonce`, role/bootstrap/key nonces, `ContributionId`, `ContributionNonce`, relationship-direction context ID, and bootstrap-control carrier operation ID | One independent 32-byte draw each; no internal redraw. Persist only through `Completed`. |
| Bundle 6B deterministic derivation | `BootstrapInstanceId`, every typed core/object/ciphertext/envelope digest, and every binding derived by the accepted schemas | No entropy; recompute from the complete canonical preimage and reject mismatch. |
| Bundle 6B possession crypto | `ReceiveKeyPossessionChallengeId`, `ChallengeSecret`, `ChallengePlaintextNonce`, and every response/signature nonce not already caller-bound | One independent 32-byte draw each; raw secrets never become caller-visible. |
| Bundle 6B signatures/HPKE | ML-DSA randomizer and one 64-byte X-Wing encapsulation-randomness block per seal | Fresh per uncommitted attempt; all provider-valid fixed-width values, including all-zero, are accepted; exact persisted retry never calls the provider. |

No name omitted from the native rows may be generated merely because it is 32
octets. In particular durable reply and ordinary-message identities are typed
inputs, not convenience RNG outputs.

## Lifecycle operations

### `initialize_capability`

Input is the exact canonical empty `SRV2SECR` state plus a complete typed
capability-construction input: `EnvironmentId`, `RequestTargetId`, and
`issued_at`/`expires_at` values supplied under M8-024/M8-025 authority. The
core fixes `SINGLE_ACTIVE_ATTEMPT`; the caller cannot select a reuse policy.
Bundle 6B generates a fresh `InvitationCapabilityId`, `RequestSealKeyId`,
`InvitationAuthKeysetId`, `RequestTargetNonce`, `InvitationCapabilityNonce`,
and independent seeds for `RS` and `IA`, derives both complete public keys,
rejects collision with the complete supplied public graph, and constructs the
exact `RequestSealTargetCore`, `AuthenticatedInvitationCapabilityCore`, and
their typed digests.

Success returns exactly `{RS, IA}` and one complete typed
`InitializedCapability` containing the canonical public cores and digests.
No partial key, raw seed, provider-private key, or independently usable public
fragment is returned. A nonempty input is a conflict, not implicit rotation.

### `abandon_attempt_preserving_reusable_capability`

Input is one valid endpoint-local attempt state and the typed local attempt
authority selected by M8-025. The operation consumes the state and removes
`OR`, `BC`, `RE`, every directional control role, and every sender-auth role.
It returns `{RS, IA}` only when both reusable capability entries were present
and matched their authenticated capability graph; otherwise it returns the
exact empty state. A half capability pair or mismatched pair is a conflict.

The operation generates no randomness and does not authenticate, revoke, or
delete any backend record. M8-025 may invoke it only before local finalization
is durably committed or emitted, or any earlier exact irreversible boundary
that can permit the peer to open. After that cutoff, capability-preserving
abandon is forbidden: recovery uses the exact terminal bytes, or M8-025 freezes
and performs the separately authorized reset/re-pair path. The core requires a
typed pre-cutoff authority because it cannot infer that workflow fact from
secret bytes. The operation makes no secure-erasure claim beyond Bundle 6A's
Rust-owned zeroization boundary.

### `retire_capability`

Input is one valid endpoint state containing the complete matching `{RS, IA}`
pair plus authenticated capability retirement authority already accepted by
the owning workflow. The operation removes exactly `RS` and `IA`, retains every
other valid endpoint-local role byte-for-byte, generates no randomness, and
returns a typed `CapabilityRetired` containing only public capability/digest
identity. A missing/half/mismatched pair is a conflict. Retirement does not
claim remote deletion, backend revocation, expiry, sender visibility, or
cryptographic erasure of copies.

No same-role replacement, regeneration, rotation, merge, import, export, raw
lookup, per-key delete, or generic state-edit operation is authorized.

## Common typed seal/open boundary

All seventeen families are distinct Rust types and distinct functions. There
is no family tag accepted from a caller, generic dispatcher, generic HPKE
operation, raw sign/verify API, raw encrypt/decrypt API, or caller-selected
info/AAD. A family input contains:

- one consumed exact-size endpoint-local secret-state owner;
- the complete canonical typed public/authenticated predecessor graph needed
  for that family;
- only that family's semantic construction input or complete candidate
  envelope; and
- caller-owned workflow facts (current phase, trusted time decision, replay
  decision, persisted predecessors) as typed authority, never as untyped flags.

`Sealed<F>` contains only the exact complete envelope, final envelope digest,
and complete typed local construction result. `Opened<F>` contains only the
authenticated envelope digest and complete family-specific typed content.
State exists solely in the enclosing `Completed`; neither typed result contains
or aliases it. An open result never
contains raw decrypted bytes, a partial core, an unchecked wrapper, a parser
cursor, or plaintext before every required equality, digest, signature,
proof-role, graph, padding, and semantic check succeeds.

Family 17 seal input carries the exact 1..16,384 payload octets in one
exact-size zeroizing sensitive owner, never in `Vec<u8>`, `String`, or a
cloneable DTO. Bootstrap-reply human content uses the same exact-size
zeroizing ownership rule. These owners may be borrowed only inside their
family operation and are consumed into the single result owner on success.

`ValidatedChatTextV1` remains confidential after validation. It owns exactly
the unpadded payload length in a zeroizing allocation and exposes only one
consuming `commit_with_m8_025`-style closure/handoff; there is no slice/string,
borrow, iterator, formatting, logging, or raw-byte getter. Dropping it before,
during, or after the handoff zeroizes its Rust-owned payload. The handoff moves
ownership directly into M8-025's protected readable-message transaction and
cannot be called twice.

The exact private function pairs are:

```text
seal_sealed_invitation / open_sealed_invitation
seal_bootstrap_reply / open_bootstrap_reply
seal_contribution / open_contribution
seal_transcript_confirmation / open_transcript_confirmation
seal_pin_ack / open_pin_ack
seal_initial_heads / open_initial_heads
seal_receive_manifest / open_receive_manifest
seal_receive_possession_response / open_receive_possession_response
seal_receiver_readiness / open_receiver_readiness
seal_readiness / open_readiness
seal_activation_proposal / open_activation_proposal
seal_activation_armed / open_activation_armed
seal_activation_commit / open_activation_commit
seal_activation_commit_ack / open_activation_commit_ack
seal_open_finalization / open_open_finalization
seal_receive_key_possession_challenge / open_receive_key_possession_challenge
seal_established_epoch_message / open_established_epoch_message
```

For unaffected families, the exact SRBE prefix, core layouts, proof order,
`HpkeInfoFrame`, `HpkeAadFrame`, ciphertext digest, signature TBS, final digest,
caps, and tuple matrix remain accepted v5 authority. Established-envelope and
encrypted-content authority is accepted v6. Bundle 6B constructs every field
internally; callers cannot supply or override them piecemeal.

## Seventeen transport families

The table freezes the inner authenticated type, local private roles, state
change, and typed open result. `LC(P0)` means `{S01,R10}` and `LC(P1)` means
`{S10,R01}`. "Peer public" is complete retained typed authority, never a raw
key argument.

| # | Family | Seal authority and state transition | Open authority and complete result |
|---|---|---|---|
| 1 | sealed invitation | Empty attempt state; peer `RS` public/capability authority. Generate `OR`, `BC`, all invitation/prelude IDs and nonces; return `{OR,BC}` and complete `SealedInvitationConstruction`. | Require local `RS`, retain it, and authenticate/decode the exact `V2BootstrapInvitationCore`, header, request binding, reply-key commitment, digests, and binding graph into `OpenedSealedInvitation`. |
| 2 | bootstrap reply | Require/retain `{RS,IA}` and caller-bound `ReplyIntentId` plus reserved logical message/payload/submission identities. Generate local `BC`, authenticated-role-selected `LC(Pi)`, responder prelude/contribution cryptographic IDs/nonces, and randomized invitation-possession signature; return updated state and complete `BootstrapReplyConstruction`. | Require `{OR,BC}`; HPKE-open with `OR`, validate the complete reply payload, commitments, caller-bound reservations, bindings, role map, contribution, possession proof and reply payload; retire `OR`, generate authenticated-role-selected `LC(Pi)`, and return `{BC}+LC(Pi)` plus sensitive `OpenedBootstrapReply`. |
| 3 | `CONTRIBUTION` | Require `BC+LC(Pi)` and both local control signers; seal the complete `ContributionProofBundle`; no role transition. | Require/retain local `BC`; return only fully verified `OpenedContributionProofBundle`. |
| 4 | `TRANSCRIPT_CONFIRMATION` | Require/retain `BC+LC(Pi)` and both local control signers; seal `BootstrapTranscriptConfirmation`. | Require/retain local `BC`; return `OpenedBootstrapTranscriptConfirmation`. |
| 5 | `PIN_ACK` | Require/retain `BC+LC(Pi)` and both local control signers; seal `PinAck`. | Require/retain local `BC`; return `OpenedPinAck`. |
| 6 | `INITIAL_HEADS` | Require local outgoing sender-control. Generate the matching `A01` or `A10`, its nonzero typed ID, provider-valid seed, and nonzero typed operation nonce; construct/sign `SenderAuthHead` and retain all prior roles plus sender-auth. | Require/retain local `BC`; return fully verified `OpenedSenderAuthHead`. |
| 7 | `RECEIVE_MANIFEST` | Require local incoming receiver-control. Generate local incoming `RE`, its nonzero typed ID, provider-valid seed, and nonzero typed operation nonce; construct/sign `ReceiveEpochManifest` and retain all prior roles plus `RE`. | Require/retain local `BC`; return fully verified `OpenedReceiveEpochManifest`. |
| 8 | `RECEIVE_POSSESSION_RESPONSE` | Require/retain local incoming receiver-control and exact authenticated opened challenge; construct/sign `ReceiveKeyPossessionResponse`. | Require/retain local `BC`; return fully verified `OpenedReceiveKeyPossessionResponse`. |
| 9 | `RECEIVER_READINESS` | Require/retain local incoming receiver-control; construct/sign the receiver-role `RelationshipReadiness`. | Require/retain local `BC`; return fully verified `OpenedReceiverReadiness`. |
| 10 | `READINESS` | Require/retain local outgoing sender-control; construct/sign the sender-role `RelationshipReadiness`. | Require/retain local `BC`; return fully verified `OpenedSenderReadiness`. |
| 11 | `ACTIVATION_PROPOSAL` | Require/retain local outgoing sender-control; construct/sign `ActivationProposal`. | Require/retain local `BC`; return fully verified `OpenedActivationProposal`. |
| 12 | `ACTIVATION_ARMED` | Require/retain local incoming receiver-control; construct/sign `ActivationArmed`. | Require/retain local `BC`; return fully verified `OpenedActivationArmed`. |
| 13 | `ACTIVATION_COMMIT` | Require/retain local outgoing sender-control; construct/sign `ActivationCommit`. | Require/retain local `BC`; return fully verified `OpenedActivationCommit`. |
| 14 | `ACTIVATION_COMMIT_ACK` | Require/retain local incoming receiver-control; construct/sign `ActivationCommitAck`. | Require/retain local `BC`; return fully verified `OpenedActivationCommitAck`. |
| 15 | `OPEN_FINALIZATION` | Require/retain `BC` and both members of `LC(Pi)`; construct `RelationshipOpenFinalization` with both local role-correct proofs. | Require local `BC`; only after the complete peer finalization and both proofs validate, consume `BC` and return the canonical state without it together with a fully verified endpoint-specific `OpenedRelationshipOpenFinalization`. M8-025 must persist that terminal successor atomically. |
| 16 | receive-key-possession challenge | Require no local secret beyond a valid endpoint state; use peer `RE` public authority. Generate challenge ID, challenge secret, plaintext nonce, HPKE randomness, and exact cores. Return `SealedReceiveKeyPossessionChallenge { envelope, envelope_digest, ChallengeFollowUpAuthority }`; the authority contains only typed challenge/header/plaintext/ciphertext/encapsulation/envelope digests, direction/epoch/head/manifest/pin bindings, recipient key identity, and expiry. Raw secret/nonce never escapes. | Require/retain local `RE`; after every exact binding and HPKE check, drop raw secret/nonce and return only `OpenedReceiveKeyPossessionChallenge { ChallengeResponseAuthority }`, containing the same minimal typed digests/bindings required to construct and verify the response. |
| 17 | established-epoch message | Require/retain local outgoing `A01` or `A10`, caller-bound logical message/payload/submission identities, and exact payload intent; use peer `RE` public authority. Construct the v6 commitment/core, HPKE-seal, then sign with randomized strict hybrid authorship. | Require/retain local `RE`; verify outer authorship and graph first, HPKE-open, validate the complete v6 encrypted content, and return the exact `OpenedEstablishedEpochMessage` below with one sensitive `ValidatedChatTextV1` owner. |

The bootstrap-control content order above matches the closed 13-row v5
successor. Each uses its fixed content tag, plaintext object type, bucket,
sender/recipient transcript roles, recipient `BC` public key and phase-owned
binding digest. A type cannot be substituted even where two rows share
`RelationshipReadiness` as their inner object; sender and receiver variants
have different typed readiness roles and functions.

Each bootstrap-control seal generates a fresh nonzero control-operation ID and
every schema-required operation nonce. Each signed construction generates the
schema-required nonce/ID internally. Exact caller-bound IDs already fixed by a
durable higher-level intent (request target, reply intent, reserved reply
payload identities, current epoch/head identities) are typed inputs and must
match the predecessor graph; they are never silently replaced.

For family 16, M8-025 atomically persists the exact envelope/outbox and
`ChallengeFollowUpAuthority` before emission. On open it atomically persists
`ChallengeResponseAuthority`, replay binding, and the exact response outbox.
The raw challenge secret and plaintext nonce remain only in the private
zeroizing HPKE plaintext owner; after their typed digests are computed they are
dropped and are never returned, formatted, logged, or stored separately.

The family-17 open result is exactly:

```text
OpenedEstablishedEpochMessage {
  payload: ValidatedChatTextV1,
  logical_message_id: LogicalMessageId,
  client_submission_id: ClientSubmissionId,
  logical_payload_id: LogicalPayloadId,
  payload_commitment_digest: Digest<ChatTextPayloadCommitmentCore>,
  relationship_direction_context_id: RelationshipDirectionContextId,
  direction: Direction,
  receive_epoch_id: ReceiveEpochId,
  receive_epoch_generation: Generation(1),
  receive_manifest_digest: Digest<ReceiveEpochManifest>,
  sender_auth_head_digest: Digest<SenderAuthHead>,
  custody_class: BOUNDED_EPOCH_CUSTODY,
  client_created_at: TimestampMs,
  epoch_not_after: TimestampMs,
  payload_bucket: PayloadBucket,
  ciphertext_length: u32,
  ciphertext_digest: Digest<CiphertextDigestCore>,
  envelope_digest: Digest<EstablishedEpochEnvelope>
}
```

M8-025 commits all those bindings, the consumed payload owner, exact replay
bytes/digest, readable-message record, and any acknowledgement outbox in one
transaction. No field may be dropped and later reconstructed from backend
columns or an unauthenticated DTO.

## Provider, randomness, and call graph

Only the accepted Bundle 5 private provider may execute cryptography. Bundle
6B may add narrow private capabilities for:

- X-Wing key generation from exactly 32 fresh OS bytes;
- hybrid key generation from one atomic 64-byte OS acquisition split as
  Ed25519 seed then ML-DSA-65 seed;
- X-Wing Base-mode seal/open with the exact fixed KEM/KDF/AEAD tuple;
- randomized strict hybrid signing over only the exact 152-byte TBS, with one
  fresh 32-byte ML-DSA randomizer and pure empty-context ML-DSA-65 plus
  Ed25519 over identical bytes; and
- existing strict-AND hybrid verification.

Each generated canonical typed `Id<K>` or `Nonce<K>` uses exactly one
independent successful 32-byte OS acquisition and rejects an all-zero value or
a same-kind collision in the complete assigned graph as `InternalFailure`,
without redraw. `ChallengeSecret` and `ChallengePlaintextNonce` are canonical
`Nonce<...>` values, so this exact rule includes both. Each X-Wing provider seed
uses a separate 32-byte acquisition, each hybrid provider seed uses one atomic
64-byte acquisition, each ML-DSA randomizer uses one 32-byte acquisition, and
each HPKE seal uses one separate atomic 64-byte acquisition wrapped in a
consume-once X-Wing sender adapter.

Provider seeds, ML-DSA randomizers, and HPKE sender randomness accept every
provider-valid fixed-width value, including all-zero. A seed fails only when
its successfully derived public key collides with a same-kind public key in
the complete assigned graph. That generated-key collision returns exactly
`InternalFailure`, with no redraw, no published state/output, and never
`AuthenticatedStateConflict`, `ProviderUnavailable`, or
`RejectedUnauthenticated`. The seed bytes themselves have no zero or collision
rejection. Randomizer and HPKE randomness have no zero or collision test. There
is no internal redraw in any domain. Caller-bound identity reuse is
`AuthenticatedStateConflict`; entropy acquisition failure is
`ProviderUnavailable`. Padding bytes are deterministic zeros and consume no
randomness. No deterministic production RNG, caller-supplied seed/randomizer,
retry resealing, fallback RNG, partial entropy reuse, derived cross-role key,
or provider-private serialization is allowed.

Provider calls occur only after caps, tuple, canonical public inputs, local
state structure, role inventory, IDs/generations, and retained graph authority
are validated. Open performs outer canonical/digest/signature validation before
HPKE where the wire construction permits it, then HPKE exactly once, then
complete plaintext decode and equality validation. Decrypted bytes remain in a
zeroizing private owner until either moved into a fully validated typed result
with the same sensitive ownership restrictions or dropped. No failure retries
a provider call internally.

Every generated key remains inside a zeroizing private wrapper until its seed
is moved directly into the one final exact-size state encoding. Public material
may be published only in the corresponding complete typed construction.
Existing Bundle 6A collision closure is rerun against the complete updated
state and the complete known peer/local public graph before success.

HPKE must not use any allocation-returning `seal`, `open`, `single_shot_seal`,
`single_shot_open`, or convenience path returning `Vec`. Before the first
plaintext byte is copied, seal/open allocates the exact final working length as
`Zeroizing<Box<[u8]>>`. Seal uses only `setup_sender_with_rng` with the exact
consume-once 64-byte adapter followed by `seal_inout_detached`; open uses only
`setup_receiver` followed by `open_inout_detached`. The detached tag is copied
to/from its fixed field only inside the private operation. A failed or
provider-undefined in-place buffer stays inside the zeroizing owner and is
never inspected or published. Ciphertext becomes public only after complete
seal success. Open parses the decrypted body as checked offsets and borrowed
slices within that same exact-size zeroizing owner; it never copies
unvalidated plaintext to a second allocation.

For family 17, both seal and open compute the exact typed
`Digest<ChatTextPayloadCommitmentCore>` incrementally with SHA-384. They feed,
in canonical byte order, the exact 28-byte `ObjectDigestFrame` prefix with its
checked body/core lengths, then the 46 fixed core octets
(`ConstructionTuple::APPROVED`, `CHAT_TEXT_V1`, typed logical-payload ID, and
`u32be` payload length), then the borrowed exact payload slice. They never
materialize a `ChatTextPayloadCommitmentCore`, its encoded core, or its
`ObjectDigestFrame` in a `Vec`-backed object. Established open retains all
`EncryptedContentCore` fields as checked scalar values or borrowed offsets/
slices in the HPKE zeroizing owner until complete C17 authentication and typed
validation. Only at the final publication boundary does the operation allocate
the exact-size `ValidatedChatTextV1` result owner, copy the authenticated
unpadded range into it exactly once, and zeroize/drop the larger HPKE owner as
part of the same private construction; no growable or intermediate buffer
exists.

Bootstrap-reply seal/open applies the equivalent rule to its embedded human
content: the exact-size zeroizing input or HPKE plaintext owner supplies
checked borrowed offsets/slices, the chat-commitment typed digest and enclosing
payload digest are streamed in canonical order, and no second human-content,
chat-core, full canonical-payload, or digest-frame allocation is created before
complete authentication and result ownership. Live Bundle 6B paths therefore
must not call allocation-bearing
`ChatTextPayloadCommitmentCore::{new, parse_exact, encode}`,
`ChatTextPayloadCommitmentObjectDigestFrame::{new, parse_exact, encode}`, or
`digest_chat_text_payload_commitment`; nor may they use `Vec`, `to_vec`,
payload `clone`, or an equivalent growable/copying path for established or
bootstrap-reply human content before complete authentication where applicable
and final result ownership. The sole permitted post-authentication copy is the
single exact-range copy directly into the final exact-size sensitive result
owner.

Every key-generation call returns one non-clonable zeroizing
`GeneratedKeyOwner` retaining the exact 32-byte X-Wing seed or exact 64-byte
Ed25519-plus-ML-DSA seed, transient provider private key, and complete public
key. After ID/public collision and graph checks, the exact original seed is
moved directly into the final state entry; no seed is reconstructed, copied to
a second serialization, or recovered from provider state. The transient
provider private key is dropped before `Completed` publication.

Stored-key operations use narrow consuming/closure entrypoints only:
`with_xwing_private_for(role, expected_public, operation)` and
`with_hybrid_signer_for(role, expected_public, operation)`. Each reconstructs
one provider private key from the stored seed, verifies complete public-key
equality, performs exactly one family-selected operation, and drops the
provider key before returning. There is no raw seed/private-key getter,
provider object return, generic closure selected by an untyped caller, or
second seed/provider serialization.

## Diagnostic and observation boundary

No input, state, key, seed, plaintext, payload, parsed field, offset, branch,
provider cause, panic payload, or attacker-derived value may reach logs,
tracing, metrics labels, stderr/stdout, formatting, backtraces, error strings,
or the operation boundary. Panic hooks are contained for this call path and
panic payload/backtrace text is discarded. If diagnostics exist at all, they
are fixed non-sensitive operation-class/result counters with no IDs, lengths
beyond public caps, hashes, or correlation values. Injected panic/unwind tests
must capture every configured sink and prove it empty of sentinels and branch
detail.

## `EncryptedContentCore` exact contract

`EncryptedContentCore` is the HPKE plaintext for family 17. It is an exact
schema-specific core body, not an independently framed SRBE object:

```text
offset  width               field
0       2                   content_schema = CHAT_TEXT_V1 / 0x8000
2       32                  nonzero logical_payload_id
34      48                  payload_digest = typed digest of the complete
                            ChatTextPayloadCommitmentCore
82      4                   payload_length:u32be, 1..16384
86      2                   payload_bucket:u16be
88      4                   padded_payload_length:u32be = bucket octets
92      selected bucket     padded_payload
```

The body length is exactly `92 + bucket_octets`: 348, 1,116, 4,188, 8,284,
or 16,476 bytes. It never exceeds the assigned 16,480-byte cap. The complete
HPKE plaintext length is this exact body length; AEAD ciphertext length is
plaintext length plus the fixed 16-byte tag and must equal both encoded
ciphertext-length fields.

Seal accepts the exact-size zeroizing `ChatTextV1` payload owner described
above, holding 1..16,384 exact octets, and chooses the unique smallest assigned
bucket covering that exact length: 256, 1,024, 4,096, 8,192, or 16,384. The
caller supplies no bucket. The payload must already be valid UTF-8. The core
does not insert/remove a BOM, normalize Unicode, rewrite line endings, split
text, trim, or otherwise transform bytes. It borrows the exact payload into
the family operation, copies it once into the exact-size HPKE working owner,
fills every remaining selected-bucket octet with zero, and computes
`payload_digest` by the incremental canonical
`ObjectDigestFrame` procedure above, whose core portion is:

```text
construction_tuple || CHAT_TEXT_V1 || logical_payload_id ||
payload_length || exact_unpadded_payload_bytes
```

Open must, before any content publication:

1. require the exact allowed body length and no trailing bytes;
2. require `CHAT_TEXT_V1`, a nonzero correctly typed payload ID, an assigned
   bucket, exact `u32` bucket length, and `1 <= payload_length <= bucket`;
3. require every byte after `payload_length` to the bucket end to be zero;
4. require the first `payload_length` bytes to be exact valid UTF-8 without
   normalization or replacement;
5. stream the canonical typed `ChatTextPayloadCommitmentCore` digest from the
   checked fixed fields and borrowed payload range, without reconstructing its
   allocation-bearing type or frame, and compare it to `payload_digest` in
   constant-time where appropriate;
6. recompute the unique smallest bucket from exact `payload_length` and require
   `outer_header_bucket == inner_core_bucket == recomputed_smallest_bucket`;
7. require logical message, payload, submission, direction, epoch, manifest,
   sender-head, custody, time-bound, ciphertext-length, and complete retained
graph/replay bindings supplied by the typed operation; and
8. only then construct `ValidatedChatTextV1` with exact unpadded bytes and
   authenticated typed IDs/digests.

Unknown content/schema, invalid UTF-8, nonzero padding, digest mismatch,
bucket mismatch, any assigned but nonminimal bucket, empty/over-limit text,
malformed length, or trailing bytes exposes no content. Candidate
classification follows C17 only: before its exact sender-auth plus HPKE chain
completes the defect is `RejectedUnauthenticated`; afterward it is conflict-
eligible only when the contradiction is in a fact that chain covers or in
independently trusted local protected state. Discovery after authentication
never upgrades unbound bytes. Reuse of an authenticated logical message/
payload/submission identity with different complete covered bytes is
`AuthenticatedStateConflict`; M8-025 supplies that replay authority and owns
the freeze.

The affected established bytes and all family-17 comparisons use accepted v6,
never immutable v5's superseded established vectors. V5 remains authority for
the other 16 byte-identical transport families and unaffected shared objects.

## Per-family authentication and conflict classification

“Permanent unauthenticated” means discovery order cannot upgrade the defect to
conflict. Prefix/frame/body length, cap, truncation, extension, trailing bytes,
wrong self/final digest, invalid provider public input/encapsulation/tag/open,
and bytes outside the applicable signed/proved preimage remain
`RejectedUnauthenticated`. A self-digest authenticates nothing by itself.
“Conflict eligible” applies only after the exact chain in that row succeeds and
only to facts cryptographically covered by that chain or independently trusted
local protected state.

| Row | Family | Pre-auth structural checks | Exact authorship/authentication chain and covered facts | Conflict-eligible facts; permanent unauthenticated defects |
|---|---|---|---|---|
| C1 | sealed invitation | Exact v5 envelope/header/cap/self-digests, request target/capability tuple, validated recipient public input | Successful Base-mode open to local `RS` covers ciphertext integrity and header AAD only; it does not authenticate an initiator identity | No candidate-derived peer conflict yet; all candidate defects remain unauthenticated. Local protected-state faults may conflict. |
| C2 | bootstrap reply | Exact v5 envelope/header/caps/self-digests and one-time-key binding | Base-mode open to `OR`, then strict invitation-possession proof under capability `IA`, complete request/reply bindings, role map, commitments and contribution | Only proof-covered attempt/binding/role/reservation contradictions; outer final-digest, framing, HPKE, or pre-proof faults remain unauthenticated. |
| C3 | `CONTRIBUTION` | Exact carrier/header/cap/self-digests/content tag and recipient-BC binding | Base-mode open to `BC`, then both role-correct strict contribution-control proofs over the complete inner content/bindings | Only proof-covered contribution/role/attempt contradictions; carrier/final-digest/HPKE faults remain unauthenticated. |
| C4 | `TRANSCRIPT_CONFIRMATION` | Same closed carrier checks for its fixed tag/type/bucket | Base-mode open, then both role-correct strict confirmation proofs over transcript and predecessors | Only proof-covered transcript/predecessor contradiction; unbound wrapper/final digest remains unauthenticated. |
| C5 | `PIN_ACK` | Same closed carrier checks for its fixed tag/type/bucket | Base-mode open, then both role-correct strict pin-ack proofs | Only proof-covered pin/transcript contradiction; carrier or self-digest faults remain unauthenticated. |
| C6 | `INITIAL_HEADS` | Same closed carrier checks, fixed `SenderAuthHead` type | Base-mode open, then strict outgoing sender-control proof over exact head/key generation and predecessors | Only proof-covered head/key/predecessor contradiction; carrier/final-digest/HPKE faults remain unauthenticated. |
| C7 | `RECEIVE_MANIFEST` | Same closed carrier checks, fixed `ReceiveEpochManifest` type | Base-mode open, then strict incoming receiver-control proof over manifest/receive key and predecessors | Only proof-covered manifest/key/predecessor contradiction; carrier/final-digest/HPKE faults remain unauthenticated. |
| C8 | `RECEIVE_POSSESSION_RESPONSE` | Same closed carrier checks and response type | Base-mode open, then strict incoming receiver-control proof over challenge/plaintext/encapsulation/head/manifest digests | Only proof-covered response/replay contradiction; carrier/final-digest/HPKE faults remain unauthenticated. |
| C9 | `RECEIVER_READINESS` | Same closed carrier checks plus receiver readiness role | Base-mode open, then strict incoming receiver-control readiness proof | Only proof-covered receiver-readiness/predecessor contradiction; wrong variant, wrapper, final digest or HPKE remains unauthenticated. |
| C10 | `READINESS` | Same closed carrier checks plus sender readiness role | Base-mode open, then strict outgoing sender-control readiness proof | Only proof-covered sender-readiness/predecessor contradiction; wrong variant, wrapper, final digest or HPKE remains unauthenticated. |
| C11 | `ACTIVATION_PROPOSAL` | Same closed carrier checks and proposal type | Base-mode open, then strict outgoing sender-control proposal proof over both lanes and predecessors | Only proof-covered activation/predecessor contradiction; wrapper/final-digest/HPKE faults remain unauthenticated. |
| C12 | `ACTIVATION_ARMED` | Same closed carrier checks and armed type | Base-mode open, then strict incoming receiver-control armed proof | Only proof-covered armed/predecessor contradiction; wrapper/final-digest/HPKE faults remain unauthenticated. |
| C13 | `ACTIVATION_COMMIT` | Same closed carrier checks and commit type | Base-mode open, then strict outgoing sender-control commit proof | Only proof-covered commit/predecessor contradiction; wrapper/final-digest/HPKE faults remain unauthenticated. |
| C14 | `ACTIVATION_COMMIT_ACK` | Same closed carrier checks and ack type | Base-mode open, then strict incoming receiver-control ack proof | Only proof-covered ack/predecessor contradiction; wrapper/final-digest/HPKE faults remain unauthenticated. |
| C15 | `OPEN_FINALIZATION` | Same closed carrier checks and endpoint finalization type | Base-mode open, then both endpoint-local role-correct strict finalization proofs over both lanes and every required predecessor | Only proof-covered finalization/predecessor contradiction; carrier/inner self-digest/final-digest/HPKE faults remain unauthenticated. |
| C16 | receive-key-possession challenge | Exact v5 envelope/header/cap/self-digests, direction/manifest/key binding | Successful Base-mode open to local `RE` covers ciphertext integrity and AAD only; there is no sender-auth proof in this family | No candidate-derived fault is conflict eligible. Every family-16 candidate fault, including valid Base-mode plaintext with bad bindings, remains unauthenticated; later signed response supplies possession authority. |
| C17 | established-epoch message | Exact v6 wrapper/header/caps/ciphertext digest, strict sender-auth TBS/proof and final self-digest | Strict sender-auth verifies the signed core (header plus ciphertext digest), then Base-mode open to `RE`; together they cover outer fields, ciphertext, and validated inner content | Signed/HPKE-covered identity reuse, nonminimal/equality/payload or retained-graph contradiction may conflict. The signature-external final envelope digest, prefix/body length/trailing wrapper bytes, proof bytes failing verification, and any bytes outside the TBS remain permanently unauthenticated even if a valid signature was observed first. |

Required classification negatives include valid established signature plus
mutated signature-external final digest/wrapper bytes, and every family-16
Base-mode-only malformed/binding case. Neither may produce freeze. Later
discovery never upgrades unbound bytes.

## Bundle 4 two-state conformance discharge

Bundle 4 retains 32 obligations: one sealed invitation, one bootstrap reply,
26 bootstrap-control carriers, two receive-possession challenges, and two
established envelopes. An open-only discharge is impossible because phase-
correct endpoint secrets do not all exist at the beginning. Qualification must
chronologically replay the same complete family-specific production wrappers.

The private `#[cfg(test)]` driver starts from retained-fixture role mapping P0
= initiator and P1 = responder, with `P0=∅` and `P1={RS,IA}`. Qualification-
only deterministic entropy supplies the exact retained seeds/IDs/nonces/
randomizers. For each row it invokes the production seal wrapper, compares the
complete sealed bytes byte-for-byte with the retained candidate, and only then
invokes the peer's production open wrapper. No production function accepts
deterministic entropy, a Bundle 4 terminal, or two states.

Path shorthands are exact:

- `B4S` = `native/v2_dev_application_suite/conformance/bundle4_sealed_invitation/envelope.bin`;
- `B4R` = `native/v2_dev_application_suite/conformance/bundle4_bootstrap_reply/envelope.bin`;
- `B4C/<lane>_<slot>` = `native/v2_dev_application_suite/conformance/bundle4_bootstrap_control/<lane>_<slot>/envelope.bin`;
- `B4Q/<lane>` = `native/v2_dev_application_suite/conformance/bundle4_structural/receive_key_possession/<lane>/envelope.bin`; and
- `V6E/<lane>` = `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v6/artifacts/vectors/auth/EstablishedEpochEnvelope/<lane>/authenticated_object.bin`.

`C` below is `{RS,IA}`. `L0={S01,R10}` and `L1={S10,R01}`. `+A01`,
`+A10`, `+RE10`, and `+RE01` name only the endpoint-local role and its
authenticated direction binding. Every row not showing a transition preserves
both exact canonical states.

| Row | Slot / logical phase | Sender -> recipient | Recipient secret | Endpoint inventory transition | Retained source |
|---|---|---|---|---|---|
| Q01 | sealed invitation | P0 -> P1 | P1 `RS` | P0 `∅ -> {OR,BC}`; P1 `C -> C` | `B4S` |
| Q02 | bootstrap reply | P1 -> P0 | P0 `OR` | P1 `C -> C+{BC}+L1`; P0 `{OR,BC} -> {BC}+L0` | `B4R` |
| Q03 | contribution | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_contribution` |
| Q04 | contribution | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_contribution` |
| Q05 | transcript confirmation | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_transcript_confirmation` |
| Q06 | transcript confirmation | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_transcript_confirmation` |
| Q07 | pin ack | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_pin_ack` |
| Q08 | pin ack | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_pin_ack` |
| Q09 | initial sender head | P0 -> P1 | P1 `BC` | P0 `+A01` | `B4C/p0_to_p1_initial_heads` |
| Q10 | initial sender head | P1 -> P0 | P0 `BC` | P1 `+A10` | `B4C/p1_to_p0_initial_heads` |
| Q11 | receive manifest | P0 -> P1 | P1 `BC` | P0 `+RE10` | `B4C/p0_to_p1_receive_manifest` |
| Q12 | receive manifest | P1 -> P0 | P0 `BC` | P1 `+RE01` | `B4C/p1_to_p0_receive_manifest` |
| Q13 | receive-possession challenge P0-to-P1 | P0 -> P1 | P1 `RE01` | unchanged | `B4Q/p0_to_p1` |
| Q14 | receive-possession challenge P1-to-P0 | P1 -> P0 | P0 `RE10` | unchanged | `B4Q/p1_to_p0` |
| Q15 | receive-possession response for P1-to-P0 | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_receive_possession_response` |
| Q16 | receive-possession response for P0-to-P1 | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_receive_possession_response` |
| Q17 | receiver readiness for P1-to-P0 | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_receiver_readiness` |
| Q18 | receiver readiness for P0-to-P1 | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_receiver_readiness` |
| Q19 | sender readiness P0-to-P1 | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_readiness` |
| Q20 | sender readiness P1-to-P0 | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_readiness` |
| Q21 | activation proposal P0-to-P1 | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_activation_proposal` |
| Q22 | activation armed P0-to-P1 | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_activation_armed` |
| Q23 | activation commit P0-to-P1 | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_activation_commit` |
| Q24 | activation ack P0-to-P1 | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_activation_commit_ack` |
| Q25 | activation proposal P1-to-P0 | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_activation_proposal` |
| Q26 | activation armed P1-to-P0 | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_activation_armed` |
| Q27 | activation commit P1-to-P0 | P1 -> P0 | P0 `BC` | unchanged | `B4C/p1_to_p0_activation_commit` |
| Q28 | activation ack P1-to-P0 | P0 -> P1 | P1 `BC` | unchanged | `B4C/p0_to_p1_activation_commit_ack` |
| Q29 | open finalization (seal/compare; open deferred) | P0 -> P1 | P1 `BC` | unchanged; retain both exact sealed results | `B4C/p0_to_p1_open_finalization` |
| Q30 | open finalization (seal/compare, then open both) | P1 -> P0 | P0 `BC` | after both seals compare: P0 and P1 each open peer result and atomically remove only local `BC` | `B4C/p1_to_p0_open_finalization` |
| Q31 | established message P0-to-P1 | P0 -> P1 | P1 `RE01` | established inventories remain without `BC` | `V6E/p0_to_p1` |
| Q32 | established message P1-to-P0 | P1 -> P0 | P0 `RE10` | established inventories remain without `BC` | `V6E/p1_to_p0` |

Q29/Q30 ensure both finalization seals exist and compare before either peer
open retires `BC`; their two opens then use the same production wrappers in a
fixed qualification order while publishing no intermediate aggregate result.

The driver evolves two disjoint state streams and publishes one in-memory
`Bundle4ConformanceDischarge` only after all 32 byte comparisons and peer opens
succeed. It compares opened content to the retained complete typed source and
proves neither stream ever gains the peer's private role. Deterministic fixture
constructors, entropy adapters, source projections, and aggregate consumers are
qualification-only. The result means only that paired fixtures match two
independent endpoint executions. It does not merge or serialize states, claim
cross-device atomicity, model persistence/transport, authorize co-custody, or
claim simultaneous real-device commit. Production contains no two-state call
or Bundle 4 terminal consumer.

## Required tests, provenance, and independent review

Before implementation acceptance, focused tests must prove at least:

- all lifecycle inputs, every exact empty-state meaning under separately typed
  authority, exact retained/removed roles, capability/full endpoint
  inventories, half-pair and opposite-role rejection, and subset-alone phase
  non-inference;
- abandon success before the irreversible cutoff and rejection after local
  finalization commit/emission or any earlier peer-open-enabling boundary;
- P0 and P1 role maps under both initiator/responder orderings, proving phase
  role never selects directional secrets;
- one positive seal/open round trip for every one of the 17 families in each
  applicable direction/role, including both readiness variants;
- exact accepted-v5 byte equality for unaffected families and exact
  accepted-v6 equality for established envelope/content, including info, AAD,
  digests, proof order, opened content, and the 28-file established delta;
- every wrong family/type/purpose/scope/direction/role/key/generation/binding,
  cross-family substitution, truncation, extension, cap and collision case;
- every C1..C17 classification row, including valid established signature plus
  mutated signature-external final digest/wrapper, family-16 Base-mode-only
  faults, and discovery-order permutations proving unbound bytes never become
  conflict/freeze oracles;
- malformed/colliding protected state and authenticated binding mismatch as
  conflict; deterministic provider derivation/invariant/panic as internal;
  genuine local entropy/keygen/sign/seal unavailability as provider
  unavailable; and attacker public-key/encapsulation/signature/tag/open faults
  as unauthenticated, never provider/internal/conflict;
- injected failure at every entropy, key-generation, HPKE setup/in-place,
  derivation, verification, and randomized-sign call, proving exact
  classification, no partial publication, no internal retry, and unchanged
  durable state;
- result-shape compile-time/runtime proof that `Completed` is the single state
  owner and no `Sealed`/`Opened` value contains or aliases state;
- disposition persistence/duplicate behavior for all five results, proving
  only an exact duplicate backed by a persisted `Completed` terminal record
  returns the stored success without open; repeated failures follow their
  assigned disposition, with no universal stored failure result, legal bounded
  outer retry only where assigned, and no peer inference from provider/
  internal failures;
- a unique plaintext sentinel under every parse, signature, HPKE, digest,
  padding, UTF-8, graph, and injected-unwind failure, proving no raw or partial
  plaintext/result escape; capture logs/traces/stderr/stdout/panic hooks and
  backtrace sinks on injected panic/unwind and prove no sentinel/branch detail;
- established and bootstrap-reply human-content sentinel tests prove seal
  input is exact-size zeroizing, opened fields remain borrowed offsets/slices
  in the single HPKE owner, incremental canonical digesting matches every
  retained typed digest, and no pre-success `Vec`, `to_vec`, clone, encoded
  core/frame, second plaintext allocation, or full canonical buffer exists;
- sensitive success lifetime: drop-before-handoff, successful consuming M8-025
  handoff, handoff failure/unwind, double-handoff rejection, and zeroization of
  chat/reply/control/challenge plaintext owners;
- every `EncryptedContentCore` exact size and smallest-bucket boundary,
  nonminimal-but-assigned outer/inner/both buckets, mismatched buckets, invalid
  UTF-8, nonzero padding, wrong digest, length overflow, and trailing data;
- successful reply open retires `OR` atomically; failed open retains no
  published state and creates no control key;
- successful peer `OPEN_FINALIZATION` open retires `BC` only in the same
  `Completed` result as the verified terminal successor; every failure
  publishes neither the successor nor a state without `BC`, and established
  operations reject reintroduced `BC`;
- family-16 seal/open returns only exact digest/binding follow-up authority;
  raw secret/nonce absence from result, persistence, formatting and every sink;
  M8-025 envelope/outbox/authority atomicity;
- exact Q01..Q32 chronological replay using phase-correct P0/P1 inventories,
  same production wrappers, one pre-open byte comparison per seal, deterministic
  entropy confined to qualification, delayed dual-finalization open, swapped/
  merged-state negatives, all-or-nothing publication, and no cross-device
  atomicity assertion;
- unchanged Bundle 6A all-subset/collision/zeroization tests;
- absence of secret-bearing `Clone`, `Copy`, `Debug`, formatting, equality,
  hashing, serde, deref/borrow/as-ref, raw getters, growable secret owners, or
  provider-private serialization;
- argument-sensitive provider call-graph and randomness-domain census: exact
  one 32-byte draw per canonical typed ID/nonce (including challenge secret and
  plaintext nonce), X-Wing seed, or ML-DSA randomizer; one atomic 64-byte draw
  per hybrid seed and per HPKE seal; and no redraw. Typed IDs/nonces reject
  zero/same-kind collision; provider-valid seeds/randomizers/HPKE randomness
  accept all-zero; only a seed's derived-public same-kind graph collision
  fails; entropy acquisition failure is provider unavailable;
- injected X-Wing and hybrid generated-key public collisions each return exact
  `InternalFailure` after one entropy acquisition and one provider derivation,
  with no internal retry/redraw, no published state/output, and no M8-025
  freeze implication; neither case may map to conflict, provider unavailable,
  or unauthenticated rejection;
- generated-key owner proves the original 32/64-byte seed moves once into state,
  transient provider key drops before publication, stored-seed closures perform
  one operation with full public equality, and no raw/second serialization;
- prohibited HPKE API mutations catch allocation-returning seal/open,
  `single_shot_*`, wrong setup calls, non-zeroizing/plaintext-copy buffers,
  publication after failed in-place calls, and parse outside the same owner;
- source/provenance and compile-fail sentinels reject live Bundle 6B references
  to the allocation-bearing chat core/object-frame constructors, parsers,
  encoders, or digest helper, and reject `Vec`, `to_vec`, `clone`, or an
  equivalent payload-copy path before complete authentication/result ownership;
- caller/native identity mutation tests prove durable reply/reserved/ordinary
  IDs are never regenerated while uncommitted native values are fresh;
- recursive source/provenance inventory and mutation tests that fail for a
  generic dispatcher, raw encrypt/decrypt/sign API, production Bundle 4
  consumer, two-state production call, plaintext-before-validation path,
  diagnostic failure, sensitive trait/getter, second state owner, deterministic
  production fixture constructor, or prohibited public/export path; and
- unchanged FFI source and empty export census, plus no app, loader, staging,
  package, ordinary-runtime, release, delivery, backend, or upstream change.

Review requires separate endpoint-state/lifetime, cryptographic/call-graph,
Bundle 4 consumption, and adversarial plaintext/result-classification passes.
Every finding must be accepted and repaired or explicitly rejected with
evidence; no High, Medium, or Low finding may remain pending.

## Rejected alternatives

- one aggregate production state containing both endpoints' secrets;
- a production two-state call or production consumption of the Bundle 4
  terminal;
- treating the Bundle 4 all-or-nothing validator as cross-device atomicity;
- inferring P0/P1 from initiator/responder or inferring phase from a structural
  role subset;
- generic seal/open dispatch, caller-selected HPKE info/AAD, raw provider APIs,
  or per-key state APIs;
- opening into raw bytes and asking Dart/M8-025 to authenticate, parse, pad-
  check, or validate later;
- publishing a plaintext, state, signature component, key, or envelope before
  the complete operation succeeds;
- detailed crypto/parser/state-conflict diagnostics or using an unauthenticated
  candidate as a conflict oracle;
- resealing/re-signing on retry, native hidden retry caches, or claiming
  in-memory publication is durable;
- implicit same-role replacement, capability regeneration, state merge,
  expanded/private provider-key serialization, or a new wrapping-key layer;
- random padding, deterministic production randomness, caller-supplied seeds,
  internal entropy redraw, derived/reused cross-role keys, or caller-selected/
  nonminimal established payload buckets;
- allocation-returning HPKE convenience APIs, raw/duplicated seed flow, a
  second sensitive result/state owner, raw challenge-secret persistence, or
  diagnostic/logging oracles; and
- changing wire bytes, tags, algorithms, providers, ordinary-runtime selection,
  ABI/app surfaces, packaging, or delivery in this bundle.

## Explicit implementation slices after acceptance

Implementation remains locked until independent review accepts this file. Then
the bounded order is:

1. add the private `EncryptedContentCore`/validated-chat codec and focused
   no-plaintext-before-validation tests, with no provider or state mutation;
2. add private state inventory/selection helpers and the three lifecycle
   operations, preserving Bundle 6A bytes and zeroization;
3. add provider-backed sealed-invitation and bootstrap-reply operations,
   including role-map-selected control generation and one-time reply retirement;
4. add the 13 distinct bootstrap-control operations in the closed family list
   above;
5. add receive-possession challenge and established-message operations;
6. add the qualification-only chronological Q01..Q32 two-state Bundle 4/v6
   replay and full recursive provenance/mutation gates; and
7. run locked/offline formatting, check, all-target tests, warnings-denied
   Clippy, release builds, unchanged-FFI/export/prohibited-path gates, followed
   by the separately scheduled macOS/Android/Windows Bundle 6 cadence.

Each slice receives fresh bounded review before the next consumes it. No slice
may add FFI/ABI, Dart/app, loader, staging, packaging, ordinary-runtime,
release, delivery, backend, or upstream behavior. Any implementation evidence
that requires a new wire value, endpoint co-custody, product-visible retry
change, diagnostic disclosure, or different security consequence stops for a
new plain-language owner decision; ordinary internal type/module/test details
do not create an owner gate.
