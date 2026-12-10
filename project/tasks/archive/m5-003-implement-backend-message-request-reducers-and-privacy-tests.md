# M5-003 — Implement backend message-request reducers and privacy tests

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** coding agent via the development manager
- **Branch:** task/m5-003-implement-backend-message-request-reducers-and-privacy-tests
- **Depends on:** M5-002
- **Unblocks:** M5-004, M5-007
- **Created:** 2026-05-09
- **Updated:** 2026-05-09
- **Completed:** 2026-05-09

## Goal
Implement the backend side of the M5 message-request contract and prove the privacy response shapes with focused tests.

## Scope
- Add backend state/reducers/API behavior for:
  - inbound request listing for recipient;
  - sender-side ambiguous request/conversation custody acknowledgement;
  - reply/send first message establishing the relationship/session route;
  - add-to-contacts/allow as private authorization without notifying sender;
  - delete-chat as recipient-local dismissal;
  - block as private denial/sink behavior;
  - request-disabled, unavailable, nonexistent, and sink/dead-letter paths.
- Implement configurable limit defaults and low-value test overrides.
- Enforce Alice-scoped/global rate limits with phase-invariant sender-visible response shape.
- Add backend privacy contract tests comparing response shapes across recipient states.
- Ensure accepted messages remain visible/retrievable to Bob according to Bob's policy.

## Privacy Requirements
- No sender-visible account-existence, request-policy, block, delete-chat, bootstrap-availability, private-allow, or established-state oracle.
- No raw endpoint ID exposure in public/client-readable request state.
- Rate-limit responses may tell Alice she is rate limited, but must not depend on Bob's state.

## Out of Scope
- Encrypted request-message body crypto implementation; that lands after M5-006 in M5-007.
- Flutter/shared-core UI wiring; that is M5-004.
- Endpoint/device naming cleanup beyond backend request surfaces; that is M5-005.

## Validation
- `cd backend/spacetimedb/module && npm test`
- `cd backend/spacetimedb/module && npm run typecheck`
- `cd backend/spacetimedb/module && npm run build`
- `git diff --check`

## Completion Criteria
- Backend reducers/API behavior match M5-002.
- Contract tests cover valid, nonexistent, unavailable/no-bootstrap, request-disabled, delete-chat, private-allow, established, and blocked paths.
- Limit tests use low override values and verify phase-invariant sender-visible responses.
- Task and board state are updated honestly.


## Completion Notes — 2026-05-09
- Added backend M5 message-request state, private storage, sink/dead-letter path, recipient listing/message retrieval, Bob local actions, reply establishment, and test-only policy/limit configuration reducers.
- Added focused backend contract tests for sender response shape privacy, raw endpoint non-exposure, sender/global limits before recipient resolution, private recipient-state collapse, Bob-local actions, and Bob retrieval of accepted visible request messages.
- Manager review follow-up fixed the limit model to explicit 20/min burst + 100/hour sustained per-sender windows with low-value override tests, and made `replyToMessageRequest` send/store Bob's first established encrypted reply envelope while establishing the route.
- Added behavior-oriented sender-limit helper tests in the current Node harness; full reducer runtime tests remain constrained by the SpacetimeDB module harness.
- Validation run: `npm test`, `npm run typecheck`, `npm run build`, and `git diff --check` all pass.

## Completion Notes — focused review patch 2026-05-09
- Tightened M5 backend request limits to the contract defaults/override shape: 16 KiB plaintext cap, 20/minute burst per sender, 100/hour sustained per sender, and 7-day pending retention. Removed the draft global burst counter from the M5 request limiter.
- Added behavior-oriented Node tests for the extracted pure sender-limit helper, including burst reset, sustained window throttling, retry-after calculation, and oversize rejection without counter mutation. Full reducer runtime tests remain limited by the current SpacetimeDB module harness not exposing reducers as directly importable/callable Node functions, so the rest of this suite continues to use strengthened source-contract tests.
- Updated `replyToMessageRequest` to require Bob's first reply envelope/client message id, establish the route, store the reciprocal ciphertext envelope plus private route metadata, and return an established receipt/route outcome.
- Validation run for this patch: `npm test`, `npm run typecheck`, `npm run build`, and `git diff --check` all pass.
