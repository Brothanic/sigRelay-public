# M3-003 — Reconcile local history with bounded encrypted retention

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m3-003-reconcile-local-history-with-bounded-encrypted-retention
- **Depends on:** M2-008, M3-001, M3-002, M3-002A
- **Unblocks:** M3-007
- **Created:** 2026-04-30
- **Updated:** 2026-04-30

## Why This Task Exists
- Once readable history becomes durable locally, the retained-envelope catch-up path must stop behaving like a loose validation convenience.
- The project needs a coherent relationship between local readable-history persistence, retained ciphertext replay, acknowledgments, and duplicate suppression.

## Scope
- Define and implement how bounded retained ciphertext envelopes reconcile with already persisted local readable history after restart or delayed reconnect.
- Prevent duplicate local history entries or duplicate decrypt/replay behavior when retained envelopes overlap with locally stored messages.
- Keep the existing bounded encrypted retention direction honest rather than turning the backend into a permanent archive.
- Document the resulting catch-up/replay behavior and its remaining limits.

## Out of Scope
- Infinite server retention or archival semantics.
- Full backup/recovery UX.
- Full multi-device sync conflict resolution.
- New first-contact/privacy-gate policy work.
- Encrypted-at-rest readable-history storage, PIN unlock, biometric unlock, key rotation, or recovery policy.
- Inventing speculative retained-envelope hashes or opaque replay IDs before the actual replay path needs them.

## ReDev Output — 2026-04-30

### Current mechanics confirmed
- Backend `ciphertext_envelope` rows already have stable `serverMessageId`, unique `senderMessageKey`, `clientMessageId`, sender/recipient account ids, ciphertext, metadata, accepted/sent timestamps, and recipient delivery state.
- Flutter `SpacetimeIncomingEnvelopePoller` polls retained envelopes by account, orders them by `serverMessageId`, keeps only an in-memory seen set/high-water cursor, and now lets shared-core reconcile retained inbound envelopes against local readable history before deciding whether an already-acknowledged envelope is ignorable.
- Shared-core `MessagingCoordinator.rehydrateRetainedEnvelope()` already reconciles retained envelopes against loaded local history by `(conversationId, clientMessageId)` or `(conversationId, serverMessageId)`, and skips decrypt when a matching local readable message already exists.
- M3-002 made normal/live readable history durable through `FileReadableHistoryStore`, so `loadPersistedState()` now gives the coordinator real restart context before retained polling begins.

### Product/architecture decisions for M3-003
- Local readable history remains the source of readable plaintext history. Retained server ciphertext is a bounded catch-up input, not the history archive.
- M3-003 should rely on already-known identifiers first:
  - `serverMessageId` as the canonical backend envelope identity when present.
  - `clientMessageId` scoped to sender/conversation as the client-originated id.
  - `conversationId`, sender, recipient, direction, status, and timestamps for validation/debug context.
- Do **not** add speculative envelope hashes, synthetic replay ids, or permanent server-side history semantics in this task.
- Duplicate retained envelopes after restart should be treated as reconciliation events:
  - If local readable history already contains the envelope by `serverMessageId` or `clientMessageId`, do not decrypt again and do not append a duplicate message.
  - If the retained envelope updates known backend status/id for an existing message, update the local row narrowly.
  - If no local message exists and the envelope is within the retained window, decrypt and store it as local readable history.
- Rename/reframe the current `received_locally` concept to `incoming_acknowledged` where practical in M3-003. The name must make the direction explicit: this is recipient-side/internal catch-up bookkeeping for an incoming envelope, not sender-visible delivery or read receipt state.
- `incoming_acknowledged` means the addressed recipient side previously acknowledged the incoming envelope for retention/catch-up bookkeeping. It is **not** proof that every future app launch still has readable plaintext locally, and it must not be exposed to senders by default.
- M3-003 should keep sender-visible status at `delivered_to_backend` by default. Any future sender-visible delivery/read receipts require explicit recipient-controlled policy work outside this task.
- If implementation touches this path, prefer letting shared core perform local-history reconciliation before deciding a retained inbound row is ignorable.
- Do not introduce a durable high-water replay cursor as the main M3-003 mechanism unless the implementation also proves it cannot skip gaps. Re-querying the bounded retained window and deduping against local history is less efficient but safer for the current single-conversation/single-device M3 slice.
- Self-sent retained envelopes in explicit M2 mode remain skipped by the poller (`includeSentEnvelopes: false`); outbound readable history is expected to come from local durable history for this slice. Future multi-device sync may revisit self-sent replay.

