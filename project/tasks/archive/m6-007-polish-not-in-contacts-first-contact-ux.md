# M6-007 — Polish “Not in contacts” first-contact UX

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** Project assistant and delegated coding agent
- **Branch:** task/m6-007-polish-not-in-contacts-first-contact-ux
- **Depends on:** M6-002, M6-003, M6-004, M6-005, M6-006
- **Unblocks:** M6 validation, broader product polish
- **Created:** 2026-05-15
- **Updated:** 2026-05-16

## Why This Task Exists
- M5 implemented privacy-preserving message requests, but the validation UX/chrome is intentionally explicit.
- The owner and the project assistant agreed M6 product UX should prefer “Not in contacts” over loud “message request” terminology.
- The user needs to know this person/identifier is not saved/trusted yet and have clear actions, without seeing backend/request-state plumbing.

## Scope
- Replace or soften validation-style message-request chrome with product-facing “Not in contacts” treatment.
- In chat, show first-contact messages normally as message bubbles.
- Provide contextual actions before the relationship/contact is established:
  - Add to contacts;
  - Block;
  - Delete/Hide;
  - Reply/send.
- In the conversation list, show subtle “Not in contacts” context for relevant rows.
- Preserve privacy/non-enumeration: Alice must not learn whether Bob added, blocked, hid, ignored, disabled requests, or whether the identifier/account exists.
- Ensure local contact state from M6-002 controls when “Not in contacts” appears/disappears.

## Out of Scope
- Full contacts UI; owned by M6-004.
- Add/start chat flow; owned by M6-005.
- Real account/login/recovery.
- Identifier lifecycle controls such as retire/rotate/block-by-identifier.
- Final M6 validation matrix.

## Current Plan
1. Inspect current M5 request chrome/actions in conversation UI.
2. Define product copy for “Not in contacts” states.
3. Adjust chat banner/action surface to be lighter and contact-focused.
4. Adjust conversation-list row badges/context once M6-003 exists.
5. Add tests for action visibility, copy, contact-state transitions, and no sender-visible oracle changes.

## Last Confirmed Checkpoint
- M6 redev agreed:
  - “Not in contacts” is the important user-facing information;
  - normal users do not need prominent “message request” terminology;
  - request-phase messages should render as normal chat bubbles;
  - actions like Add to contacts and Block are the meaningful UX;
  - validation terminology should not leak into normal product copy.

## Mechanically Known Successful Actions
- M5 closeout gates passed.
- M6 task shells exist for local contacts, conversation list, contacts UI, add/start chat, and profile/share code.

## Confirmed Completed Work
- Task shell created as M6-007 after the project owner asked for the next task in the sequence.
- 2026-05-16: M6-002 through M6-006 completed and reviewed; M6-007 implementation agent started.
- 2026-05-16: Implemented product-facing “Not in contacts” chat treatment over M5 request mechanics. Inbound request chrome now uses Not-in-contacts/New-chat copy, hides Add to contacts once the peer is locally known, renames Delete chat to Hide chat, keeps Reply/Hide/Block actions, and changes inbound request-message delivery labels to normal `received` copy.
- 2026-05-16: `allowInboundRequest` now upserts an active local contact; `blockInboundRequest` upserts a locally blocked contact; the conversation view tracks `peerIsKnownLocalContact` so local contact state controls whether Not-in-contacts copy appears.
- 2026-05-16: The project assistant's review tightened one known-contact body string from “block future messages from this device” to “block future chats locally.” Verified `flutter test test/widget_test.dart`, `flutter analyze`, full `flutter test`, and `git diff --check`.

## Uncertain / Pending Work
- Visual design remains deliberately plain Material scaffolding; M6 focuses on product semantics and safe behavior, not final styling.
- “Hide chat” is the chosen product label for local delete/hide behavior in this slice.
- Not-in-contacts currently appears as row subtitle and chat chrome; future polish may move it to a badge once a richer design system exists.

## Exact Next Step
- Start M6-008 design/review gate for safe mcp-app-debug inspector exposure of M6 surfaces.

## Blockers / Questions
- None currently; local contact state, conversation list, contacts UI, start-chat, and profile/share surfaces now exist.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `project/tasks/m6-002-add-local-contact-model.md`
- `project/tasks/m6-003-add-conversation-list-home-screen.md`
- `project/tasks/m6-004-add-contacts-ui.md`
- `project/tasks/m6-005-add-start-chat-by-identifier.md`
- `apps/flutter_app/lib/src/conversation/conversation_screen.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/test/widget_test.dart`
- `docs/message-request-state-api-contract.md`

## Required Starting Context
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `docs/message-request-state-api-contract.md`

## External Lookup Policy
- `none`

## Review Notes
- Do not weaken M5 privacy boundaries while making the UX friendlier.
- Avoid product copy that exposes backend state labels or implies discovery/acceptance/rejection certainty.
- Local contact state determines user-facing contact status; backend state remains privacy-preserving plumbing.

## Completion Criteria
- First-contact chat UI uses “Not in contacts” style treatment instead of validation-heavy request chrome.
- Chat messages render normally as bubbles.
- Add to contacts / Block / Delete-Hide / Reply actions are visible in the right local states.
- Conversation-list rows show appropriate subtle contact-state context.
- Sender-visible ambiguity remains intact.
- Tests cover contact-state copy/actions and privacy-safe transitions.
- Relevant Flutter/shared-core gates pass.

## Handoff / Recovery Notes
- This is a product polish task over M5 request mechanics. It should make the feature feel like a normal messenger while preserving the same privacy model underneath.
