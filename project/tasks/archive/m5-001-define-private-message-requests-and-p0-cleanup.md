# M5-001 — Define private message requests and P0 cleanup plan

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m5-001-define-private-message-requests-and-p0-cleanup
- **Depends on:** M4-009
- **Unblocks:** M5 implementation task set
- **Created:** 2026-05-08
- **Updated:** 2026-05-09

## Why This Task Exists
- M4 established the private-addressing foundation: client-facing flows no longer need raw endpoint IDs, first-contact initiation is non-enumerating/request-only, and established sends route by CRDH.
- The next product gap is that a pending first-contact request is still mostly plumbing, not a usable message-request experience.
- The current deferred-decision file has three P0 items that should not drift into the background:
  1. first-contact anti-enumeration and privacy gate;
  2. non-enumerating encrypted first-message requests;
  3. opaque delivery endpoint handles vs concrete protocol device IDs.
- M5 should address all three explicitly in one redev/design pass before implementation work starts, even if encrypted first-message bodies remain design-only or are split into later implementation.

## Goal
Define the M5 milestone contract for private message requests and P0 privacy cleanup.

M5 should answer:
- what pending inbound/outbound message requests look like in product state and UI;
- how reply/add-to-contacts/delete-chat/block transitions work without creating account-existence, request-policy, bootstrap-availability, or block-state oracles;
- how M5 designs and implements encrypted request-phase message bodies, including repeated pre-acceptance messages, without creating an account-existence/bootstrap oracle;
- what remaining raw endpoint/protocol device abstractions must be cleaned up so user-facing/client-facing flows keep using relationship routes, CRDHs, and account/contact/request state rather than stable device-ish endpoint IDs.

## Scope
- Review the P0 deferred decisions and either resolve, update, or explicitly re-defer each one.
- Define the M5 message-request lifecycle and state model.
- Define client/app UI behavior for ambiguous sender-side first-contact state and recipient-side pending inbound requests.
- Define backend reducer/API semantics for request listing, replying, private add/allow, deleting chats, and blocking.
- Preserve M4 privacy guarantees: untrusted senders must not learn whether the target account exists, has bootstrap material, accepts requests, blocked them, or later rejected them.
- Decide and then implement the M5 path for encrypted first-message requests inside M5:
  - first produce the safe construction/design;
  - then implement the chosen bounded M5 version as an M5 task;
  - if the full ideal version is too large, deliberately slice the M5 implementation down rather than pushing the entire feature to the next milestone.
- Audit remaining client/app-facing raw endpoint/device identifiers and create downstream cleanup tasks if needed.
- Create the ordered M5 task set after the project owner approves the redev direction.
- Add or draft M5 validation scenarios for the reusable validation suite.

## Out of Scope
- Full public user directory, phone/email contact discovery, or social graph import.
- Production spam/abuse scoring, rate limiting, moderation, or reporting.
- Full multi-device fanout implementation unless required to resolve the endpoint/device abstraction P0.
- Production push notifications.
- Polished visual design beyond minimal usable validation UI.
- Production-grade encrypted request-message hardening beyond the bounded M5 construction, if M5-006 identifies follow-up work after the M5 implementation slice.

## Current Redev Framing
Working milestone title:

**M5 — Private Message Requests & P0 Privacy Cleanup**

M5 should turn M4's privacy-preserving request-only first-contact seam into a product-visible flow:

```text
Unknown / non-established
  ↓ Alice initiates request
Alice: ambiguous local request-sent/conversation shell, server-accepted custody only
Bob: pending inbound if Bob exists and policy allows local visibility
  ↓ Bob replies / sends first message
Established relationship route + CRDH send path
  ↓ Bob deletes chat, blocks, or policy denies
Alice: remains indistinguishable pending/unavailable by default
```

The key principle is still one-checkmark ambiguity: Alice may know the server accepted custody of her request/action, but must not learn Bob's existence, policy, block state, bootstrap availability, or rejection timing unless the product deliberately creates an explicit reciprocal signal.

