# M1-002 — Define Milestone 1 encrypted slice contract and acceptance criteria

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m1-002-define-encrypted-slice-contract
- **Depends on:** M1-001
- **Unblocks:** M1-003, M1-004, M1-005, M1-006, M1-007, M1-008
- **Created:** 2026-04-16
- **Updated:** 2026-04-16

## Why This Task Exists
- Milestone 1 is defined as an encrypted 1-to-1 messaging slice, but the project must not quietly smuggle in full Signal-protocol semantics or overclaim security guarantees.
- Before implementation tasks begin, the project owner and the development manager should explicitly define what Milestone 1 must prove, what encryption boundary is honest to claim, and what stays deferred to Milestone 2.

## Scope
- Define what "encrypted" means for Milestone 1 in a way that is architecturally honest.
- Define the minimal accepted send/receive/persist flow for two single-device test accounts.
- Define what the backend may store and what must remain client-side.
- Define milestone-1 acceptance criteria and non-goals.

## Out of Scope
- Implementing Signal prekeys, session establishment, ratcheting, or advanced trust UX.
- Writing milestone-1 product code.
- Pretending Milestone 1 is a full Signal implementation.

## Current Plan
1. Restate the current milestone target and architectural boundaries.
2. Decide the honest milestone-1 encryption/security contract.
3. Turn that contract into explicit acceptance criteria for downstream implementation tasks.

## Last Confirmed Checkpoint
- Milestone 1 has been restated as a minimal vertical slice for encrypted 1-to-1 text messaging between two test accounts on single devices.
- The project owner selected Option A: a deliberately limited, architecture-validating encrypted messaging slice rather than an early serious session/protocol model.

## Mechanically Known Successful Actions
- Created this task file.
- Added this task to the board as the first post-redev collaborative milestone-1 task.
- Recorded the project owner's decision to use the limited milestone-1 encrypted slice.

## Confirmed Completed Work
- The milestone-1 boundary/acceptance discussion now has a dedicated tracked task.
- Milestone 1 is now explicitly defined as an architecture-validating encrypted messaging slice, not a full Signal-style protocol milestone.
- The immediate downstream contract task `M1-003` can now start.

## Milestone 1 Contract
- Milestone 1 validates a **limited encrypted 1-to-1 text messaging slice** between two test accounts on single devices.
- Client-side encryption/decryption boundaries must exist.
- The backend may coordinate routing, delivery metadata, conversation metadata, and ciphertext envelopes.
- The backend must not become the trusted owner of plaintext message content, private keys, session secrets, or authoritative security-critical session logic.
- Readable chat history remains device-local.
- Milestone 1 is allowed to use a deliberately limited test-oriented encrypted messaging approach if it preserves the architecture boundaries honestly.
- Milestone 1 must **not** be described as a full Signal implementation or as validating mature prekey/session/ratchet semantics.

## Acceptance Criteria
- Two test accounts on single devices can exchange encrypted text messages through the intended architecture layers.
- Flutter acts as the client shell rather than the owner of product logic.
- Shared core owns the milestone-1 messaging logic and device-local readable-history behavior.
- SpacetimeDB acts as the coordination backend and stores/routs ciphertext-visible state rather than plaintext message content.
- The adapter remains a thin integration seam rather than the product brain.
- Documentation and task state do not overclaim milestone-1 protocol maturity.

## Explicit Non-Goals / Deferred To Milestone 2
- Full Signal protocol implementation.
- Prekeys, proper session establishment, ratcheting, and advanced trust/verification UX.
- Multi-device support.
- Phone/email linking or discovery.
- Backup/export UX, account recovery, groups, attachments, search, and push notifications.

## Uncertain / Pending Work
- The exact limited encryption approach to use inside Milestone 1 while keeping the architecture claims honest.
- Whether any downstream task status should be relaxed further after `M1-003` defines the message-flow contract.

## Exact Next Step
- Execute `M1-003` to define the minimal message-flow contract across shared core, backend, and adapter.

## Blockers / Questions
- No blocker for closing this task.

## Relevant Files
- `README.md`
- `docs/architecture.md`
- `docs/setup.md`
- `project/tasks/archive/m1-001-milestone-1-redev-pass.md`
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`

## Review Notes
- This task is intentionally collaborative and should not be silently delegated to a coding agent.

## Completion Criteria
- Milestone 1 has explicit acceptance criteria.
- Milestone 1 has explicit non-goals and deferred security/protocol work.
- Downstream implementation tasks can be made honest and handoff-ready.

## Handoff / Recovery Notes
- If uncertainty remains high, tighten the contract before creating or unblocking implementation work.
