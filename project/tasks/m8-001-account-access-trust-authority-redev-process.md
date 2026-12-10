# M8-001 — Define account access and trust-authority redev process

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-001-account-access-trust-authority-redev-process
- **Depends on:** M7.5-001
- **Unblocks:** M8 redev/design tasks
- **Multi-Agent:** required
- **Created:** 2026-06-01
- **Updated:** 2026-06-02

## Why This Task Exists
M7 created generated single-device accounts, default contact aliases, local current-account state, Reset local account, and account-control signing for narrow single-device mutations.

That deliberately did not solve reusable login, account recovery, multi-device account access, device revocation, production controller authority, or protected local account/private storage. Those deferred tracks are now entangled enough that M8 needs a deliberate redev process before implementation starts.

M8 should not become one enormous branch where sigRelay accidentally invents account takeover, server-readable history, hidden controller authority, or brittle recovery semantics. This task defines the process for deciding the M8 direction and slicing it safely.

## Scope
- Define the M8 redev process and decision gates.
- Inventory current M7 contracts and deferred decisions that constrain account authority.
- Compare plausible M8 directions before choosing implementation scope.
- Require privacy/security review before downstream tasks are written.
- Produce a narrow downstream task sequence for the selected M8 slice.

## Out of Scope
- Implementing login, recovery, multi-device fanout, controller pairing, protected storage, or debug environment selection.
- Changing backend schema, storage schema, account-control signing, transport, request-inbox, alias resolver, message retention, or local persistence behavior.
- Adding controller powers beyond the existing debug/validation-gated surfaces.
- Adding account deletion, shared administration, server-readable history, server-side plaintext previews, or backup/recovery semantics.
- Deciding that a controller is equivalent to a logged-in user device without explicit review.

## Current Plan
1. Baseline inventory.
   - Read current M7 identity/account-control contracts.
   - Read deferred decisions and classify which items are candidates, prerequisites, or unrelated polish.
   - Capture the current single-device guarantees that downstream M8 work must preserve.

2. Frame M8.
   - Write a short problem statement.
   - Define user/product goals.
   - Define non-goals and red lines.
   - Decide whether M8 is primarily account access, device grants, controller trust, protected storage, or a staged combination.

3. Run option passes.
   - Pairing-first multi-device/device grants.
   - Recovery-key or password-style account access.
   - Trusted controller grant model.
   - Protected local storage and unlock policy as prerequisite or companion slice.
   - Debug/server-environment selector as enabling tooling, if it materially affects validation.

4. Review adversarially before implementation.
   - Privacy/oracle review.
   - Account-takeover/recovery failure review.
   - Controller abuse and confused-deputy review.
   - Storage/key-loss/revocation review.
   - Validation and live-smoke feasibility review.

5. Select the smallest coherent M8 slice.
   - Write the M8 contract task.
   - Create ordered downstream tasks.
   - Update deferred decisions with resolved, retargeted, or explicitly deferred items.
   - Define validation gates before implementation tasks start.

## ReDev Checkpoint — 2026-06-02

Baseline inventory and option comparison are captured in `docs/m8-account-access-trust-authority-redev.md`.

Current reconciled recommendation:

- Start M8 implementation with an **account-authority foundation** slice, not recovery-first and not controller-send-first.
- Model the existing device as an explicit typed `user_device` grant with grant id, verifier, scoped capabilities, per-grant replay counter, visible local authority inventory, and reset/wipe semantics.
- Preserve current M7 behavior in the first implementation slice: still one user device, no reusable login, no recovery, no second-device message fanout, and no production controller powers.
- Treat protected local authority storage as an immediate companion design requirement and likely early implementation slice.
- Keep trusted controller grants distinct from ordinary user-device login; controllers must use typed app-reviewed capabilities, visible grant state, revocation, audit, and likely per-action confirmation for sends/contact/account mutations.

Not yet approved:

- account recovery;
- password-style login;
- production controller send authority;
- second-device message fanout;
- any sharing of one account-control private key across devices/controllers.

Review status:

