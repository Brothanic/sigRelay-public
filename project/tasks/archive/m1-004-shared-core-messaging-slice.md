# M1-004 — Implement shared-core milestone-1 messaging slice and local readable-history path

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m1-004-shared-core-messaging-slice
- **Depends on:** M1-002, M1-003
- **Unblocks:** backend coordination task, adapter task, Flutter UI slice, milestone-1 validation task
- **Created:** 2026-04-16
- **Updated:** 2026-04-17

## Why This Task Exists
- The architecture says the shared core owns messaging logic, client-side coordination, crypto/session boundaries, and local readable-history behavior.
- Milestone 1 needs the first real shared-core implementation slice before the backend, adapter, and Flutter layer can align to it without inventing their own product semantics.

## Scope
- Implement the first shared-core domain models needed for the Milestone 1 slice.
- Establish the shared-core-facing contracts for local readable history and message/conversation state.
- Implement the smallest client-side coordination path that can support direct-conversation creation, outbound message drafting, inbound message handling, and local status reconciliation.
- Keep the implementation clearly inside `packages/shared_core/`.

## Out of Scope
- Flutter UI implementation.
- Backend transport/plumbing.
- Full Signal/session protocol implementation.
- Production-grade encryption design claims.
- Multi-device behavior, groups, attachments, or backup/export UX.

## Current Plan
1. Use `M1-002` and `M1-003` as the contract baseline.
2. Turn the milestone-1 flow objects into concrete shared-core domain models and interfaces.
3. Add the smallest useful shared-core coordination path and tests/docs needed to make the slice real.

## Last Confirmed Checkpoint
- `packages/shared_core/` is now a real Dart package with a minimal package manifest and analysis config.
- The first milestone-1 messaging/domain slice now exists in shared core as concrete models, narrow interfaces, and a coordinator.
- Local verification succeeded for the shared-core slice with `dart analyze` and `dart test`.

## Mechanically Known Successful Actions
- Created this task file.
- Added `M1-004` to `project/board.md` as the first real implementation-ready downstream task.
- Verified the current shared-core surface is still minimal: `packages/shared_core/lib/shared_core.dart`, package docs, and a skeleton test file.

## Confirmed Completed Work
- Converted `packages/shared_core/` from a skeleton into a real Dart package surface with `pubspec.yaml`, exports, and analysis config.
- Implemented milestone-1 shared-core domain models:
  - `ConversationRef`
  - `OutboundMessageDraft`
  - `CiphertextEnvelope`
  - `LocalReadableMessage`
  - delivery/direction enums and small supporting types
- Implemented narrow shared-core interfaces for:
  - transport-facing conversation creation and ciphertext submission
  - client-side crypto/decryption boundary
  - local readable-history persistence
- Implemented a minimal `MessagingCoordinator` that covers:
  - direct conversation creation/persistence
  - outbound draft creation and client-side send coordination
  - inbound envelope handling and local readable-history recording
  - restart-time local history loading
  - local outbound status reconciliation
- Replaced the placeholder test file with focused shared-core tests covering create/send/fail/receive/restart/reconcile behavior.
- Updated package-level docs so they describe the real shared-core slice instead of the old bootstrap-only state.

## Implementation Intent
This task should establish the first real shared-core slice around the milestone-1 contract objects:
- `ConversationRef`
- `OutboundMessageDraft`
- `CiphertextEnvelope` as a core-facing type boundary, not backend plumbing ownership
- `LocalReadableMessage`

It should also define or implement the minimum core-owned contracts for:
- conversation state exposure
- outbound message drafting/sending coordination
- inbound ciphertext handling/decryption handoff boundary
- local readable-history persistence interface
- local message status reconciliation for the limited milestone-1 flow

## Suggested Deliverables
- Shared-core domain models for the milestone-1 slice.
- Shared-core abstractions/interfaces for local readable-history persistence.
- Shared-core coordination service(s) or equivalent internal structure for direct conversation creation and send/receive flow.
- Tests covering the non-sensitive coordination/model behavior that can be verified locally.
- Small docs updates inside `packages/shared_core/` if needed to explain the new slice.

## Uncertain / Pending Work
- The exact limited encryption implementation detail still remains deliberately narrow and should stay behind a client-side boundary instead of growing into protocol work here.
- Concrete backend DTO naming, adapter translation details, and Flutter presentation wiring remain downstream work.

## Exact Next Step
- Execute `M1-005` against this shared-core surface so the backend coordination slice aligns to the established core models and boundaries.

## Blockers / Questions
- No blocker for closing this task.

## Relevant Files
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`
- `project/tasks/archive/m1-003-define-message-flow-contract.md`
- `packages/shared_core/README.md`
- `packages/shared_core/docs/boundaries.md`
- `packages/shared_core/lib/shared_core.dart`
- `packages/shared_core/test/shared_core_test.dart`

## Review Notes
- The point of this task is to prove shared-core ownership, not just to create classes because classes feel productive.
- Keep the slice honest and small. If something smells like backend coordination ownership or full protocol work, it probably belongs elsewhere.
- Validation remains intentionally limited to model/coordinator behavior and package-level analysis/tests. No protocol/security claims were expanded.

## Completion Criteria
- The shared core contains the first real milestone-1 messaging/domain slice.
- The task leaves behind enough structure that backend, adapter, and Flutter work can build on it without inventing core semantics.
- Validation claims stay limited to what was actually implemented and checked.

## Handoff / Recovery Notes
- This task is the first true agent-ready implementation task derived from the redev outputs.
- Handoff emphasis: keep shared core as the product brain, and do not let backend DTO shapes, Flutter presentation concerns, or protocol creep define the core slice.
- Future downstream tasks should continue to be created one by one from completed redev/implementation state, not pre-expanded speculatively.
- Verification note: local commands succeeded using the Dart SDK binary directly with a writable temporary `HOME` and `PUB_CACHE` because the sandbox blocks writes to the normal host-level Dart/Flutter cache locations.
