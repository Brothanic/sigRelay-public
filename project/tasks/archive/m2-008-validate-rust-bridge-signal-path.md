# M2-008 — Validate Rust-bridge Signal path

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m2-008-validate-rust-bridge-signal-path
- **Depends on:** M2-005, M2-006, M2-007
- **Unblocks:** later M2/M3 planning and implementation
- **Created:** 2026-04-24
- **Updated:** 2026-04-29

## Why This Task Exists
- M2 only counts if the chosen custom Rust-bridge protocol path works in reality across the intended app/backend stack.
- This task exists to validate that the first real Signal-style bootstrap and message path actually functions between the target test accounts and platforms.

## Scope
- Validate the full M2 direct-message bootstrap and encrypted message path.
- Confirm the Rust bridge, Flutter wiring, backend bootstrap coordination, and shared-core protocol seam behave together honestly.
- Verify backend-visible state stays within the allowed M2 limits.

## Out of Scope
- Full production-hardening.
- Trust UX polish.
- Multi-device realism beyond M2.
- Broader product completeness claims.

## Current Plan
1. Use two test accounts on the intended validation platforms.
2. Establish a real session through the M2 bootstrap path.
3. Exchange encrypted messages end to end.
4. Confirm the server only sees allowed coordination/public/ciphertext-visible state.
5. Confirm the earlier bridge-level and persistence tests line up with observed end-to-end behavior rather than contradicting it.

## Last Confirmed Checkpoint
- M2 is scoped as a single-device, 1-to-1, proper Signal-protocol foundation milestone.
- The implementation path is a sigRelay-owned Rust bridge over upstream libsignal Rust crates.

## Questions This Task Must Answer
- Can the two M2 test clients establish a real session and exchange messages through the full stack?
- Does state survive the intended restart/rehydration boundaries honestly enough for the M2 slice?
- Does the backend remain within the allowed visibility boundary?
- Does the sender learn only the agreed counterparty/bootstrap/routing information and not private recipient state or broader device/account inventory?

## Suggested Starting Direction
- Validate the narrow real thing, not a padded demo.
- Be explicit about what worked, what did not, and what remains deferred.
- Treat end-to-end validation as the top layer of a test stack, not the first time the protocol path is exercised.

## Exact Next Step
- Execute the validation checklist below, starting with repo/runtime readiness and backend bootstrap validation before live Android ↔ Windows messaging.

## Validation Checklist — 2026-04-28

### Phase 0 — Repo/runtime readiness
- [x] Confirm repo is on `task/m2-008-validate-rust-bridge-signal-path` with a clean starting tree.
  - Result: branch confirmed; working tree contains the intentional M2-008 checklist/board edits plus one Flutter keyboard-autoscroll fix from Phase 0 verification.
- [x] Re-run local static checks for touched M2 layers:
  - [x] Rust bridge tests from `native/libsignal_bridge/`.
    - Passed: `cargo test --offline` — 5 tests passed.
  - [x] shared-core Dart analyze/test from `packages/shared_core/`.
    - Passed: direct SDK `dart analyze` and `dart test` — 10 tests passed.
  - [x] Flutter app Dart analyze/test from `apps/flutter_app/` where cache permissions allow.
    - Previous pre-wiring checkpoint had passed `flutter test` after the keyboard-inset autoscroll fix landed.
    - Current M2-wiring checkpoint passed after regenerating the stale Windows-synced `.dart_tool/package_config.json` locally:
      - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart pub get --offline`
      - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format lib test`
      - `PUB_CACHE=$HOME/.pub-cache /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`
    - `flutter test` could not be rerun in this sandbox because the Flutter wrapper still attempted to write `/opt/homebrew/share/flutter/bin/cache/engine.stamp` and failed with `Operation not permitted`.
  - [x] backend SpacetimeDB module build from `backend/spacetimedb/module/`.
    - Passed: `npm install`, `npm exec -- tsc -p tsconfig.json --noEmit`, and `spacetime --config-path /tmp/sigrelay-spacetime-cli.toml build`.
- [x] Confirm Android and Windows native bridge artifacts are present or rebuildable for target runtime.
  - Windows: the project owner built `sigrelay_libsignal_bridge.dll` after installing `protoc`, copied it to `apps/flutter_app/windows/runner/third_party/`, and launched `scripts/run-m2-windows.ps1` successfully.
  - Android: installed rustup on the macOS development host, added `aarch64-linux-android`, built the bridge with the Android NDK linker, and staged `apps/flutter_app/android/app/src/main/jniLibs/arm64-v8a/libsigrelay_libsignal_bridge.so`.
  - Current app wiring checkpoint: the M2 launchers now select explicit `SIGRELAY_RUNTIME=spacetimedb-http-m2`, and the conversation banner/runtime path no longer falls back to the M1 base64 cipher when M2 is requested.

