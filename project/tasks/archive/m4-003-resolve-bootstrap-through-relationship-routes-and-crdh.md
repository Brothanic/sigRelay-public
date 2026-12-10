# M4-003 — Resolve bootstrap through relationship routes and CRDH

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** coding agent via the development manager
- **Branch:** task/m4-003-resolve-bootstrap-through-relationship-routes-and-crdh
- **Depends on:** M4-002
- **Unblocks:** M4-004, M4-005, M4-006
- **Created:** 2026-05-06
- **Updated:** 2026-05-07

## Why This Task Exists
- Clients should no longer receive raw endpoint IDs during bootstrap. Bootstrap should return scoped CRDH-backed protocol addressing and public bootstrap material.
- First-contact must not become an account-existence or bootstrap-availability oracle. Pending request submission remains required, but this repair keeps it out of the CRDH/bootstrap material response path.

## Scope
- Add backend bootstrap procedures that resolve authorized/established DM intent into relationship route + recipient CRDH + public bootstrap bundle.
- Do not return CRDH/bootstrap material for arbitrary first-contact account probes.
- Return CRDH and public bootstrap material, not raw endpoint IDs.
- Preserve one-time prekey lookup semantics without consuming on bootstrap.

## Out of Scope
- No full message request UI.
- No first-contact request submission procedure in this slice; that must use indistinguishable accepted/pending semantics in M4-004/M4-005/M4-007 or a follow-up task.
- No read/delivery receipts.
- No CRDH-only send submission yet; that is M4-004.

## Current Plan
1. Build on M4-002 schema.
2. Add/adjust backend bootstrap reducers and DTOs.
3. Update docs/tests to show CRDH returned as client-facing protocol address.
4. Validate backend build and narrow bootstrap behavior.

## Last Confirmed Checkpoint
- M4-001 redev confirmed the private addressing/contact bootstrap direction: CRDH, relationship routes, protocol lineage, one-checkmark send acknowledgement, pending first-contact, and CRDH-only send routing.

## Mechanically Known Successful Actions
- 2026-05-07: the development manager marked this task in-progress after M4-002 landed and prepared a narrow coding agent handoff using a GPT-family model with high reasoning.
- 2026-05-07: coding agent added the backend `resolveDirectMessageBootstrap` M4 procedure and `DirectMessageBootstrapBundle` response shape.
- 2026-05-07: `./node_modules/.bin/tsc --noEmit` passed from `backend/spacetimedb/module/`.
- 2026-05-07: `npm run build` passed from `backend/spacetimedb/module/`.

## Confirmed Completed Work
- Task definition created from the M4-001 confirmed design.
- Added a new M4 backend bootstrap path that resolves direct-message intent from sender/recipient account IDs through the canonical relationship route and sender-scoped recipient CRDH.
- The new M4 response includes sender/recipient account IDs, relationship route ID/state, recipient `ContactRouteDeviceHandle`, and public protocol bootstrap material.
- The new M4 response does not include raw recipient `endpointId`; endpoint remains private backend routing state behind the CRDH mapping.
- The repaired M4 bootstrap path only returns CRDH/bootstrap for an already-established canonical direct-message route.
- Arbitrary first-contact bootstrap no longer creates a pending route, upserts a CRDH, or returns public bootstrap material merely because the probed recipient account exists and has bootstrap material.
- Revoked, blocked, local-reset, local-deleted, pending, missing-route, missing-endpoint, and same-account cases all collapse to the same generic direct-message bootstrap unavailable error from this procedure.
- Established-route bootstrap reuses existing established route state and returns/updates the sender-scoped CRDH with current public bootstrap material.
- One-time prekey lookup remains non-consuming during bootstrap.

## Uncertain / Pending Work
- First-contact request submission remains deferred. It still needs an indistinguishable pending/accepted-style external shape and must not expose recipient existence, request policy, block state, or bootstrap availability.
- Client/shared-core route abstraction updates remain deferred to M4-006.

## Exact Next Step
- The development manager/the project owner should verify the repaired privacy semantics, then continue to M4-004/M4-005 for CRDH-only send routing and safe first-contact request lifecycle work.

## Blockers / Questions
- None for M4-003 after the repair validation pass.
- Validation environment note: avoid `npm exec` inside the agent sandbox; use `npm run typecheck` and `npm run build` from `backend/spacetimedb/module/`.

## Relevant Files
- `backend/spacetimedb/module/src/index.ts`
- `backend/spacetimedb/README.md`
- `packages/shared_core/lib/src/protocol/models.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`

## Required Starting Context
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- M4-002 task file and resulting schema docs

## External Lookup Policy
- `none`

## Review Notes
- Preserve backend-as-coordination-only: no plaintext, no private protocol state, no backend-owned trust decisions.
- Do not expose raw endpoint IDs in client-readable/public views.


## Completion Criteria
- Bootstrap response hides raw endpoint IDs.
- Arbitrary first-contact bootstrap does not return CRDH/bootstrap material only for existing/reachable recipients and does not create a success-vs-failure oracle in this M4 procedure.
- Existing established-contact bootstrap can return established CRDH/bootstrap.
- Deferred first-contact request semantics are recorded honestly and not overclaimed as complete anti-enumeration.
- Backend validation passes.

## Handoff / Recovery Notes
- Start by reading M4-001 confirmed decisions, the M4-002 task file, and current backend schema. Keep changes narrow enough for review and run the smallest meaningful validation before marking complete.
- Agent landing rule: do not mark this task `done` unless validation passes and raw endpoint IDs are not newly exposed in client-readable/public bootstrap responses. If validation cannot run, leave it in-progress or blocked-on-validation with exact command output.
- 2026-05-07 coding agent validation:
- `npm exec -- tsc --noEmit` from `backend/spacetimedb/module/`: failed before TypeScript diagnostics with `ERROR: SecItemCopyMatching failed -50`.
- `npm_config_cache=/private/tmp/sigrelay-npm-cache npm exec -- tsc --noEmit` from `backend/spacetimedb/module/`: same `ERROR: SecItemCopyMatching failed -50`.
- `npm exec --offline -- tsc --noEmit` from `backend/spacetimedb/module/`: same `ERROR: SecItemCopyMatching failed -50`.
- `./node_modules/.bin/tsc --noEmit` from `backend/spacetimedb/module/`: passed.
- `npm run build` from `backend/spacetimedb/module/`: passed; `spacetime build` finished successfully on local SpacetimeDB CLI 2.1.0.
- `git diff --check` from repo root: passed.
- The required completion notification failed because the local keychain lookup could not provide the notification credential. The implementation and validation results were recorded in the task and board.
- 2026-05-07 the development manager validation after adding `typecheck` script:
- `npm run typecheck` from `backend/spacetimedb/module/`: passed.
- `npm run build` from `backend/spacetimedb/module/`: passed.
- `git diff --check`: passed.
- 2026-05-07 anti-enumeration repair:
- Changed `resolveDirectMessageBootstrap` to require an existing canonical direct-message route in `established` state before returning recipient CRDH/bootstrap material.
- The procedure no longer creates pending first-contact relationship routes or CRDH mappings during bootstrap resolution.
- First-contact request submission is deferred to a later slice that can provide indistinguishable accepted/pending semantics without making bootstrap availability observable.
- Repair validation:
- `npm run typecheck` from `backend/spacetimedb/module/`: passed.
- `npm run build` from `backend/spacetimedb/module/`: passed.
- `git diff --check` from repo root: passed.
- The required completion notification failed because the local keychain lookup could not provide the notification credential. The implementation and validation results were recorded in the task and board.
