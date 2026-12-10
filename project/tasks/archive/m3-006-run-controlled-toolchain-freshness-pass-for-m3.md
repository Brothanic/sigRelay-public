# M3-006 — Run controlled toolchain freshness pass for M3

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m3-006-run-controlled-toolchain-freshness-pass-for-m3
- **Depends on:** M2-008, M3-001, M3-005
- **Unblocks:** M3-007
- **Created:** 2026-04-30
- **Updated:** 2026-05-03

## Why This Task Exists
- The M2 validation stack should not quietly depend on stale or accidental toolchain versions.
- sigRelay uses security-sensitive and platform-sensitive dependencies, so maintenance needs an audited workflow rather than a random upgrade sweep.

## Scope
- Run a controlled freshness pass using `docs/toolchain-freshness-workflow.md`.
- Inventory current relevant versions, update one toolchain/dependency family at a time, and record validation after each coherent change.
- Treat libsignal and adjacent crypto/protocol dependencies as explicit high-review updates rather than automatic bumps.
- Leave behind durable notes about version changes, validation, deferred updates, and unresolved risks.

## Out of Scope
- Blind blanket upgrades across all tooling at once.
- Mixing unrelated feature work into maintenance changes.
- Claiming a security audit beyond the documented freshness/validation pass.
- Skipping validation because an update looked minor.

## Current Plan
1. Inventory current versions across Flutter/Dart, Rust, Android/Windows tooling, SpacetimeDB, Node, and protocol-sensitive dependencies.
2. Review release notes/security advisories and pick coherent update families.
3. Update and validate each family in a controlled sequence.

## Last Confirmed Checkpoint
- `docs/toolchain-freshness-workflow.md` now exists specifically to guide this kind of pass.
- `docs/deferred-decisions.md` records periodic freshness as a deferred-but-required maintenance discipline.
- M3-001 places this work near the end of the milestone so M3 validation can run on a refreshed, recorded baseline.

## Suggested Starting Direction
- Start with version inventory and change notes before touching anything.
- Prefer smaller update families and honest rollback/follow-up notes over "fix everything at once."
- Re-run the live messaging path whenever the updates touch Flutter, native bridge, backend, or protocol dependencies.

## Exact Next Step
- Build the starting version inventory and choose the first coherent update family using `docs/toolchain-freshness-workflow.md`.

## Relevant Files
- `docs/toolchain-freshness-workflow.md`
- `docs/setup.md`
- `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`

## Completion Criteria
- The repo has a recorded version inventory and a coherent set of controlled freshness updates or documented deferrals.
- Each update family has attached validation notes.
- Any crypto/protocol dependency updates have explicit review notes rather than silent bumps.

## Completion Notes
- Captured the M3 toolchain freshness inventory in `docs/toolchain-freshness-m3-inventory.md`, including macOS, Windows, Flutter/Dart, Rust, Android, SpacetimeDB, TypeScript, and protocol-sensitive dependency state.
- Applied and validated controlled update families for Flutter/Dart app dependencies, Dart/Flutter test tooling locks, TypeScript/SpacetimeDB tooling, Rust native bridge transitive locks, and the high-review `libsignal` update from `v0.92.2` to `v0.93.1`.
- Added a repeatable high-review protocol dependency process to `docs/toolchain-freshness-workflow.md`.
- Validation covered local static/test gates, Android bridge rebuild, Android debug APK build, Windows build/launch, and fresh-state live Android ↔ Windows send/decrypt on `libsignal` `v0.93.1`.
- Deferred the cross-version persisted protocol state compatibility check from `libsignal` `v0.92.2` to `v0.93.1` into M3-007 as an explicit final validation gate.
