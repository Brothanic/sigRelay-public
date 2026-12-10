# M4-001 — Define private addressing and contact bootstrap foundation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m4-001-define-private-addressing-contact-bootstrap-foundation
- **Depends on:** M3-007
- **Unblocks:** M4 implementation task set
- **Created:** 2026-05-05
- **Updated:** 2026-05-06

## Why This Task Exists
- M3 closed the durable private messaging foundation, but it intentionally left the account/device privacy seam incomplete.
- The highest-priority deferred issue is that stable raw `endpointId` values are still client-visible device-ish metadata handles.
- Before adding broader product convenience, offline polish, or future multi-device fanout, M4 needs a privacy-first addressing and contact bootstrap contract.
- This task is a redev/design task. It must answer the architecture questions with the project owner before implementation work starts.

## Scope
- Define the M4 milestone contract for private addressing and contact bootstrap.
- Decide what clients may address directly versus what only the server may route internally.
- Decide how first-contact/bootstrap lookup should behave without leaking account existence, block/request state, or endpoint inventory.
- Define the near-term seam for moving away from client-visible raw endpoint IDs while preserving protocol/device continuity internally.
- Create the initial ordered M4 implementation task set after the redev direction is approved.

## Out of Scope
- Full multi-device fanout implementation.
- Full production spam/abuse system.
- Phone/email contact discovery cryptographic construction.
- Production-grade user directory/search.
- Complete offline mode, queued sends, or backup/recovery work.
- Polished contact-management UX beyond what is needed to define the architecture.

## Current Plan
1. Review existing privacy/addressing docs and P0/P1 deferred decisions.
2. Run a project owner and the development manager redev cycle on the key M4 questions.
3. Select a recommended architecture and explicitly record rejected alternatives.
4. Update architecture/deferred-decision docs with the approved M4 contract.
5. Create the first concrete downstream M4 tasks.

## Current Redev Framing
Working milestone title:

**M4 — Private Addressing & Contact Bootstrap Foundation**

M4 should make the system stop depending on client-visible raw endpoint handles as the normal addressing model. The likely direction is:
- users/clients address contacts, accounts, conversations, or sender-scoped contact routes;
- server/backend routing may still know raw endpoint IDs internally;
- protocol code still uses stable device-scoped protocol state where Signal-style cryptography requires it;
- first-contact/bootstrap resolution should avoid distinguishable errors for nonexistent, blocked, non-accepting, or temporarily unavailable recipients.

## Key Questions To Answer With Project owner
1. **Client-facing target:** should the app send to an account/contact/conversation route, never a raw endpoint?
2. **Server-visible endpoint:** may the server continue storing raw endpoint IDs as private routing state for M4?
3. **Virtual endpoint handles:** do we need sender-scoped virtual endpoint handles now, or can M4 first hide raw endpoints behind account/contact bootstrap procedures?
4. **First contact:** should first contact create a message request envelope, a pending conversation, or only a bootstrap request?
5. **Anti-enumeration:** what should an untrusted sender observe when the recipient does not exist, blocked them, disabled requests, or lacks bootstrap material?
6. **Conversation emergence:** when does a conversation become real locally and on the backend—before first message, after first encrypted request, or after acceptance?
7. **Future multi-device seam:** what M4 abstraction must exist so M5/M6 can add device fanout without exposing device inventory?
8. **Validation scope:** what real Android/Windows scenario proves M4 without overclaiming Signal parity?

## Initial Options
### Option A — Account/contact-level bootstrap procedures first
Clients request/send against account/contact/conversation identifiers. Backend procedures resolve current endpoint/bootstrap internally and return only what the sender must know to encrypt. Raw endpoint IDs stop being normal client-facing product state, but may still appear in narrow protocol metadata until later cleanup.

- **Pros:** smallest step from M3; directly attacks the P0 endpoint exposure; keeps future multi-device open.
- **Cons:** does not fully solve sender-side endpoint correlation or message-request privacy by itself.

### Option B — Sender-scoped virtual endpoint handles
Backend maps raw endpoints to sender-specific handles so Alice never sees Bob's stable raw endpoint ID; Alice sees only a handle meaningful in her relationship/context.

- **Pros:** stronger metadata minimization; better future fit for private multi-device fanout.
- **Cons:** more schema/protocol complexity now; needs careful rotation/lifetime rules.

### Option C — Full first-contact/message-request privacy gate
M4 primarily defines and implements message-request semantics where existence, block state, and bootstrap availability are deliberately indistinguishable.

- **Pros:** strongest privacy/product shape.
- **Cons:** likely too broad for a first post-M3 milestone unless split carefully; could delay the endpoint-seam fix.

