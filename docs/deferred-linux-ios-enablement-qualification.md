# Deferred Linux and iOS Enablement and Qualification

## Status

The retained development evidence concerns Windows, macOS and Android within
the scope of each recorded run. Linux and iOS qualification remains open.

This document preserves the work and evidence required before Linux or iOS may
be described as supported. It is a deferred qualification contract, not an
implementation claim and not a completion dependency for M8-023 through
M8-026.

## Why This Exists

The native protocol/security core is intentionally language-neutral Rust behind
a narrow C-compatible opaque byte-buffer ABI. That boundary is meant to keep
future platform clients possible without reimplementing authenticated protocol
structures in Dart, Swift, or another platform language.

Portable architecture does not prove platform support. Operating-system
custody, packaging, lifecycle, networking, deep-link, notification, and UI
behavior must be implemented and validated on each target. macOS evidence does
not substitute for iOS evidence, and Windows/macOS/Android evidence does not
substitute for Linux evidence.

## Current Decision

- Keep Linux and iOS out of the current M8-023 through M8-026 completion gates.
- Preserve platform-neutral core and ABI boundaries during current work.
- Do not claim Linux or iOS support from cross-compilation, simulator-only
  results, host-platform results, or source-level portability.
- Create dedicated enablement and qualification tasks when the required
  platform environment becomes available.
- Refresh platform API details from official documentation at task start.
  This document defines required concerns and evidence, not frozen API choices.

## Boundaries Current Work Must Preserve

Current implementation must not make future platform support unnecessarily
expensive:

- The authoritative native application-suite core remains free of
  Dart/Flutter and platform-UI dependencies.
- Foreign-language bindings exchange typed-operation inputs and opaque
  canonical bytes through the reviewed C ABI; they do not reconstruct
  authenticated structures.
- Platform key custody and protected persistence remain behind explicit ports
  rather than leaking OS-specific key handles into protocol state.
- Filesystem paths, separators, dynamic-library names, clocks, randomness, and
  process-lifecycle behavior are not assumed to be identical across platforms.
- Release packaging must explicitly select supported native artifacts; merely
  finding a compatible library on disk must not activate a protocol suite.
- Platform-specific failures remain fail-closed and must not silently fall back
  to plaintext, unprotected storage, another protocol path, or a weaker
  provider.

## Common Platform-Enablement Checklist

Each future platform task must resolve and record all of the following.

### 1. Support Matrix

- Minimum supported OS version.
- Supported CPU architectures.
- Supported client shell and rendering stack.
- Supported package/distribution formats.
- Explicitly unsupported variants.
- Upgrade and backward-compatibility window.

### 2. Toolchain and Reproducible Builds

- Pin and document the Rust, Flutter/platform, compiler, linker, and packaging
  toolchains.
- Produce the correct native library form for every supported architecture.
- Run locked, warning-denied native checks and tests.
- Prove that release-excluded suites remain absent from ordinary/release
  selection unless a later reviewed task explicitly promotes them.
- Record artifact hashes and build provenance for qualification runs.

### 3. Binding and Loader Boundary

- Build a narrow platform binding over the existing C ABI.
- Preserve caller-owned buffers, length checks, panic containment, status
  mapping, zeroization/lifetime rules, and opaque canonical bytes.
- Prove loader behavior for install, upgrade, restart, missing library, wrong
  architecture, stale library, and tampered artifact cases.
- Test binding parity against the same accepted native vectors and negative
  cases used by qualified platforms.

### 4. Protected State and Key Custody

- Select an officially documented OS-appropriate protected-storage/key-custody
  boundary.
- Define behavior while the device is locked, after reboot, after credential
  changes, during backup/restore, and after application reinstall.
- Bind stored state to the sigRelay account/reset generation and intended
  purpose.
- Define atomic write, crash recovery, migration, corruption, rollback, wipe,
  and partial-failure behavior.
- Verify that secrets do not appear in logs, crash reports, backups, ordinary
  configuration, or platform synchronization/roaming facilities.
- Fail closed when the required custody provider is unavailable.

### 5. Application and Background Lifecycle

- Validate cold start, warm start, resume, suspension, process termination,
  restart, and OS-driven eviction.
- Separate UI startup from network, storage, and cryptographic initialization
  so startup does not block unnecessarily.
- Define what receiving, notification, retry, and acknowledgement behavior is
  permitted while backgrounded or locked.
- Prove that interrupted operations preserve exact retry, replay protection,
  and durable state-machine boundaries.

### 6. Platform Integration

- Network permissions and transport behavior.
- Push/local notifications where applicable.
- Custom links/universal links and cold/warm launch forwarding.
- Clipboard, file picker/share sheet, QR/camera, and local notification
  behavior when those product surfaces are enabled.
- Application data paths, permissions, backup exclusions, uninstall cleanup,
  and update migration.
- Accessibility, text scaling, keyboard/input behavior, focus, and platform
  navigation conventions.

### 7. Packaging, Signing, and Distribution

- Produce installable release-mode artifacts through the intended distribution
  path.
- Verify code signing, entitlements/permissions, architecture slices, native
  library inclusion, and update behavior.
- Prove that debug/validation controls and release-excluded protocol selectors
  are absent or inert in ordinary release artifacts.
- Document installation, upgrade, downgrade rejection where required, and
  uninstall/reset behavior.

### 8. User-Visible Quality

- Measure release-mode cold start and time to interactive on representative
  hardware.
- Validate layout at representative sizes, scaling settings, and orientations.
- Check platform-native navigation, keyboard, window, accessibility, and
  lifecycle expectations.
