# M3 Toolchain Freshness Inventory

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

Captured for `M3-006 — Run controlled toolchain freshness pass for M3` on 2026-05-01.

This file records the starting point before any update family is applied. It is not a security audit and does not claim production hardening.

## Current Local Environment — macOS

- Host observed by Flutter: macOS 26.4.1 `25E253` darwin-arm64
- Flutter: 3.41.6 stable
  - Framework revision: `db50e20168`
  - Engine revision: `425cfb54d0`
  - Dart bundled with Flutter: 3.11.4
  - DevTools: 2.54.2
- Dart SDK: 3.11.4 stable, macos_arm64
- Rust:
  - `rustc 1.95.0 (59807616e 2026-04-14)` via Homebrew
  - `cargo 1.95.0 (f2d3ce0bd 2026-03-21)` via Homebrew
  - active rustup toolchain: `stable-aarch64-apple-darwin`
  - installed targets: `aarch64-apple-darwin`, `aarch64-linux-android`
- Node/npm:
  - Node: v22.22.0
  - npm: 11.11.1
- Java: not available from the default shell PATH on this Mac host (`java -version` fails); existing Android builds may use a bundled/tool-managed JDK
- SpacetimeDB CLI:
  - command: `spacetime`
  - tool version: 2.1.0
  - spacetimedb-lib version: 2.1.0
  - path: `$HOME/.local/share/spacetime/bin/current/spacetimedb-cli`

## Flutter Doctor Notes — macOS

- Flutter itself is healthy.
- Android SDK is present at `$HOME/Library/Android/sdk`.
- The project owner reports that Android builds are already performed from the macOS development host routinely. Therefore the `flutter doctor` Android warnings below are recorded as diagnostic/setup-check gaps, not proof that the current Mac Android build path is broken.
- `flutter doctor` reports:
  - cmdline-tools component missing
  - Android license status unknown
- `java -version` is not available from the shell, but existing Android builds may be using a bundled/tool-managed JDK rather than shell `java`.
- Xcode/iOS/macOS desktop native toolchain is incomplete:
  - full Xcode not selected/available
  - CocoaPods not installed
- Connected local validation targets available here:
  - macOS desktop
  - Chrome web

## Android Tooling Observed On Mac

- Android SDK platforms: `android-36`, `android-36.1`
- Android build tools: `35.0.0`, `36.1.0`, `37.0.0`
- Android NDK: `28.2.13676358`
- CMake: `3.22.1`
- Flutter app Gradle wrapper: Gradle 8.14
- Android Gradle Plugin: 8.11.1
- Kotlin Android plugin: 2.2.20
- Java source/target compatibility in app module: 17

## Windows Tooling Inventory

Windows-side inventory supplied by the project owner on 2026-05-01:

- OS: Microsoft Windows 10 Pro 64-bit, 22H2 / 2009, build `10.0.19045.7184`
- Flutter: 3.41.7 stable
  - Framework revision: `cc0734ac71`
  - Engine revision: `59aa584fdf`
  - Dart bundled with Flutter: 3.11.5
  - DevTools: 2.54.2
  - Flutter path: `C:\dev-tools\flutter`
  - Flutter reports a newer version is available.
- Android toolchain according to `flutter doctor -v`:
  - Android SDK version: 35.0.1
  - SDK path: `%LOCALAPPDATA%\Android\sdk`
  - Emulator version: 35.5.10.0
  - cmdline-tools component missing
  - Android license status unknown
- Visual Studio baseline before update:
  - Visual Studio Community 2022 installed: 17.14.30 / `17.14.37203.1`
  - Visual Studio Community 2022 update available from installer: 17.14.31 (April 2026)
  - Visual Studio path: `C:\Program Files\Microsoft Visual Studio\2022\Community`
  - `flutter doctor` sees Windows 10 SDK version `10.0.26100.0`
  - Installer component view shows Windows 11 SDK `10.0.26100.7705`, Windows Performance Toolkit, and Windows SDK `10.0.19041.0` marked as no longer supported
  - Visual Studio SDK `10.0.22621.0` is visible but not installed
  - VS2022 itself is not the newest Visual Studio generation/version available; treat any Visual Studio update as a deliberate Windows tooling update family rather than an automatic side effect.
