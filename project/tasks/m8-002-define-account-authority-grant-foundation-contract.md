# M8-002 — Define account-authority grant foundation contract

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-002-define-account-authority-grant-foundation-contract
- **Depends on:** M8-001
- **Unblocks:** M8-003/M8-004
- **Multi-Agent:** required
- **Created:** 2026-06-02
- **Updated:** 2026-06-02

## Why This Task Exists
M8-001 selected the first M8 implementation direction: reshape current single-device account-control authority into an explicit account-authority grant foundation before adding any new power.

The redev note is not enough to drive code. This task writes the normative contract for the first M8 authority shape so implementation agents cannot accidentally add recovery, pairing, controller authority, public device inventory, or new privacy oracles.

## Scope
- Define the first-slice account-authority grant model for the existing device only.
- Model the existing install as one typed `user_device` grant.
- Define grant fields, verifier shape, app-owned capabilities, per-grant replay state, exact duplicate idempotency, owner diagnostics, privacy-preserving failure behavior, and public/private data boundaries.
- Define how current M7 account-control behavior maps into the first grant without changing product behavior.
- Reserve future grant types only as design space, not implemented API surface.
- Define validation gates for implementation.

## Out of Scope
- Password login, reusable sessions, logout, or account recovery.
- Recovery grant, recovery status, restore account copy, or total-device-loss handling.
- Second user device, pairing ceremony, retained-message fanout, or multi-device sync.
- Production controller grants or controller send/contact/account mutation authority.
- Backend account deletion, backend reset, lost-device markers, or shared administration.
- Public/sender-visible device inventory, grant inventory, grant status, recovery status, controller status, or revocation state.
- Protected local storage implementation; M8-003 owns its contract.
- Any code/schema/API implementation.

## Current Plan
1. Read M8-001, the M8 redev note, M7 account-control contract, M7 identity/backend contracts, request/privacy docs, and local agent tooling integration security.
2. Draft `docs/m8-account-authority-grant-foundation-contract.md`.
3. Define first-slice grant state:
   - `grantId`
   - `grantType: user_device`
   - app-owned capability constants
   - verifier algorithm and public verifier
   - per-grant replay/counter/idempotency state
   - created/updated/revoked metadata
   - owner-local inventory semantics
4. Define privacy boundaries:
   - backend-private grant/verifier/replay storage
   - authenticated-owner-only diagnostics after valid current grant authorization
   - generic failures before ownership is proven
   - no sender/public/debug/safe-inspector exposure of inventory/status.
5. Define migration/compatibility from M7 account-control state to one `user_device` grant.
6. Define required implementation gates and downstream handoff.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** This contract shapes account authority, replay, privacy, and future recovery/controller boundaries.
- **Suggested agents:**
  - Contract drafting agent: produce a narrow first-slice contract from the required context.
  - Adversarial reviewer: check for account/device/recovery oracles, authority creep, counter/replay footguns, and debug/controller confusion.
- **Reconciliation:** the development manager reconciles agent output with owner-approved M8-001 decisions and writes the final contract.

## Progress Log

### 2026-06-02 — Started

- The project owner asked whether it was time to define the grant foundation contract.
- The development manager started M8-002 on branch `task/m8-002-define-account-authority-grant-foundation-contract`.
- Scope remains docs-only: draft the normative account-authority grant foundation contract and do not implement code/schema/API changes.

### 2026-06-02 — Contract completed

- Drafted `docs/m8-account-authority-grant-foundation-contract.md`.
- Reconciled the earlier read-only drafting/adversarial sidecar output with the project owner's review questions.
- Locked the first-slice stance:
  - exactly one existing-device `user_device` grant;
  - `grant_id` and `key_id` are distinct concepts;
  - first capability is `account.alias.default.regenerate`;
  - device labels are local-only;
  - revocation/tombstones are optional backend-private future state, not a first-slice API surface;
  - hard security requirements are strict signed-envelope binding, non-reused grant/key ids, fail-closed lookup, and privacy-preserving failures;
  - no login, recovery, second-device, production controller, revocation API, grant inventory, or public status surface.
- M8-003 is now ready as the immediate protected local authority storage/wipe companion contract.

### 2026-06-02 — Fresh signed result-read retry amendment

- The project owner identified a sharper replay/retry distinction for response-lost
  control mutations: exact duplicate mutation retry prevents a second mutation,
  but a freshly signed result-read retry can prove the retrier still holds the
  current grant key before returning a sensitive stored response.
- Amended the contract to record the preferred M8 hardening shape:
  - preserve exact per-grant counter/idempotency for mutation ordering;
  - add a fresh signed `account_authority_result_read`-style retry envelope for
    response recovery when practical;
  - bind original counter, original client mutation id, original request digest,
    account/grant/key/environment/capability, operation kind, and `signed_at_ms`;
  - treat `signed_at_ms` as sanity/audit context, not as a counter replacement;
  - do not let the result-read path become general mutation history.

## Last Confirmed Checkpoint
- M8-002 contract is complete, including the fresh signed result-read retry
  hardening note. The first implementation slice may reshape current M7
  account-control authority into one existing-device `user_device` grant only
  after M8-003 defines protected local authority storage and wipe semantics.

## Exact Next Step
Proceed to M8-003. Do not implement code until both M8-002 and M8-003 contracts are complete.

## Blockers / Questions
- No blockers.
- No open the project owner decisions remain for M8-002.

## Relevant Files
- `docs/m8-account-access-trust-authority-redev.md`
- `project/tasks/m8-001-account-access-trust-authority-redev-process.md`
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-backend-provisioning-alias-resolver-contract.md`
- `docs/message-request-state-api-contract.md`
- `docs/request-phase-encryption-design.md`
- `docs/identifier-privacy-model.md`
- `docs/debug-inspector-security.md`

## External Lookup Policy
- `official-docs-only` for framework/library APIs.
- `none` for product/privacy decisions unless the project owner explicitly asks for external research.

## Completion Criteria
- `docs/m8-account-authority-grant-foundation-contract.md` exists and is explicit enough for implementation handoff.
- Contract states that the first slice introduces no new usable principal beyond the existing device.
- Contract forbids dormant recovery, controller, pairing, fanout, grant-status, recovery-status, and public inventory endpoints.
- Contract defines public/private boundaries and privacy-preserving authority failures.
- Contract defines per-grant replay/counter/idempotency rules.
- Contract defines migration/compatibility from M7 account-control state.
- Required implementation gates are written.
- Board row is updated.
- `git diff --check` passes.

## Handoff / Recovery Notes
- If interrupted, preserve the current branch, changed files, last reviewed section, and unresolved contract questions here.
