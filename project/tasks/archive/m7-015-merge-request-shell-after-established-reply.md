# M7-015 — Merge sender request shell after established reply arrives

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m7-015-merge-request-shell-after-established-reply
- **Depends on:** M7-014
- **Unblocks:** sane two-way M7 dogfood UX and M8 planning
- **Multi-Agent:** optional
- **Created:** 2026-05-28
- **Updated:** 2026-05-28

## Why This Task Exists
The project owner tested Android → Windows first-contact, then replied from Windows. Android showed the outbound request message and the incoming Windows reply in two separate chats: the original request-shell conversation and the established DM.

That is not the intended product behavior. Once a reciprocal established reply arrives, the sender-side request shell should reconcile into the established direct conversation, or at minimum the conversation list should not present two separate chats for the same peer/relationship.

## Scope
- Inspect conversation-list derivation and incoming envelope replay/selection for sender request shells.
- Fix the narrow reconciliation/row-merging bug so Android does not show request-shell and established-DM rows as separate chats after reply establishment.
- Preserve non-oracular first-contact behavior before a reciprocal reply arrives.
- Add focused Flutter regression coverage.
- Run focused gates.

## Out of Scope
- Full message-request UX redesign.
- Backend route semantics redesign unless a client-side fix proves impossible.
- Full M7 privacy matrix rerun unless touched behavior requires it.

## Evidence
- User screenshots showed Android conversation list with two chats after Windows replied: one established account row containing the Windows reply and one contact-code/request-shell row containing the original Android request.
- ADB was unavailable at capture time (`adb devices` empty), so no live device XML/log pull was possible from the Mac.

## Resolution
- Added explicit sender request-shell reconciliation for contact-alias first-contact flows when an established reply arrives from the resolved backend account.
- `ConversationController` now links the local alias contact to the established account/conversation, clears the sender shell, switches the active peer to the established account, and preserves the local nickname.
- `MessagingCoordinator` can copy local outbound request-shell messages from an arbitrary sender request conversation into the established DM, not only `request:<local>:<peerAccountId>`. This handles alias-token request conversations whose eventual account ID differs.
- Added regression coverage proving a contact-alias request shell plus incoming established reply produces one chat row and opening it shows both the original Android request and Windows reply.

## Gates
- 2026-05-28: `flutter test test/widget_test.dart --plain-name 'established reply merges sender contact-alias request shell into one chat row'` — pass
- 2026-05-28: `flutter test test/widget_test.dart` — pass
- 2026-05-28: `flutter analyze` — pass
- 2026-05-28: `git diff --check` — pass

## Live Smoke
- 2026-05-28: Rebuilt and installed Android APK plus rebuilt/relaunched Windows debug app after commit `e097294`.
- Android imported the Windows contact alias link and sent a first-contact request message.
- Windows opened the Android account context and submitted an established reply.
- Android conversation view showed the original Android request and Windows reply together in the established DM.
- Android conversation list showed a single row for the contact with the Windows reply preview; the duplicate request-shell row was gone.

## 2026-05-29 Restart/Catch-up Regression Follow-up
- The project owner reproduced a durability variant: Android showed two rows after Android had been closed/reopened while Windows sent established replies — an account-backed DM row plus the saved local contact-code row.
- Root cause: the original merge path depended on transient `_senderRequestShell`; after restart, retained established replies were handled without replaying the persisted alias/contact-code request shell reconciliation.
- Fix: `ConversationController` now detects a single persisted active contact-alias request shell with local request history when an established reply arrives for a different account-backed peer, copies the request-shell messages into the established DM, links the alias contact to the account/conversation, and then opens the established conversation.
- Regression coverage added: `established reply after restart merges persisted sender contact-alias request shell`.
- Gates: focused new widget test pass; full `flutter test test/widget_test.dart` pass; `flutter analyze` pass; `git diff --check` pass.
- Live smoke: Android rebuilt/reinstalled with build label `m5-sync-fb8f84324955`; Windows rebuilt/relaunched against Tailscale backend. Android was force-stopped, Windows submitted `patch_replay_154341`, Android relaunched, and Android conversation list showed a single contact-code row with the new reply preview instead of the prior duplicate account/contact-code split.

## Acceptance Criteria
- After an established incoming reply arrives for a peer with an existing sender request shell, Android conversation list presents a single coherent chat for that peer.
- Opening the row shows both the original local request message and the incoming established reply where feasible.
- Before established reply, sender request shell behavior remains non-oracular and local-only.
- Regression test covers request-shell + established-DM reconciliation.
