# M5 Private Message Requests Validation Result — 2026-05-15

## Summary

- Result: happy-path pass; M5-MR-04 add/allow live probe passes; M5-MR-05 delete-chat/block live probes pass; M5-MR-06 nonexistent/no-bootstrap/request-disabled live probes pass; established/restart/catch-up live probe passes; redundant public CRDH metadata removed; M5-MR-08 broader negative comparison pass complete; ready to close M5
- Confidence level: agent-assisted focused regression toward full milestone validation
- Operator(s): project owner and the development manager (local agent tooling)
- Branch: task/m5-008-run-end-to-end-private-message-request-validation
- Commit: 137bf59
- Working tree clean before run: no — pre-existing and active validation/tooling changes present; record touched files separately
- Validation source: `docs/validation/m5-private-message-requests.md`

## Environment

- Backend URI: Mac local `http://127.0.0.1:3000`; Android LAN `http://relay-lan.example.invalid:3000`; Windows/Tailscale `http://relay-tailnet.example.invalid:3000`
- SpacetimeDB database: reused regression DB `<m5-regression-db>`; fresh happy-path DB `<m5-fresh-db>`
- SpacetimeDB database identity: `<regression-database-identity>`
- Fresh database: yes for final happy-path rerun — `<m5-fresh-db>`
- Mac host/IP used by Android: `relay-lan.example.invalid:3000`
- Windows device: the project owner Windows PC via Tailscale `windows-tailnet.example.invalid`, MCP bridge `http://windows-tailnet.example.invalid:8787/mcp`
- Android device: `<device-serial>` (`SM_S918B`)
- Artifact folder or screenshot location: private captures and the observations recorded below

## Client roles

Windows/Alice:

- Account ID: `<alice-regression-account-id>`
- Label: `M5 Windows Alice`
- Peer account ID: `<bob-regression-account-id>`
- Endpoint ID/suffix: TBD from app/backend evidence
- Locator lookup value: TBD

Android/Bob:

- Account ID: `<bob-regression-account-id>`
- Label: `M5 Phone Bob`
- Peer account ID: `<alice-regression-account-id>`
- Endpoint ID/suffix: TBD from app/backend evidence
- Locator lookup value: TBD

## P0 decision coverage

- First-contact anti-enumeration/privacy gate:
  - Result: pass
  - Evidence: fresh happy path plus live delete-chat, block, nonexistent, no-bootstrap/unavailable, request-disabled, privately allowed, and pending-visible comparison rows.
- Non-enumerating encrypted first-message requests:
  - Implemented/design-only/deferred: implemented with bounded request-envelope validation crypto seam; native production HPKE remains future hardening, not an M5 blocker.
  - Result: pass for M5 validation
  - Evidence: backend/shared-core tests plus live Windows/Android request-phase sends, Bob decrypt/display, repeated pending-visible sends, and negative comparison artifact.
- Opaque endpoint/device abstraction cleanup:
  - Result: pass
  - Evidence: private-table denial checks, endpoint/device-copy tests, and post-review removal of redundant public CRDH metadata from newly emitted encryption metadata.

## Fast automated gates

- Backend tests:
  - Command: `npm test` in `backend/spacetimedb/module`
  - Result: pass
  - Notes/output: 28 tests passed, including M5 request privacy/runtime tests for repeated pre-acceptance sends, private recipient classes, rate limits, Bob request listing/retrieval, and Bob reply route establishment.
- Backend typecheck:
  - Command: `npm run typecheck` in `backend/spacetimedb/module`
  - Result: pass
  - Notes/output: `tsc --noEmit` succeeded.
- Backend build:
  - Command: `npm run build` in `backend/spacetimedb/module`
  - Result: pass
  - Notes/output: `spacetime build` finished successfully; SpacetimeDB reported update available v2.2.0 while current is v2.1.0.
- Shared core tests:
  - Command: `flutter test` in `packages/shared_core`
  - Result: pass
  - Notes/output: 23 tests passed, including request-phase sealing, Bob-local inbound requests, reply establishment, and decrypted Bob-visible request previews.
- Flutter analyze:
  - Command: `flutter analyze` in `apps/flutter_app`
  - Result: pass
  - Notes/output: No issues found.
- Flutter tests:
  - Command: `flutter test` in `apps/flutter_app`
  - Result: pass
  - Notes/output: 62 tests passed, including M5 request shell UI, Bob inbound request actions, request reply flow, restart/history, and chat UX gates for autoscroll, burst pinning, catch-up newest, scroll-up preservation, and composer focus.
