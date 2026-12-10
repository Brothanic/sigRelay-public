# Agent-driven device testing workflow

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](../frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This note captures the first successful the development manager-driven cross-device sigRelay validation run, where the agent controlled the connected Android phone via ADB while the project owner drove/observed the Windows cockpit.

## Why this matters

This workflow turns manual Android validation into an agent-assisted loop:

- The project owner does not need to relay every phone screenshot/error manually.
- The agent can launch the Android app, capture screenshots, inspect UI accessibility bounds, tap buttons, type messages, and verify backend state.
- Windows/cockpit and Android/phone validation can happen in one coordinated conversation.

This saved enough time to treat it as a standard validation pattern, not a one-off trick.

## Safety model

Use this only for local validation devices explicitly connected for testing.

Allowed in this workflow:

- `adb devices -l` to confirm the intended device is connected.
- `adb exec-out screencap -p` to capture screenshots.
- `uiautomator dump` + XML pull to inspect visible UI text/bounds.
- Coordinate taps only after the UI dump/screenshot clearly identifies the target.
- Text input only into clearly identified app fields.
- Backend SQL/procedure checks against the configured local validation database.

Avoid:

- Blind coordinate tapping.
- Generic unrestricted device automation.
- Typing secrets or personal content.
- Interacting with non-test apps unless the project owner explicitly asks.

If the phone is on the launcher or another unrelated app, stop and relaunch the test app rather than poking around.

## Prerequisites

- Android phone connected over USB/debugging.
- `adb` available, usually via:

  ```bash
  export PATH="$HOME/Library/Android/sdk/platform-tools:$PATH"
  ```

- Local SpacetimeDB running on the macOS development host and reachable from each device.
- Use split network routes for live Android ↔ Windows testing:
  - **Windows is remote and must use the macOS development host Tailscale URI**, currently `http://relay-tailnet.example.invalid:<port>`.
  - **Android is local and should use the macOS development host LAN URI**, currently `http://relay-lan.example.invalid:<port>`, because the phone does not have Tailscale enabled.
  - These are different URIs for the same Mac-hosted backend/database. Keep the database name/account pairing consistent; do not force both clients onto one URI unless a fresh reachability check proves both devices can route to it.
  - Observed phone failure with Tailscale IP: `SocketException: Network is unreachable`, `relay-tailnet.example.invalid`.

- M5 backend DB published:

  ```bash
  spacetime publish -s local -p backend/spacetimedb/module '<m5-regression-db>' -y
  ```

## Launch Bob on Android

From the sigRelay repo:

```bash
SIGRELAY_SPACETIMEDB_URI="http://${SIGRELAY_RELAY_HOST}:3000" ./scripts/run-m5-android.sh --no-resident
```

Expected launch details:

- Account: `<bob-regression-account-id>`
- Peer: `<alice-regression-account-id>`
- Database: `<m5-regression-db>`
- Runtime: `spacetimedb-http-m5`
- Debug build label printed by the script.

## Capture and inspect phone state

```bash
export PATH="$HOME/Library/Android/sdk/platform-tools:$PATH"
adb devices -l
: "${SIGRELAY_EVIDENCE_DIR:?Set an existing local evidence directory}"
adb -s "$SIGRELAY_DEVICE_SERIAL" exec-out screencap -p > "$SIGRELAY_EVIDENCE_DIR/sigrelay-android.png"
adb -s "$SIGRELAY_DEVICE_SERIAL" shell uiautomator dump /sdcard/window.xml >/dev/null
adb -s "$SIGRELAY_DEVICE_SERIAL" pull /sdcard/window.xml "$SIGRELAY_EVIDENCE_DIR/sigrelay-window.xml" >/dev/null
```

Then inspect the screenshot and/or UI XML before tapping.

Useful XML fields:

- `content-desc`
- `text`
- `bounds`
- `enabled`
- `clickable`

## Successful M5 request/reply flow from this run

### 1. Alice sends first request before Bob is ready

Alice cockpit submitted a draft before Bob had published a request seal target. Backend showed the message went to the sink path:

- `message_request_sink`: contained Alice message.
- `message_request_thread`: empty.
- `message_request_message`: empty.

This is expected privacy behavior for unavailable/no-bootstrap recipient state.

### 2. Bob launches and publishes request seal target

After Bob launched on Android, backend showed both seal targets:

- `<alice-regression-account-id>`
- `<bob-regression-account-id>`

### 3. Alice sends a second request

Alice cockpit submitted another validation draft. Backend showed:

- `message_request_thread`: one visible pending request.
- `recipient_account_id`: `<bob-regression-account-id>`
- `requester_account_id`: `<alice-regression-account-id>`
- `state`: `pendingRequest`
- `visible_to_recipient`: `true`
- `message_count`: `1`

Phone UI showed:

- Alice request plaintext visible/decrypted.
- Request panel: “This conversation is still a request”.
- Buttons: `Reply`, `Add to contacts`, `Delete chat`, `Block`.

### 4. Agent replies from Bob via ADB

The UI dump identified the Reply button bounds and composer bounds. The agent tapped Reply, focused the plaintext field, typed, and tapped Send.

Example typed text:

```text
<test reply text>
```

Important ADB typing note:

- Use `%s` for spaces with `adb shell input text`.
- Do **not** use URL-style `%20`; on this device it inserted literal `%20` text.

Example:

```bash
adb -s "$SIGRELAY_DEVICE_SERIAL" shell input tap 225 2417   # Reply, after confirming bounds
adb -s "$SIGRELAY_DEVICE_SERIAL" shell input tap 500 2865   # Composer, after confirming bounds
adb -s "$SIGRELAY_DEVICE_SERIAL" shell input text 'Example%svalidation%sreply'
adb -s "$SIGRELAY_DEVICE_SERIAL" shell input tap 1196 1593  # Send, after confirming bounds
```

If bad text is inserted, clear safely:

```bash
adb -s "$SIGRELAY_DEVICE_SERIAL" shell input keyevent KEYCODE_MOVE_END
for i in $(seq 1 70); do adb -s "$SIGRELAY_DEVICE_SERIAL" shell input keyevent 67; done
```

### 5. Verify route establishment

Backend checks:

```bash
PATH="$HOME/.local/bin:$PATH" spacetime sql '<m5-regression-db>' "SELECT * FROM relationship_route" -s local
PATH="$HOME/.local/bin:$PATH" spacetime sql '<m5-regression-db>' "SELECT * FROM direct_conversation" -s local
PATH="$HOME/.local/bin:$PATH" spacetime sql '<m5-regression-db>' "SELECT * FROM message_request_thread" -s local
PATH="$HOME/.local/bin:$PATH" spacetime sql '<m5-regression-db>' "SELECT * FROM ciphertext_envelope" -s local
```

Successful observed results:

- `relationship_route` state became `established`.
- `direct_conversation` existed: `<regression-conversation-id>`.
- `message_request_thread` state became `established`.
- Bob reply stored as ciphertext from `<bob-regression-account-id>` to `<alice-regression-account-id>`.

### 6. Verify Alice cockpit snapshot

Alice cockpit snapshot after Bob reply showed:

- `conversationId`: `<regression-conversation-id>`
- `hasError`: `false`
- `hasSenderRequestShell`: `false`
- `messageCount`: `3`
- `incomingMessageCount`: `1`
- incoming preview: `<test reply text>`

This confirms request → Bob-visible → Bob reply → established route → Alice receives reply.

## Recommended future improvement

Turn the manual ADB sequence into a narrow, configured validation recipe/tool, not a generic phone automation tool.

Possible safe verbs:

- `android.screenshot`
- `android.inspectUi`
- `android.tapConfigured(label/actionId)` for known controls only
- `android.typeIntoConfiguredField(fieldId, boundedText)`
- `sigrelay.android.replyToVisibleRequest(text)` as a higher-level recipe

Keep it scoped to configured package/device and visible UI assertions. No arbitrary shell, selectors, or cross-app interaction.


## Windows M5 launch via inspector

For fresh M5 validation, start the Windows cockpit/broker with fixed environment values, build the Windows debug app, then press the app launch button or call MCP `app.launch`. The generated inspector config writes those values into a fixed Dart-defines profile for the Windows build; `app.launch` starts the built executable directly. The remote caller still cannot provide commands, args, env, paths, or shell text.

Example operator-side values:

```powershell
$env:SIGRELAY_SPACETIMEDB_URI = "http://${env:SIGRELAY_RELAY_HOST}:3000"
$env:SIGRELAY_SPACETIMEDB_DATABASE = '<m5-fresh-db>'
$env:SIGRELAY_CURRENT_ACCOUNT_ID = '<alice-fresh-account-id>'
$env:SIGRELAY_PEER_ACCOUNT_ID = '<bob-fresh-account-id>'
$env:SIGRELAY_DEBUG_INTEGRATION_PAIRING_TOKEN = 'local-dogfood-debug-token'
npm run windows:cockpit
```

For fresh database/account changes after the cockpit is already running, use the inspector cockpit **Set M5 profile** button or its exact MCP equivalent `validation.m5_profile.set` instead of restarting the cockpit with new environment variables. It updates only bounded M5 values in the generated Dart-defines profile. Rebuild `flutter-windows-debug`, then `app.launch` starts the direct executable with those baked-in values.

Do not replace this with caller-provided launch args/env; that would turn the safe button model into a remote shell-shaped problem with nicer upholstery.

## Fresh M5 happy-path recipe — proven 2026-05-15

This is the current repeatable recipe for continuing M5 validation without using the project owner as a screenshot/env-var courier. It was proven against fresh DB `<m5-fresh-db>` with Alice on Windows and Bob on Android.

### Key learnings

- Fresh backend DB is not enough for clean evidence. Clear app-local state or use unique account IDs.
  - Android readable/protocol state persisted across a DB switch until `pm clear` was run.
  - Good default: clear Android state **and** use fresh account IDs.
- Windows Alice should be controlled through the inspector build-profile flow.
  - Use cockpit **Set M5 profile** or MCP `validation.m5_profile.set` to update bounded M5 DB/account values in the generated Dart-defines profile.
  - Set Windows to the macOS development host **Tailscale** backend URI, e.g. `http://relay-tailnet.example.invalid:3001` for current M7 validation; Windows is not on the macOS development host LAN.
  - Rebuild `flutter-windows-debug` so the app has the new compile-time defines.
  - Then use `app.launch` normally; it starts the built executable directly.
  - Do **not** restart the cockpit just to change env vars.
  - Do **not** add caller-provided launch args/env to `app.launch`.
- MCP bridge tokens are short-lived/session-only. Do not write them to docs, memory, or result files.
- ADB text input spaces are awkward:
  - Use `%s` for spaces, e.g. `Fresh%sBob%sreply`.
  - Do **not** use `%20`; on the observed device it inserted literal `%20` text.

### 0. Publish or choose a fresh DB

Example:

```bash
spacetime publish -s local -p backend/spacetimedb/module sigrelay-m5-validation-YYYYMMDD-HHMMSS -y
```

Record the DB name and identity in the result file.

### 1. Start/confirm Windows cockpit + MCP bridge

On Windows, start the cockpit once:

```powershell
npm run windows:cockpit
```

From the cockpit:

1. Arm a short lease with the capabilities needed for the run.
2. Start the MCP bridge.
3. Provide the test inspector connection details through the operator’s private setup channel.

Set `SIGRELAY_INSPECTOR_CLIENT` to the path of a compatible local test inspector
client. The recorded run verified the bridge's tool list before using it:

```bash
node "$SIGRELAY_INSPECTOR_CLIENT" tools \
  | jq '{toolCount:(.tools|length), hasM5Profile:([.tools[].name] | index("validation.m5_profile.set") != null)}'
```

Expected: `hasM5Profile: true`.

### 2. Set Windows Alice's fresh build profile without restart

Press cockpit **Set M5 profile** or call MCP `validation.m5_profile.set` before building/launching Alice:

```json
{
  "projectId": "sigrelay",
  "appId": "flutter-windows-debug",
  "spacetimeDbUri": "http://relay-tailnet.example.invalid:3000",
  "database": "sigrelay-m5-validation-YYYYMMDD-HHMMSS",
  "currentAccountId": "<alice-fresh-account-id>",
  "peerAccountId": "<bob-fresh-account-id>",
  "currentAccountLabel": "M5 Windows Alice Fresh",
  "peerAccountLabel": "M5 Phone Bob Fresh"
}
```

Expected result:

- `updated: true`
- `profile.database` is the fresh DB
- current/peer account IDs match the intended run
- `dartDefinesPath` points to the generated `sigrelay-m5-dart-defines.json`
- detail says to rebuild the Windows debug app before `app.launch`

### 3. Clear and launch Android Bob

```bash
ADB=$HOME/Library/Android/sdk/platform-tools/adb
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" shell pm clear com.example.flutter_app

SIGRELAY_SPACETIMEDB_URI="http://${SIGRELAY_RELAY_HOST}:3000" \
SIGRELAY_SPACETIMEDB_DATABASE=sigrelay-m5-validation-YYYYMMDD-HHMMSS \
SIGRELAY_CURRENT_ACCOUNT_ID='<bob-fresh-account-id>' \
SIGRELAY_CURRENT_ACCOUNT_LABEL='M5 Phone Bob Fresh' \
SIGRELAY_PEER_ACCOUNT_ID='<alice-fresh-account-id>' \
SIGRELAY_PEER_ACCOUNT_LABEL='M5 Windows Alice Fresh' \
SIGRELAY_CURRENT_ENDPOINT_ID='<bob-fresh-endpoint-id>' \
SIGRELAY_CURRENT_LOCATOR_LOOKUP_VALUE='<bob-fresh-locator>' \
SIGRELAY_PEER_LOCATOR_LOOKUP_VALUE='<alice-fresh-locator>' \
./scripts/run-m5-android.sh --no-resident
```

Use LAN URL for Android (`relay-lan.example.invalid`) unless a current reachability check proves Tailscale works from the phone.

### 4. Build, launch Windows Alice, and confirm empty request shell

MCP/cockpit call sequence:

1. `app.status` — executable exists and process not already running.
2. `app.build` with build id `flutter-windows-debug` — rebuilds the app with the updated Dart-defines profile.
3. `app.launch` — starts the built `flutter_app.exe` directly and returns inspector-owned process metadata.
4. Wait for debug integration pipe.
5. `app.integration.status.read` — integration compiled/enabled/paired/initialized.
6. `app.integration.conversation.snapshot.read` — fresh request conversation should have `messageCount = 0`.

Expected fresh Alice snapshot before sending:

```text
conversationId = <request-conversation-id>
messageCount = 0
hasError = false
hasSenderRequestShell = false
```

### 5. Alice sends first-contact request through MCP debug integration

Use the bounded draft controls:

1. `app.integration.conversation.draft.set`
2. `app.integration.conversation.draft.submit`
3. `app.integration.conversation.snapshot.read`

Expected Alice snapshot after request:

```text
conversationId = <request-conversation-id>
messageCount = 1
outgoingMessageCount = 1
hasSenderRequestShell = true
latest plaintext preview = <request text>
```

### 6. Verify Bob pending request UI

For a synthetic test account, set `SIGRELAY_EVIDENCE_DIR` to an existing local
evidence directory, then capture the Android screenshot and XML:

```bash
ART="${SIGRELAY_EVIDENCE_DIR:?Set an existing local evidence directory}/m5-matrix-YYYY-MM-DD"
mkdir -p "$ART"
ADB=$HOME/Library/Android/sdk/platform-tools/adb
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" exec-out screencap -p > "$ART/android-fresh-request-received.png"
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" shell uiautomator dump /sdcard/window.xml >/dev/null
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" pull /sdcard/window.xml "$ART/android-fresh-request-received.xml" >/dev/null
```

Expected XML evidence:

- request plaintext appears in a `content-desc`
- sender is the fresh Alice account/label
- pending action buttons exist:
  - `Reply`
  - `Add to contacts`
  - `Delete chat`
  - `Block`
- banner says the conversation is still a request

### 7. Bob replies via ADB

Only tap after confirming bounds in the XML/screenshot. Observed bounds are device/layout-specific; do not blindly reuse them if the UI changed.

Example pattern:

```bash
ADB=$HOME/Library/Android/sdk/platform-tools/adb
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" shell input tap <reply-button-x> <reply-button-y>
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" shell input tap <composer-x> <composer-y>
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" shell input text 'Fresh%stest%sreply'
"$ADB" -s "$SIGRELAY_DEVICE_SERIAL" shell input tap <send-button-x> <send-button-y>
```

After send, capture another screenshot/XML. Expected:

- request banner is gone
- `Reply selected` is gone
- Bob reply appears locally
- established/incoming acknowledged labels are visible depending on side and timing

### 8. Verify Alice receives reply and route is established

MCP `app.integration.conversation.snapshot.read` should show:

```text
conversationId = <established-conversation-id>
messageCount = 2
outgoingMessageCount = 1
incomingMessageCount = 1
hasError = false
hasSenderRequestShell = false
incoming preview = <Bob reply text>
```

### 9. Capture backend SQL evidence

```bash
DB=sigrelay-m5-validation-YYYYMMDD-HHMMSS
ART="${SIGRELAY_EVIDENCE_DIR:?Set an existing local evidence directory}/m5-matrix-YYYY-MM-DD"
{
  echo "# Fresh M5 SQL evidence"
  for table in message_request_thread message_request_message message_request_sink relationship_route direct_conversation ciphertext_envelope; do
    echo
    echo "## $table"
    spacetime sql "$DB" "SELECT * FROM $table" -s local || true
  done
} > "$ART/fresh-m5-sql-evidence.txt"
```

Expected happy-path SQL:

- `message_request_thread`: one Alice→Bob request thread, state established, visible to recipient.
- `message_request_message`: Alice request message with encrypted request envelope retained.
- `relationship_route`: `rr:dm:<alice>:<bob>`, state established.
- `direct_conversation`: `dm:<alice>:<bob>` exists.
- `ciphertext_envelope`: Bob reply exists from Bob to Alice with incoming acknowledged delivery state.

### 10. Clean up

If the Windows app was launched by inspector, stop it through MCP/cockpit:

```text
app.stop(projectId="sigrelay", appId="flutter-windows-debug")
```

Do not stop arbitrary Windows processes manually through generic shell access; use the broker-owned `app.stop` path.

### Continuation checklist

When continuing later, start here:

- [ ] Confirm current branch and working tree; avoid overwriting unrelated local changes.
- [ ] Pick/publish a fresh DB and write its identity into the result file.
- [ ] Start Windows cockpit once and MCP bridge from cockpit.
- [ ] Use cockpit **Set M5 profile** or MCP `validation.m5_profile.set` for fresh Alice values.
- [ ] Rebuild Windows `flutter-windows-debug` so the Dart defines are baked in.
- [ ] Clear Android app state and launch Bob with matching fresh values.
- [ ] Launch Alice via MCP `app.launch`.
- [ ] Run request → Bob pending UI evidence → Bob reply → Alice snapshot → SQL evidence.
- [ ] Update the result file and artifact list.
- [ ] Stop inspector-owned Windows app with `app.stop`.
- [ ] Run `git diff --check` before closeout.



## M5 future testing speed notes

These notes came from the 2026-05-15 agent-assisted Android + Windows M5 validation run.

## Fast path by row type

- For sender-only privacy rows — nonexistent target, request-disabled, no-bootstrap/unavailable — skip Android entirely. Use Windows `validation.m5_profile.set` -> `app.build` -> `app.launch`, send via debug draft, capture Alice snapshot, then scoped SQL. These rows only need sender-visible ambiguity and backend sink/no-route evidence.
- For recipient-action rows — delete-chat, block, reply/allow — use fresh Android Bob state and fresh account IDs. Capture Android XML/PNG before the action, after the action, and after Alice sends a follow-up message.
- For rows that mutate Bob policy or backend fixture state, prefer existing local SpacetimeDB testing procedures over app UI setup when the policy itself is not what is being validated. Reset the fixture immediately after the probe.

## Windows MCP/cockpit loop

- Use the proven sequence: `validation.m5_profile.set` -> `app.build` -> `app.launch` -> `app.integration.conversation.snapshot.read` -> `app.stop`.
- Rebuild is required after profile changes because Windows M5 values are baked into generated Dart defines. Do not launch stale binaries and then debug phantom account mismatches. That way lies madness, and probably another 40 minutes.
- Avoid the old `flutter run` Windows profile for matrix work. Direct `flutter_app.exe` launch starts/stops reliably; `flutter run` was slower and made process ownership brittle.
- Treat MCP bearer tokens as session-only. Never paste them into docs, memory, artifacts, or committed files.
- Always stop the inspector-owned Windows app with `app.stop`; do not use arbitrary process killing.

## Android/ADB loop

- Clear Android app-local state before fresh recipient evidence: `adb -s "$SIGRELAY_DEVICE_SERIAL" shell pm clear com.example.flutter_app`.
- Use unique account IDs per row unless the row intentionally validates persistence or repeated sends.
- Android UI labels often appear as `content-desc`, not `text`, in uiautomator XML. Search both.
- Derive tap coordinates from XML `bounds` and tap the center of the target button. For example, `Delete chat` was found via `content-desc="Delete chat"`.
- For ADB text entry, use `%s` for spaces. `%20` can be preserved literally by `adb shell input text`, which is memorable in the same way a rake is memorable after stepping on it.
- After Bob-side actions, capture XML/PNG immediately, then have Alice send a follow-up message and capture Bob again. The follow-up is what proves sender ambiguity stayed intact.

## SQL/evidence shortcuts

- Keep SQL scoped to the row's fresh Alice account. Full-table dumps become noisy quickly once several probes share the same DB.
- SpacetimeDB SQL in this setup did not support `LIKE` in the attempted evidence query. Prefer exact-column predicates such as `requester_account_id = '<alice>'`, `sender_account_id = '<alice>'`, or participant account equality.
- Do not compare option-typed columns directly to strings in ad-hoc SQL; it can fail on types like `(some: String | none: ())`.
- For target-class privacy rows, expected backend shape is usually:
  - Alice snapshot: `request:<alice>:<target>`, `hasError=false`, `hasSenderRequestShell=true`, message `stored for delivery`.
  - Backend: exactly one `message_request_sink` for the sender message; no new `message_request_thread`, `relationship_route`, `direct_conversation`, or `ciphertext_envelope` for the pair.
- For delete-chat, useful proof shape is:
  - Before delete: Bob sees plaintext request and pending actions.
  - After delete: Bob sees no local readable messages/actions.
  - After Alice follow-up: Alice still sees request-shell/stored-for-delivery; Bob remains locally empty.
  - SQL: thread state `deletedLocal`, first message in `message_request_message`, follow-up in `message_request_sink`, route still pending, no direct conversation.

## Artifact naming

Use row-prefixed artifact names so later evidence is findable without spelunking:

- `m5-mr06-nonexistent-target-sql-evidence.txt`
- `m5-mr06-request-disabled-sql-evidence.txt`
- `m5-mr06-no-bootstrap-sql-evidence.txt`
- `m5-mr05-delete-chat-sql-evidence.txt`
- `android-delete-probe-request-received.{png,xml}`
- `android-delete-probe-after-delete.{png,xml}`
- `android-delete-probe-after-second-alice-send.{png,xml}`

## Future helper ideas

- Add a tiny row-runner script that generates unique Alice/Bob IDs, writes the Windows M5 profile, and prints the exact SQL evidence commands for the selected row.
- Add a SQL evidence helper that takes `DB`, `ALICE`, and optional `BOB/TARGET`, then emits scoped thread/message/sink/route/conversation/ciphertext sections without unsupported `LIKE` predicates.
- Add an Android XML helper that extracts clickable nodes by `content-desc` and prints center-tap coordinates.

### Remaining matrix work

The fresh happy path now covers M5-MR-01..04 and happy-path evidence capture. Still deferred:

- M5-MR-05: live delete-chat/block behavior and sender-side ambiguity comparison.
- M5-MR-06: live nonexistent/unavailable/request-disabled target probes.
- M5-MR-08: live encrypted request-phase negative matrix.
- M5-MR-07 follow-up: final judgement on whether public CRDH-shaped protocol metadata is acceptable under the endpoint/device abstraction audit.
