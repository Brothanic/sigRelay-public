# M1-009 — Create a Dart bridge for the milestone-1 SpacetimeDB adapter path

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m1-009-dart-bridge-for-adapter-path
- **Depends on:** M1-004, M1-005, M1-006, M1-007
- **Unblocks:** M1-008
- **Created:** 2026-04-18
- **Updated:** 2026-04-18

## Why This Task Exists
- Milestone 1 already had a real shared-core slice, backend slice, and TypeScript adapter seam, but Flutter still depended on an explicit local demo transport.
- Without a Dart-side bridge, `M1-008` could not exercise a more honest end-to-end milestone path.
- This task exists to close that integration gap without pretending there is already a production-grade cross-language runtime story.

## Scope
- Define the thinnest practical Dart-side bridge that lets `apps/flutter_app/` drive the milestone-1 messaging path through real backend-facing plumbing.
- Keep the bridge tightly scoped to M1 direct-conversation create/load, ciphertext send/ack, incoming updates, and the Flutter wiring actually supported by the chosen path.
- Document the exact runtime and verification limits that remain after the bridge exists.

## Out of Scope
- Re-architecting the repo around a permanent cross-language bridge.
- Pretending the TypeScript adapter package can be imported directly into Dart.
- Broad protocol/session redesign.
- Production hardening, auth hardening, or polished multi-platform packaging.

## Chosen Bridge Shape
- Chosen path: **(A) direct Dart-native client/path against the same backend contract**
- Concrete mechanism:
  - documented SpacetimeDB HTTP procedure calls for `ensureDirectConversation`, `submitCiphertextEnvelope`, and `markMessageReceivedLocally`
  - documented SpacetimeDB HTTP SQL queries for reading the canonical backend rows back into shared-core-facing Dart shapes
  - polling for incoming ciphertext updates instead of pretending there is already a generated Dart realtime client

## Why This Path Was Chosen
- The repo does not contain a generated Dart SpacetimeDB client.
- The repo does not contain a justified runtime wrapper that would make the TypeScript adapter package directly callable from Flutter.
- SpacetimeDB’s documented HTTP API gives Dart a real milestone path without inventing a fake Dart↔TypeScript import story.
- For M1, HTTP calls plus SQL polling is thinner and more honest than building a Node sidecar or performative cross-language bridge.

## Last Confirmed Checkpoint
- `M1-004` implemented the shared-core messaging slice.
- `M1-005` implemented the backend coordination slice in `backend/spacetimedb/module/`.
- `M1-006` implemented the TypeScript adapter seam in `packages/spacetimedb_adapter/`.
- `M1-007` implemented the Flutter conversation shell, but it still depended on explicit local demo services rather than a live bridge.

## Mechanically Known Successful Actions
- Implemented the Flutter-side HTTP bridge files.
- Updated the Flutter controller/entrypoint/runtime selection wiring.
- Updated the Flutter README.
- Updated this task file and `project/board.md`.

## Confirmed Completed Work
- Added `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart` with:
  - `SpacetimeHttpMessagingTransport`
  - SQL-response decoding helpers for the narrow M1 row shapes
  - `SpacetimeIncomingEnvelopePoller`
- Added `apps/flutter_app/lib/src/local/milestone_local_services.dart` with honest local-only support services for:
  - in-memory readable history
  - the existing milestone base64 placeholder cipher boundary
- Updated `ConversationController` so the app can run in:
  - default demo mode
  - optional `spacetimedb-http` mode selected through Dart defines
- Updated `main.dart` so runtime choice is driven by configuration instead of hardcoded demo-only boot.
- Updated the conversation banner text so the app states which path is actually running.

## Boundary Check
- Flutter remains presentation/runtime glue.
- Shared-core remains the application brain through `MessagingCoordinator`.
- The new Dart bridge owns transport/configuration/polling only.
- No business logic was moved into Flutter widgets or the transport layer.
- No plaintext handling was moved onto the backend.

## Honest Limits / Deferred Work
- This bridge is **not** a literal wrapper around `packages/spacetimedb_adapter/`.
- Incoming updates currently use **polling** against the SQL HTTP endpoint, not a true realtime WebSocket subscription client.
- The Flutter-local readable-history store remains **in-memory** in this slice, so restart-time local history persistence is still limited.
- The bridge assumes the documented HTTP SQL response format and M1 row shapes, but it was not exercised against a live server in this sandboxed run.
- Large `u64` IDs beyond JSON-safe integer range remain a known long-term limitation of the HTTP JSON path; that risk was not expanded here because milestone-1 traffic is tiny.

## Verification
Actually run:
- `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format lib test`
- `git diff --check`

Attempted but blocked by local tool/runtime limits:
- `flutter analyze` failed immediately because the Flutter wrapper attempted to write `/opt/homebrew/share/flutter/bin/cache/engine.stamp`, which is not writable in this sandbox.
- `flutter test` failed for the same Flutter SDK cache write reason.
- any live run against a local or remote SpacetimeDB instance from this coding agent sandbox

What the completed checks verify:
- the edited Flutter Dart files were formatted successfully
- the diff does not contain whitespace or patch-format issues

What was not verified:
- live HTTP procedure-call compatibility against the running backend
- live SQL response decoding against a real SpacetimeDB instance
- full Flutter runtime behavior in `spacetimedb-http` mode

## Exact Next Step
- Hand the new bridge-capable Flutter app to `M1-008` so milestone validation can test the real runtime path on a normal local machine/terminal.

## Relevant Files
- `apps/flutter_app/lib/main.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/lib/src/conversation/conversation_screen.dart`
- `apps/flutter_app/lib/src/local/milestone_local_services.dart`
- `apps/flutter_app/README.md`
- `project/board.md`

## Review Notes
- Do not overclaim this bridge. It is a milestone path, not a durable final transport architecture.
- The implementation is honest about what it is: a Dart-native path against the same backend contract, not a disguised TypeScript adapter embed.

## Completion Criteria
- Flutter no longer relies solely on the local demo seam for the milestone-1 message path.
- The chosen bridge path is implemented and documented honestly.
- The remaining gap between M1 implementation and M1 validation is materially reduced.

## Handoff / Recovery Notes
- The default app runtime is still demo mode.
- Enable the real bridge with Dart defines documented in `apps/flutter_app/README.md`.
- `M1-008` should validate the bridge in a normal terminal/runtime and record any SpacetimeDB HTTP response-shape adjustments that are required in practice.
