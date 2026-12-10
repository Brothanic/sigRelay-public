# M5 Private Message Requests Validation Result — 2026-05-09

## Summary

- Result: in-progress
- Confidence level: partial hardware validation now passing for request reply + established bidirectional messaging; negative/privacy edge scenarios still pending
- Operator(s): project owner and the development manager
- Branch: task/m5-008-run-end-to-end-private-message-request-validation
- Commit: 6df25b5 (latest validation-label commit after fresh6 fix)
- Working tree clean before run: yes before M5-008 branch setup; result/task files now in progress
- Validation source: `docs/validation/m5-private-message-requests.md`

## Environment

- Backend URI: `http://127.0.0.1:3000` locally; Android should use Mac LAN URI; Windows default script uses `http://relay-tailnet.example.invalid:3000`.
- SpacetimeDB database: `<fresh-validation-db>`
- SpacetimeDB database identity: `<database-identity>`
- Fresh database: yes
- Mac host/IP used by Android: `relay-lan.example.invalid`
- Windows device: the project owner Windows validation client via `scripts/run-m5-validation-windows-alice.ps1`
- Android device: Samsung SM S918B via ADB device `<device-serial>`, ABI `arm64-v8a`
- Artifact folder or screenshot location: `/tmp/sigrelay-m5-validation-evidence-initial.md`; Android flutter sessions included fresh5/fresh6 debug runs; DB/public SQL evidence recorded below


## Latest fresh6 checkpoint — 2026-05-10

Fresh validation pair after the CRDH/prekey replay fix:

Windows/Alice:

- Account ID: `<alice-fresh6-account-id>`
- Label: `M5 Fresh6 Windows Alice`
- Endpoint ID: `<alice-fresh6-endpoint-id>`
- Locator lookup value: `<alice-fresh6-locator>`

Android/Bob:

- Account ID: `<bob-fresh6-account-id>`
- Label: `M5 Fresh6 Phone Bob`
- Endpoint ID: `<bob-fresh6-endpoint-id>`
- Locator lookup value: `<bob-fresh6-locator>`
- Build label: `m5-sync-442aa3ce18a4`

Validated so far:

- Android and Windows launched against `<fresh-validation-db>` with fresh6 account IDs and visible build label `m5-sync-442aa3ce18a4`.
- Alice→Bob request/reply path reached established state: public `direct_conversation` contains `<fresh6-established-conversation-id>`.
- The project owner manually sent multiple messages after the fix and reported back-and-forth messaging appears to work.
- Public ciphertext evidence shows the expected Signal transition: the first Bob→Alice reciprocal/establishment envelope is a `prekey` message referencing Alice one-time prekey `1000`; all subsequent fresh6 envelopes in both directions are `session` messages with no referenced one-time prekey. This specifically validates the fresh5 `invalid prekey identifier` regression fix.
- Public/private exposure spot-checks: public `direct_conversation` and `ciphertext_envelope` are readable; private `message_request_thread`, `account_endpoint`, and `ciphertext_envelope_route_metadata` reject HTTP SQL reads with `no such table ... may be marked private`.

Fresh6 public ciphertext summary:

```text
server 15: <bob-fresh6-account-id> -> <alice-fresh6-account-id>, kind=prekey, prekey=1000, acknowledged
server 16: <alice-fresh6-account-id> -> <bob-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 17: <bob-fresh6-account-id> -> <alice-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 18: <alice-fresh6-account-id> -> <bob-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 19: <alice-fresh6-account-id> -> <bob-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 20: <alice-fresh6-account-id> -> <bob-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 21: <bob-fresh6-account-id> -> <alice-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 22: <bob-fresh6-account-id> -> <alice-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 23: <bob-fresh6-account-id> -> <alice-fresh6-account-id>, kind=session, prekey=null, acknowledged
server 24: <alice-fresh6-account-id> -> <bob-fresh6-account-id>, kind=session, prekey=null, acknowledged
```

Still not fully validated/recorded:

- Fresh7 pre-recipient-online attempt: Alice sent five request messages before Android/Bob was running; backend stored them in private `message_request_sink`, not visible `message_request_thread`, so they correctly did not appear on Bob. This is useful negative/offline-before-recipient-bootstrap evidence, but does not satisfy the visible multi-message pending-thread pass.
- Multiple Alice pre-acceptance encrypted request messages in the same pending request thread after Bob has published endpoint/seal target: fresh7 two-message pass recorded; consider a restart/catch-up variant before final closeout.
- Add/allow without reply staying private.
- Delete-chat/block/nonexistent/unavailable/request-disabled response-shape comparison.
- Restart/catch-up hardware pass on fresh6.
- Windows-side PowerShell parser/build-wrapper evidence beyond successful runtime use.

