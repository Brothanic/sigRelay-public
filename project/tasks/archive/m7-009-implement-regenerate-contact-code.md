# M7-009 — Implement Regenerate contact code

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m7-009-implement-regenerate-contact-code
- **Depends on:** M7-004, M7-005, M7-006, M7-008
- **Unblocks:** M7-010, M7-012
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-24

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Implement authenticated Regenerate contact code mutation.
- Create fresh default alias and remove old alias from active resolution atomically.
- Ensure old alias attempts sink with normal one-checkmark/backend-custody behavior.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Implement authenticated Regenerate contact code mutation.
2. Create fresh default alias and remove old alias from active resolution atomically.
3. Ensure old alias attempts sink with normal one-checkmark/backend-custody behavior.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Account-control mutation and alias sink semantics; implementation plus security/privacy review.
- **Suggested agents:**
  - Implementation/design agent: inspect the relevant files, propose or apply the narrow slice, and report changed files plus gates.
  - Review agent when disposition is optional/required: adversarially check privacy/security contract fit, especially oracle/status/timing leakage and authority boundaries.
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion.

## Last Confirmed Checkpoint
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- 2026-05-24: M7-009 started on branch `task/m7-009-implement-regenerate-contact-code`. Manager preflight confirmed dependencies M7-004/M7-005/M7-006/M7-008 are done and the implementation must follow `docs/m7-account-control-signing-counter-contract.md` plus active-alias serving-set privacy rules.
- 2026-05-24: Added backend `regenerateDefaultAlias` procedure with strict M7 account-control envelope fields, canonical payload signing input, Ed25519 verification, base64url signature/verifier bounds, environment/account/key/algorithm/operation binding, exact-next counter enforcement, exact duplicate idempotency via stored digest/response JSON, same-counter/different-payload rejection, and atomic active-alias/default-alias/replay-state update.
- 2026-05-24: Added backend runtime coverage for valid regeneration, old alias active-set miss behavior, duplicate retry, same-counter different payload, stale/future counters, bad signature, wrong environment/key/operation, stale alias precondition, and no counter advance on failure. Added `@noble/ed25519` + `@noble/hashes` for real local Ed25519/SHA verification rather than fake signatures. Updated runtime VM harnesses to load bundled crypto deps.
- 2026-05-24: Added Flutter/shared-core owner-call wiring for Regenerate contact code: a regenerate service port/result, HTTP bridge call to `regenerate_default_alias`, Dart Ed25519 signing via `cryptography`, canonical payload JSON builder matching the backend domain-separated signed bytes, account settings success/failure/in-progress UX, and local current-account alias/counter persistence before success copy. The default runtime only installs the real service for explicit SpacetimeDB M2/M4/M5 HTTP runtime with URI/database config; dev placeholder/local demo accounts remain honestly unavailable rather than faking codes.

## Uncertain / Pending Work
- No task-blocking implementation work remains for M7-009.
- Follow-up M7-009A tracks pending response-lost retry persistence: the backend duplicate-idempotency path exists, but the client currently generates a fresh mutation id/counter attempt per tap and does not persist an in-flight signed request for exact replay after app/network loss.
- Follow-up M7-009A / M7 validation should run a real published SpacetimeDB HTTP smoke for `regenerate_default_alias`; this slice covered bridge mapping with a focused HTTP test plus backend runtime gates.
- The environment id remains explicit dev-local constant `sigrelay-local-dev-m7` until production environment binding/config is designed.

## Exact Next Step
- Proceed to M7-010 debug inspector onboarding validation support.
- Pick up M7-009A when retry durability/live-smoke hardening is needed before final M7 validation or production-like runtime claims.

## Blockers / Questions
- None for M7-009 closeout.
- Pending retry persistence and live published-module smoke are tracked in M7-009A rather than blocking this backend + owner-call implementation checkpoint.

## Relevant Files
- `backend/spacetimedb, packages/shared_core, apps/flutter_app`

## Required Starting Context
- `project/board.md`
- `docs/deferred-decisions.md`
- `docs/identifier-privacy-model.md`
- `docs/contact-share-links.md`

## External Lookup Policy
- `official-docs-only` for framework/library APIs.
- `none` for product/privacy decisions unless the project owner explicitly asks for research.

## Review Notes
M7 redev agreed the milestone shape:
- generated single-device accounts only; no phone/email/username/password/recovery/multi-device login;
- one provisioning operation creates account, current device/endpoint, request-inbox material, default alias, and local current-account state shape;
- shared contact codes/links/QRs use opaque generated contact aliases, not raw account IDs;
- alias import is local-only; alias resolution happens at send time and returns a target rather than a status/verdict;
- inactive/unknown aliases fall through to the same generic sink behavior as nonexistent/unavailable/private-denial targets;
- Reset local account is local-only and leaves account-local state equivalent to a fresh install;
- Regenerate contact code creates a new default alias and old aliases stop resolving without notifying senders;
- profile/display labels are local-only unless explicitly included in a shared payload;
- client-server transport should require HTTPS/WSS outside explicit local/dev mode.

## Completion Criteria
- Task-specific contract or implementation is complete.
- Privacy/security semantics match M7 redev decisions.
- Relevant tests/docs are updated.
- Smallest meaningful gates pass and are recorded here.
- Board row is updated with completion status and next step.

## Validation Log
- 2026-05-24: Combined adversarial acceptance review returned `accept-with-follow-up`; no must-fix blockers before commit. Follow-ups: persisted pending retry state, live published SpacetimeDB HTTP smoke, and later stricter raw payload duplicate/unknown-field hardening.
- 2026-05-24: `npm run typecheck` in `backend/spacetimedb/module` — passed.
- 2026-05-24: `npm test` in `backend/spacetimedb/module` — passed, 43 tests.
- 2026-05-24: `npm run build` in `backend/spacetimedb/module` — passed (`spacetime build`; CLI noted v2.2.0 available while current is v2.1.0).
- 2026-05-24: `flutter pub get` in `apps/flutter_app` — passed; added `cryptography` dependency.
- 2026-05-24: `flutter test test/widget_test.dart test/spacetimedb_http_bridge_test.dart` in `apps/flutter_app` — passed, 66 tests.
- 2026-05-24: `flutter analyze` in `apps/flutter_app` — passed, no issues.
- 2026-05-24: `dart test` in `packages/shared_core` — passed, 34 tests.
- 2026-05-24: `flutter test` in `apps/flutter_app` — passed, 104 tests.
- 2026-05-24: `git diff --check` at repo root — passed.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.
