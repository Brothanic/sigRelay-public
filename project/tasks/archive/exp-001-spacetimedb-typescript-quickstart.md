# EXP-001 — Run SpacetimeDB TypeScript quickstart as tooling validation

**Retired by cleanup C06 (2026-11-09).** The tracked experiment, config and
runtime data are removed. The completion notes below describe the April run;
its scaffold is historical, not an installed reference. See the
[quickstart notes](../../../docs/references/spacetimedb/quickstart-typescript.md)
for source lookup and retained observations.

## Metadata
- **Status:** done
- **Autonomy Class:** 1
- **Owner:** development manager
- **Branch:** task/exp-001-spacetimedb-typescript-quickstart
- **Depends on:** none
- **Unblocks:** better-informed SpacetimeDB backend/adapter tasks
- **Created:** 2026-04-16
- **Updated:** 2026-04-17

## Why This Task Exists
- `sigRelay` will likely need SpacetimeDB backend and adapter work soon.
- Before leaning on agents for that work, the project should validate the local CLI/tooling flow and capture reusable notes from a small official quickstart.
- This task is a tooling/integration experiment, not `sigRelay` product implementation.

## Scope
- Run the official SpacetimeDB **TypeScript** quickstart in an isolated experiment folder.
- Verify the local CLI flow and inspect the generated project/module structure.
- Run the example reducer/query/log commands or their current equivalents if the generated project differs.
- Write down findings in local reference docs for future human/agent use.

## Out of Scope
- Changing `sigRelay` product code to match the quickstart.
- React/UI quickstarts.
- Pretending the quickstart template architecture should be copied directly into `sigRelay`.

## Current Plan
1. Read the local SpacetimeDB reference packet in `docs/references/spacetimedb/`.
2. Run the TypeScript quickstart in an isolated experiment directory outside the main product tree.
3. Record exact commands, observed structure, successful checks, friction points, and likely `sigRelay`-relevant takeaways.

## Last Confirmed Checkpoint
- SpacetimeDB CLI is installed locally at `$HOME/.local/bin/spacetime` and verified working on this machine.
- A small local SpacetimeDB reference packet now exists in `docs/references/spacetimedb/`.
- `EXP-001` has now been selected as the first real grounded agent experiment after workflow/manager separation cleanup.
- An isolated experiment scaffold now exists at `experiments/spacetimedb-typescript-quickstart/`.
- The quickstart scaffold was validated via `spacetime init --template basic-ts`.
- Full local runtime validation was blocked inside the coding agent sandbox, but was then completed successfully in a normal local terminal on the same machine.

## Mechanically Known Successful Actions
- Created this task file.
- Added `EXP-001` to `project/board.md`.
- Created local reference docs:
  - `docs/references/spacetimedb/README.md`
  - `docs/references/spacetimedb/cli.md`
  - `docs/references/spacetimedb/quickstart-typescript.md`

## Confirmed Completed Work
- Created the isolated experiment scaffold under `experiments/spacetimedb-typescript-quickstart/`.
- Recorded exact observed command behavior and template structure in:
  - `docs/references/spacetimedb/cli.md`
  - `docs/references/spacetimedb/quickstart-typescript.md`
- Confirmed several current CLI/template facts:
  - `spacetime --version` works on CLI `2.1.0`, while `spacetime version` is now a version-manager namespace
  - non-interactive `init` requires an explicit `PROJECT_NAME`
  - the generated template now includes `src/module_bindings/` and several assistant-rule files immediately
  - reducer naming is normalized in generated bindings (`sayHello` -> `say_hello`)
- Completed the remaining local validation in a normal terminal:
  - `npm install` succeeded in both the root quickstart folder and `spacetimedb/`
  - local publish to the standalone server succeeded
  - `spacetime call ... add Alice` succeeded
  - `spacetime sql ... "SELECT * FROM person"` returned `"Alice"`
  - `spacetime call ... say_hello` succeeded
  - `spacetime logs ...` showed the expected `Hello, Alice!` and `Hello, World!` lines