- Product/UX advisory pass completed.
- Protocol/security advisory pass completed.
- Adversarial privacy/storage/controller subagent pass was initially blocked by a tool-hook failure, then rerun successfully after native subagent file-read validation passed.

## Project owner Decision — 2026-06-02

The project owner approved the recommended first M8 slice direction:

- First implementation direction: **account-authority foundation**.
- Protected local authority storage: immediate companion slice/design requirement.
- Total device loss recovery: deferred; keep unrecoverable for the first downstream implementation sequence.
- Recovery/password-login, second-device message fanout, and production controller send authority remain out of the first slice.

Next action is to rerun the adversarial privacy/storage/controller review now that native subagent file reads have passed again, then reconcile findings and draft downstream tasks for the approved first slice.

## Adversarial Review Rerun — 2026-06-02

Two read-only native subagents reviewed the approved first-slice direction after the coding agent native relay/subagent smoke passed.

Reconciled outcome:

- No blocker was found against the approved account-authority foundation direction.
- Downstream implementation must not start from this redev note alone; M8 needs a normative grant contract and protected-storage contract first.
- Authority inventory must be authenticated owner-local only, not sender-visible, public/client-readable, safe-inspector-readable, or debug-summary-readable.
- The first slice must not add dormant recovery, controller, pairing, fanout, grant-status, recovery-status, or restore endpoints.
- Failed authority checks must stay privacy-preserving until ownership is proven.
- Grant verifier/replay/capability/revocation/audit state must be backend-private or authenticated-owner-only.
- Device labels/names remain local-only in the first slice unless a later reviewed task explicitly syncs them.
- Capabilities must be typed app-owned constants; no wildcard powers, provider-defined capabilities, generic RPC, method forwarding, or debug minting.
- Reset local account remains local-only and must not create backend reset/lost/recovery/account-deletion markers.
- Total device loss remains unrecoverable in the first downstream sequence.
- Revocation disables future authority only; it cannot erase cached readable history, contacts, secrets, or ciphertext already copied to a revoked/lost device.
- Protected local authority storage must classify grant keys, counters, pending signed mutations, request-inbox keys, protocol/session state, readable history, contacts, local audit, temp/corrupt/quarantine files, and migration leftovers.
- Existing debug integration remains validation tooling and must never mint, hold, list, revoke, or exercise production grants.
- Alias resolution/request submission and retained ciphertext must preserve M5/M7 privacy boundaries.

Downstream tasks created:

- M8-002: define account-authority grant foundation contract.
- M8-003: define protected local authority storage contract.
- M8-004: implement existing-device account-authority grant foundation after M8-002/M8-003.

## Key Questions To Answer
- What does "login" mean in sigRelay: password-style access, device pairing, recovery-key restoration, or something else?
- Is adding a second user device a login flow, a pairing flow, or both?
- What proves account authority after M7's single local account-control key is no longer sufficient?
- What can be recovered after device loss: account identity, contact aliases, message history, contacts, request-inbox keys, message E2E state, or only selected control authority?
- What is deliberately unrecoverable?
- How are trusted devices listed, named, granted, limited, and revoked?
- What happens to request-inbox keys, message E2E/session state, retained ciphertext, and alias ownership when a device is revoked?
- How is a controller different from a user device?
- Which controller capabilities require per-action confirmation, especially message send or contact mutation?
- What audit exists locally and/or on the backend without creating privacy-sensitive telemetry?
- What local secrets must be protected by PIN, biometrics, platform secure storage, or an app unlock key before broader authority is safe?
- How do validation builds test these flows without shipping debug/controller backdoors?

## Candidate Directions
These are candidates to compare, not preselected tasks.

### Pairing-first account access
New devices are added by an already-trusted device through an explicit pairing ceremony. This may fit sigRelay's current generated-account model better than password-first login, but it needs careful handling for device loss and recovery.

### Recovery-key or password-style access
The account becomes accessible from a new install without an already-trusted device. This helps with device loss but creates a larger account-takeover surface and may require server-side auth/session semantics.

