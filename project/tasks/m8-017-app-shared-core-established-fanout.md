# M8-017 - Wire app/shared-core established fanout send and receive

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-017-app-shared-core-established-fanout
- **Depends on:** M8-016
- **Unblocks:** live multi-device established-message dogfood, M8-018 account-epoch architecture gate
- **Multi-Agent:** required
- **Created:** 2026-07-01
- **Updated:** 2026-07-01

## Why This Task Exists

M8-016 added the backend foundation for private-custody established-route
fanout: target resolution, fanout submit, device-targeted listing, and target
acknowledgement. The app and shared-core messaging paths still use the legacy
single-target established send/receive contract.

This task wires the client side of live established-route multi-device fanout
without changing the user-visible conversation model. The sender should still
see one local outbound message, while the transport encrypts and submits one
private delivery per resolved recipient target.

## Scope

- Add shared-core DTOs/ports for M8-016 backend procedures:
  `resolveEstablishedRouteTargets`, `submitEstablishedRouteFanout`,
  `listEstablishedFanoutDeliveries`, and
  `markEstablishedFanoutDeliveryAcknowledged`.
- Wire Flutter bridge calls for those procedures and decode their response
  shapes.
- Update established-message send flow to:
  - resolve established route targets for the recipient account;
  - encrypt one protocol envelope per returned target;
  - submit all target envelopes through fanout submit;
  - preserve one visible local outbound message and one logical client message
    id.
- Generate sender-scoped unique per-target idempotency keys. A target key must
  not be reused across logical messages.
- Persist or derive the local device's own `recipientReachabilityId` receive
  capability from trusted-device reachability registration/publication state.
- Update live receive flow to:
  - list fanout deliveries for the current account + local reachability id +
    local protocol lineage;
  - decrypt only deliveries targeted at this device;
  - ack each processed delivery with the same reachability capability.
- Keep legacy single-target established send/listing compatible until migration
  is explicitly complete.
- Add focused unit/widget/source tests or sentinels for fanout send, receive,
  idempotency key generation, reachability capability use, and privacy/debug
  surface boundaries.

## Out of Scope

- Retained ciphertext catch-up, old history sync, old session transfer, contact
  sync, profile sync, encrypted backup, and recovery.
- Request-phase multi-device fanout.
- Account-epoch encryption architecture. That is M8-018 after live fanout
  dogfood.
- Public device inventory, device count display, labels, platform, last-seen,
  enabled state, recovery role, grant inventory, or user-facing target lists.
- Padded/opaque fanout.
- Live published SpacetimeDB smoke unless local implementation and review pass
  first.

## Accepted Contract From M8-016

- `resolveEstablishedRouteTargets(senderAccountId, recipientAccountId)` returns
  sender-safe target encryption material only.
- `submitEstablishedRouteFanout(senderAccountId, logicalMessageId,
  clientSentAt, targets[])` accepts target envelopes with
  `targetIdempotencyKey`, `recipientContactRouteDeviceHandle`, `ciphertext`, and
  `encryptionMetadata`.
- Per-target idempotency keys are sender-scoped through
  `targetIdempotencyScopeKey = senderAccountId:targetIdempotencyKey`; clients
  must generate globally unique target keys per sender, not merely per logical
  message.
- `listEstablishedFanoutDeliveries(recipientAccountId, recipientReachabilityId,
  recipientProtocolLineageId)` returns only delivery envelopes for the caller's
  device target.
- `markEstablishedFanoutDeliveryAcknowledged(fanoutDeliveryId,
  recipientAccountId, recipientReachabilityId, recipientProtocolLineageId)`
  acknowledges a delivery only when the reachability capability matches the
  requested account and protocol lineage.
- The backend path deliberately does not create public per-target ciphertext
  rows.

## Multi-Agent Plan

- **Disposition:** required
- **Why:** This task touches protocol routing, encryption fanout, local receive
  state, bridge DTOs, and privacy/debug surfaces.
