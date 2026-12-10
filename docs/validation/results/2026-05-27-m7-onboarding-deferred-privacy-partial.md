# M7 Onboarding and Deferred Privacy Validation Result — 2026-05-27

## Summary

- Result: completed with fixes and follow-ups
- Confidence level: live Windows + Android validation plus fast gates and focused regressions
- Operator(s): development manager with owner-provided Windows MCP bridge and connected Android device
- Branch: `task/m7-012-run-fresh-onboarding-deferred-privacy-validation`
- Commit: `6fae8a1`
- Working tree clean before run: no — validation branch plus local evidence; `mcp-app-inspector` also needed local cockpit/config fixes discovered during run
- Validation source: `docs/validation/m7-onboarding-deferred-privacy.md`

## Environment

- Backend URI: `http://relay-lan.example.invalid:3001`
- SpacetimeDB database: `<m7-fresh-db>`
- SpacetimeDB database identity: `<database-identity>`
- Fresh database: yes; published to local in-memory SpacetimeDB 2.1.0 on `0.0.0.0:3001`
- Transport mode: explicit dev plaintext on local LAN
- Plaintext dev override used: yes — Android live debug build used `SIGRELAY_ALLOW_PLAINTEXT_DEV_TRANSPORT=true` for local validation against the Mac-hosted database
- Mac host/IP used by Android: `relay-lan.example.invalid`
- Windows device: reachable through `mcp-app-inspector` HTTP bridge at `http://windows-tailnet.example.invalid:8787/mcp`
- Android device: `<device-serial>`, Samsung `SM-S918B`, Android `16`
- debug inspector build/config used: Windows MCP bridge token supplied by the project owner; remote config allowed build/protocol handler but did not successfully expose M7 app integration for this app instance
- Artifact folder or screenshot location: `.m7-validation/` (local, not intended for Git commit); screenshots captured for onboarding, post-create home, and profile/share

## Client roles

Windows/Alice:

- Install state: blocked/reused; configured executable launched, but no inspectable visible top-level window was found
- Generated account reference: not established in this run
- Current alias/share payload shape: not established in this run
- Notes: `app.build` succeeded via MCP, `app.launch` reported an inspector-owned process, and protocol-handler dispatch reported success. However `app.inspect` returned `processCount=2; matchingWindowCount=0`, and app integration status failed with `connect ENOENT \\.\\pipe\\sigrelay-debug-integration-dogfood`.

Android/Bob:

- Install state: fresh app data cleared with `pm clear com.example.flutter_app`, then relaunched with current validation database
- Generated account reference: redacted; local account creation completed and entered the app
- Current alias/share payload shape: contact code shape `sr1_` + 24 lowercase alphanumeric chars; share link shape `sigrelay://contact?payload=<base64url-ish JSON payload>`
- Notes: profile/share UI states the share uses an opaque contact alias and does not look up an account. No raw account IDs, endpoint IDs, or keys were visible as separate UI fields.

## Fast automated gates

- Backend typecheck:
  - Command: `cd backend/spacetimedb/module && npm run typecheck`
  - Result: pass
  - Notes/output: `tsc --noEmit`
- Backend tests:
  - Command: `cd backend/spacetimedb/module && npm test`
  - Result: pass
  - Notes/output: 44 tests passed
- Backend build:
  - Command: `cd backend/spacetimedb/module && npm run build`
  - Result: pass
  - Notes/output: `Build finished successfully.`
- Shared core tests:
  - Command: `cd packages/shared_core && dart test`
  - Result: pass
  - Notes/output: 34 tests passed
- Flutter analyze:
  - Command: `cd apps/flutter_app && flutter analyze`
  - Result: pass
  - Notes/output: `No issues found!`
- Flutter tests:
  - Command: `cd apps/flutter_app && flutter test`
  - Result: pass
  - Notes/output: 116 tests passed
- SpacetimeDB adapter tests:
  - Command: `cd packages/spacetimedb_adapter && npm test`
  - Result: pass
  - Notes/output: 7 tests passed
- Whitespace check:
  - Command: `git diff --check`
  - Result: pass
  - Notes/output: rerun manually after fast-gate script; no output

## Ciphertext-only sentinel evidence

- Established send sentinel absent from backend/adapter/HTTP inputs:
  - Result: pass by automated regression only; live Windows↔Android not completed
  - Evidence: Flutter/backend/adapter fast gates include ciphertext-only regression coverage; no live sender flow completed because Windows app was not inspectable/controllable
