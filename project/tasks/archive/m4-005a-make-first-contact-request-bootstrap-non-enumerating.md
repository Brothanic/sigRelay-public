# M4-005A — Make first-contact request bootstrap non-enumerating

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m4-005a-make-first-contact-request-bootstrap-non-enumerating
- **Depends on:** M4-005
- **Unblocks:** M4-006, M4-007, M4-008
- **Created:** 2026-05-08
- **Updated:** 2026-05-08

## Why This Task Exists
- M4 is explicitly about private addressing and contact bootstrap, not merely hiding endpoint IDs after a relationship already exists.
- The M4-005 review found that `startDirectMessageRequestBootstrap` is a real known-recipient bootstrap seam: missing/nonexistent recipients or recipients without endpoint/bootstrap material can still fail distinctly.
- The project owner confirmed this must be closed as part of M4 because first contact must not reveal account existence, endpoint/bootstrap availability, block state, or request policy.

## Scope
- Redesign or split first-contact request initiation so external behavior is non-enumerating.
- Preserve the M4-005 pending route + first reciprocal reply establishment semantics.
- Ensure nonexistent, unavailable, blocked/revoked, request-disabled, and temporarily missing-bootstrap cases do not produce crisp externally distinguishable failures for untrusted first contact.
- Keep raw endpoint IDs private and out of client-readable/public views.
- Record exactly what is truly indistinguishable in M4 and what remains future production abuse/spam policy.

## Out of Scope
- No polished message-request inbox UX.
- No global contact discovery/address book privacy system.
- No delivery/read receipts.
- No full production spam/abuse controls beyond the backend/API seam needed for M4 privacy claims.

## Current Plan
1. Inspect `startDirectMessageRequestBootstrap` and the M4-003/M4-005 anti-enumeration notes.
2. Design a dead-letter/sink request path that looks identical from Alice's perspective to a real pending first-contact request.
3. Decide the narrow API shape for first-contact submission/bootstrap that can return indistinguishable accepted/pending behavior where needed.
4. Implement the smallest backend slice that avoids existence/bootstrap/policy oracle behavior for untrusted first contact.
5. Add or document validation for nonexistent recipient, missing endpoint/bootstrap material, blocked/revoked/policy-denied, and valid pending request cases.
6. Update M4-006/M4-007 handoff notes with the final API semantics.

## Last Confirmed Checkpoint
- 2026-05-08: Manager review found the first sink/dead-letter draft unsafe because sink bootstrap returned random opaque key/signature material that real libsignal clients could reject, creating a client-side oracle.
- 2026-05-08: Repaired the slice by changing `startDirectMessageRequestBootstrap` to return an indistinguishable `FirstContactRequestReceipt` with no bootstrap key material/CRDH; established/authorized encryption bootstrap remains in `resolveDirectMessageBootstrap`.

## Mechanically Known Successful Actions
- 2026-05-08: Follow-up task created from the project owner review feedback before starting M4-006.
- 2026-05-08: The owner confirmed that the sender-visible response must be indistinguishable for real and sink request paths.
- 2026-05-08: the development manager started the task branch from completed M4-005 and marked M4-005A in-progress for a coding-agent implementation handoff.
- 2026-05-08: Added private `firstContactRequestSink` state for sender/target first-contact attempts that must not create or expose real account/route state.
- 2026-05-08: Added private `firstContactSinkCiphertext` custody state so sink CRDH sends receive a server-accepted one-checkmark-style acknowledgement without inserting deliverable public ciphertext for the target.
- 2026-05-08: Initial sink-bootstrap approach returned pending-shaped fake bootstrap material, but manager review rejected it because random opaque material is not libsignal-valid and would move enumeration to client-side parse/encrypt failure.
- 2026-05-08: Repaired `startDirectMessageRequestBootstrap` as a request-only receipt API: real pending, sink/dead-letter, blocked/revoked/local-reset/local-deleted/non-permitted, missing endpoint/bootstrap, and nonexistent target cases all return a pending-shaped `FirstContactRequestReceipt` with no bootstrap material to parse or encrypt against.
- 2026-05-08: Preserved real pending relationship-route creation for reachable recipients, while established/authorized encryption bootstrap remains in `resolveDirectMessageBootstrap`.
- 2026-05-08: `npm run typecheck` passed from `backend/spacetimedb/module/`.
- 2026-05-08: `npm run build` passed from `backend/spacetimedb/module/`; local SpacetimeDB CLI again reported 2.2.0 available while building successfully on current 2.1.0.
- 2026-05-08: `npm test` from `backend/spacetimedb/module/` reported `No backend module tests are configured yet`.
- 2026-05-08: `git diff --check` passed from repo root.
- 2026-05-08: the development manager review confirmed the fake-material caveat was real: native libsignal bridge decodes identity/signed-prekey/kyber key material and would reject random sink material before encryption, so removing sink bootstrap material is the safer repair.
- 2026-05-08: the development manager reran backend `npm run typecheck`, `npm run build`, placeholder `npm test`, and repo `git diff --check`; all available gates passed.
- 2026-05-08: Implemented stale previously-issued CRDH sink/dead-letter acknowledgement semantics: sender-owned CRDHs whose contact handle or relationship route state is blocked/revoked/local-reset/local-deleted/non-sendable are accepted into private sink custody and return the existing one-checkmark/server-accepted ACK shape instead of a crisp route-unavailable error.
- 2026-05-08: Manager audit found the first stale-CRDH patch over-sinked endpoint/protocol-lineage continuity failures. Tightened it so endpoint replacement, lineage rotation, and potential identity-key/security events are not silently dead-lettered; they fall through to the existing unavailable/rebootstrap/safety-checkpoint seam.
- 2026-05-08: Manager review caught that private sink ACKs reused a separate auto-increment `serverMessageId` namespace that could collide with public retained envelope IDs during local reconciliation. Sink ACKs now return a disjoint high-range synthetic serverMessageId while keeping sink custody private.

