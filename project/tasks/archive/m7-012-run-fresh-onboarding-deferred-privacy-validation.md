# M7-012 — Run fresh onboarding and deferred privacy validation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m7-012-run-fresh-onboarding-deferred-privacy-validation
- **Depends on:** M7-002, M7-008, M7-009, M7-009A, M7-010, M7-011
- **Unblocks:** M7 closeout
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-27

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Run fresh Android + Windows onboarding validation.
- Run deferred privacy/destructive matrix.
- Record evidence/results and close or create follow-up tasks for gaps.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Run fresh Android + Windows onboarding validation.
2. Run deferred privacy/destructive matrix.
3. Record evidence/results and close or create follow-up tasks for gaps.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Live Android/Windows privacy validation is cross-device and evidence-heavy; use orchestration/review.
- **Suggested agents:**
  - Implementation/design agent: inspect the relevant files, propose or apply the narrow slice, and report changed files plus gates.
  - Review agent when disposition is optional/required: adversarially check privacy/security contract fit, especially oracle/status/timing leakage and authority boundaries.
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion.

## Last Confirmed Checkpoint
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.
- M7-009A is now completed in commit `71bf87a`, including persisted regenerate pending retry state, reset/account-replacement hardening, backend publish/runtime fixes, and live published `regenerate_default_alias` HTTP smoke.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- 2026-05-27 live validation preflight ran on branch `task/m7-012-run-fresh-onboarding-deferred-privacy-validation`.
- Fresh local SpacetimeDB validation database published: `<m7-fresh-db>` on local dev port `3001`.
- Fast gates passed: backend typecheck/tests/build, shared core tests, Flutter analyze/tests, spacetimedb adapter tests, and `git diff --check` rerun.
- Android fresh install/onboarding smoke passed on `<device-serial>`: onboarding privacy copy, account creation entry to app, and profile/share alias-only UI were captured in `.m7-validation/` evidence.
- Windows MCP `app.build` succeeded and protocol-handler dispatch reported success, but the running Windows app was not visible/inspectable.
- Local `mcp-app-inspector` tooling gap fixed in working tree: cockpit Arm all now includes all M7 capabilities, and generated Windows dogfood config allows M7 integration verbs.
- Partial validation result written: `docs/validation/results/2026-05-27-m7-onboarding-deferred-privacy-partial.md`.

## Uncertain / Pending Work
- No task-blocking validation work remains after the final continuation.
- Follow-ups remain for hardening and ergonomics: first-class `spacetimedb-http-m7` runtime naming, protocol-handler duplicate-process handling, and structured Android sender-result export.

## Exact Next Step
- Review and commit the sigRelay + mcp-app-inspector fixes/results from this validation run, then open follow-up tasks for hardening items if desired.

## Blockers / Questions
- None blocking M7-012 closeout.

## Relevant Files
- `docs/validation, project/tasks/m6-009-run-usable-messenger-validation.md`

## Required Starting Context
- `project/board.md`
- `docs/deferred-decisions.md`
- `docs/identifier-privacy-model.md`
- `docs/contact-share-links.md`

## External Lookup Policy
- `official-docs-only` for framework/library APIs.
- `none` for product/privacy decisions unless the project owner explicitly asks for research.

## Review Notes
M7 redev agreed the milestone shape:
- generated single-device accounts only; no phone/email/username/password/recovery/multi-device login;
- one provisioning operation creates account, current device/endpoint, request-inbox material, default alias, and local current-account state shape;
- shared contact codes/links/QRs use opaque generated contact aliases, not raw account IDs;
- alias import is local-only; alias resolution happens at send time and returns a target rather than a status/verdict;
- inactive/unknown aliases fall through to the same generic sink behavior as nonexistent/unavailable/private-denial targets;
- Reset local account is local-only and leaves account-local state equivalent to a fresh install;
- Regenerate contact code creates a new default alias and old aliases stop resolving without notifying senders;
- profile/display labels are local-only unless explicitly included in a shared payload;
- client-server transport should require HTTPS/WSS outside explicit local/dev mode.

## Completion Criteria
- Task-specific contract or implementation is complete.
- Privacy/security semantics match M7 redev decisions.
- Relevant tests/docs are updated.
- Smallest meaningful gates pass and are recorded here.
- Board row is updated with completion status and next step.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.

## 2026-05-27 Update — Windows dogfood config automation gap
- The project owner called out that asking for manual Windows PowerShell env vars is unacceptable; agreed. Validation profile selection must be encoded in the MCP/dogfood tooling.
- `mcp-app-inspector` local working tree now fixes this path:
  - `scripts/windows-dogfood-config.ts` infers `.m7-validation/current-db.txt`, defaults Windows validation URI to `http://relay-tailnet.example.invalid:3001`, and emits `SIGRELAY_ALLOW_PLAINTEXT_DEV_TRANSPORT=true` for local HTTP validation.
  - `src/m5LaunchProfile.ts` now preserves plaintext dev allow when the first-class profile setter writes an HTTP URI.
  - `scripts/smoke-windows-dogfood-config.ts` covers this so we do not regress into manual-env instructions.
- Remote Windows bridge was also tested with existing `validation.m5_profile.set`; profile update + rebuild succeeded, but the currently running remote server still lacks the new plaintext/default generation patch, and launched process remains invisible/no debug pipe. Next step after Syncthing/restart: regenerate dogfood config from patched mcp-app-inspector, use profile setter/build/launch, then inspect.