## Current Redev Decisions

### Sender-side state must stay ambiguous
Alice should not get explicit UI that implies Bob exists, saw the request, has a pending request, rejected it, blocked her, or has request policy enabled.

After Alice initiates first contact, the sender-facing state should be an ambiguous local conversation/request-created state, such as server-custody accepted / waiting-for-reply / one-checkmark style. It may be represented as a conversation shell, but semantically it means only: the server accepted custody of Alice's action.

Avoid wording such as "Bob has a pending request", "Bob received your request", "waiting for Bob to accept", sender-visible expiry, or sender-visible rejection/block state unless a later explicit reciprocal signal deliberately creates that knowledge.

### Bob-side actions
Bob's side is where explicit request UX belongs. The current M5 product model is:

- **Reply / send first message:** accept the request, establish the relationship/session route, and send the first established encrypted message. This is the deliberate reciprocal signal that lets Alice know the relationship is real.
- **Add to contacts / allow:** privately accept/authorize Alice without sending a message yet. For M5 this may be a minimal/mock contact action, but conceptually it means Bob recognizes/allows this route.
- **Delete chat:** recipient-local deletion/dismissal of the request conversation with no sender-visible signal. This replaces a separate "ignore" or "reject" product action for M5: if Bob wants to ignore a request, he can leave it alone or delete the chat.
- **Block:** private denial that sinks or ambiguously acknowledges future attempts without giving Alice a crisp block/existence signal. This is the action for preventing future messages from the same account.

Important privacy rule: **Add to contacts / allow does not notify Alice and does not by itself resolve Alice's pending ambiguity.** If Bob wants Alice to know faster, Bob can reply. Acceptance is private unless Bob creates a reciprocal signal by sending a message or some later explicitly designed outbound action.

Current limits/privacy direction: message/request limits should not apply only to the pre-acceptance request phase in a sender-visible way. If limit behavior differs between request-phase, privately allowed, and established conversations, Alice could infer which phase she is in. M5 should define phase-invariant sender-visible limit behavior: caps/rate limits/storage pressure may exist, but externally observable responses should not reveal whether Bob has accepted, privately allowed, deleted, blocked, or not yet seen the request.

Current rate-limit direction: prefer Alice-scoped/global send throttles over Bob-state-dependent hiding. If Alice exceeds her send budget, the sender-visible response may say she is rate limited and should try again later, as long as the same rule/shape applies regardless of whether Bob is nonexistent, request-phase, privately allowed, established, deleted-chat, blocked, unavailable, or request-disabled. Bob should receive all messages the server accepted for delivery/visibility under his own policy; no extra Bob-side hiding is needed just because Alice was pre-acceptance.

Limit values should be configurable/tunable rather than hard-coded product truths. M5 should define sensible validation defaults, but message size caps, burst/sustained rate limits, retention windows, and storage pressure thresholds should live behind config/constants that can be adjusted later based on real usage and abuse pressure without redesigning the protocol.

Current M5 validation defaults:
- plaintext body cap: 16 KB per message;
- burst send limit: 20 messages/minute per sender;
- sustained send limit: 100 messages/hour per sender;
- pending request retention: 7 days;
- no hard request-thread message count cap for M5;
- over-limit response: sender-scoped rate-limited / try-later shape, independent of recipient state.

Testing note: automated/validation tests should be able to override these defaults with much lower values so rate-limit and retention behavior can be exercised cheaply and deterministically without sending large volumes or waiting real retention windows.

Implementation follow-up: M5-002/M5-003 should define the exact user-visible recipient-side storage/spam behavior around accepted messages, retention, and configurable limits without changing the core M5 privacy decisions.

## P0 Decisions To Address

### 1. First-contact anti-enumeration and privacy gate
M4 implemented the narrow non-enumerating request-only seam. M5 must preserve it while adding real request UX.