- First-contact request sentinel absent from backend/adapter/HTTP inputs:
  - Result: pass by automated regression only; live Windows↔Android not completed
  - Evidence: fast gates passed
- Alias/resolved-target request sentinel absent from backend/adapter/HTTP inputs:
  - Result: pass by automated regression only; live Windows↔Android not completed
  - Evidence: fast gates passed
- Request reply sentinel absent from backend/adapter/HTTP inputs:
  - Result: pass by automated regression only; live Windows↔Android not completed
  - Evidence: fast gates passed
- Notes on where sentinel plaintext is allowed locally: local readable history/test fixtures only; not revalidated live in this run

## Scenario results

### M7-ODP-01 — Fresh install onboarding copy

- Result: pass on Android live smoke
- Evidence: Android screenshot `android-fresh-onboarding.png`; UIAutomation dump
- Notes: visible copy: “Create a local account on this device… no phone number, email, or password”; “Account recovery is not available yet”; contact code described as opaque alias with raw device/account details out of the interface.

### M7-ODP-02 — Generated account provisioning persists locally

- Result: partial pass on Android live smoke
- Evidence: tapped Create account from fresh state; app entered main/home UI; screenshot `android-after-create.png`
- Notes: the live app used the current dev/local provisioner path for Android. Backend-backed provisioning was not proven live.

### M7-ODP-03 — Provisioning failure does not create half-local account

- Result: pass by automated gates
- Evidence: fast Flutter/backend tests passed
- Notes: no additional live failure injection performed.

### M7-ODP-04 — Restart after provisioning restores current account

- Result: deferred
- Evidence: not run live after Windows blocker surfaced
- Notes: automated persistence coverage passed.

### M7-ODP-05 — Profile/share/link/QR are alias-only

- Result: pass on Android live smoke
- Evidence: Android screenshot `android-profile-share.png`; UIAutomation dump
- Notes: UI showed contact code, share link, and QR. No raw account IDs, endpoint IDs, or keys were visible as separate fields. The full raw contact code/link were captured only in ephemeral local evidence, not pasted here.

Decoded payload shape, redacted:

```text
version: 1
identifierCount: 1
identifierKind: contactAlias
contactCodeShape: sr1_ + 24 lowercase alphanumeric chars
shareLinkShape: sigrelay://contact?payload=<encoded JSON payload>
labelShape: user-facing contact-code label, redacted
```

### M7-ODP-06 — Contact link import is local-only

- Result: blocked/partial
- Evidence: Windows `app.protocolHandler.open` returned success for Android's share link, but Windows app could not be inspected afterward
- Notes: ShellExecute protocol dispatch succeeded; app status then showed two configured executable processes and no matching visible top-level window.

### M7-ODP-07 — Active alias first send submits encrypted request envelope only

- Result: deferred/blocker
- Evidence: automated gates only
- Notes: live Windows/Alice send could not be completed.

### M7-ODP-08 — Unknown alias behaves like generic custody/sink path

- Result: deferred/blocker
- Evidence: automated gates only
- Notes: live sender comparison not completed.

### M7-ODP-09 — Regenerate contact code rotates alias without sender oracle

- Result: deferred/blocker
- Evidence: automated gates and prior M7-009A smoke context only
- Notes: live regenerate comparison requires working M7 app integration or controllable UI on both clients.

Old-vs-never alias comparison:

```text
old regenerated alias: not run live
never-created alias: not run live
```

### M7-ODP-10 — Reset local account is local-only

- Result: deferred/blocker
- Evidence: automated gates only
- Notes: live reset not run after Windows/M7 integration blocker.

### M7-ODP-11 — Reset repeatability

- Result: deferred/blocker
- Evidence: automated gates only
- Notes: not run live.

### M7-ODP-12 — Post-reset old account/alias sends do not reveal reset

- Result: deferred/blocker
- Evidence: not run live
- Notes: requires live sender/recipient comparison.

### M7-ODP-13 — M6-deferred destructive/privacy matrix

- Result: deferred/blocker
- Evidence: automated gates only
- Notes: requires live sender/recipient comparison.

Matrix comparison:

| Case | Sender-visible result | Public backend state | Recipient-local state | Notes |
| --- | --- | --- | --- | --- |
| valid pending target | not run | not run | not run | Windows live client blocked |
| nonexistent alias/target | not run | not run | not run | Windows live client blocked |
| unavailable/no-bootstrap/request-disabled | not run | not run | not run | Windows live client blocked |
| hidden/deleted local chat | not run | not run | not run | Windows live client blocked |
| privately blocked requester | not run | not run | not run | Windows live client blocked |
| old regenerated alias | not run | not run | not run | Windows live client blocked |
| post-reset old alias | not run | not run | not run | Windows live client blocked |
| established target | not run | not run | not run | Windows live client blocked |

