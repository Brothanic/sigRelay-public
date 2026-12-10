# M7-001 — Define M7 onboarding, identity, alias, and reset contract

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m7-001-define-m7-onboarding-identity-alias-reset-contract
- **Depends on:** none
- **Unblocks:** M7 implementation tasks
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-22

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Document the M7 account/onboarding identity contract.
- Define alias/contact-code semantics, reset semantics, provisioning invariants, and user-facing terminology.
- Update or create docs so downstream implementation agents have a single contract to follow.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Document the M7 account/onboarding identity contract. ✅
2. Define alias/contact-code semantics, reset semantics, provisioning invariants, and user-facing terminology. ✅
3. Update or create docs so downstream implementation agents have a single contract to follow. ✅

## Multi-Agent Plan
- **Disposition:** required
- **Why:** Architecture/privacy/security contract; reconcile product and privacy constraints before implementation.
- **Suggested agents:**
  - Implementation/design agent: inspect the relevant files, propose or apply the narrow slice, and report changed files plus gates.
  - Review agent when disposition is optional/required: adversarially check privacy/security contract fit, especially oracle/status/timing leakage and authority boundaries.
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion.

## Last Confirmed Checkpoint
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.
- 2026-05-22: M7-001 contract draft completed in `docs/m7-onboarding-identity-alias-reset-contract.md`; lightweight validation scaffold included for M7-011/M7-012.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- Added `docs/m7-onboarding-identity-alias-reset-contract.md` as the M7 source of truth for onboarding/current-account, contact alias/contact code, reset, regeneration, account-control, provisioning atomicity, sink/privacy, terminology, and validation-scenario scaffolding.
- Updated `docs/identifier-privacy-model.md`, `docs/contact-share-links.md`, `docs/architecture.md`, and `README.md` to point to the new contract.

## Uncertain / Pending Work
- M7-002 still owns detailed HTTPS/WSS transport-security enforcement.
- M7-003/M7-004 should refine backend provisioning/alias resolver and account-control signing/counter details against this contract.
- M7-011/M7-012 should turn the non-normative validation scaffold into executable/manual validation evidence.

## Exact Next Step
- Start M7-002 or M7-003 from the board, using `docs/m7-onboarding-identity-alias-reset-contract.md` as upstream context.

## Blockers / Questions
- None known at task creation.

## Relevant Files
- `docs/identifier-privacy-model.md, docs/contact-share-links.md, docs/deferred-decisions.md, docs/architecture.md`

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
- Task-specific contract or implementation is complete. ✅
- Privacy/security semantics match M7 redev decisions. ✅
- Relevant tests/docs are updated. ✅
- Smallest meaningful gates pass and are recorded here. ✅
- Board row is updated with completion status and next step. ✅

## Gates
- 2026-05-22: `git diff --check` — passed after main-session reconciliation.
- 2026-05-22: Copy-term grep reviewed; forbidden user-facing terms appear only in non-goal/implementer-warning context.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.
