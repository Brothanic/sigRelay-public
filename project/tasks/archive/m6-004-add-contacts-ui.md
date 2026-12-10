# M6-004 — Add contacts UI

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m6-004-add-contacts-ui
- **Depends on:** M6-002, M6-003
- **Unblocks:** add/start-chat flow, invite/share profile UX, contact polish
- **Created:** 2026-05-15
- **Updated:** 2026-05-16

## Why This Task Exists
- M6 needs a real place to view and manage local-first contacts after the local contact model exists and the conversation list gives contacts context.
- Contacts are not accounts. A contact is the user's local understanding of one or more account-connected identifiers/contact addresses, plus a local label like “Max.”
- This task turns the M6 contact model into usable UI without pulling in real account creation/login or global identity.

## Scope
- Add a contacts screen/list reachable from the conversation-list home screen.
- Show saved local contacts with local nickname/label first.
- Show attached identifiers/contact addresses in a safe, user-oriented way.
- Allow editing local nickname/label.
- Allow deleting/hiding a local contact without deleting the underlying account or backend relationship.
- Allow opening an existing conversation from a contact when linked.
- Preserve the model seam for multiple identifier kinds even if the current visible identifier is account ID.
- Keep blocked/hidden contacts out of normal surfaces unless explicitly exposed in a later settings/safety task.

## Out of Scope
- Real account creation/login/recovery/session management.
- Global contact discovery/directory.
- Username/alias registration.
- QR/invite link creation or scanning, except for leaving UI seams if cheap.
- Full identifier lifecycle management such as retire/rotate/block-by-identifier.
- Push notifications or multi-device contact sync.

## Current Plan
1. Build contacts entry point from home screen.
2. Render local contacts from the M6-002 contact model.
3. Add local nickname edit flow.
4. Add delete/hide local contact flow.
5. Add open-conversation-from-contact behavior where a conversation/link exists.
6. Add widget/unit tests for rendering, label precedence, edit/delete, and navigation.

## Last Confirmed Checkpoint
- M6 redev agreed:
  - contacts are local-first;
  - local nickname wins;
  - identifiers/contact addresses are first-class and not synonymous with account IDs;
  - deleted conversations are gone from normal list surfaces;
  - blocked contacts/conversations are hidden by default;
  - real login/account recovery is deferred to M7+.

## Mechanically Known Successful Actions
- M5 closeout gates passed.
- M6 task shells exist for local contact model and conversation list home screen.

## Confirmed Completed Work
- Task shell created after the project owner agreed contacts UI should follow local model + conversation list.
- 2026-05-16: M6-002 local contact model and M6-003 conversation list home screen completed; M6-004 implementation agent started.
- 2026-05-16: Implemented `ContactsScreen` reachable from the conversation-list home app bar. It lists active local contacts only, uses local nickname/label precedence, shows attached contact-address labels, and keeps add-by-identifier as a disabled/placeholder action for M6-005.
- 2026-05-16: Added local nickname edit flow, local-only hide/delete flow with explicit copy that no account/identifier/remote party is affected, and conservative open-linked-conversation behavior for contacts with an existing local conversation.
- 2026-05-16: Added tests for contacts rendering, label precedence, hidden/blocked filtering, edit, hide, and linked conversation navigation. Verified `flutter test test/widget_test.dart`, `flutter analyze`, full `flutter test`, and `git diff --check`.

## Uncertain / Pending Work
- Visual polish is intentionally basic; later slices can refine final product chrome.
- Opening from contacts is intentionally conservative: it only opens when `conversationRef` resolves to loaded local history or an account-id-linked established local conversation can be derived.
- Add/start-chat by new identifier remains for M6-005.

## Exact Next Step
- Start M6-005 add/start chat by identifier.

## Blockers / Questions
- None currently; M6-002 and M6-003 are complete.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `project/tasks/m6-002-add-local-contact-model.md`
- `project/tasks/m6-003-add-conversation-list-home-screen.md`
- `apps/flutter_app/lib/main.dart`
- `apps/flutter_app/lib/src/conversation/`
- `apps/flutter_app/test/widget_test.dart`

## Required Starting Context
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `project/tasks/m6-002-add-local-contact-model.md`
- `project/tasks/m6-003-add-conversation-list-home-screen.md`

## External Lookup Policy
- `none`

## Review Notes
- Keep contacts local-first. Do not imply a contact is an authenticated global identity.
- Avoid product copy that says “account ID” unless it is explicitly a low-level fallback/debug label.
- Deleting a local contact should not imply deleting an account, revoking an identifier globally, or notifying the other person.

## Completion Criteria
- Contacts screen is reachable from home.
- Saved contacts render with local nickname/label precedence.
- Users can edit local nickname/label.
- Users can delete/hide a local contact locally.
- Users can open linked conversations from contacts.
- Tests cover display, editing, delete/hide behavior, and navigation.
- Relevant Flutter/shared-core gates pass.

## Handoff / Recovery Notes
- This task deliberately does not own add/start-chat by new identifier. It may expose a placeholder/action that later M6 task wires to the add/start-chat flow.
