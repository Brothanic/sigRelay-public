# M5-004 — Wire shared-core/app message-request state and minimal UX

## Metadata
- **Status:** ready
- **Autonomy Class:** 2
- **Owner:** coding agent via the development manager
- **Branch:** task/m5-004-wire-shared-core-app-message-request-ux
- **Depends on:** M5-002, M5-003, M5-003A
- **Unblocks:** M5-007, M5-008
- **Created:** 2026-05-09
- **Updated:** 2026-05-09

## Goal
Expose the M5 message-request contract in shared-core and Flutter with minimal usable validation UI.

## Scope
- Add shared-core models/state for:
  - ambiguous sender-side first-contact conversation shell;
  - recipient-side pending inbound request thread;
  - reply/send first message;
  - add-to-contacts/allow;
  - delete chat;
  - block;
  - sender-scoped rate-limit/try-later errors.
- Update app bridge/adapters to call M5 backend APIs from M5-003.
- Add minimal UI for Bob's inbound request surface and actions.
- Ensure Alice UI does not imply Bob exists, saw/decrypted/accepted, rejected, blocked, or has requests enabled.
- Keep established sends on relationship route + CRDH semantics.

## Product/Privacy Requirements
- Sender copy must be ambiguous: server-custody/request-sent/waiting-for-reply style only.
- No explicit "Bob has a pending request", "Bob received your request", or "waiting for Bob to accept" wording.
- Add-to-contacts/allow must not notify Alice or resolve her ambiguity by itself.
- Delete chat is local dismissal; block is private future-denial.

## Out of Scope
- Encrypted request-message crypto/body implementation; M5-007 owns it after M5-006.
- Polished visual design beyond validation usability.

## Validation
- `cd packages/shared_core && dart test`
- `cd apps/flutter_app && flutter analyze`
- `cd apps/flutter_app && flutter test`
- Widget tests for sender ambiguity and Bob actions.
- `git diff --check`

## Completion Criteria
- Shared-core/app state matches M5-002/M5-003.
- Minimal UI supports Bob-side request review and actions.
- Sender-side UI remains non-enumerating.
- Tests cover request UI and phase-invariant rate-limit display.


## Handoff Notes — 2026-05-09
- M5-003A added runtime-style reducer harness coverage for backend request submit/list/reply behavior. Use it as backend behavior context before wiring shared-core/app state.
- Keep M5-004 as minimal validation UX: wire state/actions and tests, but do not invent request-message crypto or polished product design.
- Treat `docs/message-request-state-api-contract.md` as the source of truth for sender ambiguity and Bob-side actions.

## Checkpoint — 2026-05-09

- **Status:** done
- Added shared-core M5 request DTOs/outcomes and coordinator methods for sender first-contact request submits, Bob inbound request listing, reply, allow, delete, and block.
- Wired Flutter HTTP bridge methods to M5 backend reducers and added minimal request-validation UI:
  - sender shell shows ambiguous server-custody copy only;
  - Bob request panel exposes Reply, Add to contacts, Delete chat, and Block.
- Added automated coverage for sender ambiguity, phase-invariant try-later display, and Bob-side actions.

Validation passed:

```bash
cd packages/shared_core && dart test
cd apps/flutter_app && flutter analyze
cd apps/flutter_app && flutter test
git diff --check
```

Notes:
- Request-message body crypto/decrypt UI remains intentionally placeholder/plain validation payload; M5-007 owns encrypted request-message bodies after M5-006.
- Sender shell copy avoids Bob existence/receipt/acceptance/block/request-policy claims.