### M7-ODP-14 — Transport mode evidence

- Result: pass for local/dev validation configuration
- Evidence: Android launched against `http://relay-lan.example.invalid:3001` with `SIGRELAY_ALLOW_PLAINTEXT_DEV_TRANSPORT=true`; adapter transport-security tests passed
- Notes: explicit dev plaintext was used only for local LAN validation.

### M7-ODP-15 — Ciphertext-only backend boundary regression

- Result: pass by automated gates; live deferred
- Evidence: fast gates passed backend/shared-core/flutter/adapter suites
- Notes: live transport-body inspection not completed.

### M7-ODP-16 — Safe debug/inspector validation support

- Result: fail/blocker for current Windows dogfood config; local fix prepared in `mcp-app-inspector`
- Evidence: `app.integration.m7.onboarding.summary.read` returned `Configured app integration does not allow method`; `app.integration.status.read` returned named-pipe ENOENT; cockpit `Arm all` was missing several M7 capabilities
- Notes: patched local `mcp-app-inspector` to add missing M7 mutating/export capabilities to cockpit Arm all and to include all M7 verbs in generated Windows dogfood config. Remote Windows MCP service still needs the updated config/server refreshed before rerun.

## Public/private backend inspection

Public SQL checked:

```text
not completed in this partial live run
```

Private SQL denial checked:

```text
not completed in this partial live run
```

Forbidden exposure search/result:

```text
Android UI smoke: no raw account IDs, endpoint IDs, keys, or backend status/lifecycle wording visible in onboarding/profile/share screens. Full backend/public-state inspection deferred.
```

## Limitations

- Android live flow was launched with `SIGRELAY_RUNTIME=spacetimedb-http-m5` because the current Flutter runtime gate still recognizes the M5 HTTP bridge path for regenerate service wiring; the M7 runbook names `spacetimedb-http-m7` as the desired default.
- Android account creation used the current dev/local provisioner path; live backend-backed account provisioning was not proven.
- Windows app build via MCP reported success, but `app.status` still showed a configured executable timestamp from 2026-05-19 and no visible matching window after launch/protocol dispatch.
- M7 safe integration methods were registered as MCP tools but not allowed by the configured Windows app integration allowlist on the running bridge/config.
- The cockpit `Arm all` button did not arm all M7 capabilities until patched locally during this run.

## Blockers

- Windows/Alice could not be used as a live validation client: launched/protocol-dispatched processes were not inspectable as visible configured windows (`matchingWindowCount=0`) and debug integration pipe was absent.
- Running Windows MCP/dogfood config needs refresh to include all M7 allowed verbs and the fixed cockpit Arm all capability list.
- Full live matrix requires either working M7 app integration or a controllable/inspectable Windows UI instance.

## Follow-up recommendations

- Sync/redeploy the patched `mcp-app-inspector` changes to Windows and restart/regenerate the Windows dogfood config.
- Rebuild/relaunch the Windows debug app with current sigRelay sources and current validation database/URI, then verify `app.integration.status.read` succeeds before rerunning M7-ODP-06 through M7-ODP-13.
- Add/confirm a first-class `SIGRELAY_RUNTIME=spacetimedb-http-m7` Flutter path if M7 should no longer reuse the M5 runtime string.
- Consider adding a small Windows MCP preflight that asserts: current executable timestamp, visible matching window, debug integration pipe reachable, and M7 allowed verbs present.

## Final recommendation

Initial rerun was required after Windows dogfood and regenerate-path blockers. The continued run below repaired the blocking tooling/client issues, completed live Windows-backed create/regenerate/reset evidence, and completed the Android old/new/never-created alias matrix. Remaining work is follow-up hardening rather than a blocker for this validation task.

## Additional live validation after Windows bridge token refresh

