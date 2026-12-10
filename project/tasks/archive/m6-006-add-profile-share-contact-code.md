# M6-006 — Add profile/share contact code

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m6-006-add-profile-share-contact-code
- **Depends on:** M6-002, M6-003, M6-005
- **Unblocks:** invite/link/QR polish, M6 validation
- **Created:** 2026-05-15
- **Updated:** 2026-05-16

## Why This Task Exists
- If M6-005 lets users add/start chat by someone else’s identifier, M6-006 should let users see and share their own current contact identifier.
- The project owner expects this to include a shareable link and QR code, not just copyable text.
- This remains a local/dev identity seam, not real account creation/login/recovery.

## Scope
- Add a profile/share screen reachable from the conversation-list home/profile action.
- Show local display name/profile label if available.
- Show the current contact identifier/contact code.
- Provide copy-to-clipboard.
- Provide a shareable link format suitable for paste/share and future deep-link handling.
- Provide a QR code encoding the same share payload/link.
- Keep payload format versioned enough to support future identifier kinds.
- Make clear that people can use this code/link/QR to start a chat.

## Out of Scope
- Real account creation, login, recovery, sessions, or identity provider behavior.
- Public username/alias registration.
- Full identifier lifecycle management such as rotate/retire/block-by-identifier.
- Deep-link handling from external apps unless it is trivial and safe; M6-005 owns add/start from pasted identifier.
- Contact discovery or global lookup.

## Current Plan
1. Define a simple versioned contact-share payload/link format.
2. Add profile/share route from home.
3. Render current local display/profile label and contact identifier.
4. Add copy link/code action.
5. Render QR code for the share payload/link.
6. Add tests for payload generation, QR/link display, copy/share affordance presence, and no login/account wording.

## Last Confirmed Checkpoint
- M6 redev agreed:
  - real account creation/login/recovery is deferred to M7+;
  - M6 may have only a lightweight local profile/identity seam;
  - add/start chat should use generic identifiers/contact codes, not account-ID product language;
  - QR/link sharing should be planned for the profile/share task.

## Mechanically Known Successful Actions
- M5 closeout gates passed.
- M6 task shells exist for local contacts, conversation list, contacts UI, and add/start chat by identifier.

## Confirmed Completed Work
- Task shell created after the project owner agreed profile/share should include link + QR rather than copy-only.
- 2026-05-16: M6-005 add/start chat by identifier completed; M6-006 implementation agent started.
- 2026-05-16: Implemented a shared-core `ContactSharePayload`/`LocalContactShare` seam with versioned JSON payloads and `sigrelay://contact?payload=<base64url-json>` links. The payload stores an `identifiers` array with `{kind, value, label}` entries so future identifier kinds are preserved.
- 2026-05-16: Added a home profile/share action and screen showing the current profile label, contact code, share link, share payload, copy affordances, and a QR code encoding the same share link via `qr_flutter`.
- 2026-05-16: Added tests for payload/link generation, future identifier-kind shape, profile/share screen reachability, visible code/link/payload/QR/copy affordances, and absence of login/registration/account-discovery wording. Verified shared-core tests/analyze, Flutter widget/full tests/analyze, and `git diff --check`.

## Uncertain / Pending Work
- OS share sheet integration remains deferred; this slice intentionally provides copyable code/link/payload and QR only.
- External deep-link handling/scanning is not implemented; M6-005 still owns manual paste/contact-code entry.
- Current contact code source remains the configured local account-id-backed identifier while preserving the generic identifier-kind payload seam.

## Exact Next Step
- Start M6-007 polish for “Not in contacts” first-contact UX, or run the development manager review over the M6-006 diff before moving on.

## Blockers / Questions
- None currently.

## Relevant Files
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `project/tasks/m6-002-add-local-contact-model.md`
- `project/tasks/m6-005-add-start-chat-by-identifier.md`
- `apps/flutter_app/lib/main.dart`
- `apps/flutter_app/test/widget_test.dart`

## Required Starting Context
- `project/tasks/m6-001-define-usable-messenger-basics.md`
- `docs/deferred-decisions.md`

## External Lookup Policy
- `official-docs-only` for QR/share/deep-link package APIs if needed.

## Review Notes
- Do not frame this as account registration/login.
- Treat the shared value as a contact identifier/share payload, not authoritative identity proof.
- The QR code and link must preserve future identifier-kind extensibility.

## Completion Criteria
- Profile/share screen exists.
- Current contact identifier/contact code is visible and copyable.
- Shareable link/payload is generated and displayed.
- QR code is generated for the same payload/link.
- Copy/link/QR tests pass.
- UI copy avoids real-login/account-registration implications.

## Handoff / Recovery Notes
- This task complements M6-005. M6-005 consumes/starts chat from identifiers; M6-006 exposes the user’s own identifier as copy/link/QR.
