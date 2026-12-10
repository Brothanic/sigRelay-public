# M7-007 — Implement shared-core local current-account state and Reset local account

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m7-007-implement-shared-core-local-current-account-state-reset-local-account
- **Depends on:** M7-001, M7-005
- **Unblocks:** M7-008/M7-012
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-23

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Persist local current-account/profile/control material after provisioning.
- Implement Reset local account as a local wipe equivalent to fresh install.
- Classify any surviving preferences as explicitly non-account state.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Persist local current-account/profile/control material after provisioning.
2. Implement Reset local account as a local wipe equivalent to fresh install.
3. Classify any surviving preferences as explicitly non-account state.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Local state wipe/private-state boundary; review needed to avoid incomplete reset.
- **Suggested agents:**
  - Implementation/design agent: inspect the relevant files, propose or apply the narrow slice, and report changed files plus gates.
  - Review agent when disposition is optional/required: adversarially check privacy/security contract fit, especially oracle/status/timing leakage and authority boundaries.
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion.

## Last Confirmed Checkpoint
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- 2026-05-23 preflight decision with the project owner: Reset local account is local-only, does not delete or revoke backend account/aliases, and should leave the app locally equivalent to a fresh install. Account-bound local state should be cleared together rather than leaving partial ghosts: current account/control/profile material, local contacts, local conversations/messages, and protocol identity/session state. Any surviving preferences must be explicitly non-account state.
- 2026-05-23 implementation slice completed by coding subagent:
  - Added shared-core local current-account/control models plus current-account store, account-bound wipe store, non-account preference classification, and local reset coordinator seams.
  - Added Flutter file-backed current-account store for account id, endpoint id, default contact alias, optional local profile label, locator continuity, and account-control private/verifier/counter material.
  - Made file-backed local contacts, readable history, and protocol state stores implement account-bound wipe by deleting their durable root directories.
  - Added runtime reset coordinator wiring that clears current account + contacts + readable history + protocol state and explicitly classifies surviving dev environment/theme/debug flags as non-account preferences.
  - Added tests proving current-account persistence and reset clearing current account, contacts, readable history, protocol identity, and request-inbox key state while preserving separately stored non-account preferences.
- 2026-05-23 adversarial reset/privacy review verdict: accept with fixes; no blocker findings. Required fixes were applied before closeout:
  - account-bound recursive clears now guard root directories and refuse broad/unsafe configured roots such as the system temp directory directly;
  - current-account reset deletes the known state file plus `current-account.json.corrupt-*` quarantine files so corrupt account-control material is not left behind after reporting no current account;
  - reset coordinator semantics are documented and tested as fail-fast: a store clear failure aborts reset and surfaces the error rather than claiming fresh-install-equivalent local state.

## Uncertain / Pending Work
- UI onboarding/settings wiring that calls these seams remains for M7-008.
- Backend provisioning bridge adoption of the local current-account store remains for the onboarding implementation slice; this task provides the local persistence/reset seam and file implementation.

## Exact Next Step
- Proceed to M7-008 for Flutter onboarding/settings/profile/share UX, or M7-011 for the onboarding/deferred privacy validation suite.

## Blockers / Questions
- None known at task creation.

## Relevant Files
- `packages/shared_core, apps/flutter_app`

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
- 2026-05-23 subagent validation passed:
  - `dart test test/protocol_contract_test.dart` from `packages/shared_core`
  - `dart test` from `packages/shared_core`
  - `dart analyze` from `packages/shared_core`
  - `flutter test test/widget_test.dart --name "local current-account|Reset local account"` from `apps/flutter_app`
  - `flutter test test/protocol/sigrelay_protocol_messaging_test.dart test/widget_test.dart --name "local current-account|Reset local account|runtime protocol state store uses durable|file protocol state store keeps explicit root-directory support|request inbox key state"` from `apps/flutter_app`
  - `flutter analyze` from `apps/flutter_app`
- 2026-05-23 manager final validation after adversarial fixes passed:
  - `dart analyze` from `packages/shared_core`
  - `dart test` from `packages/shared_core` — 34 tests
  - `flutter analyze` from `apps/flutter_app`
  - `flutter test --reporter compact` from `apps/flutter_app` — 89 tests
  - `git diff --check`
