# M5 Message Request State/API Contract

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This document is the M5-002 contract for private message requests and the first-contact P0 privacy cleanup.

It turns the M5-001 redev decisions into implementation rules for backend reducers, shared-core models, app UI, and validation.

## Goals

M5 must support a usable private message-request flow where Alice can send encrypted request-phase messages before Bob has replied, while preserving the M4 privacy guarantee that an untrusted sender does not learn whether the target account exists, has usable bootstrap material, accepts requests, privately allowed Alice, deleted the request chat, or blocked Alice.

The contract has four hard goals:

1. sender-visible behavior is non-enumerating and phase-invariant;
2. Bob can locally review, reply, allow, delete, or block request traffic according to Bob's policy;
3. accepted request-phase messages are retrievable by Bob according to Bob's policy;
4. normal app-facing/public state does not expose raw endpoint IDs as routing handles.

## Terms

- **Alice:** the initiating sender.
- **Bob:** the addressed account/contact/locator owner.
- **Request thread:** Bob-local pending request conversation for Alice's pre-establishment messages.
- **Sender shell:** Alice-local ambiguous first-contact conversation shell. It records that Alice's client submitted messages to server custody; it is not proof of Bob existence or visibility.
- **Relationship route:** in historical `v1`, the established route used after
  Bob replies/sends the first reciprocal message. In candidate `v2`, route
  creation is transport-only while the request remains `establishing`; it does
  not itself authenticate keys or open ordinary messaging.
- **CRDH:** sender-owned client-routed delivery handle used by the established private route flow from M4.
- **Sink/dead-letter path:** server-private handling for nonexistent, unavailable, request-disabled, deleted, blocked, or otherwise non-deliverable recipient states that must remain sender-indistinguishable from accepted custody except for Alice-scoped/global limits.
- **Raw endpoint ID:** concrete protocol/device/routing identifier. It may exist at server-private/native protocol boundaries but must not be normalized as public/app-facing message-request state.
- **Authenticated invitation capability:** candidate `v2` directly shared,
  versioned contact payload/link/QR object that binds an opaque alias, exact
  request-seal target including key/algorithm/generation/expiry, invitation-auth public
  key/generation, expiry/reuse policy, and nonce. It authenticates the
  invitation generator, not human/legal identity.

## Product actions

Bob-side M5 actions are deliberately small:

- **Reply / send first message:** explicit reciprocal signal. Historical `v1`
  establishes the relationship route immediately. Candidate `v2` durably binds
  the exact invitation and queued human reply intent, starts the bootstrap
  exchange, and lets Alice learn Bob deliberately responded; the human reply is
  not released as ordinary chat until relationship finalization.
  Candidate `v2` verifies the invitation possession proof before any control
  pin and maps the reply intent one-to-one to reserved ordinary message/payload
  identities.
- **Add to contacts / allow:** private authorization. It may affect Bob's future local policy and delivery behavior, but it does not notify Alice and does not by itself resolve Alice's ambiguity.
- **Delete chat:** recipient-local dismissal of the request conversation. It does not notify Alice. Future sends may create/restore a Bob-local request thread if Bob policy allows, or may go to sink/dead-letter according to Bob policy; Alice must not be able to distinguish that choice.
- **Block:** private denial. It prevents future messages from Alice according to Bob policy while preserving sender-side ambiguity.

There is no separate M5 product action named `ignore` or `reject`. Ignoring is leaving the request alone; rejecting is modeled as local delete or block depending on Bob intent.

## State model

### Sender-visible state

Alice's app may show only sender-owned/submission-oriented states before Bob replies:

- `draft` — local unsent text.
- `sending` — local submission in progress.
- `submitted` — server accepted the client submission into custody or the phase-invariant sink path.
- `try_later` — Alice-scoped/global rate/size/abuse limit blocked or deferred the send.
- `failed_local` — local network/client failure before a server acknowledgement.
- `establishing` — candidate `v2` only, after Bob deliberately replies but
  before the complete two-direction relationship-finalization gate.
- `established` — historical `v1` after Bob's reciprocal reply; candidate `v2`
  only after local relationship finalization, or when an already-established
  relationship is known locally.

Alice's app must not expose states such as:

- `pending_for_bob`
- `bob_received`
- `bob_decrypted`
- `waiting_for_bob_to_accept`
- `bob_rejected`
- `bob_blocked_you`
- `bob_has_requests_disabled`
- `recipient_missing`
- `bootstrap_unavailable`

Recommended copy is ambiguous, for example:

