# M6-005 — Add/start chat by identifier

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m6-005-add-start-chat-by-identifier
- **Depends on:** M6-002, M6-003, M6-004
- **Unblocks:** invite/share profile UX, request UX polish, M6 validation
- **Created:** 2026-05-15
- **Updated:** 2026-05-16

## Why This Task Exists
- After local contacts, conversation list, and contacts UI exist, users need a way to start a chat from an account-connected identifier/contact code.
- This is what makes the contacts UI useful: “I have this identifier, I can label it Max, and I can message them.”
- The flow must preserve M5 anti-enumeration: entering an identifier must not create crisp sender-visible proof that an account exists, accepts requests, blocked the sender, retired the identifier, or has bootstrap material.

## Scope
- Add UI to enter/paste an identifier/contact code.
- Allow optional local nickname/label at creation time.
- Create or update a local contact/address entry using the M6-002 local contact model.
- Create/open a local conversation shell for that identifier/contact.
- Send the first message through the existing M5 first-contact/request flow when the user composes/sends.
- Use product copy that avoids “found account” or crisp discovery language.
- Handle duplicate identifiers/contact addresses locally without creating confusing duplicate contacts/conversations.
- Preserve generic identifier-kind readiness even if the current implementation only supports account IDs as one identifier kind.

## Out of Scope
- Real account creation/login/recovery/session management.
- Global username/alias lookup or registration.
- QR scanning/link handling, except for keeping the model compatible.
- Identifier lifecycle controls such as retire/rotate/block-by-identifier.
- Push notifications or multi-device contact sync.
- Final M6 validation matrix.

## Current Plan
1. Add an “Add person” / “Start chat” entry point from home and contacts surfaces.
2. Build identifier + optional nickname input flow.
3. Persist or merge local contact/address records.
4. Create/open local conversation shell using privacy-safe state.
5. Wire first send to existing M5 first-contact/request path.
6. Add tests for safe copy, duplicate handling, local nickname save, conversation shell creation, and non-enumerating sender-visible behavior.

## Last Confirmed Checkpoint
- M6 redev agreed:
  - identifiers/contact addresses are not synonymous with account IDs;
  - contacts are local-first;
  - local nickname wins;
  - “Not in contacts” is preferred first-contact framing;
  - product copy must not imply crisp account discovery;
  - real account/login/recovery is deferred to M7+.

## Mechanically Known Successful Actions
- M5 closeout gates passed.
- M6 task shells exist for local contact model, conversation list, and contacts UI.

## Confirmed Completed Work
- Task shell created after the project owner agreed this is what makes M6-004 contacts UI useful.
- 2026-05-16: M6-002 local contact model, M6-003 conversation-list home, and M6-004 contacts UI completed; M6-005 implementation agent started.
- 2026-05-16: Implemented manual `Start chat` flow from home and contacts surfaces with contact-code input, optional local nickname, local contact upsert/merge by identifier, deterministic collision-resistant generated local contact IDs, and local request-shell opening without account-existence confirmation.
- 2026-05-16: First send from the opened shell routes through the existing M5 `sendFirstContactMessageRequest` path, preserving sender-visible ambiguity. Saved local request shells appear in conversation/contact rows as local-only shells.
- 2026-05-16: Added tests for safe copy, contact save, duplicate merge, request-shell opening, first-send M5 path, and saved shell rows. The development manager review tightened product copy to avoid account-ish wording and added stable identifier fingerprinting to generated contact IDs. Verified `flutter test test/widget_test.dart`, `flutter analyze`, full `flutter test`, and `git diff --check`.

## Uncertain / Pending Work
- Manual entry currently supports account-ID-backed contact codes only; generic identifier-kind seam is preserved, while non-account kinds are deferred until future identifier/link/QR work.
- UI errors for future unsupported identifier kinds are not polished because no visible selector exists yet.
- Request shell persistence uses the existing local contact/readable-history seams; encrypted-at-rest protected storage remains P1 deferred work.

## Exact Next Step
- Start M6-006 profile/share contact code.

## Blockers / Questions
- None currently; M6-002 through M6-004 are complete.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `project/tasks/m6-002-add-local-contact-model.md`
- `project/tasks/m6-003-add-conversation-list-home-screen.md`
- `project/tasks/m6-004-add-contacts-ui.md`
- `docs/message-request-state-api-contract.md`
- `apps/flutter_app/lib/src/conversation/`
- `apps/flutter_app/test/widget_test.dart`

## Required Starting Context
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `docs/message-request-state-api-contract.md`
- `docs/deferred-decisions.md`

## External Lookup Policy
- `none`

## Review Notes
- Avoid copy like “account found.” Prefer wording like “Start chat,” “Add contact code,” or “Send message.”
- Sender-visible states must remain ambiguous across nonexistent, disabled, retired, blocked, unavailable/no-bootstrap, and pending request states.
- Account ID is current plumbing, not product identity.

## Completion Criteria
- User can enter/paste an identifier/contact code and optional local nickname.
- Local contact/address record is created or merged safely.
- A local conversation shell opens from the identifier/contact.
- First send uses the existing non-enumerating M5 first-contact/request path.
- Duplicate identifier behavior is predictable and tested.
- UI copy avoids crisp discovery/oracle language.
- Relevant Flutter/shared-core/backend gates pass as appropriate.

## Handoff / Recovery Notes
- This task makes M6-004 contacts useful. Keep it narrow: manual identifier entry first, QR/link/share affordances can follow in later M6 slices.
