# M2-001 — Define Milestone 2 proper Signal-protocol foundation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m2-001-define-milestone-2-signal-protocol-foundation
- **Depends on:** M1-001, M1-002, M1-003, M1-008, M1-009
- **Unblocks:** M2-002, milestone-2 implementation task set
- **Created:** 2026-04-19
- **Updated:** 2026-04-21

## Why This Task Exists
- Milestone 1 deliberately proved the architecture with a limited encrypted slice, not a proper Signal implementation.
- The project is named sigRelay, so real Signal-protocol work is not optional ornamentation.
- This task exists to define Milestone 2 as the first serious protocol milestone while keeping scope narrow enough to finish honestly.

## Scope
- Define the first real Signal-protocol milestone after the M1 architecture slice.
- Decide what minimum protocol/security behaviors M2 must prove to count as a proper first Signal milestone.
- Keep test accounts acceptable for the milestone while replacing the M1 fake/demo encryption path with a real protocol path.
- Define the first downstream M2 task that should turn this milestone definition into an implementation-ready protocol contract.

## Out of Scope
- Full production-complete Signal clone parity.
- Group messaging.
- Attachments, search, push notifications, polished onboarding, and broad consumer-product UX.
- Pretending M2 solves every multi-device, backup, trust-verification, or account-recovery question.

## Current Plan
1. Use the validated M1 slice as the delivery and application baseline.
2. Define the minimum honest Signal-style protocol layer that replaces the M1 placeholder crypto.
3. Create the first downstream M2 task from that tightened milestone definition.

## Last Confirmed Checkpoint
- M1 is complete and live-validated across Windows and Android.
- The current app already proves that the architecture, backend coordination, UI shell, and bounded retained-envelope rehydration path can work in practice.
- The major remaining dishonesty is the protocol layer: Milestone 1 still uses demo-base64 placeholder encryption rather than proper Signal-style crypto/session behavior.
- The project owner explicitly asked to continue sigRelay work and run the M2 redev workflow.

## Mechanically Known Successful Actions
- Preserved the milestone-planning docs/task updates in git so the working tree could be cleaned before continuing.
- Switched onto branch `task/m2-001-define-milestone-2-signal-protocol-foundation`.
- Re-read the current board, M1 milestone-definition outputs, and the existing M2 draft before tightening scope.

## Confirmed Completed Work
- M2 is now defined as a **single-device, 1-to-1, real Signal-protocol foundation milestone**, not a vague "make crypto more real" bucket.
- The project now has an explicit recommendation for the first honest M2 scope: use a standard Signal-style client protocol path with per-device identity material, signed prekey and prekey bootstrap, real session establishment, and ratcheted message encryption/decryption for direct messaging between two test accounts.
- The M2 downstream flow is no longer blocked on an unspecified scope discussion. The next task is to write the exact protocol contract against this milestone boundary.

## Milestone 2 Contract
Milestone 2 validates a **real Signal-style 1-to-1 protocol foundation** while still allowing the use of test accounts and single-device realism.

It must prove:
- the live message path no longer relies on fake/demo encryption
- session establishment and message encryption/decryption use a real Signal-style client protocol path rather than ad hoc wrappers
- the backend stores only ciphertext-visible coordination state plus public/prekey-style material required for bootstrap and delivery
- crypto/session ownership stays in shared core or client code rather than leaking into backend or Flutter UI
- the slice is honest about what remains unfinished beyond the first proper protocol milestone

## Recommended Exact M2 Scope
To keep M2 serious but finishable, the milestone should be tightened to this scope:

1. **Single-device per account for the milestone implementation path**
   - Each test account is represented by one active device in the implemented flow.
   - The protocol model must still be device-scoped so the architecture does not hardcode "account equals forever-one-device" semantics.

2. **Real Signal-style bootstrap material on the client side**
   - per-device identity key material
   - signed prekey
   - one-time prekeys or the nearest minimal equivalent required by the chosen library/protocol path
   - client-owned session bootstrap inputs and persistence

3. **Real session establishment for first contact**
   - initial direct-message bootstrap should use a real session-initiation path rather than demo wrapping
   - the backend may publish/fetch public bootstrap material but must not own private session decisions

4. **Real message encryption and decryption on top of established session state**
   - outbound messages must be encrypted through the real session path
   - inbound messages must decrypt through the same session path
   - ratcheted message progression belongs in M2 if provided by the chosen standard library path rather than reimplemented from scratch

5. **Device-local persistence of private protocol state**
   - identity/session state needed to continue the real protocol path must remain device-local
   - backend retention remains limited to ciphertext envelopes and permitted public coordination material

