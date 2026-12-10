# M5-002 — Define message-request state/API contract

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m5-002-define-message-request-state-api-contract
- **Depends on:** M5-001
- **Unblocks:** M5-003, M5-004
- **Created:** 2026-05-09
- **Updated:** 2026-05-09

## Goal
Turn the M5-001 redev decisions into a precise backend/shared-core/app contract for private message requests. Completed in `docs/message-request-state-api-contract.md`.

## Scope
- Define request/conversation states for:
  - sender-side ambiguous first-contact conversation shell;
  - recipient-side pending inbound request;
  - private add-to-contacts/allow;
  - reply-established route;
  - delete-chat local dismissal;
  - block/private denial;
  - nonexistent/unavailable/request-disabled/sink paths.
- Define API/reducer request and response shapes.
- Define sender-visible acknowledgement and rate-limit response shapes.
- Define phase-invariant sender-visible limit semantics.
- Define configurable M5 defaults:
  - plaintext body cap: 16 KB/message;
  - burst send limit: 20 messages/minute/sender;
  - sustained send limit: 100 messages/hour/sender;
  - pending request retention: 7 days;
  - no hard request-thread message count cap.
- Define test override hooks for cheap deterministic limit tests.
- Update `docs/deferred-decisions.md` with the M5 decision/retargeting for the first-contact anti-enumeration P0.

## Required Decisions From M5-001
- Alice must not see explicit pending-for-Bob state.
- Bob-side product actions are reply/send first message, add-to-contacts/allow, delete chat, and block.
- Add-to-contacts/allow is private and does not notify Alice.
- Delete chat is local dismissal; block prevents future messages privately.
- Accepted messages remain visible/retrievable to Bob according to Bob's own policy.
- Rate limits are Alice-scoped/global and must not reveal Bob state.

## Out of Scope
- Implementing backend reducers or UI.
- Designing encrypted request-message crypto; that is M5-006.
- Full production anti-abuse scoring/moderation.

## Validation
- Documentation is internally consistent with M5-001 and `docs/validation/m5-private-message-requests.md`.
- `git diff --check` passes.

## Completion Criteria
- Message-request state/API/privacy matrix is documented in `docs/message-request-state-api-contract.md`.
- All sender-visible response shapes are explicitly non-enumerating.
- Limit config/default/test-override expectations are documented.
- `docs/deferred-decisions.md` no longer leaves first-contact anti-enumeration as an unresolved M5 P0.
- Board can move M5-003 to `ready`.
