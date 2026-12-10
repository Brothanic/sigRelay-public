# sigRelay Setup Notes

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

## Milestone 0 Purpose
Milestone 0 establishes the repository, workflow scaffolding, project skeleton, and development environment needed before milestone-1 implementation begins.

## Milestone 0 Rules
- setup may create scaffolding, placeholders, interfaces, docs, and development tooling structure
- setup should not quietly invent major product behavior or security-sensitive protocol semantics
- serious Signal-protocol implementation remains out of scope during setup

## Initial Milestone 0 Task Set
- M0-001 — create private GitHub repo and local working tree
- M0-002 — create initial repo skeleton
- M0-003 — create workflow board/templates/task structure
- M0-004 — create baseline top-level documentation
- M0-005 — initialize Flutter app shell
- M0-006 — initialize shared core package skeleton
- M0-007 — initialize SpacetimeDB adapter package skeleton
- M0-008 — initialize backend/spacetimedb skeleton
- M0-009 — verify source visibility across development machines
- M0-010 — verify that the editor, coding agent and local tooling can work together
- M0-011 — create initial baseline commit and mark setup-complete state

## Milestone 0.5 — Workflow Readiness Bridge
Milestone 0.5 exists to operationalize the planned agentic coding workflow before Milestone 1 implementation begins in earnest.

Initial task set:
- M0.5-001 — define the agent main loop
- M0.5-002 — define the task handoff/context-packet standard
- M0.5-003 — define checkpoint/state-writing rules
- M0.5-004 — define recovery/resume rules
- M0.5-005 — review and update `messagingapp-agents/` guidance files
- M0.5-006 — dry-run one small non-sensitive task through the workflow

Important rule:
- the recovery system belongs in Milestone 0.5, before meaningful Milestone 1 agent work depends on it

For current work, use development process r4 (internal process record),
the [gate guide](gates.md) and the [toolchain pins](../gates/toolchains.toml).

## Historical v1 Flutter build issue

On a macOS development host, `flutter analyze` passed while Android builds hung
compiling a bundled Material shader. The alternate `impellerc` binary completed
with the same inputs. A workstation-local SDK workaround selected that binary and
rebuilt the Flutter tool snapshot. SDK updates could overwrite the workaround.
The commands and local installation details are in private development history.

Git remained the source of truth for development history. File synchronization
provided working copies across machines. Git metadata was excluded from sync.

The opt-in `core/vendor.config.toml` and `client/native/vendor.config.toml`
source replacement configs let the Windows probe use the bundle’s root `vendor/`
directory with `--config vendor.config.toml --locked --offline`, from the
respective workspace directory. Normal builds do not load these configs; the
vendor directory is supplied only inside the probe bundle.

The probe bundle’s `verification.json` is producer-side consistency evidence
only, not independent authenticity evidence: a consistent edit of a vendored file
and its `.cargo-checksum.json` file entry can pass these checks. The inspector
owns the independent crates.io comparison on the Mac, bound to the archive
SHA-384. Git archives omit the root Android `.cargo/` settings; the tracked
settings remain in place for normal Android builds.

Probe archives retain exactly one global pax header carrying the Git commit.
The bundle manifest records the longest relative path; the producer refuses paths
over 200 characters and warns above 180 to preserve the Windows staging margin.
