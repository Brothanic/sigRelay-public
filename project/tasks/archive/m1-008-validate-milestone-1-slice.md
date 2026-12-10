# M1-008 — Validate milestone-1 two-account encrypted messaging slice

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** project owner and the development manager
- **Branch:** task/m1-008-validate-milestone-1-slice
- **Depends on:** M1-002, M1-003, M1-004, M1-005, M1-006, M1-007, M1-009
- **Unblocks:** none
- **Created:** 2026-04-16
- **Updated:** 2026-04-19

## Why This Task Exists
- Milestone 1 is only real if the intended two-account encrypted text slice can actually be exercised and checked against the written contract.
- This task exists to validate what the slice truly proves, not to flatter ourselves into thinking a vertical slice automatically means mature protocol security.

## Scope
- Exercise the milestone-1 flow between two test accounts on single devices.
- Check that the backend stores/routs ciphertext-visible state rather than plaintext content.
- Check that readable history remains device-local across app restarts.
- Record what was validated versus what remains explicitly deferred.

## Out of Scope
- Claiming final protocol security.
- Multi-device validation.
- Broad UX polish or production-hardening.
- Pretending Milestone 1 proves Milestone 2 protocol work.

## Current Plan
1. Use `M1-002` and `M1-003` as the validation baseline.
2. Exercise the built slice through the real `spacetimedb-http` runtime path on a normal local machine/runtime.
3. Record observed behavior honestly, including gaps and deferred work.

## Proposed Local Validation Procedure
1. Start the local SpacetimeDB dev server using the workspace-side runtime.
2. Publish the current `backend/spacetimedb/module/` to the local database used for the validation run.
3. Launch one Flutter app instance configured for account A in `spacetimedb-http` mode.
4. Launch a second Flutter app instance configured for account B in `spacetimedb-http` mode.
5. Create or load the direct conversation between the two accounts.
6. Send a message from account A to account B and record:
   - whether plaintext appears only in the sender/receiver app state
   - whether the backend-visible row contains ciphertext-visible fields rather than readable plaintext
   - whether a canonical backend message ID is returned and reflected in the UI state
7. Confirm account B receives the message through the current polling-based bridge path.
8. Reply from account B to account A and repeat the same checks in the opposite direction.
9. Restart at least one app instance and record what survives versus what is lost, especially the current in-memory readable-history limitation.
10. Write down exactly what was validated, what was merely inferred, and what still remains deferred.

## Last Confirmed Checkpoint
- `M1-002` defined the milestone-1 contract.
- `M1-003` defined the flow contract.
- `M1-004` through `M1-007` completed the shared-core, backend, adapter, and Flutter shell slices.
- `M1-009` added a bridge-capable Flutter runtime path using a Dart-native SpacetimeDB HTTP client for M1 create/send/ack/polling flow.

## Mechanically Known Successful Actions
- Created this task file.
- Added `M1-008` to `project/board.md` as the eventual validation task for the milestone slice.
- Verified the Flutter side of `M1-009` is at least analysis-clean with `dart analyze lib test`.
- Confirmed Android tooling on the macOS development host is now installed enough to detect the project owner's phone in `flutter devices`.
- Restarted the local workspace-side SpacetimeDB dev server and published the current backend module to the fresh validation database `sigrelay-m1-validation-local`.
- Applied the machine-local Flutter workaround `scripts/fix-flutter-impellerc.sh apply`, then rebuilt and launched the Android client successfully from the macOS development host.
- Live-ran the Android client against the local SpacetimeDB module and fixed the response/request shape mismatches exposed by the real runtime:
  - `submit_ciphertext_envelope` timestamp argument `[6]` had to be encoded as a 1-element tuple
  - `encryptionMetadata` rows arrived as tuple-like `[key, value]` entries
  - `deliveryState` arrived as a sum-like tuple shape such as `[0, []]`
