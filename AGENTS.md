# sigRelay agent entry

Read the [security/privacy invariants](docs/invariants.md) first; changes to them
are owner decisions. The [decisions page](docs/decisions.md) summarizes the
public standing rules and records dated product and engineering decisions.

## Authority and assignment

Explicit owner direction and the assigned charter bound the work. The adopted
development process r4 (internal process record)
wins over older workflow guidance. Check the manager's
CURRENT (internal process record) for owner holds and execution ownership;
workers implement or review their bounded unit and do not become the manager.

Confirm the charter-authorized checkout, branch, HEAD and existing changes before writing. Stop on overlap or
unresolved drift. Use only the charter-authorized checkout or scratch copy.

Read the [agent guide](docs/agents/README.md), [the board](project/board.md) and the assigned task.
The live product task is [M8-023](project/tasks/m8-023-implement-native-v2-application-suite-runtime.md);
its historical engineering checkpoints do not override a current unit
charter. The task owns scope, exclusions, dependencies, checkpoint and next step.
Use [the authority index](docs/knowledge-base.md) to load the applicable contracts.

V1 was deleted by owner decision 5 (2026-11-10). Its app, backend, packages,
bridge and runners are [historical at `ref/m8-023-step3-frozen`](docs/frozen-references.md#retired-c09-v1-stack);
the v2 Flutter Android development app and native bridge now exist (U8a/U8b),
with device qualification still pending U10.

## Requirements now

The owner-signed [v2_dev_2 spec](spec/v2.md) and its signed amendments govern
current prototype and S0/S1 work; [the summary](spec/v2-summary.md) and
[decision log](docs/decisions.md) record sign-off. The cleanup transition has
landed. Use the assigned unit charter and [gates.md](docs/gates.md) for current
work. Historical contracts retain their scope except where the spec explicitly
supersedes them (§20). Core/test acceptance does not establish storage,
integration or device qualification, multi-device completion or shipping
acceptance.

## Checks and hard rules

- Run `scripts/check --fast` for the unit. A single-branch
  merge gates the exact candidate with Full and the triggered Long obligations.
  A [merge train](docs/gates.md#merge-trains) gates the stack tip with Full and
  the union of triggered Long obligations. Each member record distinguishes
  its boundary commit from the gated tree (`tested_tip` / `tested_tree`).
- `scripts/check --staged` checks the index; `scripts/check --outgoing RANGE`
  scans outgoing commits. Report observed results, debt and limitations honestly.
- Never run `cargo fmt` or unguarded `rustfmt`. Use the reviewed, memory- and
  time-bounded formatting gate through `scripts/check`; see [gates](docs/gates.md#rust-formatting).
- Push only through the manager's reviewed push tool, within the manager's
  authority and after the required secret scan. Workers do not push.
- Only the manager advances `main`, through `scripts/merge <branch> --review NOTE...`
  or its reviewed `--train` form after the required checks and review. Workers
  return their result to the manager.
- Never read `.env*`, credentials, `~/.ssh` or private/memory directories;
  never print secrets. Preserve unrelated changes and resolve linked-worktree
  Git metadata paths rather than assuming `.git/index`.