## Client roles

Windows/Alice:

- Account ID: `<alice-account-id>`
- Label: `M5 Full Windows Alice`
- Peer account ID: `<bob-account-id>`
- Endpoint ID/suffix: `<alice-endpoint-id>`
- Locator lookup value: `<alice-locator>`

Android/Bob:

- Account ID: `<bob-account-id>`
- Label: `M5 Full Phone Bob`
- Peer account ID: `<alice-account-id>`
- Endpoint ID/suffix: `<bob-endpoint-id>`
- Locator lookup value: `<bob-locator>`

## P0 decision coverage

- First-contact anti-enumeration/privacy gate:
  - Result:
  - Evidence:
- Non-enumerating encrypted first-message requests:
  - Implemented/design-only/deferred:
  - Result:
  - Evidence:
- Opaque endpoint/device abstraction cleanup:
  - Result:
  - Evidence:

## Fast automated gates

- Backend tests:
  - Command: `cd backend/spacetimedb/module && npm test`
  - Result: pass
  - Notes/output: 28 Node tests passed during manager verification.
- Backend typecheck:
  - Command: `cd backend/spacetimedb/module && npm run typecheck`
  - Result: pass
  - Notes/output: `tsc --noEmit` passed.
- Backend build:
  - Command: `cd backend/spacetimedb/module && npm run build`
  - Result: pass
  - Notes/output: `spacetime build` completed successfully.
- Shared core tests:
  - Command: `cd packages/shared_core && dart test`
  - Result: pass
  - Notes/output: passed during manager verification.
- Flutter analyze:
  - Command: `cd apps/flutter_app && flutter analyze`
  - Result: pass
  - Notes/output: no issues found during manager verification.
- Flutter tests:
  - Command: `cd apps/flutter_app && flutter test`
  - Result: pass
  - Notes/output: passed during manager verification.
- Validation helper/script checks:
  - Command: `bash -n scripts/run-m5-android.sh scripts/run-m5-android-debug.sh scripts/validation/m5-capture-evidence.sh`
  - Result: pass
  - Notes/output: added M5 launch/evidence helpers plus one-command Android Bob / Windows Alice validation wrappers; Windows PowerShell parse still needs Windows-side validation.
- Whitespace check:
  - Command: `git diff --check`
  - Result: pass
  - Notes/output: no whitespace errors after M5-008 setup/fresh publish fix.
- Android bridge build/stage:
  - Command: `./scripts/build-protocol-bridges.sh android`
  - Result: pass
  - Notes/output: staged `apps/flutter_app/android/app/src/main/jniLibs/arm64-v8a/libsigrelay_libsignal_bridge.so`.
- macOS host bridge build:
  - Command: `./scripts/build-protocol-bridges.sh host`
  - Result: pass
  - Notes/output: built local dylib; Windows DLL must be built/staged on Windows.

## Local integration setup

- Backend start command: existing local SpacetimeDB on `127.0.0.1:3000`.
- Backend publish command: `spacetime publish -s local -p backend/spacetimedb/module '<fresh-validation-db>' -y` — pass after removing duplicate `messageRequestMessage.senderMessageKey` index collision.
- Database cleanup/reset command, if any: none; fresh database name used.
- Android reachability check: `adb -s "$SIGRELAY_DEVICE_SERIAL" shell ... nc relay-lan.example.invalid 3000` returned `LAN_CONNECT_OK`.
- Evidence helper output pasted or linked: `/tmp/sigrelay-m5-validation-evidence-initial.md`; initial public/private SQL probes pass, including private denial for message request tables. Phone screenshots: workspace artifacts `sigrelay-m5/phone-diagnostic-error.png` and `sigrelay-m5/phone-after-enum-fix.png`.


Wrapper commands:

```bash
./scripts/run-m5-validation-android-bob.sh
```

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\run-m5-validation-windows-alice.ps1
```

## Scenario results

### M5-MR-01 — Fresh backend and client setup

- Result: partial pass
- Evidence: fresh DB published; Android Bob launched successfully against `http://relay-lan.example.invalid:3000` / `<fresh-validation-db>`; fresh6 Android/Windows pair ran with build label `m5-sync-442aa3ce18a4`; public SQL shows established `<fresh6-established-conversation-id>`.
- Notes: first publish attempt exposed duplicate SpacetimeDB index collision on `messageRequestMessage.senderMessageKey`; fixed by relying on the generated unique accessor and republished successfully. Subsequent validation retries used fresh account IDs on the same validation database to avoid stale local/client state while preserving debugging evidence.

