# M8-008B — Add stale add-device attempt recovery

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-008-implement-account-authority-only-second-device-pairing
- **Depends on:** M8-008, M8-008A
- **Blocks:** M8-009 clean paired-device disable/revoke validation
- **Multi-Agent:** optional
- **Created:** 2026-06-15
- **Updated:** 2026-06-17

## Why This Task Exists

M8-008 live dogfood exposed a practical recovery gap. The owner device persists a protected pending add-device attempt before submitting the backend grant mutation. If that attempt becomes expired or unretryable, later owner approval correctly refuses to proceed instead of guessing whether replay is safe.

That fail-closed behavior is right, but the only recovery during live validation was manual deletion of the protected pending file from the Android app sandbox. Before the next M8 slice, sigRelay needs an explicit, narrow recovery affordance for discarding a stale local pending add-device attempt.

## Scope

- Add an explicit owner-side recovery path for expired or unretryable pending add-device attempts.
- The recovery may be app UI, debug integration, or both, but it must clear only the local protected pending attempt.
- Show enough local context/copy to make clear that the action discards an unfinished local approval attempt and does not revoke or manage trusted devices.
- Add focused tests for:
  - stale pending attempt blocks approval before recovery;
  - recovery clears only the pending attempt;
  - a fresh owner approval can proceed after recovery;
  - current account authority state remains intact.

## Hard Non-Goals

- No grant list, grant status, grant revoke, or device-management API.
- No backend device graph exposure.
- No deletion of current account authority state.
- No retry of ambiguous owner mutation bytes after the app has classified the pending attempt as unsafe.
- No claim that already-added paired devices are removed from the backend.

## Required Gates

- Focused Flutter/account tests for stale pending recovery behavior.
- Debug/release gating tests if a debug integration recovery verb is added.
- `flutter analyze`.
- `git diff --check`.

## Exact Next Step

Before M8-009, inspect the pending add-device attempt state model and approval failure path, then add the narrowest recovery affordance that clears only the stale local pending attempt.

## Progress Log

### 2026-06-15 — Task created

- Created after M8-008 live dogfood passed.
- Live validation had to manually remove a stale protected owner-side pending add-device attempt from the Android sandbox before a fresh approval could proceed.
- The project owner agreed this should happen before the next M8 slice.

### 2026-06-17 — Started

- Checkpointed completed M8-008/M8-008A work before adding this follow-up.
- The project owner and the development manager agreed on a lightweight multi-agent shape:
  - one narrow implementation worker for recovery path and focused tests;
  - one adversarial/review pass before closeout.

### 2026-06-17 — Implemented and reviewed

- Added a narrow local recovery path for owner-side stale add-device approval attempts:
  - `LocalAuthorityPairingAttemptStore.clearPendingAddUserDeviceGrant()` clears only the protected pending add-device grant attempt;
  - production app wiring calls that narrow method from Account settings after an owner approval failure;
  - UI copy and confirmation dialog state that the action discards only an unfinished local approval attempt and does not revoke/list/remove trusted devices, change backend account state, or remove already-added devices.
- Focused implementation tests cover:
  - stale pending add-device attempt blocks approval before recovery;
  - recovery clears only `PendingAddUserDeviceGrantState`;
  - unrelated pending pairing state, authority-only paired state, and current account authority remain intact;
  - fresh owner approval can proceed after recovery;
  - file-backed authority pairing store deletes only the pending add-grant file;
  - Account settings recovery copy avoids revoke/device-management claims.
- Adversarial review passed:
  - no hidden grant list/status/revoke/device-management API was added;
  - production wiring calls only the narrow local pending-add-grant clear method;
  - replay behavior remains fail-closed and a fresh request/attempt is required after recovery.
- Parent-side gates passed:
  - `flutter test test/account/second_device_pairing_test.dart test/local/local_authority_pairing_store_test.dart test/account/authority_only_pairing_widget_test.dart` in `apps/flutter_app`;
  - `flutter analyze` in `apps/flutter_app`;
  - `git diff --check`;
  - full `flutter test` in `apps/flutter_app` (166 tests);
  - `dart test` in `packages/shared_core` (37 tests).