- Validation helper/script checks:
  - Command: `bash -n scripts/run-m5-android.sh`; attempted PowerShell parse for `scripts/run-m5-windows.ps1` but `pwsh` is unavailable on Mac host
  - Result: partial pass
  - Notes/output: Android shell wrapper syntax check passed; Windows PowerShell syntax check deferred to Windows host or future pwsh install.
- Whitespace check:
  - Command: `git diff --check`
  - Result: pass
  - Notes/output: no whitespace errors.

## Local integration setup

- Backend start command: pre-existing local SpacetimeDB standalone on macOS development host at `0.0.0.0:3000`
- Backend publish command: prior run published `<m5-regression-db>` from `backend/spacetimedb/module`; identity `<regression-database-identity>`
- Database cleanup/reset command, if any: none for this initial focused regression; database reused with established Alice/Bob route
- Android reachability check: launched Bob with `SIGRELAY_SPACETIMEDB_URI=http://relay-lan.example.invalid:3000 ./scripts/run-m5-android.sh --no-resident`; device `<device-serial>` foregrounded `com.example.flutter_app/.MainActivity`
- Evidence helper output: the private capture record
- Android screenshots/XML: the private capture record, `android-after-launch.png`, matching `.xml` files

## Scenario results

### M5-MR-01 — Fresh backend and client setup

- Result: pass
- Evidence: Backend/module fast gates passed; fresh DB `<m5-fresh-db>` was published; Windows MCP direct-exe profile flow launched Alice with bounded M5 profile values; Android wrapper launched Bob successfully on `SM_S918B`; later rows used unique accounts and Android `pm clear` where needed.
- Notes: Initial reused-state evidence is retained below for audit history, but final closeout uses the fresh DB/unique-account runs.

### M5-MR-02 — Alice sends first-contact request

- Result: pass
- Evidence: Fresh happy-path Alice sent encrypted first-contact request `<fresh test request text>`; backend retained a request thread/message and Bob displayed decrypted plaintext. M5-MR-08 added a fresh pending-visible repeated-send row: `<alice-negative-probe-account-id> -> <bob-fresh-account-id>`, two request messages retained in one pending request thread with `message_count = 2`, Alice snapshot stayed in request shell/stored-for-delivery.
- Notes: Reused-state evidence from earlier in the file is audit history; final pass is based on fresh/unique rows.

### M5-MR-03 — Bob sees inbound request

- Result: pass as persisted/reused-state regression
- Evidence: Android screenshot `android-after-launch.png` shows Bob-side conversation `M5 Phone Bob -> M5 Windows Alice`, Rust/libsignal bridge active, established conversation `<regression-conversation-id>`, Alice request plaintext `sigRelay cockpit validation 2026-05-15T09:32:19.420Z` as incoming acknowledged. Prior run observed pending request actions Reply/Add/Delete/Block before Bob replied.
- Notes: Pending-request UI action surface was validated earlier in this session; current post-reply state validates persistence/readability after establishment.

### M5-MR-04 — Accept/reply establishes route

- Result: pass
- Evidence: Backend SQL showed `relationship_route` `rr:<regression-conversation-id>` in `(established = ())`, `direct_conversation` `<regression-conversation-id>`, and Bob ciphertext envelope `server_message_id = 1` with `incomingAcknowledged`. Windows MCP snapshot and Android screenshot both show Bob reply `Bob reply from the development manager validation 1134`; Windows snapshot reports `messageCount = 3`, `incomingMessageCount = 1`, `hasError = false`.
- Notes: Add-to-contacts/allow-without-reply was later exercised live with fresh accounts: Bob tapped `Add to contacts` without replying, Alice still saw only request-shell/stored-for-delivery, Bob continued to see request-phase messages, and no direct conversation was established.

Add/allow-without-reply artifacts:

- Android before allow: the private capture record and `.xml`
- Android after allow: the private capture record and `.xml`
- Android after Alice's second send: the private capture record and `.xml`
- Backend SQL evidence: the private capture record

### M5-MR-05 — Reject/ignore/block stays non-enumerating to sender