- Visual Studio update preflight on 2026-05-03:
  - Visual Studio Community 2026 installed side-by-side with VS 2022 by copying workloads/components/settings from the previous installation.
  - Unsupported `Microsoft.VisualStudio.Component.Windows10SDK.19041` was not carried forward.
  - `flutter doctor -v` detects Visual Studio Community 2026 18.5.2 / `18.5.11723.231`.
  - Visual Studio path: `C:\Program Files\Microsoft Visual Studio\18\Community`.
  - Windows SDK detected by Flutter: `10.0.26100.0`.
  - Windows desktop toolchain status: healthy in `flutter doctor -v`.
  - Remaining `flutter doctor` issue: Android cmdline-tools/license status only; unrelated to Windows desktop validation.
- Rust:
  - `rustc 1.95.0 (59807616e 2026-04-14)`
  - `cargo 1.95.0 (f2d3ce0bd 2026-03-21)`
  - installed rustup target: `x86_64-pc-windows-msvc`
- Node/npm: not installed or not on PATH (`node` and `npm` commands not found)
- SpacetimeDB CLI: not installed or not on PATH (`spacetime` command not found)

## Dart / Flutter Packages

### `packages/shared_core`

- SDK constraint: `^3.11.4`
- Direct dev dependencies:
  - `lints: ^6.0.0` locked to 6.1.0
  - `test: ^1.30.0` locked to 1.30.0
- `dart pub outdated --no-dev-dependencies`: all dependencies up-to-date.

### `apps/flutter_app`

- SDK constraint: `^3.11.4`
- Direct dependencies:
  - `ffi: ^2.1.4` locked to 2.1.4; latest/upgradable/resolvable 2.2.0
  - `path_provider: ^2.1.5` locked to 2.1.5
  - `cupertino_icons: ^1.0.8` locked to 1.0.9
  - `shared_core` path dependency at 0.1.0
- Direct dev dependencies:
  - `flutter_lints: ^6.0.0` locked to 6.0.0
- `flutter pub outdated --no-dev-dependencies` notes:
  - direct upgradable: `ffi` 2.1.4 → 2.2.0
  - transitive newer available: `meta`, `native_toolchain_c`, `vector_math`

## Rust / Protocol Bridge

Native bridge package: `native/libsignal_bridge`

- Crate: `sigrelay-libsignal-bridge` 0.1.0
- Edition: 2021
- Crate types: `rlib`, `cdylib`
- Direct dependencies:
  - `async-trait` 0.1.89
  - `libsignal-protocol` from `https://github.com/signalapp/libsignal.git`, tag `v0.92.2`, locked commit `98915c442d814cd420f4e1a15630ade0d48e66ae`
  - `rand` 0.9.4
  - `serde` 1.0.228 with `derive`
- Locked libsignal-related entries:
  - `libsignal-core` 0.1.0 from the same `v0.92.2` git source
  - `libsignal-protocol` 0.1.0 from the same `v0.92.2` git source
  - `signal-crypto` 0.1.0 from the same `v0.92.2` git source
- Validation during inventory:
  - `cargo check` passed in `native/libsignal_bridge`

Protocol/crypto freshness decision for this pass:
- Do not silently bump `libsignal` during the initial inventory.
- Any `libsignal` update needs a separate high-review note per `docs/toolchain-freshness-workflow.md`.

## SpacetimeDB / TypeScript / Node Packages

### `backend/spacetimedb/module`

- Runtime dependency: `spacetimedb: ^2.1.0`
- Dev dependency: `typescript: ~5.6.2`
- CLI observed locally: `spacetime` 2.1.0
- npm registry latest observed:
  - `spacetimedb`: 2.1.0
  - `typescript`: 6.0.3

### `packages/spacetimedb_adapter`

- Dev dependencies:
  - `@types/node: ^22.13.4`
  - `typescript: ~5.6.2`
- npm registry latest observed:
  - `@types/node`: 25.6.0
  - `typescript`: 6.0.3

### Experiments

The SpacetimeDB TypeScript quickstart experiment also references:
- `spacetimedb: ^2.1.0`
- `typescript: ~5.6.2`
- `@types/node: ^20.0.0`
- `esbuild: ^0.24.0`; latest observed 0.28.0

Experiments are not part of the main M3 validation path unless explicitly pulled back into scope.

## Initial Update-Family Recommendation

Recommended first coherent update family: **small Flutter/Dart package refresh only**, likely starting with `ffi` in `apps/flutter_app`, because it is the only direct app dependency reported as upgradable by `flutter pub outdated --no-dev-dependencies`.

