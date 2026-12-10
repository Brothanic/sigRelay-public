# M4-007 — Validate route privacy and security edge cases

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager
- **Branch:** task/m4-007-validate-route-privacy-and-security-edge-cases
- **Depends on:** M4-004, M4-005, M4-006
- **Unblocks:** M4-008
- **Created:** 2026-05-06
- **Updated:** 2026-05-08

## Why This Task Exists
- M4 is a security/privacy foundation milestone; edge-case tests are not optional decorative garnish. They are the point.
- This task validates that the implementation preserves one-checkmark ambiguity and surfaces only real security events.

## Scope
- Test blocked/revoked/request-denied routes do not return crisp public failures.
- Test old/invalid CRDH behavior follows one-checkmark ambiguity where appropriate.
- Test same-identity endpoint/private-state replacement can quietly rebootstrap for established contacts.
- Test identity-key change produces trust/safety checkpoint.
- Test public/client-readable envelope views expose no raw endpoint IDs.

## Out of Scope
- No new product UX beyond test harness-visible states.
- No broad multi-device validation beyond seams introduced in M4.

## Current Plan
1. Inventory existing protocol/backend/app tests.
2. Add focused backend and shared-core/app tests for M4 privacy/security cases.
3. Run smallest meaningful validation suite.
4. Record results and any residual limitations.

## Last Confirmed Checkpoint
- M4-001 redev confirmed the private addressing/contact bootstrap direction: CRDH, relationship routes, protocol lineage, one-checkmark send acknowledgement, pending first-contact, and CRDH-only send routing.

## Mechanically Known Successful Actions
- 2026-05-08: Started task branch from completed M4-006 (`4c78e1b`) after the project owner approved proceeding.
- 2026-05-08: Scope clarified: M4-007 should create the minimal reusable privacy/security validation harness needed for durable tests, not a broad simulation framework.
- 2026-05-08: Added backend `npm test` harness using Node's built-in test runner for M4 privacy/security contract checks.
- 2026-05-08: Harness review caught a real backend privacy bug: raw endpoint metadata was rejected only after `sigrelay_protocol_message_kind` was present. Fixed `parseProtocolEnvelopeMetadata` so raw endpoint metadata is rejected even when protocol message kind is absent.

## Confirmed Completed Work
- Task definition created from the M4-001 confirmed design.
- Added focused backend privacy contract tests for public/private table boundaries, CRDH-only submit schema, request-only first-contact receipts, raw endpoint metadata rejection, stale issued CRDH sink-ACK seams, sink ACK shape, endpoint/identity lineage seams, client CRDH metadata, and backend/client route-state enum alignment.
- Updated backend `npm test` from placeholder output to `node --test test/*.mjs`.
- Tightened raw endpoint metadata rejection so forbidden endpoint metadata is rejected before optional protocol-message-kind handling.
- Strengthened Flutter protocol messaging test expectations so outbound encrypted envelopes carry CRDH and do not include legacy raw endpoint metadata keys.

## Uncertain / Pending Work
- The new backend harness is intentionally static/source-contract based rather than a runtime SpacetimeDB integration simulator. That is enough for M4-007's privacy seam guards, but M4-008 should still perform true end-to-end runtime validation.

## Exact Next Step
- Proceed to M4-008 full end-to-end M4 private-addressing validation across actual clients/devices.

## Blockers / Questions
- None known after validation.

## Relevant Files
- `backend/spacetimedb/module/src/index.ts`
- `packages/shared_core/test/`
- `apps/flutter_app/test/`
- `project/tasks/m4-007-validate-route-privacy-and-security-edge-cases.md`

## Required Starting Context
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- M4-004, M4-005, and M4-006 task files/results

## External Lookup Policy
- `none`

## Review Notes
- Preserve backend-as-coordination-only: no plaintext, no private protocol state, no backend-owned trust decisions.
- Do not expose raw endpoint IDs in client-readable/public views.


## Completion Criteria
- Privacy edge cases have automated or clearly documented manual validation.
- Raw endpoint exposure is checked in public/client-readable views.
- Identity-key vs endpoint replacement behavior is distinguished.
- Validation commands/results are recorded.

## Validation Notes
- 2026-05-08 validation:
  - `npm run typecheck` from `backend/spacetimedb/module/`: passed.
  - `npm run build` from `backend/spacetimedb/module/`: passed; SpacetimeDB CLI still notes 2.2.0 available while current 2.1.0 builds successfully.
  - `npm test` from `backend/spacetimedb/module/`: passed, 9/9 M4 privacy contract tests.
  - `dart test` from `packages/shared_core/`: passed.
  - `flutter analyze` from `apps/flutter_app/`: passed.
  - `flutter test test/protocol/sigrelay_protocol_messaging_test.dart` from `apps/flutter_app/`: passed.
  - `git diff --check` from repo root/backend/shared-core/app paths: passed.

## Handoff / Recovery Notes
- Start by reading M4-001 confirmed decisions and this task file. Keep changes narrow enough for review and run the smallest meaningful validation before marking complete.