- Result: live pass for delete-chat and block paths
- Evidence: Backend fast tests passed private-recipient-class and phase-invariant response-shape tests. Live Android/Windows delete-chat probe used fresh Alice/Bob accounts: Bob saw pending request actions, tapped `Delete chat`, local readable messages/actions disappeared, Alice's second send still showed the same request-shell + `stored for delivery` state. Live block probe repeated the same shape with Bob tapping `Block`: Bob stayed locally empty after Alice's second send; Alice still saw only request-shell/stored-for-delivery.
- Notes: Reject/delete, block ambiguity, and add/allow-without-reply are now covered live; broader established/restart cases remain separate.

Artifacts:

- Android before delete: the private capture record and `.xml`
- Android after delete: the private capture record and `.xml`
- Android after Alice's second send: the private capture record and `.xml`
- Backend SQL evidence: the private capture record
- Android block before action: the private capture record and `.xml`
- Android block after action: the private capture record and `.xml`
- Android block after Alice's second send: the private capture record and `.xml`
- Backend block SQL evidence: the private capture record

Response-shape comparison:

```text
valid pending target: automated backend tests pass; live current DB already established
nonexistent target: live probe passed; backend contract covered by tests
request-disabled target: live probe passed; backend contract covered by tests
unavailable/no-bootstrap target: live probe passed; backend contract covered by tests
delete-chat path: live probe passed; Bob local dismissal hid messages/actions; Alice subsequent send remained ambiguous and sink-accepted
block path: live probe passed; Bob local block hid messages/actions; Alice subsequent send remained ambiguous and sink-accepted
```

### M5-MR-06 — Nonexistent/unavailable target probes

- Result: partial live pass + automated backend contract pass
- Evidence: Backend `npm test` passed M5 runtime tests for private recipient classes, no fake bootstrap material, phase-invariant try-later outcome, and rate limits before recipient resolution. Live Windows/MCP probes now cover nonexistent target, no-bootstrap/unavailable target, and request-disabled target with matching sender-safe request-shell behavior.
- Notes: M5-MR-06 target-class probes are now live-covered for the low-risk non-Bob UI paths; block remains tracked under M5-MR-05/M5-MR-08.

Live probe comparison:

```text
valid pending target: fresh happy-path row showed request shell before Bob replied; backend created visible message_request_thread/message
nonexistent target: Alice saw request shell + stored-for-delivery; backend created message_request_sink only, no message_request_thread/relationship_route/direct_conversation/ciphertext_envelope for the missing pair
request-disabled target: Alice saw request shell + stored-for-delivery; target account policy was temporarily disabled; backend created message_request_sink only, no new Alice message_request_thread/relationship_route/direct_conversation/ciphertext_envelope; policy reset to visible afterward
no-bootstrap/unavailable target: Alice saw request shell + stored-for-delivery; target account existed with visible policy but no account_endpoint row; backend created message_request_sink only, no message_request_thread/relationship_route/direct_conversation/ciphertext_envelope for the pair
block/reject path: live block probe passed; delete-chat also live-covered under M5-MR-05
```

Artifacts:

- Nonexistent target SQL evidence: the private capture record
- Request-disabled SQL evidence: the private capture record
- No-bootstrap/unavailable SQL evidence: the private capture record

### M5-MR-07 — Endpoint/device abstraction exposure audit

- Result: pass after removing redundant public CRDH metadata
- Evidence: Public SQL helper allowed `direct_conversation` and `ciphertext_envelope` reads while denying private-table probes for `account_endpoint`, `contact_route_device_handle`, `ciphertext_envelope_route_metadata`, `message_request_thread`, and `message_request_message` with `no such table ... may be marked private`. Flutter app tests include `M5 app-facing request bridge and UI avoid endpoint/device copy`. Reviewer pass found `sigrelay_protocol_recipient_contact_route_device_handle` was CRDH rather than raw endpoint leakage, but the project owner correctly flagged it as redundant in public ciphertext metadata. The client now keeps CRDH as the submit-routing handle/private route seam and no longer includes it in public `ciphertext_envelope.encryption_metadata`.
- Notes: CRDH remains a stable sender-scoped protocol routing handle, so keeping it out of public metadata is cleaner. Raw endpoint IDs and private lineage/route mappings remain private/rejected.

Public SQL checked:

```text
See helper evidence file and local SQL output: direct conversation `<regression-conversation-id>`; relationship route established; Bob ciphertext envelope `server_message_id = 1`; request thread private under public SQL but visible through local operator SQL as established.
```

Private SQL denial checked:

```text
Public SQL denied `account_endpoint`, `contact_route_device_handle`, `ciphertext_envelope_route_metadata`, `message_request_thread`, and `message_request_message` with HTTP 400 / no such table-or-private wording.
```

Raw endpoint exposure search:

```text
Flutter tests include UI/request bridge endpoint/device copy regression. Public SQL private-table denials passed. Reviewer follow-up: `sigrelay_protocol_recipient_contact_route_device_handle` was CRDH rather than raw endpoint leakage, but it was redundant in public metadata and has been removed from newly emitted client encryption metadata; raw endpoint IDs and private lineage/route mappings remain private/rejected.
```

### M5-MR-08 — Encrypted first-message decision validation

- Result: pass
- Implemented/design-only/deferred: implemented for M5 with bounded request-envelope validation crypto seam; native production HPKE/X25519 request-envelope hardening remains a follow-up, not an M5 blocker.
- Evidence: Backend tests passed request-phase encrypted body flow, repeated pre-acceptance append, no fake bootstrap material, Bob retrieval/decrypt, Bob reply establishment, and phase-invariant limits. Android/Windows snapshots show decrypted request/reply plaintext on intended recipients only. Live comparison artifact `m5-mr08-broader-negative-comparison-evidence.txt` covers pending visible repeated sends, privately allowed, established, delete-chat, block, nonexistent, no-bootstrap/unavailable, and request-disabled rows with exact SQL.
- Notes: Sender-visible ambiguity holds for all non-reciprocal request-phase/private target classes; established direct send is distinguishable only after Alice already has a reciprocal established route. Post-patch direct send `MR08 direct metadata check 2235` confirmed public ciphertext metadata no longer includes redundant CRDH.

### M5-MR-09 — Restart, catch-up, and chat UX regression gates

- Result: live pass for established restart/catch-up plus automated chat UX gates
- Evidence: Flutter app tests passed restart/history persistence, catch-up opens newest, burst autoscroll/sticky-bottom, scroll-up preservation, composer focus, and keyboard safety. Live fresh Alice/Bob restart probe established `<restart-probe-conversation-id>`, stopped/relaunched both clients without clearing state, confirmed both retained/decrypted request + Bob reply, then Alice sent post-restart established message `Post restart catchup from Alice 1929` and Bob displayed it.
- Notes: This covers live established restart/catch-up for one fresh route; broader burst UX remains covered by Flutter tests.

Restart/catch-up artifacts:

- Android request received: the private capture record and `.xml`
- Android after Bob reply: the private capture record and `.xml`
- Android after relaunch: the private capture record and `.xml`
- Android after post-restart Alice send: the private capture record and `.xml`
- Backend SQL evidence: the private capture record

Chat UX notes:

- Established restart/catch-up checked: yes via live Android/Windows probe
- Burst autoscroll checked: yes via Flutter test
- Rapid composer focus checked: yes via Flutter test
- Catch-up opens at newest checked: yes via Flutter test
- Intentional scroll-up preservation checked: yes via Flutter test

### M5-MR-10 — Evidence capture and closeout

- Result: pass
- Evidence: This result file plus helper evidence and screenshots under the private capture record, including the broader negative comparison. Final gate sweep passed: backend `npm test` (28 pass), backend `npm run typecheck`, backend `npm run build`, shared core `flutter test` (23 pass), Flutter app `flutter analyze`, Flutter app `flutter test` (62 pass), `bash -n scripts/run-m5-android.sh`, production CRDH-key grep, and `git diff --check`. Windows PowerShell syntax parse remains deferred because `pwsh` is unavailable on the Mac host.
- Notes: Initial automated + reused-state device regression is retained, but final closeout rests on fresh/unique account runs, scoped SQL evidence, Android XML/PNG captures, final gates, and post-run cleanup.


## Fresh run attempt — <m5-fresh-db>