### Trusted controller grants
local agent tooling or another tool is paired as a controller with scoped capabilities, signed requests, visible grants, revocation, audit, and likely per-action confirmation. A controller must not silently inherit full user-device authority.

### Protected local authority storage
Readable history, contacts, account-control keys, request-inbox keys, and future grant material need an unlock policy. This may be a prerequisite slice before stronger account/controller authority.

### Validation/tooling enablers
Debug/server-environment selection or Windows validation automation may be needed to validate M8 sanely, but these should remain enabling tasks rather than quietly expanding production trust surfaces.

## Red Lines
- No server-readable message history, contact graph, plaintext previews, or recovery of plaintext by the backend.
- No account-existence, alias-state, block-state, request-policy, device-inventory, or recovery-status oracle.
- No hidden controller backdoor or generic debug RPC path.
- No provider/controller-defined capabilities that bypass typed app-reviewed verbs.
- No treating controller pairing as ordinary login.
- No stretching M7's single-device account-control counter model into multi-device/shared administration without redesign.
- No recovery semantics by accident.
- No production build path that can enable validation/debug/controller surfaces accidentally.
- No storage migration that makes later protected storage harder without documenting the tradeoff.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** M8 touches identity, recovery, controller authority, storage protection, and privacy boundaries. It needs competing designs and adversarial review before implementation.
- **Suggested agents:**
  - Product/UX design agent: propose user-facing flows and terminology for account access, device grants, recovery, and controllers.
  - Protocol/security agent: propose authority/key/replay/revocation models and identify account-takeover risks.
  - Privacy/adversarial reviewer: search for metadata/oracle leaks, controller confusion, recovery abuse, and storage/key-loss traps.
  - Implementation-slicing agent: map the chosen contract into small repo tasks and validation gates.
- **Reconciliation:** the development manager reconciles proposals with the project owner, rejects unsafe scope creep, and writes the canonical contract/tasks only after the review pass.

## Acceptance Criteria
- Current M7 identity/account-control guarantees are summarized.
- All relevant P1 deferred decisions are classified as in-scope, prerequisite, enabling, or deferred again.
- M8 problem statement and non-goals are written down.
- At least two plausible account-authority designs are compared.
- Trusted controller pairing is explicitly modeled as distinct from ordinary device login.
- Protected local storage is either included as a prerequisite/companion slice or explicitly deferred with rationale.
- Privacy/security review findings are recorded and resolved or knowingly deferred.
- A smallest coherent M8 slice is selected.
- Downstream M8 tasks are created or drafted with explicit out-of-scope boundaries and validation gates.

## Required Starting Context
- `docs/deferred-decisions.md`
- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/m7-backend-provisioning-alias-resolver-contract.md`
- `docs/debug-inspector-security.md`
- `docs/message-request-state-api-contract.md`
- `docs/request-phase-encryption-design.md`
- `docs/identifier-privacy-model.md`
- `docs/architecture.md`
- `project/board.md`

## External Lookup Policy
- `official-docs-only` for platform secure storage, cryptographic library, Flutter, Dart, Android, Windows, and iOS/macOS API details.
- `none` for product/privacy decisions unless the project owner explicitly asks for external research.

## Exact Next Step
Start M8-002 and draft the normative account-authority grant foundation contract. Do not implement account/login/controller/storage changes until M8-002 and M8-003 are complete.

## Blockers / Questions
- No blockers for M8-001.
- M8 implementation remains blocked on M8-002/M8-003 contracts.

## Relevant Files
- `docs/deferred-decisions.md`
- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/debug-inspector-security.md`

## Completion Criteria
- This process task is reviewed with the project owner. Completed 2026-06-02.
- Board row is updated. Completed 2026-06-02.
- Any accepted refinements are recorded before M8 design agents are launched. Completed 2026-06-02.
- No implementation changes are included in this task. Completed 2026-06-02.

## Gates
- `git diff --check`

## Handoff / Recovery Notes
- If interrupted, keep this task as the canonical M8 process starting point. Do not infer an approved M8 design from the candidate directions above; they are deliberately options, not decisions.
