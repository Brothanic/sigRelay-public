# M7-009A — Persist regenerate pending retry state and live-smoke HTTP path

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager redev, then development manager and implementation worker
- **Branch:** task/m7-009a-persist-regenerate-pending-retry-live-smoke
- **Depends on:** M7-009
- **Unblocks:** M7-012 confidence / production-like regenerate claims
- **Multi-Agent:** optional
- **Created:** 2026-05-24
- **Updated:** 2026-05-26

## Why This Task Exists
M7-009 implemented the signed backend regenerate mutation and a real Flutter owner-call path. Acceptance review found no commit-blocking issues, but identified two follow-up hardening gaps: exact replay persistence for response-lost regenerate attempts and live published SpacetimeDB HTTP smoke coverage.

The project owner flagged that replay semantics need proper thought: exact retry should only acknowledge the original device's already-applied mutation after response loss, not become a replay channel that reveals alias lifecycle or sensitive regenerated contact-code material.

## Scope
- First perform a project owner and the development manager redev gate before implementation, explicitly deciding the acceptable replay/privacy semantics.
- Persist enough pending signed regenerate mutation state locally to replay the exact same signed payload after backend success but response/local persistence loss, only if the redev gate approves that design.
- Ensure retry recovery does not generate a fresh client mutation id/counter when the correct behavior is exact duplicate idempotency.
- Run and record a live published SpacetimeDB HTTP smoke for `regenerate_default_alias`, including the snake_case envelope/procedure path.
- Add focused tests for pending retry/recovery behavior where practical.

## Out of Scope
- Login, recovery, multi-device, controller pairing, account deletion, or rich multi-alias management.
- Replacing the M7 single-device account-control authority model.
- Production environment-binding/config design beyond documenting the current dev-local environment id.

## Current Plan
1. Hold a project owner and the development manager redev gate on replay threat model, stored response sensitivity, expiry/pruning, local persistence boundaries, inspector/log exposure, and live-smoke safety.
2. If approved, add persisted pending-regenerate mutation state tied to the local current account/account-control key.
3. Reuse the exact signed envelope for response-lost retry until success is durably persisted or a final non-retryable failure is recorded.
4. Live-smoke the published SpacetimeDB HTTP procedure path and record evidence.

## Multi-Agent Plan
- **Disposition:** optional
- **Why:** Retry durability touches local persistence and account-control semantics; a short implementation plus adversarial review would be useful.
- **Suggested agents:**
  - Implementation agent for local pending mutation persistence and smoke script/notes.
  - Review agent for replay/idempotency/counter-state edge cases if the diff is non-trivial.
- **Reconciliation:** the development manager verifies gates, task/board state, and validation notes before commit.

## Last Confirmed Checkpoint
- M7-009 implemented signed backend regenerate, Flutter owner-call wiring, local alias/counter persistence after success, and tests.
- Combined acceptance review returned `accept-with-follow-up` with no must-fix blockers before committing M7-009.

## Mechanically Known Successful Actions
- Backend M7-009 gates passed: `npm run typecheck`, `npm test`, `npm run build`.
- Flutter/shared-core M7-009 gates passed: `flutter analyze`, full `flutter test`, shared-core `dart test`.