- Fresh DB published: `<m5-fresh-db>`
- Identity: `<fresh-database-identity>`
- Publish command: `spacetime publish -s local -p backend/spacetimedb/module '<m5-fresh-db>' -y`
- Initial backend state: empty `message_request_thread`, `message_request_message`, `relationship_route`, `direct_conversation`, and `ciphertext_envelope` tables via local operator SQL.
- Android Bob launch command: `SIGRELAY_SPACETIMEDB_URI=http://relay-lan.example.invalid:3000 SIGRELAY_SPACETIMEDB_DATABASE='<m5-fresh-db>' ./scripts/run-m5-android.sh --no-resident`
- Android launch result: pass; `com.example.flutter_app/.MainActivity` foregrounded on `<device-serial>`.
- Important finding: Android readable-history/protocol state is account/conversation-local and survived the DB switch, so the UI still displayed the prior `<regression-conversation-id>` history even though the fresh backend DB was empty. For a clean device E2E run, app-local state must be cleared or unique account IDs must be used.
- Windows/Alice blocker: remote MCP `app.launch` intentionally launches only the configured built executable with no caller-provided args/env. That preserves the safety boundary, but means MCP cannot switch Alice to `<m5-fresh-db>` by itself. A fresh Windows Alice run needs either a human/operator Windows script launch with `SIGRELAY_SPACETIMEDB_DATABASE='<m5-fresh-db>'`, or a new narrow configured inspector target for that exact script/run profile.
- Fresh evidence artifacts: the private capture record and `.xml`.

## Limitations

- This run initially started from a reused local M5 database with an already-established Alice/Bob route. Later fresh/isolated runs used unique accounts, Android `pm clear`, and the Windows profile-set -> build -> direct-exe flow to avoid stale client state.
- Windows PowerShell script syntax check could not run on the Mac host because `pwsh` is not installed.
- Hardware/device scenarios remain agent-driven/manual-assisted, not fully autonomous. Android app-local state persisted across DB switch and must be cleared or isolated with unique accounts for a clean run.

## Blockers

- Resolved: fresh Windows Alice no longer requires manual environment-variable relaunch. `mcp-app-inspector` now exposes narrow `validation.m5_profile.set`, gated by `app.launch`, to update only bounded M5 launch-profile values in the active generated config before `app.launch`.
- Resolved for happy path: Android app-local state was cleared with `adb shell pm clear com.example.flutter_app`, and unique fresh account IDs were used.
- Remaining: no M5 validation blockers identified. Windows PowerShell syntax check remains a host tooling limitation (`pwsh` unavailable on Mac), not a feature blocker; run on Windows later if desired.

## Final cleanup

- Windows `flutter-windows-debug` app was stopped through MCP `app.stop`: `stopped=true`, `wasRunning=true`, `stillRunning=false`.
- Android `com.example.flutter_app` was force-stopped on `<device-serial>`; `pidof` returned no process.

## Follow-up recommendations

- Recommended post-M5 hardening: replace bounded validation request-envelope crypto with production native HPKE/X25519 request-envelope crypto, add auth/participant-scoped ciphertext reads, and automate the M5 matrix row-runner/evidence helper.

## Final recommendation

Closeout recommendation: close M5. Fresh happy-path first-contact request/reply, live negative/privacy rows, add/allow, delete/block, unavailable-target classes, established restart/catch-up, M5-MR-08 broader comparison, M5-MR-07 CRDH metadata hardening, final gates, and app cleanup are all complete. The project owner approved closing M5 on 2026-05-15.


## Fresh successful happy-path run — <m5-fresh-db>

