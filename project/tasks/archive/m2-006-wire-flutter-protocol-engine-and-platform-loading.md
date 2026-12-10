# M2-006 — Wire Flutter protocol engine and platform loading

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager
- **Branch:** task/m2-006-flutter-protocol-engine-wiring
- **Depends on:** M2-002, M2-004, M2-005
- **Unblocks:** M2-008
- **Created:** 2026-04-24
- **Updated:** 2026-04-27

## Why This Task Exists
- The Rust bridge is only useful once the Flutter app can load it and provide a concrete protocol-engine implementation to shared core.
- This task exists to add the app/platform wiring needed to run the local Rust protocol engine on Android and Windows without leaking platform-specific concerns into shared core behavior.

## Scope
- Implement the Dart/app adapter that satisfies the shared-core protocol-engine contract using the sigRelay-owned Rust bridge.
- Wire the Flutter app to instantiate and provide that engine.
- Add the platform-specific native loading/packaging glue needed for Android and Windows.
- Keep platform differences confined to build/load/runtime integration rather than protocol behavior.

## Out of Scope
- Backend schema/reducer work.
- Protocol UX polishing.
- Multi-platform expansion beyond the M2 target path.

## Current Plan
1. Use the M2 engine contract from `M2-004`.
2. Wire the Rust bridge into Flutter through one app-facing adapter.
3. Make Android and Windows native loading work honestly.

## Last Confirmed Checkpoint
- The Flutter app is allowed to contain UI, app wiring, and platform-specific native integration glue.
- Shared core should remain unaware of raw bridge-specific/platform-specific details.

## Questions This Task Must Answer
- Where should the Dart-facing adapter live and how should it be instantiated?
- What minimal Android-specific and Windows-specific loading/packaging work is required?
- How should engine initialization failure surface to the app during M2?

## Suggested Starting Direction
- Favor one adapter implementation with platform-specific loading beneath it.
- Do not let Android/Windows divergence creep upward into shared-core contracts.

## Exact Next Step
- Completed for M2-006. Downstream work should use the new Flutter/native seam during backend coordination and real Android/Windows validation.

## Relevant Files
- `apps/flutter_app/`
- `docs/architecture.md`
- `project/tasks/m2-004-define-protocol-engine-interface-and-state-contract.md`
- `project/tasks/m2-005-build-rust-libsignal-bridge-for-m2.md`
- `project/tasks/m2-006-wire-flutter-protocol-engine-and-platform-loading.md`

## Completion Criteria
- Flutter can load and call the local Rust protocol engine on the intended M2 target platforms.
- Shared core consumes a clean engine contract rather than raw platform-specific types.
- Platform-specific loading/packaging concerns stay below the protocol-engine seam.

## What Changed
- Added a first sigRelay-owned native ABI surface in `native/libsignal_bridge/`:
  - the crate now builds both `rlib` and `cdylib`
  - exported C-callable functions now cover create-identity, publication-bundle, establish-session, encrypt, decrypt, and response-string cleanup
  - the exported ABI uses a narrow flat text wire format plus synchronous trust callbacks so Flutter can load the bridge without leaking upstream libsignal types
- Extended trust-rejection details inside the Rust bridge so Dart can reconstruct a shared-core `ProtocolIdentityTrustException` with the original trust request context.
- Added Rust-side ABI tests that call the exported functions directly and exercise a real upstream-backed bootstrap/encrypt/decrypt flow.
- Added the first concrete Flutter-side protocol adapter under `apps/flutter_app/lib/src/protocol/`:
  - `SigrelayProtocolEngine` implements the `shared_core` `ProtocolEngine` contract
  - `SigrelayProtocolBridgeApi` owns the FFI call surface and wire encoding/decoding
  - `SigrelayProtocolBridgeLoader` keeps platform-specific library naming/loading below the protocol seam
  - `SigrelayProtocolRuntime` performs startup loading and keeps load failure app-owned rather than shared-core-owned
- Wired app startup in `apps/flutter_app/lib/main.dart` / `lib/src/app.dart` so the Flutter shell now instantiates and retains the protocol runtime on launch.
- Added minimal native loading/packaging structure for the M2 target platforms:
  - Android Gradle now packages JNI libraries from `android/app/src/main/jniLibs/`
  - Windows CMake now optionally installs `windows/runner/third_party/sigrelay_libsignal_bridge.dll` beside the runner executable
  - default native library names are now codified in the app loader (`libsigrelay_libsignal_bridge.so` on Android, `sigrelay_libsignal_bridge.dll` on Windows)
- Added focused Flutter-side protocol adapter tests that are analyzable in this repo even though full `flutter test` could not be run in this sandbox.
- Updated `apps/flutter_app/README.md` with the new protocol-bridge loading path, override define, and platform packaging expectations.

## Implementation Notes
- Shared core stayed unaware of raw FFI details, dynamic-library loading, and platform library names.
- The app adapter currently requires trust decisions to resolve synchronously during native callbacks.
  - For M2 this is acceptable for immediate policy seams such as allow-all / reject-now decisions.
  - If later trust UX needs asynchronous user interaction, the native seam will need a multi-step trust flow instead of the current synchronous callback.
- The loader also recognizes `libsigrelay_libsignal_bridge.dylib` on macOS for local development/testing on this machine, but that is only a validation convenience and does not expand the M2 target set beyond Android/Windows.
- The Flutter app’s `.dart_tool/package_config.json` had been synced from a Windows environment and pointed at `C:/...` pub-cache paths.
  - Regenerated it locally with offline direct-Dart `pub get` against `$HOME/.pub-cache` so analysis could run honestly on this Mac.

## Validation
- Rust bridge:
  - `cargo fmt`
  - `cargo test --offline`
  - `cargo build --offline`
  - confirmed local artifacts include `target/debug/libsigrelay_libsignal_bridge.dylib`
- Shared core:
  - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`
  - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart test`
- Flutter app:
  - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart pub get --offline`
  - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format lib test`
  - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`

## Validation Limits
- `flutter test` was not runnable in this sandbox.
  - `flutter` tried to write `/opt/homebrew/share/flutter/bin/cache/engine.stamp`, which is outside the writable sandbox and failed with `Operation not permitted`.
  - direct `dart test` is not a substitute for Flutter widget tests here because Flutter imports require `dart:ui`, which is unavailable outside the Flutter test runner.
- No real Android runtime or Windows runtime execution was possible on this Mac during this task.
  - The code and packaging paths are now wired for those targets, but actual on-device / on-Windows load verification remains for downstream validation work.
