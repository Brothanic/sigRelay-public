# M4-005 — Establish pending direct routes on first reciprocal message

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m4-005-establish-pending-direct-routes-on-first-reciprocal-message
- **Depends on:** M4-003, M4-004
- **Unblocks:** M4-007, M4-008
- **Created:** 2026-05-06
- **Updated:** 2026-05-08

## Why This Task Exists
- The agreed first-contact model is elegant and should be encoded explicitly: first contact is pending, and the first reciprocal message is the acceptance/establishing event.
- This gives a clean trust boundary without a fake accept ritual.

## Scope
- Represent pending outbound/inbound direct route behavior.
- Allow pending CRDHs to survive through the first reciprocal message.
- Atomically transition pending → established when the recipient sends the first reply.
- Issue/use established CRDHs for future bootstrap/send after establishment.
- Preserve one-checkmark ambiguity for denied/revoked/blocked cases.

## Out of Scope
- No separate accept button UI.
- No broad message-request inbox UX beyond backend/app seams needed for validation.
- No delivery/read receipts.

## Current Plan
1. Add relationship-state transition helper/reducer behavior.
2. Update send/bootstrap flow to detect reciprocal first reply.
3. Add tests around pending, first reply, and established follow-up.
4. Validate backend and relevant app/core behavior.

## Last Confirmed Checkpoint
- 2026-05-08: Backend M4-005 slice implemented on `task/m4-005-establish-pending-direct-routes-on-first-reciprocal-message`; typecheck, build, and diff whitespace validation passed.

## Mechanically Known Successful Actions
- 2026-05-08: the development manager started the task branch from completed M4-004 and marked M4-005 in-progress for a coding-agent implementation handoff.
- 2026-05-08: Added `startDirectMessageRequestBootstrap` as the narrow pending first-contact bootstrap seam. It creates/reuses the canonical pending direct-message relationship route and returns a sender-scoped recipient CRDH/bootstrap bundle without exposing raw endpoint IDs in the direct-message DTO.
- 2026-05-08: Extended CRDH send routing so pending route sends are accepted only for the pending initiator or for the reciprocal participant.
- 2026-05-08: Implemented the atomic reciprocal transition in the CRDH submit transaction: when the non-initiating participant sends on a pending direct route, the route and associated CRDH rows are promoted to `established` before the accepted envelope/route metadata is stored.
- 2026-05-08: `npm run typecheck` passed from `backend/spacetimedb/module/`.
- 2026-05-08: `npm run build` passed from `backend/spacetimedb/module/`; local SpacetimeDB CLI reported 2.2.0 available while building successfully on current 2.1.0.
- 2026-05-08: `npm test` from `backend/spacetimedb/module/` reported `No backend module tests are configured yet`.
- 2026-05-08: `git diff --check` passed from repo root.
- 2026-05-08: the development manager review completed after implementation. Re-ran backend `typecheck`, `build`, placeholder `test`, and `git diff --check`; all available gates passed.

## Confirmed Completed Work
- Task definition created from the M4-001 confirmed design.
- Added a pending request bootstrap backend procedure for Alice's first-message path that creates/reuses pending route state and sender-scoped CRDH mapping.
- Preserved established-only behavior for the normal `resolveDirectMessageBootstrap` path, except that the non-initiating participant may resolve bootstrap on an existing pending route to prepare the reciprocal reply.
- Updated CRDH-only send resolution to permit pending sends without accepting revoked, blocked, local-reset, or local-deleted route/handle states.
- Bob's first reciprocal send now establishes the pending route inside the same backend transaction that accepts the ciphertext envelope.
- Establishment updates existing CRDH state rows for the relationship route and ensures current established CRDH mappings exist in both directions for future sends/bootstrap.
- Accepted route metadata records the route state actually accepted for the send, so Bob's establishing message is stored with `established` route state.

## Uncertain / Pending Work
- No backend unit-test harness is configured for the SpacetimeDB module yet (`npm test` is currently a placeholder), so validation is limited to TypeScript/build/diff gates.
- Client/shared-core/app bridge wiring for the new pending request bootstrap procedure remains deferred to M4-006/M4-008.
- Full anti-enumeration/product policy around first-contact request discovery is still broader than this narrow backend seam; denied/revoked/blocked route states continue to collapse to generic unavailable behavior in this slice.
- Manager review caveat: `startDirectMessageRequestBootstrap` is a real bootstrap seam for known current recipients, not a complete anti-enumeration/message-request facade for nonexistent or policy-denied recipients. M4-007 should validate this explicitly, or a small follow-up should introduce indistinguishable first-contact submission semantics before claiming production-grade request privacy.

## Exact Next Step
- Continue with M4-006 client/shared-core route wiring, carrying forward the manager-review caveat that first-contact request anti-enumeration is not production-complete until M4-007/follow-up validation covers it.

## Blockers / Questions
- None after local validation. Backend module tests remain unconfigured, so there was no targeted test suite to run.

## Relevant Files
- `backend/spacetimedb/module/src/index.ts`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `packages/shared_core/lib/src/protocol/models.dart`

## Required Starting Context
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- M4-003 and M4-004 task files/results

## External Lookup Policy
- `none`

## Review Notes
- Preserve backend-as-coordination-only: no plaintext, no private protocol state, no backend-owned trust decisions.
- Do not expose raw endpoint IDs in client-readable/public views.


## Completion Criteria
- Alice first message creates/uses pending route.
- Bob first reply establishes relationship atomically.
- Future sends use established CRDH route state.
- Denied/revoked cases do not reveal crisp failure reason.

## Handoff / Recovery Notes
- Validation commands run on 2026-05-08:
  - `npm run typecheck` from `backend/spacetimedb/module/`: passed.
  - `npm run build` from `backend/spacetimedb/module/`: passed.
  - `npm test` from `backend/spacetimedb/module/`: no backend module tests are configured yet.
  - `git diff --check` from repo root: passed.
- No commit was created; repo state is ready for manager review.
