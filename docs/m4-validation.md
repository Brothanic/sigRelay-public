# M4 Validation Runbook

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

M4 validates private addressing/contact bootstrap behavior on the real Flutter app path.

## Reusable validation suite

The repeatable M4 scenario matrix, evidence template, and validation-suite extension rules now live under:

- `docs/validation/README.md`
- `docs/validation/m4-private-addressing.md`
- `docs/validation/results/template-m4-private-addressing.md`

Use this file for the original M4 run notes and launch/build command reference. Use the validation suite for future reruns and milestone closeout evidence.

## Native bridge build/staging

From the repo root on the macOS development host:

```bash
./scripts/build-protocol-bridges.sh android
```

This builds `native/libsignal_bridge` for `aarch64-linux-android` and stages:

```text
apps/flutter_app/android/app/src/main/jniLibs/arm64-v8a/libsigrelay_libsignal_bridge.so
```

To restage already-built artifacts without rebuilding:

```bash
./scripts/build-protocol-bridges.sh stage-existing
```

On Windows, from the repo root in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-protocol-bridges.ps1 windows
```

This builds and stages:

```text
apps/flutter_app/windows/runner/third_party/sigrelay_libsignal_bridge.dll
```

Notes:
- Android defaults to `aarch64-linux-android` / `arm64-v8a`.
- Override with `SIGRELAY_ANDROID_TARGET` and `SIGRELAY_ANDROID_ABI` if needed.
- Android builds may require `ANDROID_NDK_HOME` when Cargo cannot already find the target linker.
- macOS cannot produce the Windows DLL in this workflow; build/stage Windows on Windows.

## M4 app launch scripts

Android phone:

```bash
./scripts/run-m4-android.sh
```

Verbose Android launch:

```bash
./scripts/run-m4-android-debug.sh
```

Windows app, in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run-m4-windows.ps1
```

Default validation identity split:

| Platform | Account | Peer | Endpoint suffix |
|---|---|---|---|
| Windows | `acct-alice-m4` | `acct-bob-m4` | `windows-endpoint` |
| Android | `acct-bob-m4` | `acct-alice-m4` | `android-endpoint` |

Default database:

```text
<m4-regression-db>
```

Default runtime:

```text
SIGRELAY_RUNTIME=spacetimedb-http-m4
```

The Flutter app currently treats `spacetimedb-http-m4` as an alias for the established Rust/libsignal + SpacetimeDB validation path whose internals now use M4 CRDH/private-route semantics.

## Useful environment overrides

```bash
# Android launch scripts auto-detect the Mac's LAN IP by default.
# Override if needed, for example when using adb reverse or Tailscale on the phone.
export SIGRELAY_SPACETIMEDB_URI="http://${SIGRELAY_RELAY_HOST}:3000"
export SIGRELAY_SPACETIMEDB_DATABASE='<m4-regression-db>'
export SIGRELAY_FLUTTER_DEVICE='<flutter-device-id>'
```

Per-client identity overrides:

```bash
export SIGRELAY_CURRENT_ACCOUNT_ID='acct-bob-m4'
export SIGRELAY_CURRENT_ACCOUNT_LABEL='M4 Phone Bob'
export SIGRELAY_PEER_ACCOUNT_ID='acct-alice-m4'
export SIGRELAY_PEER_ACCOUNT_LABEL='M4 Windows Alice'
export SIGRELAY_CURRENT_ENDPOINT_ID='<bob-endpoint-id>'
export SIGRELAY_CURRENT_LOCATOR_LOOKUP_VALUE='m4loc-acct-bob-m4'
export SIGRELAY_PEER_LOCATOR_LOOKUP_VALUE='m4loc-acct-alice-m4'
```

## M4-008 validation checklist

1. Build/stage Android and Windows native bridge libraries.
2. Start/publish a fresh SpacetimeDB database using the current backend module.
3. Launch Windows as Alice and Android as Bob with the M4 scripts.
4. Validate request-only first contact:
   - Alice/Bob can initiate contact without app-facing raw endpoint IDs.
   - First-contact request path does not require CRDH/bootstrap material.
5. Validate first reciprocal message establishes the route.
6. Validate subsequent bidirectional sends use established CRDH routing.
7. Restart one or both clients and confirm durable local protocol/readable state still works.
8. Inspect public/client-readable backend views:
   - `ciphertext_envelope` has no raw endpoint IDs.
   - private route/lineage/endpoint metadata remains in private tables only.
9. Record findings and split blockers before M4 closeout.

## 2026-05-08 M4 full validation suite result

Result: pass.

A later full validation-suite pass used fresh accounts and a fresh database:

- Result file: `docs/validation/results/2026-05-08-m4-private-addressing-full.md`
- Database: `<full-validation-db>`
- Identity: `<database-identity>`
- Clients: Windows/Alice `<alice-account-id>` and Android/Bob `<bob-account-id>`
- Covered: fresh first contact, reciprocal pending-route establishment, bidirectional established sends, Android and Windows restart/durability, public/private SQL inspection, raw endpoint exposure search, and live negative privacy probes.
- The live nonexistent-recipient negative probe found and fixed a first-contact sink lookup crash; final code commit: `be6a441 fix: make first-contact sink lookup live-safe`.

## 2026-05-08 M4-008 validation result

Result: pass.

Observed setup:
- Backend: local SpacetimeDB on `0.0.0.0:3000`, database `<m4-regression-db>`.
- Windows: `acct-alice-m4` / `M4 Windows Alice`.
- Android: `acct-bob-m4` / `M4 Phone Bob`.
- Android reached the Mac backend through the Mac LAN IP; the phone could not route to the macOS development host's Tailscale IP during this run.

Observed flow:
- Both clients initialized successfully after backend/runtime fixes.
- Android/Bob and Windows/Alice sent messages back and forth successfully.
- The backend accepted ciphertext envelopes routed by CRDH and without raw endpoint IDs.

Public backend visibility check:
- `direct_conversation` was publicly queryable and contained only the canonical conversation row.
- `ciphertext_envelope` was publicly queryable and contained sender/recipient account IDs, conversation IDs, non-routing protocol metadata, and delivery state.
- Private tables such as `account_endpoint`, `contact_route_device_handle`, and `ciphertext_envelope_route_metadata` rejected public SQL access.
- Public ciphertext metadata did not expose raw endpoint IDs. Later M5 hardening also removed the redundant public CRDH metadata key; CRDH remains the submit-routing handle and private route metadata seam.

Issues caught during validation:
- Duplicate generated SpacetimeDB index names prevented initial publish.
- Android could not reach the Mac's Tailscale IP and needed a LAN-reachable backend URI.
- SpacetimeDB JS runtime does not expose global `crypto`; opaque token generation must use `ctx.random.fill(...)`.
- Removed explicit unique indexes still had stale runtime lookup calls; these were replaced with generated unique-column finders.
