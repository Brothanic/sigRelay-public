# M3-007A — Fix restart-idempotent prekey publication for delayed catch-up

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m3-007a-fix-restart-idempotent-prekey-publication
- **Depends on:** M3-006, M3-007 partial validation
- **Unblocks:** M3-007
- **Created:** 2026-05-03
- **Updated:** 2026-05-03

## Why This Task Exists
- M3-007 fresh live Android ↔ Windows messaging passed both directions, and readable history survived restart on both platforms.
- Delayed/restarted retained catch-up failed with `SigrelayProtocolBridgeException(upstreamSignal): decrypt prekey message failed: invalid PreKey message: decryption failed`.
- Read-only investigation found the likely root cause: startup republishes/regenerates bootstrap prekey material before retained-envelope polling, and the Rust bridge overwrites private prekey records for the same IDs. A retained prekey message encrypted to the previously published public prekey can then fail after restart because the matching private prekey was replaced.

## Scope
- Make libsignal bridge publication idempotent across restart for existing prekey IDs:
  - reuse existing signed prekey, Kyber prekey, and one-time prekey records when present
  - generate only missing records
  - do not overwrite matching private prekey material for the same ID during normal startup publication
- Add regression coverage for delayed retained prekey catch-up across recipient restart/republish.
- Preserve the existing sigRelay-owned DTO and opaque engine-state boundary.
- Record validation notes and remaining follow-ups honestly.

## Out of Scope
- Full multi-device support.
- Broad backend one-time-prekey allocation redesign beyond what is needed for this blocker.
- Complete retained-cursor persistence redesign unless required to fix the immediate failure.
- Product UX polish for validation errors.

## Current Plan
1. ✅ Inspect current publication/decrypt/session lifecycle in `native/libsignal_bridge/src/libsignal_bridge.rs` and shared-core protocol tests.
2. ✅ Make publication idempotent for existing private prekey records.
3. ✅ Add a regression test that proves a retained prekey message created before recipient restart remains decryptable after recipient restart/republish.
4. ✅ Run relevant Rust validation gates. Dart/Flutter gates were not touched/needed for this narrow bridge-only fix.
5. ➡️ Continue in M3-007 by rerunning the delayed Android ↔ Windows catch-up scenario.

## Last Confirmed Checkpoint
- Implemented and validated the narrow bridge fix: `build_publication_bundle()` now reuses existing signed prekey, Kyber prekey, and requested one-time prekey records when present; only missing IDs are generated and persisted.
- Added Rust regression coverage for recipient publish → sender creates a prekey message while recipient is offline → recipient restart/republish with the same IDs → retained prekey decrypt succeeds.
- Validation passed in `native/libsignal_bridge`: `cargo fmt`, `cargo check`, and `cargo test` (6 tests).
- Fresh `acct-alice-vs2026` / `acct-bob-vs2026` live Android ↔ Windows messaging passed both directions.
- Restart/readable-history persistence passed on both platforms.
- Delayed/restarted incoming retained update failed with invalid prekey decrypt.
- Read-only investigation identified these files/functions as likely involved:
  - `native/libsignal_bridge/src/libsignal_bridge.rs` — `build_publication_bundle()`, prekey upserts/removal
  - `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart` — `SigrelayProtocolCipherService.initialize()`, `_publishLocalBootstrap()`, `_ensureRemoteSession()`
  - `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart` — retained polling cursor is in-memory only
  - `packages/shared_core/lib/src/messaging/messaging_coordinator.dart` — retained envelope rehydration/duplicate suppression

## Suggested Starting Direction
- Prefer the narrowest bridge-level fix first: publication should be safe to call repeatedly after state load.
- Do not change protocol semantics broadly if idempotent prekey preservation fixes the delayed retained prekey failure.
- If retained replay still fails after idempotent publication, then inspect retained cursor/ack persistence separately.

## Exact Next Step
- Continue in M3-007: rerun the real Android ↔ Windows delayed retained catch-up scenario with this bridge fix.

## Relevant Files
- `native/libsignal_bridge/src/libsignal_bridge.rs`
- `packages/shared_core/test/protocol/`
- `apps/flutter_app/test/protocol/`
- `project/tasks/m3-007-validate-durable-private-messaging-foundation.md`
- `docs/toolchain-freshness-m3-inventory.md`

## Completion Criteria
- Publication no longer overwrites existing private prekey material for the same IDs on restart.
- Regression test demonstrates delayed retained prekey decrypt survives recipient restart/republish.
- Relevant Rust/shared-core/Flutter protocol tests pass.
- M3-007 delayed catch-up scenario can be rerun with a clear expected result.


## Completion Notes
- `native/libsignal_bridge/src/libsignal_bridge.rs` now treats publication as idempotent for existing prekey IDs. Existing private signed prekey, Kyber prekey, and one-time prekey records are deserialized and republished instead of overwritten.
- `native/libsignal_bridge/src/tests.rs` includes `libsignal_publication_reuses_existing_prekeys_across_restart_before_retained_decrypt`, covering the delayed retained prekey catch-up failure shape.
- No Dart/Flutter/shared-core code was touched; no Dart/Flutter protocol tests were needed for this narrow Rust bridge fix.
- Remaining M3-007 work: rerun the real Android ↔ Windows delayed catch-up scenario to confirm the app stack is green with the bridge fix.

## Validation
- `cargo fmt` — passed
- `cargo check` in `native/libsignal_bridge` — passed
- `cargo test` in `native/libsignal_bridge` — passed, 6 tests
