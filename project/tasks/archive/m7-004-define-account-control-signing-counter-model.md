# M7-004 — Define account-control signing and counter model

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m7-004-define-account-control-signing-counter-model
- **Depends on:** M7-001, M7-003
- **Unblocks:** M7-005/M7-009
- **Multi-Agent:** required
- **Created:** 2026-05-21
- **Updated:** 2026-05-23

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Define account-control signing key lifecycle.
- Define canonical signed mutation payload and per-account counter/nonce replay protection.
- Keep account-control authority separate from message E2E and request-inbox keys.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Define account-control signing key lifecycle.
2. Define canonical signed mutation payload and per-account counter/nonce replay protection.
3. Keep account-control authority separate from message E2E and request-inbox keys.

## Multi-Agent Plan
- **Disposition:** completed
- **Why:** Account mutation authority and replay protection; needed security-focused review.
- **Agents used:**
  - Independent design agent drafted the recommended account-control model.
  - Independent adversarial review agent pressure-tested replay, canonicalization, authority creep, and privacy risks before the main draft.
  - Sequential draft-review agent reviewed the actual reconciled contract artifact and found implementation-footgun clarifications.
- **Reconciliation:** the development manager reconciled child results, applied draft-review patches, and verified gates.

## Last Confirmed Checkpoint
- 2026-05-23: Added `docs/m7-account-control-signing-counter-contract.md`.
- The contract defines a dedicated Ed25519 account-control key, strict domain-separated canonical signed mutation payload, environment/account/key/operation binding, per-account monotonic counter, exact duplicate idempotency for lost-response retry safety, regenerate-default-alias atomicity, reset-local-account non-behavior, public/private boundaries, and validation handoff.
- Sequential draft review returned “accept with changes”; patched digest algorithm/bytes, signature encoding/length, regenerate active-set coherence precondition, owner-error boundary wording, and validation wording.
- `git diff --check` passed on 2026-05-23.
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- Added `docs/m7-account-control-signing-counter-contract.md`.
- Linked the M7-004 contract from M7-001/M7-003 docs.
- Updated board status for M7-004.

## Uncertain / Pending Work
- M7-005 still owns backend provisioning implementation and account-control state creation.
- M7-009 still owns signed regenerate-contact-code implementation.
- M7-011 still owns validation-suite implementation.
- M7-002 transport security baseline remains ready and is the recommended next task before backend implementation.

## Exact Next Step
- Start M7-002 transport security baseline before implementing M7-005, then use M7-003 + M7-004 together to drive backend provisioning/default alias work.

## Blockers / Questions
- No blockers.
- Decision resolved: exact duplicate idempotency is mandatory for M7 account-control mutations, especially `regenerateDefaultAlias`, so response-loss after successful alias rotation can recover the owner-visible result without applying a second rotation.
- Decision resolved: M7 account-control uses a dedicated `ed25519-account-control-v1` signing key and SHA-256 digest over the exact domain-separated signature input bytes for last-mutation idempotency.

## Relevant Files
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-backend-provisioning-alias-resolver-contract.md`
- `docs/deferred-decisions.md`
- `docs/debug-inspector-security.md`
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
- Regenerate contact code creates a new alias and old aliases stop resolving without notifying senders;
- profile/display labels are local-only unless explicitly included in a shared payload;
- client-server transport should require HTTPS/WSS outside explicit local/dev mode.

M7-004 adds:
- account-control private key is local-only and wiped by reset;
- signed mutation payloads bind protocol/domain/version/environment/account/key/counter/client mutation id/operation;
- replay protection accepts only exact next counter or exact duplicate retry of the last accepted signed mutation;
- mutation effects and replay-state advancement are atomic;
- account-control remains separate from message E2E, request-inbox, transport, controller, recovery, and future multi-device authority.

## Completion Criteria
- Task-specific contract or implementation is complete.
- Privacy/security semantics match M7 redev decisions.
- Relevant tests/docs are updated.
- Smallest meaningful gates pass and are recorded here.
- Board row is updated with completion status and next step.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.
