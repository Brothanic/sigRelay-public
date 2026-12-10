# M6 Usable Messenger Validation Result — 2026-05-18

## Summary

- Result: accepted M6 closeout pass after retry; M6 fast gates, safe Windows/mcp-app-inspector validation, and real Android ↔ Windows first-contact/reply/route-establishment E2E passed. Broader live destructive/negative permutations are intentionally deferred to M7 after real account creation/onboarding improves testability.
- Confidence level: agent-assisted live E2E validation with automated/security coverage; not a polished release sign-off.
- Operator(s): project owner and the development manager (local agent tooling)
- Branch: `task/m5-008-run-end-to-end-private-message-request-validation` at validation start; M6 work is in the large uncommitted working tree.
- Commit baseline: `137bf59 Add debug conversation draft verbs`
- Working tree clean before run: no — large intentional sigRelay and mcp-app-inspector working trees from M6 implementation/validation prep.
- Validation source: `project/tasks/m6-009-run-usable-messenger-validation.md`

## Environment

- Windows device: a Windows test workstation via Tailscale, remote mcp-app-inspector MCP endpoint at `http://windows-tailnet.example.invalid:8787/mcp`.
- Token handling: bearer/header token supplied for the session only through environment; temporary mcporter configs were created under `/tmp` and deleted by shell traps. The token is intentionally not recorded here.
- Windows app target: `sigrelay` / `flutter-windows-debug`.
- Windows app executable status before launch: existed, safe, modified `2026-05-17T22:45:31.974Z`, not running.
- Windows launch during this run: succeeded as inspector-owned process, PID `26792`, started `2026-05-18T15:36:42.419Z`.
- Running app debug build label: `m5-sync-c3237d7b3883`.
- Android device: Samsung SM S918B (`<device-serial>`) validated via local Android SDK `adb` at `$HOME/Library/Android/sdk/platform-tools/adb`.

## Fast automated gates

### sigRelay

- Backend tests:
  - Command: `npm test` in `backend/spacetimedb/module`
  - Result: pass
  - Evidence: 28/28 node tests passed.
- Backend typecheck:
  - Command: `npm run typecheck` in `backend/spacetimedb/module`
  - Result: pass
  - Evidence: `tsc --noEmit` succeeded.
- Backend build:
  - Command: `npm run build` in `backend/spacetimedb/module`
  - Result: pass
  - Evidence: `spacetime build` finished successfully; SpacetimeDB noted v2.2.0 is available while current is v2.1.0.
- Shared core tests:
  - Command: `flutter test` in `packages/shared_core`
  - Result: pass
  - Evidence: 28 tests passed, including local contacts, share payload/link, M5 request-phase messaging, and retained-history cases.
- Flutter analyze:
  - Command: `flutter analyze` in `apps/flutter_app`
  - Result: pass
  - Evidence: no issues found.
- Flutter tests:
  - Command: `flutter test` in `apps/flutter_app`
  - Result: pass
  - Evidence: 79 tests passed, including M6 conversation list, contacts, start chat, profile share, request-shell, first-contact UX, and debug integration tests.
- Whitespace:
  - Command: `git diff --check`
  - Result: pass.

### mcp-app-inspector

- Typecheck:
  - Command: `npm run typecheck`
  - Result: pass.
- Test/smoke suite:
  - Command: `npm test`
  - Result: pass.
  - Evidence: process exited 0; suite included broker/cockpit/http smoke coverage with operator lease denial, capability denial, broker arming/disarming, HTTP tool listing, app controls, cancellation, and Windows dogfood config smoke.
- Whitespace:
  - Command: `git diff --check`
  - Result: pass.

## Remote project/app status

### `project.status`

- Result: pass.
- Evidence:
  - Project id/name: `sigrelay` / `sigRelay Windows dogfood`.
  - Markers: `.git` and `apps\\flutter_app\\pubspec.yaml` present.
  - Configured builds: `flutter-android-debug`, `flutter-windows-debug`.
  - Configured app: `flutter-windows-debug`, executable `apps/flutter_app/build/windows/x64/runner/Debug/flutter_app.exe`.
  - Configured action: `focus-window` only.

### `app.status`

- Before launch: executable existed and was safe; process not running.
- `app.launch`: pass; launched as inspector-owned configured process.
- After launch: process running, one instance, inspector-owned.

## Debug integration status

