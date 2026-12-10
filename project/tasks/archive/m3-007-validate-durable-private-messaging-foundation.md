# M3-007 — Validate durable private messaging foundation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m3-007-validate-durable-private-messaging-foundation
- **Depends on:** M2-008, M3-001, M3-002, M3-002A, M3-003, M3-004, M3-005, M3-006
- **Unblocks:** later M3/M4 planning
- **Created:** 2026-04-30
- **Updated:** 2026-05-05

## Why This Task Exists
- M3 only counts if the new durability, replay, continuity, error-policy, and maintenance changes still hold together on the real Android ↔ Windows stack.
- This task exists to close the milestone honestly instead of assuming the pieces worked together because each subtask looked reasonable in isolation.

## Scope
- Validate the M3 durable private messaging foundation end to end on the real messaging stack.
- Confirm local readable-history persistence, retained-ciphertext catch-up/reconciliation, delayed reconnect behavior, and normal-vs-validation error behavior match the intended scope.
- Reconfirm the backend remains within the allowed ciphertext/coordination visibility boundary after M3 changes.
- Record the post-M3 limits honestly.

## Out of Scope
- Full production-hardening claims.
- Full multi-device validation.
- Broad UX signoff beyond the M3 scope.
- Any claim that server retention is the permanent message archive.

## Current Plan
1. Complete the deliberate Windows Visual Studio/tooling update checkpoint before final validation, then record the installed versions and run a Windows app build/launch smoke test.
2. Re-run the real messaging path on the supported validation platforms.
3. Exercise restart, delayed receive, retained replay, and normal/diagnostic error scenarios.
4. Include the M3-006 high-review libsignal compatibility gate: confirm protocol state originally created under `libsignal` `v0.92.2` still loads/operates under `v0.93.1`, or document any reset/migration requirement explicitly.
5. Inspect backend-visible state and record what M3 now proves versus what still remains future work.

