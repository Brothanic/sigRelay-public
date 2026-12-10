# M4 Private Addressing Validation Result — 2026-05-08 Full Hardware Pass

## Summary

- Result: pass for the original privacy/protocol checklist; superseded by a later UX-gate addition that must be rerun for current full-suite closeout.
- Confidence level: full M4 privacy/protocol validation with one repaired live negative-probe bug; burst-message UX coverage was added afterward.
- Operator(s): project owner and the development manager.
- Branch: `task/m4-009-create-reusable-validation-protocol-suite`.
- Final code commit: `be6a441` (`fix: make first-contact sink lookup live-safe`).
- Validation source: `docs/validation/m4-private-addressing.md`.

## Environment

- Backend URI for local SQL probes: `http://127.0.0.1:3000`.
- Backend URI used by Android: `http://relay-lan.example.invalid:3000`.
- Backend URI used by Windows: `http://relay-tailnet.example.invalid:3000`.
- SpacetimeDB database: `<full-validation-db>`.
- SpacetimeDB database identity: `<database-identity>`.
- Fresh database: yes; published with `spacetime publish -s local -p backend/spacetimedb/module '<full-validation-db>' -y`.
- Android device: Samsung SM S918B via ADB device `<device-serial>`, ABI `arm64-v8a`.
- Windows device: the project owner's Windows machine, launched from `<sigRelay-checkout>`.
- Artifact folder: logs and screenshots in the private capture record.

## Client roles

Windows/Alice:

- Account ID: `<alice-account-id>`
- Label: `M4 Full Windows Alice`
- Peer account ID: `<bob-account-id>`
- Endpoint ID/suffix: `<alice-endpoint-id>`
- Locator lookup value: `<alice-locator>`

Android/Bob:

- Account ID: `<bob-account-id>`
- Label: `M4 Full Phone Bob`
- Peer account ID: `<alice-account-id>`
- Endpoint ID/suffix: `<bob-endpoint-id>`
- Locator lookup value: `<bob-locator>`

## Fast automated gates

- Backend tests:
  - Command: `cd backend/spacetimedb/module && npm test`
  - Result: pass.
  - Notes/output: 9/9 M4 privacy contract tests passed.
- Backend typecheck:
  - Command: `cd backend/spacetimedb/module && npm run typecheck`
  - Result: pass.
  - Notes/output: `tsc --noEmit` completed successfully.
- Backend build:
  - Command: `cd backend/spacetimedb/module && npm run build`
  - Result: pass.
  - Notes/output: `spacetime build` completed successfully.
- Flutter analyze:
  - Command: `cd apps/flutter_app && flutter analyze`
  - Result: pass.
  - Notes/output: `No issues found!`
- Flutter tests:
  - Command: `cd apps/flutter_app && flutter test`
  - Result: pass.
  - Notes/output: 27/27 tests passed.
- Shared core tests:
  - Command: `cd packages/shared_core && dart test`
  - Result: pass.
  - Notes/output: 14/14 tests passed.
- Android bridge build/stage:
  - Command: `./scripts/build-protocol-bridges.sh android`
  - Result: pass.
  - Notes/output: built and staged `apps/flutter_app/android/app/src/main/jniLibs/arm64-v8a/libsigrelay_libsignal_bridge.so`.
- Windows bridge build/stage:
  - Command: `powershell -ExecutionPolicy Bypass -File .\scripts\build-protocol-bridges.ps1 windows`
  - Result: pass by hardware validation implication.
  - Notes/output: the project owner ran the Windows bridge/app path and the Windows client successfully sent/received M4 traffic. Raw command log was not captured in this file.
- Validation helper syntax:
  - Command: `bash -n scripts/validation/m4-capture-evidence.sh`
  - Result: pass.
- Validation helper HTTP SQL:
  - Command: `SIGRELAY_SPACETIMEDB_URI='http://127.0.0.1:3000' SIGRELAY_SPACETIMEDB_DATABASE='<full-validation-db>' SIGRELAY_VALIDATION_RUN_SQL=1 ./scripts/validation/m4-capture-evidence.sh`
  - Result: pass.
