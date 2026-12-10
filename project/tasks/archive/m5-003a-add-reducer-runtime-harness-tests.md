# M5-003A — Add reducer runtime harness/tests for message requests

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** coding agent via the development manager
- **Branch:** task/m5-003a-add-reducer-runtime-harness-tests
- **Depends on:** M5-003
- **Unblocks:** M5-004
- **Created:** 2026-05-09
- **Updated:** 2026-05-09

## Goal
Harden M5-003 with reducer-level runtime-style tests before shared-core/app wiring starts.

M5-003 now has backend reducers and stronger source/pure-helper tests, but full reducer behavior is still mostly protected by source-contract inspection because the current SpacetimeDB module harness does not expose reducers as directly callable Node functions. M5-003A should make the critical reducer logic testable without spinning up a full live SpacetimeDB database.

## Scope
- Extract the core message-request reducer logic behind thin SpacetimeDB procedure wrappers where practical, for example:
  - submit request/message reducer core;
  - reply-to-request reducer core;
  - recipient action/listing helpers if needed.
- Add a small in-memory fake `tx/db` harness for the M5 message-request tables and any existing account/route/envelope tables needed by the tests.
- Add behavior-oriented runtime tests for:
  - valid pending visible target returns sender-safe `submitted` and creates one recipient thread;
  - repeated pre-acceptance sends append to the same thread;
  - nonexistent, unavailable/no-bootstrap, request-disabled, deleted-local, blocked-private, privately-allowed, and established paths preserve sender-safe response shapes;
  - Alice-scoped burst/sustained limits are applied before recipient resolution;
  - Bob can list/retrieve accepted visible request messages according to policy;
  - `replyToMessageRequest` stores Bob's first encrypted reply envelope and establishes the relationship route.
- Keep public/app-facing response assertions free of raw endpoint IDs.
- Keep the test harness local to backend tests unless a cleaner repo-wide testing seam naturally falls out.

## Out of Scope
- Live SpacetimeDB integration harness or temp database orchestration. That belongs in validation/M5-008 or a reusable future backend integration-test task.
- Shared-core/app wiring; that is M5-004.
- Crypto design/implementation beyond placeholder encrypted envelopes already in the backend contract.
- Product/architecture redefinition.

## Validation
- `cd backend/spacetimedb/module && npm test`
- `cd backend/spacetimedb/module && npm run typecheck`
- `cd backend/spacetimedb/module && npm run build`
- `git diff --check`

## Completion Criteria
- Critical M5 message-request reducer behavior has runtime-style tests rather than only source-shape tests.
- SpacetimeDB procedure wrappers remain thin and behavior stays aligned with `docs/message-request-state-api-contract.md`.
- M5-004 can start with higher confidence that the backend API behavior is not merely syntactically plausible.
- Any remaining harness limitations are documented honestly.

## Completion Notes
- Extracted thin reducer-core seams for submit, Bob list/message retrieval, and reply-to-request while leaving SpacetimeDB procedure wrappers responsible for schema/argument normalization.
- Added `test/m5_message_request_runtime_test.mjs`, an in-memory reducer harness that executes the transpiled backend module with fake SpacetimeDB schema/table bindings and fake table accessors for the M5 request path.
- Runtime coverage now exercises visible pending delivery, repeated pre-acceptance appends, sender-safe shapes across private recipient classes, pre-resolution burst/sustained limits, Bob list/retrieve behavior, and first reply route establishment/envelope storage.
- Harness limitation: this is still an in-process reducer harness, not a live SpacetimeDB/temp database integration test; auto-increment, table indexes, and transaction semantics are approximated only where these reducer tests need them.