## Current Direction From Redev
The project owner and the development manager agree the M4 problem is not whether protocol/device identity exists. Signal-style cryptography requires stable protocol/device/session identity. The problem is preventing raw backend endpoint IDs from becoming normal client-facing product addressing material.

Current preferred direction: **Option B — sender/contact/conversation-scoped virtual endpoint handles**, likely named `ContactRouteDeviceHandle` for design discussion.

Working semantics:
- A `ContactRouteDeviceHandle` is an arbitrary, random, scoped protocol-address/routing handle for one remote protocol state lineage as seen through a specific contact/conversation relationship.
- It should be generated as a high-entropy opaque token, not visibly derived from account IDs, endpoint IDs, device IDs, or relationship metadata.
- It is stable enough for Alice's local protocol store to maintain a libsignal session with Bob's current protocol lineage.
- It is not Bob's raw backend `endpointId`, not a public device identifier, and not a product-visible device inventory entry.
- The backend can map the scoped handle to internal routing/protocol continuity state.
- Current preferred internal split: `endpointId` is server delivery/routing state, while `protocolLineageId` is the stable cryptographic continuity/session lineage. M4 may still keep one endpoint per lineage, but should avoid naming or modeling them as the same concept.
- If leaked or inspected, the handle should reveal no meaningful structure beyond "this is some random route token".
- Different senders should receive different handles for the same recipient endpoint/protocol lineage.
- The handle should be stable until a defined security/continuity event, such as endpoint replacement, identity-key change, route revocation, contact reset, or future device-removal semantics.
- M4 still needs to define exact lifetime/rotation rules before implementation.

Recommended M4 claim under this direction:
- client-facing messaging targets move to account/contact/conversation routes rather than raw endpoint IDs;
- protocol bootstrap returns scoped protocol-address handles, not raw backend endpoint IDs;
- backend keeps raw endpoint IDs private routing state;
- bootstrap/send APIs are shaped so future multi-device fanout can return multiple scoped handles without exposing device inventory as public identity;
- anti-enumeration behavior is specified now, but only the first narrow validation slice is implemented.

## Last Confirmed Checkpoint
- M3 completed in `a04c547 docs: close M3 durable messaging validation`.
- M3 validation proved durable local readable history, bounded retained ciphertext replay, durable protocol state, backend ciphertext/coordination-only visibility, and minimal server-unreachable fallback.
- M3 explicitly did not claim full offline mode, queued sends, multi-device fanout, backup/recovery, or permanent server archive semantics.

## Mechanically Known Successful Actions
- `flutter test test/widget_test.dart` passed during M3 closeout.
- `flutter analyze` passed during M3 closeout.

## Confirmed Completed Work
- Existing docs already define the identifier privacy direction and distinguish account-bound identifiers from reachability-bound identifiers.
- Existing deferred decisions identify raw client-visible endpoint IDs as a P0 privacy debt.
- The project owner and the development manager completed the M4 redev pass and confirmed the downstream task sequence M4-002 through M4-008.

## Uncertain / Pending Work
- The project owner has not yet approved the exact M4 architecture option.
- The downstream implementation task set now exists as M4-002 through M4-008.
- Detailed implementation naming/schema may still be refined during downstream tasks, but the M4 redev decisions are confirmed for this pass.

## Relationship / First-Contact Direction
The project owner and the development manager agree that handle behavior must depend on relationship state. First contact should create a **pending request route**, not an immediately established conversation.

Working relationship states:
1. **Unknown** — no accepted relationship; bootstrap/request failures collapse toward indistinguishable unavailable behavior.
2. **Pending outbound** — Alice has sent a request/first message; Alice may see a local pending thread, but she should not learn whether Bob exists, saw it, rejected it, blocked her, or is temporarily unavailable.
3. **Pending inbound** — Bob's request/message is visible to Alice if local policy allows; Alice may accept, ignore, or block.
4. **Established** — both sides have an accepted relationship/conversation; route continuity should be maintained and endpoint replacement can rebootstrap if trust allows.
5. **Revoked / blocked** — route is invalid remotely; the blocked/revoked sender sees indistinguishable unavailable behavior by default.
6. **Local reset/deleted** — local state is forgotten/hidden; this is not automatically the same as remote revocation.

Working first-contact lifecycle:

```text
Unknown
  ↓ sender sends request/message
Pending outbound  ←→  Pending inbound
  ↓ recipient accepts/replies
Established
  ↓ block/revoke
Unavailable indistinguishably to remote
```

Local UX may show Alice a pending thread because she wrote something, but backend/product semantics should treat it as pending until Bob accepts/replies. This avoids making first contact a clean account-existence, block-state, or request-policy oracle.

## Direct Message Relationship Route Direction
The project owner and the development manager agree that for direct messaging there should be **the** DM relationship/session between two accounts, with CRDH scoped to that relationship route rather than to arbitrary UI chat threads.

