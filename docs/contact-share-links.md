# Contact share links (frozen v1)

This guide records the retired v1 handlers and commands at
[`ref/m8-023-step3-frozen`](frozen-references.md#retired-c09-v1-stack). Use that
checkout to inspect the historical platform registration and JSON parser.

The [signed v2 format](../spec/v2.md#71-request-phase-m5-m7) uses a
`CapabilityPointerCore` (A.19) in links and QR codes. The v2 Android
development profiles are described in [app provisioning](app-provisioning.md);
they do not provide the v1 link handlers.

## Historical v1 format

sigRelay contact share links use the custom URL form:

```text
sigrelay://contact?payload=<base64url-json>
```

The payload is the existing versioned `ContactSharePayload` JSON, base64url-encoded without padding. It is transport encoding for the link/QR, not normal profile/share UI copy. Opening a link is local-only: the app decodes the payload, shows the Add contact code review flow, and only saves/opens a local request shell after the user confirms. It does not perform an account-existence lookup and does not confirm delivery or availability.

M7 changes the identifier carried by this payload: contact codes/links/QRs should carry an opaque contact alias rather than a raw `accountId`. Any explicitly shared label is only a starting local/profile label for the recipient; it is not identity proof, account discovery, availability, or a backend public profile. The normative M7 contract is `docs/m7-onboarding-identity-alias-reset-contract.md`; this file remains the platform/link-handling reference.

## Historical v1 platform support

- **Android:** registered via an `ACTION_VIEW` intent filter for `sigrelay://contact`; `MainActivity` forwards cold-start and `singleTop` intents to Dart over `sigrelay/deep_links`.
- **Flutter app:** parses and validates links, routes valid links into the Add contact code review flow, and shows calm local error copy for invalid links.
- **Shared core:** owns payload parsing/validation bounds for valid, malformed, future-version, and oversized payloads.
- **iOS/macOS:** URL scheme declarations are present in `Info.plist`, but native forwarding into Dart has not been validated yet.

## Historical v1 Windows dogfood protocol handler

Windows support is intentionally dev/dogfood-only for now. A full installer/uninstaller is deferred.

After building the Windows debug app, register the current-user protocol handler:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\register-sigrelay-protocol.ps1
```

If the debug executable lives somewhere else, pass it explicitly:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\register-sigrelay-protocol.ps1 -ExePath "C:\path\to\flutter_app.exe"
```

To remove the handler:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\unregister-sigrelay-protocol.ps1
```

The script writes only under `HKCU:\Software\Classes\sigrelay`, so it is current-user only and should not require admin rights. Clicking a `sigrelay://contact?...` link cold-launches the app with the URL as a command-line argument; the Dart app routes that through the same local parser/review flow as Android.

Currently not supported: forwarding links into an already-running Windows app instance. Close the app before smoke-testing Windows link launches.

## Historical v1 validation gaps

- **Windows live protocol smoke:** implementation exists for cold-launch dogfood, but still needs to be run on the project owner's Windows PC after Syncthing/build.
- **iOS/macOS native forwarding:** URL scheme declarations exist, but forwarding opened URLs into Dart has not been implemented/validated.

## Historical v1 Android live smoke

Android was live-smoked on 2026-05-19. Re-run with:

```bash
$HOME/Library/Android/sdk/platform-tools/adb shell am start -a android.intent.action.VIEW -d 'sigrelay://contact?payload=<payload>'
```

Expected result: sigRelay opens to the Add contact code review flow with the contact code prefilled, and saving opens a request-shell chat without account-availability copy.