- `app.integration.status.read`: pass.
- Evidence:
  - App: `sigRelay`, version `0.0.1+1`, build label `m5-sync-c3237d7b3883`, build mode `debug`.
  - Integration: compiled, enabled, paired, initialized, `debugOnly=true`, `runtimeAllowed=true`.
  - Capabilities exposed:
    - `integration.ping`
    - `status.read`
    - `conversation.status.read`
    - `conversation.snapshot.read`
    - `conversation.draft.set`
    - `conversation.draft.submit`
    - `m6.conversationList.summary.read`
    - `m6.contacts.summary.read`
    - `m6.profileShare.summary.read`
    - `m6.firstContact.status.read`
    - `m6.startChatByIdentifier.open`
    - `m6.contact.nickname.set`
    - `m6.contact.hide`

## M6-008 safe inspector/security checks

### App-side gate coverage

- Result: pass via fast tests.
- Evidence: `apps/flutter_app/test/debug/debug_integration_test.dart` is included in the 79-test Flutter pass and covers disabled/not-compiled/token/unknown-method denials, bounded M6 methods, handler-required behavior, parameter bounds, and unapproved method denial.

### Inspector/broker lease coverage

- Result: pass via mcp-app-inspector `npm test`/smoke suite.
- Evidence: local smoke output included locked `operator_lease_denied` paths, `capability_not_allowed` paths, broker arm/disarm, MCP HTTP transport smoke with 32 tools, cockpit parity smoke, and Windows dogfood config smoke.

### Remote M6 read summaries

- `app.integration.ping`: pass; returned `{ pong: true, debugOnly: true }`.
- `app.integration.m6.conversationList.summary.read`: pass.
  - Before local synthetic action, returned 1 bounded row for `M5 Phone Bob` / `Not in contacts`, preview max 80 chars, `rowLimit=8`, `truncated=false`.
  - Privacy policy flags: `boundedRowsOnly`, `noFullHistory`, `localVisibleLabelsOnly`, `noRawBackendStateNames`.
- `app.integration.m6.contacts.summary.read`: pass.
  - Initially returned `activeRowCount=0`, `rowLimit=12`, hidden/blocked contacts omitted.
  - Privacy policy flags: `activeLocalContactsOnly`, `safeAddressLabelsOnly`, `noFullExport`, `hiddenOrBlockedContactsOmitted`.
- `app.integration.m6.profileShare.summary.read`: pass.
  - Returned profile/share metadata only for `M5 Windows Alice`; contact code/link/payload shapes and lengths were reported.
  - Actual share link and payload were omitted.
  - Privacy policy flags: `metadataOnly`, `actualShareLinkOmitted`, `noIdentityProofLanguage`.
- `app.integration.m6.firstContact.status.read`: pass.
  - Returned local visible state only: `knownLocalContact=false`, `notInContactsVisible=true`, no account existence/availability conclusion, no backend state names.

### Remote M6 local-only action/navigation controls

Synthetic identifier used for local setup validation: `<fresh setup account>`.

- `app.integration.m6.startChatByIdentifier.open`: pass.
  - Input: account-id identifier plus local nickname `M6 Synthetic Contact`.
  - Result: `opened=true`, `localNicknameSet=true`, `requestShellOpened=true`.
  - Privacy policy: `localSetupAndNavigationOnly=true`, `doesNotSendMessage=true`, `doesNotLoadBackendMessages=true`, `doesNotConfirmAccountAvailability=true`.
  - Follow-up conversation summary showed a new local row with title `M6 Synthetic Contact`, subtitle `Saved locally`, local/request ref shapes only.
  - Follow-up first-contact status showed `knownLocalContact=true`, `notInContactsVisible=false`, `conversationRefShape=request-local-ref`.
- `app.integration.m6.contact.nickname.set`: pass.
  - Input nickname: `M6 Renamed Synthetic`.
  - Result: `updated=true`; contact summary was deliberately omitted by the action response to avoid controller initialization during mutation.
  - Privacy policy: local contact mutation only, no peer notification, no account availability confirmation.
  - Follow-up contacts summary showed one active row titled `M6 Renamed Synthetic`, bounded safe address label `Contact code · acct-m…3730`, linked conversation present.
