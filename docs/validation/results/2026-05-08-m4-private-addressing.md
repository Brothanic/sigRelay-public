# M4 Private Addressing Validation Result — 2026-05-08

## Summary

- Result: pass as focused automated/local regression; full hardware rerun still required for fresh Android + Windows validation.
- Confidence level: focused regression.
- Operator(s): development manager.
- Branch: `task/m4-009-create-reusable-validation-protocol-suite`.
- Commit: `06f163c` (`06f163c7240478922eb39241f41a46f04ba771bd`).
- Working tree clean before run: no; this result file was created for the run.
- Validation source: `docs/validation/m4-private-addressing.md`.

## Environment

- Backend URI: `http://127.0.0.1:3000` for local SQL probes.
- SpacetimeDB database: `<m4-regression-db>`.
- SpacetimeDB database identity: not re-queried in this focused rerun.
- Fresh database: no; reused the M4-008 validation database containing prior Android/Windows messages.
- Mac host/IP used by Android: not used in this run; no Android device was attached over ADB.
- Windows device: not used in this run.
- Android device: not attached; `adb devices` returned no devices/emulators.
- Artifact folder or screenshot location: `/tmp/sigrelay-m4-validation-suite/`.

## Client roles

Windows/Alice:

- Account ID: `acct-alice-m4`
- Label: `M4 Windows Alice`
- Peer account ID: `acct-bob-m4`
- Endpoint ID/suffix: `windows-endpoint` by default runbook convention; not live-verified in this run.
- Locator lookup value: `m4loc-acct-alice-m4`

Android/Bob:

- Account ID: `acct-bob-m4`
- Label: `M4 Phone Bob`
- Peer account ID: `acct-alice-m4`
- Endpoint ID/suffix: `android-endpoint` by default runbook convention; not live-verified in this run.
- Locator lookup value: `m4loc-acct-bob-m4`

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
  - Notes/output: `spacetime build` completed successfully; CLI noted SpacetimeDB v2.2.0 available while current is v2.1.0.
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
  - Notes/output: built `aarch64-linux-android` release bridge and staged `apps/flutter_app/android/app/src/main/jniLibs/arm64-v8a/libsigrelay_libsignal_bridge.so`.
- Windows bridge build/stage:
  - Command: `powershell -ExecutionPolicy Bypass -File .\scripts\build-protocol-bridges.ps1 windows`
  - Result: deferred.
  - Notes/output: requires Windows host; not run from this Mac session.
- Validation helper syntax:
  - Command: `bash -n scripts/validation/m4-capture-evidence.sh`
  - Result: pass.
  - Notes/output: no syntax errors.
- Validation helper smoke:
  - Command: `./scripts/validation/m4-capture-evidence.sh > /tmp/sigrelay-m4-validation-suite/evidence-smoke.md`
  - Result: pass.
  - Notes/output: generated repository/tooling evidence.
- Validation helper HTTP SQL:
  - Command: `SIGRELAY_SPACETIMEDB_URI='http://127.0.0.1:3000' SIGRELAY_SPACETIMEDB_DATABASE='<m4-regression-db>' SIGRELAY_VALIDATION_RUN_SQL=1 ./scripts/validation/m4-capture-evidence.sh > /tmp/sigrelay-m4-validation-suite/evidence-sql.md`
  - Result: pass.
  - Notes/output: public tables queried; expected private table denials observed via unauthenticated HTTP SQL.
- Whitespace check:
  - Command: `git diff --check`
  - Result: pass.
  - Notes/output: no whitespace errors.

## Local integration setup

- Backend start command: existing `spacetime start` process was already running (`process list` showed `young-bison running ... :: spacetime start`).
- Backend publish command: not rerun; this focused regression reused the existing `<m4-regression-db>` database.
- Database cleanup/reset command, if any: none; this run intentionally inspected existing M4-008 message state.
- Android reachability check: deferred; `adb devices` returned no attached devices/emulators.
- Evidence helper output pasted or linked: `/tmp/sigrelay-m4-validation-suite/evidence-sql.md`.

## Scenario results

### M4-PA-01 — Fresh backend publish/start

- Result: deferred.
- Evidence: backend build passed and existing local `spacetime start` process was running, but no fresh database publish/reset was performed.
- Notes: this run validates the suite and existing DB state, not a fresh backend closeout.

### M4-PA-02 — Fresh Android + Windows client setup

- Result: deferred.
- Evidence: Android bridge build/stage passed; Windows bridge build and live client launches were not run.
- Notes: ADB reported no attached Android device, and no Windows shell/device was available from this session.

### M4-PA-03 — Alice-first request-only first contact

- Result: deferred for live hardware; covered by automated contract tests.
- Evidence: backend test `M4 first-contact request receipt is request-only with no bootstrap material or CRDH` passed.
- Notes: no fresh Alice-first manual action was performed in this run.

### M4-PA-04 — Bob reciprocal reply establishes pending route

