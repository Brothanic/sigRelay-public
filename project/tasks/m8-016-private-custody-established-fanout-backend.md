# M8-016 - Implement private-custody established fanout backend foundation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-016-private-custody-established-fanout-backend
- **Depends on:** M8-015
- **Unblocks:** M8-017 app/shared-core established fanout wiring, live multi-device established-message dogfood
- **Multi-Agent:** required
- **Created:** 2026-07-01
- **Updated:** 2026-07-01

## Why This Task Exists

M8-015 accepted conservative established-route per-device fanout for the first
live multi-device slice, but rejected public per-target ciphertext rows as the
custody shape. Per-target delivery must be private/access-controlled so target
count is not leaked through public row multiplicity.

The backend currently accepts exactly one `recipientContactRouteDeviceHandle`
per established ciphertext submit, stores one public `ciphertextEnvelope`, and
lists retained ciphertext account-wide. Trusted-device reachability rows exist,
but established-route resolution, submit, listing, and ack do not use them yet.

This task creates the backend foundation for private-custody established fanout
before app/shared-core send/receive wiring begins.

## Scope

- Add an established-only target resolver for already-established relationship
  routes.
- Privately select enabled `trustedDeviceReachability` rows for the recipient.
- Revalidate backing `accountAuthorityGrant` state and exclude disabled grants
  at resolve, submit, list, and ack.
- Upsert/reuse sender-scoped CRDH targets per recipient protocol lineage.
- Return only target encryption material needed by the sender client:
  `recipientContactRouteDeviceHandle`, protocol address handle, registration id,
  public identity key, signed prekey, Kyber prekey, and optional one-time prekey.
- Add private/access-controlled per-target delivery custody so fanout does not
  create N public ciphertext rows per logical message.
- Add batch submit or equivalent backend helper with logical message id plus
  distinct per-target idempotency keys.
- Add device-targeted established listing and ack for live fanout rows, filtered
  through private route/delivery metadata and recipient protocol lineage.
- Consume one-time prekeys from `trustedDeviceReachabilityOneTimePrekey`, not
  legacy endpoint prekeys.
- Add backend tests and source sentinels covering privacy, idempotency,
  disabled/race behavior, listing/ack targeting, and request-phase isolation.

## Out of Scope

- Flutter/shared-core fanout send loop and UI wiring. That is M8-017.
- Account-epoch encryption architecture. That is M8-018 after live fanout
  dogfood.
- Request-phase multi-device fanout.
- Retained ciphertext catch-up, old history sync, contact sync, profile sync,
  recovery, encrypted backup, or old session transfer.
- Public synced device inventory, device-list APIs, labels, platform, last-seen,
  grant inventory, enabled-state display, recovery role, or out-of-band count
  query.
- Padded/opaque fanout.

## Current Plan

1. Inspect current backend established send, CRDH issuance, private route
   metadata, trusted-device reachability, one-time prekey, retained listing, and
   ack code.
2. Design the narrow backend data shape for private per-target delivery custody.
3. Implement established target resolution from private reachability rows.
4. Implement private fanout submit with per-target idempotency and enabled
   reachability/grant revalidation.
5. Implement device-targeted listing/ack for live fanout rows.
6. Add privacy/source sentinels and focused runtime tests.
7. Run backend gates and update task notes with exact procedure/table names.

## Accepted Contract From M8-015

- Immediate security unit is the device endpoint / protocol lineage.
- Per-target delivery custody is private/access-controlled, not public
  per-target `ciphertextEnvelope` row multiplicity.
- Account-epoch remains a later architecture gate after live fanout dogfood and
  before catch-up/sync/recovery work.
- Request-phase fanout remains out of scope and must not reuse the established
  resolver.
- No public device inventory, count, grant id, reachability id, label, platform,
  last-seen, enabled status, pairing role, or recovery role may leak through
  response DTOs, public tables, logs, debug snapshots, or inspector surfaces.

## Multi-Agent Plan

- **Disposition:** required
- **Why:** This task changes backend routing privacy, custody semantics,
  disabled-device enforcement, idempotency, and live receive/ack targeting.
