# M6-001 — Define usable messenger basics

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m6-001-define-usable-messenger-basics
- **Depends on:** M5 closeout
- **Unblocks:** M6 implementation task set
- **Created:** 2026-05-15
- **Updated:** 2026-05-15
- **Closed:** 2026-05-15

## Why This Task Exists
- M5 closed the private first-contact/message-request privacy foundation. M6 should now turn sigRelay from a validation chat surface into a usable single-device messenger.
- The project owner and the development manager agreed to split feature work from real account onboarding: M6 focuses on usable messenger basics; real account creation/login/recovery should be deferred to M7 or a later identity milestone.
- The goal is to add actual product value without prematurely pulling in identity, recovery, multi-device login, or account-discovery complexity.

## Scope
- Define the M6 product/technical contract for usable single-device messenger basics.
- Decide and order the M6 task set, likely including:
  - conversation list / home screen;
  - contacts/address book;
  - invite/add-contact flow using existing account IDs or a simple share/QR seam;
  - polished private message request UX;
  - local profile/display-name/account-ID surface;
  - validation updates for the new flows.
- Preserve M5 anti-enumeration, endpoint/device abstraction, request-phase encryption, and CRDH metadata boundaries.
- Define an identity seam that does not require real login yet.

## Out of Scope
- Real account creation, login, password/email/phone auth, session management, account recovery, or server-side identity provider behavior.
- Multi-device login/fanout.
- Push notifications.
- Production abuse/moderation systems beyond existing M5 limits.
- Broad Windows host automation changes unless needed only for validation tooling follow-up.

## Current Plan
1. Review current app navigation/state and validation docs after M5 closeout.
2. Write the M6 usable-messenger contract: product goals, privacy invariants, and non-goals.
3. Decide feature order and split implementation tasks.
4. Update board/deferred decisions with M6/M7 boundaries.

## Last Confirmed Checkpoint
- M5 is closed. Final M5 validation covered fresh Android ↔ Windows first-contact request/reply, negative/privacy matrix, restart/catch-up, CRDH metadata hardening, final gates, and cleanup.

## Mechanically Known Successful Actions
- Backend `npm test`, `npm run typecheck`, `npm run build` passed during M5 closeout.
- Shared core `flutter test`, Flutter app `flutter analyze`, Flutter app `flutter test`, script syntax checks, CRDH-key grep, and `git diff --check` passed during M5 closeout.

## Confirmed Completed Work
- The project owner approved the M6/M7 split: M6 for usable messenger basics; M7-or-later for real account creation/login/recovery.

## Uncertain / Pending Work
- Exact M6 feature order still needs the redev/design pass.
- Whether invite/add-contact should start with manual account IDs, QR, link, or all of the above remains undecided.

## Exact Next Step
- Draft the M6 usable messenger basics contract and proposed task sequence for the project owner review.

## Blockers / Questions
- None yet.

## Relevant Files
- `project/board.md`
- `docs/deferred-decisions.md`
- `docs/message-request-state-api-contract.md`
- `docs/validation/results/2026-05-15-m5-private-message-requests-agent-assisted.md`
- `apps/flutter_app/lib/src/conversation/conversation_screen.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`

## Required Starting Context
- `project/tasks/m5-008-run-end-to-end-private-message-request-validation.md`
- `docs/validation/results/2026-05-15-m5-private-message-requests-agent-assisted.md`
- `docs/deferred-decisions.md`

## External Lookup Policy
- `none`

## Review Notes
- Do not let “just add login” creep into M6. Identity/account onboarding is intentionally deferred because it touches trust, recovery, device keys, discovery, abuse, and privacy semantics.

## Completion Criteria
- M6 product/technical contract is documented.
- M6 implementation tasks are created and ordered.
- M7/later account creation/login deferral is recorded clearly.
- Privacy invariants inherited from M5 are explicitly preserved.