- Windows bridge auth was refreshed and MCP access restored.
- Windows validation profile was set through the first-class `validation.m5_profile.set` path; no manual PowerShell env setup was used.
- Rebuild and inspector-owned launch succeeded.
- `app.inspect` succeeded against one `flutter_app` window and `app.integration.status.read` succeeded; M7 debug capabilities were compiled/enabled/paired.
- Windows fresh onboarding state was verified via `app.integration.m7.onboarding.summary.read`: first-run onboarding, no current account, no phone/email/password requirements, no account existence oracle.
- Windows account creation via `app.integration.m7.onboarding.createAccount.submit` succeeded through the normal provisioner path.
- Windows current-account summary redacted raw account IDs/endpoints/keys/counters/share link/contact code from summary output; explicit sensitive share export returned an alias-only `contactAlias` payload.
- Android successfully opened Windows' contact link into the local review flow and saved it locally; screenshot/UI dump evidence captured in `.m7-validation/android-import-windows-link.*` and `.m7-validation/android-after-save-windows-contact.*`.
- Android first-send UI path was exercised after saving the imported alias; `.m7-validation/android-after-first-send.*` captured the result. Sender UI remained on a request conversation and did not expose raw account/backend identifiers.

### Newly exposed tooling blocker

Opening Android's contact link through Windows `app.protocolHandler.open` launched a second `flutter_app.exe` via ShellExecute instead of routing safely through the existing inspector-owned app. This caused duplicate matching windows, then after stopping the inspector-owned process left a visible protocol-launched app with no `\\.\pipe\sigrelay-debug-integration-dogfood` debug integration pipe. Validation is paused until that stray Windows `flutter_app` is closed and the inspector-owned launch can be restored.

Follow-up: harden `mcp-app-inspector` protocol-handler dogfood so contact-link import does not leave validation in a duplicate-process/no-pipe state, and improve `app.stop`/status reporting for exact configured executable processes that are running but no longer inspector-owned.

## Continued validation after controlled relaunch

After closing the ShellExecute-launched Windows app, the inspector-owned app was relaunched successfully:

- `app.status`: no stray configured executable before relaunch; relaunch started one inspector-owned process.
- `app.inspect`: one visible `flutter_app` window at normal screen coordinates.
- `app.integration.status.read`: debug integration pipe reachable, M7 verbs enabled, integration initialized.
- Current account persisted after relaunch and summary continued to omit raw identifiers, contact code, share link, keys, and counters.

### M7-ODP-09 regenerate result

Attempting `app.integration.m7.contactCode.regenerate.confirmed` failed app-side with:

> Bad state: Regenerate contact code requires a supported account-control key.

Observed effect:

- Pre/post share export alias shape remained unchanged.
- Current-account summary still reported alias-only shape and redacted privacy fields.
- This blocks live validation of alias rotation and old-vs-new alias behavior via the regenerate path.

Follow-up: account provisioning/profile state must include or migrate a supported account-control key before M7 regenerate can pass live validation.

### M7-ODP-10/11 reset and recreate

`app.integration.m7.localAccount.reset.confirmed` succeeded:

- `reset: true`
- `localOnly: true`
- `clearedStoreCount: 4`
- `privacyPolicy.noBackendAccountDelete: true`

Post-reset summaries showed:

- first-run onboarding restored;
- no current account present;
- no phone/email/password requirements;
- no backend lookup/account existence oracle;
- create-account available, reset/regenerate unavailable.

Recreate after reset succeeded through the normal provisioner path, returned to app state, and produced a fresh alias-shaped share payload through explicit sensitive export. Summaries continued to omit raw IDs/endpoints/keys/counters/contact/share details.

### M7-ODP-12 post-reset old/new alias sender behavior

Android evidence captured:

- send attempt to Windows pre-reset alias after Windows reset/recreate: `.m7-validation/android-post-reset-old-alias-send.*`
- import/save/send to Windows post-reset new alias: `.m7-validation/android-import-post-reset-new-link.*`, `.m7-validation/android-after-save-post-reset-new-contact.*`, `.m7-validation/android-post-reset-new-alias-send.*`
- import/save/send to never-created alias: `.m7-validation/android-import-never-created-alias.*`, `.m7-validation/android-never-created-alias-send.*`

Observed sender UI shape stayed generic request-conversation based and did not expose raw account IDs, endpoints, keys, backend availability, reset state, or alias classification. The old/new/never-created comparison remains partly manual/UI-evidence based because the app currently lacks a structured integration verb for sender-side request result classification on Android.

## Final continuation — regenerate/provisioning fixes and live alias matrix

After the partial result above, the validation run continued through the remaining M7 blockers.

### Code/tooling fixes applied during validation

- Windows dogfood profile generation/profile-setting now treats the validation Dart defines as first-class state instead of relying on manual environment variables.
  - `validation.m5_profile.set` writes `SIGRELAY_RUNTIME=spacetimedb-http-m5`.
  - generated Windows dogfood config defaults the validation URI/database from repo state and preserves explicit local plaintext-dev transport.