### M5-MR-02 — Alice sends first-contact request

- Result: partial pass
- Evidence: Earlier fresh runs showed Alice request envelopes reaching Bob's inbound request surface and Bob could reply; fresh6 reached established state after Alice initiated and Bob replied.
- Notes: Still need an explicitly recorded pass for multiple Alice pre-acceptance encrypted request-phase messages in the same pending request thread.

### M5-MR-03 — Bob sees inbound request

- Result: partial pass
- Evidence: Fresh2/fresh5 debugging screenshots showed Bob's inbound request panel and typed composer path; fresh6 Bob successfully replied, implying inbound request visibility and decrypt path were usable.
- Notes: Need final clean screenshot/log capture if this is promoted from partial to full pass.

### M5-MR-04 — Accept/reply establishes route

- Result: partial pass
- Evidence: Fresh6 public SQL shows `direct_conversation` for `<fresh6-established-conversation-id>`; ciphertext server messages 15-24 show first reciprocal Bob→Alice envelope as `prekey` followed by session messages in both directions; the project owner manually sent a bunch of messages and reported it works.
- Notes: Reply establishment and established bidirectional sends are validated. Separate add-to-contacts/allow without reply remains pending.

### M5-MR-05 — Reject/ignore/block stays non-enumerating to sender

- Result: pending
- Evidence: automated backend/privacy tests previously passed, but no fresh6 manual response-shape comparison recorded yet.
- Notes: Delete-chat/block/nonexistent/unavailable/request-disabled comparison remains a closeout gap.

Response-shape comparison:

```text
valid pending target:
nonexistent target:
request-disabled/unavailable target:
blocked/rejected path:
```

### M5-MR-06 — Nonexistent/unavailable target probes

- Result: pending
- Evidence:
- Notes:

Probe notes:

- Nonexistent target:
- No-bootstrap/unavailable target:
- Request-disabled target:

### M5-MR-07 — Endpoint/device abstraction exposure audit

- Result: partial pass
- Evidence: Fresh6 public SQL for `direct_conversation` and `ciphertext_envelope` exposed conversation IDs, account IDs, encryption metadata, CRDH metadata, and delivery state; no raw endpoint IDs appeared in the public excerpts. HTTP SQL reads for private `message_request_thread`, `account_endpoint`, and `ciphertext_envelope_route_metadata` returned `no such table ... may be marked private`.
- Notes: Static/test exposure gates passed earlier; final closeout should paste/search the full endpoint exposure audit output.

Public SQL checked:

```text
<paste request/conversation/ciphertext excerpts here>
```

Private SQL denial checked:

```text
<paste private table denial excerpts here>
```

Raw endpoint exposure search:

```text
<paste search result or statement that no raw endpoint IDs were present>
```

### M5-MR-08 — Encrypted first-message decision validation

- Result: partial pass
- Implemented/design-only/deferred: implemented for M5 using the native/local request-envelope path selected in M5-007A.
- Evidence: Fresh runs validated encrypted request open/reply sufficiently to reach Bob's inbound request UI and establish fresh6; backend/private request tables remain private over public SQL.
- Notes: Need explicit clean evidence for multiple pre-acceptance encrypted messages and negative/non-enumerating request targets before full pass.

### M5-MR-09 — Restart, catch-up, and chat UX regression gates

- Result: partial pass
- Evidence: Flutter widget regressions passed for burst autoscroll, composer focus, catch-up open newest, scroll-up preservation, persisted readable history, and keyboard-safe request shell. Fresh5 Android screenshot verified keyboard/composer layout.
- Notes: Hardware restart/catch-up on fresh6 is still pending.

Chat UX notes:

- Burst autoscroll checked: yes/no
- Rapid composer focus checked: yes/no
- Catch-up opens at newest checked: yes/no
- Intentional scroll-up preservation checked: yes/no

### M5-MR-10 — Evidence capture and closeout

- Result: pending
- Evidence:
- Notes:

## Limitations

- Fresh6 is a strong positive checkpoint for request reply establishment and post-establishment bidirectional messaging, but it is not yet a full M5 closeout run.
- The validation database is no longer pristine because it contains prior failed fresh attempts; fresh account IDs were used to isolate current behavior.
- Manual evidence currently relies partly on the project owner's runtime report plus public SQL inspection; final closeout should capture screenshots/log excerpts for each required scenario.

## Blockers