## Confirmed Completed Work
- Task created as a follow-up tracker during M7-009 closeout.
- 2026-05-26: the project owner and the development manager redev gate completed and recorded below. Accepted exact signed-command retry semantics, last-receipt-only backend duplicate response, sensitive local pending envelope handling, strict redaction, and dev-local redacted live-smoke policy.
- 2026-05-26: Multi-agent plan/review/implementation/review workflow completed for the local pending-regenerate retry slice. Implementation stores typed pending regenerate state in `current-account.json` schema v2, loads schema v1 as no pending, persists the exact signed envelope before send, reuses compatible pending attempts, validates duplicate responses, and atomically clears only matching pending attempts with alias/counter save.
- 2026-05-26: Agent4 found a reset/final-save race in the first implementation. The development manager patched the store contract with serialized conditional `updateCurrentAccount(...)` and routed pending creation/final success fallback through it so Reset local account/account replacement cannot be overwritten by stale regenerate saves.
- 2026-05-26: the development manager resolved the live-smoke publish blocker. Root cause was `accountControlState.keyId` declaring both a manual `key_id_idx` index and `t.string().unique()`, which generated a duplicate SpacetimeDB 2.1.0 index. The schema now keeps the manual index and enforces key id uniqueness in the provisioning transaction. A second runtime-only blocker (`btoa` unavailable inside the SpacetimeDB JS module runtime) was fixed by replacing `atob`/`btoa` base64url helpers with local Uint8Array codecs.
- 2026-05-26: Live published SpacetimeDB HTTP smoke completed with redacted evidence for `regenerate_default_alias`, including exact duplicate envelope replay returning a stable duplicate response without a second rotation.
- 2026-05-26: Second adversarial final review returned `accept-with-follow-up` and no must-fix findings. The development manager handled the main follow-up immediately: regenerate now treats backend success without durable local persistence as a failure, preventing reset-during-inflight from surfacing an unsaved returned contact code in UI. Added a same-screen reset/regenerate regression test.

## Uncertain / Pending Work
- None currently known.

## Exact Next Step
- Commit the completed validation-passing task changes.

## Blockers / Questions
- None currently known.

## Relevant Files
- `apps/flutter_app/lib/src/account/contact_code_regeneration.dart`
- `apps/flutter_app/lib/src/local/local_current_account_store.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `packages/shared_core/lib/src/account/ports.dart`
- `backend/spacetimedb/module/src/index.ts`

## Required Starting Context
- `project/tasks/m7-009-implement-regenerate-contact-code.md`
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-backend-provisioning-alias-resolver-contract.md`

## External Lookup Policy
- `official-docs-only` for framework/library APIs.
- `none` for product/privacy decisions unless the project owner explicitly asks for research.

## Review Notes
- Backend idempotency already stores last signed-payload digest/response; the missing piece is client durability for exact retry after response loss.
- Do not turn `clientMutationId` or pending mutation state into recovery, login, mutation history, or queryable account authority.
- Retain M7 alias privacy: no lifecycle/tombstone/sink vocabulary in sender/safe-inspector/public surfaces.

## Completion Criteria
- The project owner and the development manager redev gate is recorded with explicit replay/privacy decisions.
- Pending regenerate retry state can replay the exact same signed payload after response loss, if that remains the chosen design.
- Local alias/counter persistence remains atomic from the app's success-claim point of view.
- Live published SpacetimeDB HTTP regenerate smoke is recorded, or an exact environment blocker is documented.
- Relevant tests/gates pass and are recorded.

## Validation Log
- 2026-05-26: `dart test` in `packages/shared_core` — passed, 34 tests.
- 2026-05-26: `flutter test test/widget_test.dart --plain-name "regenerate"` in `apps/flutter_app` — passed, 6 targeted regenerate/current-account tests before second-review follow-up.
- 2026-05-26: `flutter analyze` in `apps/flutter_app` — passed, no issues.
- 2026-05-26: `git diff --check` at repo root — passed.
- 2026-05-26: Full `flutter test` in `apps/flutter_app` — passed, 115 tests before second-review follow-up; passed 116 tests after adding the reset-during-regenerate UI regression.
- 2026-05-26: Backend module gates after publishability/runtime fixes — `npm test` passed 44 tests, `npm run typecheck` passed, `npm run build` passed.
- 2026-05-26: Live published SpacetimeDB HTTP smoke for `regenerate_default_alias` — passed against a clean local in-memory SpacetimeDB 2.1.0 server on loopback `127.0.0.1:3001` with database `sigrelay-m7-009a-smoke`. Publish command succeeded after the backend fixes: `spacetime publish -s http://127.0.0.1:3001 -p backend/spacetimedb/module --delete-data=always --yes`. Redacted smoke result: `provisionStatus=created`, `firstRegenerateStatus=regenerated`, `duplicateReplayStatus=regenerated`, `appliedCounterStable=true`, `duplicateResponseStable=true`, endpoint `/v1/database/<db>/call/regenerate_default_alias`. No contact-code tokens, envelopes, signatures, mutation ids, counters, response JSON, account ids, or alias lifecycle data were recorded.
- 2026-05-26: Second-review follow-up gates — `flutter test test/widget_test.dart --plain-name "regenerate"` passed 7 targeted regenerate/current-account tests, `flutter analyze` passed, and `git diff --check` passed.

