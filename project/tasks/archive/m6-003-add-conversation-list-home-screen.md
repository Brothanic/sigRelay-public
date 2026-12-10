# M6-003 — Add conversation list home screen

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m6-003-add-conversation-list-home-screen
- **Depends on:** M6-001, M6-002
- **Unblocks:** M6 add-person/profile/request-UX slices
- **Created:** 2026-05-15
- **Updated:** 2026-05-16

## Why This Task Exists
- M6 should make sigRelay feel like a usable messenger rather than a single validation conversation screen.
- The project owner and the development manager agreed the app should follow the standard messenger shape: home is a conversation list; contacts/add-person/profile are secondary actions.
- The first implementation slice should give later M6 features a natural place to live.

## Scope
- Add a conversation list / home screen as the primary app entry point.
- Show established chats and active local first-contact/request-shell conversations.
- Sort rows by latest local activity timestamp.
- Show row title using local/user-safe display logic:
  1. local contact nickname/label when available;
  2. safe peer/profile label if available later;
  3. identifier/contact-address label or short identifier;
  4. raw/short account ID only as a fallback while account ID is the only current identifier.
- Show latest local plaintext preview when locally available and safe.
- Show subtle contact-state context such as “Not in contacts” where relevant.
- Open the existing conversation screen when a row is selected.
- Preserve current configured/dev-account validation flow enough for M6 development.

## Out of Scope
- Full contacts/address book management.
- Add/start-chat by identifier UI.
- QR/invite links.
- Real account creation/login/recovery/session management.
- Multi-device login/fanout.
- Push notifications.
- Identifier lifecycle controls such as retire/rotate/block-by-identifier, beyond preserving the model seam.
- M6 final validation matrix; that should be a later validation task once M6 implementation slices exist.

## Current Plan
1. Inspect current Flutter app navigation/conversation state and local readable-history APIs.
2. Define a small conversation-list row model in shared/core or app layer, depending on existing boundaries.
3. Build the Flutter home screen with row rendering and navigation to the existing conversation screen.
4. Add tests for row ordering, fallback labels, “Not in contacts” context, hidden deleted/blocked rows, and navigation.
5. Run focused Flutter/shared-core gates.

## Last Confirmed Checkpoint
- M5 closed successfully.
- M6-001 redev decisions so far:
  - home is a conversation list;
  - contacts/add-person/profile are secondary actions;
  - contacts are local-first;
  - user-facing addressing uses generic account-connected identifiers, not hard-coded account IDs;
  - deleted conversations are gone from the normal list;
  - blocked conversations are hidden by default;
  - local nickname wins over peer-provided labels;
  - first-contact UX should prefer “Not in contacts” over loud “message request” terminology.

## Mechanically Known Successful Actions
- M5 closeout gates passed: backend tests/typecheck/build, shared core tests, Flutter analyze/tests, syntax checks, production CRDH grep, and `git diff --check`.

## Confirmed Completed Work
- Task shell created after the project owner approved the first implementation slice.
- 2026-05-16: M6-002 local contact model completed; M6-003 implementation agent started.
- 2026-05-16: Implemented conversation-list home as default `SigRelayApp` entry point via `ConversationListScreen`, deriving rows from established readable-history conversations, visible inbound first-contact/request-shell threads, and sender-side ambiguous request shell state.
- 2026-05-16: Row derivation sorts by latest local activity, uses M6-002 local contact helpers for nickname-first safe labels, shows local plaintext previews where available, adds subtle `Not in contacts` context for unknown rows, hides deleted/blocked/expired inbound requests and locally hidden/blocked contacts, and opens the existing `ConversationScreen` on row selection.
- 2026-05-16: Added tests for row derivation/rendering/order/hidden state and home-screen navigation. Verified `flutter test test/widget_test.dart`, `flutter analyze`, full `flutter test`, and `git diff --check`.

## Uncertain / Pending Work
- Multi-peer navigation is now possible at the controller level, but still built around the existing single-controller/dev-account architecture; M6-005 likely needs a cleaner start-chat/open-by-identifier seam.
- Contacts/readable history remain plaintext JSON per current accepted stepping-stone storage; encrypted-at-rest protected storage is now P1 deferred work.
- Exact visual polish for the conversation list can be refined during contacts/add-person/profile slices.

## Exact Next Step
- Start M6-004 contacts UI, or run a focused review pass on the row derivation/navigation seam before adding more surfaces.

## Blockers / Questions
- None currently; M6-001 and M6-002 are complete.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `apps/flutter_app/lib/main.dart`
- `apps/flutter_app/lib/src/conversation/conversation_screen.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/test/widget_test.dart`
- `packages/shared_core/lib/`
- `packages/shared_core/test/`

## Required Starting Context
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `docs/message-request-state-api-contract.md`
- `docs/deferred-decisions.md`

## External Lookup Policy
- `none`

## Review Notes
- Do not let conversation-list UI hard-code `accountId` as the product concept. Account ID is only the current available identifier.
- Do not expose recipient-visible/private states to the sender through list labels, statuses, timestamps, or error copy.
- Avoid shipping validation terminology as product copy.

## Completion Criteria
- App starts on a conversation-list home screen.
- Existing conversations/request-shells appear as rows using local-safe labels and previews.
- Deleted conversations do not appear in the normal list.
- Blocked conversations are hidden by default.
- Unknown/non-contact first-contact rows use “Not in contacts” style context rather than heavy “message request” terminology.
- Selecting a row opens the existing conversation screen.
- Tests cover row derivation/rendering and navigation.
- Relevant Flutter/shared-core gates pass.

## Handoff / Recovery Notes
- This is the first visible M6 product slice, but it should build on the local contact/address model from M6-002 and wait until M6-001 redev is explicitly closed/approved.