Recommended deferrals for this pass unless there is a specific reason:
- `libsignal` git tag updates: high-review protocol work, not a casual freshness bump.
- TypeScript 5.6 → 6.0: major version change; only touch if backend TypeScript build requires it or release notes justify it.
- Windows/Visual Studio tooling: inventory is captured enough for M3-006, but updates should be a deliberate Windows tooling family, not automatic.
- Android SDK cmdline-tools/license repair: diagnostic/setup-check issue on Mac and Windows; current Mac Android builds reportedly work, so treat repair as separate environment hardening unless validation actually fails.

## Update Family 1 — Flutter app `ffi` package refresh

Applied on 2026-05-01.

- Package family: small Flutter/Dart app dependency refresh
- Changed `apps/flutter_app/pubspec.lock` only
- Updated direct dependency lock:
  - `ffi` 2.1.4 → 2.2.0
- `flutter pub outdated --no-dev-dependencies` after update:
  - direct dependencies: all up-to-date
  - remaining newer transitive versions are constrained by current dependency graph (`meta`, `native_toolchain_c`, `vector_math`)
- Validation after update:
  - `flutter analyze` in `apps/flutter_app` — passed
  - `flutter test test/widget_test.dart` in `apps/flutter_app` — passed
  - `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` in `apps/flutter_app` — passed
  - `git diff --check` — passed

## Update Family 2 — Dart/Flutter test tooling lock refresh

Applied on 2026-05-01.

- Package family: Dart/Flutter test/dev tooling lock refresh
- Changed lockfiles only:
  - `packages/shared_core/pubspec.lock`
  - `apps/flutter_app/pubspec.lock`
- Updated `packages/shared_core` dev/test stack:
  - `test` 1.30.0 → 1.31.1
  - `test_api` 0.7.10 → 0.7.12
  - `test_core` 0.6.16 → 0.6.18
  - `_fe_analyzer_shared` 96.0.0 → 100.0.0
  - `analyzer` 10.2.0 → 13.0.0
  - `matcher` 0.12.19 → 0.12.20
  - `vm_service` 15.0.2 → 15.2.0
- Updated `apps/flutter_app` test transitive lock:
  - `vm_service` 15.0.2 → 15.2.0
- `dart pub outdated` after update in `packages/shared_core`: no outdated packages.
- Remaining `apps/flutter_app` outdated entries are constrained by the Flutter SDK/dependency graph (`meta`, `native_toolchain_c`, `vector_math`, `matcher`, `test_api`).
- Validation after update:
  - `dart analyze` in `packages/shared_core` — passed
  - `dart test` in `packages/shared_core` — passed
  - `flutter analyze` in `apps/flutter_app` — passed
  - `flutter test test/widget_test.dart` in `apps/flutter_app` — passed
  - `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` in `apps/flutter_app` — passed
  - `git diff --check` — passed

## Update Family 3 — SpacetimeDB/TypeScript tooling refresh

Applied on 2026-05-01.

- Package family: main TypeScript/SpacetimeDB tooling refresh
- Baseline validation on TypeScript 5.6 passed first:
  - `npm install`, `npm run typecheck`, and `npm test` in `packages/spacetimedb_adapter`
  - `npm install`, `npm test`, and `npm run build` in `backend/spacetimedb/module`
- Updated main TypeScript packages:
  - `backend/spacetimedb/module` `typescript` `~5.6.2` → `^6.0.3`
  - `packages/spacetimedb_adapter` `typescript` `~5.6.2` → `^6.0.3`
- Added `package-lock.json` for both main TypeScript packages so future installs use a recorded dependency graph rather than floating from `package.json` only.
- SpacetimeDB package remained current at 2.1.0.
- Validation after TypeScript 6 update:
  - `npm ci`, `npm run typecheck`, and `npm test` in `packages/spacetimedb_adapter` — passed
  - `npm ci`, `npm test`, and `npm run build` in `backend/spacetimedb/module` — passed
  - `git diff --check` — passed
- Generated `node_modules` and backend `dist/` artifacts were removed after validation and are not part of the commit.

## Update Family 4 — Rust native bridge compatible lock refresh

Applied on 2026-05-01.

- Package family: Rust native bridge compatible lock refresh.
- Direct dependency status before update:
  - `async-trait` 0.1.89 — current.
  - `serde` 1.0.228 — current.
  - `rand` 0.9.4 — latest available is 0.10.1, but this bridge uses `OsRng` for identity/prekey/session operations; defer the major update for explicit review rather than treating it as a casual safe bump.
  - `libsignal-protocol` remains pinned to Signal `libsignal` tag `v0.92.2`; upstream tags `v0.93.0` and `v0.93.1` exist, but libsignal updates are protocol/crypto-sensitive and are deferred to high-review mode.
