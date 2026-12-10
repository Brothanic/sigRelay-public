# M1-001 — Run milestone-1 redev pass and create implementation-ready tasks

## Metadata
- **Status:** done
- **Autonomy Class:** 1
- **Owner:** project owner and the development manager
- **Branch:** task/m1-001-milestone-1-redev-pass
- **Depends on:** M0.5-001, M0.5-002, M0.5-003, M0.5-004, M0.5-005, M0.5-006
- **Unblocks:** milestone-1 implementation task set
- **Created:** 2026-04-16
- **Updated:** 2026-04-16

## Why This Task Exists
- Milestone 0.5 proved that the workflow can run safely, but it did not define the next implementation task set.
- Before handing Milestone 1 work to coding agents, the project needs a deliberate redev pass that turns current architecture, constraints, and unknowns into implementation-ready tasks.
- This task is planning/orchestration work for the project owner and the development manager, not normal autonomous implementation work.

## Scope
- Clarify what Milestone 1 is actually trying to prove or deliver.
- Review the current repo docs and architecture constraints relevant to Milestone 1.
- Identify missing context, unresolved questions, and items that must remain `requires-owner`.
- Define the next concrete milestone-1 tasks with enough context for agent handoff.
- Update workflow/project docs if the redev pass exposes missing planning structure.

## Out of Scope
- Implementing milestone-1 product code.
- Security-sensitive Signal/session/crypto implementation.
- Pretending the milestone is ready if key context is still missing.

## Current Plan
1. Restate the intended Milestone 1 objective from current repo docs and prior decisions.
2. Review the architecture and setup docs to identify what is already decided versus still ambiguous.
3. Produce the first implementation-ready Milestone 1 task set with explicit boundaries, dependencies, and handoff context.

## Last Confirmed Checkpoint
- Milestone 0.5 workflow-readiness work is complete and the direct local coding agent path is now the practical default for agent execution.
- Initial milestone-1 redev reads are complete for `README.md`, `docs/architecture.md`, and `docs/setup.md`.
- `M1-002` is complete and Milestone 1 is now explicitly defined as a limited architecture-validating encrypted slice.
- `M1-003` is in progress to define the minimal message-flow contract.
- Premature downstream placeholders `M1-004` through `M1-008` were removed so the redev pass can finish before real agent-ready implementation tasks are created.

## Mechanically Known Successful Actions
- Added this task to `project/board.md`.
- Created `project/tasks/archive/m1-001-milestone-1-redev-pass.md`.
- Added coding agent usage guidance during workflow setup, later moved to workspace manager docs because it is manager-side launch behavior rather than repo agent instruction.
- Read `README.md`, `docs/architecture.md`, and `docs/setup.md` for milestone framing.
- Created `M1-002` and `M1-003` as the real redev outputs so far.
- Removed premature downstream placeholder tasks from the board and repo working tree.

## Confirmed Completed Work
- The milestone-1 redev pass is now a tracked task instead of an implicit chat intention.
- Current repo docs were rechecked for milestone framing before creating implementation tasks.
- The current stated milestone-1 target is: a minimal vertical slice for encrypted 1-to-1 text messaging between two test accounts on single devices.
- `M1-002` completed the milestone-1 encrypted-slice contract and acceptance criteria.
- `M1-003` completed the minimal message-flow contract covering objects, state ownership, adapter seam, and end-to-end flow.
- The downstream milestone-1 task set has now been recreated one task at a time from the completed redev outputs.
- `M1-004` through `M1-007` now exist as real implementation-ready tasks, and `M1-008` exists as the blocked validation task.

## Uncertain / Pending Work
- The exact limited encryption approach to use within the milestone-1 slice.
- Whether the current downstream order should stay shared-core-first or whether overnight workflow pressure reveals a better execution order.

## Exact Next Step
- Completed. Future milestone-planning work should continue through `M2-001` and later milestone-definition tasks rather than reopening this umbrella unless the historical record needs correction.

## Blockers / Questions
- No active blocker. This umbrella task is complete now that Milestone 1 was defined, implemented, and validated through the recreated downstream task set.

## Relevant Files
- `README.md`
- `docs/architecture.md`
- `docs/setup.md`
- `docs/agent-workflow.md`
- workspace manager coding agent usage guidance for `sigRelay`
- `project/board.md`
- `project/tasks/archive/m1-001-milestone-1-redev-pass.md`

## Review Notes
- This task should make future implementation easier, not produce a bloated planning ceremony.
- The goal is handoff-ready clarity, not maximal documentation.

## Completion Criteria
- Milestone 1 objective is restated clearly enough to guide task creation.
- The milestone-1 contract and message-flow contract are stable enough to derive downstream implementation work honestly.
- The first real milestone-1 implementation tasks exist in the board/task system with enough context for agent handoff.
- Security-sensitive or owner-required areas are called out explicitly.

## Handoff / Recovery Notes
- Treat this as collaborative planning work. If uncertainty stays high, tighten the milestone definition before creating implementation tasks.
- If future state drifts, prefer deleting bad downstream placeholders over pretending they were handoff-ready.