- "Sent" / one-checkmark / "Stored for delivery";
- "Waiting for a reply" only if product review accepts that this does not imply Bob existence;
- "Try again later" for Alice-scoped/global throttling.

### Recipient-visible state

Bob's app may show local request state when Bob policy allows:

- `hidden_by_policy` — not shown locally, but the server may still keep or sink according to policy.
- `pending_request` — inbound request thread exists and is visible to Bob.
- `allowed_private` — Bob privately allowed Alice without replying.
- `establishing` — candidate `v2` reply intent exists but the relationship-level
  finalization gate has not completed.
- `established` — historical `v1` reply completed establishment, or candidate
  `v2` relationship finalization completed.
- `deleted_local` — Bob deleted the local request chat.
- `blocked_private` — Bob blocked Alice.
- `expired` — retained request ciphertext aged out by retention policy.

Recipient state is Bob-visible/local or server-private. It must not be echoed into Alice-visible response shape.

### Server/private state classes

Backend implementation may distinguish these internally:

- `valid_pending_visible` — Bob exists, policy allows visible pending request.
- `valid_pending_hidden` — Bob exists, policy stores or suppresses request locally.
- `valid_allowed_private` — Bob privately allowed Alice but has not replied.
- `valid_established` — relationship route exists.
- `valid_deleted_local` — Bob deleted/dismissed the request locally.
- `valid_blocked_private` — Bob blocked Alice.
- `recipient_request_disabled` — Bob/account policy disallows request visibility/delivery.
- `recipient_unavailable` — no usable request bootstrap/capability currently available.
- `recipient_nonexistent_or_unresolvable` — target locator/account cannot resolve to a deliverable recipient.
- `sink_dead_letter` — privacy-preserving storage/drop path for non-deliverable states.
- `v2_invitation_retired_or_revoked` — candidate `v2` capability is no longer
  eligible under compliant-recipient policy to produce a responder proof;
  matching request submission remains sink-shaped on an enforcing backend.
  Retained key material plus a malicious backend remains outside this lifecycle
  enforcement claim.

These classes are useful for reducers/tests, but the sender API must collapse them into phase-invariant acknowledgement behavior.

## State transition matrix

| Current private state | Alice sends request-phase message | Sender-visible result | Bob-visible/local result | Notes |
| --- | --- | --- | --- | --- |
| nonexistent/unresolvable | accept to sink/dead-letter unless Alice limit fires | `submitted` or `try_later` | none | no recipient existence oracle |
| unavailable/no request bootstrap | accept to sink/dead-letter unless Alice limit fires | `submitted` or `try_later` | none | no bootstrap availability oracle |
| request-disabled | accept to sink/dead-letter unless Alice limit fires | `submitted` or `try_later` | none or policy audit only | no request-policy oracle |
| pending visible | accept retained encrypted request message | `submitted` or `try_later` | append to same request thread | multiple pre-acceptance messages required |
| pending hidden by policy | accept retained/suppressed according to Bob policy | `submitted` or `try_later` | hidden/suppressed | accepted messages must remain retrievable if policy says accepted-for-Bob |
| privately allowed | accept according to allowed policy, without notifying Alice | `submitted` or `try_later` | may show in allowed/private thread | private allow is not reciprocal signal |
| established | send on established relationship/CRDH route | established send acknowledgement or `try_later` | normal conversation | response shape must not reveal establishment if Alice does not already know it |
| deleted local | accept to recreated pending/sink according to Bob policy | `submitted` or `try_later` | none, recreated pending, or hidden | delete chat is Bob-local |
| blocked private | accept to sink/dead-letter unless Alice limit fires | `submitted` or `try_later` | none | no block oracle |
| `v2` invitation retired/revoked | enforcing backend accepts matching envelope to sink/dead-letter unless Alice limit fires | `submitted` or `try_later` | compliant recipient shows none | no lifecycle oracle; compliant recipient issues no proof; retained keys plus a malicious backend are not cryptographically revoked |

## Sender response contract

For first-contact/request-phase sends, the reducer/API should return one of a small set of sender-safe outcomes:

```ts
type RequestSendOutcome =
  | {
      status: 'submitted';
      clientMessageId: string;
      conversationRef: string;
      serverReceiptId: string;
      acceptedAtMs: number;
    }
  | {
      status: 'try_later';
      clientMessageId: string;
      conversationRef: string;
      reason: 'rate_limited' | 'message_too_large' | 'temporary_backpressure';
      retryAfterMs?: number;
    }
  | {
      status: 'local_or_transport_failed';
      clientMessageId: string;
      conversationRef: string;
      retryable: boolean;
    };
```