Working model:
- For direct messages, Alice↔Bob has one canonical DM relationship route.
- That DM route owns Alice's scoped CRDH view(s) of Bob's protocol lineage(s), and Bob's scoped CRDH view(s) of Alice's lineage(s).
- Creating additional chats with the same person later should be modeled more like group/special conversation semantics, with separate session/route rules, rather than multiplying the canonical DM session.
- This avoids accidentally creating multiple libsignal sessions for the same direct Alice↔Bob device/lineage pair just because multiple UI conversations exist.

M4 single-device direct-message reality:

```text
Alice→Bob DM relationship route
  → one CRDH for Bob's current protocol lineage
```

Future multi-device direct-message direction:

```text
Alice→Bob DM relationship route
  → CRDH for Bob phone lineage
  → CRDH for Bob laptop lineage
  → CRDH for Bob tablet lineage
```

The product can still show conversations/threads, but the cryptographic direct-message relationship route should remain canonical unless a later feature deliberately defines a separate route class.

## ContactRouteDeviceHandle Rotation / Invalidation Draft
Default privacy behavior: when an old scoped handle should no longer be usable, an untrusted sender should usually see indistinguishable `unavailable` behavior rather than a precise reason. This supports cases like blocking, request-policy changes, endpoint revocation, and account disappearance without creating a clean oracle.

Working table:

| Event | Preferred default | Why / notes |
|---|---|---|
| Recipient blocks sender | Old handle becomes unavailable indistinguishably | Sender should not learn they were blocked unless recipient/product explicitly reveals it. |
| Recipient disables first-contact/message requests | Unavailable indistinguishably for untrusted/non-established senders | Avoid policy-state enumeration. Existing trusted conversations may need separate rules. |
| Contact/conversation route revoked by recipient | Old handle unavailable indistinguishably | Treat as privacy revocation, not a debuggable routing error. |
| Sender deletes/resets local contact | Local reset; old local handle forgotten | Sender-side action can be locally visible to sender; no need to query/reveal remote state. |
| Conversation deleted locally only | Local history/thread hidden or removed; route handling depends on contact state | Needs product decision later. Local deletion should not necessarily revoke remote reachability. |
| Recipient endpoint/private-state replacement with same identity key | Quiet rebootstrap/reestablish for established contacts when recipient policy still allows the relationship | Device/private protocol state churn should not silently look like a block if the recipient still accepts the sender. New scoped handle/bootstrap may be issued without exposing raw endpoint details. |
| Recipient identity key changes | Security event; require visible trust/safety checkpoint before continuing | This is not just route churn. Cryptographic safety beats indistinguishability here, while still avoiding unnecessary endpoint details. |
| Recipient removes one device in future multi-device model | That device handle unavailable; conversation may continue through remaining handles | Future fanout should hide inventory while still allowing per-device session retirement internally. |
| Recipient account deleted/disappears | Unavailable indistinguishably to untrusted senders | Avoid account-existence oracle. Established contacts may eventually get product copy like "not reachable" without precise server reason. |
| Bootstrap material temporarily exhausted/unavailable | Unavailable indistinguishably, with retry/backoff semantics | Avoid exposing prekey availability as an oracle; established sessions may still send session messages if valid. |

Confirmed decisions:
1. For an established relationship, if Bob replaces endpoint/private protocol state but keeps the same identity key and still allows Alice, Alice may quietly receive a new `ContactRouteDeviceHandle`/bootstrap and reestablish.
2. If Bob's identity key changes, Alice must see a trust/safety checkpoint before continuing; this is security-significant and not merely route churn.
3. Block/revoke/delete/request-policy denial remains one-checkmark ambiguity rather than a crisp route failure.
4. M4 should introduce `protocolLineageId` as a real backend/internal schema concept, not leave it merely conceptual. The point of this milestone is to make the security/addressing foundation sturdy enough to build product features on top of it; keeping lineage implicit would preserve the endpoint/protocol conflation M4 is meant to fix.
5. `ContactRouteDeviceHandle` is scoped to `(senderAccountId, recipientAccountId, relationshipRouteId, recipientProtocolLineageId)`. For canonical DMs, `relationshipRouteId` is the single Alice↔Bob DM relationship route. Future groups/special threads should get their own route semantics rather than sharing or multiplying the canonical DM handle accidentally.
6. First-contact/pending handles may survive through the first reciprocal message. Because the default accept action is replying, the reply intentionally reveals acceptance. Bob's first reply can be the establishing message; the backend transitions the relationship to established atomically with accepting that reply, and future bootstrap/send uses established CRDHs.
7. CRDH route state should use a hybrid/stored-random-token model: the client-facing CRDH is a high-entropy opaque random lookup token that reveals and derives nothing visible, while authoritative relationship/route/lineage/routing state lives in private backend tables. This aligns with the security/privacy model better than self-describing or mostly derivable tokens, and keeps revocation, rotation, pending→established transitions, and future multi-device behavior straightforward.
8. Send submission should route with **CRDH only**, not both `relationshipRouteId` and CRDH. `relationshipRouteId` is product/UI/context state; CRDH is the destination handle for send routing and crypto addressing. The backend resolves the CRDH to relationship route, recipient account, recipient protocol lineage, current endpoint/routing target, and route state, while checking it is valid for the authenticated sender. This avoids client-submitted mismatches like "Alice↔Bob route plus Alice→Charlie CRDH".
9. Stored envelope shape should be backend-assembled from the client crypto envelope plus private route/custody metadata. Client submit includes recipient CRDH, ciphertext, protocol message kind, and optional one-time-prekey reference. Backend private storage records relationship route, sender/recipient accounts, sender/recipient protocol lineages, internal routing endpoint(s) if needed, custody state, and optionally the CRDH used. Client-readable/public views must not expose raw endpoint IDs.