- **Suggested agents:**
  - **Role:** implementation scout
    **Task type:** read-only architecture scout
    **Authority:** read-only; may run focused tests; no commits
    **Scope:** map the current app/shared-core established send/receive paths,
    local reachability registration storage, bridge procedure conventions, and
    tests that should be edited.
    **Files:** `packages/shared_core`, `apps/flutter_app/lib/src`, backend
    M8-016 procedure definitions, M8-014/M8-016 task files.
    **Return format:** relevant files/functions, proposed implementation plan,
    risks, and recommended tests.
  - **Role:** app/shared-core implementation worker
    **Task type:** implementation
    **Authority:** may edit `packages/shared_core`, `apps/flutter_app/lib/src`,
    relevant tests/docs/task file; may run local tests; no commits
    **Scope:** implement the M8-017 live send/receive fanout wiring and focused
    tests while preserving one visible local outbound message and avoiding
    inventory/debug leaks.
    **Return format:** changed files, exact DTO/port/bridge names, send/receive
    behavior, tests run, remaining blockers.
  - **Role:** privacy/protocol reviewer
    **Task type:** adversarial review
    **Authority:** read-only; may run focused tests; no commits
    **Scope:** review the resulting diff for device inventory leaks, debug/log
    leaks, target count/order leaks beyond accepted first-slice debt,
    idempotency mistakes, receive capability misuse, legacy receive collisions,
    and request-phase boundary regressions.
    **Return format:** findings by severity, required fixes before landing,
    accepted residual risks, false positives, suggested tests.
- **Reconciliation:** the development manager reconciles agent results, runs gates,
  updates task/board state, and commits.

## Current Plan

1. Create this task file and branch; mark board in progress.
2. Run a read-only scout over current shared-core/app send/receive and
   reachability state.
3. Launch a bounded implementation worker for DTO/bridge/send/receive/test
   wiring.
4. Launch adversarial privacy/protocol review.
5. Reconcile fixes, run gates, update task/board, and commit.
6. Hand off live dogfood as a separate gate requiring owner and test device access.

## Last Confirmed Checkpoint

- M8-016 landed in commit `604f4fb` with backend resolver, private custody,
  fanout submit, device-targeted list/ack, sender-scoped target idempotency, and
  backend privacy/runtime tests.
- M8-016 local gates passed: backend m7 runtime tests, m4 privacy tests,
  typecheck, full backend module tests, and diff check.
- No live published SpacetimeDB smoke has been run for M8-016.

## Mechanically Known Successful Actions

- Branch `task/m8-017-app-shared-core-established-fanout` created.
- Task file created and marked in progress.
- Setup committed in `53d3d2e`.
- Read-only scouts completed send/receive and reachability/privacy mapping.
- First implementation worker partially edited shared-core/protocol fanout
  surfaces, then hit local agent tooling `Native hook relay unavailable` before finishing
  bridge, receive capability, poller, tests, or validation.
- Continuation worker launched against the dirty tree to finish the partial
  implementation.
- Continuation worker also hit the same local agent tooling hook relay failure after
  broader edits; main session stabilized fakes/tests, added missing contract
  tests, formatted the touched Dart files, and ran local gates.
- Privacy/protocol review found one required landing fix: fanout deliveries
  could be acknowledged if the controller swallowed a handling failure. Main
  session changed the fanout callback to let handling errors reach the poller,
  added a no-ack-on-failure regression, and extended the debug privacy sentinel.

## Confirmed Completed Work

- Task shell created from accepted M8-016 handoff.
- Added shared-core fanout DTOs and transport/cipher ports for established
  target resolution, fanout submit, fanout delivery listing, and fanout ack.
- Wired `MessagingCoordinator.sendMessage` to try established fanout first:
  resolve targets, encrypt one envelope per target, submit one fanout batch, and
  preserve one visible local outbound message. Legacy established submit remains
  the fallback when target resolution fails or returns no targets.
- Added explicit-target protocol encryption for M8-016 `EstablishedRouteTarget`
  rows.
- Added Flutter bridge methods/decoders for all four M8-016 fanout procedures.
- Added `EstablishedFanoutReceiveCapability` to current-account state, persisted
  it in protected current-account schema v4, and copied joining-device pending
  `reachabilityId + protocolLineageId` into final logged-in state after
  reachability registration succeeds.
