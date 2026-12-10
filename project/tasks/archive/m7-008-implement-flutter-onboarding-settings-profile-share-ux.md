# M7-008 — Implement Flutter onboarding, settings, and profile/share UX

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager and implementation worker
- **Branch:** task/m7-008-implement-flutter-onboarding-settings-profile-share-ux
- **Depends on:** M7-005, M7-006, M7-007
- **Unblocks:** M7-012
- **Multi-Agent:** optional
- **Created:** 2026-05-21
- **Updated:** 2026-05-23

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Add first-run onboarding UX and copy.
- Add account/settings surface for Reset local account and Regenerate contact code.
- Keep profile/share focused on current contact code/link/QR and optional explicitly shared label.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Add first-run onboarding UX and copy.
2. Add account/settings surface for Reset local account and Regenerate contact code.
3. Keep profile/share focused on current contact code/link/QR and optional explicitly shared label.

## Multi-Agent Plan
- **Disposition:** optional
- **Why:** UI/product implementation; targeted review useful for copy/privacy and reset affordances.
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
- Slice 1 implemented on 2026-05-23: Flutter bootstrap/current-account gate, first-run onboarding scaffold, persisted local-account home path, and alias-based profile/share startup coverage.
- Slice 1 adversarial review returned `accept with fixes`; fixes applied for current-account atomic-write temp cleanup and onboarding no-recovery-yet copy. Targeted second review returned `accept`.
- Slice 1 gates run by main session:
  - `(cd apps/flutter_app && flutter test --reporter compact)` before review fixes: pass
  - `(cd apps/flutter_app && flutter test test/widget_test.dart --reporter compact)` after review fixes: pass
  - `(cd apps/flutter_app && flutter analyze)`: pass
  - `git diff --check`: pass
- Slice 2 implemented on 2026-05-23: first-run onboarding now depends on an injected `AccountProvisioner` seam, dev-local provisioning was moved out of UI into an explicit scaffold, unavailable production provisioning remains fail-closed, and tests cover provisioning/local-save failure staying in onboarding without adopting half-local state.
- Slice 2 real provisioning blocker documented in code/review: current Flutter protocol identity APIs require `accountId`/`endpointId` before backend `provisionAccount`, Dart lacks a `provisionAccount` bridge, and Flutter lacks account-control Ed25519 keygen/signing support. No fake production crypto/backend contract was added.
- Slice 2 provisioning-boundary adversarial review returned `accept`; optional unavailable-provisioner coverage was added.
- Slice 2 gates run by main session:
  - `(cd apps/flutter_app && flutter test test/widget_test.dart --reporter compact)`: pass
  - `(cd apps/flutter_app && flutter analyze)`: pass
  - `git diff --check`: pass
- Slice 3 implemented on 2026-05-23: conversation-list app bar now opens Account settings, settings shows safe this-device account summary/contact code without raw internal IDs, Reset local account uses explicit local-only confirmation copy and is wired through `LocalAccountResetCoordinator`, successful reset discards the current controller/session and returns to first-run onboarding, and Regenerate contact code is staged/unavailable rather than faking a local alias.
- Slice 3 gates run by implementation subagent:
  - `(cd apps/flutter_app && flutter test test/widget_test.dart --reporter compact)`: pass
  - `(cd apps/flutter_app && flutter analyze)`: pass
  - `git diff --check`: pass
- Slice 4 implemented on 2026-05-23: profile/share normal UX no longer exposes the raw versioned share payload, copy now frames the current contact code/link/QR as the same opaque contact alias, the shared label as recipient-starting/local renameable context, and explicitly avoids identity proof, availability, account lookup, discovery, or backend public-profile semantics. Contact share docs note the payload is transport encoding rather than normal UI copy.
- Slice 4 gates run by implementation subagent:
  - `(cd apps/flutter_app && flutter test test/widget_test.dart --reporter compact)`: pass
  - `(cd apps/flutter_app && flutter analyze)`: pass
  - `git diff --check`: pass

## Deferred / Follow-up Work
- Real Flutter provisioning is deferred beyond M7-008 on the explicit API/bridge/keygen blockers above. M7-008 provides the UX seam and fail-closed unavailable path rather than faking production provisioning.
- Real Regenerate contact code is deferred to M7-009 / signed backend account-control mutation support; the M7-008 UI is intentionally staged/unavailable until that seam exists.

## Exact Next Step
- Proceed to M7-009 for real Regenerate contact code once account-control mutation support is ready, or M7-011 for the broader onboarding/deferred privacy validation suite.

## Blockers / Questions
- None for M7-008 closeout.

## Relevant Files
- `apps/flutter_app, packages/shared_core`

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