## Handoff / Recovery Notes
- Local and backend gates plus live published HTTP smoke are passing. Ready to commit.

## Redev Gate Notes
- Required before implementation.
- Must cover: replay attacker model, whether duplicate response returns regenerated alias, retention/expiry/pruning of stored duplicate responses, local pending-envelope sensitivity, logging/inspector redaction, live-smoke handling, and why the design does not reveal alias lifecycle/private recipient state.

### 2026-05-26 Project owner and the development manager redev decision

Accepted direction: account-control mutations that can apply backend state before the client durably records the result need exact signed-command retry semantics. For M7-009A, `regenerateDefaultAlias` should persist the exact pending signed envelope locally before sending, then retry that exact envelope until the client has either durably saved the successful result or reached a final non-retryable failure.

Reasoning:
- The account-control counter is replay protection. It prevents old or same-counter-different-payload commands from applying after the backend has accepted a mutation.
- If the backend successfully regenerates the contact code but the response is lost before local persistence, the current client cannot recover because it creates a fresh same-counter payload with a different digest and the backend correctly rejects it as an already-used counter.
- Exact duplicate replay of the last accepted signed payload is the right recovery path: the backend returns the stored response without reapplying the mutation, without advancing the counter, and without generating another alias.
- A third party replaying the exact command has no additional mutation effect. The remaining risk is response disclosure: if an attacker steals the signed pending envelope and can call the owner mutation API/read the response, they may learn the regenerated contact code. This is acceptable for M7 only because the pending envelope is treated as sensitive local account-control state, transport is encrypted outside explicit dev mode, and the response is not queryable by public/sender-facing routes.

Implementation decisions:
- Persist pending regenerate state before network send, tied to the local current account/account-control key.
- Pending state must include enough information to resend the exact same signed envelope and validate the returned `accountId`, `appliedCounter`, and `clientMutationId`.
- Do not generate a new `clientMutationId`, counter, signature, or expected-alias payload while a compatible pending regenerate attempt exists.
- On exact duplicate success, save the returned `defaultAliasToken` and `appliedCounter` atomically from the app success-claim point of view, then clear pending state.
- Final success persistence must reload the latest current-account state and clear only the matching pending attempt. It must not blindly save stale UI state.
- If Reset local account or account replacement happens while regenerate is in flight, the final save must abort rather than resurrecting the old account/local state.
- Local account-control mutation persistence must be serialized/single-flight enough that concurrent regenerate attempts cannot clobber pending/final state.
- Pending compatibility must be strict before reuse: account id, environment id, key id, algorithm/signature algorithm, counter, client mutation id, expected current alias, and stored envelope metadata must match the loaded current account and runtime expectations.
- Reset local account must wipe pending regenerate state with other account-control/private local state.
- Backend duplicate response may include the regenerated alias only for the exact last signed-payload digest at the last applied counter. It must not become mutation history, login/recovery, alias lifecycle lookup, or a queryable receipt by `clientMutationId`, account id alone, alias, or sender-visible API.
- Backend M7 retention remains "last applied account-control receipt only"; no separate historical receipt table is approved.
- Normal logs, safe inspector surfaces, sender-facing APIs, public/client-readable tables, debug IPC/error strings, and validation notes must not expose contact-code tokens, signed envelopes, signatures, client mutation ids, counters, stored response JSON, sink/real classification, or alias lifecycle labels. Dev validation may record redacted success/failure evidence only.
- Transport/backend errors crossing UI/debug boundaries must be sanitized; do not forward raw HTTP response bodies if they could contain request/response material.
- Live smoke should use a dev-local/test account and record redacted evidence for the published `regenerate_default_alias` HTTP procedure path.

Future note: this is a general account-control pattern, not a regenerate-only trick. Future control mutations that apply backend state and return owner-needed state should use the same persisted exact-command/idempotent-response shape unless a later redev explicitly replaces it.