- Whitespace check:
  - Command: `git diff --check`
  - Result: pass.

## Local integration setup

- Backend start command: existing `spacetime start` process on `0.0.0.0:3000`.
- Backend publish command: `spacetime publish -s local -p backend/spacetimedb/module '<full-validation-db>' -y`.
- Database cleanup/reset command, if any: none; a new database name was used for the full run.
- Android reachability check: `adb shell 'toybox nc -w 3 relay-lan.example.invalid 3000 ...'` returned `LAN_CONNECT_OK`.
- Initial fresh public SQL: `direct_conversation`/`ciphertext_envelope` were queryable and empty for the new full accounts before traffic.

## Scenario results

### M4-PA-01 — Fresh backend publish/start

- Result: pass.
- Evidence: publish created `<full-validation-db>`, identity `<database-identity>`.
- Notes: after a negative-probe bug fix, the same DB was republished successfully without data deletion.

### M4-PA-02 — Fresh Android + Windows client setup

- Result: pass.
- Evidence: Android launched cleanly against the fresh full accounts with no visible errors; screenshot `android-full-accounts-initial.png` showed no local messages yet. The project owner launched Windows Alice with matching full-account environment and successfully sent/received messages.
- Notes: fresh account IDs avoided stale local readable history from the earlier M4-008 account pair.

### M4-PA-03 — Alice-first request-only first contact

- Result: pass.
- Evidence: Windows/Alice sent `alice first full`; Android/Bob displayed it as incoming acknowledged. Backend row 1 was `<alice-account-id> -> <bob-account-id>` with CRDH metadata and no raw endpoint ID.
- Notes: this exercised the real first contact path from a fresh account pair.

### M4-PA-04 — Bob reciprocal reply establishes pending route

- Result: pass.
- Evidence: Android/Bob sent `bob reciprocal full`; the project owner confirmed it reached Windows. Backend row 2 was `<bob-account-id> -> <alice-account-id>` with CRDH metadata and incoming acknowledgement.
- Notes: this is the live pending-to-established proof point for the fresh run.

### M4-PA-05 — Bidirectional established CRDH sends

- Result: pass.
- Evidence: Windows/Alice sent `alice established full` and Android displayed it as incoming acknowledged; Android/Bob sent `bob established full` and the project owner confirmed it reached Windows. Backend rows 3 and 4 showed the expected bidirectional CRDH-routed traffic.
- Notes: public rows exposed account/conversation/ciphertext metadata and CRDH values, not raw endpoint IDs.

### M4-PA-06 — Restart/durability

- Result: pass.
- Evidence: Android was killed/relaunched and screenshots showed prior four-message history still present with no visible errors. The project owner restarted Windows and confirmed the conversation still looked good, then sent `alice after restart full`; Android displayed it as incoming acknowledged. Backend row 5 confirmed the post-restart send.
- Notes: validates local readable/protocol state durability for the tested path on both clients.

### M4-PA-07 — Public/private backend inspection

- Result: pass.
- Evidence: final unauthenticated HTTP SQL inspection found public conversation/ciphertext rows, denied private table probes, and found no raw full-account endpoint IDs in public evidence output.
- Notes: public SQL helper uses HTTP SQL, not privileged local `spacetime sql`.

Public SQL checked:

```text
direct_conversation rows included:
- <established-conversation-id> participants=<alice-account-id>+<bob-account-id>

ciphertext_envelope rows=5:
- id=1 sender=<alice-account-id> recipient=<bob-account-id> kind=prekey crdh=<alice-crdh> sender_address=<alice-account-id>
- id=2 sender=<bob-account-id> recipient=<alice-account-id> kind=prekey crdh=<bob-crdh> sender_address=<bob-account-id>
- id=3 sender=<alice-account-id> recipient=<bob-account-id> kind=prekey crdh=<alice-crdh> sender_address=<alice-account-id>
- id=4 sender=<bob-account-id> recipient=<alice-account-id> kind=prekey crdh=<bob-crdh> sender_address=<bob-account-id>
- id=5 sender=<alice-account-id> recipient=<bob-account-id> kind=prekey crdh=<alice-crdh> sender_address=<alice-account-id>
```