Questions:
- What exact state does Alice see after sending a request?
- Does Alice ever see request expiration, rejection, or block? If yes, under what explicit reciprocal condition?
- What does Bob see when a request arrives?
- Can Bob accept by replying or by privately adding/allowing Alice? Current redev direction: reply is accept + reciprocal signal; add/allow is private acceptance with no Alice-visible notification.
- What happens if Bob deletes the request chat, blocks, or disables requests? Current product direction: no separate reject/ignore action; delete chat is local dismissal, block prevents future messages privately.
- How are previously issued sender-owned CRDHs treated after reply establishment, private add/allow, delete-chat dismissal, or block?

### 2. Non-enumerating encrypted first-message requests
The desired UX is Alice sending encrypted request-phase message(s) before Bob accepts, but M4 deliberately avoided unsafe fake bootstrap material.

Important M5 clarification: this must support more than a single magical `firstMessage` blob. While the request is still pre-accepted, Alice should be able to send multiple encrypted request-phase messages into the same pending request thread. Bob should see those messages as one pending request conversation when locally visible/policy-allowed. Bob replying to the thread accepts/establishes the relationship route; Alice sending additional pre-acceptance messages must not learn whether Bob exists, saw, decrypted, ignored, blocked, or disabled requests.

Questions:
- Is there a safe, bounded construction for encrypted first-message request bodies that does not reveal account existence or bootstrap availability?
- Candidate directions to evaluate:
  - recipient-published request-inbox key/capability that is not account-existence-specific from Alice's perspective;
  - sealed/request-inbox envelope where Bob can decrypt if real/policy-allowed, while sink paths remain indistinguishable;
  - capability/token flow that avoids direct bootstrap/prekey oracle behavior;
  - keeping a request-only fallback only as a safety fallback, not as the default plan for M5.
- Can native libsignal be involved directly, or would this need a separate request-envelope crypto layer?
- What does the backend store publicly/private for request bodies, sink requests, and retention?

### 3. Opaque delivery endpoint handles vs concrete protocol device IDs
M4 hid raw endpoint IDs from normal app-facing send/bootstrap flow through relationship routes and CRDHs. M5 should check what is still leaking or conceptually muddy.

Questions:
- Are any Flutter/shared-core DTOs, app UI states, logs, validation helpers, or public backend views still treating raw endpoint IDs as product-visible targeting material?
- Do we need a clearer split between account/contact, relationship route, protocol lineage, CRDH, and internal endpoint routing in docs/code names?
- Should M5 introduce cleanup tasks only, or does message-request UX require additional schema/API changes now?
- What future multi-device fanout assumptions must M5 preserve without exposing device inventory?

## Candidate M5 Downstream Task Set
This is a starting hypothesis for the redev. Adjust after discussion.

1. **M5-002 — Define message-request state/API contract**
   - Backend state model for recipient-side pending inbound requests and sender-side ambiguous request/conversation shells.
   - Non-enumerating reducer/API response shapes.
   - Reply/add-to-contacts/delete-chat/block transition semantics.

2. **M5-003 — Implement backend message-request reducers and privacy contracts**
   - Request list/query for recipients.
   - Reply establishes relationship route; add-to-contacts/allow privately authorizes.
   - Delete-chat/block/deny sink behavior for sender ambiguity.
   - Contract tests for enumeration resistance.

3. **M5-004 — Wire shared-core/app request state and minimal UI**
   - Ambiguous sender-side first-contact/conversation shell: server-custody accepted / waiting-for-reply semantics only, not explicit "Bob has a pending request" UI.
   - Pending inbound request list/banner for recipient.
   - Recipient actions: reply/send first message, add to contacts/allow, delete chat, block.
   - Preserve CRDH established send path.

4. **M5-005 — Endpoint/device abstraction audit and cleanup**
   - Remove or quarantine remaining client-facing raw endpoint assumptions.
   - Update docs/DTO naming where needed.
   - Add tests/search gates for raw endpoint exposure.