Rules:

- `submitted` does not mean Bob exists, saw, decrypted, accepted, or can reply.
- `conversationRef` is Alice-scoped and sender-owned. It must not be a raw endpoint ID or Bob-private request-thread ID.
- `serverReceiptId` is an opaque submission receipt. It must not encode recipient state or endpoint identity.
- `try_later` is allowed only for Alice-scoped/global limits, message-size limits, or service-wide backpressure. It must not depend on Bob existence, block state, request policy, or bootstrap availability.
- `local_or_transport_failed` is for failures before a trusted backend acknowledgement. It must not be used to report recipient-specific facts.
- For a directly shared candidate `v2` capability, the client performs local
  exact seal-target digest verification before send. Mismatch is a local
  integrity/denial result and MUST NOT be translated into recipient missing,
  blocked, retired, or unavailable. Matching active/retired/blocked/missing/
  disabled/unavailable attempts retain the same submitted-or-try-later shape
  through visible custody or sink custody.

### Sender timing and retry notes

Implementation should avoid intentionally different response delays by recipient class. Exact constant-time behavior is not required for M5, but obvious class-specific timing branches should be avoided and privacy tests should compare response shapes first. If a future test finds timing distinguishers, add jitter/backpressure controls as follow-up hardening.

Retries should preserve `clientMessageId` idempotency where practical. Retrying must not reveal whether the prior attempt went to a visible request thread or sink.

## Recipient API contract

Bob-facing request APIs may reveal request state to Bob after authentication/authorization. They must not be exposed as public state.

Recommended reducer/API shapes:

```ts
type InboundRequestThread = {
  requestThreadId: string;
  requesterAccountRef: string;
  conversationRef: string;
  createdAtMs: number;
  updatedAtMs: number;
  expiresAtMs: number;
  messageCount: number;
  latestPreviewLocalOnly?: string;
  state: 'pending_request' | 'allowed_private' | 'establishing' | 'established' | 'deleted_local' | 'blocked_private' | 'expired';
};

type RequestThreadMessage = {
  requestThreadId: string;
  messageId: string;
  senderAccountRef: string;
  ciphertextEnvelopeRef: string;
  sentAtMs: number;
  orderKey: string;
};
```

Rules:

- `latestPreviewLocalOnly` must be derived on Bob's device after decrypt, or omitted from backend public state.
- `requestThreadId` is Bob-local/server-private. Alice must never receive it.
- `requesterAccountRef` must be a product-level account/contact reference, not a raw endpoint ID.
- Message ordering must support multiple encrypted request-phase messages in one thread.
- Recipient reads/listing require Bob authorization.

## Reducer/API inventory

M5-003 should implement names consistent with existing backend conventions, but the semantic inventory should be:

### Sender-side submission

`submitMessageRequest` / `sendRequestPhaseMessage`

Historical `v1` input:

```ts
{
  clientMessageId: string;
  targetRef: AccountLocator | ContactRef | ConversationRef;
  senderConversationRef: string;
  encryptedRequestEnvelope: EncryptedRequestEnvelope;
  plaintextSizeBytes: number;
  createdAtMs: number;
}
```

Candidate `v2` input is exactly `V2DirectInvitationSubmit`; it does not add
`targetRef`, target/capability bytes, plaintext size/time, reply bindings, or a
backend relationship-route reference outside the encrypted canonical envelope.

Output: `RequestSendOutcome`.

Requirements:

- resolves target privately;
- applies Alice-scoped/global limits before or as part of acceptance;
- stores visible request message, stores hidden request message, routes to established flow, or writes sink/dead-letter internally;
- returns the same sender-safe outcome shape for all recipient classes unless Alice-scoped/global limits fire.
- for candidate `v2`, the client has already verified the
  resolved seal target against the capability's exact pinned target digest;
  the backend atomically applies
  exact-envelope idempotency and private custody/sink handling without exposing
  whether a later valid invitation proof is possible.

### Recipient-side listing

`listInboundMessageRequests`

Input:

```ts
{ accountRef: string; page?: PageCursor }
```

Output:

```ts
{ threads: InboundRequestThread[]; nextPage?: PageCursor }
```

Requirements:

- authenticated as Bob;
- excludes deleted/blocked/hidden threads according to Bob policy;
- does not include raw endpoint IDs;
- supports restart/catch-up.

### Recipient-side thread messages

