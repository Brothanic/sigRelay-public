# M7.5-001 — Behavior-preserving refactor interlude before next milestone

## Status
done

## Current Phase
Closed 2026-06-01 after final manager review and broad gates.

Started 2026-06-01 after M7-017 closeout. The project owner and the development manager agreed to keep
M7.5-001 as the umbrella task and use narrow internal refactor slices rather
than creating separate board tasks for investigation, planning, acting, and
review. Review pressure should participate before slice selection is locked,
then again after implementation for risky slices.

Initial workflow:
1. Run reconnaissance against the recent M7 bug-heavy areas and current test
   coverage.
2. Run skeptical/adversarial review of the proposed slice plan before product
   code changes.
3. Record the selected slices here with behavior-preservation notes and gates.
4. Implement one slice at a time with separate commits.

## Reconnaissance / Review Notes
Completed 2026-06-01 with two read-only planning agents plus the development manager inspection.

Main conclusions:
- Do not treat "split `ConversationController`" as one slice. It is too broad:
  initialization, sending, contact state, row derivation, inbound request refresh,
  peer selection, retained replay, and reconciliation are intertwined.
- Do not combine alias/contact import cleanup with established-reply or
  restart/catch-up reconciliation. The latter depends on persisted request-shell
  detection and recent M7 regressions.
- Do not combine retained-envelope/readable-history dedupe with UI/controller
  cleanup. That is a shared-core privacy/durability boundary.
- Debug/validation cleanup remains security-adjacent: no new verbs, no broader
  exports, no generic forwarding, and no weakening debug/release gates.

Stop and return to the project owner and the development manager redev if a slice needs to decide rich alias
relationship semantics, changes sender-visible old/new/never alias status,
widens debug powers, relaxes bootstrap mismatch checks, or requires weakening
M7 regression assertions.

## Selected Slice Plan

### Slice A — Local Contact / Request-Shell Helper Extraction
Status: complete, committed in `c4831e1`.

Likely files/functions:
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `openLocalStartChatByIdentifierForDebugIntegration`
- `startChatByIdentifier`
- `openContactConversation`
- `_localContactIdForIdentifier`
- `_requestConversationRefFor`

Behavior that must remain identical:
- contact alias import/save opens a local request shell without backend lookup;
- duplicate contact-code import preserves existing nickname/conversation where
  current behavior does so;
- active-state restoration, request conversation refs, linked-account handling,
  and safe labels do not change;
- debug local-open does not initialize runtime or trigger backend setup.

Characterization before refactor:
- existing widget coverage for duplicate contact-code merge and saved request
  shells;
- add/confirm a direct controller test for debug local-open preserving existing
  nickname/conversation and not initializing/loading backend.

Gates:
- focused `flutter test test/widget_test.dart --plain-name ...` tests for the
  characterization;
- `flutter test test/widget_test.dart`;
- `flutter analyze`;
- `git diff --check`.

Risk: low-medium. No backend/protocol/replay/reconciliation edits allowed.

Actual outcome:
- added direct controller characterization that debug local-open preserves an
  existing alias request shell and does not initialize runtime;
- extracted the duplicated local contact/request-shell upsert path shared by
  `openLocalStartChatByIdentifierForDebugIntegration` and `startChatByIdentifier`
  into a private helper/result type;
- deliberately did not touch `openContactConversation`, established-reply
  reconciliation, retained replay, shared-core storage, backend/protocol logic,
  or debug integration powers.

Validation:
- passed `flutter test test/widget_test.dart --plain-name 'debug local-open preserves existing request shell without initialization'`
- passed focused widget tests for 64-char alias save, duplicate contact-code
  merge, debug local-open, and saved request-shell rows;
- passed `flutter test test/widget_test.dart`;
- passed `flutter analyze`;
- passed `git diff --check`.

### Slice B — Conversation-List Row Derivation / Merge Helper
Status: complete, committed in `90d56bb`.

Behavior to preserve: row precedence, hidden/blocked omission, local shell versus
established DM dedupe, inbound request row display, and sender-shell copy.

Add missing focused row-order/precedence coverage before extraction. Full widget
suite and analyzer required.

Actual outcome:
- added focused characterization for a competing local request shell,
  established DM, and newer inbound request for the same account;
- extracted row set/upsert/sort mechanics into a private
  `_ConversationListRowsBuilder`;
- kept async data gathering, label selection, visibility checks, contact state,
  request-thread filtering, and established/replay/reconciliation behavior in
  `ConversationController`.

Validation:
- passed focused row/M7 regression tests for list row derivation, row precedence,
  saved request shells, established reply merge, and restart merge;
- passed `flutter test test/widget_test.dart`;
- passed `flutter analyze`;
- passed `git diff --check`.

### Slice C — Alias Request-Shell Reconciliation Helper
Status: complete, committed in `c44fc99`.

Behavior to preserve: alias request shell folds into established account DM,
original local outbound request carries forward, and persisted post-restart
shell merges only when exactly one candidate exists.