- **Suggested agents:**
  - **Role:** backend implementation worker
    **Task type:** implementation
    **Authority:** may edit `backend/spacetimedb/module/src/index.ts`,
    `backend/spacetimedb/module/test/*.mjs`,
    `backend/spacetimedb/module/README.md`, and this task file; may run backend
    tests; no commits
    **Scope:** implement the backend foundation for private-custody established
    fanout: resolver, private delivery custody, fanout submit, per-target
    idempotency, reachability/grant revalidation, device-targeted listing/ack,
    trusted-device one-time-prekey consumption, and focused tests.
    **Files:** `backend/spacetimedb/module/src/index.ts`,
    `backend/spacetimedb/module/test/*.mjs`,
    `backend/spacetimedb/module/README.md`,
    `project/tasks/m8-015-established-route-trusted-device-fanout.md`, this task
    file.
    **Return format:** changed files, exact table/procedure names, response
    shapes, private/public custody explanation, tests run, compatibility limits,
    and blockers.
  - **Role:** privacy/security reviewer
    **Task type:** adversarial review
    **Authority:** read-only; may run focused backend tests; no commits
    **Scope:** review resulting backend diff for public row-count leakage,
    inventory leaks, request-phase boundary mistakes, disabled-grant bypass,
    idempotency collapse, sibling-device listing/ack mistakes, stale target
    correlation, and unsafe debug/log surfaces.
    **Files:** backend diff, `backend/spacetimedb/module/src/index.ts`,
    backend tests, M8-013 through M8-016 task files,
    `docs/request-phase-encryption-design.md`,
    `docs/identifier-privacy-model.md`,
    `docs/account-epoch-encryption-design.md`.
    **Return format:** ordered findings by severity, required fixes before
    landing, false positives, residual risks accepted by M8-015, and suggested
    tests.
- **Reconciliation:** the development manager verifies the worker diff, launches the
  reviewer, reconciles findings, updates task/board state, and only then prepares
  the next app/shared-core task.
- **Role clarity rule:** implementation worker owns only the backend foundation.
  App/shared-core fanout wiring belongs to M8-017.

## Last Confirmed Checkpoint

- M8-015 accepted private-custody established per-device fanout as the immediate
  path.
- M8-013 trusted-device reachability substrate and M8-014 joining-device
  logged-in reachability registration are done.
- Existing established send remains single-target and legacy-endpoint centered.

## Mechanically Known Successful Actions

- Task created and marked ready.
- Branch `task/m8-016-private-custody-established-fanout-backend` created.
- Task marked in progress before backend worker launch.
- Backend implementation worker completed the first private-custody fanout
  backend pass without commits.
- Privacy/security review found idempotency, receive-capability, and residual
  correlation documentation issues; follow-up workers fixed the landing
  blockers.
- Focused backend runtime/privacy tests, backend module typecheck, full backend
  module tests, and `git diff --check` passed on 2026-07-01.

## Confirmed Completed Work

- Task shell created from accepted M8-015 decision.
- Added private `establishedFanoutDelivery` custody for per-target established
  fanout ciphertext. The new path does not insert N public `ciphertextEnvelope`
  rows for one logical message.
- Added `resolveEstablishedRouteTargets`, an established-route-only resolver
  that selects enabled `trustedDeviceReachability` rows, revalidates backing
  enabled `accountAuthorityGrant` rows, upserts/reuses sender-scoped CRDHs per
  recipient protocol lineage, and returns only target encryption material.
- Added `submitEstablishedRouteFanout` with logical message id plus distinct
  per-target idempotency keys. Duplicate retries reuse existing private
  deliveries.
- Added `listEstablishedFanoutDeliveries` and
  `markEstablishedFanoutDeliveryAcknowledged`, both scoped to
  `recipientAccountId + recipientReachabilityId + recipientProtocolLineageId`
  and revalidated against enabled trusted-device reachability/grant state.
- Tightened established fanout idempotency so the same sender-scoped target
  idempotency key is unique independent of logical message id, and returns the
  existing delivery only when the logical message id/key, CRDH, ciphertext,
  encryption metadata order, and client send timestamp match exactly.
- Added trusted-device one-time prekey consumption for fanout submit from
  `trustedDeviceReachabilityOneTimePrekey`; legacy endpoint prekeys remain
  untouched by the fanout path.
- Added runtime tests and source sentinels covering target response privacy,
  private custody/idempotency, disabled-grant revalidation at resolve/submit/
  list/ack, sibling-device listing/ack targeting, trusted prekey consumption,
  and request-phase isolation.

## Uncertain / Pending Work

- App bridge DTO names are intentionally deferred to M8-017 unless backend tests
  need shared helpers.
- No live published SpacetimeDB module smoke was run in this worker pass.
- The new fanout resolver targets trusted-device reachability rows only. The
  legacy single-endpoint `submitCiphertextEnvelope` path remains compatible but
  is not silently migrated into trusted-device fanout.
- M8-017 must store/pass the local device's own `recipientReachabilityId` receive
  capability and generate sender-scoped unique per-target idempotency keys.

## Exact Next Step

- Start M8-017 app/shared-core established fanout wiring against the new backend
  resolver, fanout submit, listing, and ack procedures.

## Blockers / Questions

- No owner input is currently needed.
- No repo blocker remains for M8-016.

## Relevant Files

- `backend/spacetimedb/module/src/index.ts`
- `backend/spacetimedb/module/test/*.mjs`
- `backend/spacetimedb/module/README.md`
- `project/tasks/m8-013-implement-trusted-device-reachability-substrate.md`
- `project/tasks/m8-014-complete-joining-device-logged-in-state.md`
- `project/tasks/m8-015-established-route-trusted-device-fanout.md`
- `docs/request-phase-encryption-design.md`
- `docs/identifier-privacy-model.md`
- `docs/account-epoch-encryption-design.md`