- If the Flutter shell misses the accepted native-feel/performance target,
  compare a bounded platform-native shell without changing the authoritative
  backend, wire contracts, protocol/security architecture, or Rust core.

## Linux-Specific Bring-Up

A Linux enablement task must additionally:

- Choose and document the supported distribution/runtime baseline instead of
  implying support for every Linux combination.
- Decide supported GNU/Linux architectures and whether any non-GNU target is
  in scope; do not infer one from the other.
- Build and package the Rust shared library and prove Flutter/native loader
  behavior for the selected package formats.
- Select and validate an OS-appropriate protected-storage/key-custody provider,
  including explicit behavior when no supported desktop secret service or
  user session is available.
- Validate XDG data/config/cache locations, ownership, permissions, atomic
  replacement, filesystem semantics, and backup/synchronization exclusions.
- Validate deep-link/desktop registration, notifications, clipboard, file
  integration, and uninstall cleanup in the selected desktop environments.
- Exercise the supported display/session combinations, such as Wayland/X11,
  only when they are part of the declared support matrix.
- Run native and Flutter tests on each supported architecture. CI and virtual
  machines may establish build and most integration evidence, but a real
  desktop session must validate user-visible behavior before a support claim.

Do not use WSL alone as evidence for a supported Linux desktop application.

## iOS-Specific Bring-Up

An iOS enablement task must additionally:

- Choose and document the minimum iOS version and supported device
  architectures.
- Build the Rust core for device and simulator targets and package it through a
  reviewed Apple-compatible library/XCFramework boundary.
- Add a narrow Swift/Objective-C or Flutter-plugin wrapper over the existing C
  ABI without moving authenticated protocol construction into Swift/Dart.
- Select protected state/key custody using current official Apple
  documentation. Record Keychain/Data Protection/Secure Enclave capabilities
  and limitations rather than assuming macOS behavior transfers to iOS.
- Define backup/restore, device migration, passcode change/removal, locked-device
  availability, reinstall, reset, and wipe behavior.
- Validate application lifecycle, background execution limits, push/local
  notifications, retry, acknowledgement, and protected-data-unavailable states.
- Validate entitlements, network security policy, universal/custom links,
  signing/provisioning, privacy declarations, and release archive contents.
- Run simulator tests for fast deterministic coverage, then repeat required
  custody, lifecycle, notification, performance, and interoperability gates on
  at least one physical iPhone before claiming support.
- Validate an installable release-mode build through the intended Apple
  distribution path before production claims.

The simulator is useful evidence, but it is not a physical-device
qualification substitute.

## Evidence Ladder

Each platform progresses through these gates in order:

1. **Contract:** support matrix, security boundaries, non-goals, and exact
   qualification scenarios are reviewed.
2. **Portable/static:** formatting, analysis, native unit/conformance tests,
   ABI tests, dependency review, and release-exclusion gates pass.
3. **Build/package:** every supported architecture produces the intended
   installable artifact with recorded provenance.
4. **Bounded premise probes:** new filesystem, loader, custody, lifecycle, and
   OS API assumptions pass short platform-specific probes.
5. **VM/simulator:** deterministic integration, negative, crash/restart, and UI
   flows pass in the appropriate virtual environment.
6. **Physical/live:** required real-device or real-desktop custody, lifecycle,
   notification, performance, and restart flows pass.
7. **Interoperability:** the new platform exchanges messages with already
   qualified platforms across restart, retry, tamper, and version-mismatch
   scenarios.
8. **Release acceptance:** an independently reviewed release-mode artifact
   passes the declared acceptance suite and contains no forbidden debug or
   release-excluded behavior.

The sigRelay live-qualification promotion ladder and circuit breaker apply at
the platform-specific stages: static gates, bounded premise probes, targeted
fast qualification, two consecutive fast passes, one full acceptance run,
record, then verify.

## Device/Environment Unavailability

Lack of current Linux or iOS test access does not erase a gate and must not be
converted into guessed evidence.

- Work that does not require the platform may proceed when it preserves the
  boundaries above.
- Platform tasks remain planned or blocked on the exact missing environment.
- Record what was compiled or simulated separately from what was exercised
  live.
- Do not repeatedly request a live run until a device/runner exists and the
  earlier evidence ladder is complete.
- When access becomes available, refresh official platform references and
  create bounded platform tasks rather than expanding an unrelated active
  milestone.

## Future Task Split

Do not create these tasks speculatively on the active board. When their
prerequisites exist, plan them deliberately as separate reviewable slices:

1. Linux support-matrix and security/platform contract.
2. Linux build, binding, packaging, and VM/CI enablement.
3. Linux real-desktop interoperability and release qualification.
4. iOS support-matrix and security/platform contract.
5. iOS device/simulator binding, custody, lifecycle, and packaging enablement.
6. iOS physical-device interoperability and release qualification.

## Support Claim Gate

sigRelay may describe Linux or iOS as supported only after:

- every declared architecture/package in that platform's support matrix has
  passed its required gates;
- required live physical/desktop and cross-platform interoperability evidence
  exists;
- platform-specific security/custody and lifecycle review has no pending or
  rejected findings;
- release artifacts have passed packaging and release-exclusion inspection;
- known limitations are documented precisely.

Until then, the truthful label is **planned target, not yet qualified**.

## Related Files

- `README.md`
- `docs/deferred-decisions.md`
- `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`
- `project/tasks/m8-025-implement-client-v2-state-protected-storage.md`
- `project/tasks/m8-026-integrate-live-validate-v2-scaffold.md`
- `docs/contact-share-links.md`
