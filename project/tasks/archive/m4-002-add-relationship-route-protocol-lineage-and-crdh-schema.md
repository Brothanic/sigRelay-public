# M4-002 — Add relationship route, protocol lineage, and CRDH schema

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** coding agent via the development manager
- **Branch:** task/m4-002-add-relationship-route-protocol-lineage-and-crdh-schema
- **Depends on:** M4-001
- **Unblocks:** M4-003, M4-004, M4-005
- **Created:** 2026-05-06
- **Updated:** 2026-05-07

## Why This Task Exists
- M4 needs real backend/internal concepts for relationship routes, protocol lineages, and ContactRouteDeviceHandle mappings before higher-level private bootstrap/send behavior can be built safely.
- This task turns the agreed security/addressing model into private backend schema without yet rewiring the full client send path.

## Scope
- Add/adjust private backend tables for `relationshipRoute`, `protocolLineage`, and `contactRouteDeviceHandle`.
- Separate `endpointId` server routing state from `protocolLineageId` cryptographic continuity state.
- Represent CRDH as a high-entropy opaque random lookup token with private server-side mapping.
- Represent route state needed for pending, established, revoked/blocked, and local reset/deleted semantics.
- Add backend unit/static validation for the schema helpers where practical.

## Out of Scope
- No full first-contact UI.
- No delivery/read receipts.
- No multi-device fanout beyond schema seams.
- No migration compatibility promise beyond local dev data unless explicitly required.

## Current Plan
1. Inspect current backend SpacetimeDB schema and M2 endpoint/prekey tables.
2. Design the minimal private tables/indices for route, lineage, CRDH, and internal endpoint mapping.
3. Implement schema/types/helpers while keeping public tables/views free of raw endpoint IDs.
4. Run TypeScript and SpacetimeDB build validation.

## Last Confirmed Checkpoint
- M4-001 redev confirmed the private addressing/contact bootstrap direction: CRDH, relationship routes, protocol lineage, one-checkmark send acknowledgement, pending first-contact, and CRDH-only send routing.

## Mechanically Known Successful Actions
- Edited `backend/spacetimedb/module/src/index.ts` to add private `protocolLineage`, `relationshipRoute`, and `contactRouteDeviceHandle` schema plus internal synchronization helpers.
- Repair pass narrowed the new helper typing so relationship-route index scans are cast to explicit private row types instead of leaving `route` inferred as `unknown`.

## Confirmed Completed Work
- Added a private `protocolLineage` table and attached `protocolLineageId` to current `accountEndpoint` rows so protocol continuity is no longer only implicit in `endpointId`.
- Added a private canonical direct-message `relationshipRoute` table with route-state coverage for pending, established, revoked, blocked, local reset, and local deleted semantics.
- Added a private `contactRouteDeviceHandle` table that stores sender-scoped opaque CRDH tokens, authoritative relationship/lineage mapping, and internal resolved endpoint routing state.
- Hooked `ensureDirectConversation` and existing conversation validation into canonical route creation so current M2 direct-message flows automatically gain established-route state.
- Hooked `publishEndpointBootstrap` into lineage rollover and CRDH synchronization so endpoint replacement or identity-key continuity changes create a fresh protocol lineage and new CRDH mappings without exposing new public endpoint data.

## Uncertain / Pending Work
- M4 send/bootstrap procedures still expose raw `endpointId` because this task intentionally preserved current M2 behavior. M4-003 and M4-004 still need to switch client-facing bootstrap/send paths to relationship-route + CRDH resolution.
- Pending-first-contact concern: this schema slice still creates/updates canonical direct-message routes as `established` from existing M2 direct-conversation/envelope validation paths. That preserves current M2 behavior for this narrow task, but M4-003/M4-005 need to replace first-contact creation with pending-route semantics before this should be treated as the final M4 relationship lifecycle.

## Exact Next Step
- Continue with M4-003 to return CRDH-backed bootstrap material instead of raw endpoint IDs.