## Required Starting Context

- `README.md`
- `AGENTS.md`
- `docs/agent-workflow.md`
- `docs/agent-implementation.md`
- `docs/coding-conventions.md`
- `project/board.md`
- this task file
- M8-013 through M8-015 task files listed above

## External Lookup Policy

- `official-docs-only`
- Use local docs first. External lookup is allowed only for official
  SpacetimeDB documentation if implementation syntax or constraints are unclear.

## Review Notes

- Do not expose device count by moving the leak from resolver response to public
  custody rows.
- Do not let established fanout become request-phase fanout.
- Do not let account-wide retained listing/ack stand in for device-targeted live
  receive.
- Do not add debug/inspector surfaces that expose target handles, reachability
  ids, protocol lineages, target counts, or private route metadata.

## Completion Criteria

- [x] Established target resolver exists and returns only sender-safe target
  encryption material.
- [x] Private/access-controlled per-target delivery custody is implemented.
- [x] Fanout submit has per-target idempotency and enabled reachability/grant
  revalidation.
- [x] Device-targeted listing/ack exists for live fanout rows.
- [x] Trusted-device one-time prekeys are consumed from the trusted-device
  reachability prekey table.
- [x] Request-phase boundary and privacy sentinel tests pass.
- [x] Backend gates pass and task/board state are updated.

## Backend Worker Result — 2026-07-01

- New private table: `establishedFanoutDelivery`.
- Target idempotency keys:
  - `targetIdempotencyScopeKey =
    senderAccountId:targetIdempotencyKey`; this is the unique lookup that
    prevents a reused target idempotency key from creating a second row under a
    different logical message id.
  - `targetMessageKey =
    senderAccountId:logicalMessageId:targetIdempotencyKey`; this remains stored
    for exact retry comparison with the logical message id/key.
- New procedures:
  - `resolveEstablishedRouteTargets` (`resolve_established_route_targets` over
    HTTP): input `senderAccountId`, `recipientAccountId`; output
    `{ targets: EstablishedRouteTarget[] }`.
  - `submitEstablishedRouteFanout` (`submit_established_route_fanout` over
    HTTP): input `senderAccountId`, `logicalMessageId`, `clientSentAt`, and
    per-target `{ targetIdempotencyKey, recipientContactRouteDeviceHandle,
    ciphertext, encryptionMetadata }`; output `{ logicalMessageId,
    acceptedTargets: [{ targetIdempotencyKey, fanoutDeliveryId }] }`.
  - `listEstablishedFanoutDeliveries`
    (`list_established_fanout_deliveries` over HTTP): input
    `recipientAccountId`, `recipientReachabilityId`,
    `recipientProtocolLineageId`; output `{ deliveries:
    EstablishedFanoutDeliveryEnvelope[] }`.
  - `markEstablishedFanoutDeliveryAcknowledged`
    (`mark_established_fanout_delivery_acknowledged` over HTTP): input
    `fanoutDeliveryId`, `recipientAccountId`, `recipientReachabilityId`,
    `recipientProtocolLineageId`; output `EstablishedFanoutDeliveryEnvelope`.
- `EstablishedRouteTarget` response fields are only
  `recipientContactRouteDeviceHandle`, `protocolAddressHandle`,
  `registrationId`, `publicIdentityKey`, signed prekey fields, Kyber prekey
  fields, and optional one-time prekey fields.
- `EstablishedFanoutDeliveryEnvelope` listing/ack response fields are only
  `fanoutDeliveryId`, `logicalMessageId`, `conversationId`, `senderAccountId`,
  `recipientAccountId`, `ciphertext`, `encryptionMetadata`, `clientSentAt`,
  `acceptedAt`, `deliveryState`, and `incomingAcknowledgedAt`.
- Sender target responses and recipient listing responses deliberately do not
  include grant ids, key ids, reachability ids, reachability keys, raw endpoint
  ids, protocol lineage ids, relationship route ids, target counts, enabled
  state, labels, platform, last-seen, recovery role, or pairing role.
- M8 residual risk: sender-scoped CRDH reuse and real target count/order remain
  correlation signals for established contacts in this first slice. The backend
  keeps the custody and private route metadata out of public tables, but M8-017
  must not expose target count/order as device inventory. Account-epoch or
  padded/opaque fanout remains the later mitigation track.
- Validation run:
  - `node --test test/m7_provisioning_runtime_test.mjs` — passed, 44 tests.
  - `node --test test/m4_privacy_contract_test.mjs` — passed, 14 tests.
  - `npm run typecheck` — passed.
  - `npm test` — passed, 86 tests.
  - `git diff --check` — passed.

## Handoff / Recovery Notes

- M8-016 backend foundation is complete. Resume with M8-017 app/shared-core
  fanout wiring.
- Do not treat current account-wide retained polling/ack as the multi-device
  catch-up contract; M8-017 is live fanout wiring only.
