# M7-011 — Create M7 onboarding and deferred privacy validation suite

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager
- **Branch:** task/m7-011-create-m7-onboarding-deferred-privacy-validation-suite
- **Depends on:** M7-001, M7-003, M7-006
- **Unblocks:** M7-012
- **Multi-Agent:** optional
- **Created:** 2026-05-21
- **Updated:** 2026-05-24

## Why This Task Exists
M7 turns sigRelay from configured/dev-account dogfood into real single-device onboarding with privacy-preserving contact aliases and cleaner validation. This task owns its slice of that milestone without expanding into recovery, multi-device, global discovery, or production controller pairing.

## Scope
- Create M7 validation plan/doc and result template.
- Include fresh onboarding happy path and M6-deferred negative/destructive privacy matrix.
- Define evidence expectations for transport mode, alias sinks, reset, restart, and contact/conversation state.
- Prove message bodies are not server-observable plaintext: every outbound established-message and request-envelope path must submit only encrypted/ciphertext fields to the backend/adapter, with regression tests using unmistakable sentinel plaintext strings and asserting those strings never appear in backend-submitted payloads/loggable transport inputs.

## Out of Scope
- Phone/email/username/password login.
- Account recovery.
- Multi-device login, fanout, or sync.
- controller pairing authority.
- Production-grade local encrypted-at-rest/unlock policy unless explicitly pulled into a later task.
- Public searchable profile/directory behavior.

## Current Plan
1. Create M7 validation plan/doc and result template.
2. Include fresh onboarding happy path and M6-deferred negative/destructive privacy matrix.
3. Define evidence expectations for transport mode, alias sinks, reset, restart, and contact/conversation state.
4. Add/require ciphertext-only regression coverage for client-server message submissions: established messages, first-contact request envelopes, replies, replay/poll inputs, and any M7 provisioning-adjacent send path must show server-facing payloads contain ciphertext/encrypted envelopes plus allowed metadata only, never raw `plaintextBody` or composer text.

## Multi-Agent Plan
- **Disposition:** optional
- **Why:** Validation design benefits from review but is primarily documentation/test orchestration.
- **Suggested agents:**
  - Implementation/design agent: inspect the relevant files, propose or apply the narrow slice, and report changed files plus gates.
  - Review agent when disposition is optional/required: adversarially check privacy/security contract fit, especially oracle/status/timing leakage and authority boundaries.
- **Reconciliation:** the development manager reconciles child results, resolves conflicts, and verifies gates before reporting completion.

## Last Confirmed Checkpoint
- M6 is closed through M6-012.
- M7 collaborative redev approved this task sequence on 2026-05-21.

## Mechanically Known Successful Actions
- Existing M6 board/task state is present in `project/board.md`.
- `docs/deferred-decisions.md` contains M7-relevant deferred decisions for rich alias management and account-control signing beyond single-device.

## Confirmed Completed Work
- Task shell created from approved M7 redev plan.
- 2026-05-24: Started after M7-010 completion. The project owner approved doing M7-011 next, then returning to M7-009A redev/implementation before final M7-012 live validation.
- 2026-05-24: Added `docs/validation/m7-onboarding-deferred-privacy.md` as the M7 onboarding/deferred privacy validation runbook with stable scenario IDs `M7-ODP-01` through `M7-ODP-16`.
- 2026-05-24: Added `docs/validation/results/template-m7-onboarding-deferred-privacy.md` for M7-012/live and focused dry-run evidence capture.
- 2026-05-24: Updated validation README and M7 onboarding/reset contract to point at the new suite and explicitly distinguish transport security from backend plaintext privacy.
- 2026-05-24: Added ciphertext-only sentinel regressions covering established sends, first-contact request envelopes, alias/resolved-target request submission, request replies, HTTP bridge request bodies, adapter forwarding, and backend submit procedure schemas.

## Gate Evidence
- 2026-05-24: `cd backend/spacetimedb/module && npm run typecheck` — passed.
- 2026-05-24: `cd backend/spacetimedb/module && npm test` — passed, 44/44.
- 2026-05-24: `cd backend/spacetimedb/module && npm run build` — passed.
- 2026-05-24: `cd packages/shared_core && dart test` — passed, 34/34.
- 2026-05-24: `cd apps/flutter_app && flutter analyze` — passed.
- 2026-05-24: `cd apps/flutter_app && flutter test` — passed, 112/112.
- 2026-05-24: `cd packages/spacetimedb_adapter && npm test` — passed, 7/7.
- 2026-05-24: `git diff --check` — passed.

## Uncertain / Pending Work
- None for M7-011. Live device/database execution is intentionally owned by M7-012 after M7-009A redev/implementation.

## Exact Next Step
- Commit M7-011, then return to M7-009A for the required owner and manager replay/retry redev gate before implementing it.

## Blockers / Questions
- None for M7-011.

## Relevant Files
- `docs/validation/README.md`
- `docs/validation/m7-onboarding-deferred-privacy.md`
- `docs/validation/results/template-m7-onboarding-deferred-privacy.md`
- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `apps/flutter_app/test/protocol/sigrelay_protocol_messaging_test.dart`
- `apps/flutter_app/test/spacetimedb_http_bridge_test.dart`
- `backend/spacetimedb/module/test/m5_message_request_contract_test.mjs`
- `packages/spacetimedb_adapter/test/index.test.ts`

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
- HTTPS/WSS is necessary but not sufficient for sigRelay privacy: M7 validation must prove the server-facing message/request paths carry encrypted envelopes/ciphertext, not raw composer plaintext. Transport encryption only hides traffic from the network path; it does not hide message bodies from the backend if the client submits them as plaintext.

## Completion Criteria
- Task-specific contract or implementation is complete.
- Privacy/security semantics match M7 redev decisions.
- Relevant tests/docs are updated.
- Smallest meaningful gates pass and are recorded here.
- Board row is updated with completion status and next step.

## Handoff / Recovery Notes
- If interrupted, record exact branch/status, changed files, last passing gate, and next concrete action in this file before stopping.