### Phase 1 — Backend bootstrap path
- [x] Start/publish the SpacetimeDB backend module for the validation environment.
- [x] Create or reset two known test accounts for Android and Windows.
- [x] Publish each endpoint's M2 public bootstrap material:
  - [x] opaque `endpointId`
  - [x] `registrationId`
  - [x] public identity key
  - [x] signed prekey + signature
  - [x] public Kyber prekey material
  - [x] public one-time prekeys
- [x] Resolve each known-counterparty locator to a bootstrap bundle.
- [x] Confirm bootstrap bundle contains only allowed public/account/endpoint material.
- [x] Confirm backend does not expose private keys, sessions, ratchets, trust decisions, raw libsignal device IDs, or public device inventory.

### Phase 2 — Android ↔ Windows live path
- [x] Launch Android client with the Rust protocol bridge loaded.
- [x] Launch Windows client with the Rust protocol bridge loaded.
- [x] Confirm both clients use the M2 protocol engine path, not the M1 demo/base64 encryption path.
- [x] Establish or confirm a session from Android to Windows using the resolved bootstrap bundle.
- [x] Send first Android → Windows message as a real prekey/protocol message.
- [x] Confirm Windows decrypts the message and persists updated opaque engine state.
- [x] Send Windows → Android reply as a session/protocol message.
- [x] Confirm Android decrypts the reply and persists updated opaque engine state.
- [x] Send at least one follow-up message after initial session establishment.

### Phase 3 — Prekey, sender, and backend visibility checks
- [x] Confirm referenced one-time prekey is consumed atomically on first encrypted send.
- [x] Confirm repeated later prekey references after first consumption are accepted idempotently by the backend and left to recipient libsignal validation, rather than causing HTTP 500.
- [x] Inspect backend-visible bootstrap data and ciphertext-envelope metadata and confirm it remains limited to agreed M2-visible state:
  - [x] derived locator lookup value / account resolution state
  - [x] opaque `accountId` and current opaque `endpointId`
  - [x] public identity key
  - [x] `registrationId` required by libsignal bundle construction
  - [x] signed prekey public material + signature
  - [x] public Kyber prekey material + signature
  - [x] public one-time prekey id/material until consumed
  - [x] ciphertext bytes and routing/delivery metadata required for M2
- [x] Confirm backend does **not** see plaintext, private keys, session records, ratchet state, trust decisions, local readable history, raw libsignal device IDs, phone/email/profile fields, or public device inventory.
- [x] Inspect sender-visible bootstrap/session inputs and confirm sender learns only the agreed counterparty bootstrap/routing material:
  - [x] recipient `accountId` after resolving a valid known locator
  - [x] recipient opaque `endpointId`
  - [x] recipient public identity key
  - [x] recipient `registrationId`
  - [x] recipient signed prekey public material + signature
  - [x] recipient public Kyber prekey material + signature
  - [x] one recipient public one-time prekey id/material when available
- [x] Confirm sender does **not** learn recipient private keys, sessions, ratchets, local storage, trust decisions, readable history, raw libsignal device IDs, device list/inventory, unrelated account metadata, phone/email/profile fields, blocked/contact-policy state, or discovery results beyond the known-counterparty locator flow.

### Phase 4 — Restart/rehydration
- [x] Restart Android client and verify local opaque protocol state reloads.
- [x] Restart Windows client and verify local opaque protocol state reloads.
- [x] Send another message after restart without requiring a fresh bootstrap unless expected.
- [x] Document any restart/state limitation honestly if target runtime blocks full verification.

### Phase 5 — Completion notes
- [x] Record exact devices/runtimes used.
- [x] Record commands/builds run and their results.
- [x] Record screenshots/log snippets only if useful and non-sensitive.
- [x] Update this task with what worked, what failed, and what remains deferred.
- [x] Update `project/board.md` to `done` or an honest blocked/partial status.
- [x] Commit the validation result if the task reaches a coherent checkpoint.