## Confirmed Completed Work
- Task created and inserted into the M4 sequence before client/shared-core route wiring.
- Implemented a private sink/dead-letter first-contact request path without creating synthetic/fake account rows.
- `startDirectMessageRequestBootstrap` now returns `FirstContactRequestReceipt`, not `DirectMessageBootstrapBundle`: sender/target account IDs, canonical-looking relationship route ID, `pending` state, conversation ID, and server acceptance timestamp.
- The receipt contains no `publicIdentityKey`, signed prekey, kyber prekey, one-time prekey, signature material, or returned CRDH. Alice therefore has no sink-vs-real bootstrap material to parse, validate, or encrypt against in the untrusted first-contact path.
- Sink requests remain private backend custody records keyed by sender + target with an opaque internal sink CRDH for dead-letter custody compatibility; raw endpoint IDs are not exposed and no `contactRouteDeviceHandle` row is created for nonexistent/unavailable targets.
- CRDH ciphertext submission still checks sink CRDHs before real routes. A sink send is accepted into private dead-letter custody and returns a `ciphertextEnvelope`-shaped acknowledgement with `delivered_to_backend`, but it is not inserted into the public deliverable `ciphertextEnvelope` table and has no route metadata pointing at a real endpoint.
- Valid first-contact requests for a reachable recipient still create/reuse the canonical pending relationship route, but do not issue encryption bootstrap material through the first-contact API. Established/authorized `resolveDirectMessageBootstrap` and CRDH send behavior remain intact.
- Privacy cases covered by this backend slice: nonexistent target, missing target endpoint/bootstrap material, blocked/revoked/local-reset/local-deleted route state, and valid pending first-contact all avoid crisp first-contact bootstrap availability/material differences for Alice. Sender-local invalid cases such as blank IDs, self-DM, malformed first-contact CRDH, malformed protocol metadata, and auth-equivalent caller mistakes can still fail crisply.
- Sender-owned previously-issued CRDHs now get stale-route sink treatment when the handle/route is blocked, revoked, locally reset/deleted, missing, or otherwise non-sendable as a route-denial fact. These sinked stale sends reuse `firstContactSinkCiphertext` private custody with a `sink:stale-crdh:<sender>:<crdh>` key namespace, do not create public deliverable ciphertext or route metadata, return a disjoint high-range synthetic `serverMessageId` for the ACK, and do not expose raw endpoint IDs or the unavailable reason.
- Endpoint/protocol-lineage continuity failures are deliberately not sinked by the stale-CRDH path. Recipient endpoint replacement/lineage rotation may need quiet rebootstrap, and identity-key changes require a trust/safety checkpoint; until those are wired, the normal route resolution path may still return generic unavailable rather than silently dead-lettering security-significant transitions.
- Established and permitted pending sends still use the normal deliverable `ciphertextEnvelope` path, including the existing first reciprocal pending→established transition. Never-issued/random CRDHs still fail crisply after opaque-token validation, avoiding unbounded storage for garbage probes.