## Explicit M2 Non-Goals
Milestone 2 should deliberately defer all of the following unless a later task reopens them explicitly:
- full multi-device fanout and synchronization semantics
- sealed sender
- safety-number or identity verification UX
- polished key-rotation UX and advanced recovery flows
- groups, attachments, search, push, discovery, and social graph features
- broad durability/history redesign beyond what is needed to support the new protocol truthfully

## Backend Scope For M2
The backend may hold only what the protocol/bootstrap flow honestly requires, for example:
- published public identity material
- signed prekeys and one-time prekeys, or the chosen minimal equivalent
- ciphertext envelopes and delivery metadata
- account/device metadata needed to fetch bootstrap material

The backend must remain out of scope for:
- plaintext messages
- private identity/session material
- authoritative ratchet/session decisions
- treating readable history as normal server-recoverable application state

## Validation Story For M2
M2 should end with an honest validation pass that proves:
- two test accounts can establish a real session path
- both sides can exchange properly encrypted messages through the existing architecture layers
- the backend sees only permitted coordination and ciphertext-visible state
- documentation does not overclaim production-grade Signal completeness beyond what was truly built

## Acceptance Criteria
- The M1 demo-base64 encryption placeholder is removed from the live 1-to-1 messaging path.
- The client/shared core owns real Signal-style bootstrap and message crypto behavior for the chosen M2 scope.
- The backend stores only ciphertext envelopes plus public/prekey-style coordination material needed for the protocol flow.
- Two test accounts can establish the new protocol path and exchange messages end to end through the existing architecture layers.
- Repo documentation clearly distinguishes "first proper Signal-protocol milestone" from "full Signal parity".

## Proposed Downstream Task Shape
1. **M2-002 protocol contract task**
   - choose and document the exact first library/protocol path
   - define device identity material, prekeys, session bootstrap, envelope metadata, and persistence boundaries

2. **M2 shared-core crypto/session implementation**
   - implement key/session ownership in shared core
   - replace the placeholder message crypto path

3. **M2 backend coordination material task**
   - add public key and prekey storage plus fetch flow
   - keep backend scope narrow and honest

4. **M2 adapter and bridge protocol plumbing task**
   - carry protocol bootstrap and encrypted message flow through the existing adapter/runtime seams

5. **M2 validation task**
   - live-validate the first proper protocol slice with test accounts
   - verify backend-visible state remains within allowed bounds

## Key Decisions In This Task
- M2 is the first **proper Signal-protocol** milestone, not merely a sturdier M1.
- The recommended first honest scope is **single-device, 1-to-1, test-account-friendly, real session bootstrap plus real session message crypto**.
- Test accounts are still acceptable for M2 as long as the protocol layer itself becomes real.
- Signal-related crypto/session logic must remain primarily in shared core or client code, not in backend logic.
- The next task should tighten the protocol contract, not jump straight into implementation without written boundaries.

## Uncertain / Pending Work
- The exact library and platform-bridging approach that should back the M2 protocol path.
- The minimum envelope metadata required once the concrete protocol contract is written.
- How much session-state persistence detail belongs in the contract task versus the implementation task.

## Exact Next Step
- Execute `M2-002` to define the exact M2 protocol contract and choose the concrete first library/protocol path.

## Blockers / Questions
- No blocker for closing this milestone-definition task.
- The main remaining risk is implementation-path selection, not milestone ambiguity.

## Relevant Files
- `README.md`
- `docs/architecture.md`
- `docs/deferred-decisions.md`
- `project/board.md`
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`
- `project/tasks/archive/m1-003-define-message-flow-contract.md`
- `project/tasks/archive/m1-008-validate-milestone-1-slice.md`
- `project/tasks/m2-001-define-milestone-2-signal-protocol-foundation.md`

## Review Notes
- This milestone should feel like the project finally earning the "sig" in sigRelay.
- If implementation later reveals that the protocol slice is still too broad, split downstream tasks further instead of diluting the milestone back into hand-wavy crypto theater.

## Completion Criteria
- Milestone 2 has a concrete protocol-focused contract, acceptance criteria, and non-goals.
- The first downstream M2 task is clear enough to create without hidden guessing.
- The milestone is serious enough to matter and still narrow enough to finish.

## Handoff / Recovery Notes
- Use M1 as the validated delivery and application baseline. Do not redesign unrelated layers just because the protocol milestone is more serious.
- Prefer standard, well-tested Signal-protocol building blocks over homebrew cryptographic cleverness.
- Create and execute one real M2 task at a time rather than expanding a speculative task forest.
