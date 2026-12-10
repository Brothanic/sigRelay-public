# M1-007 — Implement minimal Flutter conversation UI slice for milestone 1

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m1-007-flutter-conversation-ui-slice
- **Depends on:** M1-002, M1-003
- **Unblocks:** M1-008
- **Created:** 2026-04-16
- **Updated:** 2026-04-18

## Why This Task Exists
- Milestone 1 must validate Flutter as the client shell without letting Flutter become the owner of messaging logic.
- A minimal conversation UI is needed so the vertical slice can actually be exercised by humans instead of admired as architecture prose.

## Scope
- Implement the thinnest usable Flutter UI for a direct conversation between two test accounts.
- Support message display, plaintext input, send action, and the smallest useful delivery-state presentation for the milestone slice.
- Keep the implementation clearly inside `apps/flutter_app/`.

## Out of Scope
- Business-rule ownership.
- Backend transport ownership.
- Full trust/verification UX.
- Broad UI polish, groups, attachments, search, push notifications, or multi-device behavior.

## Current Plan
1. Use `M1-002` and `M1-003` as the contract baseline.
2. Build the thinnest useful conversation UI on top of shared-core state and adapter integration.
3. Keep presentation logic thin and honest.

## Last Confirmed Checkpoint
- `M1-002` defined the milestone-1 encrypted slice.
- `M1-003` defined the conversation/message flow and the role split between shared core, adapter, backend, and Flutter.
- `M1-004` implemented the shared-core messaging models and coordinator.
- `M1-005` implemented the backend coordination slice.
- `M1-006` implemented the adapter transport/translation seam.
- A local SpacetimeDB server and the `sigRelay` backend module have been republished and revalidated in a clean workspace-side runtime.
- `apps/flutter_app/` now contains a minimal conversation UI backed by shared-core-driven local state and explicit in-app demo services.

## Mechanically Known Successful Actions
- Created this task file.
- Added `M1-007` to `project/board.md` as a real downstream implementation task derived from the completed redev outputs.
- Replaced the default Flutter counter scaffold with a minimal direct-conversation UI.
- Added a path dependency on `packages/shared_core/` and resolved it with `dart pub get --offline`.
- Updated the Flutter package README and widget test to match the real UI slice.

## Confirmed Completed Work
- This task is now tracked.
- The upstream core, backend, and adapter slices it depends on are now available for UI integration.
- Implemented `SigRelayApp` plus a single direct-conversation screen with:
  - message-list rendering
  - plaintext composition
  - send action
  - minimal delivery/debug state chips
- Added a thin Flutter-local `ConversationController` that:
  - wraps `MessagingCoordinator`
  - initializes the direct conversation
  - maps shared-core state into widget-facing view models
  - keeps message-flow semantics out of widgets
- Added explicit in-app demo implementations for `MessagingTransport`, `ReadableHistoryStore`, and `ClientCipherService` under `apps/flutter_app/lib/src/demo/` because there is still no Dart bridge to the TypeScript adapter.
- Seeded the screen with a small demo conversation so the milestone slice is inspectable without claiming end-to-end runtime wiring.
- Replaced the stock widget smoke test with a conversation-screen test covering seeded history rendering and a send interaction.
- Updated `apps/flutter_app/README.md` so the Flutter package docs describe the real current architecture boundary and demo-seam limitation.

## Implementation Intent
This task should establish the minimal UI around:
- direct conversation display
- local readable message list presentation
- plaintext message composition and send action
- minimal local/delivery status presentation needed for milestone usability

Flutter should consume:
- shared-core-provided conversation/message state
- adapter-backed actions and updates as exposed through the core/application layer

Flutter should not become the owner of:
- message business rules
- encryption/decryption semantics
- backend transport policy
- readable-history persistence rules

## Suggested Deliverables
- Minimal direct-conversation screen(s)/widgets for the milestone slice.
- Wiring for the smallest useful send-message interaction.
- Thin presentation mapping from core state to Flutter UI state.
- Small docs updates inside `apps/flutter_app/` if needed.
- Any non-sensitive UI tests/checks that are actually runnable in the current repo state.

## Uncertain / Pending Work
- A real Dart-side bridge from Flutter/shared-core to the TypeScript SpacetimeDB adapter is still not present in-repo.
- This UI slice therefore proves the Flutter presentation shape and shared-core integration pattern, not the full live backend path.

## Verification
Actually run:
- `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart pub get --offline`
- `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format lib test`
- `git diff --check`

Attempted but blocked by local tool/runtime state:
- `flutter pub get` failed because the Flutter wrapper tried to write `/opt/homebrew/share/flutter/bin/cache/engine.stamp`, which is not writable in this sandbox.
- `flutter analyze` and `flutter test` via the Flutter tool entrypoint failed because the Flutter SDK cache lockfile under `/opt/homebrew/share/flutter/bin/cache/lockfile` is not writable here.
- `dart analyze` with a temporary writable `HOME` still crashed inside the analysis server/plugin state path instead of producing code diagnostics.
- `dart test` was attempted as a fallback path, but this repo state does not provide a reliable non-Flutter runner for the widget test.

What the completed checks verify:
- the Flutter package dependency graph was updated locally, including the new `shared_core` path dependency
- the edited Dart files were formatted successfully
- the diff does not contain whitespace or patch-format issues

What was not verified:
- `flutter analyze`
- `flutter test`
- live Flutter runtime behavior against a real backend/adapter bridge

## Exact Next Step
- Hand this UI slice to `M1-008` for milestone validation, with explicit awareness that the current Flutter app still uses an honest local demo seam instead of a real Dart-to-TypeScript adapter bridge.

## Blockers / Questions
- If Flutter implementation pressure starts pulling product/business logic into the UI layer, stop and move that logic back out before continuing.
- No blocker for closing this task; the main honest limit is the still-missing Dart adapter bridge.

## Relevant Files
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`
- `project/tasks/archive/m1-003-define-message-flow-contract.md`
- `apps/flutter_app/`
- `docs/architecture.md`

## Review Notes
- This is a UI slice, not a UX showcase. Thin and correct beats impressive and tangled.
- The current app is intentionally explicit that it is rendering shared-core-backed local demo state rather than pretending full end-to-end wiring already exists.

## Completion Criteria
- Flutter can present and drive the milestone-1 direct conversation slice.
- The UI remains a client of the underlying architecture rather than its owner.
- Validation claims stay limited to what was actually implemented and checked.

## Handoff / Recovery Notes
- This task was recreated from completed redev outputs, not speculative planning.
- If core or adapter work changes the practical UI shape, update the task explicitly rather than quietly compensating inside Flutter.
- The key Flutter-layer seam is `ConversationController`, which keeps widgets bound to view models and controller actions rather than to message-flow logic.
- Demo-only transport/history/cipher implementations live in `apps/flutter_app/lib/src/demo/` and should be removed or replaced once a real Dart integration path exists.