## Uncertain / Pending Work
- Backend module still has no real test harness (`npm test` is placeholder-only), so privacy behavior is validated by code inspection plus typecheck/build/diff gates rather than executable privacy-case tests.
- The repaired first-contact request API intentionally does not provide encryption bootstrap material. Product/client wiring must not try to encrypt the first outbound request body through this procedure; M4-006/M4-007 need an explicit follow-up design for request inbox UX, recipient-side acceptance/reply, or capability-based first-message encryption that remains non-enumerating.
- This slice does not implement production abuse/spam policy, rate limiting, request inbox UX, or delayed replay if a previously nonexistent target later becomes real. Once a sink exists for sender+target and no real route exists, repeated request bootstrap continues to use the sink to avoid turning later account creation into a crisp oracle.
- Established/real pending routes are intentionally still allowed to return real bootstrap material.
- Endpoint replacement/rebootstrap and identity-key safety-checkpoint behavior remains a required M4-007 validation/design seam; M4-005A intentionally avoids silently sink-acking those continuity/security cases.

## Exact Next Step
- Commit M4-005A, then start M4-006 client/shared-core route wiring with request-only first-contact semantics.

## Blockers / Questions
- None. The project owner and the development manager accepted request-only first-contact as the M4 semantic pivot, with non-enumerating encrypted first-message requests deferred as P0 future design work.

## Relevant Files
- `backend/spacetimedb/module/src/index.ts`
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- `project/tasks/m4-003-resolve-bootstrap-through-relationship-routes-and-crdh.md`
- `project/tasks/m4-005-establish-pending-direct-routes-on-first-reciprocal-message.md`
- `packages/shared_core/lib/src/protocol/models.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`

## Required Starting Context
- M4-001 relationship/first-contact direction
- M4-003 anti-enumeration repair notes
- M4-005 manager review caveat

## External Lookup Policy
- `none`

## Review Notes
- This is not optional polish. Do not proceed to product/client claims that first-contact privacy is solved until this task either closes the oracle or records a narrower honest M4 claim approved by project owner.
- Prefer indistinguishable request/custody semantics over debuggable route errors for untrusted first contact and for sender-owned previously-issued CRDHs whose route later became blocked/revoked/unavailable.
- Avoid creating fake accounts for nonexistent/unavailable targets. Use sink/dead-letter request state or equivalent private backend custody records instead.

## Completion Criteria
- First-contact initiation no longer reveals whether a target account exists, lacks endpoint/bootstrap material, blocked/revoked the sender, or disallows requests via crisp external failures or invalid sink bootstrap material.
- Valid first-contact still supports backend pending route creation for reachable recipients; encrypted first-message/request-body semantics are explicitly deferred rather than faked with invalid sink material.
- Established-contact bootstrap/send behavior remains intact for permitted routes.
- Sender-owned previously-issued CRDHs whose route later becomes blocked/revoked/unavailable do not leak that state via crisp direct-submit failures; they should receive a sink/dead-letter one-checkmark-style acknowledgement instead. Concretely: if Alice already has a valid CRDH for Bob and Bob later blocks Alice, Alice should still see server-accepted / one-checkmark-style send acknowledgement, not a block/revocation/unavailable error. Never-issued/malformed/random CRDHs may still fail crisply.
- Raw endpoint IDs remain private backend routing state.
- Validation commands and privacy cases are recorded.

## Handoff / Recovery Notes
- Start from current M4-005 branch/commit lineage. Keep the change narrow and reviewable; the central question is external observability, not UX polish.
- Validation commands run on 2026-05-08:
  - `npm run typecheck` from `backend/spacetimedb/module/`: passed.
  - `npm run build` from `backend/spacetimedb/module/`: passed.
  - `npm test` from `backend/spacetimedb/module/`: no backend module tests are configured yet.
  - `git diff --check` from repo root: passed.
- Follow-up repair validation on 2026-05-08 rerun by subagent after removing fake sink bootstrap material:
  - `npm run typecheck` from `backend/spacetimedb/module/`: passed.
  - `npm run build` from `backend/spacetimedb/module/`: passed.
  - `npm test` from `backend/spacetimedb/module/`: no backend module tests are configured yet.
  - `git diff --check` from repo root: passed.
- Stale previously-issued CRDH sink-ack repair validation on 2026-05-08:
  - `npm run typecheck` from `backend/spacetimedb/module/`: passed.
  - `npm run build` from `backend/spacetimedb/module/`: passed.
  - `npm test` from `backend/spacetimedb/module/`: no backend module tests are configured yet.
  - `git diff --check` from repo root: passed.
- Final manager-review validation on 2026-05-08 after sink ACK ID namespace repair:
  - `npm run typecheck` from `backend/spacetimedb/module/`: passed.
  - `npm run build` from `backend/spacetimedb/module/`: passed.
  - `npm test` from `backend/spacetimedb/module/`: no backend module tests are configured yet.
  - `git diff --check` from repo root: passed.