- No current blocker for the fresh5 repeated-prekey failure; fresh6 public SQL confirms the fix.
- Remaining M5 closeout blockers are unvalidated scenarios rather than known failing implementation: add/allow private behavior, delete/block/nonexistent/unavailable response-shape comparison, multiple pre-acceptance request messages, and hardware restart/catch-up.

## Follow-up recommendations

- Resume with fresh6 or a fresh7 pair after sleep and run the remaining scenario matrix deliberately instead of exploratory messaging.
- Capture screenshots/logs for Alice request sends, Bob inbound request display, Bob reply, Alice receipt, and established back-and-forth.
- Run a focused negative/privacy probe pass and paste response-shape comparison into this file.

## Final recommendation

Closeout / rerun required / split blockers first: continue validation after rest; do not close M5 yet, but the core request-reply-to-established-DM path is now passing on Android ↔ Windows.


### 2026-05-11 fresh7 visible pending-thread checkpoint

After Android/Bob had launched and published its endpoint/request seal target, Alice sent two additional pre-acceptance request messages. Android/Bob displayed a pending inbound request card: `From <alice-fresh7-account-id>`, `2 message(s) waiting locally`, with Reply/Add to contacts/Delete chat/Block actions. Backend private SQL showed visible `message_request_thread` `<fresh7-request-thread-id>` in `pendingRequest` with `message_count = 2`, plus two `message_request_message` rows. Screenshot: the private capture record.

Interpretation: offline delivery should work after Bob has a published request inbox seal target. The earlier five pre-Bob-launch messages were sink-accepted because Bob had not yet published request-receiving material for the fresh7 identity, so storing them visibly would have created an account/bootstrap oracle.


### 2026-05-11 request-phase UX correction

The project owner clarified the intended UX: request-phase messages should look like normal chat messages in the conversation transcript. The request-specific controls should live in a bottom banner/sheet (Reply/Add to contacts/Delete chat/Block). That bottom banner is the indicator that the messages are still in request state. The current mid-list “Message requests / N message(s) waiting locally” card is validation-useful but not the desired product shape.


### 2026-05-11 fresh8 request-UX patch validation

After the request-phase UX correction, Android/Bob fresh8 displayed two Alice pre-acceptance request messages as normal inbound chat bubbles (`1`, `2`) with `message request` delivery/context labels. The old mid-list `Message requests / N message(s) waiting locally` panel was absent. Request controls rendered as bottom conversation chrome above the composer: `This conversation is still a request`, explanatory copy, `From <alice-fresh8-account-id>`, and Reply/Add to contacts/Delete chat/Block actions. Backend private SQL showed `message_request_thread` `<fresh8-request-thread-id>` in `pendingRequest` with `message_count = 2`, plus two `message_request_message` rows. Screenshot: the private capture record.

The project owner noted the shape is better and acceptable for validation, though the production version should declutter the bottom chrome/copy.


### 2026-05-11 fresh8 reply establishment after UX patch

The project owner confirmed Bob's reply path looked good after the request-UX patch. Android/Bob switched from request conversation `<fresh8-request-conversation-id>` to established `<fresh8-established-conversation-id>`; the two request messages remained visible as incoming acknowledged chat bubbles and Bob's reply appeared as an outgoing delivered-to-backend bubble. Backend private SQL showed fresh8 `message_request_thread` moved to `established`; public `direct_conversation` contains `<fresh8-established-conversation-id>`; public `ciphertext_envelope` server message 25 is Bob→Alice `prekey` with request-reply proof metadata and referenced one-time prekey `1000`. Screenshot: the private capture record.


### 2026-05-11 fresh8 established bidirectional pass

After Bob's reply established `<fresh8-established-conversation-id>`, the project owner manually sent multiple messages from both Windows/Alice and Android/Bob and confirmed both sides looked good. Android UI evidence showed later Alice messages rendered as incoming acknowledged bubbles after the transition; backend ciphertext evidence showed fresh8 established messages continuing after Bob's request-reply prekey envelope, using session envelopes in the established DM. Screenshot: the private capture record.


### 2026-05-11 fresh8 restart/catch-up pass

The owner relaunched Android/Bob after fresh8 establishment and confirmed the established conversation history was still present, then sent additional Alice→Bob messages while validating catch-up and confirmed catch-up worked. Android UI evidence after relaunch/catch-up showed the established fresh8 chat still open with the latest Alice messages (`o2`, `o3`, `o4`, `oo5`, `o7`, `forgot o6`) rendered as incoming acknowledged bubbles. Backend ciphertext evidence showed fresh8 established session envelopes continuing through server messages 33-39 on `<fresh8-established-conversation-id>`, acknowledged after Bob caught up. Screenshot: the private capture record.