Private SQL denial checked:

```text
account_endpoint: public SQL denied as expected
contact_route_device_handle: public SQL denied as expected
ciphertext_envelope_route_metadata: public SQL denied as expected
```

Raw endpoint exposure search:

```text
No `<alice-endpoint-id>` or `<bob-endpoint-id>` string was found in the public evidence helper output.
```

### M4-PA-08 — Negative privacy probes

- Result: pass after live bug fix.
- Evidence: live HTTP procedure probe for valid sender `<alice-account-id>` to nonexistent recipient `<nonexistent-account-id>` returned a pending-shaped first-contact request receipt with no bootstrap material or CRDH. Repeating the call returned the same non-enumerating shape. Random never-issued CRDH submit failed with generic route-unavailable behavior and did not create public ciphertext rows.
- Notes: the first live negative probe exposed a backend crash in `findFirstContactRequestSink`: the code called a multi-column generated index filter with too many positional elements. Fixed by looking up the sink through its primary `sinkRequestKey` instead. Gates passed and the DB was republished before rerunning probes.

Probe notes:

- Nonexistent target:

  ```text
  ["<alice-account-id>","<nonexistent-account-id>","<sink-relationship-key>",[0,[]],"<sink-conversation-id>",[timestamp]]
  ```

- Unavailable/no-bootstrap target: covered by the nonexistent-recipient sink path; no separate live fixture for an account-without-bootstrap was available from public procedures.
- Malformed/random never-issued CRDH:

  ```text
  submit_ciphertext_envelope with random 64-hex CRDH returned `Ciphertext route is unavailable.` / HTTP 500 and did not create a public envelope.
  ```

### M4-PA-09 — Chat UX regressions: bursts, focus, and catch-up

- Result: not covered by this original full run.
- Evidence: the project owner later reproduced Windows/Flutter UX regressions: an Android-originated burst initially did not keep Windows pinned after the first message; rapid Windows sends could lose composer focus; Windows-originated catch-up on Android did not open at the newest message.
- Notes: this scenario was added to the suite after this result file was first written. Current full-suite closeout requires rerunning these chat UX gates.

### M4-PA-10 — Evidence capture and closeout

- Result: pass for original privacy/protocol checklist; rerun required for the current expanded suite.
- Evidence: this result file plus logs/screenshots in the private capture record.
- Notes: final code commit includes the negative-probe fix. Later UX coverage/fix work is tracked separately from this original hardware run.

## Limitations

- Windows build/run logs were not copied into this result file; Windows behavior is recorded from the project owner's live confirmations and backend/Android evidence.
- The original run did not include burst incoming-message/autoscroll, rapid composer focus, or Android catch-up-at-newest validation; these gaps later caught real UX regressions and are now explicit suite gates.
- The unavailable/no-bootstrap negative probe did not use a separate live fixture because public procedures do not currently create an account without bootstrap material. The nonexistent-recipient sink path covers the same external non-enumerating request shape for M4.
- Random CRDH failure currently surfaces as HTTP 500 with a generic route-unavailable error. This is acceptable for M4's bounded garbage-probe behavior, but a future API polish task could map it to a cleaner client error envelope.

## Blockers

- None for the original M4 privacy/protocol closeout.
- Current expanded full-suite closeout requires rerunning the new chat UX gates on Windows/Android hardware.

## Follow-up recommendations

- Rerun Android → Windows burst incoming-message, Windows rapid-send focus, and Windows → Android catch-up/newest-message validation before claiming the current expanded M4 suite is fully green.
- Add a reducer/procedure-level negative-probe helper or test fixture for no-bootstrap/unavailable accounts in a future validation tooling task.
- Consider mapping expected route-unavailable failures away from raw HTTP 500 for cleaner client/operator diagnostics.
- Consider making the validation launch scripts optionally suffix account IDs automatically for fresh-run isolation.

## Final recommendation

Call the M4 privacy/protocol path done for the original checklist. For the current expanded validation suite, rerun the chat UX gates before claiming full-suite closeout.
