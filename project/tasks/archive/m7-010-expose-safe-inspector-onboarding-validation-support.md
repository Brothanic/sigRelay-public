# M7-010 — Expose safe debug inspector onboarding validation support

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** historical M7-010 task branch
- **Depends on:** M7-007, M7-008, M7-009
- **Unblocks:** M7-012
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-24

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Expose bounded read summaries/actions needed for onboarding validation.
- Add safe reset/regenerate/onboarding validation controls only where debug-gated and cockpit-parity.
- Do not add generic shell, arbitrary account mutation, or production controller authority.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.


## Accepted Redev Decisions — 2026-05-24
- M7-010 will be cross-repo: sigRelay owns app-native debug/validation semantics; `mcp-app-inspector` exposes only fixed, configured, lease-gated MCP/cockpit wrappers.
- Add M7-specific debug verbs rather than widening M6 or generic integration verbs. Candidate verbs:
  - `m7.onboarding.summary.read`
  - `m7.currentAccount.summary.read`
  - `m7.sharePayload.export`
  - `m7.onboarding.createAccount.submit`
  - `m7.contactCode.regenerate.confirmed`
  - `m7.localAccount.reset.confirmed`
- Safe summary verbs must return shapes/booleans/redacted metadata only by default: account present, onboarding state, contact-code shape, share payload version/count/length, reset/regenerate availability.
- `m7.sharePayload.export` is explicitly in scope for this task as a separate privacy-sensitive capability because M7-012 needs real old/new contact codes or share links to validate regenerate/old-alias behavior properly. Do not hide actual aliases inside default summaries.
- Mutating verbs are in scope only when they call the same app paths as UI/product behavior: normal provisioner, normal reset coordinator, and normal signed regenerate service. No special backend/account-control shortcut.
- Regenerate via inspector may use cockpit/operator lease plus explicit confirmation input for validation builds; no extra in-app confirmation prompt is required for this slice unless implementation review finds a concrete need.
- M7 validation config should avoid legacy M6 mutating verbs by default; keep only minimal ping/status plus M7-specific verbs to avoid mixed M6/M7 semantics.
- Fresh onboarding validation requires a bootstrap-level integration surface, because current debug integration is controller/current-account-oriented and starts too late for a fresh install.
- Red lines: no generic shell/RPC/method forwarding, arbitrary selectors/typing/coordinates, DB query, backend oracle, raw account IDs, endpoint IDs, keys, counters, mutation IDs, alias lifecycle state, or sender-visible private status vocabulary.

## Current Plan
1. Record the accepted M7-010 cross-repo contract before implementation.
2. Add sigRelay app-native M7 debug verbs for redacted summaries, explicit share-payload export, create-account, reset, and regenerate through normal app paths.
3. Add matching `mcp-app-inspector` fixed tools/cockpit controls with separate operator capabilities/leases, including a separate privacy-sensitive share export capability.
4. Exclude legacy M6 mutating verbs from the M7 validation config by default.
5. Do not add generic shell, arbitrary account mutation, generic app RPC, or production controller authority.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Cross-repo validation/control surface; must preserve no-backdoor/debug-only constraints.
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
- 2026-05-24: Started on branch `historical M7-010 task branch` after M7-009 completion. The project owner requested cross-repo multi-agent design with two perspective reviews before implementation.
- 2026-05-24 app-side implementation slice: added fixed M7 debug integration verbs `m7.onboarding.summary.read`, `m7.currentAccount.summary.read`, `m7.sharePayload.export`, `m7.onboarding.createAccount.submit`, `m7.contactCode.regenerate.confirmed`, and `m7.localAccount.reset.confirmed`. Bootstrap now starts the debug integration before a conversation controller exists so fresh onboarding can be inspected/created. Safe summaries omit raw account IDs, endpoint IDs, contact codes/share links, account-control key IDs/material, counters, mutation IDs, signatures, and backend status. Share payload export is a separate privacy-sensitive verb. Mutating verbs use the normal app provisioner, signed regenerate service path, and reset coordinator; create/regenerate/reset require explicit confirmation.
- 2026-05-24 cross-repo inspector slice: added fixed, configured, lease-gated `mcp-app-inspector` wrappers/capabilities for `app.integration.m7.onboarding.summary.read`, `app.integration.m7.currentAccount.summary.read`, `app.integration.m7.sharePayload.export`, `app.integration.m7.onboarding.createAccount.submit`, `app.integration.m7.contactCode.regenerate.confirmed`, and `app.integration.m7.localAccount.reset.confirmed`. The share payload export is a separate privacy-sensitive capability; safe summaries remain redacted. Cockpit capability selection exposes the M7 verbs, while the 5-minute preset excludes the sensitive M7 mutation/export verbs by default. Broker activity previews are covered by smoke checks so raw share payload exports do not leak into status/activity.
- 2026-05-24 main-session reconciliation fixes after implementation: app-side create-account debug verb now also requires `confirmed: true`; current-account summary omits raw `createdAt`; current-account readiness checks dynamic initialization; and unsafe account-control details were removed from safe summaries.
- 2026-05-24 acceptance review disposition: external review agent output was unusable source dump, so main session performed the acceptance pass manually and resolved the concrete confirmation/redaction/preset issues before final gates.


## Uncertain / Pending Work
- Live Windows/debug-build milestone validation is intentionally left for M7-012 after the validation suite exists.
- M7-009A remains separately blocked on the project owner and the development manager redev before retry/live-smoke replay semantics are implemented.

## Exact Next Step
- Proceed to M7-011 to create the onboarding/deferred privacy validation suite, then use M7-012 for fresh live validation.

## Blockers / Questions
- None for M7-010.

## Relevant Files
- The debug inspector security note, the historical Flutter app and the separate inspector project.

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
- Accepted M7-010 contract is recorded.
- Task-specific implementation is complete across sigRelay and `mcp-app-inspector`.
- `m7.sharePayload.export` or equivalent explicit privacy-sensitive export capability exists for milestone validation, separate from safe summaries.
- Privacy/security semantics match M7 redev decisions.
- Relevant tests/docs are updated.
- Smallest meaningful gates pass and are recorded here.
  - 2026-05-24 app-side focused gates: `cd apps/flutter_app && flutter analyze` — passed; `cd apps/flutter_app && flutter test test/debug/debug_integration_test.dart` — passed.
  - 2026-05-24 final sigRelay gates: `cd apps/flutter_app && flutter analyze` — passed; `cd apps/flutter_app && flutter test` — 108/108 passed; `git diff --check` — passed.
  - 2026-05-24 final `mcp-app-inspector` gates: `npm run typecheck` — passed; `npm run smoke:app-integration` — passed; `npm test` — passed; `git diff --check` — passed.
- Board row is updated with completion status and next step.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.