5. **M5-006 — Design non-enumerating encrypted first-message requests**
   - First re-explore intended Signal/libsignal options before choosing a custom request-envelope layer: X3DH/PQXDH initial-message behavior, repeated pre-reply prekey messages, sealed sender, unidentified delivery, and any official/near-official message-request patterns.
   - Pick the M5 construction for encrypted request-phase message bodies without fake bootstrap material or account-existence/bootstrap oracles.
   - Define request-inbox/capability/sealed-envelope semantics, sink behavior, retention, repeated pre-acceptance sends, phase-invariant sender-visible limits, and validation requirements.
   - Output a concrete implementation handoff for M5-007, not a punt to a later milestone.

6. **M5-007 — Implement encrypted request-phase message bodies**
   - Implement the bounded M5 construction from M5-006.
   - Alice can include an encrypted message in the initial request action.
   - Alice can send multiple encrypted pre-acceptance/request-phase messages into the same pending request thread before Bob replies/allows.
   - Bob can decrypt/display the request-phase message sequence when the request is locally visible and policy allows.
   - Bob replying to the pending request thread establishes the relationship/session route; messages after establishment use the normal CRDH established send path.
   - Nonexistent, unavailable, request-disabled, deleted-chat, allowed/private-accept, established, and blocked paths keep sender-visible limit behavior non-enumerating across repeated sends.

7. **M5-008 — End-to-end private message-request validation**
   - Full Android ↔ Windows hardware validation.
   - Include UX behavior: request arrival, reply establishment, private add/allow, delete-chat/block ambiguity, restart/catch-up, burst/focus checks.
   - Record result using the reusable validation suite.

## Validation Requirements Draft
M5 is not done until validation covers both privacy and product behavior:

- Fast automated gates:
  - backend privacy contract tests for request responses and delete-chat/block/sink behavior;
  - shared-core/app tests for pending inbound state and ambiguous sender-side first-contact state;
  - Flutter widget tests for request UI, reply/add-to-contacts/delete-chat/block behavior, and composer/list behavior;
  - raw endpoint exposure search/test in app-facing DTO/public views.
- Hardware/manual E2E gates:
  - fresh Alice→Bob request;
  - Alice sends encrypted request-phase messages without receiving Bob-specific bootstrap material in an oracle-shaped way;
  - Alice can send multiple encrypted pre-acceptance messages into the same pending request thread;
  - Bob sees inbound pending request with the decrypted request-phase message sequence when locally visible/policy-allowed;
  - Bob replies and route becomes established with a reciprocal signal;
  - Bob adds/allows Alice privately without notifying Alice or resolving Alice's ambiguity by itself;
  - established bidirectional sends still work;
  - delete-chat/block/nonexistent target remains non-enumerating to Alice;
  - restart/catch-up preserves request/conversation state;
  - chat UX gates from M4 remain included: burst autoscroll, rapid composer focus, and catch-up opens at newest.

## Completion Criteria
- The project owner and the development manager complete the M5 redev discussion collaboratively and approve a milestone contract together.
- Any architecture/review subagent output is treated as advisory input to that discussion, not as a substitute for the project owner and the development manager decision.
- All three current P0 deferred decisions are updated with an M5 decision: resolved, implemented plan, design-spike plan, or explicit re-deferral with rationale.
- Ordered downstream M5 implementation/validation tasks exist on the board.
- A draft M5 validation scenario matrix exists under `docs/validation/` or is explicitly scheduled as the first downstream task.
- The repo documents the M5 privacy/product claims for encrypted first-message requests honestly, including any bounded M5 limitations and follow-up hardening work, without pretending request-only first contact is the final M5 outcome.

## Handoff / Recovery Notes
- Start by reading:
  - `docs/deferred-decisions.md`
  - `docs/identifier-privacy-model.md`
  - `docs/validation/m4-private-addressing.md`
  - M4 tasks M4-005A, M4-006, M4-007, and M4-009
- Preserve the M4 rule: no fake bootstrap material. Real clients can reject invalid libsignal material and recreate an oracle.
- Prefer sink/dead-letter ambiguity for untrusted request/send paths, but do not sink cryptographic safety events such as identity-key changes.
- Be honest about what is product-ready versus validation-only.
