# M7-013 — Fix backend-backed inbound request reply establishment

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m7-013-fix-backend-backed-inbound-request-reply-establishment
- **Depends on:** M7-012
- **Unblocks:** polished post-M7 two-way E2E dogfood and M8 planning
- **Multi-Agent:** recommended
- **Created:** 2026-05-27
- **Updated:** 2026-05-28

## Why This Task Exists
M7-012 proved fresh onboarding, alias import/send, regenerate, reset/recreate, and non-oracle old/new/never alias behavior across Windows + Android. The project owner’s post-validation manual Windows app pass then triggered a real two-way conversation gap: Windows had received an inbound request message, but replying from the Windows app failed with a peer-bootstrap mismatch diagnostic.

Observed safe diagnostic shape:

```text
Send failed: Bad state: Resolved peer bootstrap bundle did not match the configured peer account.
```

This should not be treated as an M7-012 closeout blocker because the M7 privacy/onboarding matrix passed, but it is a real product/runtime bug for the “reply to received request and establish direct conversation” path under backend-backed M7 accounts.

## Scope
- Reproduce the Windows-side reply failure after receiving an Android-originated request message.
- Determine whether the mismatch is caused by:
  - Android still using a local/dev-style sender account while Windows is backend-backed;
  - backend bootstrap/relationship route state created from alias-resolution request flow;
  - client conversation/request shell carrying the wrong peer account/config;
  - stale local state from repeated validation runs; or
  - a bridge/runtime mismatch between M5 request mechanics and M7 provisioned accounts.
- Fix the narrow root cause without weakening account-control, alias privacy, or non-enumerating request behavior.
- Add automated regression coverage where feasible.
- Re-run a small live Windows ↔ Android two-way request/reply smoke.

## Out of Scope
- Broad redesign of message-request UX.
- Production multi-device/recovery/account login.
- Exhaustive destructive/privacy matrix rerun unless the fix touches privacy-sensitive request routing semantics.
- Weakening the peer-bootstrap mismatch assertion simply to hide the error.

## Evidence From Discovery
- Windows app was inspector-owned and debug integration was reachable.
- Current account summary remained healthy and redacted.
- Conversation snapshot showed one inbound request message from an Android/local-style sender label.
- Reply/send failed before a direct session could be established with the mismatch diagnostic above.
- No raw account IDs/endpoints/keys were exposed in safe summaries.

## Acceptance Criteria
- Windows can reply to an inbound request created through the current backend-backed M7 alias flow.
- The reply establishes or continues the intended relationship/session route without peer-account mismatch.
- Android receives the Windows reply in the expected conversation context.
- Sender/recipient UI remains non-oracular and avoids raw account IDs, endpoints, keys, alias lifecycle state, and backend-private details.
- Regression tests cover the mismatched/bootstrap route case or the corrected account/config construction path.
- Focused gates pass and are recorded here.

## Suggested Plan
1. Capture a fresh minimal reproduction using a clean validation DB if needed.
2. Inspect the inbound request thread/message model, local contact/request shell, and `SigrelayProtocolMessaging` config used by the Windows reply path.
3. Compare backend resolver output with expected local/peer account IDs in the request shell.
4. Patch the smallest root cause.
5. Add focused Flutter/shared-core/backend tests as appropriate.
6. Run a two-way Windows ↔ Android smoke: Android sends first request to Windows; Windows replies; Android receives reply.
7. Update board/result notes.

## Related Files / Starting Points
- `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `backend/spacetimedb/module/src/index.ts`
- `docs/validation/results/2026-05-27-m7-onboarding-deferred-privacy-partial.md`
- `project/tasks/m7-012-run-fresh-onboarding-deferred-privacy-validation.md`

## Resolution
- Fixed `SigrelayProtocolCipherService._ensureRemoteSession` so direct bootstrap validation still requires the resolved sender to be the local account, but validates the resolved recipient against the requested recipient account instead of the static configured peer.
- Fixed `ConversationController.replyToInboundRequest` so the post-reply direct conversation opens against the inbound thread requester, falling back to the configured peer only when the thread is unavailable.
- Added protocol regression coverage for replying to an Android/dynamic requester while `peerAccountId` is stale, including assertions that the bootstrap resolver is called with the actual requester and plaintext is not submitted.
- Added protocol mismatch coverage proving a bootstrap bundle for the wrong requested recipient is still rejected.
- Added widget/controller regression coverage proving reply establishment opens `dm:<local>:<requester>` rather than the stale configured peer and does not fall back to outbound first-contact submission.

## Gates
- 2026-05-28: `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` — pass
- 2026-05-28: `flutter test test/widget_test.dart` — pass
- 2026-05-28: `flutter analyze` — pass
- 2026-05-28: `git diff --check` — pass

## Live Smoke
- 2026-05-28: Windows inspector-owned debug app and Android device `<device-serial>` used against the M7 validation backend profile.
- Android imported the Windows contact link, sent `M7_013_backend_android_to_windows`, and Windows received one inbound request after opening the dynamic Android backend account shell.
- Windows submitted `M7_013_windows_reply_after_patch`; Windows snapshot showed two messages, no error, no diagnostics, inbound request thread cleared, and outgoing reply delivered to backend.
- Android received the Windows reply after relaunch/catch-up and showed it in established direct conversation context.

## Notes
Do not solve this by accepting arbitrary bootstrap bundles or suppressing the mismatch assertion. That assertion is doing useful safety work; the task is to make the peer/request state coherent.