## Handoff / Recovery Notes
- Treat M6 as “usable single-device messenger basics.” Keep existing configured/dev accounts for validation and add only a lightweight local identity/profile seam if needed.

## Redesign Notes

### 2026-05-15 — Home screen direction

The project owner and the development manager agreed M6 should follow the standard messenger shape rather than inventing a new navigation model:

- Primary home screen: conversation list.
- Secondary actions: contacts/address book, add person/invite, profile/settings.
- Rationale: this is how users expect messengers to work, and it gets sigRelay feeling useful fastest.
- Constraint: request/private-state UX from M5 must remain privacy-preserving; the list may show local/user-safe labels and request states, but must not introduce sender-visible recipient-state oracles.

### 2026-05-15 — Addressing model: identifiers, not account IDs

The project owner clarified that M6 must not assume the visible/addable identifier is always an account ID.

Decision:

- To start or add a chat, the user provides an **account-connected identifier**.
- Today that identifier may be the raw account ID because no nicer identifiers exist yet.
- The M6 UI/domain language should still model this as a generic identifier / contact address / invite target, not as “account ID everywhere.”
- Future identifiers could include usernames, aliases, invite links, QR payloads, phone/email-like handles, or other account-bound identifiers once identity/onboarding exists.
- Resolution from identifier -> account/route/request target must preserve M5 anti-enumeration rules: failed/private/nonexistent/disabled cases cannot become crisp sender-visible oracles.

Implication for M6:

- Conversation rows may fall back to showing an account ID or short ID only when no local display/contact label exists, but the underlying model should be ready for multiple identifier kinds.
- Add-contact/start-chat UI should say something like “identifier” or “invite/contact code” in the model/contract, even if validation builds currently paste an account ID.

### 2026-05-15 — Identifier revocation / blocking semantics

The project owner clarified a key reason M6 must model account-connected identifiers separately from accounts:

- A user should be able to block or retire everyone who knows them through a specific identifier without deleting the underlying account.
- People who only know that blocked/retired identifier should not learn anything crisp about the account behind it.
- Identifier-level blocking/revocation must preserve the M5 anti-enumeration posture: blocked people should see the same ambiguous sender-side shape as other private/non-deliverable request states.
- This is one of the reasons “identifier” must be a first-class product/domain concept rather than a UI synonym for `accountId`.

M6 implication:

- Contacts/conversation rows can store the local label and the identifier/contact-address used to initiate or recognize the relationship.
- Future identity work can add identifier lifecycle controls: active, retired, blocked, rotated, one-time/invite, etc.
- M6 does not need full identifier lifecycle management, but it must avoid hard-coding assumptions that would make identifier-level blocking impossible later.

### 2026-05-15 — Conversation list, contacts, display names, and request-language UX

The project owner and the development manager clarified the next M6 product decisions:

Conversation list:

- Show established chats and active local request/request-shell conversations.
- Deleted conversations should be gone from the normal list by definition, not shown as a separate deleted state.
- Blocked conversations should be hidden from normal list surfaces by default unless a later settings/safety surface needs to expose them.

Contacts:

- M6 contacts should be local-first.
- A user can save a local label/nickname for an identifier/contact address before a backend relationship is established.
- Expected mental model: “this code/identifier is Max,” even if protocol relationship establishment happens later.

Display names:

- Local nickname/label wins.
- Peer-provided display/profile names, if any later exist, are secondary and should be treated as untrusted/user-editable context rather than authoritative identity.

Identifier resolution UX:

- Product language should not imply crisp discovery such as “we found this account.”
- The add/start-chat flow should accept an identifier/contact code and proceed into the privacy-preserving first-contact/request flow.

Request-language UX:

- Normal users may not need to see the word “request” prominently inside the chat.
- It is enough that, before Bob replies/sends first message back or explicitly adds the sender to contacts, Bob sees the relevant controls such as Add to contacts and Block.
- Request-phase implementation details should not dominate the product UX. Validation terminology must not leak into user-facing copy unless it helps clarity.
- A subtle “new person / not in contacts” style treatment may be preferable to explicitly labeling all inbound first-contact messages as “requests.”