- Re-ran `flutter analyze` after each bridge fix and kept the Flutter app analysis-clean.
- Completed a live two-device send/receive pass between the Windows client and Android phone after the bridge fixes landed.
- Implemented the follow-up symmetric retained-envelope rehydration path so the Flutter HTTP poller now asks for backend-retained envelopes where the current account is either sender or recipient, and shared core reconstructs self-sent retained envelopes as outbound readable history.
- Verified the shared-core direction/status behavior with `dart test` and `dart analyze` in `packages/shared_core`.

## Confirmed Completed Work
- The `spacetimedb-http` runtime path is now live enough for two-device Milestone 1 validation.
- Windows and Android both sent messages successfully and each side displayed the peer's message.
- Backend SQL inspection confirmed a single direct conversation row plus canonical server-assigned message IDs in `ciphertext_envelope`.
- Backend-visible message rows currently expose only ciphertext-oriented fields (`ciphertext`, metadata, sender/recipient ids, timestamps, delivery state), not a dedicated plaintext body column.
- Current ciphertext values are still only demo-base64 payloads under `scheme=m1-demo-base64`, so this is architecture validation, not meaningful cryptographic secrecy.
- Restart behavior was observed live before the symmetric rehydration follow-up: messages from the peer device reappeared after restart, while the local device's own readable outgoing messages disappeared.
- The code now has a narrow symmetric rehydration path for the temporary encrypted-retention direction, and that restart scenario has now been rerun live against the Flutter/SpacetimeDB path: both self-sent and peer messages reappear after restart on both tested devices.

## Validation Intent
This task should verify, once the slice exists:
- explicit direct-conversation creation behavior for the milestone
- outbound plaintext stays client-side while ciphertext is routed through the backend
- canonical backend message IDs are returned and reconciled
- Flutter can exercise the real `spacetimedb-http` runtime path rather than only the local demo seam
- incoming ciphertext updates reach the UI through the current polling-based M1 bridge path
- local readable history behavior is recorded honestly, including the current in-memory limitation
- milestone claims remain limited to the written M1 contract

## Uncertain / Pending Work
- The current backend-visible payload is demo-base64 rather than real encrypted ciphertext, so Milestone 1 still proves shape/boundary behavior rather than production-grade secrecy.
- Symmetric outgoing readable-history restoration is now implemented and live-rerun validated against the current SpacetimeDB path.
- What the most practical future Android path should be once the workstation-local Flutter toolchain issue is revisited beyond the current local workaround.

## Validation Checklist
- [x] Local SpacetimeDB server running from the workspace-side runtime
- [x] Current backend module published for the validation database
- [x] Flutter instance A launched in `spacetimedb-http` mode
- [x] Flutter instance B launched in `spacetimedb-http` mode
- [x] Direct conversation create/load succeeds
- [x] A → B send path succeeds
- [x] B → A reply path succeeds
- [x] Canonical backend message IDs are observed in the runtime path
- [x] Backend-visible state remains ciphertext-oriented rather than plaintext-readable
- [x] Incoming delivery reaches the peer app through the current polling bridge
- [x] Restart behavior is observed and the in-memory local-history limitation is documented honestly
- [x] Symmetric retained-envelope rehydration implemented in shared core and Flutter HTTP polling path
- [x] Live restart rerun confirms self-sent messages reappear after app restart
- [x] Final write-up distinguishes validated behavior from inferred/deferred behavior

## Exact Next Step
- Completed. Future work should branch from the validated baseline rather than reopening this task unless the milestone contract itself changes.

## Current Validation Mode
- First pass target: Windows client on the project owner's PC plus Android client on the project owner's phone against the macOS development host server.
- macOS can remain a later follow-on target once full Xcode tooling exists, but it is no longer the first-pass path.

## Blockers / Questions
- Validation uses split network routes: Windows hits the macOS development host over Tailscale, while Android hits the macOS development host over the LAN.
- Validation must stay honest about the current bridge limits: polling-based incoming updates, demo-base64 milestone encryption, and the machine-local Android/Flutter workaround used on this macOS development host.
- The first live `spacetimedb-http` run exposed several real bridge-integration mismatches in sequence. Beyond the earlier HTTP/content-type and snake_case decoding fixes, the live two-device pass also required:
  - tuple-shaped timestamp encoding for `submit_ciphertext_envelope`
  - tuple-entry decoding for `encryption_metadata`
  - tuple/sum decoding for `delivery_state`