## What Actually Happened
1. Initial `spacetime dev --template basic-ts --project-path experiments/spacetimedb-typescript-quickstart exp-001-ts-quickstart -y` did not complete in this environment. It stalled after attempting to write CLI config under `~/.config/spacetime/`.
2. Running the CLI with proxy env overrides plus `--config-path experiments/.spacetime-config/cli.toml` avoided the early macOS proxy panic and kept config writes inside the repo.
3. `spacetime init --template basic-ts --project-path experiments/spacetimedb-typescript-quickstart --non-interactive --local spacetimedb-typescript-quickstart` succeeded and created the experiment scaffold.
4. `npm install` failed immediately in both the root project and `spacetimedb/` subproject with `ERROR: SecItemCopyMatching failed -50`.
5. `spacetime start` reached the standalone binary, accepted a repo-local `--data-dir`, and still failed with `Operation not permitted (os error 1)` inside this sandbox.
6. Because of those two environment limits, the task could not honestly complete the full publish / reducer-call / SQL / logs loop from inside the coding agent run.
7. The missing validation was then completed successfully in a normal local terminal on the same machine:
   - publish succeeded against the local server
   - SQL query returned the inserted row
   - reducer-triggered logs matched the expected output

## Required Starting Context
Before doing the experiment, read:
- `docs/references/spacetimedb/README.md`
- `docs/references/spacetimedb/cli.md`
- `docs/references/spacetimedb/quickstart-typescript.md`

## Execution Constraints
- Use an isolated experiment directory, not the main `sigRelay` package directories.
- Prefer a path under the repo such as `experiments/spacetimedb-typescript-quickstart/` or another clearly isolated scratch area.
- Use the local `spacetime` CLI via PATH including `~/.local/bin` if needed.
- Document observations as facts, not as automatic architecture mandates for `sigRelay`.
- This task is explicitly allowed to use focused official-doc lookup/search to fill gaps or verify drift, because it is a groundwork/reference-building task.
- If needed information is still missing after local references and focused lookup, record exactly what is missing in this task file and block/report it instead of guessing.

## Deliverables
- An isolated quickstart experiment directory.
- Notes describing:
  - exact commands run
  - generated project structure observed locally
  - reducer/table patterns seen
  - CLI capabilities exercised
  - what likely maps to `sigRelay`
  - what should not be copied blindly
- Updates to one or more files under `docs/references/spacetimedb/` with durable findings.
- Task-file state updates describing what actually happened.

## Uncertain / Pending Work
- Whether the current quickstart behaves exactly like the official page on this local machine.
- Whether the generated project structure differs from the quickstart description.

## Exact Next Step
- Use the confirmed findings from this experiment to inform future SpacetimeDB backend and adapter tasks, especially `M1-005` and `M1-006`.

## Blockers / Questions
- No blocker for closing this task.
- Remaining environment caveat: the full loop still does not run cleanly inside the coding agent sandbox on this machine, so future agent runs may need either a normal terminal assist or a different runtime/sandbox configuration for end-to-end SpacetimeDB validation.

## Relevant Files
- `docs/references/spacetimedb/README.md`
- `docs/references/spacetimedb/cli.md`
- `docs/references/spacetimedb/quickstart-typescript.md`
- `project/tasks/archive/exp-001-spacetimedb-typescript-quickstart.md`

## Review Notes
- This task is about learning and reference-building, not shipping product code.
- The useful output is a trustworthy local reference packet, not just a successful demo command.

## Completion Criteria
- The TypeScript quickstart is run locally in an isolated experiment folder.
- Findings are documented in reusable local reference notes.
- Future SpacetimeDB tasks can start from local repo references instead of repeated web searching.
- Completed: local publish, reducer call, SQL query, and logs validation were all confirmed in a normal local terminal.

## Handoff / Recovery Notes
- The scaffolded project in `experiments/spacetimedb-typescript-quickstart/` is now a validated local reference artifact.
- Durable findings from both the sandbox-blocked run and the successful normal-terminal follow-up have been written back into the local SpacetimeDB reference packet.
- Important nuance: sandbox limits affected agent-side end-to-end validation, but not the underlying viability of the local SpacetimeDB flow on this machine.
- If the experiment reveals missing CLI prerequisites or version quirks, capture them in `docs/references/spacetimedb/cli.md`.
- If the quickstart feels too toy-like to map directly to `sigRelay`, write down exactly what still seems useful and what does not.