`listInboundRequestThreadMessages`

Input:

```ts
{ requestThreadId: string; page?: PageCursor }
```

Output:

```ts
{ messages: RequestThreadMessage[]; nextPage?: PageCursor }
```

Requirements:

- authenticated as Bob and authorized for the thread;
- preserves stable ordering for repeated pre-acceptance messages;
- returns ciphertext envelope references/data needed by Bob's local decrypt path, not plaintext.

### Reply / begin or complete establishment

Candidate `v2` uses the canonical capability and attempt structures from the
epoch contract. API DTOs carry complete opaque canonical envelopes/digests, not
server-reconstructed transcript fields:

```ts
type V2DirectInvitationSubmit = {
  opaqueRequestAttemptRef: string;
  idempotencyKey: string;
  senderConversationRef: string;
  sealedInvitationEnvelopeCanonicalBytes: string;
  sealedInvitationEnvelopeDigest: string;
};

type EncryptedV2BootstrapReply = {
  opaqueBootstrapAttemptRef: string;
  idempotencyKey: string;
  recipientConversationRef: string;
  encryptedReplyEnvelopeCanonicalBytes: string;
  encryptedReplyEnvelopeDigest: string;
};
```

The canonical encrypted envelope bytes, not outer DTO fields, contain the
capability bytes/digest, invitation replay id, request/reply bindings, reply
payload digest, responder prelude/contribution, invitation-possession proof,
and reply-intent/logical-message/logical-payload reservations. Reservation and
attempt identifiers are independently random (or server-salted opaque values)
and reveal no relationship, target, route, account, device, grant, protocol
lineage, or digest-derived identity. The outer `v2` surface is closed to opaque
attempt/idempotency references, sender- or recipient-local conversation refs,
and complete encrypted canonical envelope bytes/digest.

Clients persist complete canonical invitation/reply envelopes before submit.
Retries reuse exact bytes. A reused operation/replay/intent id with different
bytes is a conflict. The backend validates outer authorization, idempotency,
size, and custody shape, but cannot manufacture the invitation proof or
reconstruct plaintext transcript material.

`replyToMessageRequest` / `sendFirstReply`

Historical `v1` input:

```ts
{
  requestThreadId: string;
  clientMessageId: string;
  encryptedEstablishedEnvelope: EncryptedEstablishedEnvelope;
  relationshipRouteProofOrRef: string;
}
```

Candidate `v2` input is exactly `EncryptedV2BootstrapReply`; the recipient-
local request-thread/conversation association is resolved locally or through
its opaque attempt reference and is not a raw route identifier.

Output:

```ts
type FirstReplyOutcome =
  | {
      status: 'established'; // historical v1 only
      relationshipRouteId: string;
      serverReceiptId: string;
    }
  | {
      status: 'establishing'; // candidate v2
      conversationRef: string;
      opaqueBootstrapAttemptRef: string;
      serverReceiptId: string;
    };
```

Requirements:

- authenticated as Bob;
- historical `v1` creates/activates the relationship route and sends Bob's
  reciprocal established message;
- candidate `v2` creates only transport/custody for an establishing route,
  durably binds the exact sealed invitation plus one queued human reply intent,
  and returns the responder prelude/contribution over the invitation's one-time
  bootstrap reply channel;
- candidate `v2` enforces one reply intent to one reserved ordinary logical
  message/payload identity and exact payload digest; the ordinary envelope is
  created/persisted once after local opening and never submitted beforehand;
- the responder persists the exact encrypted reply and replay record before
  submit; exact duplicate returns the same receipt, while changed bytes under
  the same identity conflict;
- candidate `v2` must not release the queued human reply as ordinary chat or
  return `established` until both directions and relationship finalization are
  complete;
- this is the first action that may deliberately resolve Alice's ambiguity.
- raw `relationshipRouteId` is a historical `v1` response field only and MUST
  NOT appear in a candidate `v2` input, output, envelope outer header, public
  row, log, or telemetry record.

### Private allow

`allowRequester` / `addRequesterToContacts`

Input:

```ts
{ requestThreadId: string; contactLabelLocalOnly?: string }
```

Output:

```ts
{ status: 'allowed_private'; requestThreadId: string }
```

Requirements:

- authenticated as Bob;
- does not send Alice a notification;
- does not create a sender-visible established state;
- may affect later routing only in ways that preserve sender-visible phase invariance.

### Delete chat

`deleteMessageRequestChat`

Input:

```ts
{ requestThreadId: string }
```

Output:

