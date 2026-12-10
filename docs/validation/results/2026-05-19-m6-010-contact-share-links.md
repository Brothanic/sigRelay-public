# M6-010 Contact Share Link Validation — 2026-05-19

## Summary

- Result: pass for first supported platform slice.
- Scope: generated `sigrelay://contact?payload=...` links now parse locally, open Android into the Add contact code review flow, and save/open a local request-shell chat without account-availability copy.
- Branch: `task/m6-010-implement-working-contact-share-links`
- Commit under validation: `10e7a81 Add contact share link handling slice`

## Automated gates

- `dart test test/shared_core_test.dart` in `packages/shared_core`: pass.
  - Covers generated link parsing, malformed link rejection, future-version rejection, oversized payload rejection, and existing local-contact/messaging coverage.
- `flutter analyze` in `apps/flutter_app`: pass.
- `flutter test test/widget_test.dart` in `apps/flutter_app`: pass.
  - Covers invalid contact link calm local error copy, valid link review flow, save/open request shell, Add contact code path, and no discovery/account-found copy.
- `flutter build apk --debug` in `apps/flutter_app`: pass.
- `git diff --check`: pass before commit.

## Android live smoke

Device: Samsung SM S918B (`<device-serial>`) via `$HOME/Library/Android/sdk/platform-tools/adb`.

The generated fixture link, launch record, screenshots and UI exports are kept privately.

- Installed debug APK: `adb install -r apps/flutter_app/build/app/outputs/flutter-apk/app-debug.apk` — success.
- Opened generated contact link via Android intent:
  - `adb shell am start -W -a android.intent.action.VIEW -d 'sigrelay://contact?payload=...'`
- The **Add contact code** screen prefilled the fixture contact code and nickname, stated that opening the link does not confirm account existence or delivery, and showed **Save & start chat**.
- Saving opened a request-shell conversation with no local readable messages yet and a visible send control.

## Privacy / non-enumeration result

Pass for this slice:

- Link opening decoded local payload only.
- Link opening did not perform a backend/account lookup.
- Review copy explicitly avoided account-existence and delivery confirmation claims.
- Saving opened a local request-shell conversation; actual delivery remains governed by the existing first-contact request path.

## Platform status

- Android: implemented and live-smoked.
- Flutter/shared core: implemented and tested.
- iOS/macOS: URL scheme declarations are present, but native forwarding into Dart has not been validated in this slice.
- Windows: protocol registration is not implemented; limitation documented in `docs/contact-share-links.md`.

## Closeout recommendation

M6-010 can be considered complete for the Android-supported M6 slice, with iOS/macOS forwarding validation and Windows protocol registration deferred/documented rather than implied.
