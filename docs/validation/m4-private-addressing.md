# M4 Private Addressing Validation

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](../frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This is the repeatable validation suite for M4 private addressing/contact bootstrap behavior. It expands `docs/m4-validation.md` into explicit gates, scenarios, and evidence capture.

## Validation intent

M4 passes when Android and Windows can complete the real private-addressing path without exposing raw endpoint IDs to client-readable/public backend state:

- request-only first contact for unknown/non-established peers;
- pending route becomes an established reciprocal route on first reply;
- established sends use relationship route + CRDH, not raw endpoint targeting;
- local protocol/readable state survives restart;
- user-facing chat behavior still works under realistic message bursts;
- public backend inspection reveals only intended account/conversation/ciphertext metadata;
- negative probes do not create account-existence, bootstrap-availability, or CRDH-validity oracles.

## Default roles and environment

Default database:

```text
<m4-regression-db>
```

Default backend URI:

```text
http://<mac-lan-ip>:3000
```

Default runtime:

```text
SIGRELAY_RUNTIME=spacetimedb-http-m4
```

Default client split:

- Windows/Alice
  - account: `acct-alice-m4`
  - label: `M4 Windows Alice`
  - peer: `acct-bob-m4`
  - endpoint suffix: `windows-endpoint`
  - locator: `m4loc-acct-alice-m4`
- Android/Bob
  - account: `acct-bob-m4`
  - label: `M4 Phone Bob`
  - peer: `acct-alice-m4`
  - endpoint suffix: `android-endpoint`
  - locator: `m4loc-acct-bob-m4`

## Fast automated gates

Run these before manual device work. Record command, pass/fail, commit, and useful output in the result file.

- Backend M4 privacy contract tests:

  ```bash
  cd backend/spacetimedb/module
  npm test
  ```

- Flutter app static/tests gate, including chat scroll/arrival widget regressions:

  ```bash
  cd apps/flutter_app
  flutter analyze
  flutter test
  ```

  The widget suite must cover bursty incoming message arrival while the reader is at/near the bottom, catch-up replay opening at the newest message, rapid send focus retention in the composer, and the opposite scroll behavior: do not yank the scroll position when the reader has intentionally scrolled up.

- Native bridge build/stage for Android on macOS:

  ```bash
  ./scripts/build-protocol-bridges.sh android
  ```

- Native bridge build/stage for Windows on Windows:

  ```powershell
  powershell -ExecutionPolicy Bypass -File .\scripts\build-protocol-bridges.ps1 windows
  ```

- Validation helper syntax check:

  ```bash
  bash -n scripts/validation/m4-capture-evidence.sh
  ```

- Whitespace check before handoff:

  ```bash
  git diff --check
  ```

## Local integration gates

Use a fresh database for milestone closeout unless testing durability/reuse explicitly.

- Start local SpacetimeDB on a LAN-reachable interface.
- Publish the current backend module to the validation database.
- Record backend URI, database name, and database identity if available.
- Confirm Android can reach the Mac LAN URI. In M4-008 the phone could reach the Mac LAN IP but not the macOS development host Tailscale IP, so do not assume Tailscale works.
- Capture environment and optional public SQL evidence:

  ```bash
  SIGRELAY_SPACETIMEDB_URI='http://127.0.0.1:3000' \
  SIGRELAY_SPACETIMEDB_DATABASE='<m4-regression-db>' \
  SIGRELAY_VALIDATION_RUN_SQL=1 \
    ./scripts/validation/m4-capture-evidence.sh > /tmp/m4-validation-evidence.md
  ```

## App launch commands

Android phone from the Mac:

```bash
./scripts/run-m4-android.sh
```

Verbose Android launch:

```bash
./scripts/run-m4-android-debug.sh
```

Windows desktop from PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run-m4-windows.ps1
```

Common Android overrides:

```bash
export SIGRELAY_SPACETIMEDB_URI="http://${SIGRELAY_RELAY_HOST}:3000"
export SIGRELAY_SPACETIMEDB_DATABASE='<m4-regression-db>'
export SIGRELAY_FLUTTER_DEVICE='<flutter-device-id>'
```

## Scenario matrix

### M4-PA-01 — Fresh backend publish/start

Gate: local integration.

Steps:

1. Start local SpacetimeDB on `0.0.0.0:3000` or another phone-reachable URI.
2. Publish the current backend module to a fresh validation database.
3. Record database name, database identity, backend URI, and module commit.
4. Confirm no stale validation rows are present unless the run intentionally tests reused state.

Expected result:

- Backend starts and publishes cleanly.
- The selected database identity is recorded.
- Fresh-run evidence shows no old conversations/envelopes/routes contaminating the scenario.

Evidence:

- Start/publish commands and output excerpt.
- `git rev-parse HEAD`.
- Database name and identity.
- Any cleanup/reset command used.

### M4-PA-02 — Fresh Android + Windows client setup

Gate: hardware/manual E2E.

Steps:

1. Build/stage Android and Windows native bridge libraries.
2. Launch Windows as Alice with the default M4 Windows script.
3. Launch Android as Bob with the default M4 Android script.
4. Verify each client points at the same backend URI/database.
5. Verify each client uses the expected account, peer, endpoint suffix, and locator values.

Expected result:

- Both clients initialize without runtime/backend errors.
- Both clients publish or refresh their own endpoint/bootstrap state as required.
- UI labels may still be rough, but role/account mapping is unambiguous in logs or launch output.

Evidence:

- Launch commands.
- Device/platform names.
- Screenshot or log excerpt showing each app is running.
- Environment overrides used.

### M4-PA-03 — Alice-first request-only first contact

Gate: hardware/manual E2E.

Steps:

1. From a fresh/non-established state, have Windows/Alice initiate contact with Android/Bob.
2. Confirm the first-contact path is request-only and does not require Alice to receive raw endpoint IDs or arbitrary bootstrap material for Bob.
3. Inspect app/log/backend evidence for the request/pending state.

Expected result:

- First contact is acknowledged as a request/pending flow, not as an established encrypted route.
- No raw target endpoint ID is exposed to the client as the routing handle.
- Behavior does not reveal more than the designed request acknowledgement.

Evidence:

- Alice send/request action screenshot or log.
- Backend row excerpt for public conversation/request state if available.
- Note whether Bob was online/offline during the request.

### M4-PA-04 — Bob reciprocal reply establishes pending route

Gate: hardware/manual E2E.

Steps:

1. After Alice's request, send the first reciprocal message from Android/Bob to Windows/Alice.
2. Confirm the pending route becomes established.
3. Confirm resulting route metadata uses relationship route + CRDH semantics.

Expected result:

- Bob's reply succeeds.
- The route transitions from pending to established.
- Established bootstrap/send state is keyed by CRDH/private route metadata, not raw endpoint IDs in client-readable state.

Evidence:

- Bob reply screenshot/log.
- Public/private backend inspection snippets after reply.
- Any route/CRDH identifiers visible only in allowed places.

### M4-PA-05 — Bidirectional established CRDH sends

Gate: hardware/manual E2E.

Steps:

1. Send a message Windows/Alice → Android/Bob after the route is established.
2. Send a message Android/Bob → Windows/Alice after the route is established.
3. Confirm both messages are readable on the receiving side.
4. Confirm logs/backend state show established CRDH path rather than request-only first-contact behavior.

Expected result:

- Both directions send and receive successfully.
- Messages are encrypted app/protocol payloads.
- Backend coordination does not require exposing raw endpoint IDs to clients.

Evidence:

- Screenshots from both clients.
- Relevant app/backend logs.
- `ciphertext_envelope` public rows after both sends.

### M4-PA-06 — Restart/durability

Gate: hardware/manual E2E.

Steps:

1. Close and relaunch one client.
2. Confirm existing readable history is still available where local state is expected to persist.
3. Send another established message.
4. Repeat with the other client, or restart both clients if time allows.

Expected result:

- Local protocol/readable state survives restart for the validated path.
- New established sends still work after restart.
- No duplicate first-contact bootstrap or route reset is required.

Evidence:

- Which clients were restarted.
- Screenshot/log showing old history after restart.
- Screenshot/log showing a new successful send after restart.
- Any state loss or manual recovery required.

### M4-PA-07 — Public/private backend inspection

Gate: local integration plus hardware/manual evidence after messages exist.

Steps:

1. Query public/client-readable `direct_conversation`.
2. Query public/client-readable `ciphertext_envelope`.
3. Attempt to query private route/endpoint/lineage metadata tables as a public SQL user.
4. Search public rows for raw endpoint IDs such as `<bob-endpoint-id>` or `<alice-endpoint-id>`.

Use the evidence helper for public SQL probes. It calls the unauthenticated HTTP SQL endpoint so private-table denials match client-readable/public access rather than a privileged local CLI identity:

```bash
SIGRELAY_SPACETIMEDB_URI='http://127.0.0.1:3000' \
SIGRELAY_SPACETIMEDB_DATABASE='<m4-regression-db>' \
SIGRELAY_VALIDATION_RUN_SQL=1 \
  ./scripts/validation/m4-capture-evidence.sh > /tmp/m4-validation-evidence.md
```

Equivalent public HTTP SQL probe shape:

```bash
curl --fail-with-body \
  -X POST 'http://127.0.0.1:3000/v1/database/<m4-regression-db>/sql' \
  -H 'content-type: text/plain; charset=utf-8' \
  --data-binary 'SELECT * FROM ciphertext_envelope'
```

Expected result:

- `direct_conversation` is publicly queryable and contains canonical conversation state only.
- `ciphertext_envelope` is publicly queryable and contains allowed sender/recipient account IDs, conversation IDs, non-routing protocol metadata, and delivery state.
- Public ciphertext metadata does not expose raw endpoint IDs or redundant CRDH routing handles; CRDH/private route references stay in submit inputs and private route metadata.
- Private tables reject public SQL access.

Evidence:

- SQL command outputs or excerpts.
- Explicit private-table denial messages.
- Raw endpoint search result: none in public rows.

### M4-PA-08 — Negative privacy probes

Gate: fast automated where covered by contract tests; manual/local integration where live behavior is useful.

Steps:

1. Attempt request-only first contact to a nonexistent target/account/locator.
2. Attempt first contact to a target with no usable bootstrap or unavailable state, if such a fixture can be created.
3. Attempt established send using malformed/random/never-issued CRDH data through the lowest safe test seam.
4. Confirm failures are crisp, bounded, and non-enumerating.

Expected result:

- Nonexistent target behavior does not reveal account existence through distinct app/backend responses.
- Unavailable/no-bootstrap target behavior does not create a bootstrap/prekey oracle.
- Malformed/random never-issued CRDH fails without unbounded sink storage or route metadata exposure.
- Any deferred UX/product gap is recorded as a follow-up, not silently treated as pass.

Evidence:

- Test names/commands for automated probes.
- Manual command/request used for live probes, if any.
- Observed response shape and why it is or is not non-enumerating.
- Follow-up task if behavior is intentionally deferred.

### M4-PA-09 — Chat UX regressions: bursts, focus, and catch-up

Gate: fast automated plus hardware/manual E2E.

Steps:

1. Run the Flutter widget suite that covers bursty incoming messages while the message list is at/near the bottom, catch-up replay into an opened chat, rapid composer sends, and intentional scroll-up preservation.
2. On real devices, establish the Android/Bob ↔ Windows/Alice path.
3. Leave Windows/Alice at or near the bottom of the chat.
4. Send a burst of at least three short messages from Android/Bob without waiting for Windows/Alice to settle between messages.
5. Confirm Windows/Alice remains pinned to the newest message after the burst.
6. Spam at least three short messages from Windows/Alice quickly enough to mimic real typing/clicking, and confirm the composer retains focus so the next message can be typed immediately.
7. Let Android/Bob receive/catch up to the Windows burst, including the case where Android is opened after messages already exist.
8. Confirm Android/Bob lands at the newest message after catch-up/open, not at the top or an older message.
9. Separately confirm the list does not auto-scroll when a client has intentionally scrolled up to read older messages.

Expected result:

- Incoming burst delivery appends all messages in order.
- Windows/Alice auto-scrolls to the newest message when it was already at/near the bottom.
- Windows/Alice keeps the text composer focused during rapid sends.
- Android/Bob opens or catches up at the newest message when the reader has not intentionally scrolled away.
- Neither client yanks the reader back to the bottom when the reader has intentionally scrolled up.
- Any failure here blocks full milestone closeout, even if backend/protocol privacy gates pass.

Evidence:

- Flutter test command/result for burst incoming autoscroll, catch-up replay, rapid composer focus, and scroll-up preservation regressions.
- Screenshot or screen recording after the Android → Windows burst showing the newest message visible.
- Screenshot or screen recording after the Windows → Android burst/catch-up showing the newest message visible on Android.
- Note whether the Windows composer retained focus during rapid sending.
- Note any scroll-position failure, message ordering issue, duplicate, missing message, or focus loss.

### M4-PA-10 — Evidence capture and closeout

Gate: all.

Steps:

1. Fill a result file under `docs/validation/results/`.
2. Attach or reference screenshots/log files outside Git if they are large.
3. Record pass/fail for every scenario above.
4. Record limitations separately from blockers.
5. Recommend closeout, follow-up, or rerun.

Expected result:

- Future readers can reconstruct what was validated without asking the operator to remember. A radical concept, but apparently necessary.

Evidence:

- Completed result file.
- Link/path list for artifacts.
- Final recommendation.

## Result template

Copy this template for a new M4 run:

```bash
cp docs/validation/results/template-m4-private-addressing.md \
  docs/validation/results/$(date +%F)-m4-private-addressing.md
```

Then paste command output from:

```bash
./scripts/validation/m4-capture-evidence.sh
```