## 2026-04-28 Runtime Artifact Checkpoint
- Windows Rust bridge artifact was built successfully after adding `protoc`; Windows app launched through the M2 launcher and reached the conversation screen.
- Started local SpacetimeDB on `0.0.0.0:3000`, fixed duplicate backend index definitions that blocked publish, and republished `sigrelay-m2-validation-local`.
- Installed rustup on the macOS development host and added the `aarch64-linux-android` target.
- Built Android bridge artifact with the local Android NDK linker and staged it at `apps/flutter_app/android/app/src/main/jniLibs/arm64-v8a/libsigrelay_libsignal_bridge.so`.
- This checkpoint originally exposed the key validation gap: the Flutter conversation controller still wired `spacetimedb-http` to the M1 `MilestoneBase64CipherService`, so the native M2 runtime loaded separately without driving the visible UI path.

## 2026-04-28 Launcher Script Update
- Added M2-specific launchers based on the M1 validation scripts:
  - `scripts/run-m2-android.sh`
  - `scripts/run-m2-android-debug.sh`
  - `scripts/run-m2-windows.ps1`
- M2 launchers default to `sigrelay-m2-validation-local`, preserve the Android/Windows account roles from M1, and support environment-variable overrides for endpoint, database, account labels, target device, Android ABI, and Windows bridge library path.
- Android launchers verify `android/app/src/main/jniLibs/<abi>/libsigrelay_libsignal_bridge.so` exists before running.
- Windows launcher verifies `windows/runner/third_party/sigrelay_libsignal_bridge.dll` or `SIGRELAY_PROTOCOL_BRIDGE_LIBRARY` exists, then passes `SIGRELAY_PROTOCOL_BRIDGE_LIBRARY` into Flutter.
- Validation performed here: `bash -n scripts/run-m2-android.sh scripts/run-m2-android-debug.sh`. PowerShell parsing could not be run on this Mac because `pwsh` is not installed.

## 2026-04-28 M2 App Wiring Checkpoint
- Closed the app-side validation gap with the narrowest honest wiring slice in `apps/flutter_app/`:
  - added an explicit `spacetimedb-http-m2` runtime mode selected by the M2 launchers instead of reusing the M1 bridge mode
  - made explicit M2 mode refuse initialization when the Rust/libsignal `ProtocolEngine` is unavailable, rather than silently falling back to `MilestoneBase64CipherService`
  - added `SigrelayProtocolCipherService` to publish local bootstrap material, resolve peer bootstrap bundles by locator, establish sessions through `ProtocolEngine`, encrypt/decrypt through the Rust bridge, and stamp the required M2 backend metadata keys onto ciphertext envelopes:
    - `sigrelay_protocol_message_kind`
    - `sigrelay_protocol_sender_endpoint_id`
    - `sigrelay_protocol_recipient_endpoint_id`
    - `sigrelay_protocol_referenced_one_time_prekey_id` when present
  - added a simple file-backed local opaque protocol-state store under the system temp directory (overrideable with `SIGRELAY_PROTOCOL_STATE_DIR`)
  - kept readable message history in-memory and changed the M2 incoming poller to skip self-sent retained envelopes, so restart validation is still limited to protocol-state continuity rather than full message-history restoration
  - extended the Dart SpacetimeDB HTTP bridge with `publish_endpoint_bootstrap` and `resolve_bootstrap_bundle_by_locator` calls plus tolerant response-shape decoding for the bootstrap bundle result
- Updated M2 launchers to pass:
  - `SIGRELAY_RUNTIME=spacetimedb-http-m2`
  - `SIGRELAY_CURRENT_ENDPOINT_ID`
  - `SIGRELAY_CURRENT_LOCATOR_LOOKUP_VALUE`
  - `SIGRELAY_PEER_LOCATOR_LOOKUP_VALUE`
- Added focused Flutter-side tests for:
  - the explicit M2 refusal path without a protocol engine
  - protocol metadata mapping into submitted backend envelopes

## Current Honest State After This Checkpoint
- The visible Flutter conversation send/decrypt path is now wired to the Rust/libsignal protocol engine in explicit M2 mode instead of the M1 base64 cipher service.
- Local opaque protocol state now has a real persistence seam suitable for the live restart check.
- The follow-up two-device Android ↔ Windows runtime validation was completed on 2026-04-29 against `sigrelay-m2-validation-local-v2`; results are recorded below.


## 2026-04-29 Live M2 Validation Result
- Validation database: `sigrelay-m2-validation-local-v2` on local SpacetimeDB at `0.0.0.0:3000`.
- Test conversation: `dm:acct-alice:acct-bob`.
- Platforms/accounts:
  - Android device `<device-serial>` as `acct-alice` / `m2-acct-alice-endpoint`.
  - Windows desktop app as `acct-bob` / `m2-acct-bob-endpoint`.