Validation:

- M6 validation should likely be its own later validation/redev pass after the M6 implementation tasks are defined and mostly complete.
- The M6-001 redev should still define privacy/product invariants now so later validation has something concrete to verify.

### 2026-05-15 — Preferred first-contact copy: “Not in contacts”

The project owner liked the “Not in contacts” framing for first-contact/inbound unknown-person UX.

Decision:

- Prefer “Not in contacts” as the primary user-facing concept over “message request.”
- Rationale: the important information for the user is that this person/identifier is not yet in their contacts, not the backend request-state label.
- Product UX can then expose actions in context: Add to contacts, Block, Delete/Hide, Reply.
- This keeps request mechanics visible enough for safety without making backend terminology the product language.

### 2026-05-15 — First implementation slice

The project owner and the development manager agreed the first M6 implementation slice should be the conversation list/home screen.

Decision:

- Create M6-002 for the conversation list home screen.
- Keep M6-002 planned until M6-001 redev is closed/approved.
- Rationale: the home screen gives contacts, add-person, profile, and request UX polish somewhere natural to live.

### 2026-05-15 — Implementation order refinement: local contacts before visible home

The project owner and the development manager refined the implementation order:

- Conversation list remains the first visible/product-shaping feature.
- Local contact/address model should be the first foundation slice because the conversation list, add/start-chat flow, and “Not in contacts” UX depend on it.
- M6-002 is now local contact model.
- M6-003 is now conversation list home screen.

Rationale: build the “this identifier/code is Max” local-first model before rendering rows that need local nicknames/contact state.

### 2026-05-15 — Contacts UI task placement

The project owner and the development manager agreed the contacts UI should come after the local contact model and conversation list:

- M6-002: local contact model.
- M6-003: conversation list home screen.
- M6-004: contacts UI.

Rationale: contacts need a local model first, and the conversation list gives contacts context. The contacts screen should then view/edit local-first contacts and open linked conversations.

### 2026-05-15 — Add/start chat by identifier task

The project owner and the development manager agreed M6-005 should be the add/start-chat-by-identifier flow.

Rationale:

- M6-004 contacts UI becomes useful when users can add an identifier/contact code and start messaging.
- The flow should allow an optional local nickname immediately.
- The first send should use the existing M5 non-enumerating first-contact/request path.
- Product copy must avoid crisp account-discovery language such as “account found.”

### 2026-05-15 — Profile/share contact code task

The project owner and the development manager agreed M6-006 should expose the user's own contact identifier/code for sharing.

Decision:

- The share surface should plan for copyable text, a shareable link, and a QR code.
- This should remain a lightweight local identity/profile seam, not account creation/login.
- The payload/link format should be versioned or otherwise ready for future identifier kinds.

### 2026-05-15 — “Not in contacts” first-contact polish task

M6-007 should polish the M5 message-request mechanics into product-facing first-contact UX.

Decision:

- Prefer “Not in contacts” over prominent “message request” terminology.
- Render first-contact messages as normal chat bubbles.
- Show contextual actions: Add to contacts, Block, Delete/Hide, Reply.
- Keep sender-visible ambiguity intact; product polish must not expose backend request/private state.

### 2026-05-15 — Security-sensitive mcp-app-inspector / local agent tooling integration task

The project owner asked about exposing M6 app surfaces for mcp-app-inspector and eventually local agent tooling, and correctly flagged this as security-relevant.

Decision:

- Create M6-008 as a separate security-sensitive integration slice.
- Do not mix it into ordinary product feature tasks.
- Require collaborative design/threat-model review before implementation.
- Preserve existing inspector rules: no generic shell/control, no hidden MCP-only powers, cockpit parity for actions, operator lease gating, debug-only/runtime gates, bounded outputs, and no unbounded plaintext/contact dumps.
- Prefer read-only verbs first; write actions like start chat or set nickname need explicit cockpit parity and bounded inputs.

