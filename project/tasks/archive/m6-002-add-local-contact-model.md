# M6-002 — Add local contact model

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m6-002-add-local-contact-model
- **Depends on:** M6-001
- **Unblocks:** M6-003 conversation list, add/start-chat flow, request UX polish
- **Created:** 2026-05-15
- **Updated:** 2026-05-16

## Why This Task Exists
- M6 contacts should be local-first: users can decide “this identifier/code is Max” before any backend relationship is established.
- Conversation list rows, add/start-chat flow, and “Not in contacts” UX all need a local way to represent known identifiers, labels, and contact state.
- This slice creates the foundation without pulling in real account creation/login or full identifier lifecycle management.

## Scope
- Add a local contact/address model that can store:
  - local contact ID;
  - local nickname/label;
  - one or more account-connected identifiers/contact addresses;
  - optional linked account/relationship/conversation references when known;
  - local contact state such as active/hidden/blocked locally if needed for M6 UI.
- Model identifiers generically, not as account IDs, even if the only current identifier type is `accountId`.
- Ensure local nickname wins over peer-provided labels in display logic.
- Support pre-establishment contacts: saving an identifier and label before backend relationship establishment.
- Provide APIs/helpers for conversation list row derivation to ask “is this known locally?” and “what safe label should this row use?”
- Persist local contact data in the existing local app storage pattern.

## Out of Scope
- Real account creation, login, recovery, server auth, or multi-device identity.
- Backend/global contact directory.
- Public usernames/aliases/phone/email lookup.
- Full identifier lifecycle controls like rotate/retire/block-by-identifier; M6 must preserve the seam but does not need to implement all lifecycle controls.
- QR/link invite UX; this task should only make the model ready for those later slices.
- Final M6 validation matrix.

## Current Plan
1. Inspect existing local readable-history/storage patterns and shared-core/app boundaries.
2. Define local contact/contact-address DTOs and persistence shape.
3. Add display-label resolution helpers with local nickname first.
4. Add tests for account-ID-as-current-identifier, future identifier-kind readiness, pre-establishment labels, and safe fallback labels.
5. Keep backend untouched unless inspection shows a narrow reason otherwise.

## Last Confirmed Checkpoint
- M5 is closed.
- M6-001 redev decisions:
  - M6 uses generic account-connected identifiers/contact addresses rather than hard-coding account ID as product identity;
  - identifiers are revocable/blockable contact surfaces separate from the account;
  - contacts are local-first;
  - local nickname wins;
  - “Not in contacts” is the preferred first-contact UX framing.

## Mechanically Known Successful Actions
- M5 closeout gates passed: backend tests/typecheck/build, shared-core tests, Flutter analyze/tests, syntax checks, CRDH-key grep, and `git diff --check`.

## Confirmed Completed Work
- Task shell created after the project owner agreed the local contact model should precede dependent M6 UI slices.
- 2026-05-16: First M6 implementation agent started on the local contact model foundation slice.
- 2026-05-16: Implemented local-first contact/address model in shared core with generic identifier kind/value, accountId convenience constructor, local nickname-first label resolution, active/hidden/blocked local state seam, local contact store query helpers, and app-local JSON persistence via `FileLocalContactStore`.
- 2026-05-16: Added shared-core and Flutter persistence tests for pre-establishment contacts, generic identifier readiness, safe fallback labels, known-local-contact queries, and file-backed contact storage. Verified `dart test` in `packages/shared_core`, `flutter test test/widget_test.dart`, `flutter analyze`, and `git diff --check`.

## Uncertain / Pending Work
- Contact store is not yet wired into controllers/UI; M6-003/M6-004 should inject/use it.
- Identifier lifecycle semantics remain a seam only; rotate/retire/block-by-identifier are deferred.
- Local contacts persist as plaintext JSON, consistent with current readable-history local storage but not final protected storage.

## Exact Next Step
- Start M6-003 conversation-list home screen using `LocalContactStoreQueries.safeRowLabelForIdentifier` and `hasLocalContactForIdentifier` for safe row derivation.

## Blockers / Questions
- M6-001 should be completed/approved before implementation agents start.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/lib/src/conversation/conversation_screen.dart`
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
- Do not make `accountId` the product/domain concept. Account ID is only one current identifier kind.
- Do not make contact existence or identifier resolution into a sender-visible oracle.
- Keep this local-first; avoid backend directory/account-login creep.

## Completion Criteria
- Local contact model exists and persists.
- A contact can be saved with a local nickname and current account-ID identifier before relationship establishment.
- Display-label helper prefers local nickname, then safe peer/profile label if available, then identifier label/short ID fallback.
- Conversation-list implementation can query local contact state/labels without hard-coding account ID semantics.
- Tests cover local-first contacts and generic identifier readiness.
- Relevant Flutter/shared-core gates pass.

## Handoff / Recovery Notes
- This is now the first implementation foundation slice for M6. The conversation list remains the first visible product slice, but it should build on this local contact/address model.
