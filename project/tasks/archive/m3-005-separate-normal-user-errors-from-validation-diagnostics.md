# M3-005 — Separate normal-user errors from validation diagnostics

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m3-005-separate-normal-user-errors-from-validation-diagnostics
- **Depends on:** M2-008, M3-001, M3-004
- **Unblocks:** M3-007
- **Created:** 2026-04-30
- **Updated:** 2026-04-30

## Why This Task Exists
- M2 validation deliberately surfaced raw transport and runtime errors because that visibility accelerated live debugging.
- The normal conversation experience now needs a calmer error policy that distinguishes recoverable transient failures from persistent user-visible problems.

## Scope
- Define and implement a normal-vs-validation error surfacing policy for the current messaging slice.
- Suppress, downgrade, or reclassify transient recoverable runtime noise in normal mode while preserving raw details in diagnostics/validation paths.
- Keep error behavior honest enough for debugging without leaving validation-mode rawness as the default user experience.
- Update docs/tests/task notes to describe the intended error classifications and remaining limitations.

## Out of Scope
- Full polished product UX for every failure state.
- New telemetry/analytics systems.
- Broad networking redesign unrelated to error presentation/classification.
- Pretending all messaging failures are solved rather than better categorized.

## Current Plan
1. Identify the current raw error surfaces in the Flutter/shared-core runtime path.
2. Define the split between transient normal-mode behavior and validation diagnostics.
3. Implement the narrowest classification/presentation changes needed for M3.

## Last Confirmed Checkpoint
- `docs/deferred-decisions.md` records this split as intentionally deferred after M2 live validation.
- M2-008 specifically deferred normal-vs-validation error surfacing while prioritizing durable readable history and toolchain freshness for M3.

## Suggested Starting Direction
- Preserve explicit diagnostics for developers and live validation.
- Avoid hiding persistent send/decrypt/session failures that a user needs to understand.
- Focus on error classification and presentation policy rather than broad UI redesign.

## Exact Next Step
- Review the current conversation/runtime error surfaces and write the first concrete classification table for transient normal-mode suppression versus validation diagnostics.

## ReDev Classification — 2026-05-01

| Class | Examples | Normal-mode behavior | Validation/diagnostic behavior |
| --- | --- | --- | --- |
| Transient background infrastructure noise | Poller HTTP/socket hiccups, temporary backend unavailable, single retained-envelope fetch/ack failure | Suppress the first short-lived failures; after repeated failures show a calm reconnecting/unstable-connection message | Surface raw copyable details |
| User-action failures | Send failure, conversation initialization failure, required runtime unavailable | Show short actionable user message without low-level exception text | Surface raw copyable details |
| Security/protocol failures | Identity trust rejection, protocol bridge exception, decrypt/session/malformed metadata failure | Show explicit safety/decrypt messaging without raw internals | Surface raw copyable details |
| Future structured diagnostics/logging | Local diagnostic timeline, log export, redaction policy | Deferred; do not build during M3-005 | Deferred; raw detail remains copyable for now |

Decision: implement the narrow controller/UI classification path first. Do not build a general logging subsystem in M3-005; it is tracked as a P2 deferred decision.

## Relevant Files
- `apps/flutter_app/`
- `packages/shared_core/`
- `docs/deferred-decisions.md`
- `project/tasks/m2-008-validate-rust-bridge-signal-path.md`
- `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`

## Completion Criteria
- Normal runtime no longer foregrounds transient validation/debug noise by default.
- Validation/diagnostic paths still expose enough raw detail for troubleshooting.
- The repo documents the new error-policy boundary honestly.

## Completion Notes
- Added a narrow app-side error presentation mode split: normal vs validation diagnostics.
- Normal mode now uses calm user-facing copy for send/init/protocol failures and suppresses the first transient incoming poll failures before showing an unstable-connection message.
- Validation diagnostics mode preserves raw copyable error details for explicit M2 validation paths.
- Deferred a broader structured diagnostics/local logging subsystem as P2 in `docs/deferred-decisions.md`.
- Validation: `flutter test test/widget_test.dart`, `flutter test test/protocol/sigrelay_protocol_messaging_test.dart`, `flutter analyze`, `dart test` in `packages/shared_core`, and `git diff --check`.
