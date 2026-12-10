# Android prototype development app

Android arm64 profile only. Flutter 3.41.6 / Dart 3.11.4 are frozen in
`gates/toolchains.toml`; do not upgrade. Use synthetic text only.

Dart serializes versioned C ABI calls on a worker isolate and decodes local ABI
events. The Android bootstrap registers native provisioning for the configured
prototype profile. Protected accounts keep encrypted snapshots under an Android
Keystore key. With handle zero, buttons report an unprovisioned host. Dart
receives no keys, CA overrides, relay URLs, wire objects or protocol policy.

`flutter pub get --offline --enforce-lockfile`, `flutter analyze --no-pub`, and
`flutter test --no-pub` verify the locked SDK-only runtime graph and UI/state.
Fast and Full include these checks. Flutter SDK and engine licences/notices apply;
all hosted runtime dependencies are SDK transitive packages. No external runtime
plugin was added. Test-only packages are pulled by flutter_test, maintained by
Dart/Flutter (BSD-3-Clause/BSD-style; collection dependencies include MIT notices).

Build from the repo root with `scripts/build-flutter --output ABSOLUTE_OUTPUT`.
See its help for environment requirements. Gradle uses committed SHA256
verification metadata in strict mode; ordinary builds never regenerate it.
The metadata pins first-resolved Maven bytes, not an upstream signature claim.
No sdkmanager install or release build is permitted. The build runner supplies
an output-local throwaway debug keystore. Never use it for a distributed app.
Release variants are absent. The isolation gate accepts only the reviewed Gradle
token structure and resource digests, checks every source set and app/libs, and
rejects added scripts, redirects and unapproved assets. Gradle configuration or
resource changes require reviewing the allowlist as well. The native PROTO input
is generated only under the disposable build copy's ignored build/native-libs. Normal app assets have not been approved for release.

The wrapper JAR/scripts are generated cache outputs excluded by the Flutter
Android template; all generated app files (including local.properties, wrapper
and build outputs) stay in the output-local build copy. The runner stops Gradle
in a finally block after packaging. Flutter SDK cache/plugin bookkeeping remains
in the installed SDK as usual. The runner copies the installed frozen SDK's wrapper with a
pinned JAR digest before use. Gradle 8.14 verifies its official distribution
SHA256. Installed SDK/JDK/NDK provenance is observed, not freshly installed.

Hosted CI verifies and installs the frozen official Linux Flutter archive in both
Fast and Full jobs, then warms the locked pub cache online. The gate resolves it
offline before analyze/test, including on a clean checkout. CI builds no APK and
requires no Android SDK. Android source pins and wrapper hash are checked statically.
Send outcomes Pending (1), StaleRefresh (3), TryLater (4), and Rejected (5) keep
the pending tile with the result of the attempt. **Retry same attempt** is available
after authentication for active rows that can be retried as-is. StaleRefresh
requires a newer key release. Sending the text as a new message may duplicate it.
Admitted (2) is displayed after the pending row has been durably removed.
Admitted and NotPending (17) remove the tile. Expired (9) keeps it as described below.
Gap events show a persistent incomplete-history warning.

Open and resume recover pending sends that have a durable local row. Active
sends are retried by their original logical ID after authentication. A draft
whose local save was unconfirmed can be lost if the app process ends before the
save becomes durable. The app keeps the draft while that session is open.

### Expired sends

The expired pending tile says:

> Delivery unconfirmed. Retries stopped. Your message may still arrive. Sending again may create a duplicate.

Expiry describes the original send's retry deadline. The app uses the same
caption whether an earlier attempt went unanswered or returned a refusal. It
has no durable result that accounts for every attempt.

Open and resume restore expired pending messages with their text and skip
automatic Retry for them. **Send again** starts a new logical send. After the
new send is locally confirmed, the app
acknowledges the old row through the local `acknowledge_expired` ABI call.
**Dismiss** acknowledges the old row without sending. The native pending list
may also retire expired rows to make room when it reaches capacity. Retry and
Refresh still report those ids as expired for the rest of that host session.
On resume, the app checks the original ID once for a still-pending tile whose
row disappeared. A session-known expired ID keeps its text and shows the
expired caption.
