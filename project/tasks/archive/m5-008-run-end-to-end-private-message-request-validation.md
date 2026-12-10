# M5-008 — Run end-to-end private message-request validation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m5-008-run-end-to-end-private-message-request-validation
- **Depends on:** M5-003, M5-004, M5-005, M5-007, M5-007A
- **Unblocks:** M5 closeout
- **Created:** 2026-05-09
- **Updated:** 2026-05-15
- **Closed:** 2026-05-15

## Goal
Validate M5 private message requests and P0 privacy cleanup end-to-end on real Android ↔ Windows clients plus fast automated/privacy gates.

## Scope
- Run `docs/validation/m5-private-message-requests.md`.
- Fill a result file under `docs/validation/results/` from `template-m5-private-message-requests.md`.
- Validate encrypted request-phase message sequence, Bob-side request UX, private add/allow, delete-chat, block, reply establishment, and established CRDH sends.
- Validate negative paths: nonexistent, unavailable/no-bootstrap, request-disabled, deleted-chat, privately allowed, established, and blocked.
- Validate Alice-scoped/global rate limits with low test override values.
- Validate endpoint/device abstraction exposure gates.
- Re-run M4 chat UX gates: burst autoscroll, rapid composer focus, catch-up opens newest, intentional scroll-up preservation.

## Required Fast Gates
- `cd backend/spacetimedb/module && npm test`
- `cd backend/spacetimedb/module && npm run typecheck`
- `cd backend/spacetimedb/module && npm run build`
- `cd packages/shared_core && dart test`
- `cd apps/flutter_app && flutter analyze`
- `cd apps/flutter_app && flutter test`
- validation helper syntax checks if helpers are added
- `git diff --check`

## Hardware/Manual Gates
- Fresh Alice→Bob encrypted request-phase message sequence.
- Bob sees/decrypts pending request sequence.
- Bob replies and route becomes established with reciprocal signal.
- Bob add-to-contacts/allow stays private.
- Delete-chat/block remain non-enumerating to Alice.
- Established bidirectional sends work.
- Restart/catch-up preserves request/conversation state.

## Completion Criteria
- M5 result file records pass/fail/deferred for every scenario.
- Limitations are separated from blockers.
- Public/client-readable state does not expose raw endpoint IDs.
- M5 closeout recommendation is recorded honestly.


## Progress Notes

### 2026-05-10 fresh6 checkpoint

Validated and recorded in `docs/validation/results/2026-05-09-m5-private-message-requests.md`:

- Fresh6 Android Bob / Windows Alice ran with build label `m5-sync-442aa3ce18a4`.
- Request reply establishment reached public direct conversation `<fresh6-established-conversation-id>`.
- The project owner manually sent multiple messages after the fix and reported back-and-forth messaging appears to work.
- Public ciphertext sequence confirms the intended Signal shape after the fresh5 fix:
  - server message 15 Bob→Alice: `prekey`, referenced one-time prekey `1000`;
  - server messages 16-24 both directions: `session`, no referenced one-time prekey;
  - all fresh6 public envelopes were incoming-acknowledged.
- Public/private exposure spot-checks passed for the sampled tables: public conversation/ciphertext rows are readable, while `message_request_thread`, `account_endpoint`, and `ciphertext_envelope_route_metadata` reject HTTP SQL reads as private.

Previously pending before M5 closeout; closed 2026-05-15:

- Explicitly recorded multiple pre-acceptance request messages in one pending thread.
- Add/allow without reply staying private.
- Delete-chat/block/nonexistent/unavailable/request-disabled response-shape comparison.
- Hardware restart/catch-up evidence.
- Final screenshot/log evidence capture and closeout recommendation.


### 2026-05-11 UX correction from live testing

The project owner clarified the intended request-phase UX after fresh7: decrypted request-phase messages should render in the normal chat transcript as message bubbles. The request state should be indicated by a bottom action banner/sheet containing Reply/Add to contacts/Delete chat/Block, not by a separate mid-list “Message requests” card that hides the messages behind a count. The banner is the indicator that the conversation is still a request. This should be treated as an M5 UX follow-up/correction rather than a protocol blocker.

### 2026-05-11 fresh8 established bidirectional pass

After the request UX correction and Bob reply establishment, the project owner manually sent multiple messages from both Windows/Alice and Android/Bob. Both sides looked good. Captured Android UI screenshot and backend ciphertext evidence showing established post-reply traffic on `<fresh8-established-conversation-id>`.

### 2026-05-11 fresh8 restart/catch-up pass

The project owner relaunched Android/Bob after fresh8 establishment and confirmed history persisted. Alice then sent additional messages and Bob catch-up worked after relaunch/offline interval. Captured Android UI screenshot and backend ciphertext evidence through fresh8 server messages 33-39, all established `session` envelopes acknowledged on `<fresh8-established-conversation-id>`.

### 2026-05-12 Windows validation automation bottleneck

The project owner noted that Windows-side validation is now a main bottleneck because the development manager can launch/inspect/control Android via ADB but cannot equivalently launch, inspect, or automate the Windows client. Captured this as a P1 deferred tooling decision in `docs/deferred-decisions.md`. Current recommendation: preserve the dedicated macOS development host / main-PC boundary and do not assume broad remote shell or desktop access to the project owner's Windows PC is acceptable. A narrow sigRelay validation/debug companion may be preferable to broad host access, but only if separation from production is treated as the central requirement: debug-only entrypoints, separate build flags/targets where possible, no production registration, localhost-or-paired access only, explicit tokens, high-level sigRelay validation actions only, no arbitrary shell/filesystem access, and CI/release gates proving the companion/API cannot ship in production artifacts. Treat “accidentally became a backdoor” as the main failure mode.

### 2026-05-15 M5 closeout

The project owner approved closing M5 after the final M5-MR-08 compact comparison pass and final gate sweep.

Closed evidence:

- Result file: `docs/validation/results/2026-05-15-m5-private-message-requests-agent-assisted.md`
- M5-MR-08 comparison artifact: retained privately
- Fresh DB: `<m5-fresh-db>`
- Covered: fresh first-contact request/reply, pending-visible repeated pre-acceptance sends, add/allow without reply, delete-chat, block, nonexistent, no-bootstrap/unavailable, request-disabled, established restart/catch-up, endpoint/device abstraction, and redundant public CRDH metadata removal.
- Final gates passed: backend `npm test` (28 pass), backend `npm run typecheck`, backend `npm run build`, shared core `flutter test` (23 pass), Flutter app `flutter analyze`, Flutter app `flutter test` (62 pass), `bash -n scripts/run-m5-android.sh`, production CRDH-key grep, and `git diff --check`.
- Cleanup completed: Windows app stopped through MCP, Android app force-stopped and no app PID remained.

Known non-blocker: Windows PowerShell syntax parse was deferred because `pwsh` is unavailable on the Mac host.