Add ambiguous persisted alias-shell candidate coverage before refactor. Requires
focused M7 regression tests, relevant shared-core tests, full widget suite,
analyzer, and likely Android-Windows live smoke if implementation touches
establishment/catch-up paths.

Actual outcome:
- ran a read-only pre-implementation review and followed its minimal same-file
  helper recommendation;
- added ambiguous persisted alias request-shell characterization to prove the app
  does not guess when more than one persisted alias shell could match an
  established reply;
- extracted alias-shell candidate selection, contact linking, and coordinator
  copy/link work into `_AliasRequestShellEstablishedPeerReconciler`;
- kept `_selectEstablishedConversationForEnvelope`, controller peer/conversation
  state, labels, refreshes, notifications, poller timing, and shared-core
  retained-envelope behavior unchanged.

Validation:
- passed focused widget tests for in-memory alias merge, restart persisted alias
  merge, and ambiguous persisted alias non-guessing;
- passed focused shared-core confidence tests for sender-shell history carry
  forward and retained replay/dedupe behavior;
- passed `flutter test test/widget_test.dart`;
- passed `dart test` in `packages/shared_core`;
- passed `flutter analyze`;
- passed `git diff --check`.

Live smoke: not required for this helper-only extraction because no coordinator
rehydration, transport/poller behavior, persistence schema, startup/catch-up
ordering, or intentional behavior change was touched.

### Slice D — Retained Envelope / Readable-History Dedupe Boundary
Status: tests/docs-only complete; implementation deferred.

Keep inside shared core. Preserve no-duplicate decrypt/history behavior,
server-id reconciliation, self-sent replay status, and request-shell copy into
established DMs. Requires shared-core tests and adversarial review after
implementation.

Review outcome:
- completed two read-only review passes on 2026-06-01;
- both reviews agreed no broad "dedupe boundary" abstraction should be created
  now;
- a tiny same-file extraction in `MessagingCoordinator.rehydrateRetainedEnvelope`
  could be safe only after extra characterization, but expected payoff is low
  relative to the privacy/durability risk;
- current recommendation is to defer implementation and treat Slice D as a
  tests/docs-only follow-up unless the project owner and the development manager explicitly reopen it.

Behavior invariants identified:
- retained replay checks existing local readable history before decrypting;
- existing retained messages match only inside `envelope.conversationId`, by
  `clientMessageId` first, then non-null `serverMessageId`;
- existing inbound retained replay does not overwrite inbound local status from
  the envelope;
- existing self-sent retained replay may update local status from
  `envelope.deliveryState`;
- missing inbound retained replay decrypts once, creates/uses the established
  conversation, stores one inbound readable message, and marks it
  `incomingAcknowledged`;
- missing self-sent retained replay remains outbound readable history and uses
  the envelope delivery state;
- sender request-shell messages are copied, not moved, into established
  conversations;
- request-shell copy is skipped when the target conversation id starts with
  `request:`;
- `_storeMessage` continues to dedupe only by `clientMessageId` within the target
  conversation thread and keeps messages sorted by `createdAt`;
- server retained ciphertext is catch-up input only, not readable-history truth;
  local readable history remains device-local plaintext.

Recommended characterization before any future Slice D implementation:
- existing self-sent retained replay updates outbound status without decrypting
  or duplicating — covered 2026-06-01;
- existing retained replay matches by `serverMessageId` when `clientMessageId`
  differs — covered 2026-06-01;
- duplicate retained established reply still copies sender request-shell history
  into the established conversation without decrypting — covered 2026-06-01;
- file-backed restart through poller + coordinator, not only direct
  `rehydrateRetainedEnvelope`;
- poller cursor/ack failure edge should be pinned or deliberately deferred if
  nearby catch-up behavior is touched.

Tests/docs-only outcome:
- added shared-core characterization for self-sent retained duplicate replay:
  existing outbound readable history updates from submitted to backend-delivered
  without decrypting or duplicating;
- added shared-core characterization for duplicate matching by non-null
  `serverMessageId` when the retained envelope's `clientMessageId` differs,
  while preserving conversation scoping;
- added shared-core characterization that a duplicate retained established reply
  still copies sender request-shell history into the established conversation
  without decrypting the duplicate envelope;
- made no product-code changes in the retained replay, storage, poller,
  transport, protocol, or app startup/catch-up paths.

Mandatory gates if reopened:
- focused new shared-core characterization tests;
- `dart test` in `packages/shared_core`;
- focused Flutter retained replay/poller tests;
- `flutter test test/widget_test.dart`;
- `flutter analyze`;
- `git diff --check`;
- adversarial read-only review after implementation.

Live smoke is required only if a future implementation touches poller
cursor/ack behavior, startup ordering, file store schema/upsert semantics,
transport bridge decoding, protocol decrypt behavior, or catch-up timing.

### Slice E — Debug Integration Registry / Summary Shaping
Status: complete.

Only extract formatting/registry/summary helpers if it reduces future ambiguity.
No new debug powers, no broader output, no changed release/token/confirmation
gates. Requires `test/debug/debug_integration_test.dart` and analyzer.