### 2026-05-15 — Validation split: M6-008 setup, M6-009 testing

The project owner clarified the sequencing:

- M6-008 is the security-sensitive testing/agent-integration setup for mcp-app-debug inspector.
- M6-009 should be the actual M6 validation/closeout task.

Decision:

- Create M6-009 as the end-to-end usable messenger validation pass.
- It should validate fast gates, Android ↔ Windows flows, contacts/list/add/share UX, M6-008 safety checks, and inherited M5 privacy invariants.

## Final M6 Contract — Approved 2026-05-15

M6 is **Usable Single-Device Messenger Basics**.

M6 should make sigRelay feel like a normal messenger while preserving the M5 privacy foundation. It deliberately does **not** add real account creation, login, recovery, server-side auth sessions, or multi-device identity. Those belong to M7 or a later identity milestone.

### Product shape

- Primary app home is a conversation list.
- Contacts/add-person/profile are secondary actions from that home surface.
- Conversation rows show established chats and active local first-contact/request-shell conversations.
- Deleted conversations are gone from normal list surfaces by definition.
- Blocked conversations are hidden by default unless a later settings/safety surface exposes them.

### Local contacts and identifiers

- Contacts are local-first.
- Users can save a local nickname/label for an identifier before backend relationship establishment — e.g. “this code is Max.”
- Local nickname/label wins over peer-provided or fallback labels.
- Product/domain language must model account-connected **identifiers/contact addresses**, not hard-code account IDs as the identity concept.
- Account ID is only the current available identifier kind.
- Future identifier kinds may include usernames, aliases, invite links, QR payloads, phone/email-like handles, or one-time invite codes.
- Identifiers are revocable/blockable contact surfaces separate from the underlying account; future identity work should allow retiring/blocking people who only know a specific identifier without revealing crisp account state.

### Add/start and share flows

- Users should be able to enter/paste an identifier/contact code, optionally assign a local nickname, and start/open a local conversation shell.
- First send must use the existing M5 privacy-preserving first-contact/request path.
- Product copy must not say or imply “account found.”
- Users should be able to view/share their own current contact identifier/code as text, a shareable link, and QR code.
- Share payloads/links should be future identifier-kind ready.

### First-contact UX

- Prefer “Not in contacts” over prominent “message request” terminology.
- First-contact messages should render as normal chat bubbles.
- The meaningful UX is contextual action availability: Add to contacts, Block, Delete/Hide, Reply.
- Validation/backend request terminology should not leak into normal product copy unless needed for clarity or safety.
- M5 sender-visible ambiguity must remain intact: no crisp leaks for nonexistent, unavailable/no-bootstrap, request-disabled, blocked, deleted/hidden, retired-identifier-like, or pending states.

### MCP/local agent tooling testing integration

- M6 should expose the new surfaces to mcp-app-debug inspector only through a separate security-sensitive task.
- That integration must use debug-only/runtime gates, operator leases, cockpit parity for write/action verbs, bounded outputs, and no hidden MCP-only powers.
- It is validation/agent-integration setup, not a production remote-control API.

### Approved task sequence

1. M6-002 — Add local contact model.
2. M6-003 — Add conversation list home screen.
3. M6-004 — Add contacts UI.
4. M6-005 — Add/start chat by identifier.
5. M6-006 — Add profile/share contact code.
6. M6-007 — Polish “Not in contacts” first-contact UX.
7. M6-008 — Expose M6 surfaces to mcp-app-inspector / local agent tooling safely.
8. M6-009 — Run usable messenger validation.

### Closeout

The project owner approved this M6 direction after collaborative redev. M6-001 is closed; implementation should start with M6-002, not with broad identity/login work.