## Blockers / Questions
- None for this task after manager review.
- 2026-05-07 validation-environment note: local validation failures were caused by missing backend module dependencies rather than a persistent SpacetimeDB runtime issue. Running `npm install` in `backend/spacetimedb/module/` restored local `typescript` and `spacetimedb` package resolution.
- 2026-05-07 repair note: the `route`/relationship-route helper typing issue has been addressed in source, and both local validation gates now pass after dependencies are installed.
- 2026-05-07 manager-review note: accepted as the narrow M4-002 schema slice. It deliberately preserves M2 public bootstrap/send behavior and does not yet implement pending-first-contact lifecycle semantics; M4-003/M4-004/M4-005 must complete those behavior changes.

## Relevant Files
- `backend/spacetimedb/module/src/index.ts`
- `backend/spacetimedb/README.md`
- `backend/spacetimedb/docs/boundaries.md`
- `docs/architecture.md`
- `docs/identifier-privacy-model.md`

## Required Starting Context
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- `backend/spacetimedb/docs/boundaries.md`
- `docs/identifier-privacy-model.md`

## External Lookup Policy
- `none`

## Review Notes
- Preserve backend-as-coordination-only: no plaintext, no private protocol state, no backend-owned trust decisions.
- Do not expose raw endpoint IDs in client-readable/public views.


## Completion Criteria
- Backend has real private `protocolLineageId` and CRDH mapping concepts.
- Existing M2 bootstrap/envelope behavior still builds.
- No raw endpoint IDs are newly exposed in public/client-readable schema.
- Validation commands are recorded in this task.

## Manager Review Notes
- Accepted scope: private `protocolLineage`, canonical direct-message `relationshipRoute`, and sender-scoped `contactRouteDeviceHandle` schema now exist and are wired to current M2 endpoint/conversation seams.
- Privacy fit: the new tables are `public: false`; no new public/client-readable table exposes raw endpoint IDs. Existing M2 bootstrap DTOs still expose `endpointId`, which is explicitly deferred to M4-003/M4-004.
- Lifecycle caveat: the schema slice creates established canonical routes from existing direct-conversation/envelope validation paths to preserve current M2 behavior. Pending-first-contact semantics remain required downstream, especially M4-003/M4-005.
- Validation accepted: after local dependencies were installed, `npm exec -- tsc --noEmit`, `npm run build`, and `git diff --check` passed on 2026-05-07.

## Handoff / Recovery Notes
- Validation attempted on 2026-05-07 from `backend/spacetimedb/module/`:
- `npm exec tsc -- --noEmit`
- Result: failed immediately with `ERROR: SecItemCopyMatching failed -50` before returning TypeScript diagnostics.
- `npm run build`
- Result: `spacetime build` panicked in the local runtime with `Attempted to create a NULL object.` from `system-configuration`, so no module pass/fail result was produced.
- `tsc --noEmit -p tsconfig.json`
- Result: `tsc` not installed globally in this environment, and `node_modules/.bin/tsc` was also absent.
- Repair validation attempted on 2026-05-07 from `backend/spacetimedb/module/` before dependencies were installed:
- `npm exec --package typescript -- tsc --noEmit`
- Result: failed immediately with `ERROR: SecItemCopyMatching failed -50` before returning TypeScript diagnostics.
- `npm_config_cache=/private/tmp/sigrelay-npm-cache npm exec --package typescript -- tsc --noEmit`
- Result: failed immediately with `ERROR: SecItemCopyMatching failed -50` before returning TypeScript diagnostics.
- `npm run build`
- Result before dependency install: SpacetimeDB could not find local `tsc` / `spacetimedb/server` and did not produce a useful module validation result.
- Validation-environment fix on 2026-05-07 from `backend/spacetimedb/module/`:
- `npm install`
- Result: installed local backend module dependencies successfully.
- `npm exec -- tsc --noEmit`
- Result: passed.
- `npm run build`
- Result: passed; `spacetime build` finished successfully on SpacetimeDB CLI 2.1.0.
- Code changes are concentrated in `backend/spacetimedb/module/src/index.ts`; no public/client-readable table was added that exposes raw endpoint IDs beyond the pre-existing M2 bootstrap DTO seam.