### Implementation shape recommended
1. Add/strengthen shared-core tests around `MessagingCoordinator.rehydrateRetainedEnvelope()` with persisted/reloaded local history:
   - duplicate retained inbound with matching `serverMessageId` skips decrypt and does not append.
   - duplicate retained inbound with matching `clientMessageId` but newly known `serverMessageId` updates the local message without decrypting.
   - delayed retained inbound absent from local history decrypts once and stores exactly one readable message.
2. Add Flutter-side focused coverage using `FileReadableHistoryStore` where practical:
   - restart controller/coordinator with the same history directory, replay a retained envelope that overlaps persisted readable history, and assert no duplicate visible message.
3. Review `SpacetimeIncomingEnvelopePoller` behavior:
   - ensure bounded retained replay after restart does not duplicate local readable history.
   - avoid durable cursor changes unless a test proves the cursor does not skip retained gaps.
   - if changing `received_locally` handling, keep backend acknowledgments as delivery metadata only and leave readable-history truth local.
4. Update docs/task notes to state the M3 guarantee honestly: normal restart/delayed reconnect dedupes retained ciphertext against device-local readable history; this is not backup recovery, infinite retention, or full multi-device conflict resolution.

## Implementation Checkpoint — 2026-04-30
- Shared core retained-envelope reconciliation now uses `incomingAcknowledged` for inbound local-state bookkeeping while preserving compatibility with previously persisted `receivedLocally` readable-history files.
- Flutter retained-envelope polling no longer treats acknowledged inbound envelopes as permanently skippable. Restart catch-up now replays them through shared-core reconciliation and only suppresses redundant backend acknowledgment writes.
- Focused shared-core and Flutter tests cover duplicate retained replay by `serverMessageId`, duplicate retained replay by `clientMessageId` with a newly learned `serverMessageId`, delayed retained decrypt/store, restart dedupe against reloaded local history, file-backed restart dedupe, and incoming-acknowledged poller behavior.

### Validation target
- `cd packages/shared_core && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart test`
- `cd apps/flutter_app && PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`
- Focused Flutter tests covering readable-history/replay behavior.
- If touched, focused tests around `SpacetimeIncomingEnvelopePoller` or a widget/controller-level simulation of duplicate retained replay.

## Current Plan
1. Trace current retained-envelope replay and duplicate-suppression behavior. **Done in redev.**
2. Define local-history reconciliation rules against bounded retained ciphertext. **Done in redev.**
3. Implement the narrow test/code/doc changes above.
4. Verify restart/delayed replay behavior does not duplicate readable history.

## Last Confirmed Checkpoint
- M2-008 already added skip paths for duplicate retained-message decrypt and acknowledged inbound handling.
- M3-002 made readable history durable through `FileReadableHistoryStore`.
- M3-002A restored the broader Flutter validation signal.
- Current branch is `task/m3-003-reconcile-local-history-with-bounded-encrypted-retention`.

## Suggested Starting Direction
- Use stable local identifiers or reconciliation markers where needed instead of heuristic UI-only deduplication.
- Keep server retention bounded and explicitly non-archival.
- Be honest if some edge cases still need later multi-device-specific treatment.

## Exact Next Step
- Proceed to `M3-004` account/device continuity seams for delayed catch-up.

## Relevant Files
- `packages/shared_core/lib/src/messaging/messaging_coordinator.dart`
- `packages/shared_core/lib/src/messaging/models.dart`
- `packages/shared_core/lib/src/messaging/ports.dart`
- `packages/shared_core/test/shared_core_test.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/lib/src/local/milestone_local_services.dart`
- `apps/flutter_app/test/widget_test.dart`
- `backend/spacetimedb/module/src/index.ts`
- `docs/deferred-decisions.md`
- `project/tasks/m2-008-validate-rust-bridge-signal-path.md`
- `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`

## Completion Criteria
- Restart/delayed reconnect no longer causes duplicate local readable-history entries from retained ciphertext replay.
- Duplicate retained ciphertext replay is reconciled against durable local history by stable IDs rather than UI heuristics.
- The bounded-retention behavior remains documented and privacy-consistent.
- The repo has an honest description of what replay/catch-up guarantees now exist and what still remains future work.

## Manager Validation — 2026-04-30
- Passed: `cd packages/shared_core && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format --output=none --set-exit-if-changed lib test && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart test`.
- Passed: `cd apps/flutter_app && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format --output=none --set-exit-if-changed lib test && PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`.
- Initially caught and fixed one focused Flutter legacy-status test fixture path typo; after fix, passed: `cd apps/flutter_app && FLUTTER_SKIP_UPDATE_CHECK=true /opt/homebrew/share/flutter/bin/flutter test test/widget_test.dart --name "retained|incoming acknowledged|file-backed readable history reconciles|legacy receivedLocally"`.