Review outcome:
- read-only review agreed Slice E was optional and skippable, with only one
  safe worthwhile seam;
- no app-bootstrap summary shaping, IPC, typed request parsing, method switch,
  draft behavior, or provider wiring should be touched.

Actual outcome:
- replaced the duplicated allowed-method/capability list in
  `debug_integration.dart` with one private ordered capability list used by both
  allowlist checks and `status.read`;
- collapsed identical M6/M7 summary provider wrappers into one private
  `_readSummary` helper;
- added explicit test coverage that `status.read` capabilities remain ordered
  and unique;
- did not add debug verbs, generic forwarding, broader export, provider-defined
  capabilities, or any release/token/confirmation gate changes.

Validation:
- passed `flutter test test/debug/debug_integration_test.dart`;
- passed `flutter analyze`;
- passed `git diff --check`.

## Context
The next product milestone is expected to be larger than recent M7 follow-up fixes. Before starting it, sigRelay needs a deliberate maintenance/refactor interlude to reduce accumulated complexity without changing product behavior.

This is risky if treated as a broad cleanup. The goal is not to remodel the whole app because the code looked at us funny. The goal is narrow, behavior-preserving slices with characterization tests, gates, and review pressure.

M7-017 has run, so recent manual dogfood findings are now converted into automated regressions, live-validation checklist coverage, environment/runbook notes, or deferred design entries where appropriate. That gives this refactor interlude better safety rails.

## Governing Rule
No intentional product/protocol behavior changes.

Every refactor slice must state:
- what seam is being changed;
- what observable behavior must remain identical;
- what tests/checks characterize that behavior before the change;
- what gates prove the slice did not regress behavior;
- whether a reviewer/adversarial agent is needed for that slice.

## Process
For each narrow refactor slice:

1. Define the intended seam/change.
2. Identify behavior that must stay identical.
3. Add or confirm characterization coverage first.
4. Implement only that slice.
5. Run relevant gates.
6. Use review pressure proportional to risk:
   - main-session inspection is enough for tiny mechanical moves;
   - one review agent for moderate-risk extraction/cleanup;
   - adversarial review agent for risky messaging/privacy/state-machine areas.
7. Commit the slice separately after verification.

## Candidate Refactor Areas
Prioritize areas where complexity is already causing bugs or slowing validation:

- `ConversationController` responsibility split.
- Contact alias / contact import / request-shell reconciliation helpers.
- Established reply merge and restart/catch-up reconciliation paths.
- Retained-envelope replay handling and local readable-history dedupe boundaries.
- Validation/debug-only integration boundaries, especially where product behavior and dogfood controls are close together.
- Documentation/runbook cleanup after M7 validation, only where it reduces future ambiguity.

## Required Precondition
- Complete: M7-017 triaged recent manual dogfood findings and added/updated low-cost automated or live-checklist coverage where appropriate.

## Suggested Gates
Run the smallest meaningful gate for each slice, and broader gates for risky slices:

- `flutter test test/widget_test.dart`
- `flutter analyze`
- relevant shared-core/backend tests when touched
- `git diff --check`
- Android ↔ Windows live smoke only for slices touching messaging establishment, replay/catch-up, alias import/resolution, or debug validation boundaries

## Non-goals
- No rich identifier-management redesign in this task.
- No new messaging features.
- No protocol semantics changes hidden as cleanup.
- No broad formatting-only mega-commit mixed with logic movement.
- No expanding mcp-app-inspector or debug control powers unless spun out as a separate reviewed task.

## Acceptance Criteria
- M7.5 refactor plan is broken into narrow slice tasks or explicitly scoped commits.
- Each slice has behavior-preservation notes and gates.
- Risky slices receive review/adversarial pressure before commit.
- Repo remains green after each slice.
- Any discovered behavior ambiguity is converted into a design note or follow-up task instead of being silently decided during refactor.

## Closeout
Completed slices:
- Slice A: local contact/request-shell helper extraction, committed `c4831e1`;
- Slice B: conversation-list row builder extraction, committed `90d56bb`;
- Slice C: alias request-shell established-peer reconciler extraction, committed
  `c44fc99`;
- Slice D: retained replay review plus tests/docs-only characterization, review
  committed `f774f9d` and characterization committed `1af48c5`; retained replay
  implementation remains deferred;
- Slice E: tiny debug integration capability/summary cleanup, committed
  `9b53627`.

Final manager review:
- task file and board state match the implemented slices;
- no product/protocol behavior changes were intentionally introduced;
- no live Android-Windows smoke is required for closeout because the completed
  post-Slice-C work did not touch messaging establishment, retained replay
  implementation, poller/transport behavior, persistence schema, app startup, or
  catch-up timing;
- future retained replay implementation should still follow the Slice D
  reopened gates and review notes above.

Final gates:
- passed `dart test` in `packages/shared_core`;
- passed `flutter test test/widget_test.dart`;
- passed `flutter analyze`;
- passed `git diff --check`.
