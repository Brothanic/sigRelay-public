# SpacetimeDB CLI Notes

**Historical reference (cleanup C06, 2026-11-09):** the `experiments/` config
and runtime-data paths below were removed. These are dated CLI observations;
use an explicitly assigned scratch directory for future local investigations.
The [quickstart notes](quickstart-typescript.md) explain historical source lookup.

## Local Install Status
Verified on 2026-04-16 and rechecked on 2026-04-17.

- Installed binary path: `$HOME/.local/bin/spacetime`
- Installed tool version: `spacetimedb tool version 2.1.0`
- Local config directory: `$HOME/.config/spacetime/`
- Local data directory: `$HOME/.local/share/spacetime/data`

## 2026-04-17 CLI Drift / Behavior Notes
- `spacetime --version` is the reliable version probe on CLI `2.1.0`.
- `spacetime version` is now a version-manager command group, not the old direct tool-version output.
- The older `spacetime tool version` command from the initial notes no longer exists on this installed CLI.
- The top-level CLI now supports `--config-path <path>`; this was useful for keeping config writes inside the repo-local experiment area.

## Important Operational Note
The official installer required a real terminal/PTY for the confirmation prompt.
A non-interactive non-PTY run failed with `Error: IO error: not a terminal`.

## Sandbox / Automation Friction Observed On 2026-04-17
- Without proxy environment overrides, multiple `spacetime` commands panicked before doing real work with:
  `Attempted to create a NULL object.`
- Backtrace showed the panic came from macOS system proxy lookup inside SpacetimeDB's update-notice path, not from the quickstart template itself.
- A practical workaround in this environment was to set:

```bash
export HTTP_PROXY='http://127.0.0.1:9'
export HTTPS_PROXY='http://127.0.0.1:9'
export ALL_PROXY='http://127.0.0.1:9'
export NO_PROXY='*'
```

- `spacetime --config-path experiments/.spacetime-config/cli.toml ...` avoided writes to `~/.config/spacetime/`, which are not writable from this agent sandbox.
- `spacetime start` defaults to the home-directory data path and failed here with `Operation not permitted (os error 1)`.
- The wrapper can forward extra args to the standalone binary. `spacetimedb-standalone start --help` showed support for `--data-dir` and `--in-memory`.
- Even with a repo-local `--data-dir`, local server startup still failed in this sandbox with `Operation not permitted (os error 1)`.
- Follow-up validation in a normal local terminal showed that these were sandbox/runtime-specific problems, not fundamental local CLI/server failures on the machine.

## Useful Help Observations
### Top-level command surface
Observed top-level commands include:
- `publish`
- `delete`
- `logs`
- `call`
- `describe`
- `dev`
- `sql`
- `generate`
- `init`
- `build`
- `subscribe`
- `start`
- `version`

### `spacetime dev`
Observed capabilities:
- optional `[database]` positional argument
- project path selection
- module bindings output path
- module path selection
- client language selection
- `--template`
- `--run`
- `--server-only`
- `--skip-publish`
- `--skip-generate`
- `-y/--yes` for non-interactive operation where possible

### `spacetime call`
Observed notes:
- marked unstable in CLI help
- accepts `[DATABASE] <FUNCTION_NAME> [ARGUMENTS...]`
- supports `-y/--yes`
- supports `--anonymous`

### `spacetime sql`
Observed notes:
- marked unstable in CLI help
- supports `[DATABASE] <QUERY>` and interactive SQL mode
- supports `--anonymous`
- supports `-y/--yes`

### `spacetime logs`
Observed notes:
- can follow logs with `-f/--follow`
- can filter by severity level
- supports text or JSON log output

## Guidance For Agents
- Prefer using the local `spacetime` binary through PATH including `~/.local/bin`.
- For automated/sandboxed runs, prefer `spacetime --config-path <repo-local-path> ...` so config writes stay in writable workspace paths.
- Treat local-server startup as environment-sensitive; home-directory defaults may fail in restricted sandboxes even when the CLI itself is installed correctly.
- Treat `call`, `sql`, and related commands marked unstable as version-sensitive.
- When documenting findings, distinguish between:
  - official-doc statements
  - local observed behavior on this machine

## Relevant Tasks
- SpacetimeDB TypeScript quickstart experiment task
- `M1-005` backend coordination work
- `M1-006` adapter work