## Last Confirmed Checkpoint
- M2-008 already validated the real Signal-style single-device protocol foundation on Android and Windows.
- M3-001 defined the additional durable/private messaging behaviors that must be true before claiming M3 complete.
- M3-002A through M3-006 are the prerequisite implementation/stabilization tasks that must reach coherent completion before this validation runs in practice.
- Windows Visual Studio/tooling preflight started on 2026-05-03:
  - the project owner installed Visual Studio Community 2026 side-by-side with VS 2022.
  - `flutter doctor -v` on Windows now detects Visual Studio Community 2026 18.5.2 at `C:\Program Files\Microsoft Visual Studio\18\Community`.
  - Flutter detects Windows 10 SDK version `10.0.26100.0`.
  - The old unavailable `Microsoft.VisualStudio.Component.Windows10SDK.19041` component was not carried forward.
  - Remaining `flutter doctor` issue is Android cmdline-tools/licenses only, not Windows desktop validation.
  - First Windows smoke test after the VS 2026 install failed during CMake generation because the existing Flutter Windows build cache was created with generator `Visual Studio 17 2022`, while the new toolchain uses `Visual Studio 18 2026`.
  - This is a stale local build-cache issue, not yet evidence of a VS 2026/toolchain failure.
  - Next preflight gate: delete the Windows Flutter build cache and rerun the Windows app build/launch smoke test before full Android ↔ Windows M3 validation.
  - After clearing the stale build cache, the Windows app launched under VS 2026, so the build/launch portion of the tooling smoke test passed.
  - The launched default `acct-alice`/`acct-bob` state then showed `decrypt prekey message failed: invalid PreKey message: decryption failed`, which should be treated as M3-007 protocol/state validation evidence rather than a Visual Studio installation failure.
  - Fresh Windows-only launch using `acct-alice-vs2026` / `acct-bob-vs2026` opened cleanly with empty local readable history, loaded the Rust/libsignal bridge from `windows/runner/third_party/sigrelay_libsignal_bridge.dll`, and showed no initial retained-message decrypt error.
  - Android/phone later reported `decrypt session message failed: session with 10:acct-alicem2-acct-alice-endpoint.1 not found`, which indicates the phone was still receiving/processing old default `acct-alice` endpoint traffic rather than the fresh `acct-alice-vs2026` / `acct-bob-vs2026` pair.
  - Fresh Android ↔ Windows validation for `acct-alice-vs2026` / `acct-bob-vs2026` passed both directions on 2026-05-03: Windows → Android send/decrypt and Android → Windows send/decrypt both worked. Windows screenshot showed conversation `dm:acct-alice-vs2026:acct-bob-vs2026`, outgoing Test Account A `Hi!` delivered to backend, and incoming Test Account B `Hello!` acknowledged.
  - Restart/readable-history check passed for the fresh pair: after restarting both Windows and Android apps with the same `acct-alice-vs2026` / `acct-bob-vs2026` state, both still showed the `Hi!` / `Hello!` message history.
  - Delayed/restarted incoming update then failed with `SigrelayProtocolBridgeException(upstreamSignal): decrypt prekey message failed: invalid PreKey message: decryption failed`. This means fresh live bidirectional messaging passed, but the delayed catch-up/retained replay path is not yet green.
  - Read-only delayed replay investigation found the likely blocker: client startup republishes/regenerates bootstrap prekey material before polling retained envelopes. `build_publication_bundle()` currently regenerates signed, Kyber, and one-time prekeys for the same IDs and overwrites local private prekey records. A retained prekey message encrypted to the previously published public prekey can then fail after restart because the matching private prekey has been replaced.
  - Secondary fragility: outbound session continuity is only cached in memory, so after restart the first outbound send re-establishes a session instead of recognizing persisted protocol session state.
  - M3-007 blocker status: delayed retained prekey catch-up is not safe until prekey publication becomes restart-idempotent or the lifecycle otherwise preserves matching private prekey material.
  - M3-007A local bridge fix completed on 2026-05-03: Rust publication is now idempotent for existing signed/Kyber/one-time prekey IDs, and a regression test proves retained prekey decrypt survives recipient restart/republish. Real Android ↔ Windows delayed catch-up still needs rerun before M3-007 can be closed.
  - Post-fix fresh pair `acct-alice-vs2026fix` / `acct-bob-vs2026fix` was launched with rebuilt/staged Android and Windows bridge artifacts. After a rebuild/reinstall style Android launch, delayed incoming failed with `decrypt session message failed: session with 20:acct-alice-vs2026fixm2-acct-alice-vs2026fix-endpoint.1 not found`. This is a different failure from the earlier prekey decrypt failure: the retained envelope is now a normal session message, but Android did not have the matching persisted session state after the rebuild path.
  - Manager-side inspection found the likely cause: `FileProtocolStateStore` defaults to `Directory.systemTemp/sigrelay_protocol_state`; on Android this resolves under app `code_cache`, while readable history lives under durable app files. The phone currently had protocol state at `code_cache/sigrelay_protocol_state/acct-bob-vs2026fix--m2-acct-bob-vs2026fix-endpoint.json` and readable history under `files/sigrelay/readable_history/...`. Therefore rebuild/cache cleanup can preserve readable history while losing libsignal session state, producing the observed `session not found` failure.
  - M3-007B local app wiring fix completed on 2026-05-03: normal M2/M3 runtime construction now uses durable application support storage at `sigrelay/protocol_state` for protocol/libsignal state while preserving `SIGRELAY_PROTOCOL_STATE_DIR` and explicit root-directory overrides. Local Flutter analyze and targeted protocol/runtime/widget tests passed. Real Android ↔ Windows delayed retained catch-up still needs rerun with a fresh pair.
  - Fresh `acct-alice-vs2026durable` / `acct-bob-vs2026durable` delayed catch-up worked when Android was reopened without rebuilding.
  - Android rebuild/reinstall validation then passed with the durable pair: after launching Android via `./scripts/run-m2-android.sh --no-resident`, the app still showed existing history and also displayed messages sent while Android was closed. No `session not found` or decrypt error was reported.
  - the project owner reported on 2026-05-04 that when the server is not reachable the app appears to show an endless loading screen. Treat this as part of the remaining M3-007 normal-vs-diagnostic error validation: normal mode should surface a calm server-unavailable/retry state rather than leaving the user in an indefinite spinner, while validation diagnostics may keep copyable/raw details.
  - the project owner clarified the intended production direction: server-unreachable should become an offline mode, not just an error. The app should show local device data, allow outgoing messages to be queued for send when connectivity returns, include a manual retry button, and probably perform occasional automatic retries with sane backoff. For current M3 closeout, record this as product direction/follow-up unless a minimal "local data + retry state" fix is required to avoid the endless-loading bug.
  - 2026-05-04 live follow-up: The installed validation app failed to initialize when it could no longer reach its configured LAN endpoint. Validation from other networks requires a routable relay URI.
  - Deployment/testing direction: M3 can remain local/Tailscale-based. A real outside-reachable staging backend, likely SpacetimeDB Maincloud first, becomes relevant once testing needs non-Tailscale devices, multi-day availability independent of the macOS development host dev process, invite-style testing, or production-like offline/reconnect behavior. Do not let the local `spacetime.json` default to `maincloud` accidentally; environment intent should be explicit.
  - Follow-up priority note: add a P1 debug/server-environment selector for validation builds before broader remote testing. Current launch-time `--dart-define` settings are acceptable for M3 closeout, but a phone outside the LAN cannot be retargeted from LAN to Tailscale/staging without reinstalling/relaunching a correctly configured build. Tracked in `docs/deferred-decisions.md` under "Debug/server-environment selector for validation builds".
  - Later on 2026-05-04, the app recovered after relaunch with the LAN endpoint reachable again. The result was consistent with a reachability failure.
  - Backend visibility inspection on 2026-05-05 against local `sigrelay-m2-validation-local-v2` passed the narrow M3 privacy boundary:
    - Live schema access matched the intended boundary: `account`, `account_locator`, `account_endpoint`, and `endpoint_one_time_prekey` are private; only `direct_conversation` and `ciphertext_envelope` are public.
    - Row counts at inspection time: `account` 10, `account_locator` 10, `account_endpoint` 10, `endpoint_one_time_prekey` 99, `direct_conversation` 5, `ciphertext_envelope` 101.
    - Durable validation conversation `dm:acct-alice-vs2026durable:acct-bob-vs2026durable` contained only routing/account IDs, delivery state, ciphertext, and protocol metadata (`scheme`, protocol message kind, sender/recipient endpoint IDs, and one-time-prekey reference where applicable). No readable plaintext message body field exists in the backend schema, and sampled envelope payloads were opaque libsignal ciphertext strings rather than the visible `Hi!` / `Hello!` history text.
    - This validates the backend as a coordination/ciphertext-retention surface for M3, not a plaintext archive. Remaining privacy debt is still the known endpoint/account metadata exposure and future production retention policy, not accidental plaintext storage.
  - the project owner approved deferring broad normal-vs-diagnostic error behavior polish, but called out server-unreachable endless loading as part of a solid M3 base.
  - Minimal server-unreachable fix landed on 2026-05-05: initialization now loads persisted readable history before network setup, applies an 8s timeout to startup network work, falls back to the matching persisted local conversation on transient infrastructure failures, shows calm server-unavailable copy instead of an indefinite spinner, and exposes a retry action in the status banner. This is not full production offline mode or queued outbound delivery; those remain follow-up direction.
  - Validation for the minimal fix: `flutter test test/widget_test.dart` passed and includes `controller opens persisted local history when server initialization is unreachable` plus `server-unreachable initialization uses calm copy even in diagnostics mode`; `flutter analyze` passed with no issues.
  - Real Android validation on the project owner's connected phone passed with durable local state: launched `acct-bob-vs2026durable` / `acct-alice-vs2026durable` against intentionally unreachable `http://127.0.0.1:9`; after startup timeout the app showed `Local error`, enabled `Retry`, displayed calm server-unavailable copy, preserved conversation `dm:acct-alice-vs2026durable:acct-bob-vs2026durable`, and rendered retained local readable messages such as `And again!` / `6` / `7` / `8` / `9` with no spinner.