- Fresh DB: `<m5-fresh-db>`
- Alice/Windows account: `<alice-fresh-account-id>` (`M5 Windows Alice Fresh`)
- Bob/Android account: `<bob-fresh-account-id>` (`M5 Phone Bob Fresh`)
- Inspector control improvement used: `validation.m5_profile.set` updated the active Windows dogfood launch profile in place, then MCP `app.launch` started Alice. No cockpit restart or manual env couriering required.
- Android state reset: `adb -s "$SIGRELAY_DEVICE_SERIAL" shell pm clear com.example.flutter_app` before launching Bob with matching fresh env.
- Bob launch: `SIGRELAY_SPACETIMEDB_URI=http://relay-lan.example.invalid:3000 SIGRELAY_SPACETIMEDB_DATABASE='<m5-fresh-db>' SIGRELAY_CURRENT_ACCOUNT_ID='<bob-fresh-account-id>' ... ./scripts/run-m5-android.sh --no-resident`
- Alice initial snapshot: `conversationId = <request-conversation-id>`, `messageCount = 0`, `hasError = false`.
- Alice sent first-contact request via MCP draft set/submit: `<fresh test request text>`.
- Bob Android evidence: `android-fresh-request-received.png/.xml` showed pending request from `<alice-fresh-account-id>`, plaintext preview `<fresh test request text>`, and pending actions `Reply`, `Add to contacts`, `Delete chat`, `Block`.
- Bob selected `Reply` and sent a synthetic reply through ADB. ADB `input text` preserved `%20` literally, and Alice received it in the plaintext. `Example%20test%20reply.` illustrates the encoding with substitute words. Android evidence `android-fresh-bob-sent-reply.png/.xml` shows request banner cleared and reply incoming acknowledged.
- Alice final MCP snapshot: `conversationId = <established-conversation-id>`, `messageCount = 2`, `outgoingMessageCount = 1`, `incomingMessageCount = 1`, `hasError = false`, `hasSenderRequestShell = false`, incoming Bob preview with literal `%20` as described above.
- Backend SQL evidence: the private capture record.
  - `message_request_thread`: fresh request thread `<alice-fresh-account-id> -> <bob-fresh-account-id>`, state `(established = ())`, `message_count = 1`.
  - `message_request_message`: Alice request `sender_message_key = <sender-message-key>`, encrypted envelope retained, `accepted_at = 2026-05-15T11:41:51.983838+00:00`.
  - `relationship_route`: `<relationship-route-id>`, state `(established = ())`, established at `2026-05-15T11:42:51.131148+00:00`.
  - `direct_conversation`: `<established-conversation-id>`.
  - `ciphertext_envelope`: Bob reply `server_message_id = 1`, sender `<bob-fresh-account-id>`, recipient `<alice-fresh-account-id>`, delivery state `(incomingAcknowledged = ())`.

Fresh happy-path row updates:

- M5-MR-01: pass for fresh happy path. Fresh DB, clean Android app state, unique accounts, and fixed Windows MCP launch profile all validated.
- M5-MR-02: pass for fresh happy path. Alice sent encrypted first-contact request from request conversation; backend request thread/message evidence captured.
- M5-MR-03: pass for fresh happy path. Bob saw pending request with plaintext preview and Reply/Add/Delete/Block action surface.
- M5-MR-04: pass for fresh happy path. Bob reply established `<established-conversation-id>`; Alice received/decrypted reply and backend relationship/direct conversation/ciphertext evidence matches.
- M5-MR-10: evidence capture complete for M5 closeout after later negative/privacy, restart/catch-up, CRDH hardening, and M5-MR-08 comparison rows.


## Post-run tooling correction — direct Windows executable launch

After this successful fresh run, cockpit stop/start behavior showed the temporary `flutter run`-based Windows launch profile was too slow and made `app.stop` unreliable because Flutter supervised a child process tree. The follow-up inspector flow now updates the generated `sigrelay-m5-dart-defines.json` with `validation.m5_profile.set`, rebuilds `flutter-windows-debug`, and then launches the built `flutter_app.exe` directly. Treat the fresh happy-path evidence above as still valid, but use the build-profile/direct-executable workflow for continuation.

## Tooling verification — M5 profile button-equivalent + direct Windows executable launch

After adding cockpit **Set M5 profile** parity for MCP `validation.m5_profile.set`, the live Windows bridge was tested with a short-lived operator-provided token.

Evidence:

- MCP bridge exposed 25 tools, including `validation.m5_profile.set`, `app.build`, `app.launch`, `app.stop`, and `app.integration.conversation.snapshot.read`.
- `validation.m5_profile.set` updated the Windows generated Dart-defines profile for:
  - DB: `<m5-fresh-db>`
  - Alice: `<alice-profile-check-account-id>`
  - Bob: `<bob-profile-check-account-id>`
- `app.build` for `flutter-windows-debug` succeeded in 14,894ms and rebuilt `build\\windows\\x64\\runner\\Debug\\flutter_app.exe`.
- `app.launch` directly launched the built executable as inspector-owned PID `39920` with detail `Configured app launched as an inspector-owned process.`
- `app.integration.status.read` reported compiled/enabled/paired/runtimeAllowed/initialized all `true`.
- `app.integration.conversation.snapshot.read` reported fresh request shell `<profile-check-request-conversation-id>`, `messageCount=0`, `hasError=false`, `hasSenderRequestShell=false`.
- `app.stop` succeeded: `stopped=true`, `wasRunning=true`, PID `39920` no longer running.

Conclusion: the approved Windows profile-set -> build -> direct-executable launch/stop path is live-verified. Continue future M5 matrix work using cockpit **Set M5 profile** or exact MCP equivalent, then **Build Windows app**, then **Launch app**.
