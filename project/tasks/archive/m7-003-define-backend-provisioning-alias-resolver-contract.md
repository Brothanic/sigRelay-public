# M7-003 — Define backend provisioning and alias resolver contract

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m7-003-define-backend-provisioning-alias-resolver-contract
- **Depends on:** M7-001
- **Unblocks:** M7-004/M7-005/M7-006
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-22

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Define backend account provisioning contract.
- Define opaque alias resolver shape: alias token -> request target, real or sink.
- Ensure sender-visible behavior never exposes active/nonexistent/inactive alias status.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Define backend account provisioning contract.
2. Define opaque alias resolver shape: alias token -> request target, real or sink.
3. Ensure sender-visible behavior never exposes active/nonexistent/inactive alias status.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Identity/routing/privacy contract; should get architecture/security review.
- **Suggested agents:**
  - Implementation/design agent: inspect the relevant files, propose or apply the narrow slice, and report changed files plus gates.
  - Review agent when disposition is optional/required: adversarially check privacy/security contract fit, especially oracle/status/timing leakage and authority boundaries.
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion.

## Last Confirmed Checkpoint
- 2026-05-22: Drafted and linked `docs/m7-backend-provisioning-alias-resolver-contract.md`.
- The contract covers provisioning request/response semantics, active alias serving set, token generation/collision handling, generic sink miss path, requestSubmissionTarget opacity, public/private table boundaries, reset backend non-behavior, regenerate backend atomicity expectations, abuse/rate limiting, raw-account migration, and validation TODOs for M7-005/M7-006/M7-011.
- `git diff --check` passed on 2026-05-22 after main-session reconciliation.
- Main-session reconciliation tightened regenerate wording so old aliases are removed from the production active serving set rather than represented as a persisted retired/tombstoned state; also strengthened sinkness/target-token/log/metric/audit non-leakage language.
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- Added `docs/m7-backend-provisioning-alias-resolver-contract.md`.
- Linked the new contract from `docs/m7-onboarding-identity-alias-reset-contract.md` and `backend/spacetimedb/module/README.md`.
- Updated board status for M7-003 and made M7-004 the next ready contract task.

## Uncertain / Pending Work
- M7-004 still owns exact account-control signing payload/counter format.
- M7-005 still owns backend implementation and privacy tests.
- M7-006 still owns client alias payload/import/send resolution implementation.
- M7-011 still owns validation-suite implementation.

## Exact Next Step
- Start M7-004 account-control signing and counter model, then use M7-003 + M7-004 together to drive M7-005 backend implementation.

## Blockers / Questions
- No blockers.
- `clientProvisioningId` direction resolved for this contract: treat it as best-effort duplicate-submission protection for short retry windows, not strict recovery/idempotent account lookup authority. M7-005 may implement stronger same-request retry behavior only if it cannot become reusable login/recovery authority.

## Relevant Files
- `docs/m7-backend-provisioning-alias-resolver-contract.md`
- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/identifier-privacy-model.md`
- `docs/message-request-state-api-contract.md`
- `docs/request-phase-encryption-design.md`
- `backend/spacetimedb`
- `packages/shared_core`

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
