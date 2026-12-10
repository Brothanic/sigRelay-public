# M3-002 — Implement device-local readable-history persistence

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m3-002-implement-device-local-readable-history-persistence
- **Depends on:** M2-008, M3-001
- **Unblocks:** M3-002A, M3-003, M3-007
- **Created:** 2026-04-30
- **Updated:** 2026-04-30

## Why This Task Exists
- M2-008 proved protocol-state continuity and delayed receive, but readable plaintext history still lives in the Flutter `InMemoryReadableHistoryStore`.
- M3 starts by making readable history survive restart locally without weakening the rule that readable plaintext history is device-local rather than server-recoverable.

## Scope
- Replace the current in-memory readable-history path with a real device-local persistence implementation for the active direct-message slice.
- Keep the storage boundary in shared core and client-side layers rather than pushing readable history into backend/application-visible server state.
- Ensure the normal runtime can restore local readable history on restart for the current single-device M3 slice.
- Update docs/tests/state notes as needed to describe the new local-history behavior honestly.

## Out of Scope
- Full backup/export/import flows.
- Multi-device history synchronization.
- Backend plaintext storage or server-recoverable readable-history design.
- Full encrypted-at-rest readable-history storage, PIN unlock, biometric unlock, key rotation, or recovery policy. These are required future product-grade goals, but not part of this M3-002 implementation slice.
- Broader replay/retention reconciliation beyond what is minimally required to land the local persistence seam cleanly.

## Current Plan
1. Identify the current readable-history interfaces and runtime wiring.
2. Implement a real local persistence path that survives restart on the supported validation platforms.
3. Verify restart rehydration uses the new local history path rather than reconstructing only from retained ciphertext.

## Last Confirmed Checkpoint
- M2-008 completed live Android ↔ Windows validation on 2026-04-29.
- The current honest limitation is that readable plaintext history is not durable across restart.
- M3-001 defined device-local readable-history persistence as the first practical M3 priority.

## Mechanically Known Successful Actions
- `cd packages/shared_core && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`
- `cd packages/shared_core && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart test`
- `cd apps/flutter_app && PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`
- `cd $SIGRELAY_REPO_ROOT && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format apps/flutter_app/lib/src/local/milestone_local_services.dart apps/flutter_app/lib/src/conversation/conversation_controller.dart apps/flutter_app/test/widget_test.dart`

## Confirmed Completed Work
- Added a Flutter-local `FileReadableHistoryStore` that persists `ConversationRef` and `LocalReadableMessage` data to schema-versioned JSON files on-device, behind the existing shared-core `ReadableHistoryStore` seam.
- Swapped the normal/live Flutter runtime paths (`spacetimedb-http` and `spacetimedb-http-m2`) from `InMemoryReadableHistoryStore` to `FileReadableHistoryStore` without moving readable plaintext history onto the backend.
- Revised the candidate implementation after the project owner and the development manager redev review: the default readable-history location now uses Flutter `path_provider` application-support storage instead of temp storage, while preserving the `SIGRELAY_READABLE_HISTORY_DIR` validation override.
- Updated runtime banner text and `apps/flutter_app/README.md` so the app no longer claims that the current live runtime path keeps readable history only in memory, and so it records local plaintext persistence as an M3 stepping stone rather than the encrypted-at-rest end state.
- Added focused Flutter-side persistence coverage:
  - file-store round-trip persistence across store recreation
  - corrupt local-history file quarantine
  - future schema-version rejection
  - controller-level restart rehydration from the same local history directory

## Uncertain / Pending Work
- No M3-002 blocker remains.
- Manager correction: this task should have had a short the project owner and the development manager redev pass before implementation because it changes persistence semantics and local plaintext storage behavior. The redev review has now happened, and the candidate implementation was revised accordingly.
- The project owner stated that encrypted-at-rest readable history should definitely be the end goal, naturally fitting with a later PIN/biometric unlock milestone. This is now recorded in `docs/deferred-decisions.md` rather than being forced into M3-002 scope.
- Corrupt/unreadable local readable-history files are quarantined and treated as empty for M3; future schema versions fail loudly so the app does not silently downgrade data it cannot understand.
- The project owner agreed with the M3-003 compatibility review: M3-002 should persist the currently known identifiers (`clientMessageId`, `serverMessageId`, conversation, sender, direction/status/timestamp) and leave any additional retained-envelope IDs/hashes/replay markers for M3-003 after inspecting the actual replay path. No speculative envelope marker field should be added in M3-002.
- Full `flutter test test/widget_test.dart test/protocol/sigrelay_protocol_messaging_test.dart` currently fails on the pre-existing/brittle scroll-position test `message list does not move when reading older messages`; the new focused readable-history persistence tests pass individually. The project owner agreed this should become the next small follow-up task before M3-003.
- Opaque protocol state still defaults to temp storage in `FileProtocolStateStore`; M3-002 intentionally fixes readable-history persistence first and should leave protocol-state storage policy as a follow-up unless the project owner chooses to widen scope.

## Suggested Starting Direction
- Keep the persistence seam narrow and local-first.
- Prefer shared-core-owned contracts with platform/UI adapters only where needed.
- Preserve the distinction between durable readable history and opaque protocol-state persistence.

## Exact Next Step
- Proceed to `M3-002A` to stabilize the unrelated scroll-position regression test before M3-003 replay reconciliation.

## Relevant Files
- `packages/shared_core/`
- `apps/flutter_app/`
- `docs/architecture.md`
- `project/tasks/m2-008-validate-rust-bridge-signal-path.md`
- `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`

## Completion Criteria
- Readable message history survives app restart locally for the current M3 slice.
- The backend still does not become the source of readable plaintext history.
- Documentation/tests honestly describe the new persistence behavior and its limits.

## Verification Notes
- Passed: `packages/shared_core` analyze and test before the readable-history candidate revision.
- Passed: `apps/flutter_app` analyze after adding `path_provider` and revising the file-backed store.
- Passed: `flutter test test/widget_test.dart --name "file readable history store persists|file readable history store quarantines|file readable history store rejects|controller reloads persisted"`.
- Failing unrelated/brittle existing test: `flutter test test/widget_test.dart test/protocol/sigrelay_protocol_messaging_test.dart` currently fails at `message list does not move when reading older messages`, where the scroll offset moves to the new max extent instead of staying at the old offset.
