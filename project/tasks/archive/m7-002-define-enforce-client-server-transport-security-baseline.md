# M7-002 — Define/enforce client-server transport security baseline

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m7-002-define-enforce-client-server-transport-security-baseline
- **Depends on:** M7-001
- **Unblocks:** M7 backend/client work
- **Multi-Agent:** optional
- **Created:** 2026-05-21
- **Updated:** 2026-05-23

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Define allowed backend URL schemes by build/config mode.
- Require HTTPS/WSS outside explicit local/dev setups.
- Make local plaintext HTTP/WS visibly dev-only and update validation recording expectations.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Define allowed backend URL schemes by build/config mode.
2. Require HTTPS/WSS outside explicit local/dev setups.
3. Make local plaintext HTTP/WS visibly dev-only and update validation recording expectations.

## Multi-Agent Plan
- **Disposition:** not used
- **Why:** Security-sensitive but narrow. Main-session implementation plus targeted tests/docs were sufficient.
- **Reconciliation:** the development manager inspected current runtime/config surfaces, implemented the narrow enforcement, and verified gates.

## Last Confirmed Checkpoint
- 2026-05-23: Added `docs/m7-transport-security-baseline.md`.
- Flutter HTTP bridge now validates backend URI schemes: HTTPS allowed; loopback HTTP allowed; private/LAN/Tailscale HTTP requires explicit `SIGRELAY_ALLOW_PLAINTEXT_DEV_TRANSPORT=true`; public/non-local HTTP is rejected.
- TypeScript SpacetimeDB adapter now validates WS/HTTP schemes similarly, using `allowPlaintextDevTransport` for private/LAN/Tailscale plaintext dev endpoints.
- Existing validation launch scripts were updated to pass the explicit plaintext-dev define because current dogfood uses LAN/Tailscale plaintext HTTP.
- `apps/flutter_app/README.md` documents the new explicit dev flag.
- Gates passed on 2026-05-23: `dart format`, `npm --prefix packages/spacetimedb_adapter test`, `npm --prefix packages/spacetimedb_adapter run typecheck`, targeted `flutter test test/spacetimedb_http_bridge_test.dart`, full `flutter analyze`, full `flutter test`, and `git diff --check`.
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- M7-001/M7-003/M7-004 contracts are complete and linked.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- Added `docs/m7-transport-security-baseline.md`.
- Added Dart validation helper and Flutter bridge enforcement.
- Added TypeScript adapter validation helper and constructor enforcement.
- Added Flutter and TypeScript tests for HTTPS/WSS, loopback plaintext, explicit dev private/Tailscale plaintext, and public plaintext rejection.
- Updated validation launch scripts and app README.
- Linked the baseline doc from M7 contract docs.
- Updated board status for M7-002 and made M7-005 ready.

## Uncertain / Pending Work
- M7-005 must preserve this policy when adding provisioning endpoints.
- M7-011/M7-012 should record plaintext dev validation evidence explicitly when used.
- Future release hardening may decide to refuse all plaintext in release builds, including loopback; this is intentionally deferred.

## Exact Next Step
- Start M7-005 backend account provisioning and default alias implementation using M7-002/M7-003/M7-004 contracts.

## Blockers / Questions
- No blockers.
- Decision resolved: loopback plaintext remains accepted for local tests; private/LAN/Tailscale plaintext is dev-only and requires explicit opt-in; public/non-local plaintext is rejected.

## Relevant Files
- `docs/m7-transport-security-baseline.md`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `apps/flutter_app/lib/src/conversation/conversation_controller.dart`
- `apps/flutter_app/test/spacetimedb_http_bridge_test.dart`
- `packages/spacetimedb_adapter/src/index.ts`
- `packages/spacetimedb_adapter/test/index.test.ts`
- `apps/flutter_app/README.md`
- `scripts/run-m*.sh`
- `scripts/run-m*.ps1`

## Required Starting Context
- `project/board.md`
- `docs/deferred-decisions.md`
- `docs/identifier-privacy-model.md`
- `docs/contact-share-links.md`

## External Lookup Policy
- `official-docs-only` for framework/library APIs.
- `none` for product/privacy decisions unless the project owner explicitly asks for research.

## Review Notes
M7 redev agreed the milestone shape:
- generated single-device accounts only; no phone/email/username/password/recovery/multi-device login;
- one provisioning operation creates account, current device/endpoint, request-inbox material, default alias, and local current-account state shape;
- shared contact codes/links/QRs use opaque generated contact aliases, not raw account IDs;
- alias import is local-only; alias resolution happens at send time and returns a target rather than a status/verdict;
- inactive/unknown aliases fall through to the same generic sink behavior as nonexistent/unavailable/private-denial targets;
- Reset local account is local-only and leaves account-local state equivalent to a fresh install;
- Regenerate contact code creates a new default alias and old aliases stop resolving without notifying senders;
- profile/display labels are local-only unless explicitly included in a shared payload;
- client-server transport should require HTTPS/WSS outside explicit local/dev mode.

M7-002 adds:
- app-layer E2E/request-envelope encryption remains required even with HTTPS/WSS;
- production/non-local transport should be HTTPS/WSS;
- plaintext HTTP/WS is dev-only, visible, and rejected for public/non-local endpoints;
- current LAN/Tailscale validation must opt into plaintext explicitly.

## Completion Criteria
- Task-specific contract or implementation is complete.
- Privacy/security semantics match M7 redev decisions.
- Relevant tests/docs are updated.
- Smallest meaningful gates pass and are recorded here.
- Board row is updated with completion status and next step.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.
