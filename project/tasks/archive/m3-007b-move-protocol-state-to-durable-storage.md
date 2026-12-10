# M3-007B — Move protocol state to durable app storage

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m3-007b-move-protocol-state-to-durable-storage
- **Depends on:** M3-007A, M3-007 partial validation
- **Unblocks:** M3-007
- **Created:** 2026-05-03
- **Updated:** 2026-05-03

## Why This Task Exists
- M3-007 post-fix delayed catch-up exposed a second durability blocker after M3-007A fixed restart-idempotent prekey publication.
- Android readable history survived restart/rebuild, but delayed incoming session decrypt failed with:
  - `SigrelayProtocolBridgeException(upstreamSignal): decrypt session message failed: session with 20:acct-alice-vs2026fixm2-acct-alice-vs2026fix-endpoint.1 not found`
- Manager-side inspection found that readable history is stored durably under app files, while protocol/libsignal state currently defaults to `Directory.systemTemp/sigrelay_protocol_state`.
- On Android, that resolves under app `code_cache`, so rebuild/cache cleanup can preserve readable history while losing libsignal session state.

## Scope
- Move default protocol state storage from volatile temp/code-cache storage into durable app storage for runtime app launches.
- Preserve the explicit `SIGRELAY_PROTOCOL_STATE_DIR` override for local testing.
- Keep the protocol state format and opaque engine-state boundary unchanged unless migration requires a narrow compatibility seam.
- Add/adjust tests proving the default runtime wiring uses durable app storage where path-provider app directories are available.
- Record validation notes and rerun M3-007 delayed catch-up after implementation.

## Out of Scope
- Full encrypted-at-rest storage design.
- Cross-install account recovery or backup/restore semantics.
- Broad protocol-state migration UI.
- Backend retained-cursor redesign.

## Current Plan
1. Inspect `FileProtocolStateStore` and app runtime wiring in `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart` and `apps/flutter_app/lib/src/conversation/conversation_controller.dart`.
2. Change runtime wiring so normal app launches use a durable app-support/files directory for protocol state, parallel to readable history.
3. Keep `Directory.systemTemp` only for explicit test/local fallback cases where no app directory is provided.
4. Add/adjust tests and run Flutter/Dart protocol gates.
5. Update M3-007 and rerun the real Android ↔ Windows delayed catch-up scenario with a fresh pair.

## Last Confirmed Checkpoint
- Implemented the narrow runtime wiring fix: `ConversationController.m2SpacetimeHttp` now constructs protocol state through `createRuntimeProtocolStateStore()`, which uses `FileProtocolStateStore.durableApplicationStorage()`.
- Durable runtime protocol state resolves under the platform application support directory at `sigrelay/protocol_state`, matching the durability class of readable history.
- `FileProtocolStateStore(rootDirectory: ...)` still supports explicit roots, and `SIGRELAY_PROTOCOL_STATE_DIR` still overrides the default path for both legacy/local default storage and durable runtime storage.
- Kept the existing temp fallback only on the plain `FileProtocolStateStore()` constructor so tests/local callers that do not request app storage retain old semantics.
- No protocol-state format migration was added; validation should use fresh pairs as planned.

## Mechanically Known Successful Actions
- `dart format lib/src/protocol/sigrelay_protocol_messaging.dart test/protocol/sigrelay_protocol_messaging_test.dart`
- `flutter analyze`
- `flutter test test/protocol/sigrelay_protocol_messaging_test.dart test/protocol/sigrelay_protocol_runtime_test.dart test/widget_test.dart`

## Confirmed Completed Work
- Runtime app wiring no longer silently uses `Directory.systemTemp/sigrelay_protocol_state` for M2/M3 protocol state.
- Added a regression test proving runtime protocol-state construction describes `platform application support directory/sigrelay/protocol_state` and does not use `Directory.systemTemp` or the old `sigrelay_protocol_state` fallback.
- Added coverage that explicit `FileProtocolStateStore(rootDirectory: ...)` persistence still works.

## Uncertain / Pending Work
- Real Android ↔ Windows delayed retained catch-up still needs rerun with a fresh pair after this branch is built/staged.

## Suggested Starting Direction
- Prefer a narrow app wiring fix: construct `FileProtocolStateStore(rootDirectory: <durable app dir>/sigrelay/protocol_state)` in runtime setup instead of relying on the class default.
- Do not remove `FileProtocolStateStore`'s temp fallback if tests rely on it; make production/runtime wiring explicit.
- If a migration from existing temp/code-cache state is easy and safe, consider it, but do not block the main fix on migration for validation-only state.

## Exact Next Step
- Rerun M3-007 real Android ↔ Windows delayed retained catch-up with fresh account/endpoint state after building/staging this fix.

## Relevant Files
- `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/lib/src/local/milestone_local_services.dart`
- `apps/flutter_app/test/protocol/`
- `project/tasks/m3-007-validate-durable-private-messaging-foundation.md`

## Completion Criteria
- Runtime protocol state uses durable app storage on Android/Windows app launches.
- Readable history and protocol state no longer have mismatched durability classes in normal M3 runtime.
- Tests/validation prove the durable path is selected or documented.
- Real Android ↔ Windows delayed catch-up can be rerun with a fresh pair.