- Applied `cargo update` without changing `Cargo.toml`.
- Lockfile changes are compatible transitive updates/additions only:
  - `js-sys` 0.3.95 → 0.3.97
  - `wasm-bindgen` family 0.2.118 → 0.2.120
  - added `futures-core`, `futures-task`, `futures-util`, `pin-project-lite`, and `slab` as resolved transitive dependencies.
- Validation after update:
  - `cargo check` in `native/libsignal_bridge` — passed
  - `cargo test` in `native/libsignal_bridge` — passed, 5 tests
  - `git diff --check` — passed

## Process Update — Protocol dependency high-review mode

Added a repeatable `High-Review Protocol Dependency Process` to `docs/toolchain-freshness-workflow.md` so future `libsignal`, crypto, protocol-randomness, and persisted-state-sensitive updates follow an explicit review/validation path rather than a casual dependency-refresh path.

## Update Family 5 — libsignal high-review trial

Started on 2026-05-01 using the `High-Review Protocol Dependency Process`.

- Target: Signal `libsignal` tag `v0.92.2` (`98915c442d814cd420f4e1a15630ade0d48e66ae`) → `v0.93.1` (`4c460615cdbe4ed53b23a5d1bf71493514bf2a80`).
- Upstream review notes:
  - `RELEASE_NOTES.md` for `v0.93.1` lists Swift `AuthServiceSelector.messages` exposure and CDSI staging changes only.
  - The actual commit range still touches Rust protocol files including identity key, PQXDH, ratchet, session, session management, triple ratchet, sealed sender tests, and cross-version protocol tests, so this remained a high-review update rather than a routine bump.
- Code impact found by the first compile gate:
  - `process_prekey_bundle` now requires the local `ProtocolAddress` and expects session store before identity store.
  - `message_decrypt_signal` now requires the local `ProtocolAddress`.
  - The bridge adapter was updated to pass its existing local address into both calls.
- Validation completed so far:
  - `cargo check` in `native/libsignal_bridge` — passed
  - `cargo test` in `native/libsignal_bridge` — passed, 5 tests
  - `dart analyze` and `dart test` in `packages/shared_core` — passed
  - `flutter analyze` in `apps/flutter_app` — passed
  - `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` — passed
  - `flutter test test/protocol/sigrelay_protocol_runtime_test.dart test/widget_test.dart` — passed
  - Android bridge `.so` rebuilt for `aarch64-linux-android` using the local Android NDK and rustup cargo — passed
  - Android debug APK build with the rebuilt `.so` staged in `jniLibs/arm64-v8a` — passed
  - Windows `scripts/run-m2-windows.ps1` app build/launch — passed after enabling Developer Mode for Flutter symlink support
  - Windows working tree lockfile verification showed `libsignal` sources pinned to `v0.93.1` / `4c460615cdbe4ed53b23a5d1bf71493514bf2a80`
  - `git diff --check` — passed
- Live validation on fresh state:
  - Windows launched as `acct-alice-v0931`; Android launched as `acct-bob-v0931`.
  - Conversation `dm:acct-alice-v0931:acct-bob-v0931` opened cleanly on both platforms with empty local readable history and no stale retained-message counter errors.
  - Windows → Android send/decrypt — passed.
  - Android → Windows send/decrypt — passed.
  - Message latency was noticeable but not tuned or investigated during this freshness pass.
- Explicit M3 closeout gate:
  - Cross-version persisted protocol state compatibility using state originally created under `v0.92.2` was not run during this update family.
  - This compatibility check must be included in M3 final validation/closeout before claiming the full milestone stable foundation.
- Current decision: accept and commit the `v0.93.1` update on the completed local/platform/live gates above, with the persisted-state compatibility check carried forward as an explicit M3 closeout gate rather than forgotten debt.

## Inventory Validation Commands Run

- `flutter --version`
- `dart --version`
- `flutter doctor -v`
- `rustc --version`
- `cargo --version`
- `rustup show active-toolchain`
- `rustup target list --installed`
- `node --version`
- `npm --version`
- `java -version`
- `spacetime --version`
- `dart pub outdated --no-dev-dependencies` in `packages/shared_core`
- `flutter pub outdated --no-dev-dependencies` in `apps/flutter_app`
- `cargo tree -e normal --depth 1` in `native/libsignal_bridge`
- `cargo check` in `native/libsignal_bridge`