## 2026-05-27 Update — validation resumed, paused on protocol-handler duplicate process
- Fresh Windows bridge token restored MCP access.
- First-class profile setter + rebuild + inspector-owned launch succeeded; `app.inspect` and debug integration pipe worked.
- Windows fresh onboarding/create-account/current-account/share-export M7 debug verbs passed and preserved redacted summary privacy boundaries.
- Android imported Windows' alias-only share link into local review, saved locally, and exercised first-send UI path.
- New blocker: Windows `app.protocolHandler.open` for Android's contact link launched a second `flutter_app.exe`. After stopping the inspector-owned instance, one visible ShellExecute-launched process remained, but it had no debug pipe. Need close that stray app and then relaunch inspector-owned before continuing regenerate/reset/old-alias matrix.
- Tooling follow-up: protocol-handler dogfood should avoid duplicate/no-pipe states; `app.stop`/status should make non-owned exact executable leftovers clearer and provide a safe configured-target cleanup path if appropriate.

## 2026-05-27 Update — reset/recreate completed, regenerate blocked
- After the project owner closed the stray ShellExecute-launched Windows app, inspector-owned relaunch restored one visible window and a working debug integration pipe.
- Regenerate live validation is blocked by app-side state: `Bad state: Regenerate contact code requires a supported account-control key.` Alias did not rotate.
- Reset local account passed: local-only reset, no backend account delete policy, first-run onboarding restored, current account absent.
- Recreate after reset passed via normal provisioner path and produced a fresh alias-shaped share payload with redacted current-account summary privacy boundaries.
- Android exercised post-reset old alias, post-reset new alias, and never-created alias sender flows; UI shape remained generic request-conversation based with no raw IDs/endpoints/keys/reset/availability/alias-classification exposed.
- Remaining validation limitations/follow-ups:
  - Fix/provision supported account-control key so regenerate can pass live validation.
  - Add structured sender-side request-result integration evidence if we want non-screenshot comparison for old/new/never alias paths.
  - Harden protocol-handler dogfood against duplicate process/no-pipe states.

## 2026-05-27 Update — narrowed regenerate root cause after multi-agent/context pass
- Multi-agent read-only review plus main-session code inspection narrowed the regenerate blocker:
  - Flutter has a real `SpacetimeAccountProvisioner` that creates `ed25519-account-control-v1` state when `SIGRELAY_RUNTIME` is one of the SpacetimeDB runtimes and URI/database config is present.
  - `DevLocalAccountProvisioner` creates `dev-local-placeholder-v1`, which exactly triggers `Bad state: Regenerate contact code requires a supported account-control key.`
  - Live retry after reset/recreate still failed, proving the recreate path still used placeholder account-control state.
- Likely tooling cause: older Windows dogfood Dart defines can lack `SIGRELAY_RUNTIME`; `validation.m5_profile.set` updated URI/database/plaintext but did not force `SIGRELAY_RUNTIME`, so Flutter defaulted runtime to `demo` and selected the dev-local provisioner.
- `mcp-app-inspector` local patch now makes `validation.m5_profile.set` write `SIGRELAY_RUNTIME=spacetimedb-http-m5` and smoke coverage asserts both generator and profile setter preserve runtime/database/plaintext defines. Gates: `npm run typecheck`, `npm run smoke:windows-dogfood-config`, `git diff --check` passed.
- Next live step after Syncthing/restarting the Windows bridge with the patched inspector: run `validation.m5_profile.set`, rebuild, reset/recreate, verify new account can regenerate.

## 2026-05-27 Final continuation — completed with fixes
- Windows dogfood/profile tooling was fixed so validation runtime/database/plaintext settings are generated and profile-set through first-class tooling, not manual PowerShell envs.
- Flutter live backend provisioning was fixed so supported SpacetimeDB runtime/config creates real account-control state; regenerate no longer falls back to `dev-local-placeholder-v1`.
- SpacetimeDB HTTP bridge wire-shape fixes landed for provisioning enum arguments and regenerate account-control envelope arguments.
- Contact-link local save/open was fixed so inbound refresh failures do not block local-first contact import.
- Windows backend-backed create account succeeded; current-account summaries stayed redacted.
- Windows signed regenerate succeeded; safe summary exposed only shape/privacy metadata, with raw link export kept behind the explicit sensitive verb.
- Android final live matrix completed against post-regenerate Windows links:
  - old regenerated-away alias: generic sender UI + sink path;
  - new active alias: generic sender UI + one visible backend request thread/message;
  - never-created 64-char alias: generic sender UI + sink path.
- Backend public counts after the final matrix: `message_request_sink=5`, `message_request_thread=1`, `message_request_message=1`.
- Focused gates after final fixes passed:
  - `flutter test test/widget_test.dart --plain-name "contact share link opens review flow and saves locally"`
  - `flutter test test/widget_test.dart --plain-name "64-char contact alias links save locally when request refresh fails"`
  - `flutter test test/spacetimedb_http_bridge_test.dart`
  - `dart format --set-exit-if-changed` over touched Flutter files
- Result file updated: `docs/validation/results/2026-05-27-m7-onboarding-deferred-privacy-partial.md` now records the final continuation; filename remains historically “partial” from the first blocked pass.
- Remaining follow-ups are non-blocking hardening: `spacetimedb-http-m7` runtime naming, protocol-handler duplicate-process/no-pipe prevention, and structured Android sender-result export.