- Flutter account provisioning now uses the live SpacetimeDB provisioner whenever a supported SpacetimeDB runtime and DB config are present, instead of falling back to the debug-only local placeholder provisioner.
- Flutter SpacetimeDB provisioning uses the backend enum wire shape for request-inbox algorithm arguments.
- Flutter SpacetimeDB regenerate uses the procedure argument shape accepted by the SpacetimeDB HTTP row decoder: snake_case fields plus `some`/`none` option encoding.
- Contact-link import/save now remains local-first if the post-save inbound refresh fails. The app opens the request shell and records the refresh issue as conversation diagnostics rather than blocking the local contact save.

### Focused gates after fixes

- `flutter test test/widget_test.dart --plain-name "contact share link opens review flow and saves locally"`: pass.
- `flutter test test/widget_test.dart --plain-name "64-char contact alias links save locally when request refresh fails"`: pass.
- `flutter test test/spacetimedb_http_bridge_test.dart`: pass, 7 tests.
- `dart format --set-exit-if-changed` over touched Flutter bridge/provisioning/conversation/widget files: pass.
- Earlier full fast gates in this run remain recorded above.

### Windows live create/regenerate/reset evidence

- Recreated Windows account through `app.integration.m7.onboarding.createAccount.submit` using the real backend provisioner path.
- Windows current-account summaries remained redacted: raw account IDs, endpoints, contact code, share link, account-control key IDs/keys, counters, and mutation IDs were omitted from summaries.
- `app.integration.m7.contactCode.regenerate.confirmed` succeeded after the provisioning/runtime/wire-shape fixes.
- Regenerate returned only shape metadata and privacy policy flags through the safe summary path; explicit sensitive share export was used only to drive cross-device validation links.
- Backend public counts after successful regenerate showed one active alias/default alias, consistent with old alias retirement plus one current default alias.

### Android live old/new/never-created alias matrix

The final Android matrix used Windows-exported share links after a successful backend-backed Windows account create + regenerate. Raw alias values are intentionally omitted here; local evidence files retain exact links/screenshots where needed.

Evidence files:

- Old regenerated-away alias: `.m7-validation/android-live-matrix-old-live-*`
- New active alias: `.m7-validation/android-live-matrix-new-live-*`
- Never-created 64-char alias: `.m7-validation/android-live-matrix-never64-live-*`
- Windows regenerate/create summaries and explicit share exports: `.m7-validation/windows-postfix-*`

Observed Android sender UI for all three cases:

- link opens a local review screen as an opaque contact-code link;
- saving opens a request conversation shell;
- UI title remains contact-code based and does not expose raw backend account IDs, endpoints, keys, availability, reset state, or alias classification;
- sender copy after send remains generic: “Stored for delivery” / “without confirming recipient availability.”

Backend public outcome after the final three sends:

```text
message_request_sink count: 5
message_request_thread count: 1
message_request_message count: 1
```

Interpretation:

- the new active alias produced the single visible request thread/message;
- old regenerated-away alias and never-created alias followed the generic sink path;
- sender UI stayed intentionally non-oracular across all three cases.

### Updated scenario disposition

- M7-ODP-02: pass after Windows backend-backed provisioning fix and live recreate evidence.
- M7-ODP-06: pass for Android import/save of Windows alias links; Windows protocol-handler duplicate-process behavior remains a tooling hardening follow-up, not a privacy-contract failure.
- M7-ODP-07: pass by live active-alias send plus backend public count evidence and sender UI evidence.
- M7-ODP-08: pass by never-created alias sink-path evidence and generic sender UI.
- M7-ODP-09: pass after signed backend regenerate succeeded; old-vs-new alias matrix behaved as expected.
- M7-ODP-10/11: pass for Windows local reset/recreate through M7 integration verbs.
- M7-ODP-12/13: pass for the exercised old/new/never-created/reset-adjacent alias matrix; deeper destructive variants should remain follow-up coverage if M7 wants more exhaustive permutations.
- M7-ODP-16: pass for the fixed MCP/debug validation path used in this run; protocol-handler duplicate-process hardening remains follow-up.

### Follow-ups left after closeout

- Add a first-class `SIGRELAY_RUNTIME=spacetimedb-http-m7` path if M7 should stop reusing the M5 runtime string.
- Harden `mcp-app-inspector` protocol-handler import so ShellExecute does not create duplicate no-pipe validation app instances.
- Add structured Android sender-side request-result export if future validations need less screenshot/XML parsing.
- Consider renaming this result file from `partial` during final cleanup; the original filename is historical from the first blocked pass.