- Live SQL inspection against `sigrelay-m1-validation-local` now shows:
  - one direct conversation row: `dm:acct-alice:acct-bob`
  - canonical `server_message_id` values increasing in `ciphertext_envelope`
  - ciphertext-oriented backend state only, with current demo payloads like `SGVsbG8hIDop` and metadata `scheme=m1-demo-base64`
- The local SpacetimeDB server previously died during testing and had to be relaunched in a detached way on `0.0.0.0:3000`; if new timeouts appear, confirm the server is still listening before blaming the app.
- Android validation on macOS exposed a real local Flutter toolchain issue on this machine. After repeated reruns, `flutter clean`, launcher hardening, quarantine removal, and stale-process cleanup, Flutter still hung during built-in Material shader compilation at the `impellerc` step (`ink_sparkle.frag` / `stretch_effect.frag`). Investigation showed the canonical cached `impellerc` path hanging while the alternate shader compiler completed normally. This points to a machine-local Flutter/Impeller environment issue, not a proven app/backend bug.
- A workstation-local Flutter tool snapshot was rebuilt to select an alternate shader compiler. The original setup is in private development history.

## Draft Runtime/Config Values
- Windows server endpoint: `http://relay-tailnet.example.invalid:3000`
- Android server endpoint: `http://previous-relay-lan.example.invalid:3000`
- Validation database name: `sigrelay-m1-validation-local`
- Account A defaults:
  - `SIGRELAY_CURRENT_ACCOUNT_ID=acct-alice`
  - `SIGRELAY_CURRENT_ACCOUNT_LABEL=Test Account A`
  - `SIGRELAY_PEER_ACCOUNT_ID=acct-bob`
  - `SIGRELAY_PEER_ACCOUNT_LABEL=Test Account B`
- Account B defaults:
  - `SIGRELAY_CURRENT_ACCOUNT_ID=acct-bob`
  - `SIGRELAY_CURRENT_ACCOUNT_LABEL=Test Account B`
  - `SIGRELAY_PEER_ACCOUNT_ID=acct-alice`
  - `SIGRELAY_PEER_ACCOUNT_LABEL=Test Account A`
- Shared runtime define:
  - `SIGRELAY_RUNTIME=spacetimedb-http`

## Relevant Files
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`
- `project/tasks/archive/m1-003-define-message-flow-contract.md`
- `project/tasks/archive/m1-008-validate-milestone-1-slice.md`
- `project/tasks/archive/m1-009-dart-bridge-for-adapter-path.md`
- `apps/flutter_app/README.md`
- `scripts/run-m1-windows.ps1`
- `scripts/run-m1-android.sh`
- `docs/deferred-decisions.md`

## Review Notes
- Validation should be honest about what Milestone 1 proves and what it does not.
- If the implementation only partly satisfies the contract, write that down plainly instead of massaging the wording.

## Completion Criteria
- The milestone-1 slice is exercised and the observed behavior is recorded against the written contract.
- Remaining deferred protocol/product questions are surfaced clearly rather than buried.

## Handoff / Recovery Notes
- This task was recreated from completed redev outputs, not speculative planning.
- The slice now exists in a materially more honest form after `M1-009`, and the live Windows ↔ Android send/receive path plus restart rehydration path were exercised successfully with the project owner present.
- The repo now includes small validation launch helpers for the current first-pass setup: `scripts/run-m1-windows.ps1` for the Windows desktop client and `scripts/run-m1-android.sh` for the Android client on the macOS development host.
- Future us should not retry Android validation on macOS blindly: this machine currently has a reproducible Flutter/Impeller build hang during built-in Material shader compilation, even after cleanup and launcher-side workarounds.
- Milestone 1 validation is complete, but future summaries should keep distinguishing between architecture validation and production-grade cryptographic guarantees.
- Keep the write-up brutally honest about what was actually exercised versus what still remains deferred.
