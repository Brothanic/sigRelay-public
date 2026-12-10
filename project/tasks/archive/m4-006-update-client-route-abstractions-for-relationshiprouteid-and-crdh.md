# M4-006 — Update client route abstractions for relationshipRouteId and CRDH

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m4-006-update-client-route-abstractions-for-relationshiprouteid-and-crdh
- **Depends on:** M4-003, M4-004, M4-005A
- **Unblocks:** M4-007, M4-008
- **Created:** 2026-05-06
- **Updated:** 2026-05-08

## Why This Task Exists
- The client/app needs a clean boundary: `relationshipRouteId` for UI/context, CRDH for crypto recipient/routing, and no raw endpoint IDs in normal flow.
- This task adapts shared-core/app DTOs and runtime wiring to the M4 backend shape.

## Scope
- Update shared-core and Flutter/app DTOs to represent relationship route context and CRDH-backed protocol recipient addressing.
- Ensure shared core encrypts using bootstrap/session state selected by CRDH-backed protocol address, not raw endpoint ID.
- Update SpacetimeDB HTTP bridge translation to use CRDH bootstrap/send APIs.
- Treat first-contact initiation as request-only: `startDirectMessageRequestBootstrap` returns `FirstContactRequestReceipt` and no encryption bootstrap material/CRDH. Do not try to encrypt a first outbound request body through that procedure.
- Keep local readable history associated with the relationship route/product conversation.

## Out of Scope
- No backend schema work except minor integration fixes.
- No UX redesign beyond labels/state needed for validation.

## Current Plan
1. Inspect current app/shared-core protocol models and HTTP bridge.
2. Introduce/rename DTOs for CRDH and relationship route separation.
3. Wire bootstrap/send/decrypt paths to M4 backend APIs.
4. Run Flutter/shared-core targeted tests and analyze.

## Last Confirmed Checkpoint
- M4-001 redev confirmed the private addressing/contact bootstrap direction: CRDH, relationship routes, protocol lineage, one-checkmark send acknowledgement, pending first-contact, and CRDH-only send routing.
- M4-005A finalized the backend first-contact privacy repair direction for M4: request-only first contact returns a pending-shaped receipt with no bootstrap material, sink/dead-letter custody covers nonexistent/unavailable/blocked first-contact attempts, and sender-owned previously-issued CRDHs whose route is later blocked/revoked/non-sendable receive private sink ACK rather than revealing route state.

## Mechanically Known Successful Actions
- 2026-05-08: Started task branch from committed M4-005A (`ab7de51`) and marked M4-006 in-progress before coding-agent handoff.
- 2026-05-08: Subagent updated shared-core/app DTOs and bridge wiring for M4 CRDH bootstrap/send semantics; validation passed for shared-core tests, targeted Flutter protocol tests, Flutter analyze, and diff check.
- 2026-05-08: Manager review found and fixed a SpacetimeDB enum-index decode mismatch for `relationshipRouteState` (`revoked`/`blocked` order and `local_reset`/`local_deleted` names), then reran validation.

## Confirmed Completed Work
- Task definition created from the M4-001 confirmed design.
- Added shared-core `DirectMessageBootstrapBundle` and `FirstContactRequestReceipt` representations. Established direct-message bootstrap now carries `relationshipRouteId`/route state for context and `recipientContactRouteDeviceHandle` as the protocol/send handle.
- Added outbound `recipientContactRouteDeviceHandle` to shared-core `CiphertextEnvelope`; HTTP submit now calls the M4 CRDH-only backend shape without caller-supplied conversation/recipient routing claims.
- Flutter protocol messaging now resolves established bootstrap through `resolveDirectMessageBootstrap(senderAccountId, recipientAccountId)`, uses the returned CRDH as the libsignal remote protocol address, stores the CRDH on the outbound envelope, and avoids raw endpoint metadata keys rejected by the backend.
- Added app bridge support for request-only `startDirectMessageRequestBootstrap` returning `FirstContactRequestReceipt`. No UI/request-inbox flow was invented, and outbound draft encryption does not call the first-contact request procedure.
- Bridge submit now prefers the procedure-returned envelope so private sink/stale-CRDH acknowledgements that are not inserted into public `ciphertext_envelope` can still reconcile locally.

## Uncertain / Pending Work
- Request-inbox UX, recipient acceptance/reply flow, and future non-enumerating encrypted first-message requests are not solved by M4-005A and should not be implied by M4-006.
- Manager review should decide whether to rename the remaining protocol-engine-local `endpointId` terminology in a follow-up; this implementation avoids raw endpoint IDs at the app/backend send/bootstrap boundary while keeping libsignal address plumbing narrow.

## Exact Next Step
- Proceed to M4-007 privacy/security edge-case validation, with special attention to inbound sender protocol-address continuity and endpoint replacement/rebootstrap seams.

## Blockers / Questions
- None blocking validation. Review risk: protocol-engine internals still expose `endpointId` terminology because the native/libsignal bridge contract is endpoint-address-shaped; M4 app/backend DTOs now treat the CRDH as that address for established sends.

## Relevant Files
- `packages/shared_core/lib/src/protocol/models.dart`
- `packages/shared_core/lib/src/protocol/ports.dart`
- `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `apps/flutter_app/lib/src/conversation/`

## Required Starting Context
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- M4-003 and M4-004 task files/results

## External Lookup Policy
- `none`

## Review Notes
- Preserve backend-as-coordination-only: no plaintext, no private protocol state, no backend-owned trust decisions.
- Do not expose raw endpoint IDs in client-readable/public views.


## Completion Criteria
- Normal established/permitted app send path uses relationship route for UI/context and CRDH for send routing.
- First-contact initiation path handles `FirstContactRequestReceipt` without expecting CRDH/bootstrap material or attempting first-message encryption.
- No raw endpoint IDs are required in app-facing send/bootstrap DTOs.
- Existing durable history and protocol state behavior remains intact.
- Targeted tests/analyze pass and are recorded.

## Validation Notes
- 2026-05-08 subagent validation:
  - `dart test` from `packages/shared_core/`: passed.
  - `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` from `apps/flutter_app/`: passed.
  - `flutter analyze` from `apps/flutter_app/`: passed.
  - `git diff --check` from repo root: passed.
- 2026-05-08 manager validation after enum decode fix:
  - `dart test` from `packages/shared_core/`: passed.
  - `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` from `apps/flutter_app/`: passed.
  - `flutter analyze` from `apps/flutter_app/`: passed.
  - `git diff --check` from repo root: passed.

## Handoff / Recovery Notes
- Start by reading M4-001 confirmed decisions and this task file. Keep changes narrow enough for review and run the smallest meaningful validation before marking complete.