- Added optional live fanout polling/list/ack using
  `accountId + reachabilityId + protocolLineageId`; legacy retained polling
  remains compatible.
- Added focused tests for fanout send, fanout delivery visibility, bridge
  request/response mapping, and current-account receive-capability persistence.
- Added a fanout poller regression proving failed fanout handling does not ack
  the private delivery.
- Added debug privacy sentinels for fanout-private identifiers including
  target idempotency keys, accepted targets, fanout delivery ids, reachability
  ids, protocol lineage ids, CRDHs, grants, and endpoint ids.

## Uncertain / Pending Work

- Existing/root logged-in devices do not appear to publish trusted-device
  reachability yet. M8-017 does not fake a receive capability for those accounts;
  a proper signed trusted-device reachability registration/refresh path remains
  deferred follow-up before existing/root devices can receive fanout.
- Live published SpacetimeDB dogfood has not been run in this task.

## Exact Next Step

- Commit the completed local app/shared-core wiring, then run live multi-device
  dogfood when owner and test device availability allows.

## Blockers / Questions

- No owner input is currently needed for steps 1-4.
- Live dogfood will need owner and test device availability after local tests and
  review pass.

## Relevant Files

- `packages/shared_core/lib/src/messaging/ports.dart`
- `packages/shared_core/lib/src/messaging/messaging_coordinator.dart`
- `packages/shared_core/lib/src/protocol/models.dart`
- `packages/shared_core/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `apps/flutter_app/lib/src/**`
- `backend/spacetimedb/module/src/index.ts`
- `project/tasks/m8-014-complete-joining-device-logged-in-state.md`
- `project/tasks/m8-016-private-custody-established-fanout-backend.md`

## Required Starting Context

- `README.md`
- `AGENTS.md`
- `docs/agent-workflow.md`
- `docs/agent-implementation.md`
- `docs/coding-conventions.md`
- `project/board.md`
- this task file
- M8-014 through M8-016 task files

## External Lookup Policy

- `no-external-lookup`
- Use local code/docs. External lookup is not needed for this wiring task.

## Review Notes

- Do not expose target count/order/handles as UI or debug inventory.
- Do not reuse target idempotency keys across logical messages.
- Do not treat current account-wide retained polling/ack as the multi-device
  catch-up contract.
- Do not route request-phase sends through established fanout.
- Keep the legacy established path compatible until the fanout path is proven.

## Completion Criteria

- [x] Shared-core DTO/port model covers all M8-016 fanout procedures.
- [x] Flutter bridge can call and decode all M8-016 fanout procedures.
- [x] Established send encrypts/submits one private target envelope per resolved
  target while preserving one visible outbound message.
- [x] Per-target idempotency keys are sender-scoped unique across logical
  messages.
- [x] Local reachability id is stored/available and used for fanout listing/ack.
- [x] Live fanout receive decrypts and acks only this device's targeted
  deliveries.
- [x] Legacy compatibility is preserved during migration.
- [x] Privacy/debug/request-phase sentinels pass.
- [x] App/shared-core/backend relevant gates pass and task/board state are
  updated.

## Validation Run — 2026-07-01

- `cd packages/shared_core && dart test` — passed, 39 tests.
- `cd apps/flutter_app && flutter analyze` — passed.
- `cd apps/flutter_app && flutter test test/spacetimedb_http_bridge_test.dart
  test/account/joining_device_completion_test.dart
  test/debug/debug_integration_test.dart test/widget_test.dart` — passed, 144
  tests.
- `cd apps/flutter_app && flutter test
  test/protocol/sigrelay_protocol_messaging_test.dart` — passed, 19 tests.
- `cd apps/flutter_app && flutter test` — passed, 183 tests.
- `git diff --check` — passed.

## Handoff / Recovery Notes

- If interrupted before implementation, resume by launching the read-only
  implementation scout described above.
- Fast mode is off by default per the project owner's 2026-07-01 preference; only enable
  it if he explicitly asks for speed.