Open questions:
- None for this pass; next step is to turn the confirmed M4 direction into implementation task slices.


## Send Acknowledgement / Route Privacy Direction
The project owner and the development manager agree the default send/privacy model should follow a WhatsApp-like **one-checkmark** primitive: a sender may know their client submitted a message to the server, but should not learn recipient delivery, route revocation, block state, bootstrap availability, or account existence by default.

Working rule:
- Send acknowledgement means **server custody/acceptance**, not recipient delivery.
- The backend must not push remote revocation/block/session-ended events to the other side.
- If Alice blocks, revokes, deletes, rotates, disables requests, or otherwise stops accepting Bob's route, Bob's local shared core may still have cryptographic session material and an old route handle.
- When Bob sends, the privacy-preserving default is not a crisp failure like `blocked`, `route_revoked`, `recipient_missing`, or `bootstrap_denied`; it is an ambiguous server-accepted/pending state.
- The UX equivalent is **one checkmark forever** unless the recipient's policy explicitly allows stronger receipts or reconnection.
- Route failure should usually appear as lack of positive delivery/reconnect confirmation, not as immediate knowledge that the remote route no longer works. This avoids the live-texting leak where an immediate failure right after Alice revokes would reveal too much timing/social information.

Suggested state split:

```text
Send acknowledgement: server_accepted | local/server_error
Recipient delivery: unknown by default; delivered only if recipient policy permits receipts
Rebootstrap: allowed only if recipient/contact policy permits reconnect
Hard failures: limited to sender-local or server-local facts such as malformed ciphertext, auth failure, rate limiting, client offline, or invalid local state
```

This means shared core owns cryptographic validity, the transport/contact layer owns route availability, and product UI owns deliberately vague copy. Shared core should not be told "remote ended session" unless a protocol/security fact requires it, such as an identity-key change that must surface as a trust/safety checkpoint.

## Exact Next Step
- Begin M4-002: add relationship route, protocol lineage, and CRDH schema.

## Blockers / Questions
- M4 redev direction is now sufficiently agreed for implementation task slicing; detailed schema/API naming may still be refined during task definition.

## Relevant Files
- `docs/architecture.md`
- `docs/deferred-decisions.md`
- `docs/identifier-privacy-model.md`
- `packages/shared_core/lib/src/protocol/models.dart`
- `packages/shared_core/lib/src/protocol/ports.dart`
- `backend/spacetimedb/module/src/index.ts`
- `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`

## Required Starting Context
- `docs/identifier-privacy-model.md`
- `docs/deferred-decisions.md` sections:
  - `First-contact anti-enumeration and privacy gate`
  - `Opaque delivery endpoint handles vs concrete protocol device IDs`
  - `Conversation emergence semantics`
- `docs/architecture.md` current account/endpoint continuity seam

## External Lookup Policy
- `none`

## Review Notes
- Do not launch coding-agent implementation until the redev direction is approved and recorded.
- Preserve the distinction between protocol-required device identity and product-visible addressing identity.
- Do not introduce phone/email/contact-book discovery in M4 unless the project owner explicitly broadens the scope.

## Completion Criteria
- M4 milestone contract is written and approved.
- Key addressing/privacy questions are answered or explicitly deferred.
- Architecture/deferred-decision docs reflect the approved M4 direction.
- The downstream M4 implementation task set exists and aligns with the board.
- The task does not overclaim full multi-device, full anti-spam, or production contact discovery.

## Handoff / Recovery Notes
- M4 starts from a strong M3 foundation but must fix the P0 endpoint-addressing privacy seam before piling on broader convenience features.
- The safest likely path is to hide raw endpoints behind account/contact/conversation-oriented APIs first, while designing the seam so sender-scoped virtual endpoint handles and full message-request privacy can follow.
