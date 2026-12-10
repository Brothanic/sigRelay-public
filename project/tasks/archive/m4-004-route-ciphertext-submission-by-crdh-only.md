# M4-004 — Route ciphertext submission by CRDH only

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** coding agent via the development manager
- **Branch:** task/m4-004-route-ciphertext-submission-by-crdh-only
- **Depends on:** M4-002, M4-003
- **Unblocks:** M4-005, M4-006, M4-007
- **Created:** 2026-05-06
- **Updated:** 2026-05-08

## Why This Task Exists
- Send submission should use CRDH as the sole destination handle. `relationshipRouteId` is product/UI context and must be backend-derived during send to avoid mismatched client claims.
- Stored envelopes must be backend-assembled from client crypto envelope plus private route/custody metadata.

## Scope
- Change/extend send reducer/API to accept recipient CRDH plus crypto envelope.
- Resolve CRDH to relationship route, recipient account, recipient protocol lineage, internal endpoint/routing target, and route state.
- Store private route/custody metadata while keeping client-readable/public views free of raw endpoint IDs.
- Preserve atomic one-time-prekey consumption for prekey messages.
- Implement one-checkmark server custody acknowledgement semantics.

## Out of Scope
- No recipient delivery/read receipts.
- No public route failure reasons for block/revoke/request-denied states.
- No UI polish beyond required app wiring in later task.

## Current Plan
1. Inspect current `submitCiphertextEnvelope` validation/metadata handling.
2. Introduce CRDH-only submit path while preserving or migrating tests.
3. Ensure backend derives sender from auth and relationship from CRDH.
4. Run backend validation.

## Last Confirmed Checkpoint
- M4-001 redev confirmed the private addressing/contact bootstrap direction: CRDH, relationship routes, protocol lineage, one-checkmark send acknowledgement, pending first-contact, and CRDH-only send routing.

## Mechanically Known Successful Actions
- 2026-05-08: the development manager started the task branch from completed M4-003 and marked M4-004 in-progress for a coding agent implementation handoff.
- 2026-05-08: Initial inspection found the current send path is `submitCiphertextEnvelope(clientMessageId, conversationId, senderAccountId, recipientAccountId, ciphertext, encryptionMetadata, clientSentAt)`, validates conversation participants, stores public `ciphertextEnvelope` rows, and consumes recipient one-time prekeys by checking protocol metadata endpoint IDs against current account endpoints.
- 2026-05-08: coding agent changed ciphertext submission to accept `senderAccountId` plus `recipientContactRouteDeviceHandle`, derive recipient account/conversation/relationship route/recipient lineage/private endpoint internally, and store accepted route metadata in private backend state.
- 2026-05-08: `npm run typecheck` passed from `backend/spacetimedb/module/`.
- 2026-05-08: `npm run build` passed from `backend/spacetimedb/module/`; local SpacetimeDB CLI reported 2.2.0 available while building successfully on current 2.1.0.
- 2026-05-08: `git diff --check` passed from repo root.

## Confirmed Completed Work
- Task definition created from the M4-001 confirmed design.
- Added CRDH-addressed backend submit procedure shape. `submitCiphertextEnvelope` no longer accepts caller-provided `conversationId` or `recipientAccountId`; `submitCiphertext` is also exported with the same CRDH-only send input shape for the M4 API.
- Backend send resolution now checks the sender-scoped CRDH, established relationship route state, canonical direct-message route participants, current recipient protocol lineage, and current private resolved endpoint before accepting storage.
- Accepted envelopes are still public `ciphertextEnvelope` rows with `deliveryState = delivered_to_backend`; recipient route, lineage, CRDH, custody, and resolved endpoint metadata are recorded in private `ciphertextEnvelopeRouteMetadata` rows.
- Known raw endpoint metadata keys are rejected for CRDH ciphertext submission so the public/client-readable `encryptionMetadata` field does not carry raw endpoint IDs through this path.
- One-time prekey consumption remains atomic inside the accepted submit transaction and now consumes against the backend-resolved recipient endpoint instead of a caller-provided recipient endpoint/account claim.

## Uncertain / Pending Work
- Client/shared-core and app bridge wiring to call the new CRDH-only submit shape remains deferred to M4-006.

## Exact Next Step
- Continue with M4-005/M4-006 so first reciprocal route establishment and client route abstractions use the CRDH-only backend send shape.

## Blockers / Questions
- None known after coding agent validation.

## Relevant Files
- `backend/spacetimedb/module/src/index.ts`
- `backend/spacetimedb/docs/boundaries.md`
- `packages/shared_core/lib/src/protocol/models.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`

## Required Starting Context
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- M4-002 and M4-003 task files/results

## External Lookup Policy
- `none`

## Review Notes
- Preserve backend-as-coordination-only: no plaintext, no private protocol state, no backend-owned trust decisions.
- Do not expose raw endpoint IDs in client-readable/public views.


## Completion Criteria
- Client submit no longer needs raw recipient endpoint ID or relationshipRouteId for routing.
- Backend private storage records relationship/lineage/routing metadata.
- Public/client-readable envelope view exposes no raw endpoint IDs.
- One-time prekey consumption remains atomic on accepted prekey send.
- Validation commands are recorded.

## Handoff / Recovery Notes
- Start by reading M4-001 confirmed decisions and this task file. Keep changes narrow enough for review and run the smallest meaningful validation before marking complete.
