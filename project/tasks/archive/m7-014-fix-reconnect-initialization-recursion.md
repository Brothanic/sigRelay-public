# M7-014 — Fix reconnect initialization recursion/stack overflow

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m7-014-fix-reconnect-initialization-recursion
- **Depends on:** M7-013
- **Unblocks:** stable post-M7 dogfood and M8 planning
- **Multi-Agent:** optional
- **Created:** 2026-05-28
- **Updated:** 2026-05-28

## Why This Task Exists
During Android live dogfood after M7-013, the app became stuck showing a conversation-level loading spinner after losing connection and trying to reconnect. The project owner noted that the previous occurrence crashed and suspected this one would too.

Captured Android logs confirmed a real crash-class bug:

```text
Unhandled Exception: Stack Overflow
ConversationController._initialize
ConversationController.initialize
ConversationController.loadConversationListRows
_ConversationListScreenState._refreshRows.<anonymous closure>
State.setState
ChangeNotifier.notifyListeners
... repeats ...
ConversationController.retryInitialization
```

The immediate cycle appears to be controller initialization notifying listeners while the conversation-list refresh listener synchronously calls back into `loadConversationListRows`, which calls `initialize`, re-entering initialization until stack overflow.

## Scope
- Fix initialization/retry/list-refresh re-entrancy without hiding real initialization failures.
- Preserve persisted-history fallback and normal/diagnostic error semantics.
- Add a focused Flutter regression preventing `loadConversationListRows`/listener refresh from recursively re-entering initialization.
- Run focused Flutter gates.

## Out of Scope
- Full offline/reconnect UX redesign.
- Backend transport retry policy redesign.
- Re-running the full M7 privacy matrix unless touched behavior requires it.

## Evidence
- Screenshot showed conversation screen with Rust/libsignal bridge banner and spinner, no visible error.
- Android log capture showed `Unhandled Exception: Stack Overflow` with repeated `notifyListeners -> loadConversationListRows -> initialize -> _initialize` recursion.
- Root cause: `initialize()` assigned `_initializeFuture` using `??= _initialize()`, but `_initialize()` executed synchronously until its first `await`. The initial `notifyListeners()` therefore fired before `_initializeFuture` was set, allowing conversation-list listeners to re-enter `initialize()` and recursively start another initialization.

## Resolution
- Changed `ConversationController.initialize()` to install an in-flight `Completer` future before starting `_initialize()`, so synchronous listener refreshes reuse the same initialization future instead of re-entering.
- Added a regression test where a controller listener calls `loadConversationListRows()` during initialization notifications; it now completes with one runtime initialization instead of stack overflowing.

## Gates
- 2026-05-28: `flutter test test/widget_test.dart --plain-name 'conversation list refresh listener reuses in-flight initialization'` — pass
- 2026-05-28: `flutter test test/widget_test.dart` — pass
- 2026-05-28: `flutter analyze` — pass
- 2026-05-28: `git diff --check` — pass

## Acceptance Criteria
- Losing/retrying connection does not trigger recursive initialization or stack overflow.
- Conversation list refresh can observe controller changes without synchronously re-entering initialization.
- Persisted conversation/history remains visible when server initialization is unreachable.
- Regression test covers the re-entrant refresh path.
- Focused Flutter tests and analysis pass.
