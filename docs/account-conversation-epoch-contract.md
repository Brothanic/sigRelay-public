# Account/Relationship Epoch Encryption Contract

> **Current v2 design.** [Spec §20](../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments)
> supersedes the ordinary-message authorship, sender-auth key and per-message
> signature rules below. Ordinary v2 chat uses authenticated encryption and
> carries no transferable sender signature. Relay records can still link a
> stored message to the sending account.

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

Status: normative architecture draft for M8-019; accepted direction, not yet
approved for implementation

Decision owners: the project owner and the development manager

Accepted direction date: 2026-07-11

## Purpose

This contract defines the proposed durable successor to sigRelay's live
per-device established-message fanout. It is the security and product boundary
for protocol design, review, test vectors, and later implementation planning.

The contract deliberately does not claim that epoch delivery, recovery,
retained catch-up, readable history sync, or a multi-device ratchet exists.
Those features remain blocked until their required contracts and review gates
are complete.

Normative terms such as **MUST**, **MUST NOT**, **SHOULD**, and **MAY** describe
requirements for a future implementation. They do not describe current code.

## Accepted Architecture

### Established direct-message receive unit

An established direct relationship uses two independent directional receive
epoch chains:

```text
Alice -> Bob: Bob-controlled receive epoch for that relationship
Bob -> Alice: Alice-controlled receive epoch for that relationship
```

The receive unit is therefore a **directional, per-established-relationship
receive epoch**. A sender encrypts one logical ciphertext to the recipient's
published receive-epoch public key. The sender MUST NOT resolve or receive the
recipient's device targets, an explicit device/share count, or per-device
delivery state. This claim does not hide timing, availability, rotation cadence,
traffic volume, or other permitted metadata from which a peer might
probabilistically infer device activity.

This contract rejects:

- one account-wide message-decryption epoch, because compromise would expose
  every relationship using that account epoch;
- a shared bidirectional symmetric conversation epoch, because it expands
  compromise across both directions and makes authorship ambiguous;
- per-device epochs as the durable receive model, because they recreate the
  sender-visible target-shape problem;
- reuse of this direct-message protocol for groups or first-contact requests.

### Coordinated development cutover

sigRelay has no public or production deployment. The first `v2` slice therefore
creates only fresh relationships after a deterministic development reset and
re-pair. Windows, Android, and backend validation move together. Old `v1`
relationship/session/custody state is deliberately deleted or stranded under
its old namespace; it is never imported, reinterpreted, drained into `v2`, or
used as ordinary transport for a fresh `v2` relationship.

The backend MUST reject stale or unsupported clients before any relationship,
custody, entitlement, or protocol-state mutation. Every side-effecting
procedure binds one server-enforced `protocol_schema_epoch`; the backend accepts
only the current exact epoch for the coordinated cutover. Publishing the new
epoch atomically disables the old mutation procedure namespace rather than
trusting a client-supplied version field. Old read-only cleanup surfaces, if
retained, are separately named and cannot create or mutate `v2` state. The first
slice supports one exact reviewed protocol version, suite, and canonical
encoding. Version fields, durable highest-head pins, and fail-closed successor
rules remain mandatory. A reviewed production migration/successor contract and
supported-version skew matrix are hard gates before any public or production
deployment.

### Approved isolated one-device development scaffold

M8-022 defines one release-excluded qualification and implementation scaffold
that is deliberately narrower than the coordinated-cutover/full-`v2` gate
above. It uses backend/project, procedure, storage, replay, build, run, and
`protocol_schema_epoch` namespaces disjoint from live/default `v1`. Its reset
fences and clears or strands only the exact isolated run, then starts with a
fresh non-reused run id and schema epoch. It MUST NOT disable, import, mutate,
share state with, fall back to, dual-send through, or reinterpret live `v1`.

The scaffold admits exactly two configured pre-existing development accounts,
one current enabled device per account, one active bootstrap attempt, and at
most one successfully opened relationship. Existing current-grant identity,
census/capability revision, and eligibility evidence are backend-private outer
authorization and final-open CAS state only. They MUST NOT enter peer-visible
or decrypted readiness bytes or reusable commitments. Eligibility is rechecked
at every mutation and final-open CAS; drift closes before open and freezes the
whole relationship after open.

The peer-visible `ZERO_SIBLING_SCAFFOLD` readiness variant binds only the fixed
scaffold profile, construction tuple, transcript, initial heads, receive-key
possession evidence, and `PinAck` values. It contains no fake, zero, empty, or
otherwise implied provisioning identity, attempt, batch, package, device,
grant, account, route, alias, or capability-census fact.

The request boundary uses a new isolated canonical typed `v2` request target
and capability representation. Legacy string-shaped request fields are not
promoted into `v2` by implication. Request-envelope and bootstrap protocol
family, version, operation, and replay namespaces remain distinct.
`bootstrap_instance_id` is a fresh nonzero typed 32-octet identifier; any
SHA-384 aggregate is separately named `bootstrap_instance_digest` and remains
the full 48 octets.

The bootstrap attempt uses two fresh independently generated directional
bootstrap-control receive HPKE keys. Before transcript roles exist, the sealed
invitation commits the `INITIATOR` receive public key plus its distinct typed
key id and generation, and the bootstrap reply commits the `RESPONDER`
receive public key plus its distinct typed key id and generation.
`INITIATOR`/`RESPONDER` are phase roles in a namespace disjoint from transcript
roles. Only after both completed authenticated preludes are canonically ordered
does each endpoint map its phase role and key commitment to dynamic `P0` or
`P1`; no phase-role value is accepted in a transcript-role field or vice
versa. Every later
bootstrap-control object uses a fresh encapsulation to the exact recipient key
under a distinct bootstrap-control purpose, parser, state machine, replay
namespace, and transcript-bound key identity. These keys MUST NOT be reused as
request-seal, one-time reply, relationship receive-epoch, sender-auth, or
relationship-control keys. They are retained only for exact retry and terminal
attempt recovery, then destroyed after successful open or terminal retention.

Each schema owns its exact fixed proof-slot set. When a schema has multiple
participant/role slots, they are ordered by `P0`, then `P1`, then its closed
role order. Contribution, confirmation, `PinAck`, and finalization remain
endpoint-specific and contain exactly their two required local role proofs;
no proof belonging to the other endpoint is implied.

The only ordinary content schema in this scaffold is `ChatTextV1`: valid UTF-8
with no Unicode normalization or line-ending rewrite, and 1 through 16,384
exact payload octets. The encrypted core carries the exact payload length and
pads only the payload slot to the smallest fitting 256-, 1,024-, 4,096-,
8,192-, or 16,384-octet bucket. Fixed core, AEAD, and wrapper overhead are
outside that bucket. The complete canonical `EstablishedEpochEnvelope` is at
most 32 KiB.

The final product MUST NOT turn this inline-schema limit into a user-facing
dead end requiring manual file creation. Human-authored text above the inline
limit remains text-message intent. A future separately reviewed long-text
schema may chunk or stream bounded encrypted parts behind one logical message,
but the composer, conversation, copy/search/reply behavior, and recipient view
must preserve ordinary text semantics rather than exposing an implementation
file conversion. That future schema must define exact manifest/chunk identity,
ordering, completeness, retry, partial-custody, resource, padding, and cleanup
rules. M8-022 records this product requirement but does not implement or claim
long-text transport.

Each direction has one initial static receive epoch and sender-auth head. They
co-terminate at the earliest of 24 hours, 1,024 uniquely admitted logical
messages, or 4 MiB cumulative exact authenticated ciphertext. The byte count
is the atomic sum of exact `ciphertext_length` values; exact retries increment
neither counter. The scaffold has no successor, overlap, grace acceptance,
late-old processing, or automatic healing. Expiry, exhaustion, authenticated
contradiction, clock rollback, or ambiguous durable state freezes the whole
relationship and requires isolated reset and re-pair.

Invitation capability lifetime is seven days. Each request/reply deadline is
`min(attempt_start + 24 hours, capability_expires_at)`; post-reply
bootstrap/open deadline is `min(reply_commit + 15 minutes,
capability_expires_at)`. Permitted clock skew is five minutes. Each phase may
make at most eight automatic exact-byte retries and MUST NOT regenerate bytes
under one operation identity. Invitation replay records remain through
`capability_expires_at + 24 hours + 7 days`.

Ciphertext custody expires at `min(insertion + 7 days, epoch_not_after)` and
acknowledgement never deletes it early. Processed state requires one atomic
local commit of the replay binding, allowlisted content, and exact ack outbox.
Ordinary replay/outbox records remain through
`max(terminal_at, epoch_not_after) + 7 days`; nonterminal state is never removed
before its governing deadline. One page contains at most 64 envelopes or 1 MiB
of canonical bytes.

Unauthenticated malformed or unsupported input creates no durable protocol
state. Per authenticated attempt, at most 32 ahead-of-phase objects and 512
KiB are retained until the attempt deadline. At most eight redacted conflict
records remain for seven days, and they contain no raw keys, signatures,
nonces, full digests, or stable identifiers.

The project owner approved the exact atomic M8-022 registry package on 2026-07-23
against evidence baseline
`0eb1f55d0e9d8da4b9002c35274de94fe4124e00` and reviewed allocation-bundle
SHA-384
`a8dfb8e8fdc0c6d57c931bb86b9b710bb0b40079a2ab5e318b315a5e01b8fed05d4033f33ce8943e8967ebacc2c22da8`.
The indivisible package assigns stable protocol family `RELATIONSHIP_V2`
`0x0001`, stable protocol version `V2_DEV_1` `0x0002`, and the exact 177
development rows enumerated by the bundle, including application suite
`M8-022-MINIMAL-V2-DEV` `0x8000`.

The assignment is immutable but grants only release-excluded development
identity. Every assigned row remains ordinary-runtime `REJECT`. Stable
family/version numbering does not promote the development application suite or
authorize runtime dispatch, persistence, transport, production, provider
registries, provisioning, DeviceSet mutation, recovery, rotation, successor
epochs, or future long-text transport. It does not enable service suite
`0x8001`, allocate SRPA `0x8002` or object `0x0006`, or weaken any nonclaim in
the approved bundle.

## Security Goals

A conforming `v2` design MUST:

- keep plaintext, receive secrets, sender-auth private keys, and unwrapped
  device shares off the backend;
- hide the recipient's target list and any explicit device/share count from
  established senders, without claiming timing or traffic-analysis resistance;
- bind every ciphertext to one unlinkable relationship-direction context,
  epoch, protocol family, and logical message identity without exposing either
  party's internal account or backend route identity;
- authenticate epoch transitions to contacts without exposing membership;
- reject observable rollback, fork, cross-protocol substitution, malformed
  state, and silent downgrade;
- separate device management, recovery, message receive, sender authorship,
  and any downstream privileged controller or automation authority;
- make device addition future-only at the messaging layer;
- give removal an honest prospective cutoff instead of claiming remote wipe;
- record transport replay state durably before reporting a message handled;
- preserve a versioned path to stronger ratchet-style post-compromise recovery.

The design does not attempt to hide relationship traffic, timing, ciphertext
size, backend-visible entitlement activity, or all device activity metadata.
Traffic-analysis resistance is separate work.

## Security Model And Adversary/Property Matrix

The future construction and its tests MUST evaluate each adversary below.
Cryptographic confidentiality and authenticity claims assume the selected
primitives remain secure and that the specific private keys needed for the
claim are not compromised. Availability, globally consistent state, erasure,
and traffic-analysis resistance are never implied by encryption or signatures.

| Adversary | Protected properties | Permitted attacks, residuals, and explicit non-claims |
| --- | --- | --- |
| Honest-but-curious backend | Message plaintext, receive secrets, sender-auth private keys, and unwrapped shares remain confidential. Signed manifests and sender authorship remain verifiable without backend authority. | The backend observes permitted routing, timing, size-bucket, custody, entitlement, and activity metadata. Availability is assumed only while it follows the protocol; traffic-analysis resistance and metadata anonymity are not claimed. |
| Malicious or equivocating backend | It MUST NOT decrypt plaintext or forge uncompromised relationship-control, sender-auth, or manifest signatures. Clients MUST reject observable rollback, replay, malformed substitution, and conflicting state. | It may withhold, delay, reorder, replay, deny service, suppress shares/ciphertext, and present split views, and it retains all metadata visibility allowed to the honest-but-curious backend. Selective custody omission and permanently isolated signed forks are accepted residuals for this independent-project scope. Clients MUST detect and surface observable gaps, rollback, replay, malformed state, and branch conflicts, but guaranteed delivery, complete synchronization, global consistency, and detection of permanently isolated views are not claimed. |
| Compromised trusted device | Keys and plaintext outside that device's legitimate epoch/relationship entitlement, and uncompromised principals' private keys, remain protected. Signed state outside the device's granted authority remains independently verifiable. | The attacker may read all plaintext and use all receive or sender-auth material already available to that device, including valid authorship within each compromised relationship-key scope; it may withhold, replay, or disrupt local reconciliation. Removal cannot erase copied material. Future protection begins only after revocation, fresh replacement material, and per-relationship adoption; compromise healing while the device remains authorized is not claimed. Device/activity metadata visible to that device is not hidden from it. |
| Compromised or stale capable device | Backend-private account authority alone MUST NOT reveal relationship receive plaintext, relationship-control secrets, or sender-auth private keys. A revoked grant MUST NOT authorize a new backend transition. | A device that also holds relationship secrets may validly use them within that relationship's scope, rotate or disrupt its state, and create a racing branch. Observable conflicts freeze. No automatic rollback, merge, global uniqueness, or uninterrupted administration is claimed. |
| Malicious contact or sender | The sender MUST NOT derive recipient receive secrets or decrypt the opposite direction merely by participating in the relationship. Recipient verification binds accepted authorship and exact logical authenticated content to the sender's accepted key scope. | A valid sender may author arbitrary allowed payload bytes, duplicate, delay, withhold, spam, or submit malformed data; content truthfulness is not guaranteed. Sender-controlled timestamps or counters cannot prove pre-cutoff custody. Relationship participation inherently reveals its own traffic, timing, and content metadata to that contact; availability is not guaranteed. |
| Backend colluding with a removed device | On a peer-adopted replacement branch, future incoming ciphertext remains confidential from old receive keys, old sender-auth keys no longer authorize new outgoing authorship, and old relationship-control keys no longer authorize current successors, assuming no remaining authorized device or replacement key is compromised. | The backend may ignore API revocation, serve old custody to the removed device, suppress replacement state, or maintain an isolated stale branch using valid old receive, sender-auth, or control material. Immediate global cryptographic cutoff, detection of permanently isolated branches, retroactive confidentiality, remote wipe, erasure, global rotation completion, and traffic-analysis resistance are not claimed. |

This matrix is a minimum, not an exhaustive threat model. Combined compromises
inherit the union of their permitted capabilities unless a later reviewed
construction proves a narrower result.

## Protocol Separation

The following protocol families MUST use disjoint version identifiers, domain
separation, key types, state stores, and replay namespaces:

- first-contact/request-phase sealed envelopes;
- direct established relationship receive epochs;
- future group membership epochs;
- future encrypted history transfer or backup;
- any future controller, automation, command, or external-action protocol.

An established relationship epoch MUST NOT be accepted in a request-phase,
group, history, controller-authority, account-management, or external-action
context merely because its cryptographic primitive verifies.

## Epoch Manifest

Each directional receive epoch requires a canonical manifest signed by that
direction's unlinkable relationship-control key. Its logical authenticated
content contains at least:

```text
protocol_family
suite_id
relationship_direction_context_id
control_generation
epoch_generation
epoch_id
receive_public_key
predecessor_manifest_digest
activation_boundary
not_after
message_or_byte_limit
rotation_class
sender_auth_policy
```

Requirements:

- `epoch_id` MUST be fresh and randomly generated with at least 128 bits of
  entropy. A generation number is not an identifier.
- `relationship_direction_context_id`, every relationship-control public key,
  and all sender-auth and receive key material MUST be independently generated
  and domain-separated for each relationship direction. Compromise of one
  direction MUST NOT derive or authorize the opposite direction. They MUST NOT
  be derived from, equal to, or reusable as an internal account id,
  contact alias, request target, CRDH, backend relationship id, grant id, device
  id, or account-wide public key.
- The two participants necessarily know that both directions belong to their
  own relationship. The unlinkability claim is narrower: absent permitted
  outside leakage, a peer, backend observer, or compromised relationship key
  MUST NOT use these public values to correlate or authorize another
  relationship. The contract does not claim that the two directions of one
  participant-visible relationship are mutually uncorrelatable.
- A successor MUST commit to exactly one predecessor, except for an explicitly
  accepted relationship rebootstrap generation.
- The peer-visible manifest signature proves only continuity under the pinned
  relationship-direction control key. It MUST NOT contain an account-manager
  proof, device/grant proof, membership commitment reusable across
  relationships, or any account-wide authority material.
- Contacts MUST durably pin the highest accepted manifest head per relationship
  direction.
- Lower generations, sibling successors, mismatched predecessors, invalid
  signatures, non-canonical encodings, and unexplained control-key replacements
  MUST stop epoch-mode sending for the affected relationship.
- A backend-provided `latest` value MUST NOT establish authoritative state by
  itself.
- Peer-visible or decrypted protocol content MUST NOT reveal internal account
  ids, backend relationship/route ids, aliases, request targets, CRDHs,
  device/grant identities, labels, platforms, membership count, share count,
  grant inventory, account-wide manager state, or reusable membership
  commitments.

Canonical binary encoding, exact field widths, suite identifiers, and test
vectors remain required before implementation approval.

## Relationship-Scoped Control and Backend Authorization

There is no global epoch manager, manager generation, contact-visible account
root, or permanent root device. Each established relationship direction has an
independently generated, domain-separated control key and predecessor chain.
Compromise of one such key MUST NOT derive or authorize the opposite direction
or another relationship. Participants can of course correlate the two
directions they use within their own relationship; outside correlation through
aliases, user disclosure, traffic analysis, or other permitted metadata remains
outside this key-separation claim.

The first-slice fresh relationship requires a directly shared authenticated
invitation capability. The versioned contact payload, link, and QR are three
representations of the same canonical object:

```text
AuthenticatedInvitationCapability = {
  capability_family = "sigrelay.direct-invitation",
  capability_version = 1,
  canonical_encoding_id,
  opaque_alias_token,
  seal_target_binding =
    ExactTarget {
      request_seal_target,
      request_seal_target_digest
    },
  invitation_auth_key_id,
  invitation_auth_public_key,
  invitation_auth_generation,
  issued_at,
  expires_at,
  reuse_policy = "reusable_until_expiry_or_retirement",
  capability_nonce
}
```

`request_seal_target_digest` is the domain-separated canonical digest of the
complete exact `RequestSealTarget`, including target token, key id, public key,
algorithm, generation, and expiry. The first slice supports `ExactTarget` only.
Its seal key, algorithm, generation, and expiry are immutable authenticated
capability content. Rotating or replacing any of them requires generating and
sharing a new unrelated `AuthenticatedInvitationCapability`; an old capability
never follows a server-selected current key. Certified target generations or
rotation roots are deferred and require a separate reviewed construction and
vectors before use.

In `ExactTarget`, the included canonical target lets every matching private
branch return/use the same target bytes even when current recipient state is
retired, blocked, missing, or unavailable; the backend privately chooses
visible versus sink custody.

The capability digest is the domain-separated digest of these exact canonical
bytes. The client MUST reject a backend-resolved seal target before send when it
does not match the exact pinned target digest. The responder
MUST prove possession of the matching invitation-auth private key. Backend
route creation, delivery, account credentials, or request custody are transport
facts only and cannot substitute a different initial peer without detection.

The capability authenticates continuity with the party that generated and
shared it; it does not prove a human/legal identity. Optional QR/manual
comparison MAY strengthen that claim out of band. A bare server-discovered
username, public-directory result, or uncommitted legacy alias does not inherit
this protection and requires a separately reviewed TOFU, transparency, or
verification contract before it can establish a first-slice `v2` relationship.
The default shared capability is reusable for independent request attempts
until its authenticated expiry or explicit retirement/regeneration. Every
attempt still uses a fresh invitation nonce and replay id. With an enforcing
backend and compliant recipient, retirement prevents new visible custody and
new possession proofs and makes later submissions sink-only. It does not
cryptographically revoke capability bytes or keys already shared: a sender who
retained the exact target and an adversary who retained the invitation private
key, or a malicious backend colluding with them, can continue constructing an
old-capability exchange. Retirement is therefore a product and enforcing-
backend control, not universal revocation. It does not mutate relationships
already established from that capability. Regeneration creates a new unrelated
capability nonce, invitation key generation, and exact seal-target binding.
Invitation-auth private keys and lifecycle state are locally protected and
backend-private; no public or sender API exposes active, retired, blocked,
missing, or exhausted state.

The owner/backend-private lifecycle record binds capability digest,
invitation-auth key id/generation, seal-target generation, status
`active | retired | expired | revoked`, monotonic lifecycle revision,
predecessor lifecycle digest, issued/expiry/retired times, and retirement
reason class. Generation, retirement, and revocation are signed account-owner
mutations under dedicated typed capabilities and exact counter/idempotency
rules; revocation never rewrites an old capability. The responder-local replay
ledger stores `(capability_digest, invitation_attempt_replay_id,
RequestAttemptBinding, ReplyAttemptBinding, exact_reply_envelope_digest,
outcome)` until capability expiry plus the maximum request retention and retry
window. Exact duplicates recover the stored outcome; different bindings or
bytes under the tuple quarantine. Cleanup cannot occur while a nonterminal
bootstrap attempt still references the entry.

First-contact/request-phase behavior MUST NOT reveal whether the target has
relationship-control state or an established relationship. For a directly
shared capability, a mismatching resolved seal target is an unavoidable local
integrity failure/denial, not evidence of account existence or recipient
policy. For matching real, retired, blocked, missing, disabled, and unavailable
targets, resolve and submit keep the same outer shape, limits, and timing class:
an enforcing backend accepts visible custody or equivalent sink custody
privately, and a compliant retired recipient refuses to issue a new proof.
Against retained capability/private-key material plus a malicious backend,
retirement cannot guarantee sink behavior or cryptographic revocation; that is
an explicit adversary/product residual. Only possession of the exact invitation
private key can produce a cryptographically valid invitation proof. The backend
may still deny, delay, or sink all traffic; this contract prevents a
classification oracle, not denial of service or all timing inference. The
privacy test matrix MUST compare all of these classes, including matching sink
targets, exact-target mismatch, and proof absence, without exposing
which private branch ran.

### Candidate fresh relationship-bootstrap transcript

This subsection is a **non-normative logical transcript for review**. It is not
accepted wire bytes, a final suite assignment, or implementation approval.
Canonical field widths, encoding, algorithms, native vectors, and backend-
private serialization fences remain blockers.

One selected local device on each side may execute the reciprocal-reply
establishment exchange without becoming a permanent manager or proving
account-wide identity. Siblings adopt eligible state later through the private
E2EE provisioning construction below.

Peers observe one logical account-side attempt and one ordered control stream
per side, never one contribution, acknowledgement, or readiness stream per
device. Backend-private serialization MUST NOT leak device identity,
multiplicity, eligible-set count, or losing proposals to the peer.

For direction `Pi_to_Pj`, `Pi` owns an independently generated sender-control
key certifying sender-auth state and `Pj` owns an independently generated
receive-control key certifying receive-epoch state. All four keys use distinct
key types and domain separation. Neither role authorizes the other, and no key
is derived from old protocol state, another key, account-wide material, or a
backend identifier.

Bootstrap control payloads use an encrypted authenticated content type, parser,
state store, and replay namespace disjoint from first-contact requests, ordinary
`v2` messages, stranded `v1` state, groups, history, and controller/command
protocols. They are inert and confer no privileged authority.

#### 1. Invitation/reply handoff, fixed-version prelude, and anti-reflection

The existing sealed-request layer carries a logical `v2` invitation extension:

```text
BootstrapPreludeSeed = {
  bootstrap_protocol_family,
  bootstrap_version,
  suite_id,
  canonical_encoding_id,
  role_nonce,
  bootstrap_nonce
}

ResponderContributionCommitmentSeed = {
  bootstrap_protocol_family,
  bootstrap_version,
  suite_id,
  canonical_encoding_id,
  responder_role_nonce,
  contribution_id,
  contribution_nonce,
  outgoing_sender_control_public_key,
  incoming_relationship_direction_context_id,
  incoming_receive_control_public_key
}
```

`initiator_prelude_commitment` and `responder_prelude_commitment` are domain-
separated canonical digests of the corresponding `BootstrapPreludeSeed`; they
exclude request/reply bindings and therefore are not self-referential.
`responder_contribution_commitment` is the domain-separated canonical digest of
exactly `ResponderContributionCommitmentSeed`. That seed explicitly excludes
`RequestAttemptBinding`, `ReplyAttemptBinding`, `bootstrap_instance_id`, role
assignment, ordered-prelude digests, contribution/core/proof digests, and every
value derived from any of them. The later role-assigned `ContributionCore`
copies the seed values and binds them to the completed attempt.

```text
V2BootstrapInvitation = {
  invitation_nonce,
  invitation_attempt_replay_id,
  authenticated_invitation_capability_digest,
  initiator_prelude_seed,
  initiator_prelude_commitment,
  bootstrap_reply_key_id,
  bootstrap_reply_public_key,
  bootstrap_reply_public_key_commitment
}
```

Before submission, Alice MUST durably persist the complete canonical sealed
invitation envelope, its digest, operation identity, and exact retry record.
Submission and crash recovery reuse those bytes; regenerating any nonce, key,
commitment, ciphertext, or AAD under the same operation identity is a conflict.

`initiator_prelude_seed` is inside the sealed request ciphertext; its canonical
digest must equal the commitment. This lets Bob compute the ordered preludes and
later `bootstrap_instance_id` before constructing the reply proof without
exposing the prelude seed in outer request metadata. The final
`BootstrapPreludeCore` adds both attempt bindings to that exact seed.

The one-time bootstrap reply key is independently generated for this invitation
and is not a request-inbox, relationship-control, sender-auth, account, device-
management, or ordinary-message key. Its private key remains local to the
initiator. The sealed request AAD and ciphertext bind this extension along with
the existing request-envelope fields. `sealed_invitation_envelope_digest` is a
canonical digest of the complete submitted sealed request envelope.

Bob's deliberate Reply action creates a durable human reply intent and binds it
to the exact invitation. It does not immediately create an ordinary established
message. Bob returns his responder prelude and contribution through an
authenticated encrypted channel to `bootstrap_reply_public_key`. The logical
channel-binding inputs are exactly:

```text
RequestAttemptBinding = H(
  authenticated_invitation_capability_digest,
  request_protocol_family,
  request_envelope_version,
  target_token,
  request_seal_key_id,
  sender_conversation_ref,
  request_client_message_id,
  invitation_nonce,
  invitation_attempt_replay_id,
  initiator_prelude_commitment,
  bootstrap_reply_key_id,
  bootstrap_reply_public_key_commitment,
  sealed_invitation_envelope_digest
)

ReplyAttemptBinding = H(
  RequestAttemptBinding,
  reply_intent_id,
  reply_payload_digest,
  responder_prelude_commitment,
  responder_contribution_commitment
)
```

The construction order is mandatory and acyclic:

1. Alice creates and commits her prelude seed and complete sealed invitation;
   the submitted envelope digest then fixes `RequestAttemptBinding`.
2. Bob creates his prelude seed and independent
   `ResponderContributionCommitmentSeed`, computes only their commitments, and
   fixes the human `reply_payload_digest` and durable identity reservations.
3. Those already fixed values determine `ReplyAttemptBinding`.
4. Both completed `BootstrapPreludeCore` values determine role ordering and
   `bootstrap_instance_id`.
5. Bob constructs the role-assigned `ContributionCore` by copying every seed
   value and adding only the now-known instance, ordered-prelude, role,
   direction, and attempt-binding fields; then he computes contribution and
   proof digests and the invitation-possession proof.
6. Alice verifies the sealed invitation and request binding, recomputes both
   responder commitments from revealed seeds, recomputes the reply binding,
   role ordering, and instance in that order, and finally verifies that the
   contribution is an exact role-assigned extension of the committed seed
   before accepting any role-key proof.

Any attempt to include a later binding or derived digest in either commitment
preimage is non-canonical and rejected. Required canonical vectors include a
valid responder construction plus negative vectors for a reply-binding-in-seed
cycle, instance-in-seed cycle, mutated seed after commitment, swapped role, and
changed derived digest under otherwise identical seed bytes.

`reply_intent_id` is in a durable one-to-one record with one reserved ordinary
`logical_message_id`, one reserved `logical_payload_id`, and the exact
`reply_payload_digest`. Those identities cannot be reassigned, and a second
intent for any of them is a conflict. Before submitting the bootstrap reply,
Bob MUST persist the complete encrypted reply envelope, exact human reply
bytes/digest, reservations, operation identity, and retry record atomically.
Retries submit identical encrypted reply bytes. The ordinary `v2` envelope is
created and persisted exactly once, using the reserved identities, only after
local relationship opening; it is not precomputed, submitted, rendered, or
acknowledged as ordinary chat before then.

The encrypted reply contains this exact proof:

```text
InvitationPossessionProofInput = H(
  "sigrelay.invitation-possession-proof.v1",
  authenticated_invitation_capability_digest,
  RequestAttemptBinding,
  ReplyAttemptBinding,
  responder_prelude_digest,
  responder_contribution_digest,
  bootstrap_reply_key_id,
  bootstrap_reply_public_key_commitment,
  reply_channel_context = "sealed-request-reciprocal-bootstrap",
  bootstrap_instance_id,
  bootstrap_protocol_family,
  bootstrap_version,
  suite_id,
  canonical_encoding_id,
  capability_expires_at,
  invitation_attempt_replay_id
)
InvitationPossessionProof = Sign(invitation_auth_private_key_generation,
                                 InvitationPossessionProofInput)
```

The proof key id/generation MUST match the capability. The responder persists a
used replay-id record before emitting the proof; exact replay returns the exact
stored reply envelope, while the same replay id with different bytes,
capability expiry, retirement before first use, wrong generation, or revoked
key fails closed. Alice verifies capability bytes, seal-target binding,
expiry, replay id, reply-channel key/context, both attempt bindings, responder
prelude/contribution, bootstrap instance, tuple, and signature before accepting
any contribution confirmation or writing any relationship-control pin. A
missing or invalid proof can cause only closed/sink/quarantine state.

Route creation and custody are transport only and cannot satisfy this proof.
Every later transcript object binds its digest. A changed invitation, reply
intent, payload, prelude, contribution, channel, or tuple is a different
attempt or a conflict.

The first slice performs no capability-range negotiation. Before roles exist,
each side sends exactly one authenticated prelude:

```text
BootstrapPreludeCore = {
  bootstrap_protocol_family,
  bootstrap_version,
  suite_id,
  canonical_encoding_id,
  role_nonce,
  bootstrap_nonce,
  request_attempt_binding,
  reply_attempt_binding
}
```

The family, one supported version, suite, and encoding are exact authenticated
fields; mismatch is rejected before mutation. The prelude is role-free. Both
nonces are fresh. It contains no device, grant, platform, target, count, label,
inventory, controller, or external-action capability.

The prelude authentication chain is exact: Bob authenticates Alice's committed
prelude as bytes inside the successfully opened sealed invitation; Alice
authenticates Bob's revealed prelude and contribution through the verified
`InvitationPossessionProof` inside the reply encrypted to her one-time reply
key; Bob then authenticates Alice's revealed prelude/contribution through both
of Alice's role-key possession proofs; and both authenticate the combined
transcript through the four role-key confirmations below. No transport or
backend signature substitutes for any link.

Both sides assign `P0`/`P1` by lexicographically ordering the canonical,
fixed-length byte tuples `(role_nonce, BootstrapPreludeCore digest)`. The lower
tuple is `P0` and the higher tuple is `P1`; comparison treats bytes as unsigned.
Equal tuples, equal nonces, or equal prelude digests are rejected as a
tie/reflection and require a new attempt. Anti-reflection requires distinct nonces, distinct
role-key possession proofs, the exact `RequestAttemptBinding` and
`ReplyAttemptBinding`, exactly one prelude per side, and rejection of a
reflected self-prelude.
`bootstrap_instance_id` commits to both ordered preludes, both role nonces, both
attempt bindings, and the exact family/version/suite/encoding tuple. Every
later object commits to it. These bindings prevent cross-attempt substitution
and authenticate the invitation generator, not a human/legal identity.
Unsupported or stale software is rejected explicitly; no
compatibility fallback or partial pin is created.

#### 2. Independent contributions and possession proofs

Each `Pi` creates a fresh contribution id and nonce, its outgoing
sender-control key, and its incoming receive-control key. The recipient of a
direction supplies its fresh random relationship-direction context id.

```text
ContributionCore(Pi) = {
  bootstrap_protocol_family,
  bootstrap_version,
  suite_id,
  canonical_encoding_id,
  bootstrap_instance_id,
  ordered_bootstrap_prelude_digests,
  transcript_role = Pi,
  contribution_id,
  contribution_nonce,
  request_attempt_binding,
  reply_attempt_binding,
  outgoing_direction,
  outgoing_sender_control_public_key,
  incoming_direction,
  incoming_relationship_direction_context_id,
  incoming_receive_control_public_key
}
```

Separate role-key signatures prove possession over the domain, instance, exact
construction tuple, transcript role, control role, both attempt bindings, and
canonical contribution digest. The receiver verifies canonical form, role
assignment, request/reply attempt bindings, context/key uniqueness, and both
proofs. Reusing an operation identity with different authenticated bytes is a
conflict.

#### 3. Combined transcript and explicit confirmation

Both sides independently construct one ordered transcript containing the fixed
construction tuple, instance, authenticated invitation capability and
`InvitationPossessionProof` digests, prelude/contribution/role-proof digests, the exact
request/reply attempt bindings, both direction context ids, and all four role-
assigned control public keys. Each sends a confirmation binding that full
transcript digest, both contribution ids, its role, and a fresh nonce, signed
separately by its outgoing sender-control and incoming receive-control keys.

A side accepts only its independently computed digest and both role-correct
signatures. Unknown digest, swapped role/direction, missing signature, repeated
nonce with different bytes, or changed attempt binding is a hard failure.
Initial sender-auth and receive-epoch heads are created only after both ordered
`PinAck` objects exist.

#### 4. Atomic local pins, persistence, and narrow acknowledgement

Before sending any canonical inner object, a device MUST durably persist exact
bytes, operation identity, phase, replay state, and a retryable outbox entry.
Crash recovery retries identical bytes and never regenerates an emitted object.

After both confirmations verify, each executing device atomically persists both
direction context/key-role pins or neither, together with transcript and
instance digests, the fixed construction tuple, replay records, manual-
verification state, both directions `closed`, and exact `PinAck` outbox bytes.
Private keys remain in protected role-specific storage.

Only after commit may the device send `PinAck`, signed by both locally owned
control roles and binding transcript and confirmation digests. It proves only
that this device claims durable participant-local atomic pinning. It does not
prove sibling installation, account-wide atomicity, device count, complete
synchronization, or future availability. Both ordered acknowledgements must be
durable before initial heads are created. Each executing endpoint MUST durably
record the exact peer `PinAck` bytes and digest before creating any head it
owns. Every initial sender-auth and receive-epoch head binds the construction
tuple, bootstrap instance, transcript digest, and both ordered `PinAck` digests.
Persistence failure sends no ack and leaves the fresh relationship closed.

#### 5. Post-pin heads, private provisioning, and fenced readiness

After both acknowledgements, each owner creates the direction's initial signed
sender-auth or receive-epoch head. Each side privately provisions eligible
siblings through a dedicated device-provisioning construction.

Before either side may sign readiness, each initial receive head must pass an
explicit transcript-bound HPKE possession challenge. For each ordered direction
the sender persists and sends exactly one fresh HPKE encapsulation to the
manifest's initial receive public key. The encrypted challenge plaintext binds
`bootstrap_instance_id`, transcript digest, direction, receive-head digest,
sender-head digest, both ordered `PinAck` digests, challenge id, and 256-bit
challenge nonce. The receiver decrypts it and persist-before-sends a response
signed by that direction's receive-control key over the exact challenge digest,
plaintext digest, encapsulation digest, both head digests, and response nonce.
The sender verifies all bindings and exact retry bytes. A failed, reflected,
cross-direction, stale-head, or duplicate-with-different-bytes challenge blocks
readiness. This proves possession of the initial receive private key; a
manifest signature alone does not.

Every enabled device holding either `messaging_participation` or
`relationship_control` has one logical provisioning identity containing two
independently generated key families:

- a dedicated X-Wing HPKE provisioning/share-encryption key used only for
  relationship-state packages, possession challenges, and later epoch-share
  wrapping under distinct domains; and
- a dedicated Ed25519 plus ML-DSA-65 provisioning-auth keyset used in strict
  `AND` mode for enrollment responses, provisioning-attempt producer proofs,
  and installation/rejection receipts.

Both families are distinct from request-inbox, protocol identity,
account-authority, sender-auth, receive, history, backup, controller, and
relationship-control keys. Neither is derived from the other. The KEM key is
never asked to sign, and the auth keyset is never treated as an encryption key
or as standalone account authority.

The accepted symbolic enrollment ceremony is:

```text
ProvisioningIdentityEnrollmentRequestCore = {
  protocol_family, schema_version, environment_id,
  enrollment_id, account_id, grant_id, grant_generation,
  provisioning_identity_id, identity_binding_revision,
  provisioning_hpke_key_id, provisioning_hpke_key_generation,
  provisioning_hpke_kem_public_key_profile_id,
  provisioning_hpke_public_key,
  provisioning_auth_keyset_id, provisioning_auth_keyset_generation,
  provisioning_auth_verifier_profile_id,
  provisioning_auth_ed25519_public_key,
  provisioning_auth_ml_dsa_65_public_key,
  capability_bits, capability_snapshot_digest,
  device_set_revision, predecessor_link_digest,
  enrollment_nonce
}
ProvisioningIdentityPossessionChallengeHeaderCore = {
  enrollment_id, enrollment_request_content_digest,
  challenge_id, proposed_hpke_key_id, proposed_hpke_key_generation,
  challenger_capability_core_digest,
  expected_predecessor_link_digest, expected_device_set_revision,
  expires_at, plaintext_length_bucket
}
ProvisioningChallengerCapabilityRecord = {
  protocol_family, schema_version, environment_id, account_id,
  provisioning_challenger_id,
  provisioning_challenger_key_id,
  provisioning_challenger_key_generation,
  allowed_challenge_profile,
  enrollment_authority_reference =
    { current_grant,
      current_grant_capability_authorization_digest }
    | { account_access_future_only,
        enrollment_authorization_id,
        future_only_grant_request_content_digest },
  enrollment_request_content_digest,
  expected_predecessor_link_digest, expected_device_set_revision,
  required_challenger_policy_digest,
  valid_from, valid_until, record_nonce
}
ProvisioningIdentityPossessionChallengePlaintext = {
  challenge_secret_256, challenge_plaintext_nonce
}
ProvisioningIdentityPossessionChallengeEnvelope = {
  challenge_header_core, hpke_encapsulation,
  ciphertext_length, ciphertext, ciphertext_digest,
  challenge_envelope_digest
}
ProvisioningIdentityPossessionChallengeIssuanceCore = {
  account_id, enrollment_request_content_digest,
  challenge_id, challenge_envelope_digest,
  challenger_capability_core_digest,
  device_set_head_digest, expires_at
}
ProvisioningIdentityPossessionChallengeIssuanceAuthorization =
  ProvisioningChallengerIssuanceProof(
    ProvisioningIdentityPossessionChallengeIssuanceCore)
ProvisioningIdentityPossessionResponseCore = {
  enrollment_id, enrollment_request_content_digest,
  challenge_id, challenge_envelope_digest,
  challenge_plaintext_content_digest,
  provisioning_hpke_key_id, provisioning_hpke_key_generation,
  provisioning_auth_keyset_id, provisioning_auth_keyset_generation,
  challenge_issuance_core_digest, response_nonce
}
ProvisioningIdentityPossessionResponse =
  StrictHybridProvisioningAuthProof(
    ProvisioningIdentityPossessionResponseCore)
ProvisioningIdentityBinding = {
  provisioning_identity_id, identity_binding_revision,
  enrollment_request_content_digest,
  possession_response_digest,
  exact_hpke_key_id_and_generation,
  exact_auth_keyset_id_and_generation,
  accepted_predecessor_device_set_head_digest,
  effective_device_set_revision, activating_mutation_id,
  accepted_capability_snapshot_digest
}
FutureOnlyUserDeviceGrantRequestCore = {
  protocol_family, schema_version, environment_id, account_id,
  enrollment_id,
  proposed_grant_id, proposed_grant_generation,
  proposed_grant_authorization_key_id, proposed_grant_verifier_digest,
  grant_type = user_device,
  exact_default_capability_template_id,
  exact_capability_snapshot_digest,
  provisioning_identity_enrollment_request_content_digest,
  continuity_policy = future_only_per_relationship,
  expected_device_set_chain_id,
  expected_device_set_head_digest, expected_device_set_revision,
  client_mutation_id, request_nonce
}
AccountAccessFutureOnlyEnrollmentAuthorizationCore = {
  account_access_authority_contract_id,
  account_access_issuer_id,
  account_access_issuer_key_id,
  account_access_issuer_key_generation,
  account_access_session_id, authentication_event_digest,
  authentication_policy_revision, authentication_policy_digest,
  authorization_id,
  future_only_grant_request_content_digest,
  expected_device_set_head_digest, expected_device_set_revision,
  account_access_security_policy_revision,
  account_access_security_policy_digest,
  account_access_policy_checkpoint_digest,
  capability_template_registry_digest,
  required_challenger_capability_record_digest,
  required_challenger_policy_digest,
  activation_timing =
    { default_immediate, issued_at, not_before = absent_marker }
    | { policy_hardened, issued_at, not_before },
  expires_at, one_use_nonce
}
AccountAccessFutureOnlyEnrollmentAuthorization =
  AccountAccessIssuerEnrollmentProof(
    AccountAccessFutureOnlyEnrollmentAuthorizationCore)
FutureOnlyLoggedInReadinessCommitmentCore = {
  enrollment_id, future_only_grant_request_content_digest,
  protected_local_authority_persist_ack_digest,
  account_identity_and_profile_state_digest,
  device_protocol_and_request_inbox_public_bundle_digest,
  pending_private_reachability_record_digest,
  provisioning_identity_binding_digest,
  readiness_nonce
}
FutureOnlyLoggedInReadinessCommitment =
  StrictHybridProvisioningAuthProof(
    FutureOnlyLoggedInReadinessCommitmentCore)
CredentialFutureOnlyDeviceActivation = {
  future_only_grant_request_content_digest,
  account_access_enrollment_authorization_digest,
  provisioning_challenge_issuance_core_digest,
  provisioning_possession_response_digest,
  provisioning_identity_binding_digest,
  logged_in_readiness_commitment_digest,
  pending_private_reachability_record_digest,
  expected_device_set_head_digest, expected_device_set_revision,
  resulting_device_set_revision, resulting_eligible_set_revision,
  resulting_complete_eligible_set_commitment,
  resulting_messaging_capability_commitment,
  resulting_relationship_control_capability_commitment,
  activation_cutoff_revision,
  private_security_event_id,
  device_set_mutation_id, activation_nonce
}
FutureOnlyDeviceActivationSecurityEvent =
  DeterministicProjection(
    CredentialFutureOnlyDeviceActivation,
    event_class = credential_authenticated_future_only_user_device_activated,
    private_security_event_id,
    credential_future_only_device_activation_content_digest,
    future_only_grant_request_content_digest,
    provisioning_identity_binding_digest,
    logged_in_readiness_commitment_digest,
    pending_private_reachability_record_digest,
    expected_device_set_head_digest, expected_device_set_revision,
    resulting_device_set_revision, resulting_eligible_set_revision,
    resulting_complete_eligible_set_commitment,
    resulting_messaging_capability_commitment,
    resulting_relationship_control_capability_commitment,
    activation_cutoff_revision, device_set_mutation_id)
AccountAccessFutureOnlyActivationAuthorizationCore = {
  account_access_issuer_id,
  account_access_issuer_key_id,
  account_access_issuer_key_generation,
  account_access_enrollment_authorization_digest,
  credential_future_only_device_activation_content_digest,
  exact_device_set_link_content_digest,
  account_access_security_policy_revision,
  account_access_security_policy_digest,
  activation_authorization_id, expires_at, one_use_nonce
}
AccountAccessFutureOnlyActivationAuthorization =
  AccountAccessIssuerActivationProof(
    AccountAccessFutureOnlyActivationAuthorizationCore)
```

These are logical ceremony sketches, not generally accepted SRAE field
layouts. The later SRAE profile supersedes their framing assumptions. The
`ProvisioningIdentityPossessionChallengeIssuanceCore` field list shown here is
the one exception: its exact 264-octet schema and registry tuple are fixed
below. The other downstream layouts remain symbolic and non-exact, but their
semantic references already use `challenger_capability_core_digest` and
`challenge_issuance_core_digest`, not randomized proof bytes. Every such
digest remains identity only and requires separate resolution and verification
of the exact authority proof.

The normal enrollment-authority class discriminator has two accepted arms.
Existing-device enrollment uses a current enabled `user_device` grant exercising the exact backend-private
`device.provisioning.enroll` capability. Default credential account access uses
one separately typed `AccountAccessFutureOnlyEnrollmentAuthorization`; it does
not pretend that a current grant already exists. That authorization may create
exactly the proposed `user_device` grant and complete provisioning binding under
one `credential_authenticated_future_only_grant_enable` DeviceSet mutation. It
cannot authorize any other grant, mutation, predecessor proof, entitlement-
preserving transition, old package operation, old epoch/share retrieval,
history/backup access, controller power, recovery-factor management, or
relationship-role inheritance.

The account-access authorization is a one-use proof over the exact proposed
grant verifier, versioned default capability template, complete provisioning
enrollment request, frozen DeviceSet head, authentication event and policy, and
the account's exact security-policy revision, owner-verifiable policy checkpoint,
locally accepted capability-template registry, and required challenger record/
policy. A generic bearer login session,
unsigned `reauthenticated` flag, old authorization, differently keyed request,
or stale policy/head cannot substitute. The service-authority algorithm/
composition and `AccountAccessIssuer` role identity are fixed below. Exact
SRAE-1 dispatch, semantic-core digest framing, and the 174-octet TBS are closed.
The exact initial challenge-issuance core, its atomic registry tuple, and the
outer service-proof wrapper/reference rules plus the lifecycle/custody profile
are closed below; the exact certificate/checkpoint cores and their atomic
tuples are also closed. Remaining service-core schemas, numeric service suite
id, and service-key successor evidence remain open. The timing/clock/retained-
lineage policy is accepted below without allocating profile or wire encoding.
Credential factors, anti-abuse, account
discovery, credential storage, and recovery policy remain deliberately owned by
a separate versioned account-access contract; M8-019 consumes the exact
authorization artifact and defines no password, passkey, MFA, or credential-
storage construction by implication.
After challenge completion, the same account-access authority produces one
separately typed activation proof over the exact activation aggregate and exact
next DeviceSet link bytes. That proof is rooted in and consumes the preliminary
enrollment authorization. The preliminary proof alone cannot append a link,
and the final proof cannot be transplanted to a different challenge, binding,
post-state commitment, link nonce, policy revision, or DeviceSet branch.

`default_immediate` requires the canonical absent marker for `not_before`; any
timestamp or other bytes fail closed. Only `policy_hardened` may carry a
policy-selected `not_before` value, which cannot precede `issued_at`.

Either authority creates only a pending challenge target; it activates neither
key. The challenge is fresh, unpredictable, expiring, one-use,
persisted before send, encrypted with Base-mode HPKE to the exact proposed
X-Wing key, and binds the complete request plus expected predecessor state in
its Info/AAD construction. After the envelope digest exists, the selected
authorized challenger separately signs an issuance core that binds that exact
completed envelope and pending state. The device first verifies the expected
pending request and pre-existing challenger capability, binds the exact
issuance-core digest, separately resolves and verifies the accepted issuance
proof, decrypts the challenge, and persists one
strict Ed25519-and-ML-DSA-65 response over the exact request, envelope,
plaintext digest, both key identities/generations, and response nonce.
The referenced `ProvisioningChallengerCapabilityRecord` is created and persisted before
the challenge header; its digest excludes the challenge header, envelope, and
response. For the credential branch its exact digest and required challenger
policy are already bound by the account-access enrollment authorization. Its
credential authority reference contains only the preassigned enrollment-
authorization id and future-only request digest, never that authorization's
content digest; the preliminary authorization may therefore bind the completed
record digest without a cycle. The issuance proof is created only after the
envelope digest and remains outside that envelope; the final activation
authorization binds the issuance-core digest and separately resolves and
verifies the accepted proof. None of these records forms a digest cycle.

The default credential branch has two mandatory, non-interchangeable online
service roles. `AccountAccessIssuer` verifies the separately defined account
authentication result and authorizes exactly one proposed future-only
`user_device`. `ProvisioningChallenger` creates the exact HPKE possession
challenge and authenticates its issuance only after the envelope digest exists.
The roles MUST have distinct typed identities, keys or keysets, monotonic key
generations, proof types and domains, authorization paths, and replay
namespaces. The account-access issuer identity/key/generation and both typed
account-access proofs are bound through the preliminary authorization, final
activation authorization, and DeviceSet-link actor. The provisioning-
challenger identity/key/generation and issuance-core digest are bound through
the pre-existing challenger-capability record, challenge header, issuance core,
response, final activation aggregate, and CAS; the typed issuance proof is
separately resolved and verified. Account-access authorization
bytes cannot authenticate challenge issuance; challenger authorization bytes
cannot authorize a grant or DeviceSet link. Authorization ids, challenge ids,
successor-flow issuance nonces, and their idempotency/replay records occupy
disjoint typed namespaces and reject cross-role substitution even if raw
representations coincide. The exact initial issuance core has no issuance
nonce.

Both roles MAY be operated by sigRelay. That supplies separation of duties, not
organizational independence, malicious-service resistance, or a non-collusion
guarantee. A same-operator service can disclose challenge plaintext to an auth-
key holder or misuse whichever trust root the later account-access contract
accepts. The default path nevertheless MUST permit these online roles and MUST
NOT require another user device. A genuinely independent challenger,
existing-device approval, or recovery-factor co-approval belongs only to a
previously selected hardened policy.

### Environment-scoped server-profile trust bootstrap

Protocol trust roots belong to one configured server profile and environment;
there is no universal sigRelay service root. The official app ships with one
built-in official profile containing its configured HTTPS/WSS endpoints, an
operator-facing `environment_label`, a separately assigned immutable typed
`EnvironmentId`, and the pinned descriptor or fingerprint of the official
offline protocol root. The official app MUST also support explicitly configured
custom endpoint/environment/root profiles. A custom operator MAY preinstall
profiles in its own distribution, but a separate distribution is not required.
A custom import cannot shadow, replace, or silently modify the built-in official
profile.

Profile selection occurs before account discovery, lookup, authentication, or
session resumption. Account identity, credentials, sessions, grants, DeviceSet
state, protected local authority/protocol state, caches, replay/idempotency
state, and derived storage namespaces are scoped to that profile and its typed
`EnvironmentId`. Reusing a known `EnvironmentId` with a different root is a hard
conflict requiring explicit re-trust, never an automatic update.

The human-readable environment string in a profile is an operator-facing
label, not the signed protocol identifier. SRAE-1 uses a distinct immutable
typed 32-octet `EnvironmentId`; it is all-zero-invalid and MUST NOT be derived
ad hoc from an endpoint, display label, or root fingerprint. Profile creation
or import binds the reviewed label and endpoints to that separately assigned
protocol id and pinned root.

File, link, and QR imports carry one typed public trust proposal containing no
account secrets. Acceptance requires explicit review of the endpoints,
environment label, typed `EnvironmentId`, and root fingerprint. Contact,
invitation, request, bootstrap, and ordinary-message payloads cannot install,
replace, or re-trust a profile.

TLS endpoint authentication and protocol-root authority are cumulative and
distinct: neither substitutes for the other. Independently accepted authority
artifacts bind typed `EnvironmentId` directly or through one unambiguous
authenticated parent chain, without redundant contradictory copies. Any
profile, direct, or transitive mismatch rejects before authority, state,
replay, or key lookup.

Multiple profiles are client-side multi-tenancy, not federation. This decision
defines no cross-profile discovery, routing, portability, continuity, or
messaging.

The root and online service-role algorithm/composition choice, fixed low-level
service hybrid component codec, and SRAE-1 service encoding, digest-frame, TBS,
and outer-wrapper constructions are fixed by the following subsections.
Remaining canonical semantic-core schemas and their registry assignments, suite
assignment, service-key successor evidence, custom import/export encoding and
fingerprint format,
custom TLS CA policy and development endpoints, profile storage/sync/CRUD/UI/
switching, account discovery, owner-controlled hardened checkpoints, and
federation remain open. The timing/clock/retained-lineage policy is accepted
below without allocating profile or wire encoding.

### Hybrid service-authority algorithm and composition

Within each environment, the offline protocol root is one logical hybrid
signing keyset containing one independently generated Ed25519 keypair and one
independently generated ML-DSA-65 keypair. Every generation of
`AccountAccessIssuer` and every generation of `ProvisioningChallenger` has its
own independently generated logical hybrid keyset with the same two algorithm
components. No raw key, seed, derived key, or component may be reused across
roles, generations, or environments, and no component may be derived from
another component or keyset. Components cannot be swapped between keysets, and
distinct logical keysets cannot share or alias one keyset id.

Every service-authority proof signs one identical canonical service-evidence
TBS directly with pure Ed25519 and pure ML-DSA-65. Provider context parameters
are fixed to empty. Ed25519ph, HashML-DSA, an application prehash, and distinct
per-algorithm TBS variants are forbidden. Verification is strict `AND`: both
components must verify under the one expected hybrid keyset. Missing,
malformed, duplicated, assigned to the wrong logical algorithm slot, unknown,
stale, mixed-role,
mixed-environment, mixed-keyset, mixed-generation, invalid, or
provider-unavailable components fail the complete proof. The verifier obtains
the expected typed keyset id and generation from already validated state and
resolves them atomically to exactly one Ed25519 public key and one ML-DSA-65
public key; proof bytes never select or combine their own authority.

Every eventual canonical service-evidence TBS MUST semantically bind the
`environment_id`, evidence purpose/domain, signer role and identity, immutable
service suite id, complete hybrid keyset id and generation, underlying object
and schema identity, and the full digest of the canonical semantic core. Every
value MUST equal caller-validated expected state. This requirement selects no
encoding, field order, field width, or wrapper layout.

The currently accepted service-authority evidence set has distinct closed
purposes, domains, and replay namespaces for:

- offline-root certification;
- offline-root checkpoint;
- account-access issuer enrollment;
- account-access issuer activation;
- provisioning-challenger capability;
- initial enrollment challenge issuance;
- successor single-challenge issuance; and
- planned dual-challenge issuance.

Evidence from one purpose cannot satisfy another. In particular, an offline-
root certification or checkpoint proof cannot act as an operational issuer or
challenger proof. Exact retry persists and reuses the complete original proof
bytes because ML-DSA-65 signing may be randomized; re-signing the same semantic
operation is not an interchangeable retry.

Future root/service successor, compromise-recovery, or other lifecycle
evidence requires a new reviewed, non-substitutable purpose, domain, and replay
namespace. It cannot reuse any currently accepted purpose.

Cryptographic signature validity alone never establishes current authority.
Verification also requires the profile's pinned environment root and the exact
accepted certification, checkpoint, freshness, revocation, overlap, role,
keyset, and generation state. The strict hybrid construction supports an
honest hybrid post-quantum authentication claim while ML-DSA-65 remains secure;
it does not create organizational independence. When sigRelay operates both
online roles, the same-operator and challenger-collusion limitations remain
unchanged.

This decision closes algorithms and strict composition only. The following
subsection separately closes the low-level raw component codec and typed
service-proof separation. It does not make the relationship-role
`SignatureTbsFrame`, `HybridSignatureSet`, SRBE-1 dispatch prefix, terminal
authenticated-object digest, or proposed development `suite_id = 0x8000` apply
to service evidence.

### Service-authority semantic types and fixed component codec

Service-authority framing uses three distinct semantic types:
`ServiceEvidenceTbs`, `ServiceHybridSignatureComponents`, and
`ServiceAuthorityProof`. These are not aliases of relationship-role SRBE types.

`ServiceHybridSignatureComponents` is exactly 3,377 octets:

```text
offset  width  field
0       2      Ed25519 component tag = u16 big-endian 0x0001
2       64     raw Ed25519 signature
66      2      ML-DSA-65 component tag = u16 big-endian 0x0002
68      3309   raw ML-DSA-65 signature
3377    0      end of component block
```

The block has no count, component length, algorithm selector, option,
extension slot, key metadata, or provider metadata. The two tags are fixed
assertions of the suite-defined slots, never negotiation. Wrong total length,
wrong tag, wrong offset, reversed order, duplicate or unknown tags, omission,
or trailing octets fail before verification. Both raw signatures cover the
same complete accepted `ServiceEvidenceTbs` directly and both MUST verify.

Only the low-level parser/serializer for this untrusted fixed pair may be
shared with the relationship implementation. Service and relationship code
MUST expose distinct newtypes, dispatch, TBS construction, caller-supplied
expected context, key lookup, and verification entry points. A bare
`ServiceHybridSignatureComponents` value proves no authority and cannot select
its own purpose, role, keyset, generation, or verification path.

`ServiceEvidenceTbs` is distinct from the 152-octet SRBE
`SignatureTbsFrame`. Its eventual canonical bytes MUST semantically bind the
accepted `environment_id`, immutable service-authority suite id, evidence
purpose/domain, signer service role and identity, complete hybrid keyset id and
generation, underlying semantic-core object and schema identity, and the full
canonical semantic-core digest. Verification compares every value to
caller-validated expected state before authority or key lookup.

`ServiceAuthorityProof` is a separately typed service wrapper around one
accepted `ServiceEvidenceTbs` and its fixed component block. It does not inherit
the `SRB1` prefix, relationship wrapper, SRBE terminal authenticated-object
digest, or proposed development `suite_id = 0x8000`. A change to the component
algorithms, order, widths, or strict-`AND` verification policy requires a new
service-authority suite; existing bytes are never reinterpreted. Exact retry
persists and reuses the complete original `ServiceAuthorityProof` bytes.

The following checkpoint fixes the SRAE-1 prefix, semantic-core digest frame,
exact `ServiceEvidenceTbs`, and exact outer `ServiceAuthorityProof`; the sections
following its general core profile also fix the initial challenge-issuance,
online service-key certificate, and online service-authority checkpoint cores
and their permanent tuples. Remaining
canonical semantic-core schemas and their
permanent object/purpose assignments, numeric service-
authority suite id, service-key successor evidence,
profile-fingerprint encoding,
canonical
vectors, provider assurance, and macOS/Windows/Android evidence remain separate
approval gates. The timing/clock/retained-lineage policy is accepted below
without allocating profile or wire encoding.

### SRAE-1 service dispatch, semantic-core digest, and evidence TBS

Service-authority/service-evidence canonical bytes use sigRelay Authority
Evidence encoding version 1 (`SRAE-1`), a separate versioned family from SRBE-1
relationship bytes. SRAE-1 MUST NOT reuse the SRBE-1 `SRB1` magic,
`ObjectDigestFrame`, relationship object or purpose registries, relationship
newtypes, TBS builder, verifier entry point, or replay namespaces. The
implementation MAY share only non-semantic machinery such as strict bounded
binary-codec primitives, the SHA-384 implementation, and the already accepted
fixed signature-component parser/serializer.

Every SRAE-1 frame begins with this exact 16-octet dispatch prefix:

```text
offset  width  field
0       4      magic = 0x53 0x52 0x41 0x45 (ASCII "SRAE")
4       2      service_encoding_id: u16
6       2      service_frame_type: u16
8       2      service_core_object_type: u16
10      2      service_core_schema_version: u16
12      4      body_length: u32
16             body
```

All integers are unsigned and big-endian. Stable
`service_encoding_id = 0x0001` identifies SRAE-1. Stable
`service_frame_type = 0x0001` identifies
`ServiceSemanticCoreDigestFrame`, and stable
`service_frame_type = 0x0002` identifies `ServiceEvidenceTbs`. Stable
`service_frame_type = 0x0003` identifies `ServiceAuthorityProof`. The prefix's
object and schema always describe the underlying semantic core, not a generic
digest or TBS wrapper.

`body_length` is exactly the number of octets after the prefix. Truncation,
extension, length mismatch, or trailing bytes reject. The representable `u32`
range is framing capacity, not an acceptance or allocation limit; the parser
MUST enforce the much smaller frame- and schema-specific caps before attacker-
controlled allocation or body processing. SRAE-1 owns separate closed
registries, newtypes, dispatch, builders, expected-context profiles, key lookup,
and verifier entry points from SRBE-1.

Every service semantic core has one exact canonical representation. Its full
48-octet semantic-core digest is SHA-384 over this exact `22 + n`-octet frame:

```text
offset  width  field
0       16     SRAE-1 dispatch prefix
                   service_encoding_id = 0x0001
                   service_frame_type = 0x0001
                   service_core_object_type = type of canonical core
                   service_core_schema_version = schema of canonical core
                   body_length = 6 + semantic_core_length
16      2      service_digest_purpose: u16
18      4      semantic_core_length: u32 = n
22      n      exact canonical service semantic-core bytes
22+n           end
```

The digest covers every octet from the initial `SRAE` magic through the final
core octet. Both length fields MUST match the exact accepted core. The frame
contains no service suite id, self-digest, later TBS, signature component,
wrapper, or outer-digest bytes. Omitting the suite makes semantic-core identity
suite-independent; an immutable service suite is instead bound by the signed
TBS. Free-form caller domain strings, naked core hashing, relationship registry
values, normalization, truncation, extension, mismatched lengths, and trailing
bytes are forbidden.

`ServiceEvidenceTbs` is exactly 174 octets:

```text
offset  width  field
0       16     SRAE-1 dispatch prefix
                   service_encoding_id = 0x0001
                   service_frame_type = 0x0002
                   service_core_object_type = type of digested core
                   service_core_schema_version = schema of digested core
                   body_length = 158
16      2      service_authority_suite_id: u16
18      2      service_evidence_purpose: u16
20      2      signer_service_role: u16
22      32     environment_id: typed EnvironmentId
54      32     signer_service_identity_id: role-specific typed identity
86      32     signer_hybrid_keyset_id: typed ServiceHybridKeysetId
118     8      signer_keyset_generation: u64
126     48     semantic_core_digest: full SHA-384
174            end
```

Both pure Ed25519 and pure ML-DSA-65 sign the identical complete 174 octets
directly with empty provider contexts. Ed25519ph, HashML-DSA, application
prehashes, per-component TBS variants, optional components, or component
fallback are forbidden; verification remains strict `AND` under the one
atomically resolved expected hybrid keyset and generation.

`EnvironmentId`, each role-specific service identity id, and
`ServiceHybridKeysetId` are distinct typed immutable 32-octet namespaces. The
all-zero value is invalid, and matching raw width never permits cross-kind or
cross-role substitution. The human-readable environment string remains a
profile label and is not the protocol `EnvironmentId`; the protocol id is not
derived ad hoc from an endpoint, label, or root fingerprint.

The stable signer-role registry assignments are:

- `0x0001` — `OfflineProtocolRoot`;
- `0x0002` — `AccountAccessIssuer`; and
- `0x0003` — `ProvisioningChallenger`.

`service_evidence_purpose` is the indivisible signature domain and selects the
closed replay-ledger class. The purpose-selected typed operation id remains in
the semantic core and supplies the operation-specific replay identity. There is
no separate domain, replay-namespace, verification-policy, protocol-family,
protocol-version, component, mode, or duplicate object/schema field in the
TBS. Strict `AND` verification is fixed by the immutable service suite rather
than selected by proof bytes.

For verification, the caller supplies the expected SRAE-1 family, core object
and schema, service digest purpose, evidence purpose, signer role and typed
identity, environment, keyset and generation, and service suite from already
validated context. The verifier reconstructs the exact digest frame from those
expected values and the exact accepted canonical core, recomputes full SHA-384,
compares it exactly with the TBS-carried digest, reconstructs the exact TBS, and
then performs strict dual verification. A supplied, cached, indexed, or wrapper-
carried digest alone cannot advance state.

Each canonical service-core schema defines one closed legal mapping over
`core object/schema × digest purpose × evidence purpose × signer role`.
Individually known values in an unlisted tuple reject. Every currently accepted
evidence purpose receives a corresponding distinct digest purpose, but no
permanent core-object, core-schema, digest-purpose, or evidence-purpose number
is allocated before its exact schema and complete legal tuple are accepted.
The required values are then allocated atomically for that schema; they do not
wait for one whole-service census batch.

This framing is cryptographic context and type separation, not authority by
itself. It cannot select or validate a signer, certificate, checkpoint,
freshness state, revocation state, or replay result. Caller-validated expected
context and the complete service trust/lifecycle checks remain mandatory.

The `u16` service-suite field and its binding semantics are fixed, but its
numeric value remains unassigned. In particular, this decision does not
activate proposed relationship development value `0x8000` for service use.
The semantic-core/reference profile, first exact issuance core, and outer-proof
construction below close the next three gates. The numeric service-suite value
remains unassigned. The accepted 3,377-octet signature-component codec is
unchanged.

### SRAE-1 semantic-core and reference profile

An SRAE-1 semantic core is the canonical schema body containing only the
business semantics of its object. The SRAE-1 prefix and
`ServiceEvidenceTbs` exclusively own the core object type and schema version,
`EnvironmentId`, service-authority suite, signer service role and identity,
and signer hybrid-keyset id and generation. A semantic core MUST NOT duplicate
any of that signer context. When the object semantically concerns a different
identity or keyset, the core MAY carry that distinct subject, but each such
field MUST be explicitly named `subject_*` and MUST NOT be interpreted as the
TBS signer.

Every account-scoped operational core MUST directly contain one typed
32-octet `AccountId`. The all-zero value is invalid. That direct account id
MUST match the account scope of every request, capability, or `DeviceSet`
object referenced by the core. Account scope inferred only through a referenced
object is forbidden.

Cross-core references use the full 48-octet SRAE semantic-core digest produced
by the accepted digest frame, never randomized outer `ServiceAuthorityProof`
bytes. This digest is identity only, never authority. Acceptance MUST
separately locate or resolve an accepted `ServiceAuthorityProof` for the exact
referenced core digest and verify it under the caller-expected environment,
evidence purpose, signer role and identity, keyset and generation,
certificate/checkpoint state, freshness and revocation state, and replay state.
A referenced digest MUST NOT select an unrestricted key lookup or advance any
state by itself. A later schema MAY define a separate outer-proof digest or
reference when exact proof-byte retry or audit identity is required, but
semantic dependencies MUST NOT depend on randomized ML-DSA proof bytes.

SRAE-1 uses the following physical primitives in its own semantic namespace:

- typed ids and nonces are exactly 32 raw octets and reject all-zero;
- digests are the complete 48-octet SHA-384 output;
- revisions, generations, and counters are unsigned big-endian `u64`;
- timestamps are unsigned big-endian `u64` POSIX milliseconds; and
- options and unions use an explicit unsigned big-endian `u16` discriminator.

This is shared low-level codec shape only. SRAE MUST NOT import or alias SRBE
registries or semantic types. Timestamp trust source, TTL, permitted skew,
retry after expiry, and replay-retention behavior remain explicit later
lifecycle decisions for each schema.

Permanent core-object, core-schema, digest-purpose, and evidence-purpose values
remain unassigned until an exact schema closes, except for the initial
challenge-issuance tuple fixed immediately below. The required values are
allocated atomically with each accepted
`core object/schema × digest purpose × evidence purpose × signer role`
tuple. This profile changes no service-suite, outer-wrapper, SRBE, or backend-
authorization value.

### Initial provisioning-challenge issuance core

`ProvisioningIdentityPossessionChallengeIssuanceCore` is the first exact SRAE
semantic core. Its canonical schema body is exactly 264 octets:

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

`AccountId` and `ChallengeId` are distinct typed 32-octet values and all-zero
is invalid. Each digest is a distinct typed full 48-octet SHA-384 value;
matching width does not permit cross-field substitution. The core is body-only
and duplicates none of the SRAE prefix or TBS signer context.

For this schema, the semantic-core digest frame carries
`semantic_core_length = 264` and prefix `body_length = 270`; the complete frame
is exactly 286 octets. Any other core length rejects against this schema before
attacker-controlled allocation or body processing.

`challenge_id` is the sole replay, idempotency, and HPKE operation identity.
There is no separate enrollment id, expected revision, `issued_at`, issuance
nonce, or issuance operation id in this core. The exact authenticated request
and head supply enrollment identity and revision. An issuer-carried
`issued_at` would not establish a trusted clock.

`device_set_head_digest` is one typed nonzero current-head identity. It MUST
byte-equal the caller-expected, authenticated current `DeviceSetGenesis` digest
at revision zero or `DeviceSetLink` digest at a later revision. There is no
absent or zero head. An account without initialized DeviceSet state uses a
separate bootstrap construction. The accepted SRDS-1 frame defines the common
digest construction. The later exact Genesis tuple/layout is accepted; the
Link tuple and other referenced schemas remain vector and implementation
prerequisites and are not part of this SRAE allocation.

The replay ledger key is
`EnvironmentId × InitialEnrollmentChallengeIssuance × ChallengeId`. Its
terminal record binds the exact account, issuance-core digest, persisted full
proof bytes, signer tuple, and outcome. The issuer reserves and persists the
record before delivery. An exact retry returns the stored bytes; reuse of the
same key with changed bytes conflicts and quarantines. The terminal record is
retained until the dependent response or activation can no longer mutate;
the exact retention horizons and cleanup gates are fixed by the accepted
initial-challenge policy below.

Acceptance requires all of the following in addition to strict canonical
parsing and proof verification:

- the direct account id matches the authenticated enrollment request,
  challenger capability, and DeviceSet head;
- the request, envelope, capability-core, and head digests are recomputed or
  resolved as their exact typed objects;
- the envelope and its authenticated header match the request digest,
  challenge id, capability-core digest, and `expires_at`, and the header's
  expected predecessor-link/revision state is consistent with the caller-
  resolved authenticated current head identified by the issuance core's
  `device_set_head_digest`;
- the capability proof is separately verified under the expected environment,
  challenger-capability purpose, `ProvisioningChallenger` identity, keyset and
  generation, certificate/checkpoint, freshness, revocation, and replay state,
  and its signer tuple authorizes this issuance;
- the issuance proof is authenticated before Base-mode HPKE opening;
- the named DeviceSet head is still current both when issuance is persisted and
  when activation occurs; and
- expiry is checked under the accepted trusted-clock, TTL, and skew policies
  below and is
  within the challenger capability's validity interval.

Every referenced digest is identity only, never authority. It is compared with
caller-expected context and MUST NOT select unrestricted key lookup or state
advancement. Downstream exact HPKE-header work MUST use
`challenger_capability_core_digest`; downstream semantic objects MUST refer to
this issuance core digest rather than randomized proof bytes. Those downstream
layouts remain non-exact and open.

The schema's permanent legal tuple is allocated atomically:

- `service_core_object_type = 0x0001` —
  `ProvisioningIdentityPossessionChallengeIssuanceCore`;
- that object's `service_core_schema_version = 0x0001` — the exact 264-octet
  body above;
- `service_digest_purpose = 0x0001` —
  `InitialEnrollmentChallengeIssuanceCoreDigest`;
- `service_evidence_purpose = 0x0001` —
  `InitialEnrollmentChallengeIssuance`; and
- the only legal signer role is the already assigned
  `ProvisioningChallenger = 0x0003`.

These are independent registries. Reuse of `0x0001` implies no equivalence,
ordering, or assignment in any other registry. This allocation changes no
service-suite, SRBE, or backend-authorization value.

### ServiceAuthorityProof wrapper, exact identity, and delivery

`ServiceAuthorityProof` is exactly 3,567 octets:

```text
offset  width  field
0       16     SRAE-1 dispatch prefix
                   service_encoding_id = 0x0001
                   service_frame_type = 0x0003
                   service_core_object_type = underlying core object
                   service_core_schema_version = underlying core schema
                   body_length = 3551
16      174    exact ServiceEvidenceTbs
190     3377   exact ServiceHybridSignatureComponents
3567           end
```

The outer prefix and nested TBS prefix MUST both carry SRAE-1 encoding
`0x0001` and byte-equal underlying core object/schema values. The nested prefix
MUST carry frame `0x0002` and `body_length = 158`. The outer wrapper's exact
3,567-octet total is its acceptance cap before attacker-controlled allocation
or body processing. It contains no semantic-core bytes; no core, TBS, proof, or
component lengths or counts; no carrier or mode; no duplicate suite, purpose,
or signer metadata; no extension, certificate/checkpoint metadata, or routing
hints; and no terminal digest. Any other length, prefix, ordering, or trailing
octet rejects.

The distinct typed exact-wrapper identity is:

```text
ServiceAuthorityProofDigest = SHA-384(exact 3567 wrapper octets)
```

It is the complete 48-octet SHA-384 output. The typed SRAE wrapper prefix
supplies its cryptographic context; this decision
allocates no additional digest purpose or frame. The digest is not appended to
the wrapper. It may identify immutable bytes for lookup, exact retry, audit,
deduplication, or caching, but it is never semantic-core identity, authority,
key selection, or a state head.

At the verifier boundary, a `ServiceAuthorityProof` is always the full exact
3,567 canonical octets. Initial provisioning-challenge issuance MUST deliver
the proof inline and authenticate it before attempting Base-mode HPKE open.
Later enclosing schemas MAY explicitly choose one typed 48-octet immutable
proof reference. This decision creates no universal inline/reference carrier
or discriminator: each parent schema fixes exactly one representation, or its
discriminator receives separate review and allocation. Semantic cores and
semantic dependencies continue to carry semantic-core digests, never proof
digests or proof bytes.

Immutable resolution is scoped by the caller-expected `EnvironmentId` and
exact proof digest. It resolves one write-once wrapper, recomputes the digest
before parsing or verification, and feeds the same verifier used for inline
bytes. Derived metadata and indexes are untrusted and cannot select suite,
purpose, role, keyset, or generation. Redirects, mutable/latest aliases,
fallback, and search by semantic-core digest are forbidden. Missing or
mismatched bytes are unavailable or fail according to the enclosing schema's
fixed policy; they never trigger downgrade, re-signing, substitution, or HPKE
open. Whether reusable certificates, checkpoints, or capabilities use such a
reference belongs to their exact later parent schemas.

Verification proceeds in this fail-closed order: resolve bytes when applicable
and verify the caller-expected outer digest; enforce the exact outer prefix,
object/schema, total length, and nested TBS/component layout; compare all
caller-expected TBS context before key lookup; resolve the separately supplied
semantic core, reconstruct its accepted digest frame, and recompute its digest;
reconstruct the exact expected TBS and require byte equality; resolve current
lifecycle, certificate/checkpoint, role, identity, keyset, and generation
authority; verify both signatures in strict `AND` mode; then enforce freshness,
revocation, replay, and current-state predicates before any state advancement.

The signer MUST reserve the operation, generate one wrapper, and atomically
persist the exact wrapper, its digest, and the complete replay tuple before
emission. A compare-and-set loser or differently randomized proof MUST NOT be
emitted; if observed, it conflicts and quarantines. Exact retries return the
persisted bytes. Receivers and replay records pin the exact proof digest, while
lifecycle authority is re-evaluated on every use: cached signature validity is
not cached current authority.

Because both accepted signature components sign the same TBS directly,
components could be recombined if multiple valid wrappers for one TBS escape.
The outer digest detects exact-byte changes but does not cryptographically
prevent that mixing. Atomic single-emission canonicalization is therefore
mandatory under the accepted composition. Preventing recombination
cryptographically would reopen the already accepted composition and requires a
separate owner decision.

This gate allocates only `service_frame_type = 0x0003`. The numeric service
suite remains unassigned. The TTL, permitted-skew, and replay-retention values
are closed below; semantic vectors and implementation still wait on the exact
SRDS Genesis/Link tuples and referenced request and envelope constructions.

### Service-authority certification, checkpoint, custody, and lifecycle

An immutable offline-root-signed online service-key certificate establishes
only a candidate binding among one environment, one online service role, one
logical service identity, and one complete hybrid keyset generation. Signature
and certificate validity are necessary but insufficient for operational
authority. A certificate is inert unless its exact semantic-core identity is a
current member of the locally adopted root-signed authority checkpoint.

Verification has two closed authority branches. Offline-root certification and
checkpoint proofs resolve the expected root identity, keyset, generation, and
public keys directly from the selected profile's pinned root descriptor and
require the exact legal root purpose; they neither require nor may derive
authority from certificate/checkpoint membership. Root proofs remain
non-operational and cannot satisfy issuer or challenger purposes. Online
issuer/challenger proofs instead require both a verified root certificate for
the exact online tuple and membership of that exact certificate core in the
currently adopted checkpoint.

The short-lived, monotonically chained offline-root checkpoint is the complete
current authority statement for the first slice. It MUST name exactly one
active logical identity and exactly one active generation for each of
`AccountAccessIssuer` and `ProvisioningChallenger`; omission, duplication, or
an additional active generation fails closed. No certificate, backend row,
service response, or proof may create authority outside that complete set.
An adoptable checkpoint validity interval MUST be contained within the
validity interval of every active certificate it names.
The exact certificate and checkpoint cores are accepted and recorded below.
This lifecycle decision by itself
allocated no service core object, schema, digest-purpose, evidence-purpose,
suite, SRBE, or backend value.

Routine and emergency online-key rotation use one atomic checkpoint cutover
with zero authority overlap in the authority view of each locally adopted
checkpoint; this does not claim globally simultaneous adoption. Current
operational proofs bind neither a
checkpoint identity nor a trustworthy creation time, so a nominal verify-only
overlap would let a copied predecessor key manufacture apparently old proofs.
Once a client adopts the successor checkpoint, old-generation retries and
state advancement MUST reject even when the old proof previously verified.
Any incomplete operation using the old generation terminates and restarts with
fresh operation, replay, and idempotency identities under the current
generation. A backend may withhold a newer checkpoint from a client that still
holds an unexpired predecessor; stale or split-view acceptance ends when that
predecessor expires under the accepted trusted-clock and skew policy below.
The skew-expanded bound is defined by that policy. This is an accepted residual,
not an instant-revocation claim.

If a complete valid successor containing both required roles is unavailable,
no successor checkpoint is issued. The current checkpoint expires and new
service-authorized mutations stop. A zero-role checkpoint, a checkpoint that
omits either required role, or retaining a suspected key as active is not an
accepted first-slice recovery mechanism.

Each client MUST persist in protected state a checkpoint high-water mark that
binds the highest accepted sequence, checkpoint semantic-core digest, exact
checkpoint proof identity, validity interval, and both active role identity/
generation bindings. A lower sequence, same-sequence different core or proof,
wrong predecessor, conflicting successor, or role-
generation conflict fails closed and enters quarantine. A sequence gap cannot
be skipped: the client fetches and validates the missing chain before adoption
and remains fail-closed while it is unavailable. A fresh or reset client with
only its profile root cannot know that a newer still-unexpired checkpoint has
been hidden; preventing isolated forks requires transparency or independent
witness infrastructure outside M8.

Checkpoint expiry blocks new service-authorized login and provisioning
mutations until a fresh valid successor is adopted. It MUST NOT disable
independently valid device-local or relationship messaging merely because the
service-authority checkpoint expired. Implementations MUST NOT claim a global
`latest` view, instant revocation, tamper-proof time, erasure of copied keys,
detection of an isolated unobserved fork, or reversal of mutations already
accepted under then-current authority.

The protocol root remains offline except for scheduled rotation/checkpoint or
emergency ceremonies. Operators MUST NOT pre-sign batches of future
checkpoints. Root custody and every backup/ceremony ledger MUST retain the
exact current checkpoint head and the exact single-emission certificate and
checkpoint artifacts needed to reconcile it. Restoring the identical root
keyset from an authorized backup is permitted only after exact current-head
reconciliation; an uncertain or conflicting head fails closed. This is a
deployment custody requirement, not proof that hardware, software, operators,
or backups cannot leak or erase a key.

The two online roles MUST use separate isolated, role-specific signer
boundaries with separate access policy and custody. Private key bytes may
exist only in the dedicated signer's protected memory or an exact-suite
external signing device. A general backend receives only a typed signing
request/result and MUST NOT receive raw private-key bytes. Keys MUST NOT be
stored in SpacetimeDB, ordinary application storage, deployment configuration,
or a general-purpose backend process. This narrow service-key exception does not
weaken the prohibition on server custody of user, device, relationship,
message, session, or readable-history secrets.

Replacing the pinned offline root always invokes the existing same-environment
hard-conflict rule and requires explicit server-profile re-trust. A compromised
root cannot authenticate an in-band cure or silently bless its own successor;
there is no self-healing continuity claim.

### Exact online service-key certificate core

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

`CertificateId`, the role-specific subject identity id, and
`ServiceHybridKeysetId` are distinct typed 32-octet ids and MUST reject all-
zero. `subject_service_role` MUST be exactly
`AccountAccessIssuer = 0x0002` or `ProvisioningChallenger = 0x0003`;
`OfflineProtocolRoot` MUST NOT be a certificate subject.
`subject_service_identity_id` MUST have the identity type selected by that
role. `subject_service_suite_id` is a distinct subject field and MUST equal the
accepted first-slice service suite in the certificate proof; the numeric suite
value remains unassigned. `subject_keyset_generation` starts at 1 and MUST NOT
wrap or be reused.

The two embedded public keys form one indivisible subject hybrid keyset and
MUST occupy the strict Ed25519 and ML-DSA-65 slots shown above. Validated state
MUST bind those exact keys to the subject identity, keyset id, and generation.
An implementation MUST NOT invent a hash-derived `ServiceHybridKeysetId` from
either public key or their concatenation. `not_before` MUST be less than
`not_after`; the accepted interval ceiling, trusted-clock, and permitted-skew
rules are defined below. Certificate validity alone grants no operational authority. The
certificate remains inert without current checkpoint membership, and the
checkpoint interval MUST be contained within the certificate interval.

The `ServiceSemanticCoreDigestFrame` has `semantic_core_length = 2108`, prefix
`body_length = 2114`, and exact total length 2,130 octets. The root
`ServiceAuthorityProof` remains the separate existing 3,567-octet wrapper and
MUST NOT be concatenated with the semantic core into a generic artifact. A
checkpoint references the certificate semantic-core digest, never the
randomized proof bytes or `ServiceAuthorityProofDigest`.

`certificate_id` is the sole root-certification replay and idempotency identity.
The replay-ledger key is
`EnvironmentId × OfflineRootOnlineServiceKeyCertification × CertificateId`.
The terminal record MUST bind the exact core digest, subject tuple, persisted
proof bytes and proof digest, root signer tuple, and outcome. Reservation and
persistence precede emission. Exact retry returns the stored artifact; changed
reuse conflicts and enters quarantine. The retained-lineage policy below keeps
this terminal record without automatic TTL for the full trusted-lineage
lifetime.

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

These registries are independent. Repeated numeric values imply no equivalence
and allocate no service suite, frame, checkpoint, SRBE, or backend value.

Focused adversarial review returned `SHIP`. It confirmed the exact byte
arithmetic, signer-versus-subject separation, legal root tuple, replay/single-
emission rules, checkpoint-authority boundary, semantic-core digest reference,
and registry isolation. No finding is pending or rejected. The exact checkpoint
schema was accepted at the following owner gate.

### Exact online service-authority checkpoint core

`OnlineServiceAuthorityCheckpointCore` is a body-only SRAE semantic core with
one common prefix and two schema-local predecessor variants:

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

The variant values are local to this schema and allocate no global service
registry value. Genesis has exact core length 154 octets, digest-frame
`body_length = 160`, and exact frame length 176 octets. Successor has exact
core length 202 octets, digest-frame `body_length = 208`, and exact frame length
224 octets. Unknown variants, a variant/length mismatch, a missing or extra
predecessor, and trailing octets MUST reject before state advancement.
`CheckpointId` is a typed 32-octet all-zero-invalid id. Sequence is in
`1..2^64-1` and MUST NOT wrap. `not_before` MUST be less than `not_after`; the
interval is half-open `[not_before, not_after)`. The accepted timing,
trusted-clock, permitted-skew, and retained-lineage policy follows this core.

The exact trust lineage is the caller-expected
`EnvironmentId × service_authority_suite_id × OfflineProtocolRoot`
identity/keyset/generation tuple from the TBS and pinned profile. The semantic
core does not duplicate that signer context. Root replacement requires explicit
profile re-trust and starts a different lineage. A future suite migration
requires its own reviewed transition and does not silently join this lineage.

`checkpoint_id` is the sole replay and idempotency identity. Genesis is valid
if and only if sequence is 1, the Genesis variant has no predecessor bytes, and
the exact lineage has no existing head; there is exactly one Genesis per
lineage. A Successor has sequence greater than 1, increments the exact current
head by one without a gap, carries the semantic-core digest of that locally and
ceremony-pinned predecessor, and retains the predecessor's exact proof identity
unchanged in protected state and the ceremony ledger. Certificate and
predecessor fields are semantic references only and MUST NOT contain proof
digests. Exact proof identities are separate protected-state and ceremony-ledger
bindings.

The root ceremony ledger MUST atomically compare-and-set the exact lineage head
as `semantic-core digest × exact proof identity`. Genesis succeeds only with
no head; Successor succeeds only against the exact current head. Uniqueness
covers lineage sequence and predecessor as well as the replay key
`lineage × OfflineRootOnlineServiceAuthorityCheckpoint × CheckpointId`.
Before emission the ceremony MUST persist the exact core, proof wrapper and
digest, root tuple, complete resolved role members, outcome, and advanced head.
Exact retry returns the stored exact bytes. A changed id reuse, second Genesis,
sibling or same-sequence successor, compare-and-set loser, or conflicting
artifact emits nothing and enters quarantine. An identical restored root backup
MUST reconcile the exact core-and-proof head, not merely the sequence.

The two fixed certificate slots are the complete authority set. Each digest
MUST resolve to an exact reviewed `OnlineServiceKeyCertificateCore` and exact
root proof under the identical lineage and suite, with the certificate's subject
role matching its slot. Each certificate interval MUST contain the checkpoint
interval. The two certificate ids, service identities, and hybrid keysets MUST
be distinct and non-aliased across roles. For each role, a successor either
retains the exact certificate-core digest or activates a fresh, never-before-
active subject keyset/generation. A different certificate digest for the same
subject identity/keyset/generation rejects, and a retired certificate or
subject tuple MUST NOT reappear. Emergency rotation MAY retain the exact
certificate of an uncompromised role while replacing the other.

Overlapping predecessor and successor time intervals are permitted, but only
the locally adopted checkpoint authorizes operations. Adoption immediately
makes the predecessor non-authoritative. A time gap is fail-closed
unavailability. A future checkpoint MAY be retained pending `not_before` but
cannot authorize. An expired checkpoint cannot authorize a new mutation;
expired intermediates MAY be structurally verified only to reconstruct a
missing chain.

Protected client high-water state is keyed by the exact lineage and retains the
checkpoint id, sequence, semantic-core digest, exact proof digest, interval,
predecessor variant and digest, both certificate-core digests, and each resolved
role identity/keyset/generation. Genesis adopts only when there is no head. A
lower sequence, same-sequence different core or proof, gap, wrong predecessor,
sibling, lineage mismatch, or retired-generation reappearance fails closed and
enters quarantine. A hidden successor, fresh-client isolated fork, and absence
of a global-latest/transparency guarantee remain accepted residuals and
nonclaims.

The permanent legal tuple is allocated atomically:

- `service_core_object_type = 0x0003` —
  `OnlineServiceAuthorityCheckpointCore`;
- that object's `service_core_schema_version = 0x0001` — the exact Genesis and
  Successor bodies above;
- `service_digest_purpose = 0x0003` —
  `OnlineServiceAuthorityCheckpointCoreDigest`;
- `service_evidence_purpose = 0x0003` —
  `OfflineRootOnlineServiceAuthorityCheckpoint`; and
- legal signer role: already assigned `OfflineProtocolRoot = 0x0001`, resolved
  directly from the pinned profile without certificate/checkpoint membership.

These registries are independent. Repeated numeric values imply no equivalence
and allocate no service suite, frame, certificate, SRBE, or backend value.
Focused adversarial review returned `SHIP`, with no pending or rejected finding.
The numeric service suite remains unassigned.

### Service-authority timing, trusted-clock, and retained-lineage policy

The first-slice official client-approved trust policy fixes these default and
maximum encoded intervals:

- certificate interval `C = 15,552,000,000` milliseconds, exactly 180 24-hour
  days;
- checkpoint interval `P = 1,209,600,000` milliseconds, exactly 14 24-hour
  days; and
- normal successor-publication target `R = 604,800,000` milliseconds after
  the predecessor checkpoint's `not_before`, exactly day 7 for the official
  14-day interval.

A profile MAY select a shorter certificate or checkpoint interval, an earlier
successor-publication target, and permitted skew from zero through
`Smax = 300,000` milliseconds inclusive. The official skew is
`S = 300,000` milliseconds. A shorter checkpoint interval necessarily uses an
earlier publication target with adequate maintenance margin. Every configured
target MUST satisfy checked `0 <= R_profile < P_profile`; the stronger
maintenance margin remains operational policy. The publication target is
monitoring and ceremony policy, not wire validity, permission to pre-sign
checkpoint batches, or a claim that every client globally adopts by that time.

These values are pinned client-approved trust-policy inputs. They allocate no
wire field, tag, profile encoding, suite id, or runtime negotiation. The server
or backend cannot raise an interval or skew ceiling or dynamically weaken a
client's accepted policy. A value looser than these ceilings requires a
separately reviewed successor trust/security policy and explicit client
profile re-trust. Profiles may be configured only stricter under this policy.

Certificate turnover MUST create fresh role keysets/generations and new
certificates; reissuing the same subject tuple is forbidden. Turnover begins no
later than the configured checkpoint maximum plus its normal publication-target
margin before certificate expiry. Under the official profile that is
`1,814,400,000` milliseconds, exactly 21 days; beginning earlier is permitted.
Every checkpoint's raw `[not_before, not_after)` interval remains contained in
both named certificates' raw intervals without applying skew.

For each exact profile/environment/root lineage, the client protects a durable
clock floor `F`. At process initialization it samples platform UTC `W0` and an
in-process monotonic anchor `M0`. With the profile's permitted skew `S`, it
performs checked arithmetic and applies:

```text
if W0 + S < F:
    enter clock_untrusted
else:
    A = max(W0, F)
```

For every service-authority decision it samples platform UTC `W` and monotonic
time `M`, rejects arithmetic overflow or an invalid monotonic discontinuity,
and computes:

```text
if W + S < F:
    enter clock_untrusted
else:
    effective_now = max(W, F, A + monotonic_elapsed(M0, M))
```

`clock_untrusted` is a distinct fail-closed state for checkpoint adoption and
service-authorized login/provisioning; it is not reported as ordinary
authentication or service-maintenance failure. The monotonic anchor constrains
only this process instance. It creates no durable, suspend-proof,
reboot-persistent, or tamper-proof-time claim. Platform UTC is the first-slice
time-trust assumption. Backend time, API `Date`, and other service timestamps
are advisory only and cannot advance, lower, or otherwise affect the floor or
validity decision.

No authority decision runs while `clock_untrusted`. Recovery samples fresh
platform UTC `Wr` and monotonic time `Mr`; only when checked `Wr + S >= F` does
the client atomically set `A = max(Wr, F)`, replace `M0` with `Mr`, and leave
`clock_untrusted`. Failure or overflow leaves the state and prior floor
unchanged. Process reinitialization performs the same checked anchoring
transition.

The active checkpoint and every certificate it names are validated
independently with the same `effective_now` and `S`:

```text
effective_now + S >= not_before
effective_now - S < not_after
```

Before freshness validation, checked raw-duration validation MUST reject any
certificate unless `0 < not_after - not_before <= C_profile` and MUST reject
the checkpoint unless `0 < not_after - not_before <= P_profile`. All timestamp
arithmetic is checked. Exactly `S` early is accepted and exactly `S` late is
rejected. With the official five-minute skew, a maximum encoded
14-day checkpoint may therefore have a skew-expanded acceptance span of 14
days and 10 minutes. Certificate acceptance expands similarly, but a
certificate remains inert without an authorizing checkpoint. Consequently,
14 days MUST NOT be described as an exact stale-authority or exposure ceiling.
Skew never expands the raw checkpoint-inside-certificates containment rule.

After validation and successful checkpoint adoption or successful
service-authorized action, the client atomically persists, with the checkpoint
high-water or action result:

```text
F' = max(F, effective_now)
```

No success is reported unless that floor commit succeeds. Failed checks and
failed actions, including rejection caused by a far-future platform clock, do
not ratchet `F`. If platform UTC later returns within the protected floor's
tolerance and the authority chain is otherwise valid, the client can leave
`clock_untrusted`. If a forward clock allowed a successful action and raised
the floor, recovery is to wait for real time or perform explicit destructive
profile deletion/re-trust while accepting the fresh-client rollback risk;
ordinary repair or re-trust is not a casual clock-reset control.

A fresh/reset client or a stale whole-device restore that lost newer protected
state cannot infer the missing prior clock floor or checkpoint high-water
history. This is the accepted fresh-client limitation, not a rollback-detection
claim. Clock or service-authority failure never disables independently valid
device-local or relationship messaging.

Operators publish one successor by the configured target. A missed target can
recover before expiry. If the predecessor expires first, service-authorized
login/provisioning fails closed until the root issues the exact next sequence
referencing the expired head and clients distribute, validate, and adopt it
when valid. Existing independent messaging continues.

After every root ceremony, operators export the exact semantic cores, proof
wrappers and digests, replay outcomes, lineage head, and retired certificate/
subject-keyset tombstones. An authorized root backup restore reconciles the
complete retained lineage records, not merely the head or sequence. Missing or
conflicting retained state freezes that lineage and requires explicit root
re-trust.

A controlled client backup import monotonically merges the highest compatible
checkpoint, maximum protected clock floor, and union of retired tuples. It
never replaces newer state with older state. This merge does not eliminate the
fresh-client limitation for a stale whole-device snapshot after newer state
was lost.

For the full lifetime of a trusted root lineage, root ceremony storage has no
automatic TTL for exact certificate/checkpoint cores, proofs and digests,
replay outcomes, lineage heads, or retired certificate/keyset tombstones.
Changed `CertificateId` or `CheckpointId` reuse remains conflicting for that
entire lifetime. Clients retain checkpoint high-water, protected floor, and
retired-tuple state until explicit profile deletion/re-trust. Expired exact
artifacts remain retrievable for audit, exact retry, and structural chain
reconstruction, but never regain authority.

This retained-lineage rule concerns service-authority artifacts, not user
message or readable-history retention. Focused timing-policy adversarial review
returned `SHIP`, with no pending or rejected finding.

### Initial provisioning-challenge TTL and operational replay retention

This entire section governs the accepted existing-account enrollment ceremony
whose exact 264-octet issuance core requires a nonzero current DeviceSet head.
Its `ChallengeId`, challenge lease, retry, abort, expiry, drift, and fresh-
ceremony rules do not govern or allocate the fresh-account bootstrap challenger
identity or topology. The fresh-bootstrap path uses the separately accepted
single-candidate topology below and still requires its own exact schema.

The official initial `ProvisioningIdentityPossessionChallenge` TTL is both the
default and client/server ceiling:

```text
T = 600,000 milliseconds = 10 minutes
```

A profile or deployment MAY choose `T_profile` only when checked
`0 < T_profile <= 600,000`. Ordinary
configuration cannot choose a longer value. A longer value requires a
separately reviewed successor trust/security policy and explicit client profile
re-trust. This lifecycle policy allocates no wire field, tag, profile encoding,
service-suite value, negotiation, or backend registry value. The numeric
service suite remains unassigned.

All challenger, issuer, final-CAS, and cleanup decisions use one backend-
private, environment-scoped, linearizable time authority ordered in the same
durable transaction domain as replay and account CAS state. A transaction
locks protected backend floor `BF`, samples trusted backend UTC `WB`, rejects
as `backend_clock_untrusted` when checked `WB + S < BF`, and otherwise sets
`B = max(WB, BF)`. A successful time-sensitive transition atomically persists
`BF' = max(BF, B)` with that transition. Client-supplied time is never an input;
backend/API time remains advisory to clients. Issuance, activation, and cleanup
freeze on backend clock failure. This common floor means a node cannot accept
below a cleanup node's committed time. All backend active checks use checked
`B - S < expires_at`; cleanup uses the same ordered `B` and the cutoffs below.

Before reservation, the challenger authenticates and validates the preliminary
authorization, enrollment request, current head, policy, and exact challenger
capability. Capability validation includes its required policy binding and its
signer's currently authorized service identity/keyset/generation, certificate,
and adopted checkpoint. It then reserves the typed challenge operation and
records `C = B`. It fixes:

```text
expires_at = min(
    checked C + T_profile,
    preliminary_enrollment_authorization_expiry,
    challenger_capability_expiry
)
```

It then constructs and durably persists the exact challenge envelope, exact
issuance proof, and replay identity before delivery.

`C` is backend-private operational metadata, not wire authority or a trusted
`issued_at`. The same `ChallengeId` is never extended or assigned a later
expiry. Overflow, absent enclosing validity, or an empty validity intersection
fails before emission.

Initial client receipt and every later client use sample the accepted
`effective_now = N` and profile skew `S`. Every use requires the first checked
predicate; initial receipt additionally requires the second:

```text
N - S < expires_at
expires_at <= N + T_profile + S    # required on initial receipt
```

Exactly `S` late rejects. A far-future expiry, arithmetic overflow, or failed
predicate rejects without ratcheting the protected clock floor. The initial
remaining-lifetime cap limits what a first observer will accept; because the
core deliberately has no trusted issue time, it proves no original age. With
official `T = 10 minutes` and `S = 5 minutes`, honest issuance may remain
actionable for up to 15 minutes. Recipient-only first-observation evidence
admits a worst-case `T + 2S = 20 minutes`. Ten minutes therefore MUST NOT be
described as an exact exposure ceiling.

Challenge receipt, possession-response acceptance, final activation-proof
issuance, and the final activation CAS each independently recheck this
challenge and every applicable preliminary or final authorization, capability,
head, policy, and expiry/currentness predicate. Final activation authorization
expires no later than both the challenge and preliminary authorization. No
artifact extends another. Request, head, or policy drift requires a fresh
existing-account enrollment ceremony with fresh existing-account operation
identities; no rebase or expiry extension is permitted.

The challenger uses a fenced `reserved_unemitted` lease whose first-slice
backend operational default is `60,000` milliseconds. Reservation atomically
records a fresh fence generation and checked `lease_expires_at = B + 60,000`.
Completion requires the current matching fence, checked
`B < lease_expires_at`, and the exact durably committed still-unemitted
artifact. One linearizable compare-and-set chooses exactly one transition,
`reserved_unemitted -> issued` or, once `B >= lease_expires_at`,
`reserved_unemitted -> aborted_before_emit`. A stale worker cannot commit or
emit. Abort requires a fresh existing-account enrollment challenge identity;
emission before durable exact-artifact commit is forbidden. This lease is
backend operational state and allocates no wire value. Unauthenticated garbage
cannot consume a typed challenge;
edge-abuse controls and observability remain separate account-access and
operational policy.

A possession response may be durably persisted and deduplicated, but it cannot
mutate account state. Only the final activation CAS atomically consumes the
challenge and one-use authorizations and mutates the grant, DeviceSet, security
event, provisioning binding, private reachability state, and terminal result.
A failed CAS mutates no account state, although it may terminalize the attempt.

Android and other intermittently connected clients persist the exact envelope,
proof, and response bytes before sending and retry only those same bytes and
identities. After the active predicate succeeds they compute checked
`usable_remaining = expires_at - (N - S)`. They begin or continue expensive
response or activation work only when `usable_remaining >= 120,000`
milliseconds; equality is permitted. This is liveness advice only and grants
no authority, extends no expiry, and replaces no backend or client hard check.
Otherwise they obtain a fresh existing-account enrollment challenge. A process
restart may
resume the exact persisted attempt only while it remains valid. An offline
pause beyond validity requires a fresh existing-account enrollment challenge. A
protected proposed keyset and enrollment request may be reused only when the
request, head, and policy are unchanged; old artifacts are never re-signed or
granted a later expiry.

Operational replay retention is measured with checked arithmetic from
`expires_at`. Cleanup never occurs before
`mutation_impossible_at = checked expires_at + S` or while a dependent CAS can
still mutate. Every mandatory mutation-impossible and retention deadline is
computed before emission; overflow rejects and emits nothing. An overflow or
invalid deadline discovered during restore freezes the record and retains it
indefinitely pending explicit repair. Nonterminal reserved, issued, and response
states are never
TTL-deleted; they are terminalized first. Ordinary configuration MAY retain
longer but MUST NOT shorten these minima. They apply independently to every
typed `AccountAccessIssuer` and `ProvisioningChallenger` replay record that
participates in the initial enrollment ceremony:

- exact ordinary terminal failure, rejected, expired, stale, and
  `aborted_before_emit` bytes remain through
  `expires_at + 86,400,000` milliseconds, exactly 24 hours;
- exact committed-success authenticated input and output bytes—including every
  request, challenge, proof, response, authorization, CAS input, and stored
  terminal result needed to recognize an exact retry and return that result—
  remain through
  `expires_at + 604,800,000` milliseconds, exactly seven days; and
- every terminal category retains a backend-private, state-dependent compact
  typed tombstone through
  `expires_at + 15,552,000,000` milliseconds, exactly 180 days, binding the
  environment, purpose, operation id, outcome, and explicit tagged-present or
  tagged-absent authenticated-bytes digest, signer tuple, and result digest.
  Success requires all three present; `aborted_before_emit` requires all three
  absent; other outcomes require every value actually constructed or verified
  and an absent result marker when no result exists. These markers allocate no
  wire field or registry value.

Genuine id-reuse, proof-conflict, and quarantine compact tombstones have no
automatic TTL while the account/profile exists. Exact conflicting evidence is
encrypted/private and retained for at least 180 days or until reviewed incident
resolution, whichever is later. Repeated submissions of the same conflict
aggregate; they neither extend retention nor create unbounded rows. These
durations are not message, readable-history, security-event, DeviceSet, or
root-lineage retention policy.

After expiry, an authenticated exact retry may return stored terminal success
only if activation committed while every predicate was valid. That is result
recovery, not new authority: it performs no current-authority revalidation,
side effect, state advance, or second activation. If activation did not commit
by expiry, the attempt terminalizes as expired and requires a fresh full
existing-account enrollment ceremony/operation identity set, subject only to
the unchanged protected
keyset/request reuse rule above.

Full-byte garbage collection requires a protected authoritative time beyond
the applicable horizon, a terminal record, no CAS lease, outbox, dependency,
or exact-result reference, and a compact tombstone durably replicated before
full bytes are dropped. Cleanup never shortens a deadline, and unresolved
conflicts never auto-delete. Sensitive full material is deleted first when
these gates permit it.

Replay ledgers, exact emitted artifacts/results, and authoritative CAS account
state form one backend-private backup/PITR reconciliation unit. Restore uses a
monotonic merge keyed by exact environment, purpose, and operation id:
terminal dominates nonterminal; matching records retain the later deadline and
result; digest or outcome mismatch quarantines; and restored expired
nonterminal state terminalizes. An older backup cannot erase a tombstone,
shorten retention, reopen an operation, lower a floor, or overwrite activation.
Missing live dependency state freezes the ceremony and requires fresh
existing-account enrollment identities. If authoritative account state proves
activation but the success
row is missing, the backend may reconstruct only a non-mutating success
tombstone/reference from the exact DeviceSet and security event; if that proof
is unavailable, provisioning freezes for explicit repair and the id is never
treated as unused. Conversely, a terminal-success row without matching atomic
account, DeviceSet, and security-event commit evidence quarantines and freezes:
it cannot be returned, mutate state, or authorize a fresh existing-account
enrollment ceremony as though unused. Successful recovery therefore requires
bidirectional commit evidence.

Focused challenge/replay adversarial review returned `SHIP`, with no pending or
rejected finding. The SRDS-1 DeviceSet semantic-digest family below closes only
the common DeviceSet digest framing boundary; exact DeviceSet schemas remain
open.

### SRDS-1 DeviceSet semantic-digest family

DeviceSet state and DeviceSet mutation semantic cores use the separate
sigRelay DeviceSet encoding/digest family version 1, `SRDS-1`. Every accepted
canonical DeviceSet semantic core has exactly one digest input:

```text
offset  width  field
0       4      magic: ASCII `SRDS` = 53 52 44 53 hex
4       2      device_set_encoding_id: u16 big-endian = 0x0001
6       2      device_set_frame_type: u16 big-endian = 0x0001
                   DeviceSetSemanticDigestFrame
8       2      core_object_type: u16 big-endian
10      2      core_schema_version: u16 big-endian
12      4      body_length: u32 big-endian = 6 + core_length
16      2      digest_purpose: u16 big-endian
18      4      core_length: u32 big-endian = n
22      n      exact canonical DeviceSet semantic-core bytes
22+n           end
```

The prefix is exactly 16 octets. The body is exactly
`digest_purpose || core_length || core`, and the complete frame is exactly
`22 + n` octets. `DeviceSet semantic digest` is the complete 48-octet SHA-384
output over every exact frame octet. Parsing and construction use checked
arithmetic only. A parser verifies the magic and encoding/frame ids; the
caller-expected object type, schema version, and purpose; equality among
`body_length`, `core_length`, and available bytes; the schema-specific cap
before any attacker-controlled allocation; the schema's canonical core parser;
and absence of trailing bytes.

The frame contains no suite id, authorization proof bytes or proof digest,
signer or actor context, algorithm selector, extension, option, or negotiation.
It does not duplicate environment or account context outside the exact schema
core. Omitting the suite is deliberate: semantic-head identity remains stable
across a separately reviewed migration of the external authorization-proof
suite. This is safe only because the digest is identity, never authority.
Acceptance separately resolves and verifies the complete current-grant or
account-access authorization proof under the caller-expected current suite,
policy, actor, and capability, and retains the exact proof identity beside the
semantic head in CAS, audit, and replay state. A proof under another suite
never silently reauthorizes an existing digest.

SRDS is distinct from suite-bound SRBE relationship/application framing and
from service-authority/evidence-specific SRAE. The three families use separate
registries, newtypes, builders, parsers, and verifier paths. They may share
only low-level strict binary primitives and the SHA-384 implementation. A
future incompatible encoding, hash, or frame-semantics change requires a new
family/version/frame plus an explicit reviewed bridge or migration; existing
bytes are never reinterpreted.

This gate allocates only `device_set_encoding_id = 0x0001` and
`device_set_frame_type = 0x0001` in new, distinct registries. It allocates no
Genesis or Link core object type, schema, digest purpose, mutation-class value,
service value, service suite id, or SRBE value, and accepts no exact Genesis or
Link core layout. `DeviceSetHeadDigest` will be a typed, byte-preserving
projection of a separately validated `DeviceSetGenesis` or `DeviceSetLink`
digest, never an untyped raw-digest alias. The later exact gate accepts the
Genesis tuple/projection; the Link tuple remains open.

`ProvisioningIdentityEnrollmentRequestCore` remains a proposal, not the
completed current-grant enrollment mutation. A later completed enrollment
mutation semantic core is required, with its authority proof outside the
semantic head. At this framing-only gate, the exact
`CapabilitySnapshotDigest`, complete eligible-set commitment,
messaging-capability commitment, and relationship-control-capability commitment
still had to close before Genesis or Link. The later exact capability-state
gate now accepts all four, and the exact Genesis gate below accepts Genesis;
Link remains open. The account-grant verifier dependency is accepted below.
The two-phase AccountId reservation architecture
is accepted below. A
later dependency correction required the reusable provisioning verifier bundle
and account-free initial grant/creation-policy leaves before the compact
`AccountCreationIntentCore`; all three and the exact intent are now accepted
below. Reservation SRAE and fresh-account Genesis/bootstrap activation follow
that compact intent. Enrollment-request
and challenge-envelope constructions follow.
The numeric service suite remains unassigned. Sibling 360/382-octet Genesis/Link,
3,604-octet request, and 1,484-octet envelope proposals, including their object
tags, remain recommendations or revised drafts and are not accepted here.
Focused SRDS-1 adversarial review returned `SHIP`, with no pending or rejected
finding.

### V2 account-grant identity normalization

The first coordinated `v2` cutover uses four distinct typed identifiers for
account-grant authority: `EnvironmentId`, `AccountId`, `GrantId`, and
`GrantAuthorizationKeyId`. Each is exactly one raw 32-octet value. The types
are not interchangeable, and the all-zero value is invalid for every type.

A legacy 16-octet identifier encoded as hex or base64url is never hashed,
padded, widened, decoded into, or otherwise reinterpreted as any of these `v2`
identifiers. Existing development state later receives fresh authenticated
`v2` identities through the coordinated cutover or is reset. There is no
silent identity migration. In particular, an account-bound verifier digest is
constructed only after its real `AccountId` has been allocated; zero, absence,
or a provisional non-account scope cannot stand in for that account id.

For backend grant authority, `grant_generation` starts at `1` and advances
exactly by one whenever the `GrantAuthorizationKeyId`, accepted verifier
profile, or exact canonical verifier bytes change. Capability, enablement or
status, replay, provisioning-binding, and ordinary metadata changes do not
advance it. Disabling a generation is terminal: re-enablement requires fresh
credentials and a fresh generation, with a fresh `GrantId` preferred. A
disabled generation is never made current again.

Earlier symbolic `signer_key_generation` fields that refer to backend grant
authority are this same `grant_generation`; they do not introduce a second
counter. This normalization does not alter service-authority, provisioning,
relationship-control, sender-auth, receive, HPKE, or other unrelated key
generations.

The exact verifier profile and digest framing are now accepted in the SRAA-1
gate below. This normalization itself allocated no digest family, object,
purpose, suite, schema, frame, or other wire value. Focused adversarial recheck
returned `SHIP`, with no pending or rejected finding.

### SRAA-1 account-authority GrantVerifier digest family

Backend grant-verifier identity uses the separate sigRelay account-authority
encoding/digest family version 1, `SRAA-1`. `GrantVerifierCore` is exactly
2,124 octets:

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

Its exact `GrantVerifierDigestFrame` is:

```text
offset  width  field
0       4      magic: ASCII `SRAA` = 53 52 41 41 hex
4       2      account_authority_encoding_id: u16 big-endian = 0x0001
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

`GrantVerifierDigest` is the complete 48-octet SHA-384 output over all exact
2,146 frame octets. Construction and parsing use checked arithmetic, verify
the caller-expected family/frame/object/schema/purpose tuple and every fixed
length, parse the canonical core, and reject any trailing byte. No public-key
component tag is encoded: the object schema and verifier profile already fix
the two unequal-width slots unambiguously.

This gate atomically allocates family-local value `0x0001` in each of seven
distinct registries: `SRAA-1` account-authority encoding,
`GrantVerifierDigestFrame`, `GrantVerifierCore`, that object's schema,
`GrantVerifierDigest`, grant type `UserDevice`, and verifier profile
`StrictEd25519AndMlDsa65`. Repetition of the same numeric value across those
registries implies no equivalence, substitution, or shared dispatch. SRAA uses
separate newtypes, registries, builders, parsers, and verifier paths from SRBE,
SRAE, and SRDS; only strict low-level binary primitives and SHA-384 may be
shared.

`StrictEd25519AndMlDsa65 = 0x0001` fixes only key encoding and component
verification. It requires pure Ed25519 with an exact raw 32-octet public key
and 64-octet signature plus pure FIPS 204 ML-DSA-65 with an exact 1,952-octet
public key and 3,309-octet signature. Both independently generated components
verify, in fixed slots and strict `AND`, the identical caller-validated
canonical TBS with empty algorithm contexts. Ed25519ph, HashML-DSA,
application prehashing, per-component TBS values, fallback, negotiation,
optional components, provider metadata, and component substitution are
forbidden. The profile does not select or define the TBS family, evidence
purpose, proof wrapper, capability, operation authorization, or authorization
suite; each remains an independently caller-expected input to its later gate.

Ed25519 verification rejects invalid, noncanonical, or small-order public keys
and points, noncanonical signatures, and noncanonical scalar encodings. ML-DSA-
65 verification enforces the exact key/signature widths and strict FIPS 204
decoding. Malformed or missing components, mixed profiles, key ids or
generations, unavailable required providers, decode failures, and trailing
bytes fail closed. No provider-native structure or lenient decoder output is a
canonical protocol value.

Every typed identifier in the core is all-zero-invalid.
`grant_generation` is in `1..2^64-1`, increments under the accepted exact
generation rules, and never wraps. One `GrantAuthorizationKeyId` owns one
indivisible pair of independently generated Ed25519 and ML-DSA-65 keys. A
profile, key id, or canonical verifier-byte change requires a fresh key id,
both fresh components, and exactly `grant_generation + 1`; component reuse,
carryover, or partial rotation is forbidden. Legacy Ed25519-only grant state is
never upgraded, widened, or reinterpreted as this profile.

The digest identifies verifier material; it never grants authority. Acceptance
separately verifies the expected environment, account, current enabled grant,
grant type, capability, DeviceSet state/head, replay and counter state,
operation purpose, canonical TBS, and complete proof under the caller-expected
authorization policy. A historical disabled verifier remains audit-only and
never becomes current authority. Verifier lookup requires the caller-expected
environment, account, grant, grant type, authorization-key id, generation,
profile, and verifier digest as one composite context; it never resolves by a
key id, digest, public key, or public-key index alone.

Capabilities, enablement/status, replay and counter state, DeviceSet state,
provisioning bindings, timestamps, signatures, proofs, authorization outcomes,
private-key material, provider metadata, and transport fields are deliberately
excluded from `GrantVerifierCore` and `GrantVerifierDigest`.

This owner-approved gate does not allocate an account-authority TBS family,
proof wrapper, evidence purpose, retry codec, vector/provider-evidence package,
service suite id, or any unrelated SRBE/SRAE/SRDS value. Focused adversarial
recheck returned `SHIP`, with no pending or rejected finding. It also exposes
the dependency closed at the architecture level below: v2 must reserve a real,
authenticated `AccountId` before constructing any account-bound
`GrantVerifierDigest`.

### Two-phase fresh-account AccountId reservation and activation

Fresh-account creation uses a two-phase issuer reservation followed by a
separate final activation. This ceremony applies only when creating a new
account. Existing-account login or device enrollment starts with the already
allocated `AccountId` and remains on the distinct DeviceSet Link branch; it
never requests another account id or converts that enrollment into Genesis.

Before any request is submitted, the client generates and durably persists one
typed, nonzero, raw 32-octet `AccountCreationAttemptId` plus the exact canonical
`AccountCreationIntent` bytes and digest. `AccountCreationAttemptId` is the sole
reservation replay and idempotency identity. There is no second allocation id,
reservation nonce masquerading as an operation id, or untyped alias for it.
The intent contains no `AccountId`, because none exists yet. Its compact exact
core and digest schema follow the reusable provisioning verifier bundle and
account-free initial grant/profile leaves defined by the dependency correction
below. It commits their digests without inventing a provisional account scope.

Only the currently authorized `AccountAccessIssuer` may authorize and sign an
AccountId reservation. It authenticates the creation principal, applies the
exact creation policy and abuse controls, and authorizes the exact attempt and
intent. Under that authorization, the backend and isolated issuer signer use
the owner-approved `PREPARED_BURNED -> SIGNER_ESCROWED ->
ALLOCATED_RELEASE_PENDING -> SIGNER_RELEASE_WITNESSED ->
ISSUED_DELIVERY_ENABLED` fence defined below. The
authoritative allocation ledger first burn-fences one server-CSPRNG-generated,
collision-checked, nonzero, raw 32-octet candidate `AccountId`; the signer then
escrows exactly one proof for the prepared canonical inputs; an allocation
CAS makes the id real but not issued; the signer witnesses that exact commit;
and a later issue CAS enables delivery before any proof export. The backend
cannot independently authorize a reservation, and no fictitious transaction
is assumed to span the allocation store and isolated signer. Candidate
collisions are handled internally and reveal no candidate or collision oracle.
An allocated or pre-
sign burn-fenced id is never recycled, including after reservation expiry,
abandoned creation, reset, restore, failed activation, or an incomplete cross-
domain operation.

While the reservation remains valid, an exact retry under the same
authenticated principal, `AccountCreationAttemptId`, and intent returns the
originally persisted exact proof/result bytes; randomized proof regeneration is
not an equivalent retry. Reuse with a different principal or intent conflicts
and quarantines. A stale issuer/signing attempt, compare-and-set loser, failed
or ambiguous durable commit, partition, or emission-fence loser freezes or
quarantines and emits nothing. Candidate generation and collision retries are
not observable reservation outcomes.

The reservation is intentionally inert. It creates no active account, grant,
alias, DeviceSet head, reachability row, discovery record, challenge authority,
or other account state. It is not a bearer credential and cannot authorize
login, discovery, enrollment, possession challenge issuance, or any mutation.
Reservation state remains backend-private and unobservable outside the
authenticated owner creation flow. The client accepts the allocated id only
after verifying the exact issuer proof and the issuer's current certificate,
checkpoint, environment, role, keyset/generation, freshness, and policy chain.
Only then may it construct the AccountId-bound SRAA-1
`GrantVerifierDigest`.

The reservation proof never authorizes a possession challenge.
`ProvisioningChallenger` never authorizes or executes AccountId allocation. To
issue the later challenge under its separate authority, purpose, and replay
namespace, it requires a separate current typed issuer authorization bound to
the exact reservation/attempt, intent, allocated `AccountId`, and eventual
bootstrap context; the exact authorization schema remains a later gate. The
offline root and backend coordinator cannot independently authorize a
reservation. The backend coordinator may execute the issuer-authorized
allocation transaction, but it cannot return an unsigned or TLS-only
allocation; transport authentication does not substitute for issuer evidence.

Final fresh-account activation uses a distinct typed
`InitialAccountActivationId`, not the reservation attempt id. Its one final
compare-and-set consumes the exact reservation plus the complete final issuer,
challenger, and bootstrap evidence and atomically creates all of the following
or none of them:

- the active account;
- the enabled generation-1 user-device grant and exact SRAA verifier identity;
- DeviceSet Genesis at revision `0`, never a fabricated predecessor or Link;
- the accepted capability snapshot and eligible, messaging, and relationship-
  control commitments;
- the immutable provisioning binding and truthful logged-in readiness state;
- private reachability, the owner-private security event, and the persisted
  exact terminal activation result.

A failed, stale, conflicting, or losing activation creates none of those
objects and does not make the permanent AccountId reservation reusable. The
fresh-account path requires its own separately typed Genesis/bootstrap
authorization branch because the accepted existing-account challenge and Link
flow expects a nonzero current DeviceSet head. No zero, synthetic, provisional,
or self-referential head may be fabricated to reuse that flow.

The reservation validity interval has a 30-minute default and maximum. A
versioned client-approved profile may select only a shorter interval, further
capped by the authenticated creation session and current issuer-authority
validity. The reservation is never extended. After expiry, the same attempt or
stored proof cannot regain authority or continue creation/activation; any
continuation requires a fresh `AccountCreationAttemptId`, fresh intent, and
freshly allocated `AccountId`, while the expired id remains permanently
reserved. Whether an authenticated same-attempt lookup may return a strictly
nonmutating terminal result after expiry remains part of the replay-schema
gate; such a lookup can never extend validity or authorize a mutation. Exact
reservation fields, SRAE object/schema/digest/evidence assignments, boundary-
skew handling, replay retention, garbage collection, backup/restore
reconciliation, and precise expiry behavior remain the reservation-schema gate
unless already fixed by a more general accepted authority rule. This
architecture decision allocates no wire value, SRAE tuple, service suite id, or
exact semantic-core layout.

Client-selected account ids, deterministic derivation, one-step creation, and
unsigned or TLS-only reservation are rejected. Client selection and derivation
permit namespace grinding or couple identity to caller-controlled material;
one-step creation cannot construct and prove the final AccountId-bound verifier
before the id exists; unsigned reservation makes a backend transport response
stand in for account-access authority.

The current v1 `provisionAccount` procedure is not this ceremony: it generates
the account id inside the same transaction that immediately creates the
account, endpoint, grant, alias, and request-inbox state, while its
`clientProvisioningId` is only checked for nonblank input and does not drive a
replay/idempotency lookup. V2 therefore requires the coordinated reset and new
two-phase namespace; the v1 ordering or unused replay field is never
reinterpreted as a conforming reservation.

The reservation architecture retains its focused adversarial `SHIP` result,
with no pending or rejected finding. Its construction order is refined by the
dependency correction below.

### Account-creation intent dependency correction

The pre-account intent is a compact commitment over reusable semantic leaves,
not a monolithic copy of every proposed public verifier. Before its exact schema
may close, M8-019 defines these dependencies in order:

1. `ProvisioningIdentityVerifierBundleCore` in a new provisioning semantic-
   digest family, now fixed below as `SRPV-1`. One indivisible bundle binds
   the exact X-Wing KEM public verifier and immutable KEM public-key profile
   together
   with the exact provisioning-auth Ed25519-plus-ML-DSA-65 public verifier and
   immutable strict-hybrid profile. The same bundle construction is reusable
   by fresh-account creation, existing-account enrollment, possession
   challenges, rotation/recovery, and private package recipients.
2. An account-free initial grant proposal and initial account-creation profile
   in a separate account-creation semantic-digest family, provisionally named
   `SRAC-1`. Together they close the capability template/registry, fresh
   DeviceSet Genesis/prospective-authority boundary, and account-multiplicity
   policy. They exclude credential fields, client slots, private abuse-control
   state, and any field requiring an allocated `AccountId`.
3. Only then the compact unsigned and inert `AccountCreationIntentCore`. At
   this historical dependency checkpoint, its 208-octet target was not yet an
   accepted wire layout:

```text
offset  width  field
0       32     environment_id: typed EnvironmentId
32      32     account_creation_attempt_id: typed AccountCreationAttemptId
64      48     initial_grant_proposal_digest
112     48     provisioning_verifier_bundle_digest
160     48     initial_account_creation_profile_digest
208            end
```

4. The AccountId reservation SRAE schema/tuple/expiry/replay lifecycle, then
   the fresh-account Genesis/bootstrap activation.

The client persists the exact canonical child bytes with the intent and every
validator receives those bytes in the same authenticated attempt/request
context, outside the compact core when necessary. Each validator parses the
exact bytes and locally recomputes and compares every child digest; digest-only
validation and global or external resolver lookup are forbidden. Before any
byte is emitted, the fenced backend atomically persists the validated child
bytes with the attempt/reservation replay state. This gate leaves the exact
transport/container schema open. The unsigned intent and every child digest
are proposal identity only: none grants authority or proves private-key
possession. Later typed issuer/challenger/bootstrap evidence must prove
possession and authorize the relevant operation independently.

Operational protocol, request-inbox, prekey, reachability, alias, endpoint,
credential/client-slot, and private abuse-control material is created only
after AccountId readiness or final activation as its owning contract requires;
it is not smuggled into these pre-account leaves. An expired or abandoned
attempt is never refreshed in place. Any continuation regenerates every
identifier, key identifier, initial-generation tuple, and public/private keyset
carried by either child leaf, including a fresh `AccountCreationAttemptId`,
fresh allocated `AccountId`, fresh grant hybrid keyset, and fresh provisioning
HPKE/auth keysets. No proposal, bundle, grant, provisioning, or other child
identity is reused across abandoned attempts or accounts, avoiding a stable
correlation handle.

The approximately 5.6 KiB monolithic-intent alternative is rejected because it
duplicates reusable verifier material, couples unrelated lifecycles, and makes
later account-creation objects needlessly large. This historical dependency-
order decision allocated no family, object, schema, profile, purpose, frame,
or service-suite numeric value and did not itself lock either the candidate
bundle layout or the 208-octet target layout. Independent adversarial review
returned `REVISE` with two major
findings: child resolution had been client-local rather than validator-complete,
and the fresh-retry rule did not cover every child identity/generation/key.
Both are handled above; the same independent reviewer returned `SHIP`, with no
pending or rejected finding.

### SRPV-1 provisioning-verifier bundle

The project owner accepted the exact reusable provisioning-verifier leaf in a distinct
`SRPV-1` semantic-digest family. Its canonical core is exactly 3,356 octets:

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

Its exact semantic-digest frame is:

```text
offset  width  field
0       4      magic: ASCII `SRPV` = 53 52 50 56 hex
4       2      provisioning_encoding_id: u16 big-endian = 0x0001 SRPV-1
6       2      provisioning_frame_type: u16 big-endian = 0x0001
                   ProvisioningIdentityVerifierBundleDigestFrame
8       2      core_object_type: u16 big-endian = 0x0001
                   ProvisioningIdentityVerifierBundleCore
10      2      core_schema_version: u16 big-endian = 0x0001
12      4      body_length: u32 big-endian = 3,362
16      2      digest_purpose: u16 big-endian = 0x0001
                   ProvisioningIdentityVerifierBundleDigest
18      4      core_length: u32 big-endian = 3,356
22      3356   exact canonical ProvisioningIdentityVerifierBundleCore bytes
3378           end
```

`ProvisioningIdentityVerifierBundleDigest` is full 48-octet SHA-384 over all
exact 3,378 frame octets. Checked construction and parsing verify the complete
caller-expected family/frame/object/schema/purpose tuple, fixed body/core/
available lengths, canonical core, checked arithmetic, and absence of trailing
bytes.

This gate atomically assigns family-local `0x0001` to seven distinct
registries: the SRPV-1 encoding, semantic-digest frame, bundle-core object,
bundle-core schema, bundle-digest purpose, X-Wing KEM public-key profile, and
strict-hybrid provisioning-auth verifier profile. Repeated values across those
registries imply no equivalence or dispatch compatibility. SRPV has distinct
newtypes, registries, builders, parsers, and verifier paths from SRBE, SRAE,
SRAA, and SRDS.

The `0x0001` X-Wing KEM public-key profile pins the exact
`draft-ietf-hpke-pq-05` tag at commit
`6433c8fce0b8b749dfc86c1095081a88698ccfab`, including the
`MLKEM768-X25519` mapping in section 4 and KEM id `0x647a`, plus the normative
X-Wing construction in `draft-irtf-cfrg-concrete-hybrid-kems-03` section 4.2.
Its exact 1,216-octet public-key encoding is:

```text
offset  width  component
0       1184   ML-KEM-768 encapsulation key
1184    32     X25519 public u-coordinate
1216           end
```

The exact revisions, component order, widths, key-generation algorithm,
encoding, and validation rules are immutable. The 1,184-octet `pk_M` receives the FIPS 203
section 7.2 encapsulation-key check and rejects on failure. Parse/re-encode must
preserve its exact bytes. The 32-octet `pk_X` parser interprets the exact
little-endian u-coordinate without RFC 7748 high-bit masking or reduction and
requires `u < p = 2^255 - 19`. It rejects a low-order coordinate, defined here
as any canonical `u` for which X25519 with fixed test scalar
`09 || 00^31` returns 32 zero octets. Rejected input is never provider-
normalized, and this public-key canonicality test is separate from later
operational KEM shared-secret checks.

Pinned `GenerateKeyPair` expands one fresh 32-octet X-Wing decapsulation seed
to derive both component keypairs and serializes `pk_M || pk_X`. The complete
X-Wing keypair is generated independently from the provisioning-auth hybrid
keyset; its inner ML-KEM and X25519 components are never separately generated,
rotated, substituted, or reused. Any specification revision, mapping, component codec,
ordering, width, `GenerateKeyPair`, or rejection-rule change requires a new KEM
public-key profile id. This profile selects the draft-pinned KEM public-key
generation, encoding, and validation rules; it is not a complete HPKE suite.
It does not select HPKE mode, KDF, AEAD,
`info`, AAD, envelope framing, operational purpose, or a service suite. Base
mode, HKDF, ChaCha20-Poly1305, and all application bindings remain for the
later complete suite gate.

The `0x0001` provisioning-auth verifier profile pins one independently
generated Ed25519 plus ML-DSA-65 keyset. Pure Ed25519 with a raw 32-octet public
key and pure FIPS 204 ML-DSA-65 with a 1,952-octet public key verify the same
caller-selected, caller-validated canonical TBS with empty contexts in fixed
slots and strict `AND`. Ed25519ph, HashML-DSA, application prehash, per-
component TBS values, fallback, negotiation, optional components, provider
metadata, and substitution are forbidden. Ed25519 validation rejects invalid,
noncanonical, or small-order public keys and points, noncanonical signatures,
and noncanonical scalar encodings. ML-DSA uses exact widths and strict FIPS 204
decoding. Missing
providers, malformed or decode-failing input, mixed profiles/ids/generations,
or trailing bytes reject. The profile selects verifier encoding and component
verification only; it selects no TBS family, proof wrapper, signer authority,
evidence purpose, or application suite.

Every core identifier is all-zero-invalid. The initial binding revision and
both key generations are `1`; revisions and generations occupy
`1..2^64-1` and never wrap. A fresh provisioning identity begins at binding
revision `1`, and its two initial key ids begin at generation `1`; generation
`1` may recur under another fresh identity lineage. A successor advances
`identity_binding_revision` by exactly one and rotates at least one complete
key family. A carried family retains its exact profile, id, generation, and
canonical public bytes. A rotated family receives a fresh id, fresh independent
key material, and exactly its predecessor generation plus one. Within either
family, a profile, id, generation, or canonical-byte change is a complete
rotation. Partial X-Wing component rotation, partial auth-component rotation,
cross-revision mixing, component reuse after rotation, fallback, retired-tuple
reactivation, and ambiguous carry-forward reject.

Reusability belongs to this schema, not to an instance. No complete
`(provisioning identity id, revision)` tuple, bundle instance/digest,
`(key id or keyset id, generation, profile, canonical public bytes)` tuple,
fingerprint, or key material is reused across account-creation attempts or
accounts.
Fresh creation, existing-account enrollment, possession challenges, rotation/
recovery, and private package recipients may all consume this construction,
but each operation must authenticate the exact expected binding and lifecycle
context independently.

Because the account- and attempt-free core cannot enforce that uniqueness by
itself, a producer maintains protected local never-reuse state for values it
generated. The authoritative accepting backend maintains environment-private
indexes and permanent retired-tuple tombstones across attempts and accounts for
the provisioning identity id; exact canonical HPKE key bytes with key id; exact
canonical auth-pair bytes with keyset id; and exact bundle bytes/digest with
revision. An internal index may instead use a family-local, domain-separated
SHA-384 fingerprint over those exact canonical bytes only when any collision is
confirmed against the exact bytes; such a fingerprint is never protocol
identity. Ordinary clients verify only authenticated lineage visible to them
and do not maintain a global cross-account index.

An exact same-attempt byte retry may return only the atomically persisted exact
bundle/result. Reuse under another attempt or account, changed reuse, index
collision, or an incomplete index/tombstone view conflicts and quarantines.
Tombstones survive abandonment, expiry, backup/restore reconciliation, and
ordinary garbage collection and prevent reactivation. A successor is permitted
only in the same authenticated identity/account lineage: the provisioning
identity id stays fixed; a carried tuple repeats only its exact immediate
predecessor; and every rotated id, canonical key bytes/fingerprint, and key
tuple is environment-globally fresh.

The digest is only semantic verifier-bundle identity. It grants no account,
grant, DeviceSet, capability, enrollment, package-recipient, HPKE, signing, or
other authority and proves neither private-key possession nor successful
binding. Complete authenticated bindings and later typed possession/
authorization evidence remain mandatory. AccountId, creation-attempt id,
grant/capability/DeviceSet state, proof/signature bytes, private keys, provider
metadata, transport fields, timestamps, and replay/outcome state are excluded.
No complete HPKE/application suite, service suite id, evidence purpose, proof
frame, or operation schema is allocated by this gate.

Owner approval is recorded. Focused independent reviews returned `SHIP`, with
no pending or rejected findings. The immutable capability-registry assignment/
commitment and exact account-free `SRAC-1` initial-grant-proposal and initial-
account-creation-profile leaves are now accepted below. In this historical gate
context, the compact intent still followed those leaves; it is now accepted
below. At this historical checkpoint, reservation SRAE and fresh-account
Genesis/bootstrap activation followed.

### Immutable capability registry and fresh-account multiplicity

SRAC numeric allocation is blocked until its capability vocabulary is fixed by
an immutable, client-pinned registry. The accepted first-slice registry
contains exactly:

- `account.alias.default.regenerate`;
- `device.provisioning.enroll`;
- `device_set_management`;
- `messaging_participation`; and
- `relationship_control`.

Every registry entry has one canonical numeric capability id. This prerequisite
did not allocate those ids; the exact assignment and commitment are accepted in
the following section. Capability manifests contain only those numeric ids,
strictly increasing and unique. The names above are normative review labels;
they are not a second wire representation or a backend-controlled name-to-id
mapping.

The complete registry and its eventual exact commitment are immutable and
locally pinned by every accepting client. The backend cannot reinterpret an
id, change its meaning, substitute aliases, use wildcard semantics, accept an
unknown id through fallback, or require network-only resolution to learn what
an authenticated manifest means. Unknown ids, unsorted or duplicate entries,
missing local registry state, and any mismatch with the pinned registry or
commitment fail closed. A later capability or semantic change requires a
separately reviewed successor registry/profile and explicit client acceptance;
an existing id is never repurposed.

`device.provisioning.enroll` is the v2 replacement for legacy add-device
authority. `device_set_management` subsumes trusted-device disable and private-
inventory operations. The five-entry first slice does not include or imply
account-credential recovery, readable-history recovery/access, account
deletion, remote wipe, debug or inspection authority, controller/external-
action powers, or any new standalone recovery capability. The already accepted
`explicit_lost_signer_recovery` operation remains under
`device_set_management`. This capability-registry prerequisite assigns no other
recovery flow, authority rule, or capability name to these five capabilities;
all previously accepted, open, or deferred recovery statuses remain unchanged.
This decision creates no new recovery capability and broadens no recovery
authority.

The initial account-creation profile fixes account multiplicity to
`FreshDistinctAccount`. The reservation commit permanently allocates and makes
real one fresh `AccountId`; successful activation creates one new independent
account under that already allocated id. The creation ceremony never looks up,
merges with, adopts, or reuses an existing account. Reset remains local-only.
After deleting local state, a user may later create another independent
account, but reset does not delete, recover, merge, or reopen the prior account.

Capability manifests and account-creation profiles may be reusable immutable
policy constants. Grant ids, grant authorization keysets, provisioning
identities and keysets, and proposal instances remain fresh per creation
attempt under the accepted abandonment/retry rule. Reuse of policy bytes never
permits cross-attempt or cross-account reuse of identity or key material.

This accepted boundary itself assigned no capability id, registry-commitment
digest or schema, SRAC encoding/frame/object/schema/profile/purpose value, SRAC
leaf layout, wire field, or service suite. Those assignments and layouts were
accepted atomically in the following gate. In this historical boundary context,
the compact intent was still a later gate; it is now accepted below. The
reservation SRAE and fresh-account Genesis/bootstrap activation gates still
followed at this historical checkpoint.

Focused independent protocol/security and cross-document consistency reviews
returned `SHIP`. All findings are handled; none is pending or rejected.

### SRAC-1 capability registry and initial account-creation leaves

The project owner accepted this exact construction on 2026-07-20. Account-creation
semantic leaves use the separate sigRelay account-creation semantic-digest
family version 1, `SRAC-1`. Every accepted canonical SRAC semantic core has
exactly one digest input:

```text
offset  width  field
0       4      magic: ASCII `SRAC` = 53 52 41 43 hex
4       2      account_creation_encoding_id: u16 big-endian = 0x0001 SRAC-1
6       2      account_creation_frame_type: u16 big-endian = 0x0001
                   AccountCreationSemanticDigestFrame
8       2      core_object_type: u16 big-endian
10      2      core_schema_version: u16 big-endian = 0x0001
12      4      body_length: u32 big-endian = 6 + core_length
16      2      digest_purpose: u16 big-endian
18      4      core_length: u32 big-endian = n
22      n      exact canonical account-creation semantic-core bytes
22+n           end
```

The prefix is 16 octets, the body is exactly
`digest_purpose || core_length || core`, and the complete frame is exactly
`22 + n` octets. The semantic digest is the complete 48-octet SHA-384 output
over every exact frame octet. Construction and parsing use checked arithmetic.
A parser verifies the magic and encoding/frame ids; caller-expected object,
schema, and purpose; equality among body length, core length, and available
bytes; the schema cap before attacker-controlled allocation; the canonical
core; and no trailing bytes.

The gate atomically assigns the family-local encoding and common frame values
above, plus these object and purpose values in dependency order:

- `0x0001`: `CapabilityRegistryCore` and
  `CapabilityRegistryCommitment`;
- `0x0002`: `InitialGrantProposalCore` and
  `InitialGrantProposalDigest`; and
- `0x0003`: `InitialAccountCreationProfileCore` and
  `InitialAccountCreationProfileDigest`.

Each object's schema version is independently `0x0001`. Equal numbers across
the encoding, frame, object, schema, purpose, capability, profile, grant-type,
or policy registries imply no equivalence or shared dispatch. SRAC has distinct
newtypes, registries, builders, parsers, and verifier paths from SRBE, SRAE,
SRAA, SRDS, and SRPV; only strict low-level binary primitives and SHA-384 may
be shared.

`CapabilityRegistryCore` is exactly 14 octets and contains no textual names:

```text
offset  width  field
0       2      capability_registry_profile_id: u16 big-endian = 0x0001
2       2      capability_count: u16 big-endian = 5
4       2      capability_id[0] = 0x0001
6       2      capability_id[1] = 0x0002
8       2      capability_id[2] = 0x0003
10      2      capability_id[3] = 0x0004
12      2      capability_id[4] = 0x0005
14             end
```

The immutable capability-id assignment is:

- `0x0001` = `account.alias.default.regenerate`;
- `0x0002` = `device.provisioning.enroll`;
- `0x0003` = `device_set_management`;
- `0x0004` = `messaging_participation`; and
- `0x0005` = `relationship_control`.

The exact registry digest frame is 36 octets: object `0x0001`, schema
`0x0001`, body length `20`, purpose `0x0001`, core length `14`, followed by
the exact core above. Its complete canonical bytes are:

```text
5352414300010001000100010000001400010000000e0001000500010002000300040005
```

`CapabilityRegistryCommitment` is the complete SHA-384 digest:

```text
0cbbb2f5db48990a14bd4cd46978281fa147cfea749fb8ec4c944aebbfb4a474560661db173ad8a2c0d1dbe24a7854af
```

Clients pin the exact core, frame, assignment, and commitment. Names remain
specification vocabulary only and never appear as alternative runtime wire
strings. Any count other than five, profile other than `0x0001`, unknown id,
different order or meaning, duplicate, trailing byte, or commitment mismatch
fails closed.

`InitialGrantProposalCore` is exactly 2,152 octets:

```text
offset  width  field
0       32     environment_id: typed EnvironmentId
32      32     grant_id: typed GrantId
64      2      grant_type: u16 big-endian = 0x0001 UserDevice
66      32     grant_authorization_key_id: typed GrantAuthorizationKeyId
98      8      grant_generation: u64 big-endian = 1
106     2      grant_verifier_profile_id: u16 big-endian = 0x0001
                   StrictEd25519AndMlDsa65
108     32     ed25519_public_key: raw 32-octet encoding
140     1952   ml_dsa_65_public_key: raw 1,952-octet encoding
2092    48     capability_registry_commitment
2140    2      capability_manifest_count: u16 big-endian = 5
2142    2      capability_id[0] = 0x0001
2144    2      capability_id[1] = 0x0002
2146    2      capability_id[2] = 0x0003
2148    2      capability_id[3] = 0x0004
2150    2      capability_id[4] = 0x0005
2152           end
```

Its digest frame is exactly 2,174 octets: object `0x0002`, schema `0x0001`,
body length `2,158 = 6 + 2,152`, purpose `0x0002`, core length `2,152`, and the
exact core. The environment and every typed id are nonzero and must match the
caller-expected parent context. The grant and authorization keyset are fresh
for this creation attempt. The generation-1 verifier must pass the complete
SRAA-1 strict Ed25519-plus-ML-DSA-65 public-key validation rules. The registry
commitment must equal the exact pinned value above, and the manifest is exactly
the sorted unique list `[0x0001, 0x0002, 0x0003, 0x0004, 0x0005]`; no subset,
superset, duplicate, option, or alternate ordering is accepted.

The proposal contains no `AccountId`, credential, account-access proof,
DeviceSet state/head, provisioning verifier, recovery authority, private key,
signature, timestamp, transport field, or post-account object. It has no
separate proposal or attempt id. Its parent `AccountCreationIntentCore` binds
the typed `AccountCreationAttemptId` and exact
`InitialGrantProposalDigest`; the exact child bytes accompany that parent in
the authenticated attempt context and are parsed and recomputed locally.
Digest-only or resolver-based acceptance is forbidden.

After a real `AccountId` is reserved and its issuer proof is verified, the
client constructs a fresh typed SRAA-1 `GrantVerifierCore` from the validated
SRAC fields by inserting the allocated typed `AccountId` into the SRAA schema.
It does not cast, splice, reinterpret, or hash SRAC bytes into SRAA bytes. The
capability registry commitment and manifest remain separate activation inputs
and do not enter `GrantVerifierCore`. The resulting SRAA digest is verifier
identity only and still grants no authority.

`InitialAccountCreationProfileCore` is exactly 96 octets:

```text
offset  width  field
0       32     environment_id: typed EnvironmentId
32      48     capability_registry_commitment
80      2      account_multiplicity_profile_id: u16 big-endian = 0x0001
                   FreshDistinctAccount
82      2      initial_device_set_profile_id: u16 big-endian = 0x0001
                   FreshGenesisFromActivatedInitialGrant
84      2      initial_grant_boundary_profile_id: u16 big-endian = 0x0001
                   ProspectiveFromActivation
86      2      eligible_capability_selector_count: u16 big-endian = 2
88      2      eligible_capability_id[0] = 0x0004
90      2      eligible_capability_id[1] = 0x0005
92      2      messaging_capability_id = 0x0004
94      2      relationship_control_capability_id = 0x0005
96             end
```

Its digest frame is exactly 118 octets: object `0x0003`, schema `0x0001`, body
length `102 = 6 + 96`, purpose `0x0003`, core length `96`, and the exact core.
The environment is nonzero and matches the parent intent, grant proposal, and
provisioning bundle. The registry commitment must equal the pinned value.
Every profile id is exactly `0x0001`. The eligible selector is exactly the
sorted unique list `[0x0004, 0x0005]`, meaning messaging participation **or**
relationship control makes an enabled grant eligible. Messaging and
relationship control remain distinct later capability commitments; this
selector does not merge them or imply one from the other.

`FreshDistinctAccount` preserves the accepted no-lookup/no-merge semantics.
`FreshGenesisFromActivatedInitialGrant` permits DeviceSet Genesis only through
the later successful atomic activation and never through reservation alone.
`ProspectiveFromActivation` gives the initial grant and its capabilities no
pre-activation or retrospective authority. The profile is immutable reusable
policy identity, not an account, grant, proof, capability snapshot, or
activation.

The accepting backend atomically claims and persists the exact parent intent
and exact validated child bytes before any reservation emission. An exact
same-attempt retry returns only the persisted exact bytes. The grant proposal's
grant id, key id, canonical verifier bytes, complete core, and digest are
permanently indexed or tombstoned against changed or cross-attempt/account
reuse; abandonment, expiry, garbage collection, and backup/restore do not
release them. The registry and creation profile are deliberately reusable
immutable policy constants, but that reuse never permits proposal, grant,
provisioning identity, or key-material reuse.

Capability id `0x0003` does not create new recovery power. The already accepted
`explicit_lost_signer_recovery` operation remains under
`device_set_management`; account-credential recovery, readable-history
recovery/access, a standalone recovery capability, and every other previously
excluded or deferred authority remain excluded. The all-five initial manifest
does not silently allocate a recovery flow or broaden a grant beyond operations
separately authorized by their own accepted contracts.

This gate deliberately allocates no account-authority TBS/proof/evidence or
retry codec, capability-snapshot/eligible-set/messaging/control commitment,
DeviceSet Genesis/Link object, AccountId reservation or activation object,
HPKE/application or service suite, service evidence, recovery factor/policy,
transport container, or implementation vector. At this leaf gate, the next
owner gate was the exact compact 208-octet `AccountCreationIntentCore` and its
SRAC digest tuple, which is accepted immediately below. Reservation SRAE and
fresh-account Genesis/bootstrap activation follow in the accepted order.

### SRAC-1 AccountCreationIntent

The project owner accepted this exact construction on 2026-07-20. The unsigned,
inert `AccountCreationIntentCore` is exactly 208 octets:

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

The exact SRAC tuple is object `0x0004 AccountCreationIntentCore`, schema
`0x0001`, and digest purpose `0x0004 AccountCreationIntentDigest`, under the
accepted SRAC-1 encoding and common semantic-digest frame `0x0001`. Its body
is exactly 214 octets (`6 + 208`) and its complete frame is exactly 230 octets
(`22 + 208`). The fixed 22-octet frame header is:

```text
535241430001000100040001000000d60004000000d0
```

`AccountCreationIntentDigest` is the complete 48-octet SHA-384 output over all
230 exact frame octets. Construction and parsing use checked arithmetic and
require the caller-expected SRAC encoding/frame/object/schema/purpose tuple,
the exact body/core/available lengths, canonical core bytes, and no trailing
byte. Both identifiers are typed and nonzero. The core environment must equal
the caller-expected environment and the environment parsed from every child.

Exactly one canonical child artifact for each role accompanies the intent in
the same authenticated creation context, outside the compact core. Validators
require these three non-interchangeable child tuples:

- `InitialGrantProposalDigest`: SRAC object/schema/purpose
  `0x0002 / 0x0001 / 0x0002`;
- `ProvisioningIdentityVerifierBundleDigest`: SRPV
  object/schema/purpose `0x0001 / 0x0001 / 0x0001`; and
- `InitialAccountCreationProfileDigest`: SRAC object/schema/purpose
  `0x0003 / 0x0001 / 0x0003`.

Each validator strictly parses each exact child artifact under its own family
and caller-expected tuple, validates the canonical child core and same
environment, locally recomputes the full SHA-384 semantic digest, and compares
that typed digest to the corresponding intent slot. A raw 48-octet digest,
wrong-family or wrong-role artifact, absent or duplicate role, global/external
resolver, key/digest lookup, or digest-only acceptance fails closed. Equal
numeric values in SRAC and SRPV registries confer no equivalence.

Before submission, the client durably persists the exact intent and one exact
child artifact per role. Before any reservation byte is emitted, the fenced
backend validates and binds the authenticated principal, environment, attempt
id, exact intent frame/core/digest, and exact child artifacts/digests in the
authoritative `PREPARED_BURNED` candidate record described below; preparation
does not allocate the candidate. While the attempt is
live, exact retry requires the identical principal, environment, typed
`AccountCreationAttemptId`, intent bytes, and child bytes and returns only the
persisted exact result. Any changed, missing, additional, cross-role, cross-
attempt, or cross-account reuse conflicts and quarantines; a stale validation/
signing attempt, compare-and-set loser, failed or ambiguous durable commit, or
emission-fence loser freezes or quarantines and emits nothing.

Expiry or abandonment is terminal. Continuation requires a fresh
`AccountCreationAttemptId`, fresh intent, fresh grant/provisioning identifier/
generation tuples, and fresh grant and provisioning public/private keysets.
The accepted permanent indexes/tombstones for grant proposal,
provisioning identity, verifier tuple, canonical child bytes, and digests
survive expiry, abandonment, garbage collection, and restore; immutable
registry/profile policy constants alone may be reused. Exact terminal-result
lookup after expiry remains part of the reservation replay-schema gate and can
never extend validity or restore authority.

The intent contains no `AccountId`, proof, signature, private key, credential,
possession evidence, issuer/challenger/bootstrap authorization, expiry,
reservation result, DeviceSet state, capability state, activation state, or
transport metadata. It creates no account or other active state, grants no
authority, proves no possession, and cannot authorize reservation, challenge,
login, discovery, enrollment, activation, or mutation. All authority and
possession remain in separately typed later evidence over the accepted
context.

This gate allocates no AccountId reservation SRAE object/schema/digest/evidence
purpose, service suite, account-authority TBS/proof/retry codec, DeviceSet
Genesis/Link or capability-commitment object, activation object, recovery
policy, vector, or implementation schema. The representation that carries the
intent and its three child artifacts is also deliberately unallocated: exact
transport/container field names, encoding, ordering, size limits, and API
placement remain a later gate and cannot replace the authenticated semantic
validation above. The reservation SRAE core and atomic tuple remain later
gates. The atomic isolated-signer/allocation fence and structural result-
carrier boundary are accepted below. Next allocate the exact result frame,
reservation core, and atomic tuple; then close TTL, boundary/skew, replay,
retention, garbage-collection, restore, and terminal-result behavior. Fresh-
account Genesis/bootstrap activation follows.

### Backend-private fresh-account creation-principal binding

The project owner accepted this privacy boundary on 2026-07-20. The authenticated
fresh-account creation principal, session, policy decision, and abuse-control
binding remain encrypted or opaque backend-private replay/custody state. They
are neither portable protocol semantics nor fields or commitments in the
reservation semantic core or issuer proof. The backend uses that private
binding only to enforce same-principal equality for authorized exact-result
recovery and related server-side policy; a client or verifier is never asked
to accept an opaque principal-derived digest that it cannot independently
interpret and verify.

The portable reservation proof claim is limited to the current
`AccountAccessIssuer` authorizing the exact environment, creation attempt,
accepted intent, allocated `AccountId`, and expiry under its separately
verified current authority. It does not attest a portable user identity,
credential, session, abuse-policy result, or account control. Fresh-account
control derives later from possession of the intent-bound grant and
provisioning private keys plus successful atomic activation, not from the
creation principal or reservation proof alone.

The private principal-equality binding is retained only while same-principal
exact-result recovery or dependent activation is supported. After the full
reservation/activation result is garbage-collected, that binding is deleted.
Permanent attempt, intent, child-artifact, and allocated-`AccountId`
indexes/tombstones still reject reuse across expiry, abandonment, garbage
collection, and restore, but retain no principal-derived token.

If a future design requires client-verifiable principal or creation-policy
attestation, it must introduce a separately privacy-reviewed
`FreshAccountCreationAuthorizationCore` and typed digest through a new owner
gate. It may not insert an opaque or unverifiable digest into this reservation.

The 120-octet reservation-core direction remains a proposal after this choice;
no exact core length/layout, SRAE object/schema/digest/evidence tuple, proof
wrapper, or result carrier is accepted or allocated by this privacy choice.
The atomic isolated-signer/allocation fence and structural result carrier are
accepted immediately below. Exact result-frame, core, and tuple allocation is
next, followed by TTL, replay/retention/GC, restore reconciliation, and
terminal-result behavior. The current reservation-construction design review
remains `REVISE` pending those owner choices; the earlier architecture-only
`SHIP` result does not close them.

### AccountId reservation prepare-sign-finalize durability fence

The project owner accepted this two-durability-domain fence on 2026-07-20. It replaces
unsafe shorthand that the isolated signer signs and the backend then
"atomically commits" everything. The allocation ledger and isolated signer
journal are independent durability domains; the protocol assumes no
transaction spanning both.

The authoritative allocation ledger begins with one linearizable prepare
compare-and-set. The prepared record binds the exact environment, creation
attempt, accepted intent and its exact child artifacts, candidate reservation
core and TBS, operation generation, allocation-store generation, fence
generation, and the pinned current `AccountAccessIssuer` role, keyset, signer
generation, certificate, and checkpoint tuple. The prepare chooses exactly one
CSPRNG-generated, collision-checked, nonzero `AccountId` and inserts its
permanent no-reuse candidate-burn entry before any signing request. This burn
is backend safety state only: it is not yet a portable allocation, creates no
account, and does not make the candidate real to a client.

The isolated signer independently verifies the canonical prepared state,
every bound input, its pinned authority tuple, and the current operation/store/
fence generations. It durably appends exactly one canonical proof wrapper,
proof digest, and sealed export state to its signer journal. A signer-side exact
retry reuses only the same sealed escrow record/handle within the signer
boundary and never exposes proof bytes before `ISSUED_DELIVERY_ENABLED`; it
never regenerates a randomized equivalent. Any
input mismatch, stale authority, stale generation, or stale fence quarantines
the operation. The signer journal stores no principal-derived durable value.

The exact accepted state sequence is:

```text
PREPARED_BURNED
  -> SIGNER_ESCROWED
  -> ALLOCATED_RELEASE_PENDING
  -> SIGNER_RELEASE_WITNESSED
  -> ISSUED_DELIVERY_ENABLED
```

The prepare CAS creates `PREPARED_BURNED`; durable signer escrow advances only
the exact matching operation to `SIGNER_ESCROWED`. A linearizable
allocation-ledger CAS revalidates every prepared binding and currentness
predicate, promotes the candidate burn to permanently allocated at the sole
instant the `AccountId` becomes real, stores exact proof/result identity and
replay state, and enters `ALLOCATED_RELEASE_PENDING`. That state is explicitly
not issued, its outbox is disabled, and no proof is deliverable.

From `ALLOCATED_RELEASE_PENDING`, the signer independently confirms the exact
allocation commit plus current authority and operation/store/fence generations
by authenticated linearizable read or an equally strong commit witness. It
then durably records a backend-private release witness bound to the operation,
proof digest, allocation-commit identity, authority tuple, and generations and
advances the exact operation to `SIGNER_RELEASE_WITNESSED`. This witness is
backend safety state, not result-carrier or portable-proof semantics.

A later linearizable issue CAS revalidates the exact release witness and every
currentness predicate, enters `ISSUED_DELIVERY_ENABLED`, and arms the exact
outbox. Only after the signer independently observes that exact issued state
may it export its one canonical wrapper. Ordinary request and egress workers
never see raw proof bytes earlier. A pre-issue retry emits no proof; a post-
issue exact retry redelivers the identical stored result. Final activation
requires both the exact wrapper and its exact matching
`ISSUED_DELIVERY_ENABLED` backend record, so a leaked, restored, or signer-only
wrapper cannot activate an account by itself.

A crash, partition, timeout, ambiguous absence, rollback, or cross-domain
mismatch freezes the operation. It never causes re-signing, successor-
generation substitution, candidate reuse, or automatic newest-wins repair. If
the pinned authority or store fence changes before
`ISSUED_DELIVERY_ENABLED`, the operation is stranded without emission and its
candidate remains burned; continuation requires a fresh attempt and fresh
`AccountId`. After issue, exact retry uses only the pinned exact issued record;
it never substitutes newly current authority or generations.

Backup and restore reconcile the allocation ledger, signer journal, issued
state, and outbox in both directions. Exact forward repair is allowed only
from complete matching evidence for the same prepared operation, proof escrow
and digest, allocation commit, signer release witness, issue commit, authority
tuple, and generations. `ALLOCATED_RELEASE_PENDING` can never be repair-
promoted without its exact signer release witness. Any missing or conflicting
evidence quarantines. Permanent candidate burns, allocated-id tombstones, and operation
tombstones, and monotonic generation/high-water state survive point-in-time
restore. Operator repair is forward-only, dual-controlled, and audited; it
cannot authorize reuse or synthesize a replacement proof.

This fence prevents service crashes or restore ambiguity from turning one
prepared operation into multiple usable issuer proofs or a reused id. It does
not prevent an authorized user from grinding across fresh attempts; backend-
private abuse policy limits that behavior, and no absolute anti-grinding claim
is made.

This gate allocates no reservation-core length or layout, SRAE object/schema/
digest/evidence tuple, result-carrier numeric representation, TTL, clock-skew or
retention value, service suite, or implementation technology. The proposed
120-octet core remains unaccepted and unallocated. Focused post-edit privacy/
security, adversarial state-machine, and cross-document consistency reviews
returned `SHIP`. All findings are handled; none is pending or rejected. The
broader reservation-construction review remains `REVISE` pending its remaining
owner choices. The structural first-delivery/result-carrier boundary is
accepted immediately below; its exact frame/core/tuple allocation is next.
TTL, boundary/skew, replay, retention, garbage collection, restore details,
and terminal-result behavior follow, then fresh-account Genesis/bootstrap
activation.

### AccountId reservation result-carrier structure

The project owner accepted this structural boundary on 2026-07-20. Exactly one
dedicated, schema-owned, non-universal SRAE `AccountIdReservationResult` frame
is the portable first-delivery and retry artifact. Its body contains, in this
fixed order, exactly the raw canonical `AccountIdReservationCore` followed by
exactly one inline complete `ServiceAuthorityProof`. Both components are
mandatory and all-or-nothing. There is no absent component, duplicate, list,
reference, mode, discriminator, extension, trailing field, or top-level
digest.

This frame is protocol result syntax, independent of HTTP, JSON, API transport,
routing, and acknowledgements. It is not a generic concatenation rule, typed-
pair alternative, reusable universal carrier, or authority wrapper. The proof
already cryptographically binds the raw core through the semantic digest frame
that a verifier reconstructs locally. The outer result framing adds canonical
parsing and one immutable exact-byte identity for retry, storage, restore, and
activation; it adds no authority.

A verifier caller-fixes the expected environment, later-allocated result frame
and reservation-core object/schema tuple, digest and evidence purposes, service
suite, and `AccountAccessIssuer` role/keyset/signer-generation/certificate/
checkpoint tuple. Before any authority/key lookup or activation, the outer-
result, proof, and nested-TBS prefixes must each byte-match the caller-expected
underlying reservation-core object/schema, and the TBS `EnvironmentId` must
byte-match the caller-expected environment. The verifier locally reconstructs,
and never accepts as transmitted authority, the semantic digest frame from the
raw core under the later accepted core schema and caller-expected tuple and
digest purpose, hashes it, compares the result with the TBS content digest,
and reconstructs the expected TBS. Only then may authority/key lookup
restricted to the caller-pinned issuer tuple and current issuer-chain, proof,
replay, and currentness verification proceed. Activation additionally requires
the exact matching `ISSUED_DELIVERY_ENABLED` backend record. The carrier alone
is not sufficient authority.

The exact outer size cap and core/proof split, plus every attempt-, intent-,
allocated-output-, and expiry-related core field and binding, are parsed and
validated only as required by the later accepted reservation-core schema and
timing policy. This structural gate assigns none of them and does not imply an
environment field in the raw core.

Proof-only, core-only, a transmitted digest frame, digest-only input, a generic
concatenation, proof reference, typed pair, fallback or latest alias, and
universal-carrier interpretation all fail closed. Before issue, neither the
carrier nor either component is externally exposed. After issue, exact retries
return the identical complete carrier bytes. Once materialized, those exact
bytes are pinned in the authoritative result record, outbox, and client
protected state. Restore may rematerialize them only from the complete exact
matching raw core, signer wrapper, and evidence spanning the accepted five-
state fence; it never re-signs or synthesizes a substitute.

At this structural checkpoint no frame number, prefix or header, body or total
length, reservation-core length or layout, or SRAE object/schema/digest/
evidence tuple was allocated. Those exact values are accepted immediately
below. The service suite, TTL/skew/retention policy, and transport codec remain
unassigned. Focused post-edit privacy/security, canonical parser/protocol, and
cross-document consistency reviews returned `SHIP`; all findings are handled
and none is pending or rejected. The broader reservation-construction review
remains `REVISE` pending the remaining owner choices.

### Exact AccountId reservation core, result frame, and SRAE tuple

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

The core contains no `EnvironmentId`: environment binding remains exclusively
in the signed `ServiceEvidenceTbs` and the exact environment-bound SRAC intent
that the verifier resolves and recomputes. The timestamp is syntax at this
gate; trusted-clock source, skew, boundary behavior, and post-expiry policy are
fixed only by the next lifecycle gate.

The following SRAE-1 values are allocated together as one closed legal tuple:

- `service_frame_type = 0x0004` — `AccountIdReservationResult`;
- `service_core_object_type = 0x0004` — `AccountIdReservationCore`;
- object-local `service_core_schema_version = 0x0001` — the exact 120-octet
  body above;
- `service_digest_purpose = 0x0004` —
  `AccountIdReservationCoreDigest`;
- `service_evidence_purpose = 0x0004` —
  `FreshAccountIdReservation`; and
- the sole legal signer role is the already assigned
  `AccountAccessIssuer = 0x0002`.

These are independent closed registries. Repeated `0x0004` values imply no
equivalence or ordering and assign nothing in SRAC, SRBE, capability, service-
suite, or backend registries.

The reservation semantic-core digest input is exactly 142 octets: the common
22-octet SRAE digest-frame header followed by the exact 120-octet core. Its
fixed header is:

```text
5352414500010001000400010000007e000400000078
```

The corresponding exact 174-octet `ServiceEvidenceTbs` uses this fixed
16-octet prefix:

```text
5352414500010002000400010000009e
```

The exact 3,567-octet `ServiceAuthorityProof` uses this fixed prefix:

```text
53524145000100030004000100000ddf
```

`AccountIdReservationResult` has `body_length = 3687` and is exactly 3,703
octets:

```text
offset  width  field
0       16     SRAE-1 result prefix
16      120    exact raw AccountIdReservationCore
136     3567   exact inline ServiceAuthorityProof
3703            end
```

Its fixed prefix is:

```text
53524145000100040004000100000e67
```

Within the result, the nested proof prefix occupies offsets `136..151`, its
exact 174-octet TBS occupies `152..325`, and its exact 3,377-octet hybrid
signature components occupy `326..3702`. The nested TBS prefix is therefore at
`152..167`; all outer and nested prefixes carry the same core object/schema.

A parser MUST enforce the exact 3,703-octet acceptance cap before attacker-
controlled allocation, then the fixed 120/3,567 split. Every prefix, length,
field width, and ordering is exact; truncation, extension, or trailing bytes
reject. The caller pins the full legal tuple, numeric service suite, issuer
identity/keyset/generation/certificate/checkpoint, and expected environment
from already authenticated context. A globally resolved object, digest-only
input, key-selected context, fallback/latest alias, or transmitted digest
frame cannot choose or relax any of those values.

Verification strictly parses and recomputes the exact accepted 230-octet SRAC
creation intent and each of its exact typed children in the same authenticated
context. The core `account_creation_intent_digest` MUST byte-equal the full
recomputed SRAC `AccountCreationIntentDigest`. The core attempt id MUST equal
the intent attempt id and the caller-
expected, prepared, and issued attempt. The TBS environment MUST equal both the
caller-expected environment and the exact resolved intent environment. The
verifier reconstructs the 142-octet digest frame locally, recomputes its full
SHA-384 digest, compares it with the TBS digest, and reconstructs the exact TBS
before strict current-authority and strict-hybrid proof verification. The core
`AccountId` MUST first equal the exact candidate in `PREPARED_BURNED`. Only the
`ALLOCATED_RELEASE_PENDING` promotion makes that same value the permanently
allocated `AccountId`; it MUST then equal the issued record and later activation
account. A prepared candidate or `SIGNER_ESCROWED` proof alone is not an
allocation. The exact 3,703 result bytes MUST equal the record in
`ISSUED_DELIVERY_ENABLED`; no differently encoded or re-signed equivalent is
accepted.

The core, proof, and result are inert syntax. They grant no account control and
do not alone authorize activation, login, challenge issuance, discovery,
mutation, or any other operation. Activation additionally requires the
matching issued backend state and its separately accepted activation
construction.

This gate closes only exact reservation syntax and registries. `expires_at` is
syntax-only `u64` at this checkpoint. No operational proof construction,
issuance, result delivery, or activation is permitted until both the numeric
suite/provider/vector gate and the complete reservation-lifecycle gate close.
That lifecycle gate fixes trusted clock, TTL/skew/boundary, post-expiry lookup,
replay retention/GC/restore horizons, and terminal-result rules; the
architecture-approved 30-minute default and maximum remain a high-level
constraint, not complete enforcement semantics. Transport/API and fresh-
account activation schemas also remain open. Focused post-edit privacy/security,
byte-arithmetic/canonical-parser, and cross-document consistency reviews of
this allocation returned `SHIP`; all findings are handled and none is pending
or rejected. At this historical allocation checkpoint, the broader
construction review remained `REVISE` pending lifecycle, activation, and other
open gates; TTL/skew plus replay/retention/restore still followed before fresh-
account Genesis/bootstrap activation. The lifecycle is accepted below.

### Fresh AccountId reservation lifecycle

The project owner accepted this complete lifecycle on 2026-07-20. The reservation
lifetime default and maximum are:

```text
Tmax = 1,800,000 milliseconds = 30 minutes
T    = 1,800,000 milliseconds = 30 minutes
```

A profile MAY choose `T_profile` only when checked
`0 < T_profile <= Tmax`. Ordinary configuration may shorten the lifetime but
cannot lengthen it; a longer value requires a separately reviewed successor
trust/security policy and explicit profile re-trust. The official/default skew
is `S = 300,000` milliseconds and profiles require checked
`0 <= S <= 300,000`. A larger skew likewise requires separate review and
explicit re-trust. The exact profile/version, `T_profile`, `S`, authenticated
creation-session tuple, issuer certificate, checkpoint, and relevant store/
signer generations are pinned in the prepared operation and cannot be selected
by the carrier or caller.

All reservation signer, issuer, allocation, release, activation, and cleanup
decisions reuse the accepted backend-private, environment-scoped, linearizable
protected time authority in the replay/account-CAS transaction domain. A
transaction locks protected backend floor `BF`, samples trusted backend UTC
`WB`, rejects as `CLOCK_UNTRUSTED` when checked `WB + S < BF`, and otherwise
sets `B = max(WB, BF)`. A successful time-sensitive transition atomically
persists `BF' = max(BF, B)` with that transition. Client-supplied time is never
an input.

At `PREPARED_BURNED`, the backend records `C = B` and fixes:

```text
expires_at = min(
    checked C + T_profile,
    authenticated creation-session absolute hard expiry H,
    pinned issuer certificate.not_after,
    pinned checkpoint.not_after
)
mutation_impossible_at = checked expires_at + S
```

Construction requires checked arithmetic, `C < expires_at`, a nonempty raw
intersection of current authority and authenticated-session validity, and all
mandatory retention cutoffs to be computable. Failure or overflow rejects
before signing or emission. `C` is private operational metadata, not wire
authority or a trusted `issued_at`. The same attempt never receives a later
expiry. Refresh, retry, process restart, restore, session refresh, or
reauthentication cannot roll, idle-extend, or recompute it. The original
creation session must remain current through activation unless a later owner
gate accepts a separately typed, same-principal, non-extending authorization;
a generic `reauthenticated` flag is insufficient.

Every active sign, allocation, signer-release, issue, export, delivery,
ordinary retry, and activation transition independently requires checked:

```text
B - S < expires_at
```

It also revalidates the current creation session and policy, pinned issuer
chain, operation/store/signer generations, exact state, and every accepted
durability fence. Exactly `B = expires_at + S` rejects. Cleanup and authority-
ending terminalization cannot occur before `mutation_impossible_at` and never
race a dependent mutation CAS. Ordinary active delivery and activation remain
permitted through `B = expires_at + S - 1` when all predicates hold. Only at
checked `B >= mutation_impossible_at = expires_at + S` may the authority-ending
terminalization CAS run. It shares one linearizable decision with activation so
only one legal projection wins; a valid activation commit remains success
after later authority-ending terminalization.

Client first receipt and every active use sample the accepted protected client
clock `effective_now = N` under the existing floor/monotonic-anchor policy.
Every use requires the first checked predicate; first receipt additionally
requires the second:

```text
N - S < expires_at
expires_at <= N + T_profile + S
```

Exactly `S` late rejects; equality is permitted only for the far-future cap.
Failure or overflow does not ratchet the client clock floor. With official
`T = 30 minutes` and `S = 5 minutes`, honest raw validity is 30 minutes,
skew-expanded usability can reach 35 minutes, and recipient-only first-
observation evidence admits `T + 2S = 40 minutes`. Therefore 30 minutes is not
an exact exposure ceiling.

`CLOCK_UNTRUSTED` freezes signing, allocation/finalization, signer release,
issue, export, delivery and recovery, activation, authority-ending
terminalization, and garbage collection. It returns no reservation/result
bytes until protected time is restored under the accepted clock-recovery rule.
It is distinct from
ordinary expiry, authentication failure, or service maintenance.

The durable lifecycle is reconstructed from monotonic exact facts, never
timestamps, row recency, generic terminal precedence, or newest-wins logic.
Fact identities cover at least the candidate burn, allocation commit, signer
escrow and proof digest, release witness, issue/outbox record, activation
commit, quarantine overlay, clock and generation high-water marks, and GC/
erasure markers. Restore unions only byte-identical compatible facts. Legal
terminal projections are:

- `ABORTED_BEFORE_ISSUE`, retaining the exact source state that stranded or
  expired;
- `ISSUED_EXPIRED_UNACTIVATED`;
- `ACTIVATION_COMMITTED`; and
- a `CONFLICT_QUARANTINED` overlay that prevents ordinary release or recovery.

A pre-issue stranded projection plus any issue fact conflicts and quarantines.
Account success requires bidirectional matching allocation/issue and activation
evidence, not a one-sided timestamp or restored status flag.

At the checked authority-ending boundary
`B >= mutation_impossible_at = expires_at + S`, the shared linearizable CAS
first disarms every mutation path and delivery outbox and records the uniquely
supported terminal projection. Raw `expires_at` alone never disarms delivery or
terminalizes. Byte deletion and compaction wait for exact cross-domain
reconciliation and their later strict-passage deadlines.

Ordinary delivery and retry are allowed while the active predicate holds.
After authority-ending terminalization at that checked boundary, only a validly
`ACTIVATION_COMMITTED` attempt may recover its identical 3,703-octet carrier,
and only under exact same-principal, environment, attempt, intent, and child-
artifact equality through the success-retention horizon. That response is
explicitly expired and inert. It performs no current-authority validation or
substitution, expiry extension, outbox rearm, state advance, or second
activation.

An issued-but-unactivated or pre-issue attempt returns only a generic
`expired / fresh attempt required` result with no existence or internal-state
disclosure. Its proof is retained privately only for reconciliation. A
quarantined attempt never auto-returns evidence. After carrier GC or deletion
of the private principal-equality token, lookup returns only generic
`gone / fresh attempt required`.

Retention deadlines use checked arithmetic from `expires_at`. Deletion is
eligible only when protected `B` is strictly greater than the applicable
deadline, after terminal reconciliation and replication of permanent anchors.
Ordinary policy may retain longer but never shorter:

- ordinary failure/stranded and `ISSUED_EXPIRED_UNACTIVATED` exact private
  bytes remain through `expires_at + 86,400,000` milliseconds, exactly 24
  hours;
- `ACTIVATION_COMMITTED` exact authenticated inputs and result remain through
  `expires_at + 604,800,000` milliseconds, exactly seven days;
- each ordinary compact typed terminal tombstone remains through
  `expires_at + 15,552,000,000` milliseconds, exactly 180 days minimum; and
- conflict/quarantine exact evidence remains encrypted/private for at least
  180 days or until reviewed incident resolution, whichever is later, while
  the compact conflict marker has no automatic TTL.

The following are permanent/no-TTL monotonic anchors: candidate burns;
allocated-`AccountId` bindings; attempt, intent, child-artifact, and
`AccountId` no-reuse indexes; activation/issue binding; allocation-store and
signer high-water marks; quarantine digest markers; and explicit
principal-binding-erased and result-GCed markers. Production restore must
include them; restoring only an old snapshot is forbidden.

The exact carrier is one canonical encrypted blob. Acknowledgement may remove
its delivery-outbox reference earlier; otherwise only the authority-ending CAS
at checked `B >= mutation_impossible_at` disarms and removes that reference.
Raw `expires_at` alone does neither. Activated recovery reads the result record,
never a rearmed outbox.

An unissued signer wrapper is ordinary stranded exact private evidence, not an
early-erasure exception. It remains through
`expires_at + 86,400,000` milliseconds. Only at the first eligible GC with
checked `B` strictly greater than that deadline, after reconciliation and
terminal/permanent-anchor replication, may the wrapper be erased; its digest
and permanent erasure marker remain.

On failure, pre-issue, and issued-unactivated paths, the private principal-
equality token may be erased earlier as soon as neither dependent activation
nor authorized same-principal recovery can use it. On an activated path, it
MUST remain through the seven-day recovery horizon and is erased only at the
first eligible GC with checked
`B > expires_at + 604,800,000`. Its permanent erasure marker prevents stale-
backup resurrection. Other private policy and abuse-control retention remains
separate server policy and never becomes portable proof semantics.

Authority-ending terminalization first disarms mutation and delivery and
creates the legal terminal projection at the checked boundary; GC then
reconciles allocation ledger, signer journal, result, outbox, and activation
facts, replicates terminal and permanent anchors, and removes leases/outbox
references. It deletes 24-hour or seven-day sensitive exact bytes only at the
first eligible GC with checked `B` strictly greater than the corresponding
deadline, and compacts the ordinary terminal record only when checked `B` is
strictly greater than the 180-day deadline. Equality never permits erasure or
compaction. Permanent and conflict state is never automatically deleted.

Restore first monotonic-merges clock/generation highs and exact facts, then
evaluates protected time. Missing means unknown, never absent. Forward repair
is permitted only from complete byte-matching evidence and is dual-controlled
and audited. It cannot re-sign, infer a release witness, substitute current
authority, extend expiry, delete a burn, lower a floor, or resurrect bytes
covered by an erasure marker. An old backup cannot rearm an outbox or recreate
an equality token or result. Missing, contradictory, or invalid-deadline
evidence quarantines; repair only advances toward a uniquely supported legal
projection.

This gate allocates no suite/provider/vector, transport/API, or activation
schema. It closes the second prerequisite for operational reservation issuance,
but issuance, delivery, and activation remain forbidden until the numeric
service-suite/provider/vector gate also closes. At this lifecycle checkpoint,
the exact capability snapshot plus separate complete eligible-device,
messaging-device, and relationship-control commitments were the next design
gate; the later capability-state gate accepts them, and revision-0 Genesis is
accepted by the later exact gate. The later topology gate accepts one immutable
candidate and challenge slot per reservation; exact preliminary current-issuer
and fresh-only challenger schemas are now next. The suite gate remains an
explicit parallel blocker.

This lifecycle makes no proof of remote erasure, exact 30-minute exposure,
absolute anti-grinding, trusted issue time, cross-domain transaction, or
recovery from missing permanent anchors.

Focused post-edit timing/security, privacy/retention/GC, and adversarial
restore/cross-document consistency reviews returned `SHIP`; all findings are
handled and none is pending or rejected. The broader reservation-construction
review remains `REVISE` pending activation and other open gates.

### Fresh-account activation dependency order

The project owner accepted this dependency correction on 2026-07-20. It records only
the order in which the still-open fresh-account activation prerequisites must
close:

1. define the exact capability snapshot and three separate complete
   commitments: eligible-device, messaging-device, and relationship-control;
2. define the exact revision-0 `DeviceSetGenesis` and the prospective initial-
   grant possession/consent boundary;
3. define a fresh-account-specific preliminary issuer authorization and
   challenger ceremony;
4. define the exact provisioning binding and persist-before-sign readiness
   commitment; and
5. define the final activation aggregate, current-issuer authorization, exact
   result, and one all-or-nothing activation CAS.

This is a definition dependency order, not permission to execute step 2's
prospective proof before its inputs exist. The runtime construction DAG is:

```text
accepted intent and exact child artifacts
-> issued AccountId reservation
-> derived account-bound SRAA GrantVerifierDigest
-> exact capability snapshot plus complete eligible-device,
   messaging-device, and relationship-control commitments
-> exact SRDS revision-0 DeviceSetGenesis
-> preliminary fresh-bootstrap issuer authorization
-> fresh-only challenger issuance and possession
-> provisioning binding and persist-before-sign readiness
-> InitialGrantGenesisConsentProof
-> final activation aggregate and current-issuer authorization
-> one all-or-nothing CAS
```

The accepted 264-octet existing-account enrollment challenge-issuance core is
not reusable here: its issuance requires a nonzero current DeviceSet head,
while a fresh account has no current head before revision-0 Genesis. Zero,
absent, or synthetic heads MUST NOT be fabricated to satisfy it. The fresh-only
challenger path therefore needs its own later exact construction.

The prospective initial grant cannot authorize its own creation. Its eventual
strict-hybrid proof establishes only possession of and consent to the exact
prospective grant/Genesis target. It is inert until a current
`AccountAccessIssuer` gives the final activation authorization and the single
CAS commits. The reservation proof is likewise inert and grants no challenger,
account, discovery, reachability, grant, Genesis, or publication authority.

Before the winning CAS, no active or committed account, discovery entry,
reachability row, grant, or Genesis object is published or externally visible.
Privately staged artifacts needed for challenge and readiness may exist only
inside the authenticated creation flow; they are inert, unpublished, and grant
no authority. The CAS creates the complete accepted aggregate atomically.
Publication dispatch occurs only from the outbox committed by the winning CAS.
A losing, expired, replayed, or partial attempt exposes none of those effects.

This correction allocates no commitment layout or digest, Genesis tuple or
layout, activation/challenge/binding/readiness schema, identifier, purpose,
result, suite, or transport value. Prior symbolic names remain subject to their
own exact gates. The numeric suite/provider/vector package remains a separate
operational blocker. Fresh activation architecture review remains `REVISE`
until these prerequisites close. Focused post-edit security, protocol/DAG, and
cross-document consistency reviews returned `SHIP`; both substantive findings
and editorial cleanup are handled, and none is pending or rejected. Broader
M8-019 remains `REVISE`.

### Exact capability snapshot and role commitments

The project owner approved the exact capability-state gate on 2026-07-20. Under the
accepted SRDS-1 encoding and semantic-digest frame values `0x0001 / 0x0001`,
it atomically allocates these family-local values. Object types and digest
purposes are independent registries; the repeated numeric value in one row does
not permit cross-row or cross-registry substitution:

```text
core_object_type  schema  digest_purpose  exact core / typed digest
0x0001            0x0001  0x0001          CapabilitySnapshotCore /
                                            CapabilitySnapshotDigest
0x0002            0x0001  0x0002          CompleteEligibleDeviceSetCore /
                                            CompleteEligibleDeviceSetCommitment
0x0003            0x0001  0x0003          MessagingDeviceSetCore /
                                            MessagingDeviceSetCommitment
0x0004            0x0001  0x0004          RelationshipControlDeviceSetCore /
                                            RelationshipControlDeviceSetCommitment
```

Every typed digest is the complete 48-octet SHA-384 output over the exact
accepted `DeviceSetSemanticDigestFrame`, including its object, schema, purpose,
lengths, and raw canonical core. A raw 48-octet value is never accepted without
its caller-expected typed tuple.

`CapabilitySnapshotCore` has this exact layout:

```text
offset  width       field
0       32          environment_id: EnvironmentId
32      32          account_id: AccountId
64      48          registry_commitment: CapabilityRegistryCommitment
112     4           entry_count: u32 big-endian
116     variable    entries[entry_count]

CapabilitySnapshotEntry:
0       32          grant_id: GrantId
32      32          grant_authorization_key_id: GrantAuthorizationKeyId
64      8           grant_generation: u64 big-endian
72      2           verifier_profile_id: u16 big-endian
74      48          grant_verifier_digest: GrantVerifierDigest
122     2           capability_count: u16 big-endian
124     2*c         capability_ids[c]: strictly increasing u16 big-endian
```

An entry containing `c` capabilities is exactly `124 + 2*c` octets. The core
length is exactly `116 + sum(124 + 2*c)` over every entry. The fresh revision-0
singleton has one generation-1 initial grant, the exact account-bound SRAA
verifier descriptor/digest, and the complete strictly increasing five-entry
capability manifest `0x0001..0x0005`. Its core is 250 octets, its SRDS body is
256 octets, and its complete frame is 272 octets. Its exact 22-octet frame
header is:

```text
535244530001000100010001000001000001000000fa
```

For later non-Genesis state, the canonical zero-entry snapshot has
`entry_count = 0`, core/body/frame lengths 116/122/138 octets, and this exact
22-octet header:

```text
5352445300010001000100010000007a000100000074
```

It is a real typed empty snapshot, never absence or an all-zero digest. Entries
in any nonempty snapshot are strictly increasing by raw `GrantId`. The leaf
claims a candidate vector of enabled `UserDevice` grant generations for its
exact environment/account; canonical leaf parsing alone does not prove that the
vector is authoritative, current, or complete.

`CompleteEligibleDeviceSetCore` has this exact layout:

```text
offset  width       field
0       32          environment_id: EnvironmentId
32      32          account_id: AccountId
64      48          registry_commitment: CapabilityRegistryCommitment
112     2           selector_count: u16 big-endian = 2
114     4           selector_capability_ids = [0x0004, 0x0005]
118     4           member_count: u32 big-endian
122     32*m        member_grant_ids[m]: strictly increasing GrantId
```

Its core length is `122 + 32*m`. The fresh singleton core/body/frame lengths
are 154/160/176 octets, and its exact frame header is:

```text
535244530001000100020001000000a000020000009a
```

`MessagingDeviceSetCore` has this exact layout:

```text
offset  width       field
0       32          environment_id: EnvironmentId
32      32          account_id: AccountId
64      48          registry_commitment: CapabilityRegistryCommitment
112     2           capability_id: u16 big-endian = 0x0004
114     4           member_count: u32 big-endian
118     32*m        member_grant_ids[m]: strictly increasing GrantId
```

Its core length is `118 + 32*m`. The fresh singleton core/body/frame lengths
are 150/156/172 octets, and its exact frame header is:

```text
5352445300010001000300010000009c000300000096
```

`RelationshipControlDeviceSetCore` has the identical field layout and length
formula under its distinct object/schema/purpose tuple, with
`capability_id = 0x0005`. Its fresh singleton core/body/frame lengths are
150/156/172 octets, and its exact frame header is:

```text
5352445300010001000400010000009c000400000096
```

The role projections are entitlement sets, not provisioning-readiness or
current-private-key-possession assertions. They are derived mechanically from
the exact validated snapshot:

- complete eligible-device membership is capability `0x0004 OR 0x0005`;
- messaging-device membership is capability `0x0004`;
- relationship-control membership is capability `0x0005`;
- the eligible set MUST equal the exact set union of the messaging and
  relationship-control sets; overlap between those two sets is legal; and
- revision-0 Genesis requires all three projections to be the same singleton
  initial `GrantId`, although their typed digests remain distinct.

Leaf validation starts from the exact raw cores, not supplied digests, supplied
role lists, or a backend assertion. It resolves and reparses each exact SRAA
child under its full composite environment/account/grant/key/generation/profile
context, recomputes its `GrantVerifierDigest`, validates the immutable
capability registry and every supplied complete manifest, derives all three role
lists, reconstructs all four canonical cores and frames, and recomputes all
four typed digests. This proves canonical/internal SRAA identity and cross-leaf
projection consistency only. Digest-only and list-only validation are
forbidden.

Authoritative completeness and currentness are parent-gate properties. The
later fresh Genesis gate MUST derive the exact singleton snapshot from the
accepted creation intent, accepted initial-grant proposal, real allocated
`AccountId`, and resulting account-bound SRAA verifier, then byte-compare the
derived snapshot and all three projections with these leaves. A later Link MUST
derive the entire next snapshot from its authenticated predecessor plus the
exact authorized mutation under the winning CAS, then byte-compare all four
leaves. The backend MUST NOT supply an arbitrary replacement snapshot.

All counts and lengths use checked arithmetic. Implementations enforce the
schema-specific count/length/resource cap before allocation and may validate
streamingly. The `u32` entry/member counts and `u16` per-entry capability count
do not turn the 20/at-least-200 support tiers into protocol maxima. Unknown,
duplicate, or unsorted capability ids; duplicate or unsorted `GrantId` values;
duplicate grant-authorization-key ids or verifier digests; all-zero ids; wrong
object/schema/purpose/family/registry context; an orphaned or unresolvable SRAA
child; any derived projection mismatch; length mismatch; overflow; or trailing
bytes fail closed. When no enabled grants exist in later non-Genesis state, all
three role cores are canonical typed empties: eligible has core/body/frame
lengths 122/128/144, and messaging and relationship control each have
118/124/140. They are never represented by absence or an all-zero digest.
Revision-0 Genesis requires the exact singleton state above.

These four objects are pure content-addressed leaves. Their cores intentionally
omit `DeviceSetChainId`, DeviceSet head/revision, eligible-set revision, a
snapshot digest copied into a role core, provisioning identity/binding/readiness,
nonce, time, evidence, suite, and transport data. The next exact Genesis/Link
parent MUST atomically bind its fresh chain id, the applicable revisions, the
snapshot digest, and all three role commitments. A bare leaf digest proves only
content identity, never currentness, capability, entitlement, or authority.
Only a separately authorized validator possessing all four canonical raw leaves
may bind the exact authenticated current or frozen DeviceSet head and recompute
the projections; mixing leaves from different heads fails closed. A root-only
or opaque-view consumer MUST NOT infer or revalidate membership and gains no
entitlement or currentness from a root. The exact authenticated scoped evidence
or raw-leaf access for any later consumer is deferred to that consumer's
contract or the Genesis/Link gate. An unchanged semantic role vector may reuse
its existing content root, while parent revisions and head continuity prevent
rollback.

Each role root changes exactly when its mechanically derived `GrantId`
membership changes. A change limited to capabilities `0x0001..0x0003`, or to an
authorization key, generation, verifier profile, or verifier digest, changes
the snapshot but not a role root unless role membership also changes. Exact
`eligible_set_revision` advancement semantics remain for the Genesis/Link gate.
Any consumer sensitive to those non-role changes MUST fence the exact
authenticated head and snapshot, never a role root or revision alone.

Provisioning identity, possession, binding, and persist-before-sign readiness
remain separate dependencies. No `ProvisioningIdentityVerifierBundle`, binding,
readiness, HPKE, or provisioning-auth field appears in these leaves. Exact
provisioning binding/readiness is still required before provisioning use and is
bound by the later final activation aggregate. Provisioning-key rotation alone
MUST NOT churn capability or role roots.

The raw leaves are account-private and access-gated at this gate, not public or
generally owner-device-readable. Typed roots may occur only inside authenticated
owner-private DeviceSet head/state where a later contract requires them; this
creates no standalone root or raw-core retrieval right. Any owner-device or
other validator raw-leaf access requires later purpose- and capability-scoped
authorization. Provisioning producers retain only the accepted attempt-scoped
opaque slot/count view and receive no raw sibling grant/key/verifier identifiers
or sibling capability manifests. Cores and roots MUST NOT appear in discovery,
reachability, relationship or public tables, ordinary APIs, safe inspector
output, logs, telemetry, or error details; even a root is a stable correlation
handle. Any later peer-visible use requires a separately typed relationship- or
transcript-scoped wrapper. The canonical roots use no random salt, and this gate
allocates no Merkle tree, membership proof, or selective-disclosure mechanism.

The next exact gate at this checkpoint was revision-0 `DeviceSetGenesis` plus
the prospective initial-grant possession/consent boundary. The gate below now
accepts the Genesis tuple, core, chain-id lifecycle, and consent split.

Focused security/privacy, byte-arithmetic/canonical-parser, and cross-document
consistency reviews returned `SHIP`; all findings are handled, and none is
pending or rejected. The broader activation and M8-019 construction verdict
remains `REVISE`.

### Exact revision-0 DeviceSet Genesis and initial-grant consent split

The project owner approved this gate on 2026-07-20. Under the accepted SRDS-1 encoding
and frame values `0x0001 / 0x0001`, it allocates the independent family-local
tuple `core_object_type = 0x0005`, `schema = 0x0001`, and
`digest_purpose = 0x0005` for `DeviceSetGenesisCore` and its typed semantic
digest. Equal numeric values in independent registries confer no substitution.

`DeviceSetGenesisCore` is exactly 426 octets:

```text
offset  width  field
0       32     environment_id: EnvironmentId
32      32     account_id: AccountId
64      32     device_set_chain_id: DeviceSetChainId
96      8      device_set_revision: u64 big-endian = 0
104     8      eligible_set_revision: u64 big-endian = 0
112     32     initial_grant_id: GrantId
144     32     initial_grant_authorization_key_id: GrantAuthorizationKeyId
176     8      initial_grant_generation: u64 big-endian = 1
184     2      initial_grant_verifier_profile_id: u16 big-endian = 0x0001
186     48     initial_grant_verifier_digest: GrantVerifierDigest
234     48     capability_snapshot_digest: CapabilitySnapshotDigest
282     48     complete_eligible_device_set_commitment
330     48     messaging_device_set_commitment
378     48     relationship_control_device_set_commitment
426            end
```

Verifier profile `0x0001` is the accepted `StrictEd25519AndMlDsa65` profile.
The SRDS body is 432 octets and the complete frame is 448 octets. The exact
22-octet frame header is:

```text
535244530001000100050001000001b00005000001aa
```

The typed Genesis digest is the complete 48-octet SHA-384 output over that
exact SRDS frame. `DeviceSetHeadDigest` is a typed byte-preserving projection
only after the tuple and complete Genesis have been validated. A staged
Genesis digest MUST NOT populate current-head state; it becomes current only
inside the winning activation CAS. The `DeviceSetLink` tuple and arm remain
unallocated.

`DeviceSetChainId` is a new raw 32-octet typed namespace, and all-zero is
invalid. After the reservation proof is verified, the creating client locally
CSPRNG-generates it and durably persists it before constructing Genesis or any
preliminary proof. Exact retries reuse the same chain id and exact Genesis
bytes. Reservation verification or session possession does not authorize the
backend to accept, stage, fence, or disclose any Genesis candidate or chain id.
The first backend candidate/chain-id fence may occur only atomically under the
later exact preliminary current-`AccountAccessIssuer` authorization binding the
environment/account, exact reservation/attempt/intent lineage, chain id,
Genesis digest, candidate identity, and cutoff. That authority schema is not
allocated here; until it closes, operational server staging/fencing is
forbidden.

The chain id is not derived from `AccountId`, attempt, reservation, roots, or
any digest, and grants no authority. The later authorized backend transition
enforces uniqueness of `(EnvironmentId, DeviceSetChainId)`. The client and
protocol never intentionally reuse the id after abandonment or failure. One
`AccountId` may commit exactly one Genesis. A presenting candidate that
collides with an already accepted chain id or account binding is generically
rejected and its own flow quarantined; it MUST NOT mutate, quarantine, or leak
the accepted incumbent. A different sibling candidate or byte mismatch also
quarantines the presenting flow; there is no newest-wins rule. No separate
Genesis nonce or Genesis id exists: chain id, Genesis digest, and the later
activation replay identity have distinct sufficient roles.

The later authorized preliminary fence creates the logical permanent/no-TTL
monotonic `(EnvironmentId, DeviceSetChainId) -> candidate/Genesis` anchor; the
winning activation CAS creates the separate permanent
`AccountId -> winning Genesis/activation` anchor. Their storage carriers remain
deferred. Restore/merge accepts only byte-identical compatible facts.
Missing means unknown and freezes affected transitions; conflict quarantines.
Restoring an old-only view is forbidden. Abandonment or failure never permits
anchor GC or identifier reuse.

CSPRNG generation is normative but a malicious client's unbiasedness is not
verifiable. No authority, winner selection, partition, routing, policy, or
other outcome may depend on numeric properties of the chain id or Genesis
digest. Later first-candidate binding prevents reuse/forks; it does not prove
randomness or absence of grinding.

Construction begins from the exact accepted reservation environment/account
and accepted creation intent and children. The validator inserts the real
allocated `AccountId` into the prospective SRAA verifier, reconstructs the
exact singleton capability snapshot and all three role projections from the
raw leaves, and validates and byte-compares every typed root. The complete
initial-grant composite in Genesis MUST equal the sole snapshot entry; all
three role leaves MUST be the same singleton `GrantId`; both revisions are
exactly zero; generation is exactly one; and every typed identifier is nonzero.
Digest-only validation, a caller-supplied role list, or a backend-supplied
replacement snapshot is forbidden. The schema fixes `UserDevice` semantics,
so the core does not repeat `grant_type`.

Before the winning CAS, Genesis is private, staged, inert identity. It creates
no account, grant, current head, discovery, reachability, challenger,
publication, or other authority. The one-winner CAS later makes the account,
initial grant, Genesis/head, and exact capability leaves current together under
final current-issuer authorization. Sibling or partial state never becomes
visible, and publication starts only from the outbox committed by that CAS.

Before and after CAS, the raw Genesis core/frame, typed head digest, chain id,
and embedded capability roots remain account-private and access-gated. They
MUST NOT appear in discovery, reachability, relationship-public or other public
tables, ordinary APIs, safe inspector output, logs, telemetry, errors, or a
publication-outbox payload. Chain ids, roots, and digests are correlation
handles and create no standalone lookup or retrieval right. Any later peer- or
device-visible use requires a separately authorized purpose-scoped projection
or wrapper.

The minimal core deliberately excludes a duplicate schema value; attempt,
intent, reservation, or activation ids/digests; issuer, challenge, readiness,
or provisioning data; proof/TBS/signature/replay/counter/suite data; time,
expiry, evidence, result, event, outbox, transport, and CAS state. Historical
360/382-octet Genesis/Link candidates omit the required snapshot root and MUST
NOT be revived. A Genesis nonce is redundant. Historical signer terminology is
not creation authority.

This gate also accepts the prospective evidence name
`InitialGrantGenesisConsentProof` without allocating a numeric value or exact
schema. It will use strict Ed25519 **and** ML-DSA-65 under the exact prospective
raw SRAA verifier and will prove only possession of that key material and
consent to the exact completed Genesis/bootstrap target. It is never current-
grant authority, account/grant/Genesis creation authorization, challenger or
publication authority, or CAS authority, and it performs no current-head or
current-counter lookup. Runtime production remains after the fresh-only
challenge, provisioning binding, and persist-before-sign readiness steps.

Its later exact TBS must bind the typed environment/account, full prospective
grant context, Genesis digest, one later activation replay identity, exact
reservation/attempt/intent lineage, preliminary issuer and fresh challenge/
response evidence, provisioning binding/readiness, and final expiry/cutoff.
This gate allocates no consent core, TBS, wrapper, purpose, id, or suite because
the activation topology, child schemas, account-authority TBS/proof, and
numeric suite/provider/vector package remain open. The old symbolic
`DeviceSetGenesisAuthorization` name is retired/reserved for a later final
authorization by the current `AccountAccessIssuer`; a prospective initial
grant cannot authorize its own creation. Final issuer authorization plus the
winning CAS is the sole creation authority.

Focused security/non-circular-authority, byte-arithmetic/canonical-parser, and
privacy/state/cross-document consistency reviews returned `SHIP`; all findings
are handled, and none is pending or rejected. Broader
fresh-account activation and M8-019 remain `REVISE`. At this Genesis-gate
checkpoint, the next owner gate was activation retry topology before exact
preliminary-authorization, challenger, consent, and final-activation schemas.
The leading unaccepted direction was one
immutable `InitialAccountActivationId` and candidate per reservation with exact
byte retries; a subordinate-attempt alternative would require explicit sibling
terminalization. The numeric suite/provider/vector package remains a separate
operational blocker. The topology is accepted immediately below.

### Fresh-account activation retry topology

The project owner approved this first-slice topology on 2026-07-20. One issued
reservation has exactly one immutable activation/Genesis candidate, named by
one `InitialAccountActivationId`, and exactly one challenge slot. It has no
subordinate or sibling activation attempts, replacement challenge, challenge
generation counter, or deterministic sequence from which another challenge
can be derived. A deterministic "second" challenge is still a subordinate
attempt and is forbidden. The candidate grant and provisioning keys, exact
Genesis and chain id, and four capability-state roots never change under that
reservation.

`InitialAccountActivationId` is a distinct typed raw 32-octet namespace.
All-zero is invalid. After verifying the issued reservation, the creating
client obtains it from its CSPRNG and durably persists it together with the
exact `DeviceSetChainId`, Genesis bytes and digest, and complete immutable local
candidate before requesting preliminary authorization. It is not derived from
an account, attempt, intent, reservation, child, chain, Genesis, root, or other
identifier or digest. It is neither bearer authority nor a lookup handle nor
proof of currentness. `(EnvironmentId, InitialAccountActivationId)` uniqueness
is enforced by the later authorized fence. Client exact retry reuses the id and
all candidate bytes. Local persistence by itself performs no backend mutation.
Client CSPRNG generation is normative, but unbiasedness is unverifiable. No
authority, winner, policy, partition, shard, routing, cutoff, delay, response,
or other outcome may depend on numeric properties of the activation id or a
candidate digest. Collisions are handled internally and generically without
changing or revealing an incumbent. This does not claim absolute anti-grinding.

The first later exact preliminary current-`AccountAccessIssuer` fence must
atomically and permanently bind the issued reservation and its attempt, intent,
and exact children; the allocated `AccountId`; activation id; prospective
grant; chain and Genesis; all four roots; provisioning-verifier tuple; and
immutable cutoff inputs. That transition establishes the
reservation-to-sole-candidate and chain-to-candidate anchors. A reservation,
session, locally persisted candidate, or reservation proof cannot establish
that fence. Until the preliminary authorization schema is accepted, an
operational backend candidate fence or staged activation record is forbidden.

The lifecycle uses these conceptual milestones without allocating a wire or
storage enum: local candidate, preliminary fenced, challenge issued,
possession accepted, readiness committed, consent accepted, final authorized,
and activation committed/result. Every server-side stage is an append-only
zero-or-one slot. A slot is single-assignment: retry returns only its identical
committed bytes, or uses an idempotent provider operation proven to return those
already committed bytes. After durable reservation of an operation identity,
the implementation never reruns RNG, signing, encryption, or another randomized
wrapper. Different bytes under the same slot conflict and quarantine the
presenting flow. Randomized ML-DSA, HPKE, proof, and result bytes are persisted
before egress. Missing committed bytes before their retention deadline freeze
or quarantine. Only a proven wholly pre-durable empty slot permits first
construction. Uncertain durable state freezes and reconciles rather than
producing another value.

The sole challenge slot has these conceptual facts, with no enum allocation:
reservation/burn of one fresh-only challenge identity whose exact identifier
and type remain deferred; an exact committed-but-unemitted artifact; an issued/
emission witness; and aborted-before-emit. Only an issued witness permits first
delivery or redelivery. A committed-but-unemitted artifact may transition
exactly once, under the valid live fence, either to issued or to abort. An abort
is never deliverable and terminalizes the activation. Unresolved provider or
network ambiguity freezes and reconciles and never opens another slot. A
definitively resolved abort or failure produces the failed terminal projection;
only an actual conflict adds the quarantine overlay.

Exactly one fresh-only challenge identity may ever be durably reserved under
the activation. Before any such reservation/burn, provider call, or emission,
the challenger validates the authenticated creation principal/session and the
exact current preliminary authorization bound to the reservation, activation,
candidate, and cutoff. An id or digest handle alone is insufficient. A wrong
principal or stale, malformed, unbound, expired, or invalid presentation
returns the same generic non-mutating response and consumes nothing. If
linearizable evidence proves that no challenge identity, challenge fact, or
emission can exist, a retry may fill the still-empty sole slot. A provider
failure is retryable only with equivalent proof. Once any challenge reservation
or burn exists, the slot is permanently consumed even after abort before
emission, expiry, definitive invalidity or rejection, currentness/policy/
readiness drift, or ambiguity. Unauthenticated garbage does not consume the
slot. While live, the exact persisted issued challenge may be redelivered after
network loss. A fresh challenge requires a fresh creation attempt and intent
and every exact child artifact, fresh grant and provisioning identifiers,
generations and public/private keysets, a fresh reservation and `AccountId`,
and fresh activation and chain ids. Only immutable registry/profile constants
carry forward; old activation and challenge identities remain burned.

One shared linearizable nonterminal/live fence gates every stage mutation,
emission, redelivery, and acceptance: challenge reserve/commit/issue, response,
readiness, consent, final authorization, and activation CAS. The same fence
gates every terminal projection: explicit abandon, expiry, definitive failure
or rejection, and success. Terminalization first disarms all stage mutation and
emission. Explicit abandon is an authenticated exact-candidate-bound single-
assignment action under the accepted creation principal/session or a later
exact non-extending authority. Disconnect, identifier knowledge, and
unauthenticated input cannot abandon.

The issued reservation expiry is the outer lifetime ceiling. Once exact child
cutoffs exist, define `E = min(issued reservation expires_at, every accepted
child cutoff)` and checked terminal boundary `M = E + S`, using the accepted
skew `S`. Every stage, challenge operation, emission/redelivery, acceptance,
final authorization, and activation CAS independently requires checked
`B - S < E`. At `B = E + S`, active work rejects; time-derived expiry
terminalization is permitted only at `B >= M`. Explicit
authenticated abandon, aborted-before-emit, definitive evidence-based failure/
rejection, conflict handling, and successful activation use their own accepted
predicates/currentness plus the shared live fence and do not wait for `M`;
success still requires `B - S < E`. Every cause disarms mutation and emission
first. Checked-add overflow freezes or rejects before emission. Nothing
refreshes, extends, rebases, or substitutes the monotonic `E`.
`CLOCK_UNTRUSTED` freezes all stage transitions; every abandon, reject, fail,
conflict, expiry, and success terminalization; all delivery, redelivery,
recovery, and reconciliation; and GC. It returns no bytes until protected time
recovers. Activation CAS and explicit abandon/expiry terminalization remain
one-winner linearizable decisions. A dead challenge or candidate cannot restart
merely because outer reservation time remains.

Transient wholly pre-durable failure permits first construction in the proven
empty slot. Network loss redelivers only exact persisted issued bytes. Loss of
the protected local candidate or its
keys requires a fresh creation attempt. Concurrent byte-identical work may
return the identical committed result; a different id, root, key, Genesis,
proof, or other candidate byte generically rejects and quarantines only the
presenting flow, without changing or revealing the incumbent. Ambiguous
activation-CAS outcome freezes and is reconciled against exact bidirectional
durable evidence, never by starting a sibling.

The preliminary and final issuer authorizations have distinct typed purposes
and replay domains. Preliminary authorization only fences this candidate and
permanent chain association and permits one fresh challenger ceremony. It
creates no account, grant, current head, reachability, or publication. The
prospective `InitialGrantGenesisConsentProof` remains possession and consent
only. Final authorization is produced only after every child exists; it binds
the exact completed aggregate and intended poststate and rechecks all
currentness and cutoff predicates. A newer issuer must not be silently
substituted, re-sign the candidate, or extend it; exact rotation behavior is
left to the later issuer schemas. Final current-issuer authorization together
with the winning CAS remains the sole creation authority.

The winning CAS atomically consumes the sole activation right, challenge,
final one-use current-issuer authorization, readiness, and consent, and creates
the account;
enabled generation-1 grant; four capability-state leaves; revision-0 Genesis
and current head; provisioning binding and readiness state; private
reachability; mandatory owner-private security event; terminal exact result;
and publication outbox. No one of those states or publications exists before
commit, and the outbox payload still excludes private Genesis, head, chain,
root, activation, and child evidence. A byte-identical successful retry returns
the stored result. A changed aggregate conflicts. Success, recovery, and an
ambiguous CAS require the permanent winning activation/transaction identity and
bidirectional agreement of the complete atomic output aggregate: account,
enabled grant, all four leaves, Genesis/current head, provisioning binding and
readiness, private reachability, security event, terminal result digest and
presence, publication-outbox identity and state, and every other required
output. Missing facts freeze and mismatches quarantine; no result is
synthesized. A present result must match its permanent digest. An absent result
is legal only with an authenticated result-GCed marker and returns generic gone,
never reconstructed bytes or a new candidate.

The symbolic terminal classes are explicit abandoned-unactivated,
expired-unactivated, definitive rejected/failed-unactivated, and activation
committed, plus a conflict-quarantine overlay. This gate assigns them no
numeric values or storage encoding. Failure responses are generic and reveal
neither incumbent state nor which predicate failed.

The logical no-TTL anchors are: reservation to sole activation/candidate;
`(EnvironmentId, InitialAccountActivationId)` to reservation, account, chain,
Genesis, and outcome; chain to candidate/Genesis; account to winner; and each
later child operation id to activation, exact digest, and outcome. No-reuse,
quarantine, clock/generation high-water, result-GCed, and erasure facts are
also monotonic. Their storage schemas remain deferred. Restore merges only
byte-identical compatible facts. Missing means unknown/freeze; mismatch
quarantines; an old-only view cannot reopen an activation or create a sibling.
A claimed success must match the complete atomic output aggregate in both
directions.

The accepted reservation retention periods are lower bounds for this topology:
exact failed-activation bytes remain at least through issued reservation expiry
plus 24 hours, successful exact inputs/results at least through issued
reservation expiry plus seven days, and ordinary compact tombstones at least
through issued reservation expiry plus 180 days.
Conflicts have no automatic TTL. Exact activation-result schema and per-stage
deadlines remain later gates; no new numeric value is assigned here.

All activation and child ids, candidate/Genesis/roots, challenges, bindings,
stage digests, and results are account-private and access-gated. They have no
standalone retrieval surface and MUST NOT enter discovery, reachability,
relationship-public or public tables, ordinary APIs, safe inspector output,
logs, telemetry, error details, or publication payloads. A later scoped access
wrapper is required before any authorized exposure. Generic responses preserve
that boundary. Because a failed candidate may be replaced only by an entirely
fresh creation attempt, this topology makes no anti-grinding claim across
fresh attempts.

The serialized fixed-candidate alternative with subordinate challenge children
is explicitly rejected/deferred for the first slice. It would require parent
and child identities, supersession authority, sibling terminalization, retry
budgets, additional restore facts, and stronger oracle controls. Dogfood may
reopen it, but implementation MUST NOT silently introduce it.

This gate allocates only the typed `InitialAccountActivationId` namespace and
the topology semantics above. It allocates no object, schema, purpose, evidence
enum value; preliminary/challenge/response/readiness/consent/aggregate/result
layout, TBS, or wrapper; child proof-id field; transport/API value; or suite,
provider, or vector value. Focused post-edit replay/lifecycle/restore,
authority/privacy, and cross-document consistency reviews returned `SHIP`; all
findings are handled, and none is pending or rejected. Broader
activation and M8-019 remain `REVISE`. The next owner gate is the exact
preliminary current-issuer authorization and fresh-only challenger schema or
schemas. The numeric suite/provider/vector package remains a separate blocker.

### Initial account-activation preliminary authorization and fresh challenger

The project owner accepted this split construction on 2026-07-20. The preliminary
current-issuer artifact is exact; the fresh challenger decomposition, identity,
and timing boundary are accepted without prematurely assigning the deferred
HPKE, response-family, provider, suite, or vector values.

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
256     8      expires_at: unsigned big-endian POSIX milliseconds
264            end
```

The legal SRAE tuple is allocated atomically:

- result `service_frame_type = 0x0005` —
  `InitialAccountActivationPreliminaryAuthorizationResult`;
- `service_core_object_type = 0x0005` —
  `InitialAccountActivationPreliminaryAuthorizationCore`;
- object-local `service_core_schema_version = 0x0001`;
- `service_digest_purpose = 0x0005` —
  `InitialAccountActivationPreliminaryAuthorizationCoreDigest`;
- `service_evidence_purpose = 0x0005` —
  `InitialAccountActivationPreliminaryAuthorization`; and
- sole legal signer role existing `AccountAccessIssuer = 0x0002`.

These registries are independent; repeated `0x0005` values confer no
equivalence or assignment elsewhere. The semantic-core digest frame is exactly
286 octets, with fixed header:

```text
5352414500010001000500010000010e000500000108
```

The TBS and proof retain the accepted fixed 174- and 3,567-octet SRAE forms,
specialized to object/schema `0x0005 / 0x0001`:

```text
TBS prefix:   5352414500010002000500010000009e
Proof prefix: 53524145000100030005000100000ddf
```

First delivery and exact retry use one dedicated, schema-owned, all-or-nothing
result carrier. Its body is exactly the raw 264-octet core followed by one
inline complete 3,567-octet `ServiceAuthorityProof`. The result body is 3,831
octets, the complete result is 3,847 octets, and its fixed prefix is:

```text
53524145000100050005000100000ef7
```

Exact result offsets are prefix `0..15`, raw core `16..279`, and proof
`280..3846`. Within the result, proof prefix is `280..295`, TBS is
`296..469`, nested TBS prefix is `296..311`, and strict-hybrid signature
components are `470..3846`. Parsing checks the exact total cap before
attacker-controlled allocation, all fixed lengths and prefixes, the legal
tuple and caller-pinned context, and no trailing byte. A generic core/proof
pair, transmitted digest frame, digest-only form, proof reference, partial
carrier, alternate encoding, or fallback/latest alias fails closed.

Before issuance, the current `AccountAccessIssuer` and every verifier resolve,
strictly parse, validate, and locally recompute the exact issued reservation
result and its intent plus three children; the account-bound SRAA initial-grant
verifier; all four raw capability-state leaves; exact revision-0 Genesis; the
SRPV provisioning verifier bundle; and the required challenger certificate.
Every typed core field must byte-match its reconstructed object and the
authenticated sole-candidate record. The reservation result must be in exact
matching `ISSUED_DELIVERY_ENABLED` state. Genesis validation rederives the
singleton leaves and account-bound grant from the intent/reservation inputs;
backend-selected replacement state is forbidden. A raw digest, global
resolver, unrestricted key lookup, same-width substitution, absent or
duplicate child, or digest-only acceptance grants no authority.

The required challenger certificate digest pins one exact current
`ProvisioningChallenger` online service-authority certificate, including its
service suite, role, service identity, keyset, generation, public keys, and
validity. It
does not pin one checkpoint digest. Preliminary issuance requires that exact
certificate in the current adopted checkpoint. Challenge reservation,
construction, issuance, delivery, redelivery, and response acceptance each
independently require the same certificate to remain a valid member of the
then-current adopted checkpoint. A successor checkpoint may continue only
while retaining that exact certificate. Certificate substitution, including a
new certificate for the same keyset or role, cannot reauthorize this candidate;
continuation requires an entirely fresh creation attempt and candidate.

`expires_at` is fixed once and never extended, refreshed, rebased, or replaced.
It is no later than the issued reservation expiry, authenticated creation-
session hard expiry, current issuer certificate/checkpoint expiry, required
challenger-certificate expiry, and every already accepted candidate cutoff.
This gate assigns no separate numeric preliminary TTL. Issuance and every use
apply the accepted protected-clock/skew rules, checked arithmetic, the shared
live fence, exact principal/session equality, and all currentness predicates.
An empty intersection rejects before signing or emission. Issuer or checkpoint
rotation never substitutes a new signer or extends the cutoff.

The preliminary proof and carrier use the accepted two-durability-domain
prepare, signer-escrow, release-witness, issue-CAS, and exact-redelivery
discipline. One exact candidate record, proof, result digest, result bytes, and
outbox identity are single-assignment and persisted before exposure. Any
uncertain, missing, stale, changed, or cross-domain state freezes or
quarantines; it never re-signs or manufactures randomized-equivalent bytes.
The proof permanently fences only the reservation's sole activation/Genesis
candidate and permits its sole fresh challenger ceremony. It creates no
account, grant, current head, provisioning binding, readiness, reachability,
publication, or final activation authority.

The fresh ceremony uses a distinct typed
`FreshAccountActivationChallengeId`: exactly 32 nonzero raw octets obtained by
the authenticated current `ProvisioningChallenger` from its CSPRNG. It is the
sole permanent challenge, HPKE-operation, issuance, response, replay, and
idempotency slot for the immutable activation candidate. It is never an
existing-account `ChallengeId`, bearer, lookup permission, currentness proof,
or input to policy/routing/outcomes. The challenger durably reserves/burns it
under the exact preliminary fence before randomized construction. Exact retry
reuses only committed bytes. Once reserved, it remains consumed under the
accepted one-candidate topology even after abort, expiry, rejection, drift, or
ambiguity.

The accepted semantic decomposition is separate fresh-only objects:

- a fresh activation challenge header core that binds the exact preliminary-
  authorization core digest, activation id, fresh challenge id, Genesis and
  provisioning-verifier identities, HPKE recipient key identity/generation,
  expiry, and the later exact envelope context;
- a fixed 64-octet plaintext containing one 32-octet challenge secret and one
  independent 32-octet plaintext nonce;
- one canonical Base-mode HPKE envelope under the exact intent-bound X-Wing
  provisioning key;
- a fresh activation challenge-issuance core plus
  `ProvisioningChallenger` service-authority proof; and
- a distinct fresh activation provisioning-auth response core plus strict
  Ed25519-AND-ML-DSA-65 proof under the exact intent-bound provisioning-auth
  verifier.

Base-mode HPKE proves no challenger identity; the separate issuance proof does.
The provisioning-auth response proves possession of the exact provisioning KEM
private key through correct plaintext recovery and possession of both exact
provisioning-auth private keys through the strict-hybrid response proof. It is
not account, grant, Genesis, readiness, or activation authority. No current
DeviceSet head exists at this stage and none may be zeroed, omitted, or
fabricated. No challenger-capability/profile object is introduced: the fixed
fresh schema plus the preliminary-pinned certificate and current adopted-
checkpoint membership supply the exact challenger policy without a digest
cycle.

The fresh challenge independently adopts default and maximum
`T = Tmax = 600,000 ms` (ten minutes). A deployment/profile may choose only
checked `0 < T_profile <= Tmax`; a longer ceiling requires separately reviewed
trust policy and explicit profile re-trust. Under the accepted protected
service clock, creation records backend-private `C = B` and fixes the challenge
expiry no later than checked `C + T_profile`, the preliminary authorization,
the reservation, the authenticated creation session, and the exact challenger
certificate/current checkpoint. No field or retry extends it. Every issue,
delivery/redelivery, response, downstream readiness/consent/final
authorization, and winning CAS independently rechecks the exact challenge,
shared live fence, current certificate membership, and checked
`B - S < expires_at`. Client first receipt and use apply the accepted
protected client time `N`: every use requires checked
`N - S < expires_at`; first receipt additionally requires checked
`expires_at <= N + T_profile + S`, with equality allowed only for this
far-future cap. Overflow or either failed predicate rejects without advancing
the protected client floor. With accepted five-minute skew, ten minutes is not
claimed as an exact exposure ceiling.

All fresh preliminary/challenge/result bytes, identifiers, digests, and stage
facts are account-private, access-gated, non-oracular, and excluded from public,
discovery, reachability, relationship-visible, ordinary API, inspector, log,
telemetry, error, and publication surfaces. This gate allocates no fresh HPKE
header/envelope/result frame, fresh challenge-issuance object/schema/digest/
evidence value, provisioning-response family value, proof wrapper, suite,
provider, vector, API transport, readiness, consent, final authorization,
activation aggregate, result, or storage enum. Those exact values remain
blocked on their own schemas and the numeric suite/provider/vector package.
Focused adversarial security/authority/privacy, byte-arithmetic/canonical-
parser/registry, and cross-document consistency reviews returned `SHIP`. Every
finding is handled; none is pending or rejected. Broader activation and M8-019
remain `REVISE` pending later gates.
The next owner gate is exact provisioning binding plus persist-before-sign
readiness, followed by consent and the final activation aggregate/current-
issuer authorization/result/CAS.

### Provisioning-binding and logged-in-readiness dependency correction

The project owner approved this correction and honesty boundary on 2026-07-20. The
fresh-account path uses two distinct artifacts: an immutable backend-private
initial provisioning-identity binding, and a separately provisioning-auth-
signed logged-in-readiness claim. Neither is current or active before the
winning final activation CAS.

The preceding statement that exact binding/readiness allocation was next is
historical. Recovery design produced incompatible provisional 336-, 440-, and
456-octet binding cores because the exact fresh challenge/response digest types,
client provisioning-auth evidence framing, and readiness-input schemas do not
yet exist. Choosing one would encode anonymous same-width placeholders and
unreviewed storage projections. None of those provisional sizes, fields,
families, frame/object/schema/purpose values, or headers is accepted.

The corrected definition order is:

1. exact fresh challenge header, plaintext, HPKE envelope, challenger-issuance
   core/proof, and provisioning-auth response core/proof;
2. exact canonical readiness-input leaves for protected initial-grant authority
   state, fresh account/profile bootstrap state, the device-owned protocol and
   request-inbox public bundle, and the pending private trusted-device
   reachability record;
3. exact initial provisioning-identity binding plus exact logged-in-readiness
   core, provisioning-auth TBS/proof/carrier, and their registry assignments;
4. `InitialGrantGenesisConsentProof`; and
5. final activation aggregate, current-issuer authorization, exact result, and
   one all-or-nothing CAS.

The deterministic initial binding pairs the exact verified provisioning
identity/key tuple with the exact fresh activation evidence and accepted
prospective DeviceSet state. Its later exact core must bind or permit strict
derive-and-byte-compare validation of the environment, `AccountId`,
`InitialAccountActivationId`, initial grant and generation, SRPV provisioning
bundle and its binding revision/key generations, preliminary authorization,
fresh challenge issuance, fresh provisioning possession response, revision-0
Genesis, all four raw capability-state leaves, and common non-extending cutoff.
Every server-visible child is supplied raw under its exact family and
recomputed; Genesis validation transitively rederives and byte-compares the
snapshot, eligible, messaging, and relationship-control leaves. Proof bytes remain external.
The binding contains no readiness, consent, final aggregate/authorization,
security event, result, outbox, DeviceSet Link, predecessor/current head, or
current-grant authority. It is inert staged state and grants no provisioning,
account, grant, Genesis, challenge, publication, or activation authority.

The fresh possession response establishes only protocol control at response
time: successful recovery of the challenger plaintext under the exact X-Wing
decapsulation key, plus strict Ed25519-AND-ML-DSA-65 control under the exact
provisioning-auth verifier. Even against a non-colluding authorized challenger,
it does not prove durable persistence, continued possession, hardware
co-residency, non-exportability, honest software, one human controller, or
activation authority.

The later readiness core commits only canonical typed projections. Its exact
children must cover:

- protected local initial-grant authority state matching the account-bound
  SRAA verifier through canonical key identities, generations, verifier
  profiles, and required protection/availability predicates;
- fresh account/profile/bootstrap state for the exact environment and account;
- device-owned protocol and request-inbox public material matching the locally
  persisted private state; and
- the exact pending private trusted-device reachability record and its lineage.

These schemas commit semantic state, not platform storage representation.
They MUST NOT hash encrypted database blobs, ciphertext with randomized storage
nonces, raw private key material, user labels, low-entropy profile values, file
paths, platform handles, or serializer output into portable correlation
handles. Server-visible children are supplied raw and recomputed. Local-only
children are reopened and validated locally under their exact schema; no
backend or contact gains their private contents. Actual platform key handles,
provider state, and private-key availability are checked during local readback
but never enter a transmitted core or digest.

The symbolic `protected_local_authority_persist_ack_digest` field in the earlier
existing-account sketch is not imported into the fresh-account path because a
portable hash cannot prove that local bytes reached durable storage. The readiness
evidence is instead an explicit versioned honest-client assertion: the client
claims it completed the required protected transaction and readback before
signing. A compromised or dishonest client can make that assertion falsely;
neither the signature nor backend acceptance proves local durability. No
`readiness_nonce`, binding id, readiness id, mutation id, or sibling
attempt is needed; the immutable `InitialAccountActivationId` names the sole
write-once binding/readiness slots.

The normative persist-before-sign sequence is:

1. construct the deterministic binding from fully resolved exact children;
2. atomically persist the complete pending local account state, exact binding,
   candidate/retry lineage, readiness-input leaves, and one reserved readiness-
   signing operation under protected storage;
3. reopen that transaction from storage and byte-/key-match every canonical
   public projection, locally required protection predicate, and actual private-
   key handle/state, rather than trusting live process memory; those handles and
   provider details remain outside the readiness core/digest;
4. construct and strict-hybrid-sign the readiness core once with the exact
   provisioning-auth keyset;
5. durably persist the exact randomized proof bytes and a
   `SIGNED_NOT_EMITTED`-equivalent fact before any egress; and
6. submit only the exact persisted binding/readiness artifacts through the
   later dedicated authenticated fresh-activation endpoint, gated by the
   creation principal/session and exact activation lineage. Retry returns
   identical bytes and never reruns signing or randomness.

A crash before durable signing-operation reservation may retry only from a
proven wholly empty slot. Missing or ambiguous state after reservation freezes
or terminalizes the candidate; it never re-signs. Backend staging is inert,
single-assignment, and private. A crash after winning server CAS but before the
local active flip recovers only through the exact stored CAS result, then
durably flips the matching pending local transaction active. The app reports
logged-in state only after both steps. Lost or mismatched protected keys cannot
be treated as logged in merely because backend state committed. "Logged in"
does not claim hardware backing, forensic durability, non-exportability, or
future availability.

The final current `AccountAccessIssuer` authorization and winning CAS remain the
sole creation authority. The client reopens and recomputes every local-only leaf
before readiness signing and again before local activation. The issuer/CAS does
not receive those private contents: it verifies the exact readiness core,
versioned profile, strict-hybrid proof, typed local-leaf digests and byte
identity, and recomputes every server-visible raw child. It rejects wrong
family/context, server-visible digest-only resolver substitution, mixed
provisioning revisions or key generations, retired/reused tuples, stale or
consumed challenge, certificate/checkpoint drift, expired shared fence,
untrusted clock, changed signed readiness bytes/digests, reachability/lineage
conflict, changed retry bytes, missing exact proof, partial output, or any
pre-CAS publication. The CAS atomically creates the binding/readiness together
with the complete account output aggregate. A compromised client can still lie
about the local-only readiness facts; this contract does not claim otherwise.

This boundary does not add hardware or platform attestation. Such attestation
would create a separate cross-platform privacy, vendor-root, device-linkability,
availability, and recovery trust contract. It may be proposed later as an
explicit hardened policy, but it is not the default and cannot silently
strengthen the honest-client readiness claim.

Binding, readiness, child leaves, local receipts, and all failure predicates
remain account-private, access-gated, and non-oracular. They are absent from
discovery, standalone listing/lookup, reachability/public relationship surfaces,
ordinary APIs, safe inspector, logs, telemetry, errors, and publication
payloads. Their only permitted transport is the later dedicated authenticated
fresh-activation endpoint described above. Applicable backend-private staged
artifacts and compact anchors inherit the accepted activation retention/restore
minima and permanent exact no-reuse/winner rules. Local-only leaf contents,
platform handles, and readback receipts follow protected-local-storage recovery
and finality needs; they are never uploaded, reconstructed, or retained merely
because a backend tombstone survives. Missing backend facts mean unknown/
freeze, mismatch quarantines, old-only restore cannot activate, and no deleted
local/private artifact is reconstructed from a digest.

Focused authority/storage/lifecycle, dependency/DAG/cross-document, and
adversarial privacy/product-claims reviews returned `SHIP`. Every finding is
handled; none is pending or rejected. Broader activation and M8-019 remain
`REVISE` pending the ordered later gates.

This correction allocates no core length/layout, family, encoding/frame,
object/schema/digest/evidence purpose, TBS/proof/carrier, readiness-profile id,
child schema, suite/provider/vector, transport/API, storage enum, consent, final
authorization, or result value. Exact numeric allocation remains blocked by the
ordered prerequisites above. At this checkpoint the next owner gate was the
exact fresh challenge-issuance and provisioning-response evidence construction;
the accepted semantic construction immediately below supersedes that next
step, and the four readiness-input leaves remain later.

### Fresh challenge and provisioning-auth semantic construction

The project owner accepted this semantic/structural gate on 2026-07-21. The
construction is `SHIP`; every permanent allocation remains `REVISE`. It fixes
the following exact total sizes and containment without prematurely assigning
the deferred field-offset map or numeric registries:

- fresh activation challenge header core: 240 octets;
- plaintext: exactly 64 octets, one independent 32-octet challenge secret and
  one independent 32-octet plaintext nonce, with canonical order and offsets
  deferred;
- conditional X-Wing/ChaCha envelope core: 1,444 octets;
- fresh challenger issuance core: 200 octets;
- indivisible fresh challenge carrier: 5,227 octets, containing the complete
  envelope core, raw issuance core, and one complete 3,567-octet
  `ProvisioningChallenger` service-authority proof; and
- a distinct provisional semantic provisioning-auth evidence family,
  provisionally labeled `SRPA-1`: a 368-octet response core, 254-octet TBS,
  3,647-octet strict-hybrid proof, and indivisible 4,031-octet response
  carrier. The provisional label allocates no ASCII magic, encoding/version
  id, family dispatch, or permanent family identity.

For the leading but still conditional X-Wing/ChaCha framing, the envelope
arithmetic is:

```text
240-byte header
+ 1,120-byte X-Wing encapsulation
+ 4-byte ciphertext-length field
+ 80-byte ciphertext (64-byte plaintext + 16-byte ChaCha tag)
= 1,444 bytes
```

The outer structural arithmetic is:

```text
challenge carrier        = 16 + 1,444 + 200 + 3,567 = 5,227 bytes
provisional-family proof = 16 + 254 + 3,377         = 3,647 bytes
response carrier         = 16 + 368 + 3,647         = 4,031 bytes
```

The 3,377-octet provisional-family component is the accepted strict Ed25519-
then-ML-DSA-65 signature set over one identical TBS. Each shown 16-octet
structural prefix is
part of the accepted total and containment. Its exact bytes, registry meaning,
and permanent assignment remain deferred. The ciphertext-length encoding and
the 64-plus-16 ciphertext/tag interpretation remain conditional on the atomic
suite/framing package. No prefix bytes or wire value are assigned here. The
displayed `240 + 1,120 + 4 + 80` sequence proves arithmetic and containment
only; it fixes no canonical field order or offset.

The logical fields and transitive dependencies remain exactly those described
in the preceding fresh-challenger and binding/readiness sections. This gate
does not invent or freeze an additional field-offset map. Issuance, response,
readiness, final authorization, and CAS validation require every dependency as
raw canonical bytes under its exact family. Each validator strictly parses and
locally recomputes those bytes and byte-compares every typed digest, key
identity/generation, and lineage value. A digest, id, resolver result, global
key lookup, or same-width substitute alone grants no authority and cannot
satisfy dependency closure.

The typed plaintext-content digest remains confidential until it is included
in the strict-hybrid signed provisioning-auth response. It is absent from the
challenge header, envelope metadata, issuance core and proof, and the complete
challenge carrier. Consequently possession of the provisioning-auth signing
keys cannot bypass X-Wing decapsulation: an accepted response requires recovery
of the exact secret plaintext and a signature over its typed content digest.
This proves only the accepted KEM and provisioning-auth possession claims at
response time; it does not prove persistence or create account, grant, Genesis,
readiness, or activation authority.

This gate assigns no permanent family/frame/object/schema/digest/evidence id,
HPKE purpose, exact envelope/header/carrier prefix, suite id, provider,
provider-assurance claim, ciphertext encoding, or vector. Exact field offsets
and encodings remain deferred. They MUST be allocated atomically with the
complete fresh HPKE framing and purpose matrix, one immutable application
suite, provider assurance, and positive/negative vectors. That package is the
next prerequisite; the four readiness-input leaves follow it, before exact
binding/readiness allocation, Genesis consent, and final activation. Focused
security/authority/privacy, byte-arithmetic/canonical-parser, and cross-document
consistency rechecks returned `SHIP`; every finding is handled, with none
pending or rejected. Broader fresh activation and M8-019 remain `REVISE`.

### F1 non-wire qualification boundary

The project owner accepted F1 on 2026-07-21 as the exact candidate used to build the
qualification manifest, vectors, provider evidence, and state-machine tests.
The complete candidate field maps, fixture prefixes, closed fresh-purpose
matrix, distinct SRPA response framing, suite-namespace separation, and
qualification gates are normative for that package in
`../project/handoffs/m8-019-f1-non-wire-qualification-contract-2026-07-21.md`.

This acceptance is not a wire allocation. Candidate fixture values remain
rejected by every ordinary registry, parser, runtime, persistent state, and
transport. The application HPKE suite, SRAE service-authority suite, and SRPA
provisioning-auth suite use distinct manifest namespaces; none may alias or
select another. The SRPA response remains a separate evidence family rather
than inheriting SRAE service authority or SRBE relationship-role semantics.

Permanent family/prefix/registry/suite/provider/transport assignment remains
`REVISE` until one immutable package passes deterministic sender/receiver and
cross-provider vectors, the full negative and replay/state-machine matrix,
normalized fail-closed provider checks, live macOS/Windows/Android evidence,
and the separate numeric SRAE service-suite gate. Only then may the permanent
values be proposed atomically. The four readiness-input leaves still follow
that qualification gate. Focused post-edit byte-completeness, suite-namespace/
authority, replay, and cross-document review returned `SHIP`; all findings are
handled, with none pending or rejected.

The provider-free executable skeleton is now at
`ref/m8-023-step3-frozen:tools/m8_019_f1_qualification`. It proves deterministic construction and
package integrity for the fixed F1 frames, not the candidate algorithms. Its
encapsulation, ciphertext/tag, and signature-component slots are explicit
public synthetic placeholders. Its canonical manifest and acyclic vector/
package digests are byte-exact and immutable under verification, while crypto
providers, independent interoperability, native error normalization, live
macOS/Windows/Android, raw authority closure, the full closed-purpose negative
matrix, challenge-ledger/state/retry behavior, and retained-certificate
successor behavior remain explicitly `incomplete`. The first adversarial
review's manifest-claim and status-wording findings are fixed; the follow-up
correctness recheck returned `SHIP`, with no pending or rejected findings. This
checkpoint does not relax any permanent-allocation or production gate above.

The next executable checkpoint replaces those placeholders with real local
Rust-provider outputs. It runs deterministic HPKE Base/X-Wing/HKDF-SHA-256/
ChaCha20-Poly1305 and strict pure-Ed25519 plus deterministic empty-context
ML-DSA-65, including the exact X25519 canonical/low-order precheck and normalized
ML-KEM/AEAD failure categories. Its final adversarial recheck returned `SHIP`.
This advances only local provider execution from placeholder to `partial`;
independent interoperability, immutable provider/build provenance, native/live
platforms, and every authority/state gate remain incomplete.

An isolated CIRCL v1.6.1 comparator now adds two-way, byte-identical HPKE and
strict-hybrid proof evidence on darwin/arm64. Its separate acyclic evidence
package binds the base package, comparator sources and provider provenance,
every output and normalized negative result, CIRCL's receipt, Rust's strict
verification receipt, and an external final digest. The base manifest remains
`incomplete` because base generation does not execute CIRCL. Final adversarial
verdict is `SHIP`; this does not imply native FFI parity, another platform,
live Windows/Android, or any authority/state completion.

An adjacent local Rust build-content package now binds the exact darwin/arm64
qualification sources, active lock-matching dependency/archive/license closure,
selected toolchain/linker/SDK identity, allowlist-only environment, two byte-
identical clean offline builds, retained binary, and exact base verification/
regeneration. The first review found and the implementation fixed an unbound
encoded-Rust-flags path; final verdict is `SHIP` with no pending finding. This
is unsigned same-host content evidence only, not authenticated build origin,
cross-host reproducibility, hermetic closure, native/live execution, or a
production provider claim.

For existing-account enrollment, activation is one compare-and-set transition
that consumes the exact challenge,
appends the authority-selected DeviceSet mutation, and creates the immutable
`ProvisioningIdentityBinding`. Credential activation atomically consumes the
one-use account-access authorization, enables exactly one grant, fixes its
capability and future-only boundary, creates one binding, publishes the exact
pending private reachability record, appends one link, advances the head, and
durably creates the complete owner-private security event named by
`private_security_event_id`. That event is the exact immutable deterministic
projection shown above of the already authenticated
`CredentialFutureOnlyDeviceActivation`: its class is fixed, every listed value
is copied or derived exactly, and no caller-supplied event body, omitted field,
alternate label, or later rewrite is accepted. The activation content digest is
acyclic because the activation carries only the predetermined event id, not the
projected event body or digest. Security-event creation is part of the atomic
CAS and is mandatory; notification delivery is asynchronous and non-blocking,
and delivery failure or delay cannot roll back or invalidate an otherwise
accepted activation. Before requesting this CAS, the
device persist-before-signs one `FutureOnlyLoggedInReadinessCommitment` over its
protected local grant state, account identity/profile state, device-owned
protocol/request-inbox public bundle, pending reachability record, and complete
provisioning binding. The CAS and final activation proof bind that commitment.
It leaves no enabled grant, binding, published reachability, or partially
consumed authorization on failure. Any
predecessor, grant, capability, request, account-access security policy,
challenge, or key-state drift requires a fresh ceremony. Exact duplicate bytes
return the stored result; reused identities with different bytes conflict and
quarantine. Packages, attempts, receipts, replacement, and revocation resolve
both key families through the exact accepted binding digest. They never combine
independently selected current keys.

Default account access is a product invariant: successful strong account
authentication completes without another active sigRelay device, preserved
session, relationship secret, or mandatory cooling-off delay. Key generation,
protected local persistence, account/profile restoration, device-owned
protocol/request-inbox setup, provisioning challenge response, and private
reachability publication are one automatic login setup, not a second human
approval ceremony. The application reports the device logged in and usable only
after its local state is durable and the exact activation/readiness CAS is
accepted. A transient retry may remain in automatic setup, but it cannot ask
for an old device or another human approval under the default policy. The
resulting device is independently usable for account state, new relationships,
and newly established future messaging. The durable security event MUST remain
available through the account's accepted private security-event surface.
Existing devices or configured private account channels SHOULD receive a
private notification and revocation route asynchronously, but notification is
detection, not authorization, an activation gate, proof of receipt, remote
erasure, or rollback.

This convenience has an explicit cost: compromise of accepted account-access
factors may enroll a prospective device with the exact default user-device
capabilities, including any separately accepted transitive device-management
power. It still does not reveal old relationship secrets or prove old
cryptographic continuity. Existing relationships for which no trusted device or
deliberately designed E2EE backup retains the necessary secrets enter the
already specified fresh rebootstrap path and require explicit peer acceptance.
Canonical account/route continuity is transport continuity only; it cannot
silently upgrade the new device into old sender, receive, control, history, or
package authority.

An account MAY offer a prior opt-in hardened new-device policy, including
existing-device or recovery-factor co-approval, a non-service challenger, a
cooling-off delay, or delayed security-sensitive capabilities. The selected
mode, monotonic policy revision, exact requirements, and any `not_before` value
are authenticated in the enrollment authorization and rechecked by the CAS. A
weaker login cannot disable, bypass, reset, or silently fall back from hardened
mode; loss of an opted-in factor enters its separately accepted recovery path.
No implementation convenience may turn any of these controls into the default.
These downgrade and capability-integrity claims are conditional on the future
account-access contract supplying an owner-verifiable issuer trust anchor, an
authenticated monotonic policy checkpoint, and a locally accepted capability-
template registry. Until those exist, a compromised or solely authoritative
backend/account-access issuer may mint or fork enrollment, policy, and
capability state; M8-019 claims only that honest implementations reject variant
or stale state under the artifact they were given.

Against a non-colluding authorized challenger, this ceremony demonstrates joint
protocol control of both private-key families at enrollment time. Because the
challenger knows the plaintext, a challenger that discloses it to an auth-key
holder can defeat that inference without X-Wing private-key use. The ceremony
also does not prove hardware co-residency, non-exportability, one human
controller, honest software, or continued possession; online relay between
cooperating holders remains possible without separately accepted attestation.
The role topology, environment-scoped profile bootstrap, service-authority
algorithm/strict-composition choice, distinct service semantic types, and fixed
3,377-octet component codec above are closed. Exact SRAE-1 dispatch, typed
canonical SHA-384 semantic-core digest framing, stable service roles, and the
174-octet service TBS are also closed. The exact initial challenge-issuance core
and its permanent tuple are closed. The exact outer wrapper, external proof
digest, and initial inline/reference behavior are also closed; remaining
service-core schemas and their required permanent object/schema/digest-purpose/
evidence-purpose assignments, service suite id, key-successor evidence,
policy/profile encoding for the accepted service-authority timing rules,
current-grant rotate/recover capability names, entitlement-preserving auth-
recovery authority, separately typed recovered-account future-only authority,
account-recovery factor/delay/policy semantics, and exact byte layouts remain
open. Initial challenge TTL and operational replay retention are closed above.

Each provisioning identity has one monotonically increasing binding revision
containing independently versioned HPKE and auth subkeys. Every accepted
successor sets `successor_binding_revision = predecessor_binding_revision + 1`.
A carried subkey retains the identical SRPV public-key/verifier profile, key
id, generation, and public bytes. A rotated subkey uses a fresh id and public
key and advances only that family's generation by exactly one. At least one
family must rotate; a no-op,
skipped generation, rewritten carried tuple, or profile reinterpretation fails
closed. KEM-public-key or auth-verifier profile migration is a separately typed
transition; the full application suite remains a later gate.

The transition matrix is fail-closed:

- `normal_rotation` with HPKE carried requires auth rotation; it may preserve
  entitlement when the HPKE tuple remains trusted;
- `planned_hpke_rotation` requires a current unfenced predecessor with a
  trusted/available HPKE tuple, HPKE rotated, exactly two independent old/new
  challenges, and
  `preserve_existing_entitlement`; auth may carry byte-for-byte while trusted or
  rotate under the ordinary generation rules;
- `auth_unavailable` and `auth_suspected_compromise` require HPKE carried
  byte-for-byte and auth rotated; preservation is permitted only while that
  HPKE tuple remains trusted;
- `hpke_unavailable` and `hpke_suspected_compromise` require HPKE rotated and
  `future_only_per_relationship`; auth may carry only if it remains trusted;
- `total_device_loss` and `total_device_compromise` require both families
  rotated and `future_only_per_relationship`; and
- no class may carry a family it declares unavailable or compromised, the
  changed-family bitmap must exactly match the two actions, and every unlisted
  combination is invalid.

The transition-to-evidence schema matrix is also closed:

- `normal_rotation` with HPKE carried, `auth_unavailable`, and
  `auth_suspected_compromise` require exactly one
  `ProvisioningIdentitySuccessorSingleHpkeChallengeEnvelope` with role
  `carried_hpke_possession`, one single-challenge issuance authorization, and
  one `ProvisioningIdentitySuccessorResponse`; every dual object is forbidden;
- `hpke_unavailable`, `hpke_suspected_compromise`, `total_device_loss`, and
  `total_device_compromise` require exactly one single challenge with role
  `future_only_successor_hpke_possession` plus the same single response family;
  every carried-key or dual object is forbidden; and
- `planned_hpke_rotation` requires exactly the two planned role-labelled
  envelopes, one dual issuance authorization, and one
  `ProvisioningIdentitySuccessorDualChallengeResponse`; every single-challenge
  or single-response object is forbidden.

The successor authorization core directly carries the matrix-selected evidence
family and exact response/evidence digests. The binding directly names that
family and response digest and commits the evidence digest transitively through
`successor_authorization_core_digest`. A family/transition mismatch, omitted/
extra object, wrong challenge role, or digest computed from the other family
fails before signature verification or CAS.

The candidate symbolic successor family implementing that accepted lifecycle
decision is:

```text
ProvisioningIdentitySuccessorRequestCore = {
  protocol_family, schema_version, environment_id,
  replacement_id, account_id, provisioning_identity_id,
  predecessor_binding_revision, predecessor_binding_digest,
  successor_binding_revision = predecessor_binding_revision + 1,
  transition_class = normal_rotation | auth_unavailable |
                     planned_hpke_rotation |
                     auth_suspected_compromise | hpke_unavailable |
                     hpke_suspected_compromise | total_device_loss |
                     total_device_compromise,
  predecessor_complete_hpke_tuple,
  predecessor_complete_auth_tuple,
  successor_hpke_action = carry | rotate,
  successor_complete_hpke_tuple,
  successor_auth_action = carry | rotate,
  successor_complete_auth_tuple,
  changed_family_bitmap,
  continuity_policy = preserve_existing_entitlement |
                      future_only_per_relationship,
  expected_device_set_head_digest, expected_device_set_revision,
  expected_eligible_set_revision, expected_capability_snapshot_digest,
  acting_grant_id, acting_grant_generation,
  required_replacement_capability,
  grant_counter, client_mutation_id, request_nonce
}
ProvisioningIdentitySuccessorSingleHpkeChallengeHeaderCore = {
  replacement_id, successor_request_content_digest,
  challenge_role = carried_hpke_possession |
                   future_only_successor_hpke_possession,
  challenge_id,
  recipient_hpke_key_id, recipient_hpke_key_generation,
  recipient_key_binding_content_digest,
  challenger_capability_core_digest,
  expected_predecessor_binding_digest,
  expected_device_set_head_digest, expected_device_set_revision,
  expires_at, plaintext_length_bucket
}
ProvisioningIdentitySuccessorSingleHpkeChallengePlaintext = {
  challenge_secret_256, challenge_plaintext_nonce
}
ProvisioningIdentitySuccessorSingleHpkeChallengeEnvelope = {
  challenge_header_core, hpke_encapsulation,
  ciphertext_length, ciphertext, ciphertext_digest,
  challenge_envelope_digest
}
ProvisioningIdentitySuccessorSingleChallengeIssuanceCore = {
  replacement_id, successor_request_content_digest,
  challenge_role, challenge_id, challenge_envelope_digest,
  challenger_capability_core_digest,
  expected_predecessor_binding_digest,
  expected_device_set_head_digest, expected_device_set_revision,
  expires_at, issuance_nonce
}
ProvisioningIdentitySuccessorSingleChallengeIssuanceAuthorization =
  ProvisioningChallengerIssuanceProof(
    ProvisioningIdentitySuccessorSingleChallengeIssuanceCore)
ProvisioningIdentitySuccessorResponseCore = {
  replacement_id, successor_request_content_digest,
  single_challenge_issuance_core_digest,
  challenge_role, challenge_id, challenge_envelope_digest,
  challenge_plaintext_content_digest,
  predecessor_binding_digest, successor_binding_revision,
  exact_successor_hpke_tuple, exact_successor_auth_tuple,
  continuity_policy, response_nonce
}
ProvisioningIdentitySuccessorResponse =
  StrictHybridSuccessorAuthProof(
    ProvisioningIdentitySuccessorResponseCore)
ProvisioningIdentitySuccessorHpkeChallengeHeaderCore = {
  replacement_id, successor_request_content_digest,
  challenge_set_id,
  challenge_role = predecessor_hpke_continuity |
                   successor_hpke_possession,
  challenge_id,
  recipient_hpke_key_id, recipient_hpke_key_generation,
  recipient_key_binding_content_digest,
  challenger_capability_core_digest,
  expected_predecessor_binding_digest,
  expected_device_set_head_digest, expected_device_set_revision,
  expires_at, plaintext_length_bucket
}
ProvisioningIdentitySuccessorHpkeChallengePlaintext = {
  challenge_secret_256, challenge_plaintext_nonce
}
ProvisioningIdentitySuccessorHpkeChallengeEnvelope = {
  challenge_header_core, hpke_encapsulation,
  ciphertext_length, ciphertext, ciphertext_digest,
  challenge_envelope_digest
}
ProvisioningIdentitySuccessorDualChallengeIssuanceCore = {
  replacement_id, successor_request_content_digest,
  challenge_set_id,
  ordered_challenge_envelopes = [
    { predecessor_hpke_continuity,
      predecessor_challenge_id, predecessor_challenge_envelope_digest },
    { successor_hpke_possession,
      successor_challenge_id, successor_challenge_envelope_digest }
  ],
  challenger_capability_core_digest,
  expected_predecessor_binding_digest,
  expected_device_set_head_digest, expected_device_set_revision,
  expires_at, issuance_nonce
}
ProvisioningIdentitySuccessorDualChallengeIssuanceAuthorization =
  ProvisioningChallengerIssuanceProof(
    ProvisioningIdentitySuccessorDualChallengeIssuanceCore)
ProvisioningIdentitySuccessorDualChallengeResponseCore = {
  replacement_id, successor_request_content_digest,
  challenge_set_id,
  dual_challenge_issuance_core_digest,
  ordered_required_challenge_evidence = [
    { predecessor_hpke_continuity,
      predecessor_challenge_id, predecessor_challenge_envelope_digest,
      predecessor_challenge_plaintext_content_digest,
      predecessor_binding_digest },
    { successor_hpke_possession,
      successor_challenge_id, successor_challenge_envelope_digest,
      successor_challenge_plaintext_content_digest,
      successor_request_content_digest }
  ],
  predecessor_binding_digest, successor_binding_revision,
  exact_successor_hpke_tuple, exact_successor_auth_tuple,
  continuity_policy, response_nonce
}
ProvisioningIdentitySuccessorDualChallengeResponse =
  StrictHybridSuccessorAuthProof(
    ProvisioningIdentitySuccessorDualChallengeResponseCore)
ProvisioningIdentitySuccessorAuthorizationCore = {
  replacement_id, successor_request_content_digest,
  selected_evidence_family = single_successor_challenge |
                             planned_dual_hpke_challenge,
  selected_successor_response_digest,
  selected_challenge_evidence_digest,
  predecessor_binding_digest, successor_binding_revision,
  continuity_policy,
  expected_device_set_head_digest, expected_device_set_revision,
  expected_capability_snapshot_digest,
  acting_grant_id, acting_grant_generation,
  grant_counter, client_mutation_id, authorization_nonce
}
ProvisioningIdentitySuccessorBinding = {
  provisioning_identity_id, successor_binding_revision,
  predecessor_binding_digest,
  successor_request_content_digest,
  selected_evidence_family, selected_successor_response_digest,
  successor_authorization_core_digest,
  current_grant_authorization_digest,
  predecessor_auth_authorization_digest_or_absent_marker,
  exact_successor_hpke_tuple, exact_successor_auth_tuple,
  hpke_action, auth_action, continuity_policy,
  effective_device_set_revision, activating_mutation_id
}
```

The successor binding names the predetermined next DeviceSet revision and
mutation id but not the resulting link digest; the `DeviceSetLink` commits the
completed successor-binding digest. This keeps the construction acyclic. One
DeviceSet CAS consumes every challenge, advances the grant counter, fixes the
predecessor cutoff revision, supersedes the predecessor, and activates exactly
one complete successor. Crossed concurrent successors never merge: one exact
branch wins and every losing branch must restart from that winner.

Normal rotation or isolated non-compromise auth unavailability leaves the
predecessor current until the activation CAS. HPKE unavailability, any suspected
auth/HPKE compromise, and total-device loss or compromise instead
require an earlier current-grant-authorized recovery-fence DeviceSet mutation
that immediately disables the predecessor from all provisioning operations and
may leave the identity with no active binding while repair continues. The
successor request then names that exact fenced head. A compromised binding is
never kept active merely to complete its replacement ceremony.

An auth-only successor carries the complete HPKE tuple byte-for-byte, rotates
only the auth generation, and runs a fresh one-use challenge to that carried
HPKE key whose response is signed by the proposed new auth keyset. Normal
rotation also requires the still-trusted predecessor auth keyset to sign the
exact successor authorization core. If the predecessor auth key is unavailable
or suspected compromised, its proof uses one canonical absent marker and a
separately typed current recovery-capable grant authorization is required; the
exact capability and whether it must come from another enabled device remain
open. Against the accepted non-colluding-challenger assumption, successful CAS
may preserve the relationship entitlement boundary during normal auth rotation
or auth-only recovery only when the carried HPKE tuple remains trusted and any
suspected compromise is explicitly scoped to auth.

When the predecessor auth tuple remains trusted, the authorization binding must
contain and verify its exact proof digest. When that tuple is unavailable,
suspected compromised, or part of total-device loss/compromise, the binding must
contain the one schema-defined absent marker, the proof field is absent, and any
supplied predecessor-proof bytes fail closed. No implementation accepts,
persists, or hashes arbitrary "ignored" proof material.

A `planned_hpke_rotation` is one indivisible dual-challenge transaction. The
predecessor HPKE challenge uses the recomputed `content_digest` of the complete
verified predecessor binding as its recipient binding. The successor challenge
uses the verified, grant-authorized successor-request `content_digest` as its
challenge-only pending binding. Both use the dedicated successor-continuity
purpose but distinct role-labelled operation identities and headers in Info/AAD.

The challenger independently generates the two 256-bit secrets, plaintext
nonces, challenge ids, and HPKE randomness and persists the two envelopes in
fixed predecessor-then-successor order. Equal secrets, duplicate ids or
envelopes, reused encapsulations, missing/extra entries, reversed roles, or
cross-request/binding evidence fail closed. Only after both envelope digests
exist does one challenger issuance authorization bind the exact ordered pair.
The proposed successor auth keyset then signs one response containing both
envelope digests, both plaintext-content digests, both exact recipient roles/
tuples, the issuance authorization, and the complete successor request.

The successor-auth response proves neither account permission nor predecessor
authorization. Current grant/DeviceSet authority and the trusted predecessor
auth proof over the final successor authorization core remain independently
mandatory. If auth rotates too, the new auth key signs the dual response and the
old trusted auth key signs the authorization core; if auth carries, the same
keyset signs both under distinct typed domains. One CAS verifies and consumes
the complete challenge set and both authorities before activating the successor.

Missing, undecryptable, expired, consumed, or stale evidence for either HPKE key
aborts the entire continuity operation. The request cannot change from
`preserve_existing_entitlement` to future-only, and no successful half,
re-sealed envelope, re-signed response, or losing-CAS evidence is reused. If the
old HPKE key is missing or becomes suspect halfway through, the branch is
tombstoned. Current typed recovery authority may authorize a new replacement,
but only after immediate fencing and under a fresh replacement id, request,
challenge, counter, and `hpke_unavailable` or
`hpke_suspected_compromise` transition from the fenced head. A later separately
typed account-access/recovery authorization may enter only a fresh future-only
device branch; a generic `reauthenticated` boolean is not evidence. Account
authentication proves permission to create the authorized future-only state;
it never proves old-key control, destruction, or continuity. If no current
recovery-capable grant remains, the exact broader account-recovery construction
is outside M8-019.
No absent marker, predecessor-auth signature, old public key, historical
enrollment, receipt, or successor-key challenge substitutes for the predecessor
HPKE challenge. Once the failed branch is fenced or recovery activates, later
rediscovery of the old key cannot resurrect that continuity operation.

Entitlement preservation never makes old-binding packages or receipts valid
under the successor. Activation fences the predecessor from new production,
list, retrieval, install, rejection, and receipt mutations. Uninstalled state
must be issued again in a fresh attempt/package encrypted to the same carried
HPKE key but naming the new complete binding and auth generation. Already
accepted receipts remain immutable historical evidence; a first-submitted late
old-binding receipt cannot mutate successor state.

HPKE loss or suspected HPKE compromise is always future-only. Old packages are
treated as possibly exposed, every role they could carry rotates where
applicable, peer adoption completes, and only future successor state is
provisioned. Total-device loss/compromise is likewise future-only and accepts
no predecessor proof. Successful planned rotation with the trusted predecessor
key available may preserve the existing entitlement boundary, but never old
package bytes or guaranteed historical availability. Fresh attempts/packages
must be authorized and encrypted to the successor HPKE key while naming the new
complete binding. The backend cannot transform old ciphertext or reconstruct
missing state, and the rotation itself requires no peer-visible relationship-
role change.

Against a non-colluding authorized challenger, successful atomic verification
demonstrates coordinated protocol access to the exact trusted predecessor HPKE
key and exact successor HPKE key, bound by successor auth, predecessor auth, and
current account grant authority. It does not prove exclusive possession,
uncompromised keys, same hardware/human, secure deletion, continued possession,
old-ciphertext validity, or historical-data availability. A challenger that
discloses both plaintexts to the successor-auth holder defeats the possession
inference, just as in the enrollment ceremony.

Replacement and revocation always require current enabled grant authority with
the exact typed capability and exact DeviceSet/capability/CAS state. Exact retry
reuses every persisted request, challenge, response, authorization, and
randomized ML-DSA byte. Re-signing, rebasing a losing successor, or reusing any
identity with different bytes is a new conflict, never a retry. Grant ids and
capability proofs never cross the owner/backend boundary.

The following block is retained as historical design context. Its
`DeviceSetGenesis` shape, Genesis nonce, signer vocabulary, and symbolic
`DeviceSetGenesisAuthorization` are superseded by the accepted exact Genesis
gate above and MUST NOT be used as current architecture. The `DeviceSetLink`
shape remains non-canonical and unallocated:

```text
DeviceSetGenesis = {
  chain_id, environment_id, schema_version,
  internal_account_id, revision = 0, eligible_set_revision = 0,
  initial_authorized_signer_grant_id,
  grant_authorization_key_id, grant_generation,
  complete_eligible_set_commitment, messaging_capability_commitment,
  relationship_control_capability_commitment,
  genesis_nonce
}
DeviceSetLink = {
  chain_id, environment_id, schema_version, internal_account_id,
  revision = predecessor_revision + 1,
  eligible_set_revision,
  predecessor_link_digest,
  mutation_id, client_mutation_id,
  mutation_class = grant_enable | grant_disable | capability_change
                 | provisioning_identity_enroll
                 | credential_authenticated_future_only_grant_enable
                 | provisioning_identity_replace
                 | provisioning_identity_revoke | signer_transfer
                 | explicit_lost_signer_recovery,
  mutation_object_digest,
  complete_eligible_set_commitment,
  messaging_capability_commitment,
  relationship_control_capability_commitment,
  authorization_actor =
    { current_grant,
      authorized_signer_grant_id,
      grant_authorization_key_id, grant_generation,
      mutation_counter }
    | { account_access_future_only,
        account_access_authorization_id,
        account_access_issuer_id, account_access_issuer_key_id,
        account_access_issuer_key_generation,
        account_access_operation_id },
  successor_authorized_signer_grant_id_or_absent_marker,
  transfer_or_recovery_proof_digest_or_absent_marker,
  link_nonce
}
DeviceSetLinkAuthorization =
  CurrentGrantLinkAuthorization(
    Sign(current_grant_key,
      H(DeviceSetLink, "device-set-link-authorizes")))
  | AccountAccessFutureOnlyActivationAuthorization
DeviceSetGenesisAuthorization = Sign(initial_grant_key,
  H(DeviceSetGenesis, "device-set-genesis-authorizes"))
```

The historical statement that Genesis requires an authorizing initial-grant
signature is rejected. The accepted future
`InitialGrantGenesisConsentProof` proves prospective possession and consent
only; final current-issuer authorization plus the winning activation CAS is the
sole creation authority. Except for the closed credential-authenticated future-only grant-enable
branch, any **current enabled grant** with the typed
`device_set_management` capability may append the next link; authorization is
not restricted to the signer named by the previous head. This avoids an old-
head-device availability bottleneck while retaining a signed actor and exact
capability check on every mutation. `signer_transfer` changes the preferred
diagnostic signer only and requires old/new signatures plus new-key possession;
ordinary append authority still comes from current typed grants. Explicit lost-
signer recovery is a separately typed, user-approved current-grant mutation and
never lets the backend invent authority.

The account-access activation-authorization union arm is valid only for the one exact
`credential_authenticated_future_only_grant_enable` mutation committed by its
request and activation object. The enrollment request is only a proposal; the
completed enrollment must use a later distinct mutation semantic core. It
authenticates both the exact activation
aggregate and final link bytes; the preliminary enrollment authorization alone
cannot append. This branch selects the `account_access_future_only` actor
variant, the proposed grant as diagnostic successor signer, and canonical
absence for transfer/recovery proof. It contains no acting-grant identity, key,
capability, or per-grant counter. The resulting post-state is recomputed from
the authenticated request and predecessor head. Against a valid owner-
verifiable account-access trust anchor/checkpoint and local capability registry,
the new device accepts no backend-selected capabilities, identities,
commitments, or link nonce. Until the separate account-access proof construction
supplies those semantics, this contract claims neither malicious-backend fork
resistance nor policy/capability downgrade resistance for a device whose first
view of the account arrives through credential login; a compromised issuer may
mint future-only enrollment state even though it still cannot reconstruct old
relationship secrets.

The backend CAS always requires exact current chain id, predecessor digest,
revision, eligible-set revision, and unique random `client_mutation_id`. The
current-grant actor additionally requires exact acting grant generation/key/
capability and strictly next per-grant `mutation_counter`. The account-access
actor instead requires the exact unconsumed enrollment and activation
authorizations, authentication/security-policy revisions, time gate, one-use
operation id, and canonical absence of every acting-grant field. An exact
duplicate returns the stored link; reuse with different bytes, sibling links,
counter/operation replay, actor-variant mismatch, or concurrent disable,
capability, or security-policy drift mutates nothing and quarantines the
conflict where authenticated. At one atomic linearization
point, grant enablement, complete provisioning-identity binding, capability
bits, chain link/head, and eligible-set revision become current together. A
disable racing an append wins only if its CAS linearizes first; otherwise it
retries against the new head, and no stale grant may append afterward. Older generations or
revisions cannot revive. The chain exposes no public inventory.

The eligible universe is the union of current enabled grants holding
`messaging_participation` **or** `relationship_control`; control-only devices
are valid members and receive only the control roles their capability permits.
The bootstrap-executing device on each side MUST hold both capabilities. It is
included in the fixed snapshot and local-readiness checks, installs its roles
locally, and is excluded only from sibling package slots. Therefore
`package_count` is exactly the number of other eligible devices in that side's
snapshot, including messaging-only and control-only siblings; zero is valid for
a one-device snapshot.

The producer snapshots one `eligible_set_revision` and creates an immutable
provisioning attempt plus complete batches and one package row per entitled
sibling under a backend compare-and-set against that revision. Any concurrent enablement,
disablement, key replacement, or entitlement change fails the CAS and requires
a fresh attempt; partial mutation cannot satisfy readiness. The owner-only view
returns opaque package/attempt state sufficient for reconciliation, never a
peer-visible or public member list, device count, label, platform, grant id, or
stable cross-relationship identifier.

An authorized producer may see the opaque eligible slots and exact count for
its own account and this one provisioning attempt because it must build and
reconcile a complete batch. That account-private visibility is not shared with
the peer, public/client-readable tables, unauthorized sibling capabilities,
ordinary sender APIs, safe inspector/debug output, logs, or telemetry. Slot ids
are attempt-scoped and cannot be correlated across relationships or attempts.
No claim is made that package timing, total traffic, or repeated owner activity
hides device count from traffic analysis.

```text
ProvisioningAttemptCore = {
  attempt_id, bootstrap_instance_id, transcript_digest,
  fixed_device_set_head_digest, eligible_set_revision,
  initial_entitlement_boundary,
  capability_snapshot_digest,
  package_expires_at, package_count, batch_count,
  attempt_nonce
}
ProvisioningBatchCore = {
  attempt_id, batch_id, batch_index, batch_count,
  fixed_device_set_head_digest, eligible_set_revision,
  package_count
}
ProvisioningPackageHeaderCore = {
  provisioning_protocol_family, provisioning_schema_version,
  bootstrap_instance_id, bootstrap_transcript_digest,
  attempt_id, batch_id, package_id, opaque_recipient_slot,
  recipient_provisioning_identity_id, recipient_identity_binding_revision,
  recipient_provisioning_identity_binding_digest,
  recipient_provisioning_hpke_key_id, recipient_hpke_key_generation,
  fixed_device_set_head_digest, eligible_set_revision,
  pin_ack_digests, head_digests,
  initial_entitlement_boundary, capability_snapshot_digest,
  package_role_allowlist, package_expires_at,
  hpke_suite_id, plaintext_length_bucket
}
ProvisioningPackage = {
  package_header_core,
  hpke_encapsulation, ciphertext_length, ciphertext,
  ciphertext_digest, package_digest
}
ProvisioningBatch = {
  batch_core, ordered_package_digest_list, batch_digest
}
ProvisioningAttempt = {
  attempt_core, ordered_batch_digest_list, attempt_digest
}
ProvisioningAttemptAuthorizationCore = {
  attempt_id, attempt_digest,
  fixed_device_set_head_digest, eligible_set_revision,
  capability_snapshot_digest,
  producer_grant_id, producer_grant_generation,
  producer_provisioning_identity_id,
  producer_identity_binding_revision,
  producer_provisioning_identity_binding_digest,
  producer_auth_keyset_id, producer_auth_keyset_generation,
  required_provisioning_capability,
  grant_counter, client_mutation_id, authorization_nonce
}
ProvisioningAttemptAuthorization = {
  authorization_core,
  current_grant_authorization_over_exact_core,
  strict_hybrid_provisioning_auth_proof_over_exact_core
}
ProvisioningInstallReceiptCore =
  Installed {
    receipt_tag = "installed",
    attempt_authorization_digest, package_id, package_digest,
    recipient_provisioning_identity_id,
    recipient_identity_binding_revision,
    recipient_provisioning_identity_binding_digest,
    recipient_hpke_key_id, recipient_hpke_key_generation,
    recipient_auth_keyset_id, recipient_auth_keyset_generation,
    fixed_device_set_head_digest, capability_snapshot_digest,
    installed_entitlement_boundary, installed_role_allowlist,
    local_state_commitment, receipt_nonce
  }
| Rejected {
    receipt_tag = "rejected",
    attempt_authorization_digest, package_id, package_digest,
    recipient_provisioning_identity_id,
    recipient_identity_binding_revision,
    recipient_provisioning_identity_binding_digest,
    recipient_hpke_key_id, recipient_hpke_key_generation,
    recipient_auth_keyset_id, recipient_auth_keyset_generation,
    fixed_device_set_head_digest, capability_snapshot_digest,
    rejection_class = malformed | authentication_failed |
                      stale_or_ineligible | capability_mismatch |
                      local_conflict,
    receipt_nonce
  }
ProvisioningInstallReceipt =
  StrictHybridProvisioningAuthProof(ProvisioningInstallReceiptCore)
```

All digest and encryption preimages are acyclic. The mandatory construction
order is: (1) persist `ProvisioningAttemptCore`; (2) persist every
`ProvisioningBatchCore` and `ProvisioningPackageHeaderCore`; (3) recompute each
exact package-header content digest, construct the expected `HpkeInfoFrame` and
72-octet `HpkeAadFrame`, and HPKE-encrypt each canonical role payload using
those exact frames; the header core and resulting AAD exclude the encapsulation,
ciphertext, ciphertext digest, package digest, batch digest, and attempt digest;
(4) compute
`ciphertext_digest`; (5) compute `package_digest` over the domain, exact header
core, encapsulation, ciphertext length, ciphertext bytes, and ciphertext
digest; (6) compute each `batch_digest` over the domain, exact batch core, and
ordered package-digest list; and (7) compute `attempt_digest` over the domain,
exact attempt core, and ordered batch-digest list; and (8) persist one exact
`ProvisioningAttemptAuthorizationCore` over the completed attempt digest, then
obtain both the current grant authorization and producer provisioning-auth
strict-hybrid proof over that identical core. No object includes its own
digest in its digest preimage, and no earlier object commits to a digest not yet
constructible. Persist-before-send applies at every step.

The final attempt is valid only with both evidence classes over the identical
authorization core. The current grant proves present account capability and
authorizes backend mutation; the provisioning-auth proof identifies the
enrolled producer. Neither substitutes for the other, and Base-mode HPKE does
not authenticate the producer. The authorization is deliberately outside the
attempt digest it signs. Exact retry reuses persisted authorization and
signature bytes.

An `Installed` receipt is signed by the recipient provisioning-auth keyset only
after atomic install and its boundary, roles, and commitment describe exactly
the installed state. It proves that the enrolled auth-key holder made the
assertion; without a separately accepted encrypted receipt secret it does not
prove contemporaneous HPKE decryption, honest software, or truthful durable
installation. A cryptographically verifiable `Rejected` receipt may be sent
only while that auth keyset remains usable. It identifies the rejected package
and one bounded rejection class, but contains no installed boundary, installed
roles, local state commitment, plaintext state, or other claim that
installation occurred. Loss of the provisioning identity cannot produce a
signed key-loss receipt.
It is reported only through a newly grant-authorized
repair/re-enrollment flow; that report never acknowledges or deletes the old
package and proves neither non-installation nor non-possession of its contents.
List is cursor-idempotent by
`(opaque_recipient_slot, recipient_provisioning_identity_id,
recipient_identity_binding_revision, package_id)`; acknowledgement is exact
idempotency by `(package_id, package_digest, receipt_digest)`. A different
digest under any reused identity is quarantine. A producer crash before the
attempt CAS leaves no committed package; after CAS it reconstructs only from
persisted exact bytes and owner-only committed digests. A recipient persists
downloaded exact bytes before verify, then atomically installs state and receipt
outbox bytes. A crash retries the same receipt. Ack never deletes immediately.
Receipt submission and backend acceptance additionally require independent
current grant/capability authorization; the provisioning-auth signature
identifies the enrolled claimant but does not authorize the lifecycle mutation.

Before install, an offline sibling verifies the complete producer identity
binding and DeviceSet chain at the frozen snapshot, both attempt-authorization
evidence classes, the final attempt digest, its package's authenticated
membership, the package header/HPKE binding to its own exact provisioning
identity, and then the current DeviceSet/grant/capability/identity state again.
How the producer delivers package membership without disclosing sibling count
or other package digests is still open: the current ordered digest lists are
not a private inclusion proof and therefore are not accepted as the final
offline proof package.

The backend accepts an attempt only if every non-executing sibling slot in the
fixed snapshot appears exactly once, the locally installing executing device
appears in no package slot, `package_count` equals that exact sibling-slot
count, no extra slot appears, all batches and ordered package
digests are present, every package capability snapshot matches the atomic
grant/key/chain revision, and each role allowlist is a subset of the separate
snapshotted `messaging_participation` and `relationship_control` bits. Missing,
duplicate, extra, stale, or partially committed packages reject the whole
attempt and cannot satisfy readiness.

Each package header core committed and authenticated by the reconstructed
`HpkeAadFrame` contains at least:

```text
provisioning_protocol_family
provisioning_schema_version
bootstrap_instance_id
bootstrap_transcript_digest
eligible_set_revision
fixed_device_set_head_digest
provisioning_attempt_id
provisioning_batch_id
package_id
recipient_provisioning_identity_id
recipient_identity_binding_revision
recipient_provisioning_identity_binding_digest
recipient_provisioning_hpke_key_id
recipient_provisioning_hpke_key_generation
pin_ack_digests
head_digests
initial_entitlement_boundary
capability_snapshot_digest
package_expires_at
hpke_suite_id
package_role_allowlist
```

It MUST NOT contain `hpke_encapsulation`, ciphertext bytes or digest,
`package_digest`, `batch_digest`, or `attempt_digest`. Canonical vectors are
required for the exact header/AAD, HPKE output, ciphertext digest, package
digest, ordered batch digest, and attempt digest, plus negative vectors for a
self-digest field, reordered packages/batches, substituted encapsulation,
changed ciphertext, and reuse of an attempt/batch/package id with different
core bytes.

The encrypted payload role names are closed to
`relationship_pins`, `transport_replay_state`, `initial_sender_auth_state`,
`initial_receive_epoch_state`, `sender_control_private_role`, and
`receive_control_private_role`. The first four are messaging roles and require
`messaging_participation`; the last two are control roles and require
`relationship_control`. A control-only device receives only applicable control
roles, never messaging pins/replay/sender-auth/receive-epoch state. A device
with both capabilities may receive all applicable roles. The payload contains
only exact relationship-local
values for allowlisted roles. Unknown/duplicate roles or a role exceeding the
snapshotted capability bits reject the complete batch. It MUST NOT contain readable history, old receive
epochs, account-authority private material, recovery/backup secrets, contact
sync, controller/command authority, or external-action capability.

For each direction, opening requires the two participating bootstrap devices to
be locally ready and each account side to durably queue an E2EE relationship-
state provisioning package for every enabled eligible sibling in the opening
device-set snapshot, using its already registered device-owned provisioning
identity. Those siblings are entitled from the relationship's initial activation
boundary even when offline. Offline devices do not need to acknowledge or
install the package before the relationship opens. When they reconnect, they
retrieve and atomically install it; until then they cannot send in that
relationship and never fall back to another protocol family. After install they
may process retained ciphertext from their initial entitlement boundary while
the relevant epoch material and message TTL still permit it. This is bounded
catch-up, not readable-history synchronization or guaranteed delivery.

For readiness, an offline provisioning identity is considered usable only when
its complete HPKE-plus-auth binding is registered, current at the snapshotted
device-set revision, and jointly proved during the accepted challenge ceremony.
The producer cannot know whether the device still holds either private key.
Later decrypt/install failure leaves
that sibling messaging-ineligible and requires repair, re-enrollment, or
disablement; it does not close an already opened relationship. An intact,
continuously enabled device whose exact provisioning-identity binding remains
current and that retains both private-key families keeps its initial entitlement
even if a package expires or must be retried; an authorized producer may
re-encrypt still-retained current state to that same binding without moving the
entitlement boundary. An explicitly authorized auth-only successor may also
preserve that boundary after fresh joint possession of the carried HPKE tuple
and new auth keyset, but all queued packages must be freshly issued to the new
complete binding. A device that lost the
HPKE key must use explicit repair/re-enrollment with a fresh binding and is
future-only from a new successor epoch/provisioning boundary. It MUST NOT receive the
pre-repair receive epoch, pre-repair messages, or a rewrap that simulates the
lost key's original entitlement. Repair treats every role allowlisted by every
queued old-key package as possibly exposed: it rotates sender-auth, receive
epoch, sender-control, and receive-control state wherever applicable, obtains
peer adoption, and provisions only future successor state to the repaired
identity.
A live installation acknowledgement is not an
opening prerequisite.

A durably queued package conservatively counts as possible secret possession
for later removal even if no installation acknowledgement exists. Removal MUST
rotate every private role that package could have conveyed. Multi-device
behavior is required for the first completed `v2` milestone. A one-device-per-
account implementation MAY be used only as bounded scaffolding to prove the
cryptographic path; it is not a completed or shippable milestone claim.

Capability reduction is one atomic security transition, not a UI-only bit
change. At its device-set CAS linearization point the backend fences the stale
role-bearing grant/provisioning-identity binding from package list, retrieval,
installation, and receipt operations. A recipient MUST verify the current
signed `DeviceSetLink` head, revision, grant generation, identity binding
revision, both bound key generations, and capability snapshot before installing
or receipting any queued package;
stale role bytes remain inert. Every queued role allowed by any committed
package counts as possibly possessed even without retrieval or receipt.
Reducing `relationship_control` therefore rotates every conveyed sender-control
and receive-control key and provisions successors only to current control-
capable devices. If messaging participation remains valid, the same transition
issues a messaging-only replacement preserving the device's valid messaging
entitlement but containing no control roles. Reducing messaging participation
similarly fences messaging roles and rotates any sender-auth or receive-epoch
material the device may have obtained. No stale list cursor, downloaded
package, or delayed receipt can restore a removed role.

Producer retry states are:

```text
draft -> cas_pending -> complete_attempt_committed -> readiness_bound
cas_pending -> exact_retry | stale_revision
complete_attempt_committed -> exact_retry | quarantined
stale_revision -> superseded_by_new_attempt
complete_attempt_committed | readiness_bound
  -> expired_terminal [regardless of relationship open state]
```

The CAS atomically commits the attempt manifest, every complete batch manifest,
and every package row or commits none. After `complete_attempt_committed`, retry
submits only the exact immutable attempt/batch/package bytes. A package identity
reused with different bytes is a conflict. Recipient
install states are:

```text
unseen -> downloaded_inert -> verified_inert -> atomic_install_pending
      -> installed_eligible
downloaded_inert | verified_inert -> exact_retry | rejected | quarantined
atomic_install_pending -> exact_retry | installed_eligible | quarantined
unseen | downloaded_inert | verified_inert | atomic_install_pending |
  exact_retry -> expired_terminal
```

`expired_terminal`, `rejected`, and `quarantined` are terminal and cannot be
revived by retry, cursor replay, delayed bytes, or a later receipt. An expired
producer package/attempt is likewise terminal and unretryable regardless of
whether the relationship has opened. An already `installed_eligible` package
remains installed when its package TTL later
elapses; package expiry does not roll back committed local relationship state.
Immediately before entering the atomic install transaction, the recipient
MUST compare the authenticated `package_expires_at` against the current trusted
time source. Expired package bytes MUST NOT enter atomic install and MUST NOT
produce either an `Installed` or `Rejected` receipt, including from previously
downloaded, verified, or `atomic_install_pending` state.

First-slice scale numbers are support and validation tiers, not artificial
protocol or account limits. The normal policy target is 20 eligible devices and
the explicit operator-policy tier MUST support at least 200. An account beyond
the reviewed tier is unsupported and receives no throughput, latency,
completion, or delivery claim, but the protocol MUST NOT reject it solely
because its eligible-device count exceeds 200.

Provisioning still requires bounded, configurable operating controls so an
attacker-controlled count cannot trigger unbounded allocation or one enormous
transaction. The current review defaults are 20 packages per batch, 20 rows per
list page, 64 KiB canonical ciphertext per package, and 30 days package TTL;
they are tunable only within reviewed server policy and are not semantic device
caps. At the 200-device tier, validation covers all resulting batches,
including the first and tenth batch, page boundaries, crash recovery, stale
revision, expiry, and cleanup. More than ten batches is not forbidden by the
protocol merely because the reviewed 200-device tier fits within ten. Package
TTL is independent of the seven-day ordinary-message TTL. A stale CAS attempt
expires after 15 minutes if it never commits; clients use capped exponential
retry with fresh owner-authorized reconciliation and at most 8 automatic CAS
attempts before surfacing a retryable blocked state.

Committed package rows are deleted only after an authenticated `Installed`
receipt and a seven-day receipt safety window, or after package expiry plus a
seven-day safety window. At package expiry the backend atomically terminalizes
the package and its producer attempt regardless of relationship open state and
prevents late install, receipt, retry, or partial-package state from reviving
either. If the relationship has not opened, every dependent readiness and
opening attempt also terminalizes and becomes unusable for opening. If the
relationship is already open, it remains open while the expired package attempt
is terminal and that sibling remains ineligible, creating a bounded owner-
visible reprovision requirement. The expired package and its dependent terminal
records remain immutable during the seven-day safety window and are then
deleted. Ack, list cursor advance, or another device's install never deletes its
package. Reprovisioning after expiry requires a fresh complete attempt with a
new attempt identity and new batch/package identities, complete batches and
packages, a current capable producer, the same continuously valid recipient
provisioning-identity binding for boundary-preserving
reprovision, a current device-set head, and a fresh complete-attempt CAS; no
subset or old attempt can be reused. If no capable device retains the required
role material, sigRelay reports relationship provisioning unavailable; the
backend cannot reconstruct it and other active devices may continue without
pretending the sibling is ready.

The recipient verifies the complete enrollment binding and both key
generations, AAD, transcript, both
`PinAck` digests, heads, role allowlist, and current local entitlement before an
atomic install. No intermediate state may send, decrypt ordinary custody,
acknowledge ordinary content as processed, or expose role material to another
protocol. A device enabled after relationship opening is entitled only from its
later provisioning/epoch-successor activation boundary. Reprovisioning an
intact, still-current exact identity binding may preserve an existing boundary;
an accepted auth-only successor may preserve it only through newly issued
packages naming that complete binding, while HPKE-loss repair never does.
Neither path restores expired ciphertext, discarded old epochs, or
readable history.

Messaging participation and relationship control are independent account-
private capabilities. A normal fully trusted user device receives both by
default, consistent with peer trusted-device semantics, but either capability
is separately configurable. A messaging-only sibling receives sender-auth,
receive-epoch, pin, replay, and entitlement state required for ordinary chat,
but never relationship-control private roles. Only a device with the explicit
relationship-control capability receives those roles or may authorize
relationship-head transitions. Multiple devices may hold the capability; there
is no permanent root device. Controller, guest, debug, or external-action
capabilities never imply relationship control.

Enabling relationship control later requires authenticated provisioning of the
current control roles. Disabling it immediately revokes backend authorization
and requires successor rotation of every relationship-control key previously
delivered to that device, redistribution to remaining authorized devices, and
peer adoption. A copied old key cannot be remotely erased; full cutoff exists
only after successor adoption, subject to the accepted isolated colluding-
backend fork residual.

There are exactly four readiness objects, ordered
`P0_to_P1.sender`, `P0_to_P1.receiver`, `P1_to_P0.sender`,
`P1_to_P0.receiver`. Each binds transcript, instance, direction, role, the
role's head digest, its paired direction head digest, receive-key challenge and
response digests, both ordered `PinAck` digests, control generation, nonce,
provisioning attempt and complete-batch digest, package expiry rule, and fixed
device-set/capability snapshot fence. The direction's sender-control key signs
sender readiness; the direction's receive-control key signs receiver readiness.
The fence and backend authorization MUST
prevent enablement/removal races without exposing membership or count. It proves
only the control owner's aggregate assertion that the bootstrap device is ready
and required encrypted sibling packages were durably queued, not that offline
siblings installed them or that the device set is globally honest. A set/head/
queued-provisioning change before opening invalidates readiness and leaves the
relationship closed.

#### 6. Receiver-armed opening and relationship finalization

The first-slice product gate opens both directions together. All four control-
key pins, all four initial role heads, both peer pin acknowledgements, and the
accepted sender/receiver readiness for both directions MUST exist before the fresh
relationship becomes an ordinary usable chat. A half-open one-way relationship
is not a direct-message product state. For each direction, the sender persist-
before-sends a signed proposal binding the exact transcript, direction,
all four ordered readiness digests, heads, activation id, and opening boundary,
signed by the direction's sender-control key. The receiver
revalidates it, atomically persists armed incoming state and exact signed
`ActivationArmed` outbox bytes signed by the direction's receive-control key,
then the sender persists and sends an exact `ActivationCommit` signed by the
same sender-control key. The receiver durably opens incoming state before
sending exact `ActivationCommitAck` signed by the same receive-control key.
Every object binds proposal/armed/commit predecessor digests as applicable;
wrong-role signatures are invalid. Completing one directional lane enters
`committed_not_relationship_open`; it does not authorize ordinary chat.

After both lanes have committed, each endpoint persist-before-sends one signed
`RelationshipOpenFinalization` binding the construction tuple, bootstrap
instance, transcript, both ordered `PinAck` digests, all four initial head
digests, the exact four ordered readiness digests, both activation ids, both ordered
`ActivationCommitAck` digests, and a finalization nonce/id. An endpoint exposes
the relationship as open only after atomically persisting its local finalization
and the peer's matching finalization. Each endpoint signs finalization twice:
with its locally owned outgoing sender-control key and its locally owned
incoming receive-control key. Both role-correct signatures are required. Any ordinary envelope arriving earlier is
stored inert or rejected and is never rendered, decrypted into ordinary
content, or acknowledged as `processed`.

Distributed exchange makes temporary asymmetric knowledge unavoidable: one
endpoint may know both finalizations while the other has not yet received the
last object. This is not an intentionally usable half-open chat; retry remains
exact and ordinary messaging stays gated locally. Under healthy connectivity,
the control exchange completes before queued human content is released and the
delay should be no more than normal protocol round trips. The residual matters
for reordering, crashes, conflicting state, or malicious suppression and is
accepted without introducing a trusted global coordinator.

```text
bootstrap: unstarted -> exchanging -> confirmed -> locally_pinned

per direction:
closed -> readiness_pending -> opening_proposed -> receiver_armed
       -> commit_pending -> committed_not_relationship_open
closed | readiness_pending | opening_proposed -> readiness_blocked | quarantined
receiver_armed | commit_pending -> exact_retry | quarantined
committed_not_relationship_open -> relationship_finalization_pending
relationship_finalization_pending -> open | exact_retry | quarantined
open -> rotation_pending | continuity_lost | quarantined
```

There is no ordinary `v1` traffic, dual-send, cross-family deduplication, or
pre/post-cutover handling in a fresh `v2` relationship. Missing acknowledgement,
peer unavailability, reinstall, or backend-selected state cannot authorize a
different protocol family. A newly enabled unprovisioned device remains
messaging-ineligible until the required successor/readiness procedure completes.
The finalization bytes and local atomic-commit boundary remain encoding/vector
blockers; the product gate above is fixed.

Ordinary sends use a durable intent binding payload identity and digest, the
fixed construction tuple, active head generation, and exact retry material.

#### 7. Retry, replay, successor, and fork rules

Every object has a collision-resistant operation identity and exact persisted
canonical bytes. Identical bytes are idempotent retry; different bytes for one
identity conflict. Earlier phases cannot move state backward, and ahead-of-phase
objects remain bounded inert pending data. Backend order or `latest` never
overrides local pins.

Contacts and devices durably pin the highest accepted head for each direction.
A successor commits to exactly one predecessor. Lower heads, siblings,
unexplained replacement, rollback, or observable fork enter fail-closed
quarantine; there is no backend-selected merge. After pin acknowledgement,
replacement is an authenticated successor or explicit fresh rebootstrap, never
implicit restart.

A relationship-control replacement uses one canonical atomic transaction. Its
core is constructed before any successor, and its digest is bound everywhere:

```text
ControlReplacementTransactionCore = {
  protocol_family, protocol_version, suite_id, canonical_encoding_id,
  bootstrap_instance_id,
  replacement_transaction_id, replacement_transaction_nonce,
  complete_predecessor_vector = ordered [
    { relationship_direction_context_id, control_role,
      old_control_generation, old_control_key_id, old_control_public_key,
      old_pinned_head_digest }
  ],
  ordered_successor_set = ordered [
    { relationship_direction_context_id, control_role,
      new_control_generation, new_control_key_id, new_control_public_key,
      successor_id, successor_nonce, reason_class }
  ],
  replaced_role_bitmap,
  effective_boundary,
  device_set_head_digest, capability_snapshot_digest,
  capability_fence_revision
}
ControlReplacementTransactionDigest = H(
  "sigrelay.control-replacement-transaction.v1",
  ControlReplacementTransactionCore)

ControlKeySuccessor = {
  protocol_family, protocol_version, suite_id, canonical_encoding_id,
  bootstrap_instance_id, relationship_direction_context_id,
  control_role = sender_control | receive_control,
  old_control_generation, old_control_key_id, old_control_public_key,
  old_head_digest,
  new_control_generation = old + 1,
  new_control_key_id, new_control_public_key,
  successor_id, successor_nonce,
  reason_class, effective_boundary,
  device_set_head_digest, capability_snapshot_digest,
  replacement_transaction_digest,
  complete_predecessor_vector_digest,
  ordered_successor_set_digest, replaced_role_bitmap,
  capability_fence_revision
}
old_key_signature = Sign(old_control_private_key,
                         H(ControlKeySuccessor, "old-authorizes-successor"))
new_key_possession_proof = Sign(new_control_private_key,
                         H(ControlKeySuccessor, "new-key-possession"))
```

The peer accepts only its exact pinned old key/head, next generation, both
signatures, expected role/direction/context, and canonical bytes. It atomically
persists the successor as pending plus this exact logical acknowledgement:

```text
ControlSuccessorAdoptionAck = {
  protocol_family, protocol_version, suite_id, canonical_encoding_id,
  bootstrap_instance_id, relationship_direction_context_id,
  successor_digest, successor_id,
  replaced_control_role, old_control_generation, old_control_key_id,
  old_pinned_head_digest,
  adopted_control_generation, adopted_control_key_id,
  ack_signer_control_role, ack_signer_control_generation,
  ack_signer_control_key_id, ack_signer_pinned_head_digest,
  effective_boundary, adoption_nonce,
  replacement_transaction_digest,
  complete_predecessor_vector_digest,
  ordered_successor_set_digest, replaced_role_bitmap
}
ControlSuccessorAdoptionAckSignature = Sign(ack_signer_control_private_key,
  H(ControlSuccessorAdoptionAck, "control-successor-adoption-ack"))

ControlReplacementAdoptionAckSet = {
  replacement_transaction_digest,
  complete_predecessor_vector_digest,
  ordered_successor_set_digest, replaced_role_bitmap,
  ordered_role_correct_ack_digests,
  complete_ack_set_digest
}
```

A sender-control successor ack signer is that direction's peer-owned
receive-control role; a receive-control successor ack signer is that
direction's peer-owned sender-control role. The receiver verifies that the ack
signer role, key id, generation, and pinned head are exactly its current
role-correct pin, not merely any key whose signature verifies. Every successor
and every role-correct adoption acknowledgement binds the same transaction
digest, exact complete predecessor-vector digest, exact ordered complete
successor-set digest, role bitmap, boundary, and capability fence. The peer
validates, atomically persists, acknowledges, and adopts the complete
transaction as one unit; no individual successor becomes current alone. The
proposer makes the ordered successor set current only after durably recording
the complete ordered role-correct acknowledgement set. Ack ordering is the
successor-set ordering; there is exactly one valid role-correct ack per
successor, and `complete_ack_set_digest` is the domain-separated canonical
digest of the preceding ack-set fields (excluding itself). Every new-generation
manifest/head must verify under its successor key and bind the transaction
digest plus that complete ack-set digest. Old-generation heads at or after the
boundary are invalid.

Control-role replacements are serialized by one relationship-level replacement
CAS/lock over the exact complete predecessor vector for every control role and
direction, including unchanged entries. The ordered successor set contains
exactly the roles selected by the bitmap and is canonically ordered by
direction then role. Concurrent single-role or multi-role transactions must
share the same exact complete predecessor vector and only one may linearize.
Split, omitted, duplicated, reordered, or mixed-vector proposals or
acknowledgements quarantine the entire relationship replacement state. Crossed
successors--for example each side adopting a different replacement from
incompatible predecessor vectors--are never opportunistically composed.

Two successors from one old head, same successor id with different bytes,
non-next generations, wrong role signatures, or a concurrent backend CAS loss
freeze the affected role in fork quarantine. The backend cannot choose, merge,
renumber, or retry a losing branch. Exact duplicate proposal/ack bytes are
idempotent. If the old private key is unavailable, this construction cannot be
used: explicit fresh relationship rebootstrap/reverification is required.

Fresh rebootstrap creates new independently generated contexts and keys, never
merges with old state, and requires explicit acceptance under Recovery and
History. Every control-key replacement or fresh rebootstrap clears the manually
verified badge. A future verified-continuity badge requires a reviewed successor
and compromise-recovery contract.

Required vectors include each role-correct successor/ack pair, an ordered
multi-role transaction and complete ack set, exact duplicate replay, wrong ack
role, stale ack signer key id or generation, wrong pinned-head echo, concurrent
CAS loss, sibling successor, and split, omitted, duplicated, reordered,
mixed-predecessor, mixed-successor, and crossed transaction vectors entering
quarantine.

#### 8. Optional manual verification

Each participant independently computes a domain-separated digest of the fixed
construction tuple, bootstrap transcript, both direction context ids, and all
four control-key pins. Comparison uses independently computed values live or
through an authenticated out-of-band exchange. Success records only a local
relationship-scoped badge, never an account-wide identity, discoverable handle,
reusable fingerprint, human/legal identity proof, or authorization.

#### 9. Failure, quarantine, and diagnostics

Malformed, reflected, non-canonical, unsupported, or random unauthenticated
input is rejected without durable security state beyond abuse controls.
Authenticated contradictions, key/context reuse, stale readiness, persistence
ambiguity, rollback, and forks quarantine affected state. Before opening the
fresh relationship remains closed; after opening the affected direction
freezes. Quarantine is inert and cannot render, provision, activate,
acknowledge processed content, reach privileged handlers, or be resolved by
backend choice.

Bounded local diagnostics may record phase, reason class, outcome, and whether
confirmation is required. They MUST NOT record raw keys, signatures, nonces,
complete digests, context/route/account ids, CRDHs, device/grant inventory,
counts, or peer-visible membership evidence.

On the account side, any enabled `user_device` grant with the exact required
capability and the required relationship secret MAY propose a relationship
transition. Grant authority alone cannot forge relationship continuity. The
proposal uses two strictly separated proofs:

```text
RelationshipTransitionAuthorization = {
  environment_id, protocol_schema_epoch,
  internal_account_id, backend_private_relationship_id,
  grant_id, grant_generation, grant_authorization_key_id,
  required_capability,
  transition_operation,
  expected_control_role, expected_control_generation,
  expected_head_digest, proposed_object_digest,
  device_set_head_digest, eligible_set_revision,
  capability_snapshot_digest,
  authorization_counter, client_mutation_id,
  request_digest, expires_at
}
```

The current grant key signs these canonical bytes. The first-slice transition
authorization expires after 15 minutes; exact duplicate bytes are idempotent.
Same counter/id with different bytes, expired authorization, stale grant/key/
capability/device-set state, or expected-head mismatch mutates nothing. Clients
reconcile the current owner-private head and retry with a fresh authorization;
automatic CAS retry is capped at 8 attempts before surfacing a retryable blocked
state. The peer never receives this object.

1. a backend-private grant authorization binds the internal account,
   backend-private relationship record, expected current head, proposed head,
   operation, counter/idempotency state, and required capability; and
2. the relationship-direction control signature binds the peer-verifiable
   successor and predecessor.

The backend verifies grant status and capability, then atomically applies the
transition only when the backend-private expected head still matches. A failed
compare-and-set requires the device to reconcile and retry from the accepted
head; the backend MUST NOT merge successors or choose a peer-visible winner.
The contact receives only the relationship-scoped successor and verifies only
its pinned control key and predecessor chain. Backend-private authorization,
account ids, device/grant state, and serialization metadata MUST NOT cross that
boundary.

Distribution of current relationship-control and sender-auth secrets to a newly
trusted capable device requires an explicit E2EE device-to-device state-transfer
construction. It MUST NOT include expired receive epochs or readable history by
default. Until that construction and the separate contact-sync boundary are
approved, a new grant's backend capability does not imply possession of, or
power over, existing relationship secrets.

### Fork handling

Local pins, predecessor chains, peer-head echo, and device reconciliation MUST
detect observable conflicts. On conflict, clients MUST:

- freeze sending and ordinary inbound acceptance for the affected relationship;
- refuse to reconcile ambiguous manifests, shares, or envelopes into ordinary
  local content and refuse to acknowledge them as `processed`;
- quarantine ambiguous material inertly until an authenticated resolution is
  accepted;
- preserve bounded redacted evidence locally;
- refuse backend-selected resolution;
- enter an explicit recovery/reverification state;
- define how any previously processed messages on a losing branch are
  represented.

The exact losing-branch representation and release-or-discard rules for inert
quarantine remain implementation blockers. Quarantine MUST NOT let an
unresolved branch influence ordinary conversation state.

Permanently isolated backend split views are not always detectable without
transparency, quorum witnesses, or an independent sequencer. M8 accepts that
residual rather than requiring such infrastructure for this independent-project
scope. This is not merely an availability limitation: two independently valid
signed control branches can affect confidentiality and integrity as well as
availability. Therefore the protocol MUST NOT claim globally unique current
state. It MUST instead provide strong best-effort tripwires and investigation
support: strict local head pinning, signed predecessor verification, peer-head
comparison where available, fail-closed handling of observable conflicts,
bounded redacted evidence, and safe local diagnostic export. These mechanisms
support detection and investigation when something looks wrong; they do not
constitute a transparency or global-consistency guarantee.

## Epoch Share Distribution

For each epoch, an authorized recipient device creates fresh receive material
and wraps the private receive key independently to each currently eligible
recipient device's device-owned share-encryption public key.

The backend may store only:

- the signed public manifest;
- opaque per-device wrapped shares;
- private entitlement and activation state necessary to authorize retrieval;
- bounded private delivery and cursor state.

A wrapped share MUST bind, as authenticated data, the backend-private account
and relationship records, relationship-direction context, manifest digest,
recipient device/grant key, share version, and activation boundary. The
backend-private fields MUST NOT appear in peer-visible or decrypted message
content.

A device MUST accept a share only after verifying its enabled authority,
manifest chain, exact wrapping recipient, and local key possession. Enrollment
of the trusted device itself may complete once its grant, complete
provisioning-identity binding, and challenge/response chain are valid. That
completion does not make it eligible
for an existing relationship: relationship-local messaging eligibility begins
only after the corresponding package/share is verified and atomically
installed.

The backend MUST NOT receive plaintext epoch material or invent a usable
membership entry. It may still deny service, suppress shares, reorder state, or
show split views; client state machines and tests must cover those attacks.

## Device Addition and Removal

### Addition

- Adding a device MUST create future epoch material for it.
- A new device MUST NOT receive old epoch keys merely to make retained
  ciphertext or old history readable.
- Explicit user-approved history transfer or backup is a separate protocol with
  separate keys and review.

### Removal

Removal is prospective and has four distinct cutoffs. Product state and tests
MUST represent them separately rather than collapsing them into one `removed`
boolean:

1. **Backend retrieval revocation.** At the signed removal linearization point,
   an enforcing backend MUST immediately revoke the device's account authority
   and all future list, page, subscribe, acknowledgement, ciphertext-custody,
   and share-retrieval rights, including retrieval of old ciphertext still
   within custody TTL.
2. **Incoming receive-confidentiality cutoff.** For every peer-to-account
   relationship direction whose receive secret the device held, remaining
   devices generate and distribute fresh receive material. Incoming epoch-mode
   sends pause until that peer adopts the replacement receive manifest and
   encrypts exclusively to it.
3. **Outgoing sender-auth revocation.** For every account-to-peer relationship
   direction whose sender-auth secret the device held, remaining devices rotate
   the sender-auth state. The peer must adopt the successor and reject new
   messages authenticated only by the removed device's old sender-auth state.
4. **Relationship-control revocation.** Every relationship-direction control
   secret the device held is rotated through an authenticated expected-head
   transition. The peer must pin the replacement control state; the old control
   key cannot remain current merely because its signatures still verify.

Every relationship receive, sender-auth, and control secret held by the removed
device MUST be replaced, not only its receive epochs. Fresh state is distributed
only to remaining eligible devices. A transition may progress independently per
relationship and direction, and product state MUST show which of the four
cutoffs has completed.

The implementation MUST NOT silently dual-encrypt to the removed device's old
epoch, fall back to `v1`, or let the backend choose a current epoch to restore
availability.

Ordinary chat from an old receive epoch or old sender-auth state MAY be accepted
as delayed/pre-security-change only when a non-backdateable, authenticated,
immutable ordering or cutoff proof
binds that exact envelope to backend acceptance or equivalent custody before
the terminal old-epoch cutoff. Sender-provided `client_created_at`, wall-clock
claims, sequence numbers controlled by the sender, or other backdateable fields
are never sufficient. The exact custody/order commitment construction and its
behavior under withholding, branch conflicts, and backend equivocation remain
implementation blockers. Until that proof is implemented and verified, late
old-epoch chat MUST be quarantined inertly or rejected. Proven post-cutoff
old-epoch chat MUST be rejected. Cached or already in-flight data, keys, and
plaintext remain non-erasable.

Immediate retrieval revocation is an API entitlement property of an enforcing
backend, not a cryptographic erasure guarantee. A backend that colludes with a
removed device can still serve ciphertext that the device can decrypt with an
old epoch key. Cryptographic future-message confidentiality becomes effective
separately, per relationship direction, only after the contact adopts the
authenticated replacement epoch and sends exclusively to it.

Backend retrieval revocation may complete immediately on an enforcing backend,
but full cryptographic removal is complete only per affected relationship after
the relevant peer has adopted replacement receive, sender-auth, and
relationship-control state. sigRelay MUST NOT claim instant cryptographic
cutoff across every relationship, retroactive deletion, or remote wipe.

A malicious backend colluding with the removed device may preserve an isolated
stale relationship branch, serve old custody, or suppress replacement state.
Local pins, predecessor checks, peer-head comparison, and redacted diagnostics
remain required tripwires, but the accepted permanently isolated-fork residual
means sigRelay cannot guarantee detection or global removal completion against
that adversary.

Relationship-scoped rotation creates work proportional to relationships and
eligible devices. Scale limits, batching, partial-progress behavior, and a
completion objective must be set before implementation. The existing policy
targets of 20 normal enabled devices and support for at least 200 under explicit
operator policy are required validation tiers, not permission to expose those
counts. Durable rotation progress must be modeled and tested at both tiers. No
wall-clock completion SLA may be claimed until measured against representative
relationship counts.

## Cryptographic Construction and Ratchet Boundary

The leading base construction is a separately domain-separated, versioned HPKE
receive key with fresh per-message encapsulation. Native-library suitability,
canonical construction details, and cryptographic vectors require a dedicated
review before code.

### First-slice hybrid post-quantum requirement

The project owner and the development manager require the first completed `v2` slice to provide
hybrid post-quantum confidentiality and authentication rather than deliberately
shipping a classical-only durable protocol. The leading development-suite
candidate is:

- HPKE Base mode with the draft-defined `MLKEM768-X25519`/X-Wing hybrid KEM,
  HKDF-SHA-256, and ChaCha20-Poly1305;
- independent Ed25519 and ML-DSA-65 signing keys for every signing role and
  relationship direction; and
- strict `AND` verification over the same exact canonical, domain-separated
  input. Missing, invalid, mixed-generation, duplicated, or stripped
  components fail closed. There is no component-level classical fallback.

The ML-KEM and ML-DSA primitives are finalized in NIST FIPS 203 and FIPS 204.
The hybrid HPKE/KEM wire construction and general hybrid-signature composition
remain draft-bound as of 2026-07-15. The candidate is therefore a
development-only suite pending exact draft-revision pinning, official and
cross-provider vectors, dependency-assurance review, and adversarial Windows
and Android evidence. It MUST NOT be described as a finalized RFC suite or as
production-stable merely because the primitives are standardized.

Replaceability means immutable suite identities and reviewed successor
transitions, not opportunistic negotiation. One assigned suite id names one
exact algorithm tuple, draft/RFC revision, key and signature encoding, hash and
KDF behavior, canonical encoding, and verification policy forever. A changed
primitive, combiner, standard revision, encoding, or acceptance rule requires a
new suite id and explicit downgrade-resistant migration or, while undeployed,
a coordinated reset/re-pair. Implementations never reinterpret old bytes under
a new meaning and never accept the weaker component alone.

Every logical signing-key field in the candidate denotes a complete
suite-defined signing keyset. Every logical `Sign`/`Verify` operation denotes
generation or verification of the complete required authentication set. The
classical and post-quantum keys are independently generated and are never
derived from each other or from HPKE key material.

The owner decision accepts the hybrid posture and leading algorithm families;
it does not waive the remaining wire-construction gates. Current feasibility
evidence is bounded. A focused follow-up proved that `hpke 0.14.0` can open all
ten sequential ciphertexts in the official HPKE-PQ draft-05
`MLKEM768-X25519`/HKDF-SHA-256/ChaCha20-Poly1305 vector, rejects modified AAD
and ciphertext, and agrees with the draft repository's independent
Go/Cloudflare CIRCL verifier. The Rust provider can be paired with
`ed25519-dalek 3.0.0` plus `ml-dsa 0.1.1` for strict dual verification over one
identical non-wire input. The harness passed on macOS and compiled for Android
ARM64. Windows DLL build/load/round-trip evidence remains required. The
evaluated RustCrypto implementations also lack sufficient independent audit
evidence, so final provider selection remains blocked. See
`project/handoffs/m8-019-pq-provider-vector-spike-2026-07-15.md`.

The size cost is architectural, not incidental. The measured raw candidate
sizes are 1,216 bytes for a hybrid receive public key, 1,120 bytes per HPKE
encapsulation, 1,952 bytes for an ML-DSA-65 public key, and 3,309 bytes for an
ML-DSA-65 signature, before the additional Ed25519 component and protocol
headers. This reopens inline contact-QR capacity and requires measured ordinary
message, provisioning, 20-device, and 200-device limits before implementation
approval. Digest-pinned capability retrieval and multi-frame offline transfer
are candidates, not accepted product decisions.

### Suite modularity, application digest, and authenticated framing

Cryptographic replaceability is implemented at the immutable suite boundary.
Higher-level state machines consume a typed suite interface, but one suite id
selects one indivisible reviewed tuple: algorithms and parameter sets, draft or
RFC revisions, application digest, KDF/AEAD behavior, canonical encoding,
frame/domain registries, key/signature formats, and verification policy. A
caller cannot negotiate or substitute individual primitives inside that tuple.
Adding or changing any component creates a new suite implementation and suite
id plus a reviewed successor transition or, while undeployed, coordinated
reset/re-pair.

The accepted first-slice application digest is SHA-384 with its complete fixed
48-byte output. Protocol digests MUST NOT be truncated context by context.
SHA-384 is used only for typed canonical object identities, commitments, hash
links, and suite-defined input digests. It is not a MAC, KDF, password hash, or
random-id generator. It does not replace HPKE's suite-defined HKDF-SHA-256,
Ed25519's internal hashing, or ML-DSA-65's internal SHAKE processing.

Every authenticated semantic object has exact canonical `SignedCoreBytes`.
Those bytes exclude the signature set and every digest derived from the
signature set or complete authenticated wrapper. A suite computes:

```text
content_digest = SHA-384(ObjectDigestFrame(SignedCoreBytes))
```

`ObjectDigestFrame` binds fixed frame family/version, protocol family/version,
immutable suite id, canonical encoding id, object type and schema version, one
registry-defined digest purpose, the explicit canonical core byte length, and
the exact `SignedCoreBytes`. SRBE-1 assigns stable `frame_type = 0x0001` to this
frame and encodes it exactly as:

```text
offset  width  field
0       16     accepted SRBE-1 dispatch prefix
                   encoding_id = 0x0001
                   frame_type = 0x0001 (ObjectDigestFrame)
                   object_type = type of SignedCoreBytes
                   schema_version = schema of SignedCoreBytes
                   body_length = 12 + signed_core_length
16      2      protocol_family: u16
18      2      protocol_version: u16
20      2      suite_id: u16
22      2      digest_purpose: u16
24      4      signed_core_length: u32
28      n      SignedCoreBytes
```

All integers are unsigned and big-endian. `content_digest` is SHA-384 over the
entire exact frame from offset zero through the last `SignedCoreBytes` octet.
The dispatch-prefix `object_type` and `schema_version` describe the embedded
signed core, not a generic wrapper object. `body_length` must equal `12 + n`
and `signed_core_length` must equal `n`; shorter, longer, mismatched, or trailing
bytes fail. The frame contains no `content_digest` or later wrapper-derived
digest. The assigned stable frame id fixes these semantics without assigning a
suite id or claiming that a suite is ready.

Both pure Ed25519 and pure ML-DSA-65 sign the exact same canonical
`SignatureTbsFrame`. SRBE-1 assigns stable `frame_type = 0x0002` to that frame
and encodes it exactly as:

```text
offset  width  field
0       16     accepted SRBE-1 dispatch prefix
                   encoding_id = 0x0001
                   frame_type = 0x0002 (SignatureTbsFrame)
                   object_type = type of SignedCoreBytes
                   schema_version = schema of SignedCoreBytes
                   body_length = 136
16      2      protocol_family: u16
18      2      protocol_version: u16
20      2      suite_id: u16
22      2      verification_policy: u16
24      2      signature_purpose: u16
26      2      scope_kind: u16
28      32     scope_id: typed identifier selected by scope_kind
60      2      direction_binding: u16
62      2      signer_role: u16
64      32     signer_keyset_id: typed SigningKeysetId
96      8      signer_keyset_generation: u64
104     48     content_digest: full SHA-384
152            end
```

The body is exactly 136 octets and the complete frame is exactly 152 octets.
All integers are unsigned and big-endian. The dispatch-prefix `object_type` and
`schema_version` describe the underlying `SignedCoreBytes` whose accepted
`ObjectDigestFrame` produced `content_digest`, not a generic TBS wrapper. They
must match that digest frame and the caller-expected signed-core schema exactly.
The immutable frame tag fixes this TBS layout; an incompatible future layout
receives a new frame type rather than overloading the signed core's schema
version.

`direction_binding` is one closed registry with semantic entries for canonical
transcript orientation `P0_TO_P1_RELATIONSHIP`, canonical transcript orientation
`P1_TO_P0_RELATIONSHIP`, and explicit `NON_RELATIONSHIP_SCOPED`. It is never
local `incoming`/`outgoing` terminology, omitted, inferred, or encoded as an
invalid/unset value. A relationship-direction scope requires the matching
canonical relationship direction and uses its typed 32-octet relationship-
direction context id as `scope_id`. A non-relationship direction is allowed
only for an explicitly non-relationship scope kind and still requires a real
typed bootstrap, attempt, chain, package, or other schema-approved context id;
there is no all-zero or dummy scope.

Verification is expected-context driven. The caller supplies the expected
protocol/version/suite/encoding/object/schema, verification policy, signature
purpose, typed scope, direction, signer role, complete hybrid keyset id, and
keyset generation from already validated local state. Attacker-controlled TBS
fields never select their own authority, verification policy, or lookup key.
Each signed object schema has a closed allowlist of legal
`purpose × scope × direction × role × policy` combinations; individually known
registry values in any other combination fail. Any scope, direction, role,
keyset, or generation repeated in `SignedCoreBytes`, the TBS frame, the later
signature wrapper, or pinned state must agree exactly rather than being
normalized.

The verifier recomputes `content_digest` from the exact accepted
`ObjectDigestFrame` and full canonical core; a transmitted or cached digest
alone cannot authorize state advancement. The `scope_id` and
`signer_keyset_id` reject all-zero bytes and preserve their distinct typed
namespaces. The legal initial keyset generation and transition rule remain
schema-specific, as already accepted for `u64` generations. Wrong magic,
encoding, frame/object/schema ids, any body length other than 136, any total
length other than 152, truncation, extension, trailing bytes, unknown or
reserved registries, forbidden tuple combinations, contradictory duplicated
context, and disallowed unassigned suite values fail closed.

Both pure Ed25519 and pure ML-DSA-65 sign the entire identical 152-octet frame
directly. The suite MUST NOT use Ed25519ph, HashML-DSA, distinct application
prehashes, or per-algorithm TBS variants. Any algorithm-specific context
parameter exposed by a provider is fixed to empty; all protocol context is in
the shared canonical TBS frame. Before the M8-022 owner decision, proposed
`suite_id = 0x8000` was permitted only by the isolated manifest-pinned vector
harness and every ordinary runtime path rejected it as unassigned. The atomic
M8-022 package now assigns it as development-only
`M8-022-MINIMAL-V2-DEV`; ordinary runtime still rejects it as disabled unless
the later dedicated release-excluded selector and exact package context are
present.

Every HPKE setup consumes one exact canonical `HpkeInfoFrame`. SRBE-1 assigns
stable `frame_type = 0x0003` to that frame and encodes it exactly as:

```text
offset  width  field
0       16     accepted SRBE-1 dispatch prefix
                   encoding_id = 0x0001
                   frame_type = 0x0003 (HpkeInfoFrame)
                   object_type = type of plaintext core being sealed
                   schema_version = schema of plaintext core
                   body_length = 166
16      2      protocol_family: u16
18      2      protocol_version: u16
20      2      suite_id: u16
22      2      hpke_purpose: u16
24      2      scope_kind: u16
26      32     scope_id: typed identifier selected by scope_kind
58      2      direction_binding: u16
60      32     operation_id: typed identifier selected by hpke_purpose
92      2      recipient_hpke_key_role: u16
94      32     recipient_hpke_key_id: typed identifier selected by key role
126     8      recipient_hpke_key_generation: u64
134     48     recipient_key_binding_content_digest: full SHA-384
182            end
```

The body is exactly 166 octets and the complete frame is exactly 182 octets.
All integers are unsigned and big-endian. The prefix object and schema identify
the exact canonical plaintext core being sealed, not the outer envelope, AAD,
or a generic HPKE wrapper. An incompatible future info layout receives a new
frame type.

`operation_id` is one purpose-selected typed identifier for the logical
encryption operation: for example a logical-message id, provisioning-package
id, receive-key-challenge id, epoch-share-package id, invitation attempt id, or
bootstrap-reply intent id. It is generated and durably persisted before HPKE
setup. Putting it in `info` makes HPKE's key-schedule context distinct for each
operation. If catastrophic DRBG rollback or encapsulation-randomness reuse
repeats a KEM shared secret under one recipient key, distinct operation ids
still derive distinct AEAD keys and base nonces. This defense in depth does not
permit weak randomness: every new operation still requires fresh encapsulation
randomness, and repeated encapsulation under one key generation is accepted
only as an exact idempotent retry of the same operation and complete bytes.

`recipient_hpke_key_role` is an indivisible semantic key capability such as a
relationship receive-epoch key, device provisioning/share key, invitation-seal
key, or one-time bootstrap-reply key. The key id and generation select the
exact logical key state. `recipient_key_binding_content_digest` is the full
SHA-384 `content_digest` of the already-verified canonical object that
authorizes that exact key, role, generation, scope, and public-key bytes, such
as the accepted receive manifest/head or `ProvisioningIdentityBinding`/
successor record. It is not a naked public-key hash, and a digest alone never
authorizes a key. The caller first verifies and pins the complete authenticated
binding object and requires the actual public/private key to match it. This
digest closes same-id/generation fork and key-source substitution without
making randomized signature-wrapper bytes part of the HPKE key schedule.

Every HPKE use has a closed allowlist over `hpke_purpose × plaintext object/
schema × scope × direction × operation-id kind × recipient key role × key-
binding object type`. Relationship directions use canonical transcript
orientation; non-relationship operations use explicit
`NON_RELATIONSHIP_SCOPED` plus a real typed scope id. The caller supplies the
complete expected profile from validated state. Attacker-controlled values
never select their own algorithm, authority, purpose, recipient private key, or
unrestricted lookup path. Unknown/reserved values, illegal combinations,
all-zero typed identifiers or binding digest, stale/revoked key state, key or
generation mismatch, wrong prefix/object/schema/body/total length, truncation,
extension, and trailing bytes fail before HPKE setup.

The provisioning-successor subset has four distinct symbolic profiles pending
numeric assignment: single `carried_hpke_possession`, single
`future_only_successor_hpke_possession`, planned
`predecessor_hpke_continuity`, and planned `successor_hpke_possession`. The first
two use the single-successor header/plaintext/envelope schemas and one typed
challenge id; the latter two use the planned-dual schemas, distinct challenge
ids under one set, and fixed predecessor-then-successor order. Each profile fixes
its recipient role/tuple and binding `content_digest`; none may be selected,
decoded, or verified under another profile.

The frame intentionally contains no sender role or sender key. Base-mode HPKE
does not authenticate its sender, and a sender label inside public-key
encryption would not change that; strict dual signatures or the relevant
control proof provide authorship and authority separately. The frame also
contains no independently selectable HPKE mode, KEM, KDF, AEAD, or draft-
revision fields. The immutable application `suite_id` fixes the entire Base-
mode construction, RFC HPKE already binds mode and its internal algorithm
suite, and repeating component selectors would create contradictory copies and
a negotiation surface. Any component or mode change requires a new immutable
application suite id.

HPKE `info` and HPKE AAD remain distinct exact frames. `info` binds the key
schedule to trusted application, recipient-key, and per-operation context; AAD
binds the complete per-ciphertext visible header. `HpkeInfoFrame` excludes the
encapsulation because sender setup produces it only after consuming `info`, and
excludes plaintext/ciphertext, lengths, AAD digest, and later object digests.
Duplicated context across info, AAD, the authenticated wrapper, and pinned
state must match exactly.

Each new logical encryption operation constructs one unique info frame. An
exact retry of that same operation reuses the complete persisted info,
encapsulation, AAD, ciphertext, signatures, and wrapper bytes and never
reseals; reuse of one operation id with any different context or bytes is a
conflict. Exact cryptographic replay can still decrypt, so durable replay and
idempotency state remain mandatory.

The receiver reconstructs the exact 182 bytes from bounded message metadata
and already validated pinned state before opening. The frame therefore need not
be carried as one redundant 182-octet wire blob merely because HPKE consumes
those bytes. Required transmitted envelope fields do not include a redundant
info blob; exact per-purpose visible-header layouts remain separate reviewed
schema decisions. Sender retry state and canonical vectors preserve or
reproduce the exact info bytes.

Every HPKE seal/open operation also consumes one exact canonical
`HpkeAadFrame`. SRBE-1 assigns stable `frame_type = 0x0004` to that frame and
encodes it exactly as:

```text
offset  width  field
0       16     accepted SRBE-1 dispatch prefix
                   encoding_id = 0x0001
                   frame_type = 0x0004 (HpkeAadFrame)
                   object_type = type of visible OuterHeaderCoreBytes
                   schema_version = schema of visible OuterHeaderCoreBytes
                   body_length = 56
16      2      protocol_family: u16
18      2      protocol_version: u16
20      2      suite_id: u16
22      2      hpke_aad_purpose: u16
24      48     header_core_content_digest: full SHA-384
72             end
```

The body is exactly 56 octets and the complete frame is exactly 72 octets. All
integers are unsigned and big-endian. The prefix object and schema identify the
exact canonical visible header core committed by the final field, not the
encrypted plaintext core or a generic AAD wrapper. An incompatible future AAD
layout receives a new frame type.

`header_core_content_digest` is recomputed as full SHA-384 over the accepted
`ObjectDigestFrame` containing the complete exact `OuterHeaderCoreBytes`, using
a distinct closed header-core digest purpose. That digest frame binds its own
header object/schema, protocol/version/suite, exact core length, and exact
canonical bytes. The AAD prefix object/schema must match it exactly. A
transmitted, cached, indexed, or wrapper-carried digest is never trusted by
itself; the receiver strictly parses and retains the received canonical header
bytes, reconstructs their digest frame, and recomputes the digest before HPKE
opening or state advancement.

The accepted `HpkeInfoFrame` already binds the exact plaintext-core object and
schema into HPKE's key schedule. `HpkeAadFrame` therefore does not repeat those
fields. A closed expected-context matrix binds `hpke_purpose × hpke_aad_purpose
× plaintext object/schema × visible-header object/schema × scope/direction ×
operation-id kind × recipient-key role`. Known values in any unapproved
combination fail before opening. Any protocol, suite, scope, direction,
operation id, epoch/key generation, or binding repeated across the visible
header, info, encrypted core, authenticated wrapper, and pinned state must
match exactly.

Absent a SHA-384 collision or second-preimage break, modifying any authoritative
visible-header field changes its recomputed digest and therefore the AAD
supplied to ChaCha20-Poly1305; the original authentication tag then fails. This
binds the ciphertext to message identity, epoch/context, custody and expiry
semantics, length bucket, and every other purpose-specific visible field
without making those fields secret. Successful opening proves
integrity under the HPKE context, not sender authorship, truth of a sender-
claimed timestamp, current epoch freshness, or replay safety. Strict dual
signatures or the applicable control proof, pinned-state validation, and
durable replay/idempotency state remain mandatory.

Each purpose has one exact schema-specific visible header core. Ordinary epoch
messages include at least the accepted envelope/protocol tuple, relationship-
direction context, canonical direction, epoch id/generation/manifest digest,
logical-message and client-submission ids, custody class, client-created time,
and plaintext-length bucket. Provisioning, possession-challenge, invitation,
and bootstrap header schemas bind their own exact authoritative transition,
head/transcript, recipient-key, capability/role, expiry, and length context.
Mutable backend shard, cursor, receipt-time, diagnostic, or delivery hints may
remain outside only when they cannot select keys, authorize state, change
custody, or affect cryptographic/semantic acceptance.

The visible header core excludes its own digest, HPKE encapsulation,
ciphertext, ciphertext digest, signature set, and final/package/batch/attempt
digests. The acyclic construction order is exact header core, typed header
digest, `HpkeInfoFrame` and `HpkeAadFrame`, HPKE setup/seal, ciphertext digest,
signatures, then final authenticated wrapper digest. Encapsulation is already
consumed by HPKE decapsulation and is subsequently bound with exact ciphertext
length and bytes by the signed ciphertext digest; duplicating it in AAD closes
no missing binding. Ciphertext-derived fields cannot feed the pre-seal AAD.

Wrong prefix/encoding/frame/object/schema/purpose, body length other than 56,
total length other than 72, truncation, extension, trailing bytes, all-zero
digest, unknown or reserved registries, an illegal info/AAD/header tuple,
noncanonical or over-cap header core, stale/fork-ambiguous pinned state, or any
duplicated-context mismatch fails closed. Exact unchanged replay may still
decrypt; only the replay/idempotency ledger can reject or idempotently accept
it.

The frame is reconstructed locally from the exact visible header already
carried by the operation and need not add a redundant 72-octet wire blob. Exact
sender retry state and canonical vectors preserve the header, digest preimage,
info, AAD, encapsulation, ciphertext, signatures, and wrapper bytes. A retry
never rebuilds or reseals an emitted operation.

The canonical `HybridSignatureSet` is one exact 3,377-octet embedded structure:

```text
relative offset  width  field
0                2      ed25519_component_tag: u16 = 0x0001
2                64     ed25519_signature: raw fixed-width signature
66               2      ml_dsa_65_component_tag: u16 = 0x0002
68               3309   ml_dsa_65_signature: raw fixed-width signature
3377                     end
```

One `HybridSignatureSet` represents exactly one logical SRBE relationship-role
proof under one hybrid keyset. It does not imply that every SRBE authenticated
object has only one role proof. Relationship finalization, control-key
successor, and other explicitly SRBE multi-role schemas require fixed proofs
from multiple roles or keysets. Their exact proof-slot composition remains a
separate owner decision; it MUST NOT become a variable generic component list
or reinterpret one keyset as several authorities. Backend provisioning,
DeviceSet, grant, and account-authority records remain separately versioned
authorization evidence until their migration and encoding contract is accepted;
they do not inherit `HybridSignatureSet` slots or SRBE terminal-digest rules by
implication.

The tags are fixed suite assertions at fixed offsets, not algorithm, provider,
key, or verification-policy selectors. There is no component count, component
length, optional field, extension slot, or per-component key metadata. The
accepted `SignatureTbsFrame` supplies one complete hybrid keyset id and
generation; the verifier resolves that pair atomically from already validated
pinned state to exactly one Ed25519 public key and one ML-DSA-65 public key.
Both components verify the identical exact 152-octet TBS in strict `AND` mode.

Missing, duplicated, reordered, unknown, malformed, mixed-keyset, mixed-
generation, stale, or individually invalid components fail the whole object.
Provider absence or error also fails closed; it never selects classical-only
compatibility. Ed25519 verification is strict and canonical, and the ML-DSA
component uses the suite-pinned FIPS 204 ML-DSA-65 encoding. Any future change
to component type, width, order, verification semantics, or signature-set
layout requires a new immutable suite id and, where applicable, a new object
schema. Legacy schemas reject additional bytes as trailing data.

Every SRBE authenticated-object schema places a required 48-octet
`final_authenticated_object_digest` as its terminal field, immediately after
its complete schema-defined proof suffix. A single-proof object has one fixed
`HybridSignatureSet`; a multi-proof object's fixed proof slots remain to be
defined. The digest is computed directly over the exact canonical
authenticated-object bytes from the initial `SRB1` magic octet through the
final octet preceding the terminal digest:

```text
final_authenticated_object_digest =
    SHA-384(AuthenticatedObjectBytes[0 .. total_length - 48))
```

Only the terminal digest value is excluded. The object's original prefix is
hashed unchanged, and its `body_length` counts the complete body including the
terminal 48-octet field. Implementations do not zero that field, rewrite the
length, parse and reserialize the preimage, add a free-form domain string, or
wrap the object in another digest-input frame. The canonical object already
binds its frame/object/schema, protocol/version/suite, exact body length, and
field order, so an additional `frame_type = 0x0005` would duplicate context
without adding a surviving substitution defense; `0x0005` remains unassigned.

Before state advancement, the receiver checks the caller-expected object
schema and suite, exact schema/body/total lengths and caps, fixed terminal
digest position, every schema-defined proof slot, component tag and width,
every required signature, pinned keyset state, and the recomputed final digest.
Truncation, extension, trailing bytes, missing digest, or an alternate field
order fails. The final digest provides exact-
object identity, hash-link, deduplication, and retry semantics; it is not proof
of authority by itself. Digest references do not authorize state until the
complete referenced object, every schema-defined role proof, and both
algorithm-component signatures within each role proof have been verified.

Because a valid ML-DSA signature may differ across signing attempts, the sender
persists the complete wrapper and final digest atomically before first emission.
Exact retry reuses those bytes rather than resealing or regenerating any
signature. A different valid wrapper for an already bound logical operation is
a conflict, not an interchangeable retry.

Domain separation uses closed typed registries, never free-form caller strings.
Authorization, possession proof, adoption acknowledgement, sender authorship,
transcript confirmation, collection/list digest, HPKE `info`, and HPKE AAD are
distinct purposes. Direction, scope, role, keyset, and generation remain
explicit even when also present in the core. Collections bind their collection
and element types, explicit count, ordering rule, and fixed-width child
digests; naked digest concatenation is forbidden. Digest-only references cannot
advance state until the referenced full canonical authenticated object has
been locally verified.

### SRBE-1 canonical encoding selection

The accepted first-slice canonical encoding family is sigRelay Binary Encoding
version 1 (`SRBE-1`), a schema-specific strict binary codec rather than a
general-purpose self-describing document format. Every SRBE authenticated object
type has one fixed field sequence and one legal encoding for each value. The
encoding id is part of the immutable suite assignment; changing encoding rules
or interpreting existing bytes differently requires a new suite id and reviewed
transition/reset.

The native Rust suite implementation is the client authority for SRBE-1
serialization, parsing, hashing, and signature-input construction. Dart and API
DTOs carry complete opaque canonical bytes and typed results; they do not
independently rebuild authenticated preimages. Any backend component that must
parse an authenticated SRBE-1 object uses an independently tested strict
implementation and the same published vectors. It never reconstructs signed
bytes from database columns or permissive JSON fields.

SRBE-1 requires:

- every closed numeric registry value for protocol family, suite, encoding,
  frame, object, schema, purpose, scope, role, direction, key/signature
  component, and collection type encoded as exactly one unsigned big-endian
  `u16`, with no mixed-width registry representation and with unknown or
  reserved values never accepted or reused;
- every schema field classified as a cryptographically significant `v2`
  identifier encoded as exactly 32 raw octets with no length prefix, UUID
  text/binary layout, UUID version bits, or UUID variant bits; the all-zero
  value is invalid, and each identifier kind belongs to a distinct typed
  namespace that rejects cross-kind substitution even when the 32 octets are
  otherwise identical;
- every generation, revision, monotonic replay/idempotency counter, and durable
  numeric ordering, entitlement, or cutoff boundary represented as an unsigned
  big-endian `u64`, with no wrap or saturation; every timestamp represented as
  unsigned big-endian `u64` POSIX milliseconds since
  `1970-01-01T00:00:00Z`; every encoded collection count and explicit
  collection index represented as an unsigned big-endian `u16`, with the
  declared count exactly matching the encoded elements and a schema-specific
  cap enforced before allocation; every variable-length byte string prefixed
  by its exact unsigned big-endian `u32` octet count while schema- or
  suite-fixed byte fields carry no redundant length; suite-fixed widths for
  cryptographic material; and no floats;
- fixed field order; every optional field present at its schema position as an
  unsigned big-endian `u16` absent/present discriminator followed by no value
  bytes or exactly the normal field encoding; every multi-variant union encoded
  as one unsigned big-endian `u16` variant discriminator followed by exactly
  that variant's schema-defined body and no redundant generic branch length;
  and schema-defined collection ordering;
- rejection before any attacker-sized allocation or state advancement of
  unknown tags or union variants, duplicate or omitted required fields,
  omitted option discriminators, option/variant payload mismatches, reserved
  values, wrong-width or out-of-range values, over-limit lengths/counts,
  length/body mismatches, trailing bytes, and non-canonical ordering; and
- byte-for-byte positive vectors plus wrong-tag, wrong-width, wrong-order,
  truncation, extension, duplicate, overflow, and cross-object substitution
  negatives across macOS, Windows, and Android.

Dart/API/JSON boundaries preserve these scalars as `BigInt`, decimal
text, or another exact integer representation; they never round-trip through a
floating-point number. Native SRBE bytes remain the signing/hashing authority.

The first slice does not use JSON, deterministic Protobuf, permissive CBOR, or
parse-and-reserialize normalization for signed or hashed bytes. Restricted
canonical CBOR remains a future-suite alternative, not an SRBE-1 fallback. The
remaining exact tag assignments, per-object layouts, and maximum sizes remain
the next reviewed construction package; selecting SRBE-1 and the accepted
registry/collection/byte-length rules does not yet accept those remaining wire
bytes.

The inventory-first construction gate is accepted. Before allocating any
remaining numeric registry value, M8-019 identifies every first-slice structure
by symbolic name and classifies whether it is a semantic core, HPKE header or
plaintext core, single-proof or multi-proof authenticated object, digest
aggregate, backend-private state, local protected state, or transport container
without independent end-to-end proof. The current inventory is
[`m8-srbe-first-slice-object-inventory.md`](m8-srbe-first-slice-object-inventory.md).
It assigns no wire numbers or layouts. Its purpose is to prevent ordinary
single-sender envelopes from silently becoming the universal model for
multi-role finalization, successor, provisioning, and device-set objects.

Timestamp encoding does not grant timestamp authority. Each schema identifies
whether a timestamp is client-claimed, server-accepted, or checked against a
specified trusted time source. A client-claimed timestamp may support audit and
broad sanity/freshness checks, but it cannot establish replay order, custody,
entitlement, or a cryptographic cutoff. Exact persisted retry bytes remain
idempotent even when their original timestamp has aged. Optional timestamps use
the same explicit option/union mechanism as other optional values, never zero
as a missing-value sentinel.

Each exact object schema MUST classify every cryptographically significant
`v2` identifier under one closed semantic namespace. Parsers and typed API
models preserve that namespace; bytes accepted as an epoch id, attempt id,
logical-message id, keyset id, package id, relationship-direction context id,
or any other identifier kind cannot be accepted in another identifier field
merely because their widths match. The fixed 32-octet representation is the
complete field encoding and never receives a redundant `u32` byte-string
length.

This identifier rule does not change the separate accepted representations:
closed registry values remain `u16`, SHA-384 digests remain exactly 48 octets,
generations/counters and timestamps remain `u64`, and cryptographic keys,
signatures, encapsulations, and nonces keep their schema- or suite-fixed
representations. A field name ending in `_id` does not override its explicit
schema classification; in particular, registry ids and digests are not
32-octet identifiers.

Each closed `u16` registry is an independent namespace. `0x0000` and `0xFFFF`
are permanently invalid. Stable assignments occupy `0x0001..0x7FFF`, are
allocated upward in an append-only registry, and are never reused or
reinterpreted. Development/experimental assignments occupy
`0x8000..0xFFFE`, are accepted only under an explicitly development-only
suite/schema configuration, and are rejected by production configurations.
Promotion creates a new stable assignment rather than reclassifying an
experimental value. Unknown, unassigned, invalid, or reserved values fail
closed and are never skipped. The same numeric value may have different
meanings in different registries because its schema position fixes the
applicable namespace.

The stable encoding registry assigns `0x0001` to `SRBE-1`. This identifies the
canonical encoding family's invariant parsing and representation rules; object
type and schema version identify each exact body layout, while suite id binds
the cryptographic construction. `0x0001` is immutable but does not by itself
claim that any current suite or schema is production-ready. An incompatible
change to SRBE's family-level rules requires a new encoding id.

No development suite id is assigned to a partial feasibility spike or an
incomplete/provider-mismatched construction. The earlier non-wire feasibility
spike therefore left `0x8000` unassigned: its revision documentation was
inconsistent, deterministic sender reconstruction, exact SRBE frames,
cross-provider wrappers, provider assurance, and Windows live evidence were
still open.

The suite registry does not assign its first development id until one complete
executable tuple has exact standards/draft revisions, encoding/framing and
verification semantics, providers for every required component, and reviewed
positive and negative HPKE plus strict dual-signature vectors. M8-022 satisfied
that gate with fresh exact SRBE objects, local Rust and CIRCL reconstruction,
and reviewed macOS, Android, and Windows evidence. Its qualification vectors
encoded proposed value `0x8000` because the suite id is authenticated input;
before the separate owner decision that was a candidate label rather than an
assignment.

The candidate-vector manifest binds the suite-registry namespace, proposed
value, exact algorithm/draft/provider tuple, and an ordered `vector_set_digest`
computed over the vector artifacts with the manifest excluded; it labels the
package non-normative and non-wire. A separate `vector_package_digest` is then
computed over the canonical manifest plus the ordered vector set and recorded
outside its own preimage. Only an isolated vector harness pinned to that
manifest may permit the proposed value. Ordinary clients, backend protocol
paths, application fixtures, persisted protocol state, transmitted objects,
and production configurations rejected it while unassigned. The project owner's
2026-07-23 approval of allocation-bundle SHA-384
`a8dfb8e8fdc0c6d57c931bb86b9b710bb0b40079a2ab5e318b315a5e01b8fed05d4033f33ce8943e8967ebacc2c22da8`
then atomically assigned the exact tuple as development application suite
`M8-022-MINIMAL-V2-DEV` `0x8000` together with its complete companion package.
Ordinary and production configurations still reject it. If any bound
construction changes, a new package and assignment are required. A later
stable promotion or incompatible draft/RFC construction receives a new id
under the append-only policy.

The service-authority suite registry now assigns development-only value
`0x8001` to `F1-HARNESS-SRAE-STRICT-ED25519-MLDSA65`. This assignment fixes
SRAE-1 full SHA-384 typed framing, the exact 174-octet
`ServiceEvidenceTbs`, ordered proof components
`0x0001 || Ed25519[64] || 0x0002 || ML-DSA-65[3309]`, pure RFC 8032
Ed25519, and FIPS 204 ML-DSA-65 with empty context. Both components verify the
identical complete TBS under strict `AND` policy. The project owner approved this exact
atomic assignment on 2026-07-22 against evidence baseline
`1a252b8e959c0eacf5d701cdb978056403d21d43` and reviewed allocation-bundle
SHA-384
`3c1fa73d211c480dc4ec4cf2ae3d1dec34a55f92442793719d5375e0c48a6f65a6c3c95e30417cfc275f558efb131220`.

The assignment is immutable and development-only. Ordinary and production
runtimes continue to reject `0x8001`; this decision authorizes no runtime
dispatch, persistence, transport, provider-registry assignment, or stable
promotion. The 2026-07-22 SRAE decision itself allocated neither application
suite `0x8000`, SRPA candidate `0x8002`, candidate object `0x0006`, nor any F1
family, prefix, object, schema, or purpose value. The later M8-022 decision
assigned application suite `0x8000` and only its exact materialized companion
package; it still does not enable or reallocate service suite `0x8001`.

Static receive epochs do not provide a continuous ratchet. Compromise of an
epoch receive key can expose captured ciphertext for that relationship and
epoch. Rotation limits future exposure only after fresh receive material is
installed, the compromised material is excluded, and old keys are deleted.

Therefore:

- epochs MUST be bounded by time and by message or ciphertext volume;
- mandatory rotation triggers include device addition; device removal of every
  receive, sender-auth, and relationship-control secret the device held;
  suspected compromise, relationship rebootstrap, key exposure, suite
  migration, and state corruption;
- expired epoch private keys SHOULD be securely deleted when retention and
  recovery policy no longer require them;
- the protocol MUST NOT claim forward secrecy, self-healing, or
  Signal-equivalent post-compromise security for static HPKE epochs;
- envelope versions, state machines, and migration rules MUST reserve a clean
  upgrade path for a concurrency-safe ratchet or stronger successor.

The exact maximum lifetime, message/byte ceiling, stale-head age, and overlap
limits are unresolved numeric parameters and implementation blockers.

Full ratchet implementation is deferred from the first bounded epoch slice, but
the architectural choice is not deferred. Before epoch mode becomes the mature
durable transport for retained messaging,
The project owner and the development manager MUST either:

- accept a reviewed concurrency-safe ratchet contract and implementation path;
  or
- explicitly accept bounded static epochs as the final security tradeoff after
  adversarial review.

## Ciphertext and Authenticated Context

Every envelope must logically authenticate at least the following fields. This
is a logical authenticated-content model, not a requirement that every field be
visible in an outer transport header. Its exact preimages are acyclic:

```text
envelope_version
protocol_family
suite_id
relationship_direction_context_id
epoch_id
epoch_generation
epoch_manifest_digest
logical_message_id
client_submission_id
content_type
content_schema_version
logical_payload_id
payload_digest
custody_class
client_created_at
plaintext_length_bucket
HPKE_encapsulation
ciphertext_length
ciphertext
ciphertext_digest
sender_authentication
envelope_digest
```

`EstablishedEnvelopeOuterHeaderCore` contains only the approved outer/AAD
fields: envelope version, family, suite, relationship-direction context, epoch
id/generation/manifest digest, logical message/submission ids, custody class,
client creation time, and plaintext-length bucket. `EncryptedContentCore`
contains content type/schema, logical payload id, payload digest, and exact
payload bytes. The semantic fields remain encrypted as required below.
Construction persists both cores, HPKE-encrypts the encrypted-content core
using the exact expected `HpkeInfoFrame` and reconstructed 72-octet
`HpkeAadFrame` containing the domain-separated outer-header-core digest,
computes the ciphertext digest over exact encapsulation/length/ciphertext bytes,
signs the domain plus outer-header-core digest and ciphertext digest, then
computes the final envelope digest over the complete preceding canonical
fields. No digest preimage contains itself and no HPKE AAD depends on ciphertext
output.
Required vectors cover every intermediate digest/signature plus changed outer
header, encrypted semantic field, encapsulation, ciphertext, sender signature,
self-digest injection, and logical id reuse with different bytes.

All routing and semantic fields MUST be authenticated within the envelope,
whether as encrypted content or protected associated data according to the
approved field-visibility layout. A recipient MUST reject any mismatch with its
pinned relationship, direction, protocol family, epoch manifest, or content
policy.

The `v2` outer routing surface MUST use only the established sender-scoped CRDH
or a reviewed opaque successor with equivalent privacy properties. It MUST NOT
carry raw account ids, backend relationship/route ids, device/grant ids,
aliases, request targets, relationship-control keys, or sender-auth keys. The
encrypted/authenticated relationship context is a cryptographic binding, not a
backend lookup handle.

Logical message and submission identifiers MUST be cryptographically random or
otherwise collision-resistant without relying on a shared multi-device mutable
counter. Reuse of a logical ID with different authenticated bytes MUST be
rejected.

## Sender Authentication and Authorship

Encryption to the recipient's receive key proves confidentiality to the epoch;
it does not prove who authored the message.

Ordinary established messages therefore require a separate unlinkable,
relationship-scoped sender-auth key with a complete lifecycle:

- generation and protected storage;
- bootstrap or certification under the accepted relationship-control
  transcript;
- per-relationship and per-protocol scope;
- rotation and expiry;
- device addition and removal behavior;
- relationship rebootstrap behavior;
- revocation and stale-key rejection.

The sender signature MUST cover the complete authenticated header digest and
ciphertext digest. Authorship means authenticated within this relationship, not
to a globally visible account identity or named device. The key and every
certificate/proof for it MUST be unlinkable across relationships. Device-level
attribution, if ever added, is a separate metadata and privacy contract.

Receive secrets MUST NOT authenticate the sender. A recipient must not be able
to forge apparent inbound authorship merely because it can decrypt.

## Typed Payload and Privilege Boundary

The epoch transport MAY carry typed payloads, but it does not authorize their
semantics. Every authenticated envelope MUST bind `content_type`,
`content_schema_version`, a collision-resistant logical payload identity, and
the exact payload bytes or an unambiguous digest of those bytes. A logical
payload identity reused with different authenticated bytes MUST be rejected.
For the first slice, `content_type`, `content_schema_version`,
`logical_payload_id`, and `payload_digest` MUST be inside encrypted authenticated
content. Any later outer-visible exception requires separate explicit approval,
a demonstrated routing need, and accepted metadata leakage. The backend MUST
NOT receive these fields as explicit outer metadata; use, derive, or store them
for outer routing or indexing; or select, strip, or rewrite them. Probabilistic
inference from permitted ciphertext-size, timing, traffic-pattern, or other
metadata is not prevented or claimed.

Chat sender authentication proves only transport authorship within the
established relationship. It grants no controller, tool, account-management,
external-action, or other privileged authority. Unknown or unsupported content
types and schema versions MUST fail closed and be rejected or quarantined; they
MUST NOT be interpreted as ordinary chat or coerced into another type. A
quarantined payload is inert: it MUST NOT be rendered or previewed, indexed,
exposed to a controller, passed to any privileged handler, acknowledged as
`processed`, or cross-coerced into another schema. `v1` chat text MUST NOT be
elevated into privileged input.

Any downstream protocol that assigns privileged semantics MUST define and
verify its own principals, grants, capability scope, replay rules, consent, and
execution behavior independently of this transport. Epoch transport replay and
deduplication make no semantic or external exactly-once claim.

## Retention, Listing, and Acknowledgement

Epoch mode stores one private ciphertext row per logical message, not one row
per recipient device. This does not remove device-specific private state.

Listing authorization MUST establish that the caller:

- is a currently enabled trusted device;
- possesses the required private listing capability;
- is entitled to the specific epoch and activation interval;
- is not asking for pre-enrollment epochs;
- has not been disabled for future listing.

For provisioning list, retrieval, installation, and receipt, authorization also
MUST bind the caller's current signed `DeviceSetLink` head and revision, grant
generation, complete provisioning-identity binding revision, both bound key
generations, and exact current capability bits. A
capability-reduction CAS atomically invalidates every stale role-bearing cursor,
download, install, and receipt authorization. Recipient verification repeats
the same current-head/revision/capability check; backend acceptance alone cannot
make stale package roles installable.

The backend may maintain private per-device entitlement and processed cursors.
Those rows and counts MUST never be sender-visible.

`processed` means that ciphertext authentication and decryption succeeded,
transport replay state was durably committed, and a supported payload was
durably reconciled into its allowlisted local content store before
acknowledgement. Unknown, unsupported, or fork-ambiguous quarantine is never
acknowledged as `processed`. It does not mean read, synchronized to every
device, accepted by a privileged consumer, executed, externally completed,
recoverable as history, or processed by every device.

Retention MUST use a bounded TTL independent of acknowledgement. Acknowledgement
MUST NOT trigger early global deletion: first-device deletion breaks offline
catch-up, while waiting for every device lets stale membership pin data.

The existing seven-day custody period is a configurable first-slice maximum,
not a delivery, reinstall, recovery, history, or availability guarantee. Any
change requires explicit product and privacy review. Retained epoch ciphertext
is not readable history; a device can decrypt it only if it legitimately holds
the exact epoch key.

The first epoch slice MUST NOT expose sender-visible delivery, read, or handled
receipts. Any later receipt design requires separate product/privacy review;
the narrowest possible account-level claim would be that at least one currently
authorized device durably reconciled the message, without exposing device,
count, or precise-time information.

## Recovery and History

Surviving trusted devices that still hold valid relationship secrets MAY
preserve relationship continuity and distribute deliberately authorized future
state to another trusted device. A separately designed, user-controlled E2EE
backup MAY restore only the exact relationship secrets and history the user
deliberately backed up. The backend never manufactures or reconstructs them.

If no surviving trusted device and no user-controlled backup holds a
relationship's secrets, its control keys, sender-auth keys, receive epochs,
sessions, and readable history are permanently gone. This is the accepted
product rule: **if the user did not preserve it on a surviving device or back it
up, it is gone**. Credential recovery MAY restore access to the same
backend-private account, aliases/profile state, and authority to establish
future relationship state. It MUST NOT imply cryptographic continuity or
readable-history recovery.

The existing canonical DM route MAY carry an inert relationship-rebootstrap
proposal after continuity loss. The proposal:

- is a distinct, domain-separated control payload, not ordinary chat and not
  first-contact discovery;
- uses backend account continuity only to deliver over the existing private
  route. Canonical-route delivery provides no proof of old relationship
  cryptographic continuity, old identity-key possession, or continuity of the
  human behind the account;
- creates fresh, independently generated, domain-separated
  relationship-direction contexts, control keys, sender-auth keys, and receive
  epochs;
- remains quarantined until the contact explicitly accepts the security-state
  change. That action trusts the freshly presented relationship state; it does
  not certify or restore the lost old identity;
- MAY offer manual or out-of-band fingerprint/QR verification to strengthen
  confidence in the fresh state. Without it, the product may claim only that
  the user accepted fresh state delivered through the backend-routed canonical
  relationship, not cryptographic continuity with the old relationship; and
- never lets old relationship state mutate, merge with, or roll back the newly
  accepted generation.

If superseded old relationship state later reappears, clients quarantine it as
an observable conflict. They MAY preserve old local history separately, but
MUST NOT automatically resume, merge, prefer, or use it to alter the current
relationship generation.

History sync or backup remains a separate authenticated encrypted protocol with
its own user-controlled keys, deletion, retention, compromise, and recovery
semantics.

## Coordinated Development Cutover and Pre-Deployment Gate

The first `v2` slice is a deterministic development reset, not a rolling
migration:

- inventory the intended dogfood accounts, devices, relationships, backend
  state, and supported client builds before reset;
- advance the server-enforced `protocol_schema_epoch`, atomically disable the
  old mutation procedure namespace, and fence stale clients before deleting or
  deliberately stranding old `v1` sessions, relationship rows, custody, replay,
  and local protocol state;
- re-pair fresh relationships using only the accepted `v2` construction;
- move Windows, Android, and backend validation together; and
- reject every stale or unsupported client at the procedure namespace and
  schema-epoch gate before it can mutate account, relationship, custody,
  entitlement, or protocol state.

A fresh `v2` relationship has no ordinary `v1` mode, compatibility fallback,
dual-send, cross-family deduplication, drain, installed-state import, or
pre/post-cutover message class. Old state remains bound to its old namespace and
is not reinterpreted or re-encrypted. Reset evidence must demonstrate that old
procedures are disabled or non-mutating, the current epoch is enforced server-
side, and no stale client or row can participate after the fence.

Before public or production deployment, a separate reviewed gate MUST provide:

- a production version-support and staged-rollout policy;
- a canonical authenticated successor/migration contract, including rollback,
  downgrade, partial deployment, recovery, and abort behavior;
- fail-closed backend/client version-skew tests;
- tests for every supported-version combination, with explicit rejection of
  unsupported `v1` an acceptable first policy;
- adversarial multi-device dogfood under the intended rollout topology; and
- closure of raw-identifier privacy debt plus build-proven release exclusion of
  debug/inspector surfaces.

The historical selected authenticated `v1` origin-session proposal and
capability weakening policy are deferred migration research, not accepted
first-slice behavior.

## Debug, Inspector, and Logging Boundaries

Debug evidence must use schema allowlists, release exclusion, and local access
controls. Validation convenience does not override the privacy model.

Never expose:

- private receive keys, sender-auth private keys, derived secrets, or wrapped
  shares;
- membership sets, device identities, grant IDs, reachability IDs, or share and
  target counts;
- stable epoch IDs, complete manifest digests, predecessor histories, exact
  rotation timing, or membership churn;
- per-device entitlement, listing, cursor, or acknowledgement state;
- ciphertext, plaintext, encapsulated keys, nonces, or signatures;
- raw fork evidence containing stable account or relationship identifiers.

Even coarse booleans may reveal churn when polled repeatedly. Safe validation
evidence must be local-only, access-controlled, rate-bounded where necessary,
and phrased as operation-scoped outcomes rather than persistent account state.
The first epoch slice has no production remote epoch inspector. Any future
remote inspection requires its own explicit threat model and approval.

## Product Claims

Allowed, once implemented and validated:

- Messages are addressed to a private relationship, not a sender-visible device
  target list.
- A newly added device receives future messages by default.
- Removing a device begins prospective key rotation; material already obtained
  cannot be remotely erased.
- Recovery may restore future account access without restoring old chats.
- Delivery and local history can differ between authorized devices.
- Loss of relationship secrets requires explicit relationship rebootstrap and
  may require contact reverification.

Forbidden without a separate accepted contract and evidence:

- remote wipe, instant revocation, or retroactive deletion;
- all devices are synchronized;
- recovery restores chats or the server can restore encrypted history;
- account credential recovery proves old relationship cryptographic continuity;
- sent from a specific device without device-authorship proof;
- read or delivered on all devices;
- all metadata or device activity is hidden;
- forward secrecy, self-healing, post-compromise security, or
  Signal-equivalent security for static epochs.

## Required State Machines and Review Gates

Before implementation approval, the contract must be completed with canonical
state machines and vectors for:

- normal epoch creation and renewal;
- authenticated-invitation fresh bootstrap, invitation/reply retry and replay,
  exact attempt binding, and independent relationship-direction control keys;
- backend-private capable-grant authorization and expected-head compare-and-set
  success, conflict, reconciliation, revocation, and retry;
- device addition and removal with separate backend-retrieval,
  incoming-receive, outgoing-sender-auth, and relationship-control cutoff
  states, including partial per-relationship progress;
- epoch expiry and stale-head behavior;
- observable fork, rollback, and fork recovery;
- inbound freeze and inert quarantine for ambiguous manifests, shares, and
  envelopes, including losing-branch representation;
- surviving-device and user-controlled-backup continuity restoration;
- credential-only recovery, explicit relationship rebootstrap acceptance with
  and without manual/out-of-band verification, and superseded
  relationship-state quarantine;
- sender-auth creation, rotation, revocation, and recovery;
- message replay and exact retry;
- retention, listing, entitlement, cursor, and TTL cleanup;
- removal retrieval-entitlement races, rotation of every relationship secret
  held by the device, peer adoption of all replacement key classes, and the
  colluding-backend isolated-stale-branch residual;
- delayed old-epoch proof validation, including sender backdating, backend
  withholding, branch conflict, and equivocation;
- typed-payload encryption/visibility, unknown-schema inert quarantine, and
  negative tests for render, preview, indexing, controller exposure,
  privileged handling, processed acknowledgement, and cross-schema coercion;
- deterministic development reset/fence/re-pair and pin loss.

Required approval gates:

1. protocol and cryptographic construction review;
2. authority, fork, and recovery review;
3. product wording and permanent-loss review;
4. backend metadata, entitlement, and privacy review;
5. coordinated-cutover fence/reset review; production mixed-version migration
   review is a separate hard pre-deployment gate;
6. canonical encoding and native cryptographic test-vector review;
7. epoch-focused adversarial integration review;
8. adversarial Windows/Android dogfood after all earlier gates pass.

## Open Parameters and Blockers

The architecture direction and owner choices A-E are accepted. M8-022 now
makes only its exact one-device, release-excluded scaffold normative and
assigned; broader `v2` implementation and conformance remain blocked on:

- remaining exact SRAE service semantic-core schemas and their atomically
  allocated object/schema/digest-purpose/evidence-purpose assignments; the
  exact initial provisioning-challenge issuance core and tuple, exact 3,567-
  octet outer wrapper, external proof digest, and schema-owned delivery/
  reference rules and exact 2,108-octet online service-key certificate core and
  atomic `0x0002` tuple are accepted; the exact 154-octet Genesis / 202-octet
  Successor checkpoint core and atomic `0x0003` tuple are accepted and focused
  adversarial review returned `SHIP` with no pending or rejected finding;
  immutable service suite id, service-key successor evidence, custom profile
  encoding/fingerprint/TLS policy,
  profile storage/sync/CRUD/UI/switching, account discovery, owner-controlled
  hardened checkpoints, and federation; the environment-scoped profile model
  and strict Ed25519-plus-ML-DSA-65 service-authority algorithm/composition,
  distinct service semantic types, fixed 3,377-octet component codec, and exact
  SRAE-1 dispatch, typed SHA-384 semantic-core digest frame, 174-octet service-
  evidence TBS, and schema-body/reference/primitive profile are accepted;
- final assignment of the accepted hybrid algorithms, SHA-384 frame contract,
  and SRBE-1 family to an immutable draft-pinned suite id; exact numeric tags,
  remaining per-object field layouts and length/cap rules, closed registries,
  independently reviewed native-library path, and interoperable positive/
  negative vectors;
- post-quantum size consequences, including inline contact-QR replacement,
  ordinary-envelope overhead, and provisioning behavior at the 20-device and
  at-least-200-device support tiers;
- complete sender-auth, routine epoch-rotation/expiry, fork quarantine,
  losing-branch, delayed-old-epoch, and four-axis removal state machines;
- implementation schemas and evidence for capability CAS, device-set chain,
  complete provisioning batches, entitlement/list cursors, package/message TTL
  cleanup, crash recovery, and the 20/200 tiers;
- exact SRDS core tuples and canonical layouts for DeviceSet Link and completed
  mutations; the common SRDS-1 frame, four capability-state leaves, exact
  revision-0 Genesis tuple/layout/chain lifecycle, and prospective
  `InitialGrantGenesisConsentProof` boundary are accepted. Exact Link,
  mutation and later activation evidence remain open; the one-candidate/one-
  challenge topology, exact preliminary current-issuer tuple/carrier, pinned
  challenger-certificate boundary, fresh challenge identity/decomposition, and
  independent ten-minute ceiling are accepted. Exact fresh HPKE/response tuples
  remain open; focused security, arithmetic/parser/registry, and cross-document
  reviews returned `SHIP` with every finding handled and none pending or
  rejected; the later accepted dependency correction requires exact fresh
  challenge/response evidence and four readiness-input leaves before any
  binding/readiness allocation;
- the exact SRPV-1 `ProvisioningIdentityVerifierBundleCore`, semantic-digest
  frame, atomic tuple, draft-pinned X-Wing KEM public-key profile, strict-hybrid
  auth profile, and uniqueness/lifecycle boundary are owner-approved; focused
  independent reviews returned `SHIP` with no pending or rejected findings.
  The immutable client-pinned first-slice capability-registry boundary and
  `FreshDistinctAccount` multiplicity semantics are accepted. The exact SRAC-1
  numeric registry/commitment, 2,152-octet initial grant proposal, and 96-octet
  account-creation profile are also accepted with their exact common frames.
  The exact 208-octet `AccountCreationIntentCore`, 230-octet SRAC frame, and
  object/schema/purpose tuple `0x0004 / 0x0001 / 0x0004` are now accepted,
  including strict typed child validation and atomic exact-byte custody. The
  creation principal/session/policy/abuse binding is accepted as encrypted or
  opaque backend-private replay/custody state, never portable semantics or a
  reservation-core/proof commitment. The two-durability-domain prepare, sign,
  and finalize fence is accepted with exact states `PREPARED_BURNED ->
  SIGNER_ESCROWED -> ALLOCATED_RELEASE_PENDING -> SIGNER_RELEASE_WITNESSED ->
  ISSUED_DELIVERY_ENABLED`: allocation makes the id real but not issued, the
  signer durably witnesses the exact commit/currentness, and only a later issue
  CAS arms delivery before signer export. The exact 120-octet reservation core,
  142-octet digest input, atomic family-local object/schema/digest/evidence
  `0x0004 / 0x0001 / 0x0004 / 0x0004` tuple, result frame `0x0004`, fixed
  prefixes, and 3,703-octet structural carrier are accepted. The carrier is one
  dedicated non-universal `AccountIdReservationResult` frame containing exact
  raw core then one inline complete proof. Focused post-edit privacy/security,
  byte-arithmetic/canonical-parser, and cross-document consistency reviews of
  this exact allocation returned `SHIP`; all findings are handled and none is
  pending or rejected. The complete lifecycle is also owner-approved with
  protected 30-minute/five-minute TTL/skew enforcement, monotonic terminal
  facts, activated-only inert result recovery, 24-hour/seven-day/180-day
  retention, permanent anchors, ordered GC, and exact forward-only restore;
  focused post-edit timing/security, privacy/retention/GC, and adversarial
  restore/cross-document consistency reviews returned `SHIP`; all findings are
  handled and none is pending or rejected. The broader construction remains
  `REVISE` pending activation and other open gates. The owner-approved
  activation dependency correction requires the exact capability snapshot and
  separate complete eligible-device, messaging-device, and relationship-
  control commitments before revision-0 DeviceSet Genesis or any activation
  construction can close; those four exact pure leaves and the exact Genesis
  tuple/layout/chain and consent-only boundary are now accepted. Focused
  security/non-circular-authority, byte-arithmetic/canonical-parser, and
  privacy/state/cross-document consistency reviews returned `SHIP`; all
  findings are handled and none is pending or rejected. The next package is
  the complete fresh HPKE framing/purpose matrix, immutable application suite,
  provider assurance, and positive/negative vectors; the four readiness-input
  leaves follow it, before binding/readiness, consent, and final activation;
  the strict hybrid verifier and SRAA-1 `GrantVerifierDigest` core/frame and
  atomic family-local `0x0001` tuple are accepted and reviewed `SHIP`; the
  reservation architecture's focused adversarial recheck also returned `SHIP`,
  with no pending or rejected finding;
  account-authority TBS/proof/evidence/retry/vector/provider contracts also
  remain separate later gates;
- numeric epoch lifetime, message/byte ceiling, stale-head age, overlap, and
  key-retention windows beyond the exact M8-022 scaffold's fixed 24-hour,
  1,024-message, 4-MiB, zero-overlap limits;
- ratchet contract or broader acceptance beyond M8-022's bounded static-epoch
  scaffold; and
- safe local validation evidence schemas plus coordinated reset/dogfood proof.

These are recorded blockers, not details delegated to implementation.

## Accepted Decisions

The project owner and the development manager accepted the decisions below through 2026-07-23,
including the exact M8-022 atomic package. No previously presented owner
decision remains open; remaining broader construction choices listed above
have not yet been presented for acceptance, and implementation evidence remains
a separate gate:

- because sigRelay is not publicly or production deployed, the first `v2`
  implementation uses a coordinated development cutover and may reset/re-pair
  dogfood state while updating Windows, Android, and backend validation
  together; live `v1` negotiation, mixed-version operation, and in-place
  session migration are deferred to a mandatory pre-deployment migration
  contract, while protocol versioning, durable pins, and downgrade-resistant
  successor rules remain architectural requirements;
- directional per-established-relationship receive epochs as the leading `v2`
  architecture;
- old `v1` dogfood state is deleted or stranded during deterministic reset and
  is not ordinary transport inside a fresh `v2` relationship;
- future-only epoch access for newly added devices;
- per-environment server profiles as the client trust-bootstrap boundary: the
  official app pins its official offline protocol root, explicitly reviewed
  custom endpoint/environment/root profiles are supported, profile selection
  and state scoping precede account lookup, TLS and protocol-root checks are
  cumulative and distinct, root conflicts and environment substitution fail
  closed, and multi-profile support makes no federation claim;
- one logical independently generated Ed25519-plus-ML-DSA-65 hybrid keyset for
  each environment's offline protocol root and separate independently generated
  keysets for every issuer/challenger generation, with strict same-TBS `AND`
  verification, closed service-evidence purposes/replay namespaces, and no
  cross-role/environment/generation reuse or fallback; service evidence uses
  distinct `ServiceEvidenceTbs`, `ServiceHybridSignatureComponents`, and
  `ServiceAuthorityProof` types, with only the exact 3,377-octet untrusted fixed-
  pair component codec shared across service and relationship families; service
  evidence additionally uses exact SRAE-1 dispatch/prefix bytes, separate
  registries/newtypes/verifier paths, an exact typed `22 + n`-octet SHA-384
  semantic-core digest frame, and an exact 174-octet service-evidence TBS rather
  than the SRBE-1 relationship frames; SRAE cores are schema-body-only, every
  account-scoped operational core directly carries its typed `AccountId`, and
  cross-core references use the full semantic-core digest as identity only
  while authority is separately resolved and verified; the exact 264-octet
  initial challenge-issuance core and its atomic `0x0001` registry tuple, exact
  3,567-octet outer proof under frame `0x0003`, external proof digest, and
  initial-inline/later-schema-owned reference behavior, authority lifecycle/
  custody profile, and exact 2,108-octet online service-key certificate core
  with its atomic `0x0002` object/digest/evidence tuple and schema `0x0001` are
  accepted and its focused adversarial review returned `SHIP` with no pending
  or rejected finding; the exact 154-octet Genesis / 202-octet Successor online
  service-authority checkpoint core and its atomic `0x0003` object/digest/
  evidence tuple with schema `0x0001` are accepted and focused adversarial
  review returned `SHIP` with no pending or rejected finding; the official
  180-day certificate and 14-day checkpoint interval ceilings/defaults,
  day-seven successor target, configurable zero-to-five-minute skew, protected
  clock-floor algorithm, raw containment, turnover margin, outage recovery,
  monotonic backup merge, and full-lineage no-TTL authority-artifact retention
  policy are accepted and focused adversarial review returned `SHIP` with no
  pending or rejected finding; the configurable-only-shorter ten-minute
  initial-challenge TTL, fenced single-emission/CAS lifecycle, exact retry,
  24-hour failure-byte, seven-day success-recovery, 180-day typed-tombstone,
  conflict no-TTL, GC, and monotonic restore policy is accepted and focused
  challenge/replay review returned `SHIP` with no pending or rejected finding,
  while remaining schemas, suite id, successor evidence, and policy/profile
  encoding remain open;
- DeviceSet state and mutation semantic cores use the separate SRDS-1 family:
  exact magic `SRDS`, encoding id `0x0001`, semantic-digest frame type `0x0001`,
  a 16-octet prefix and `22 + n`-octet full SHA-384 digest input. Digest
  identity never grants authority; the complete external proof is verified and
  retained separately. The later exact gate assigns Genesis object/schema/
  purpose `0x0005 / 0x0001 / 0x0005` and its 426-octet layout; Link, mutation
  classes, service-suite, and SRBE values remain unassigned. Focused SRDS-1
  framing and Genesis security/non-circular-authority, byte-arithmetic/
  canonical-parser, and privacy/state/cross-document consistency reviews
  returned `SHIP`; all findings are handled and none is pending or rejected;
- `v2` account-grant authority uses distinct all-zero-invalid raw 32-octet
  typed `EnvironmentId`, `AccountId`, `GrantId`, and
  `GrantAuthorizationKeyId` values. Legacy 16-octet hex/base64url ids are never
  hashed, padded, widened, or reinterpreted; development state receives fresh
  authenticated `v2` identities or is reset, with no silent migration.
  Account-bound verifier digests require an allocated `AccountId`.
  `grant_generation` starts at `1`, advances exactly by one only when the grant
  authorization-key id, verifier profile, or canonical verifier bytes change,
  and is also the earlier symbolic backend-grant `signer_key_generation`.
  Capability/status/replay/provisioning-binding/metadata changes do not advance
  it. A disabled generation is terminal; re-enablement requires fresh
  credentials and a fresh generation, preferably a fresh grant. Focused
  adversarial recheck returned `SHIP`, with no pending or rejected finding;
- backend grant-verifier identity uses the separate SRAA-1 family and exact
  2,124-octet `GrantVerifierCore` plus 2,146-octet SHA-384 digest frame. Its
  encoding, frame, object, schema, digest purpose, `UserDevice` grant type, and
  strict Ed25519-plus-ML-DSA-65 profile each receive family-local `0x0001` in
  distinct registries. The profile fixes raw 32/64-octet pure Ed25519 and
  1,952/3,309-octet pure FIPS 204 ML-DSA-65 components over the identical
  canonical TBS with empty contexts and strict `AND`; no fallback, prehash
  variant, component reuse, or legacy Ed25519-only reinterpretation exists.
  Digest identity never grants authority. The account-authority TBS/proof/
  evidence/retry/vector/provider package and service suite remain unassigned;
  focused SRAA-1 adversarial recheck returned `SHIP`, with no pending or
  rejected finding;
- fresh-account creation uses one issuer-authenticated two-phase AccountId
  reservation and final activation. The client's typed nonzero 32-octet
  `AccountCreationAttemptId` is the sole reservation replay identity; the
  intent excludes AccountId. `AccountAccessIssuer` authenticates and authorizes
  the exact attempt/intent. The allocation ledger prepares and permanently
  burn-fences one CSPRNG-generated candidate before the isolated issuer signer
  durably escrows one exact proof. A linearizable allocation CAS makes
  the id real in `ALLOCATED_RELEASE_PENDING` but does not issue it or arm the
  outbox. The signer records an exact backend-private release witness; a later
  issue CAS enters `ISSUED_DELIVERY_ENABLED` and arms delivery; only then may
  the signer export. No transaction spans the two durability domains, and the
  coordinator can execute but cannot independently authorize.
  The inert private reservation grants no account or bearer/discovery/challenge
  authority, and its proof never authorizes possession challenge issuance;
  that requires a separate current typed issuer authorization bound to the
  reservation, attempt, intent, AccountId, and bootstrap context. Only after
  exact issuer-proof verification may the client construct the account-bound
  verifier. A distinct
  `InitialAccountActivationId` CAS creates the account, generation-1 grant,
  revision-0 Genesis, capability commitments, provisioning/readiness,
  reachability, security event, and exact terminal result atomically; existing-
  account enrollment remains Link. Reservation lifetime defaults to and is
  capped at 30 minutes, configurable only shorter and never extended. Expiry
  requires a fresh attempt/intent/AccountId for any continuation; same-attempt
  terminal-result lookup remains a replay-schema gate and cannot restore
  authority. The reusable SRPV-1 provisioning-verifier bundle and account-free
  SRAC-1 grant/profile leaves and exact compact 208-octet intent are now
  accepted. The intent uses the 230-octet SRAC frame and atomic
  object/schema/purpose tuple `0x0004 / 0x0001 / 0x0004`; one exact typed child
  artifact per role is locally parsed and recomputed in the same authenticated
  context, with no resolver or digest-only acceptance. The private creation-
  principal equality binding is deleted after full result GC; any other
  backend-private session, policy, or abuse retention remains server-side
  policy and never becomes portable-proof semantics. Permanent attempt/intent/
  child/AccountId tombstones retain no principal-derived token. The portable
  proof claims only current
  issuer authorization of the exact environment, attempt, intent, AccountId,
  and expiry. The exact 120-octet reservation core, atomic SRAE object/schema/
  digest/evidence tuple, result frame `0x0004`, fixed digest/TBS/proof/result
  prefixes, and exact 3,703-octet result are accepted. The complete protected-
  clock/TTL/skew/replay/retention/GC/restore/terminal lifecycle is also
  accepted. The fresh-account activation dependency correction is also
  accepted. The exact four capability-state leaves are now accepted. Focused
  security/privacy, byte-arithmetic/canonical-parser, and cross-document
  consistency reviews returned `SHIP`; all findings are handled, and none is
  pending or rejected.
  Revision-0 Genesis tuple/layout/chain and the prospective consent-only
  boundary are now accepted. Focused security/non-circular-authority, byte-
  arithmetic/canonical-parser, and privacy/state/cross-document consistency
  reviews returned `SHIP`; all findings are handled and none is pending or
  rejected.
  The one-candidate/one-challenge activation retry topology is accepted;
  focused replay/lifecycle/restore, authority/privacy, and cross-document
  consistency reviews returned `SHIP`; all findings are handled, and none is
  pending or rejected. The exact preliminary current-issuer tuple/carrier,
  pinned challenger-certificate boundary, distinct fresh challenge identity/
  decomposition, and ten-minute ceiling are accepted. The later binding/
  readiness correction is accepted. The exact 240-byte fresh header, 64-byte
  independent-secret-and-nonce plaintext, conditional 1,444-byte X-Wing/
  ChaCha envelope, 200-byte issuance core, indivisible 5,227-byte challenge
  carrier, and a distinct provisional semantic evidence family provisionally
  labeled `SRPA-1` with 368/254/3,647/4,031-byte response-core/TBS/proof/carrier
  construction are accepted. The provisional label assigns no ASCII magic,
  encoding/version id, family dispatch, or permanent family identity.
  Plaintext-digest confidentiality through the signed response and raw-child
  local recomputation/byte comparison are mandatory. Permanent registry/
  prefix/HPKE-purpose/suite/provider/vector
  allocation remains `REVISE`; the complete fresh HPKE framing/application-
  suite/provider-assurance/vector package is next, before the four readiness-
  input leaves.
  No value was allocated by the historical account-creation-intent dependency
  correction. Its two major review findings are handled;
  the same independent reviewer returned `SHIP`, with no pending or rejected
  finding;
- provisioning verifier identity uses the exact 3,356-octet SRPV-1 bundle core
  and 3,378-octet SHA-384 frame with family-local `0x0001` assignments for
  encoding, frame, object, schema, purpose, X-Wing public-key profile, and
  strict-hybrid auth profile. The X-Wing profile pins the exact drafts/commit,
  component codec, one-seed `GenerateKeyPair`, and canonical rejection rules
  but is not a full HPKE suite. Protected producer/backend never-reuse state and
  environment-private tombstones prevent cross-attempt/account tuple reuse.
  Digest identity grants no authority and proves no possession. Focused
  independent reviews returned `SHIP` with no pending or rejected findings. The
  immutable client-pinned capability registry contains exactly
  `account.alias.default.regenerate`, `device.provisioning.enroll`,
  `device_set_management`, `messaging_participation`, and
  `relationship_control`; manifests will use sorted unique canonical numeric
  ids with no backend reinterpretation, fallback, wildcards, or network-only
  resolution. V2 enrollment replaces legacy add-device authority, DeviceSet
  management subsumes disable/private inventory. Account-credential recovery,
  readable-history recovery/access, account deletion, remote wipe, debug,
  controller powers, and any new standalone recovery capability remain
  excluded. The already accepted `explicit_lost_signer_recovery` operation
  remains under `device_set_management`. This capability-registry prerequisite
  assigns no other recovery flow, authority rule, or capability name to these
  five capabilities; all previously accepted, open, or deferred recovery
  statuses remain unchanged, with no broader authority. Under
  `FreshDistinctAccount`, reservation commit
  permanently allocates the fresh AccountId and activation creates the new
  independent account under that already allocated id; reset is local-only.
  Reusable policy
  constants never relax fresh per-attempt grant/provisioning/proposal identity.
  The prerequisite alone assigned no values. The later accepted SRAC-1 gate
  assigns ids `0x0001..0x0005`, the exact 48-octet registry commitment, common
  object/purpose values `0x0001..0x0003`, all schema versions `0x0001`, and the
  exact account-free grant/profile leaves. The later accepted intent gate
  assigns object/purpose `0x0004`, schema `0x0001`, and the exact 208/214/230-
  octet core/body/frame construction. No service-suite or transport
  representation is assigned. The exact 120-octet reservation core, 142-octet
  digest input, family-local object/schema/digest/evidence tuple, result frame
  `0x0004`, fixed prefixes, and exact 3,703-octet result are accepted. Signer/
  allocation fencing is accepted, as is the dedicated non-universal result
  frame containing raw canonical core then one inline complete proof. Focused
  post-edit privacy/security, byte-arithmetic/canonical-parser, and cross-
  document consistency reviews of this exact allocation returned `SHIP`; all
  findings are handled and none is pending or rejected. The broader
  construction remains `REVISE` pending activation and other open gates. The
  complete lifecycle is accepted; focused post-edit timing/security, privacy/
  retention/GC, and adversarial restore/cross-document consistency reviews
  returned `SHIP`, with all findings handled and none pending or rejected.
  The exact capability snapshot and separate complete eligible-device,
  messaging-device, and relationship-control leaves are accepted with their
  family-local SRDS tuples, exact layouts, typed SHA-384 roots, derived role
  semantics, pure-leaf rule, and account-private/access-gated raw-leaf
  boundary. Leaf validation does not establish currentness/completeness; the
  Genesis/Link parent does, and root-only consumers cannot infer membership.
  Focused security/privacy, byte-arithmetic/canonical-parser, and cross-document
  consistency reviews returned `SHIP`; all findings are handled, and none is
  pending or rejected. Exact revision-0 Genesis and the prospective
  `InitialGrantGenesisConsentProof` boundary are now accepted. Focused
  security/non-circular-authority, byte-arithmetic/canonical-parser, and
  privacy/state/cross-document consistency reviews returned `SHIP`; all
  findings are handled and none is pending or rejected. Activation retry
  topology and the preliminary authorization/fresh-challenger boundary are
  accepted. The semantic challenge/response sizes, nesting, confidential
  plaintext-digest boundary, and raw-child closure are also accepted. Permanent
  allocation remains `REVISE`; the complete fresh HPKE framing/purpose matrix,
  immutable application suite, provider assurance, and vectors are next before
  the four readiness-input leaves;
- selective ciphertext/share custody omission as an ordinary-chat availability
  residual, with strict non-claims for guaranteed delivery and complete
  synchronization;
- permanently isolated signed control forks as a confidentiality, integrity,
  and availability residual for this independent-project scope, while requiring
  observable-conflict tripwires, fail-closed behavior, and useful local
  investigation tooling rather than mandatory witnessing/transparency;
- no global safety root, epoch manager, manager generation/proof, permanent root
  device, or peer-visible account authority;
- independently generated, domain-separated per-relationship-direction control
  contexts whose deliberate first reciprocal reply starts a mutually confirmed
  fresh `v2` establishment transcript authenticated to the directly shared
  invitation capability; the proof authenticates the invitation generator, not
  a human/legal identity, while optional manual verification may strengthen
  authenticity out of band; backend route creation, delivery, request custody,
  or account credentials are transport facts only, and compromise of one
  direction cannot derive or authorize the other;
- separate sender-control and receive-control authority within each direction:
  the sender-control key certifies rotatable sender-auth state, while the
  receive-control key certifies rotatable receive epochs, and neither party may
  replace the other's authority;
- a fresh direct-message relationship opens both directions together only
  after all initial role heads, peer pin acknowledgements, accepted readiness,
  both lane commits, and relationship-level finalization are complete; one-way
  half-open chat is not a first-slice product state, although later rotation/
  removal may progress independently per direction;
- offline entitled sibling devices do not require a live install
  acknowledgement before fresh relationship opening when valid E2EE
  relationship-state packages have been durably queued to their registered
  device-owned provisioning identities; until retrieval and atomic local installation
  they cannot use that relationship, while later key loss/install failure
  requires repair, re-enrollment, or disablement rather than fallback; the
  already-enabled eligible siblings retain initial entitlement; intact-binding
  reprovision or an accepted auth-only successor with fresh new-binding packages
  may preserve it, while HPKE-loss repair is future-only;
- multi-device relationship behavior is required for the first completed `v2`
  milestone, including E2EE sibling provisioning, offline package retrieval,
  no send before atomic installation, and live Windows/Android multi-device
  dogfood; a one-device stage is implementation scaffolding only;
- participant-local atomic pinning of both direction transcripts, narrow
  `PinAck`, post-pin heads, fenced aggregate readiness, and receiver-armed
  directional commits followed by relationship-level finalization before any
  ordinary usable chat;
- a relationship-local QR/fingerprint digest that can provide a stronger local
  authenticity badge and never an account-wide identity; it remains optional
  because the direct sharing flow already requires the authenticated invitation
  capability; and
- every relationship-control key replacement, fresh rebootstrap, or continuity
  loss clears the manually verified badge; carrying a distinct verified-
  continuity state across signed successors requires a future reviewed
  successor and compromise-recovery contract;
- one fixed authenticated protocol/version/suite/encoding tuple for the first
  slice, with fresh nonces, anti-reflection, combined transcript confirmation,
  persist-before-send exact retry, and disjoint namespaces;
- hybrid post-quantum confidentiality and authentication in the first completed
  `v2` slice, with `MLKEM768-X25519`/X-Wing HPKE and strict Ed25519 plus
  ML-DSA-65 dual authentication as the leading development-suite families;
  both authentication components are mandatory, keysets are independent per
  role and direction, and replaceability uses immutable suite ids plus reviewed
  successor transitions rather than downgrade-prone negotiation; the suite
  remains development-only until its draft revisions, provider assurance,
  vectors, cross-platform evidence, and size-dependent product changes close;
- suite-boundary modularity with no per-primitive runtime substitution; full
  48-byte SHA-384 for typed application-level object and transcript digests;
  strict canonical digest and signature frames with closed purpose registries,
  including accepted `ObjectDigestFrame` `frame_type = 0x0001` and exact
  152-octet `SignatureTbsFrame` `frame_type = 0x0002`; both pure Ed25519 and
  pure ML-DSA-65 signing the same exact TBS frame; exact 182-octet
  `HpkeInfoFrame` `frame_type = 0x0003`; exact 72-octet `HpkeAadFrame`
  `frame_type = 0x0004`; exact 3,377-octet fixed Ed25519-then-ML-DSA-65
  signature set; and a terminal 48-octet SHA-384 digest over the complete exact
  authenticated-object bytes preceding that digest, with `frame_type = 0x0005`
  remaining unassigned;
  HPKE's HKDF-SHA-256 and each signature algorithm's internal hashing remain
  distinct suite-defined operations;
- SRBE-1 as the schema-specific strict first-slice canonical binary encoding,
  owned by the native Rust suite implementation on clients; general-purpose
  JSON, deterministic Protobuf, permissive CBOR, and parse-and-reserialize
  normalization are not authenticated-byte formats or fallbacks;
  cryptographically significant `v2` identifiers are distinct typed
  namespaces encoded as exactly 32 raw octets with all-zero invalid and no
  length prefix or UUID formatting/version semantics; registries remain
  `u16`, SHA-384 digests remain 48 octets, and durable scalars/timestamps remain
  `u64`; exact remaining tags, layouts, limits, reservations, and vectors remain
  a separate gate;
- the historical selected authenticated `v1` origin-session anchor and private
  capability-range/weakening policy are explicitly superseded for the first
  slice and deferred only as future production-migration research;
- backend-private capable `user_device` grants and expected-head compare-and-set
  serialize relationship transitions without exposing account, route, device,
  grant, or reusable membership state to contacts;
- four separately tracked removal cutoffs: backend retrieval revocation,
  incoming receive-confidentiality rotation, outgoing sender-auth revocation,
  and relationship-control revocation; every relationship secret held by the
  removed device rotates, and full removal completes only after relevant peers
  adopt all replacement state;
- immediate revocation of all future backend retrieval on device removal,
  as an enforcing-backend API entitlement policy rather than a defense against
  backend collusion; acceptance only of non-backdateably proven pre-cutoff
  delayed chat with visible marking,
  rejection of post-cutoff old-epoch chat, and honest non-erasure of cached or
  in-flight material;
- separate sender-auth from every downstream privileged authority, with typed
  payloads providing no privilege elevation;
- one logical ciphertext with private per-device entitlement/cursor state;
- bounded TTL independent of acknowledgement and no early deletion on ack;
- a configurable seven-day first-slice retention maximum with no guarantee,
  no initial sender handling receipts, and no production remote epoch inspector;
- validation at the 20/200-device tiers with durable progress and no premature
  wall-clock rotation SLA;
- continuity restoration only from a surviving trusted device or deliberately
  user-controlled E2EE backup; without either, relationship secrets and readable
  history are permanently gone;
- credential recovery may restore internal account/alias access and future use
  only; an existing canonical DM may carry an inert, explicitly accepted fresh
  relationship rebootstrap that never merges or rolls back to old state;
  canonical-route delivery proves no old cryptographic continuity, so acceptance
  trusts fresh state and only optional manual/out-of-band verification can
  strengthen that trust;
- bounded static HPKE as a possible first implementation slice, while deciding
  the ratchet architecture now and keeping mature durable rollout gated on a
  ratchet contract or explicit acceptance of the residual tradeoff.
