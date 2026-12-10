# <TASK-ID> — <Title>

## Metadata
- **Status:** ready
- **Autonomy Class:** 1
- **Owner:** development manager
- **Branch:** task/<task-id>
- **Depends on:** none
- **Unblocks:** none
- **Multi-Agent:** not required | optional | required
- **Created:** YYYY-MM-DD
- **Updated:** YYYY-MM-DD

## Why This Task Exists
- <why this task matters>

## Scope
- <in scope item>

## Out of Scope
- <out of scope item>

## Current Plan
1. <step one>
2. <step two>
3. <step three>

## Multi-Agent Plan
- **Disposition:** not required | optional | required
- **Why:** <why one agent is enough, or why separate agents/reviews are useful>
- **Suggested agents:**
  - **Role:** <clear role label, e.g. backend implementer, app reviewer, adversarial privacy reviewer>
    **Task type:** design | implementation | review | adversarial review | validation | research
    **Authority:** read-only | may edit <paths> | may run <commands> | no commits
    **Scope:** <specific question or work slice this agent owns>
    **Files:** <paths to inspect/edit/avoid>
    **Return format:** <findings, patch summary, test results, risks, or recommended task split>
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion. Concrete review blockers should normally become focused follow-up worker briefs for the owning implementation role; the development manager should not silently take over agent-owned implementation except for tiny bookkeeping/docs fixes. Architecture, privacy-claim, milestone-scope, or product-behavior changes pause for redev.
- **Role clarity rule:** each agent must be able to tell from this task which role it performs before doing work. Do not use one vague multi-agent brief for distinct roles.

## Last Confirmed Checkpoint
- <last known-good checkpoint>

## Mechanically Known Successful Actions
- <command succeeded / file created / test passed>

## Confirmed Completed Work
- <confirmed completed item>

## Uncertain / Pending Work
- <uncertain or still-pending item>

## Exact Next Step
- <next concrete action>

## Blockers / Questions
- <blocker or question>

## Relevant Files
- `<path/to/file>`

## Required Starting Context
- `<path/to/file or doc to read first>`

## External Lookup Policy
- `none` | `official-docs-only` | `allowed`
- Default should be explicit, not implied.
- If lookup is allowed, record durable findings back into local references when useful.

## Review Notes
- <review note>

## Completion Criteria
- <criterion one>
- <criterion two>

## Handoff / Recovery Notes
- <what future worker needs to know>