- Live Android ↔ Windows messaging passed in both directions using the explicit `spacetimedb-http-m2` runtime and Rust/libsignal bridge path.
- Burst/spam sends passed after fixing desktop composer focus retention and backend repeated-prekey-reference handling.
- App restart passed without protocol-state errors.
- Delayed receive passed in both directions:
  - desktop sent while Android was closed; messages appeared/decrypted when Android launched
  - Android sent while desktop was closed; messages appeared/decrypted when desktop launched
- Simultaneous sends from both devices produced coherent chat views without protocol-state corruption, duplicate-decrypt failures, old-counter failures, or missing-session failures.
- Current honest limitation: readable plaintext history is still backed by the Flutter `InMemoryReadableHistoryStore`; app restart validation proves opaque protocol-state continuity and retained-ciphertext catch-up, not durable local readable-history storage. Durable local readable history is now recorded as an early M3 priority.

## 2026-04-29 Backend Visibility Inspection
SpacetimeDB inspection against `sigrelay-m2-validation-local-v2` showed:

- `account`: 2 rows
- `account_endpoint`: 2 rows
- `direct_conversation`: 1 row
- `ciphertext_envelope`: 70 rows after live testing
- `endpoint_one_time_prekey`: 20 rows remaining
- endpoints present:
  - `m2-acct-bob-endpoint` for `acct-bob`, registration id `10794`, signed prekey id `1`, Kyber prekey id `1`
  - `m2-acct-alice-endpoint` for `acct-alice`, registration id `3567`, signed prekey id `1`, Kyber prekey id `1`

Recent envelope rows store canonical `server_message_id`, `client_message_id`, sender/recipient account ids, delivery state, base64 ciphertext, and M2 metadata such as:

- `scheme = sigrelay-m2-rust-libsignal`
- `sigrelay_protocol_message_kind = session`
- `sigrelay_protocol_sender_endpoint_id`
- `sigrelay_protocol_recipient_endpoint_id`

The backend-visible schema/data remains within the intended M2 boundary: coordination identifiers, public bootstrap material, ciphertext, delivery state, and protocol metadata needed for routing/session setup. The inspected backend state did not include plaintext, private keys, session records, ratchet state, trust decisions, local readable history, raw libsignal device IDs, phone/email/profile fields, or public device inventory.

## 2026-04-29 Fixes Landed During Live Validation
- Fixed SpacetimeDB HTTP snake_case bootstrap payload fields.
- Fixed tolerant product-array/HTTP response decoding for bootstrap publish/resolve paths.
- Reset validation to fresh database `sigrelay-m2-validation-local-v2` instead of destructively clearing old test data.
- Skipped duplicate retained-message decrypt in shared core.
- Skipped already acknowledged inbound retained envelopes and only marked inbound received after successful local handling.
- Serialized protocol-state mutations through the Flutter protocol cipher service.
- Made repeated references to an already-consumed one-time prekey backend-idempotent instead of fatal.
- Generalized the M1-specific conversation input hint.
- Added sticky-bottom autoscroll and desktop composer focus retention for burst testing.
- Deferred normal-vs-validation error surfacing policy and prioritized durable local readable history/toolchain freshness in M3 planning.

## Final M2-008 Conclusion
M2-008 is complete. The project can honestly claim a first real single-device, 1-to-1 Signal-protocol foundation slice across Android, Windows, Flutter, the Rust/libsignal bridge, shared-core seams, and SpacetimeDB coordination. The claim remains intentionally narrow: production hardening, durable local readable history, broader account/device realism, and polished error/product behavior remain future M3+ work.

## Relevant Files
- `project/tasks/m2-002-define-m2-protocol-contract.md`
- `project/tasks/m2-005-build-rust-libsignal-bridge-for-m2.md`
- `project/tasks/m2-006-wire-flutter-protocol-engine-and-platform-loading.md`
- `project/tasks/m2-007-add-backend-bootstrap-and-prekey-coordination.md`
- `project/tasks/m2-008-validate-rust-bridge-signal-path.md`

## Completion Criteria
- Two test accounts can complete the real M2 bootstrap and encrypted messaging path.
- Validation notes honestly describe the implemented scope and observed backend visibility.
- End-to-end findings are consistent with the expected bridge-level, persistence, and trust-hook behavior tested earlier.
- M2 can be claimed as the first real Signal-protocol milestone without theatrical exaggeration.