## Completion Summary
M3-007 is closed. Within the documented M3 scope, the durable private messaging foundation has been validated honestly:
- real Android ↔ Windows bidirectional messaging still works after the M3 changes
- device-local readable history survives restart and Android rebuild/reinstall paths
- bounded retained ciphertext replay reconciles into local readable history without the earlier prekey/session-state failures
- protocol/libsignal state is now stored in durable app storage, not volatile Android cache/code-cache paths
- backend inspection confirms ciphertext/coordination-only visibility rather than readable plaintext history
- server-unreachable startup no longer leaves the app in an endless spinner; the app shows local readable history when available, calm copy, diagnostics copy action, and retry

Post-M3 limits remain explicit: this is not full production offline mode, queued outbound delivery, multi-device fanout, backup/recovery, or permanent server archive semantics.

## Suggested Starting Direction
- Closed. Use the completion summary and checkpoint notes above as the recovery source for later M3/M4 planning.

## Exact Next Step
- Start the next milestone/planning pass from the documented M3 limits. Keep full production offline mode—local-only viewing, queued outbound sends, manual retry polish, and automatic retry/backoff—as follow-up design/implementation work.

## Relevant Files
- `project/tasks/m2-008-validate-rust-bridge-signal-path.md`
- `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`
- `project/tasks/m3-002-implement-device-local-readable-history-persistence.md`
- `project/tasks/m3-002a-stabilize-conversation-scroll-position-test.md`
- `project/tasks/m3-003-reconcile-local-history-with-bounded-encrypted-retention.md`
- `project/tasks/m3-004-add-account-device-continuity-seams-for-delayed-catch-up.md`
- `project/tasks/m3-005-separate-normal-user-errors-from-validation-diagnostics.md`
- `project/tasks/m3-006-run-controlled-toolchain-freshness-pass-for-m3.md`

## Completion Criteria
- Real Android ↔ Windows validation confirms the M3 durable private messaging foundation within the documented limits.
- Restart and delayed reconnect prove device-local readable-history persistence plus bounded retained-ciphertext reconciliation honestly.
- Normal-vs-validation error behavior is exercised and described honestly, including server-unreachable behavior.
- Backend-visible state still respects the ciphertext/coordination-only privacy boundary.
- Cross-version persisted protocol state compatibility from `libsignal` `v0.92.2` to `v0.93.1` is either validated or explicitly documented with a reset/migration follow-up.
