# M3-004 — Add account/device continuity seams for delayed catch-up

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager
- **Branch:** task/m3-004-add-account-device-continuity-seams-for-delayed-catch-up
- **Depends on:** M2-008, M3-001, M3-003
- **Unblocks:** M3-007
- **Created:** 2026-04-30
- **Updated:** 2026-05-01

## Why This Task Exists
- M2 intentionally delivered a single-device-per-account validation slice.
- M3 needs a more realistic continuity seam for delayed catch-up and future multi-device evolution without pretending that full device fanout or device-management UX already exists.

## Scope
- Tighten account/endpoint continuity behavior in the current messaging slice so delayed reconnect and later device realism have a cleaner foundation.
- Preserve opaque endpoint handles and avoid exposing public device inventory or backend-trusted private device state.
- Clarify any shared-core/backend/app assumptions that currently hardcode the narrow M2 validation shape too aggressively.
- Record the remaining limits honestly if full multi-device behavior stays out of scope.

## Out of Scope
- Full multi-device send fanout and synchronization.
- Public device management UX.
- Reworking the first-contact privacy gate or broad anti-enumeration policy.
- Server-side ownership of private session state.

## Current Plan
1. Identify where the current slice assumes exactly one active device too rigidly.
2. Add the minimum continuity seams needed for realistic delayed catch-up and future device expansion.
3. Document the exact line between "cleaner seam" and "actual multi-device support."

## Last Confirmed Checkpoint
- M2-001 and M2-008 explicitly framed the implemented path as single-device, 1-to-1, and intentionally narrow.
- `docs/deferred-decisions.md` already records opaque endpoint handles as the product-visible seam instead of concrete protocol device IDs.
- M3 should improve realism here without implying that the later privacy/message-request/device-management questions are settled.
- The project owner and the development manager redev direction approved on 2026-04-30: M3-004 should keep the current product model as one current endpoint per account, make account-vs-endpoint continuity explicit, and document endpoint replacement without private-state transfer as a continuity break rather than pretending to provide full multi-device support.
- ReDev correction: the raw endpoint ID is still a stable device-ish metadata handle even if opaque. The intended long-term privacy direction is that only the server sees raw endpoints; clients should target accounts/contacts or sender-scoped virtual handles instead of learning stable raw endpoint IDs. M3-004 should document the current exposure as privacy debt and avoid worsening it.

## Suggested Starting Direction
- Treat this as seam-hardening, not as a stealth multi-device feature.
- Keep account-facing identity stable while preserving device-scoped protocol truth under the hood.
- Stop and write down any privacy-boundary conflict instead of papering it over.
- Implementation should preserve a single-current-endpoint backend seam for M3. Future work may add secure device enrollment, private-state transfer, encrypted backup/restore, client-hidden raw endpoint routing, sender-scoped virtual endpoint handles, or multi-endpoint fanout, but those are not part of this task.

## Exact Next Step
- Audit the current account/endpoint assumptions across shared core, adapter, backend, and Flutter runtime to find the narrowest continuity seam that improves delayed catch-up realism without expanding claimed scope.

## Relevant Files
- `packages/shared_core/`
- `packages/spacetimedb_adapter/`
- `backend/spacetimedb/`
- `docs/deferred-decisions.md`
- `docs/architecture.md`
- `project/tasks/m2-001-define-milestone-2-signal-protocol-foundation.md`
- `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`

## Completion Criteria
- The messaging slice no longer relies on unnecessary single-device assumptions where a cleaner delayed-catch-up seam is feasible.
- Opaque endpoint/account boundaries remain intact and privacy-consistent.
- The resulting docs/task notes clearly state that this is groundwork for future multi-device work, not full multi-device completion.

## Completion Notes
- Preserved the M3 product scope as one current backend-visible endpoint per account.
- Made account continuity vs endpoint/private-state continuity explicit across architecture, privacy, backend, and shared-core protocol notes.
- Documented raw client-visible `endpointId` exposure as known M3 privacy debt rather than a settled long-term product addressing model.
- Added protocol messaging coverage for same-endpoint session reuse and endpoint-replacement session re-establishment.
- Validation: `dart test` in `packages/shared_core`, `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` in `apps/flutter_app`, and `git diff --check`.