- Result: deferred for live hardware; prior DB state shows Bob→Alice retained message evidence.
- Evidence: public `ciphertext_envelope` rows include Bob→Alice messages in `dm:acct-alice-m4:acct-bob-m4`.
- Notes: establishment transition was not freshly exercised from a reset state.

### M4-PA-05 — Bidirectional established CRDH sends

- Result: pass for reused-state inspection; deferred for fresh hardware rerun.
- Evidence: public `ciphertext_envelope` rows include Bob→Alice, Alice→Bob, and Bob→Alice messages with CRDH metadata and no raw endpoint fields.
- Notes: this confirms the existing validation DB still reflects bidirectional CRDH-routed sends.

### M4-PA-06 — Restart/durability

- Result: deferred for live hardware; covered by automated local-history tests.
- Evidence: Flutter tests passed controller/readable-history restart cases; shared core tests passed persisted conversation/message loading.
- Notes: no physical app restart was performed in this run.

### M4-PA-07 — Public/private backend inspection

- Result: pass.
- Evidence: unauthenticated HTTP SQL probes succeeded for public tables and denied private tables.
- Notes: the helper intentionally used HTTP SQL, not privileged local `spacetime sql`.

Public SQL checked:

```text
direct_conversation:
- conversation_id=dm:acct-alice-m4:acct-bob-m4 participants=acct-alice-m4 + acct-bob-m4

ciphertext_envelope:
- id=1 sender=acct-bob-m4 recipient=acct-alice-m4 conversation=dm:acct-alice-m4:acct-bob-m4 kind=prekey crdh=b70d650a05e9... sender_address=acct-bob-m4
- id=2 sender=acct-alice-m4 recipient=acct-bob-m4 conversation=dm:acct-alice-m4:acct-bob-m4 kind=prekey crdh=1ea82b77f794... sender_address=acct-alice-m4
- id=3 sender=acct-bob-m4 recipient=acct-alice-m4 conversation=dm:acct-alice-m4:acct-bob-m4 kind=prekey crdh=b70d650a05e9... sender_address=acct-bob-m4
```

Private SQL denial checked:

```text
account_endpoint: curl exit 22 / HTTP 400 / no such table or private table denial
contact_route_device_handle: curl exit 22 / HTTP 400 / no such table or private table denial
ciphertext_envelope_route_metadata: curl exit 22 / HTTP 400 / no such table or private table denial
```

Raw endpoint exposure search:

```text
The public `ciphertext_envelope` schema exposed sender/recipient accounts, conversation ID, ciphertext, delivery state, and encryption metadata. The metadata contained `sigrelay_protocol_recipient_contact_route_device_handle`, `sigrelay_protocol_message_kind`, `sigrelay_protocol_referenced_one_time_prekey_id`, and `sigrelay_protocol_sender_address`; no raw endpoint ID field was exposed in the public rows inspected.
```

### M4-PA-08 — Negative privacy probes

- Result: pass for automated contract coverage; deferred for live reducer/client probes.
- Evidence: backend tests passed request-only first-contact, raw endpoint metadata rejection, stale issued CRDH sink-ACK behavior, sink ACK disjoint IDs, and endpoint/identity continuity seams.
- Notes: no fresh manual nonexistent/unavailable target probe was performed against live clients.

Probe notes:

- Nonexistent target: contract coverage only in this run.
- Unavailable/no-bootstrap target: contract coverage only in this run.
- Malformed/random never-issued CRDH: contract coverage only in this run.

### M4-PA-09 — Evidence capture and closeout

- Result: pass.
- Evidence: evidence helper generated `/tmp/sigrelay-m4-validation-suite/evidence-smoke.md` and `/tmp/sigrelay-m4-validation-suite/evidence-sql.md`; automated logs are in `/tmp/sigrelay-m4-validation-suite/automated-gates.log` and `/tmp/sigrelay-m4-validation-suite/full-gates.log`.
- Notes: this dated result file records the suite's first dogfood run.

## Limitations

- This was not a fresh full M4 milestone validation run.
- No Windows bridge build or Windows client launch was run from this Mac session.
- No Android device was attached, so Android launch/reachability/manual messaging were not rerun.
- The database was reused from prior M4-008 validation, so public SQL evidence confirms retained state rather than proving fresh setup from zero.
- Live negative privacy probes should still be run from a fresh database when doing a full milestone closeout rerun.

## Blockers

- Android device unavailable over ADB during this run.
- Windows validation host unavailable from this session.

## Follow-up recommendations

- Run a full hardware validation using this result file as the template when Android and Windows are both available.
- For that full rerun, publish/reset a fresh validation database first and record the database identity.
- Add a small backend publish/identity capture helper if fresh database setup remains repetitive.
- Consider adding reducer-level live negative-probe helpers so nonexistent/unavailable/garbage-CRDH probes are easier to repeat without manual UI automation.

## Final recommendation

Do not treat this as a full replacement for M4-008. Treat it as the suite's first focused regression/dogfood pass: the automated gates and public/private backend inspection passed, and the suite clearly identified the hardware scenarios that still require a fresh rerun.
