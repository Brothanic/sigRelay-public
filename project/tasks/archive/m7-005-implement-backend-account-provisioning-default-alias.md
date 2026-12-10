# M7-005 — Implement backend account provisioning and default alias

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m7-005-implement-backend-account-provisioning-default-alias
- **Depends on:** M7-003, M7-004
- **Unblocks:** M7-007/M7-008
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-23

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Implement backend provisioning reducer/API/schema.
- Create default opaque alias and request-inbox/bootstrap material with the account bundle.
- Add tests for success, uniqueness/collision retry, and no half-usable account states where practical.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. ✅ Implement backend provisioning reducer/API/schema.
2. ✅ Create default opaque alias and request-inbox/bootstrap material with the account bundle.
3. ✅ Add tests for success, uniqueness/collision retry, and privacy-preserving alias resolution.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Backend identity/provisioning work with privacy implications; implementation plus review required.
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
- Ran required multi-agent preflight/review. Design preflight recommended private `accountControlState`, `activeContactAlias`, and `accountDefaultAlias` with single-transaction provisioning; adversarial review required a distinct alias-only resolver rather than reusing raw account ID / locator resolution.
- Implemented backend `provisionAccount` reducer that atomically creates the generated account, current endpoint/protocol lineage, one-time prekeys, request-inbox seal target, private account-control verifier state, active contact alias, and default alias pointer.
- Implemented `resolveContactAliasRequestSealTarget` as the M7 alias-only request-inbox resolver. It looks up `activeContactAlias.aliasToken`; raw account IDs and locators are not normal M7 contact targets and fall through to the existing sink-shaped response.
- Added backend M7 contract/runtime tests for provisioning schema, private alias/account-control tables, alias-only resolver source path, no alias tombstone vocabulary, coherent account bundle creation, default alias resolution, raw-account-id sink behavior, alias collision retry, and bad protocol/account-control rejection.
- Added TypeScript adapter provisioning DTOs/translators and `SpacetimeDbAdapter.provisionAccount`, including enum translation for request-inbox algorithm and tests proving private-key material is not part of the adapter shape.

## Uncertain / Pending Work
- None for this slice. Follow-up M7-006/M7-007 will wire alias contact payload/import/send and local current-account state.

## Exact Next Step
- Commit completed M7-005 implementation, then proceed to M7-006/M7-007 as the next dependency slice.

## Blockers / Questions
- None.

## Relevant Files
- `backend/spacetimedb/module/src/index.ts`
- `backend/spacetimedb/module/test/m5_message_request_contract_test.mjs`
- `backend/spacetimedb/module/test/m7_provisioning_runtime_test.mjs`
- `packages/spacetimedb_adapter/src/index.ts`
- `packages/spacetimedb_adapter/test/index.test.ts`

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
- Branch: `task/m7-005-implement-backend-account-provisioning-default-alias`.
- Last passing gates on 2026-05-23:
  - `npm --prefix backend/spacetimedb/module test`
  - `npm --prefix backend/spacetimedb/module run typecheck`
  - `npm --prefix packages/spacetimedb_adapter test`
  - `npm --prefix packages/spacetimedb_adapter run typecheck`
  - `git diff --check`
- Commit should include backend provisioning/default alias implementation plus adapter provisioning API shape. No shared-core/Flutter wiring was included in this slice.
