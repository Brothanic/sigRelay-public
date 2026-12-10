# M3-002A — Stabilize conversation scroll-position regression test

## Metadata
- **Status:** done
- **Autonomy Class:** 1
- **Owner:** development manager
- **Branch:** task/m3-002a-stabilize-conversation-scroll-position-test
- **Depends on:** M3-002
- **Unblocks:** M3-003
- **Created:** 2026-04-30
- **Updated:** 2026-04-30

## Why This Task Exists
- During M3-002 validation, the focused readable-history tests passed, but the broader Flutter test command failed on the existing `message list does not move when reading older messages` scroll-position test.
- M3 needs trustworthy local validation before moving into retained replay/reconciliation work, so this small UI-test stabilization should happen before M3-003.

## Scope
- Inspect the conversation scroll-position behavior and the failing test expectation.
- Decide whether the product behavior or the test assertion is wrong.
- Make the smallest fix that restores a trustworthy Flutter test signal.
- Keep this task limited to scroll-position behavior/test stabilization.

## Out of Scope
- Changing readable-history persistence semantics.
- Retained-envelope replay reconciliation.
- Broad UI redesign or conversation virtualization work.
- Error-policy/product polish unrelated to the failing scroll-position behavior.

## Current Plan
1. Reproduce the failing test in isolation.
2. Inspect the scroll-controller logic and test setup.
3. Fix the brittle/incorrect expectation or product behavior narrowly.
4. Re-run the relevant widget test and the broader Flutter test command used by M3-002.

## Last Confirmed Checkpoint
- `apps/flutter_app` analyze passed after M3-002 revisions.
- Focused readable-history tests passed after M3-002 revisions.
- Full `flutter test test/widget_test.dart test/protocol/sigrelay_protocol_messaging_test.dart` failed at `message list does not move when reading older messages`, with the scroll offset moving from `2736.0` to `3106.0`.
- Root cause is now identified in `apps/flutter_app/lib/src/conversation/conversation_screen.dart`: `_stickToMessageBottom` could stay stale because it was only updated from `UserScrollNotification`, so a scroll-position change without that notification path still triggered bottom autoscroll on the next appended message.
- A narrow fix is staged in the worktree: `ScrollUpdateNotification` now re-syncs `_stickToMessageBottom` from the actual scroll position so bottom stickiness reflects the current viewport instead of only prior user-scroll state.
- Manager reran validation outside the coding agent sandbox; the focused scroll/readable-history test set and the broader M3-002 Flutter validation command both pass.

## Exact Next Step
- Proceed to `M3-003` retained-ciphertext replay reconciliation.

## Blockers / Questions
- None currently.

## Relevant Files
- `apps/flutter_app/test/widget_test.dart`
- `apps/flutter_app/lib/src/conversation/`

## External Lookup Policy
- `none`

## Completion Criteria
- The isolated scroll-position test passes for the right reason.
- The broader Flutter test command used during M3-002 no longer fails on this known scroll-position issue.
- M3-003 can start with a clean or honestly documented Flutter validation signal.

## Handoff / Recovery Notes
- Do not mix this with M3-002 persistence changes except for validation notes.
- If the behavior is intentionally changed, document why; otherwise prefer a test-stability fix.

## Verification Notes
- Passed: `cd apps/flutter_app && FLUTTER_SKIP_UPDATE_CHECK=true /opt/homebrew/share/flutter/bin/flutter test test/widget_test.dart --name "message list does not move when reading older messages|file readable history store persists|file readable history store quarantines|file readable history store rejects|controller reloads persisted"`.
- Passed: `cd apps/flutter_app && FLUTTER_SKIP_UPDATE_CHECK=true /opt/homebrew/share/flutter/bin/flutter test test/widget_test.dart test/protocol/sigrelay_protocol_messaging_test.dart`.
