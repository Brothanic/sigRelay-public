# M5-005 — Endpoint/device abstraction audit and cleanup

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager + coding agent via the development manager
- **Branch:** task/m5-005-endpoint-device-abstraction-audit-and-cleanup
- **Depends on:** M5-002, M5-003A, M5-004
- **Unblocks:** M5-008
- **Created:** 2026-05-09
- **Updated:** 2026-05-09

## Goal
Resolve the M5 P0 around opaque delivery endpoint handles vs concrete protocol device IDs for message-request and app-facing flows.

## Scope
- Audit backend public/client-readable views, shared-core DTOs, Flutter state/logs, validation helpers, and docs for raw endpoint/device leakage.
- Quarantine raw endpoint IDs to server-private routing/protocol state, local protocol publication, and native/libsignal boundary where required.
- Rename or wrap misleading app-facing concepts where CRDH/route handles are passed as `endpointId`.
- Add static/search/test gates for forbidden endpoint metadata keys in public/app-facing surfaces.
- Update `docs/deferred-decisions.md` with the M5 endpoint/device abstraction decision or explicit downstream cleanup plan.

## Out of Scope
- Full multi-device fanout.
- Rotating real protocol identities in a way that breaks session continuity.
- Encrypted request-message construction.

## Validation
- Static/search gate for raw endpoint exposure in app-facing DTO/public views.
- Public SQL/client-readable inspection after request and established traffic where feasible.
- `cd packages/shared_core && dart test`
- `cd apps/flutter_app && flutter analyze && flutter test` when affected.
- `git diff --check`

## Completion Criteria
- Endpoint/device abstraction findings are documented.
- Necessary M5 cleanup is implemented or explicitly split into named follow-up tasks.
- Public/app-facing request flows use account/contact/request/relationship/CRDH semantics, not stable raw endpoint targeting.


## Handoff Notes — 2026-05-09
- M5-004 has wired request DTOs, Flutter HTTP bridge methods, sender ambiguity shell, and Bob-side request actions. Audit those new app-facing surfaces as part of M5-005.
- The goal is endpoint/device abstraction cleanup, not protocol identity rotation or multi-device fanout. Raw endpoint IDs may remain server-private/native-protocol internals, but should not normalize as public/app-facing request routing concepts.
- If an exposure is intentional protocol/private-table state, document why it is allowed instead of blindly renaming it.


## Completion Notes — 2026-05-09

### Audit findings
- Backend public/client-readable M5 request and ciphertext surfaces (`directConversation`, `ciphertextEnvelope`, sender outcomes, Bob-local request reducers) do not need raw `endpointId`, `resolvedEndpointId`, protocol-lineage IDs, or CRDH inventory fields. Private routing/protocol tables still legitimately retain endpoint, lineage, and CRDH state.
- Shared-core request DTOs and `MessagingTransport` request APIs are account/contact/request/relationship based. `CiphertextEnvelope.recipientContactRouteDeviceHandle` remains an outbound crypto/routing seam, not request UI state.
- Flutter request bridge/UI state uses sender-ambiguous outcomes and Bob-local request thread state without endpoint/device copy. Local protocol setup still uses an internal endpoint handle for identity publication/session state.
- The main misleading app-facing protocol abstraction was `RemoteBootstrapBundle.endpointId`: M4/M5 direct bootstrap passes a sender-scoped CRDH there, not the recipient raw endpoint.

### Cleanup landed
- Renamed `RemoteBootstrapBundle.endpointId` to `protocolAddressHandle`; `DirectMessageBootstrapBundle.asProtocolBootstrapBundle()` now explicitly wraps `recipientContactRouteDeviceHandle` as that protocol address handle.
- Kept the native/libsignal bridge payload key as `endpointId` only at the boundary expected by the runtime bridge.
- Added static/test gates for request DTOs/ports, Flutter request bridge/UI, backend public tables, and the M4 CRDH mapping contract.
- Updated `docs/deferred-decisions.md` with the M5 endpoint/device abstraction decision.

### Validation notes
- Static backend public-table inspection is covered by `backend/spacetimedb/module/test/m5_message_request_contract_test.mjs` and checks public/client-readable schemas plus private table boundaries.
- Validation passed: `cd packages/shared_core && dart test`; `cd apps/flutter_app && flutter analyze && flutter test`; `cd backend/spacetimedb/module && npm test && npm run typecheck && npm run build`; `git diff --check`.
- Live public SQL/client-readable inspection was not rerun in this cleanup slice because no running SpacetimeDB validation environment was part of the task; M5-008 should rerun the reusable E2E validation suite against Android ↔ Windows/live public SQL.