- `app.integration.m6.contact.hide`: pass.
  - Result: `hidden=true`; contacts/conversation-list summaries deliberately omitted by the action response to avoid controller initialization during mutation.
  - Privacy policy: local contact mutation only, no peer notification, no account availability confirmation.
  - Follow-up contacts summary returned `activeRowCount=0`, confirming hidden contacts are omitted.

## M6 product-flow coverage

### Automated/UI test coverage — pass

The Flutter widget/test pass covers:

- conversation list home screen and open-conversation navigation;
- conversation row labels, previews, ordering, and hidden/blocked omission;
- contacts rows, edit/hide/open linked conversation;
- start-chat flow saves local contact and opens request shell;
- profile share shows copyable code/link/payload and QR;
- profile share avoids login/registration/discovery wording;
- contacts entry point starts chat and duplicate code merges;
- saved request shells appear in conversation/contact rows;
- sender request shell keeps ambiguous copy after first-contact send;
- Bob inbound request surface exposes Reply/Add to contacts/Delete chat/Block;
- known local contact removes Not-in-contacts chrome;
- request reply and composer behavior;
- durable local contact/history persistence and corrupt/future-version handling.

### Remote Windows debug-surface coverage — pass

Remote Windows validation confirmed the same M6 surfaces are safely inspectable/controllable through mcp-app-inspector without hidden raw dump or send authority.

### Android ↔ Windows live product E2E — core pass after retry

A real Android/Windows live flow was completed after correcting Android's backend URI from the Windows/Tailscale DB host to the LAN-reachable DB host. The raw live captures are kept privately.

Covered live evidence:

- Windows/Alice started chat by Bob identifier through the narrow M6 debug setup path and sent a first-contact request-shell message.
- Because Bob had not yet published a reachable endpoint, that initial Alice → Bob message correctly remained in `message_request_sink` and did not create a recipient-visible thread.
- Android/Bob was relaunched against the same database via `http://relay-lan.example.invalid:3000`; backend SQL then showed Bob's endpoint.
- Android/Bob used the normal app UI to start chat by Alice identifier and send `M6 live Bob reply from Android 1549`.
- Windows/Alice then showed Bob's inbound request as a normal local conversation state: one incoming message, `inboundRequestThreadCount=1`, visible actions `Reply`, `Hide chat`, `Block`, and no account-availability conclusion.
- Windows/Alice replied; the Windows snapshot switched from a request reference to an established `dm:` conversation.
- Android/Bob received Alice's reply and its UI also switched to the established `dm:` conversation.
- Backend SQL showed the request thread became `established`, a direct conversation was created, the relationship route became `established`, and Alice's reply appeared in `ciphertext_envelope` with `incomingAcknowledged`.

Not exhaustively re-run live in this retry: every destructive/negative action permutation (`Add to contacts`, hide/delete, block, nonexistent/no-bootstrap/request-disabled/retired-like). Those remain covered by automated tests, inherited M5 live validation, and safe M6 debug-surface checks, but were not all repeated as fresh live Android/Windows permutations here.

## Inherited M5 privacy/non-enumeration

- Automated inheritance: pass for backend/shared-core/Flutter tests.
- Prior live M5 validation remains the latest full Android ↔ Windows privacy/non-enumeration evidence: `docs/validation/results/2026-05-15-m5-private-message-requests-agent-assisted.md`.
- M6-specific remote evidence preserves the same boundaries for new local setup/navigation verbs: no send, no peer notification, no account availability confirmation, no unbounded contact/message dump, no actual share payload leakage.
- Full live re-comparison of valid pending / established / allowed / hide-delete / block / nonexistent / no-bootstrap / request-disabled / retired-like states is deferred to M7 or the next validation milestone after real account creation/onboarding exists.

## Blockers / limitations

- Initial Android live validation was temporarily blocked because `adb` was not available on the default shell path; the retry used the local Android SDK `adb` path and completed the Android ↔ Windows E2E pass.
- The Windows build used for this evidence reported an M5-era build label (`m5-sync-c3237d7b3883`), despite exposing M6 debug capabilities. This is confusing but was accepted as non-blocking for M6 closeout.
- Remote docs/scripts still use M5 profile language in places. Rename/neutralize when those helpers are next touched, but do not block M6 closeout on it.
- Retired identifier state remains conceptual and is deferred to later identity/account validation.

## Closeout recommendation

Core M6-009 validation is accepted as passed for the main usable-messenger path: fast gates, safe M6 inspector exposure, bounded summaries, local-only action controls, inherited automated privacy tests, and real Android ↔ Windows first-contact/reply/established-route proof all passed.