```ts
{ status: 'deleted_local' }
```

Requirements:

- authenticated as Bob;
- removes/hides local request thread for Bob;
- does not notify Alice;
- future Alice sends remain sender-ambiguous.

### Block requester

`blockRequester`

Input:

```ts
{ requestThreadId?: string; requesterAccountRef?: string }
```

Output:

```ts
{ status: 'blocked_private' }
```

Requirements:

- authenticated as Bob;
- prevents future message visibility/delivery according to Bob policy;
- does not notify Alice;
- future Alice sends remain sender-ambiguous.

## Limit contract

M5 default limits:

- plaintext body cap: 16 KiB per message;
- burst send limit: 20 messages/minute per sender;
- sustained send limit: 100 messages/hour per sender;
- pending request retention: 7 days;
- no hard request-thread message count cap.

Implementation rules:

- limits must be config/constants, not scattered hard-coded product truths;
- automated tests may override limits with lower values;
- size/rate/backpressure limits are Alice-scoped/global and must be evaluated without recipient-state-specific response shapes;
- if the backend returns `try_later`, the same Alice behavior must produce that outcome across valid, nonexistent, unavailable, request-disabled, privately allowed, established, deleted, and blocked targets;
- messages accepted before a limit fires should be retrievable/visible to Bob according to Bob's policy rather than silently hidden solely because Alice is pre-acceptance.

Suggested test override surface:

```ts
type MessageRequestLimitConfig = {
  maxPlaintextBytes: number;
  burstWindowMs: number;
  burstMaxMessages: number;
  sustainedWindowMs: number;
  sustainedMaxMessages: number;
  pendingRetentionMs: number;
};
```

Tests should set very small values, for example 2 messages/second or 3 messages/minute, to make deterministic assertions without slow waits.

## Public/private data boundaries

Public/client-readable and app-facing request state may include:

- account/contact/request/conversation references;
- sender-owned `conversationRef`;
- historical `v1` relationship route IDs only after establishment; candidate
  `v2` exposes only a sender/recipient-local conversation reference;
- CRDH references where already required by M4 established-route semantics, preferably in submit inputs and private route metadata rather than redundant public ciphertext metadata;
- opaque server receipt IDs;
- ciphertext envelope references/data needed by authorized recipient clients.

It must not include:

- raw endpoint IDs as sender/recipient routing handles;
- private protocol lineage IDs;
- block/delete/request-disabled flags visible to Alice;
- request-thread IDs visible to Alice;
- bootstrap/prekey availability differences visible to Alice;
- plaintext request-message previews in backend public state.

Raw endpoint IDs may remain in:

- server-private routing/protocol tables;
- local native/libsignal bridge calls;
- protocol publication internals;
- test fixtures that explicitly prove they are not public/app-facing.

## Test matrix for M5-003/M5-004

M5-003 backend tests should compare sender response shapes across at least:

- valid pending visible;
- valid pending hidden by policy;
- privately allowed;
- established;
- deleted local;
- blocked private;
- request-disabled;
- unavailable/no bootstrap;
- nonexistent/unresolvable.
- candidate `v2` active, retired, regenerated, blocked, disabled, missing, and
  unavailable authenticated-capability attempts.

For each state, tests should assert:

- same sender outcome class for normal accepted sends;
- no recipient-state-specific fields;
- no raw endpoint IDs;
- rate-limit response shape depends only on Alice's limit state;
- repeated pre-acceptance sends append to one recipient thread when visible;
- accepted visible messages are retrievable by Bob according to policy.
- exact target mismatch is rejected locally before send without a
  recipient-state label; matching sink attempts remain submission-shape
  invariant under the enforcing-backend/compliant-recipient model; only the
  exact invitation private key can produce a cryptographically valid possession
  proof, so retirement does not revoke retained keys against a malicious
  backend.

M5-004 UI/shared-core tests should assert:

- Alice copy/state remains ambiguous before reciprocal reply;
- Bob action set is reply/send first message, add/allow, delete chat, block;
- add/allow does not create Alice-visible established state;
- delete/block do not create Alice-visible rejection/block state;
- sender-visible rate-limit UI is the same across recipient classes.

## Open items intentionally left to later M5 tasks

M5-002 fixes the state/API/privacy contract, but does not choose or implement the cryptographic request-envelope construction. M5-006 owns the libsignal/Signal re-check and final encrypted request-message design; M5-007 implements that construction.

M5-005 owns the concrete endpoint/device abstraction audit and any code cleanup needed beyond this contract.
