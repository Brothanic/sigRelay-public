# M6-010 — Implement working contact share links

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m6-010-implement-working-contact-share-links
- **Depends on:** M6-006, M6-009
- **Unblocks:** honest M6 profile/share closeout
- **Created:** 2026-05-18
- **Updated:** 2026-05-19

## Why This Task Exists
M6-006 added a profile/share screen with contact code, share link, payload, and QR rendering. M6-009 validation caught an important gap: the `sigrelay://contact?...` link is generated and copyable, but the app does not register or handle that URL scheme on Android/iOS/macOS/Windows.

Without click/scan handling, the share link is mostly a nicely encoded payload carrier rather than a useful sharing feature.

## Scope
- Register a `sigrelay://contact` deep link/custom URL scheme where supported:
  - Android intent filter.
  - iOS/macOS URL schemes.
  - Windows protocol registration path if practical for debug/dev builds, or document exact limitation if not.
- Add app-side deep-link parsing for `sigrelay://contact?payload=<base64url-json>`.
- Decode and validate the existing versioned `ContactSharePayload` format.
- Route valid contact payloads into the existing start-chat/contact upsert flow:
  - show a review/confirm screen before saving if appropriate;
  - allow optional local nickname;
  - save/merge local contact;
  - open request-shell chat without account existence oracle copy.
- Preserve M5/M6 privacy semantics:
  - opening a link must not confirm account availability;
  - no backend lookup just because a link was opened;
  - invalid/unknown/future payloads fail locally with calm copy.
- Add tests for parsing, validation, UI route behavior, and malicious/oversized payload handling.
- Update validation docs/result to distinguish generated link from working deep link.

## Out of Scope
- Real account discovery, login, or identity proof.
- Web-hosted universal/app links unless explicitly chosen later.
- Production installer-level Windows protocol registration beyond a documented/dev-safe path.

## Current Evidence / Gap
- `packages/shared_core` test verifies generated link starts with `sigrelay://contact?payload=`.
- Flutter widget tests verify link/payload copy and QR rendering.
- Follow-up inspection on 2026-05-18 found no OS deep-link registration or app link handler.
- 2026-05-19 implementation slice adds shared-core parsing/validation, Android intent registration/native method-channel delivery, Dart app routing into the Add contact code review flow, iOS/macOS scheme declarations, and `docs/contact-share-links.md`. Windows protocol registration remains unimplemented and documented as unsupported for now.
- 2026-05-19 Android live smoke passed on Samsung SM S918B (`<device-serial>`): `sigrelay://contact?...` opened the Add contact code review flow, prefilled contact code/nickname, and Save & start chat opened the fixture chat without account-existence copy.

## Acceptance Criteria
- At least Android live smoke: `adb shell am start -a android.intent.action.VIEW -d 'sigrelay://contact?...'` opens sigRelay into the contact import/start-chat flow.
- Widget/unit tests cover valid payload, invalid payload, future version, oversized payload, and no-oracle behavior.
- Profile/share validation can honestly say the link works on at least the explicitly supported platform(s).
- Unsupported platforms are documented rather than implied.

## Validation So Far
- 2026-05-19: `dart test test/shared_core_test.dart` in `packages/shared_core` — passed.
- 2026-05-19: `flutter analyze` in `apps/flutter_app` — passed.
- 2026-05-19: `flutter test test/widget_test.dart` in `apps/flutter_app` — passed, including valid/invalid contact-link routing coverage.
- 2026-05-19: `flutter build apk --debug` in `apps/flutter_app` — passed.
- 2026-05-19: [Android live smoke](../../../docs/validation/results/2026-05-19-m6-010-contact-share-links.md) passed. Raw captures are kept privately.

## Next Step
Treat M6-010 as complete for the Android-supported M6 slice. Future follow-ups may add/validate iOS/macOS native forwarding and Windows protocol registration if those platforms become priority.