Accepted closeout decision on 2026-05-20: the project owner agreed that, in this special case, more thorough live negative/destructive testing should move to M7 because real account creation/onboarding should make validation easier, cleaner, and more product-representative. M6 should not spend extra time repeating high-friction configured-account permutations now.

Do not call this a polished release sign-off yet. Follow-ups are explicitly deferred/non-blocking for M6:

- broader fresh live permutations for add-to-contacts, hide/delete, block, nonexistent/no-bootstrap/request-disabled/retired-like states after account creation/onboarding exists;
- rename or neutralize confusing M5-era build/profile labels when validation helpers are next touched;
- keep retired identifier behavior as a later identity/account validation topic.

## Continuation notes — live Android/Windows attempt

After the initial partial result, validation continued with real Android device access available via local Android SDK `adb` at `$HOME/Library/Android/sdk/platform-tools/adb`.

### Android reachability correction

- The first Android/Bob launch used `SIGRELAY_SPACETIMEDB_URI=http://relay-tailnet.example.invalid:3000` and showed the home screen, but backend SQL showed only Alice's Windows endpoint existed.
- Direct Android reachability probing showed:
  - `http://relay-tailnet.example.invalid:3000`: not reachable from the phone.
  - `http://relay-lan.example.invalid:3000`: reachable from the phone.
- Bob was relaunched with the LAN URI `http://relay-lan.example.invalid:3000`, after which backend SQL showed Bob's endpoint was published.

### Alice → Bob attempt before Bob endpoint existed

- Windows/Alice opened Bob by identifier and submitted a test message.
- Windows snapshot showed the local sender request shell and outgoing message with `deliveryLabel=stored for delivery`.
- Backend SQL later showed this message remained in `message_request_sink` for target Bob, not in a recipient-visible request thread, because Bob had not yet published a reachable endpoint at send time.
- Android/Bob UI showed `No conversations yet.` during this phase.

### Bob → Alice live request proof

- Android/Bob was controlled through normal UI automation with `adb input`:
  - Opened Start chat.
  - Entered Alice's account identifier.
  - Set local nickname `M6 windows Alice Live`.
  - Opened a request-shell conversation.
  - Sent `M6 live Bob reply from Android 1549`.
- Android UI after send showed:
  - a request-shell conversation from Bob to Alice
  - first-contact submission status `Stored for delivery`
  - local readable outgoing message `M6 live Bob reply from Android 1549`
- Backend showed a recipient-visible pending request thread for Bob → Alice:
  - `state = pendingRequest`
  - `visible_to_recipient = true`
  - `message_count = 1`
- Backend also showed no direct conversation and no public ciphertext envelope yet for this live pair, which is expected before Alice replies/accepts.

### Current blocker

Correction: the failed retry targeted the DB host (`relay-tailnet.example.invalid:8787`) rather than the Windows MCP host. Retrying against the Windows MCP host (`windows-tailnet.example.invalid:8787`) succeeded. Alice saw Bob's pending request, submitted a reply, and both clients/backend showed the established route.

## Follow-up — share link deep-link gap

The project owner asked whether the profile/share link was actually tested end-to-end. It was not. The validation covered generated profile/share metadata, copyable link/payload UI, QR rendering, and safe omission through debug summaries, but did not verify OS-level link handling.

Follow-up inspection found no current app deep-link registration/handler for `sigrelay://contact?...`:

- Android manifest only declares the normal launcher intent filter.
- iOS/macOS/Windows app files do not register the `sigrelay` scheme.
- The Flutter app currently depends on `qr_flutter`, but not an app-link/deep-link handling package.

Conclusion: the share link is currently a generated/copyable payload carrier, not a working app-opening/import link. Treat this as a follow-up implementation/validation gap before claiming the link itself works.


## Follow-up resolution — contact link handling

The share-link deep-link gap described above was later addressed for M6 dogfood:

- M6-010 implemented Android-supported `sigrelay://contact?...` handling into the Add contact code review/save flow.
- M6-012 implemented Windows current-user dogfood protocol-handler registration and cold-launch handling for `sigrelay://contact?...`, with final Windows link smoke passing through mcp-app-inspector evidence.
- Full production installer/uninstaller lifecycle remains deferred separately in `docs/deferred-decisions.md`.
