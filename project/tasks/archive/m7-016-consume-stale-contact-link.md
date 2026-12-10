# M7-016 — Consume stale Android contact links after account recreation

## Status
done

## Problem
After opening a `sigrelay://contact` link on Android, creating a new local account could reopen the Add contact code review flow for the last link. The Activity kept the previous `ACTION_VIEW` intent as its current intent, so each newly installed Flutter app/controller asked for the “initial” contact link and received stale data.

## Scope
- Consume Android initial contact links once.
- Clear handled `ACTION_VIEW` contact intents so reset/recreate account flows do not replay the last link.
- Preserve live `onNewIntent` link handling.
- Do not add lookup/account-discovery behavior.

## Implementation Notes
- `MainActivity.getInitialContactLink` now consumes the current/pending link instead of returning the same intent data repeatedly.
- `onNewIntent` clears handled contact-link intent data after dispatching/storing the link.

## Gates
- 2026-05-28: `flutter test test/widget_test.dart --plain-name 'stale native initial contact link is ignored after first handling'` — pass
- 2026-05-28: `flutter analyze` — pass
- 2026-05-28: `flutter build apk --debug` — pass
- 2026-05-28: `git diff --check` — pass

## Acceptance Criteria
- Opening a contact link still opens the Add contact code review flow once.
- Resetting/recreating a local account after a contact link has been handled does not reopen that previous link.
- Android build/analyze gates pass.
