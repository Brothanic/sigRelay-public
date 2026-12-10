# M8-004 — Implement existing-device account-authority grant foundation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-004-implement-existing-device-account-authority-grant-foundation
- **Depends on:** M8-002, M8-003
- **Unblocks:** later M8 device-pairing/controller/recovery design tasks
- **Multi-Agent:** required
- **Created:** 2026-06-02
- **Updated:** 2026-06-02

## Why This Task Exists
After M8-002 and M8-003 define the normative account-authority grant and protected local authority storage contracts, this task implements the first authority-shape slice for the existing device only.

The goal is to create the stable foundation for later grants without adding new usable account access, recovery, multi-device, or controller power.

## Scope
- Implement the approved first-slice `user_device` grant foundation for the existing device.
- Preserve current M7 product behavior.
- Migrate or map current M7 account-control verifier/replay behavior into the grant model as specified by M8-002.
- Add tests for grant privacy boundaries, per-grant replay/capability behavior, and M7 behavior preservation.
- Add local wipe/reset coverage for new grant material as specified by M8-003.
- Do not claim full protected local storage complete unless M8-003's platform/storage gates are actually implemented and validated.

## Out of Scope
- Password login, reusable login, recovery, restore account, or recovery status.
- Adding a second user device, pairing flow, fanout, or retained-history sync.
- Production controller grants, controller send/contact/account mutation, or treating controllers as logged-in user devices.
- Debug integration minting, listing, revoking, or exercising production grants.
- Backend account deletion/reset/lost-device markers.
- Public/sender-visible device inventory, grant status, recovery status, or controller status.
- Server-readable message history, plaintext previews, backups, contact graph, or backend recovery of request-inbox/session/private keys.

## Current Plan
1. Prepare an implementation context packet from M8-002, M8-003, and the 2026-06-02 pre-handoff review. Done.
2. Resolve the explicit pre-code clarifications below before assigning implementation. Done.
3. Delegate implementation in a narrow code slice with disjoint review ownership. Done; main session completed and reconciled the implementation after a worker relay failure.
4. Run focused backend/shared-core/Flutter gates from the contracts. Done.
5. Run adversarial review before marking complete. Done; the no-go findings were handled before closeout.

## Multi-Agent Plan
- **Disposition:** required
- **Why:** This implementation touches backend authority state, replay protection, local storage/wipe semantics, privacy boundaries, and debug/release gates.
- **Suggested agents:**
  - Implementation worker: apply the narrow code slice from the contracts.
  - Adversarial review worker: inspect the diff for authority, privacy, replay, debug, and storage regressions.
- **Reconciliation:** the development manager reviews the diff, runs gates, and patches or blocks before reporting completion.

## Last Confirmed Checkpoint
- M8-001 selected this task as the first implementation slice after M8-002/M8-003.
- M8-002 and M8-003 are complete.
- A 2026-06-02 pre-handoff review found the first-slice architecture aligned with the approved M8 direction, but identified handoff clarifications required before code.

## Exact Next Step
Proceed to the next M8 slice only after preserving this boundary: existing-device grant foundation is implemented, but full M8 protected local storage is not claimed complete.

## Blockers / Questions
- None for this slice.
- Full protected local storage, Android backup/data-extraction enforcement, Windows protected/non-roaming storage, fresh signed result-read retry, and broader multi-device/controller/recovery authority remain future work.

## Completion Summary — 2026-06-02

Implemented the first existing-device account-authority grant foundation without broadening account access.

Delivered behavior:
- backend private account-control state now carries first-slice `user_device` grant semantics: `grant_id`, `grant_type`, capability set, verifier/key state, and per-grant replay/idempotency state;
- new provisioning requires a grant id, rejects grant/key identity collapse, rejects duplicate grant ids, duplicate key ids, duplicate public verifiers, and returns generic bound-state provisioning failure;
- regenerate accepts M8 account-authority envelopes that bind account id, grant id, key id, grant type, required capability, counter, mutation id, operation, protocol/domain/version/environment, and domain-separated signature;
- legacy pre-M8 rows can still accept exact M7 signed regenerate retries, including rows whose stored duplicate digest came from the old signed-input digest shape;
- the first valid M8 mutation against a legacy row atomically binds the locally generated grant id;
- after a backend row is grant-bound, legacy M7 account-control envelopes and wrong M8 grant/capability/key/environment/operation/signature/counter shapes fail generically without mutation;
- local current-account schema v3 persists `accountAuthorityGrantId`, migrates older state by generating a local high-entropy grant id, and preserves already-signed M7 pending retry envelopes without rewriting signed bytes;
- new Flutter regenerate attempts use M8 account-authority envelopes while compatible M7 pending attempts retry exactly until cleared;
- Spacetime HTTP bridge maps M8 grant/capability option fields and no longer includes raw non-2xx backend bodies in transport exceptions;
- debug method failures return generic redacted failure text rather than raw exception strings.

Explicit non-claims:
- M8 protected local storage is not complete;
- current plaintext app-support JSON remains development stepping-stone storage under M8-003;
- fresh signed result-read retry is still deferred, so exact duplicate mutation retry remains the bounded compatibility behavior.

Adversarial review handling:
- fixed legacy M7 duplicate retry by accepting the old signed-input digest for duplicate-response reads;
- closed grantless new provisioning by requiring `grant_id`;
- enforced grant/key distinction and public verifier uniqueness;
- collapsed bound-state provisioning conflicts to generic failure and removed raw HTTP failure bodies from the Flutter bridge;
- expanded M8 negative runtime coverage for wrong key, wrong environment, wrong operation, bad signature, stale alias, same-counter/different-payload, stale counter, and future counter.

Validation:
- `npm run typecheck` in `backend/spacetimedb/module`;
- `npm test` in `backend/spacetimedb/module` — 51 tests;
- `dart test test/protocol_contract_test.dart` in `packages/shared_core`;
- `flutter test test/debug/debug_integration_test.dart test/spacetimedb_http_bridge_test.dart test/widget_test.dart` in `apps/flutter_app` — 111 tests;
- `git diff --check`.

## Pre-Code Clarifications Required

### Protected local storage claim

M8-004 may implement the grant schema before full encrypted protected storage only as a temporary development state.

If this task does not implement M8-003's full Android/Windows protected-storage gates, it must:
- not claim protected storage complete;
- not broaden authority beyond the current device;
- keep current plaintext JSON stores described as development storage;
- include reset/wipe coverage for any new local grant material, pending retry state, temp/corrupt/quarantine leftovers, and migration artifacts that this slice creates or touches;
- leave the remaining protected-storage implementation as a tracked follow-up.

### Fresh signed result-read retry

Fresh signed result-read retry is deferred unless explicitly added to this task's implementation context packet before coding.

If deferred:
- exact duplicate retry remains M7-compatible for this slice;
- old captured mutation-envelope replay may still retrieve only the bounded stored response that current exact-idempotency behavior already permits;
- tests must make that compatibility explicit so it is not mistaken for the final M8 hardening claim.

If implemented:
- satisfy the M8-002 result-read gates for freshly signed result reads;
- prove captured old mutation-envelope replay no longer retrieves the sensitive stored response.

### Existing M7 pending retry migration

Implementation must define the exact migration rule for an already persisted M7 pending regenerate envelope before changing code.

The rule must address:
- how `grant_id` is generated and persisted for an existing account;
- whether legacy pending signed envelopes are retried through a compatibility path, allowed to finish before migration, or cleared with conservative UI behavior;
- why the chosen rule does not rewrite signed bytes in a way the original signature cannot support;
- how Regenerate contact code, Reset local account, alias sink behavior, request UX, and first-contact anti-enumeration remain unchanged.

### Backend grant schema and failure shape

Implementation must define the exact backend grant shape before changing reducers:
- private/public table boundary;
- primary key and lookup path;
- `grant_id` and `key_id` uniqueness;
- capability encoding and exact required capability check;
- per-grant replay/idempotency state;
- whether existing account-control state is replaced, migrated, or bridged during the slice.

External authority failures must be generic before ownership is proven. Precise diagnostics may exist only internally or behind a valid owner-authorized/debug-redacted surface.

### Reset partial-failure posture

Implementation must preserve current fail-fast reset behavior while documenting the M8 posture for partial wipe states:
- reset must not claim success after a store clear fails;
- reset must not perform backend delete/reset/revocation/lost-device mutations;
- UI/debug output after partial wipe must be conservative and redacted;
- in-flight regenerate/protocol operations must not resurrect wiped account-bound state.

## Implementation Context Packet — 2026-06-02

This packet is the handoff contract for the first implementation worker. If code pressure conflicts with this packet, stop and report the conflict instead of broadening scope.

### Slice posture

Implement the grant foundation only. This slice:
- does not implement full encrypted protected storage;
- does not claim M8 protected storage complete;
- keeps current plaintext JSON stores classified as development stepping-stone storage;
- does not add account recovery, login, second-device pairing, controller authority, grant listing, grant revocation, or public status surfaces;
- may add manifest/config review or documentation for Android backup/data-extraction, but that alone is not a protected-storage claim.

### Backend authority shape

Evolve the existing private account-control authority state into the first-slice grant record. The table name may remain implementation-local if renaming is too noisy, but the stored semantics must become a real grant foundation:
- one private `user_device` grant per existing account in this slice;
- explicit `grant_id`;
- explicit `grant_type` with only `user_device` accepted;
- existing distinct `key_id`;
- existing algorithm/public verifier;
- explicit capability set containing only `account.alias.default.regenerate`;
- per-grant replay/idempotency state;
- backend-private created/updated metadata.

Required backend invariants:
- `grant_id` and `key_id` are distinct concepts and both high-entropy opaque ids;
- `grant_id` uniqueness and `key_id` uniqueness are enforced or tested;
- grant/verifier/replay/capability state remains private, not public/client-readable;
- no backend device label is introduced;
- no revocation/list/status/mint endpoint is introduced.

### Signed envelope shape

New M8 account-authority regenerate envelopes must bind:
- protocol/domain/protocol version/environment;
- `account_id`;
- `grant_id`;
- `key_id`;
- `grant_type`;
- `counter`;
- `client_mutation_id`;
- `required_capability`;
- operation kind;
- operation payload, including the expected current default alias token.

Use deterministic canonical encoding and domain-separated signing as in the M8-002 contract. Exact duplicate idempotency remains keyed to the canonical signed request bytes.

### Existing M7 migration and pending retry compatibility

Do not attempt to rewrite existing signed M7 pending regenerate envelopes. A signature over M7 bytes cannot be upgraded into an M8 signature by editing JSON. A truly shocking limitation of cryptography.

Required compatibility rule:
- Local v2/current M7 state without `grant_id` migrates by generating and persisting one high-entropy local `grant_id` for the current install.
- If a compatible M7 pending regenerate envelope already exists, retry it exactly as M7 until it clears or fails conservatively.
- New regenerate attempts after migration use the M8 account-authority envelope.
- If the backend authority row has no `grant_id` yet, the first valid existing-key M8 mutation may atomically bind the locally generated `grant_id` to that row.
- Once a backend row has a `grant_id`, later requests with a different `grant_id` must fail generically without mutation.
- Migration must not require re-onboarding, rotate aliases, alter contact/share payloads, expose raw account/grant/key ids, or change reset/request/sink behavior.

If implementation discovers this bridge is unsafe or impractical in the current codebase, stop and record the blocker before coding around it.

### Fresh signed result-read retry

Defer fresh signed result-read retry in this slice.

M8-004 must preserve current exact duplicate retry behavior for response-lost regenerate attempts:
- exact same signed mutation bytes may return the bounded stored response;
- same counter with different signed payload is rejected without mutation;
- stale/future counters are rejected without mutation.

Do not claim the final M8 result-read hardening gate. Add tests/notes making the deferral explicit.

### Authority failure shape

External account-authority failures must be generic before ownership is proven. The implementation may keep precise internal reasons for tests/logging only if they are not exposed through public/client-visible surfaces or safe debug summaries.

Required posture:
- wrong account/grant/key/capability/environment/operation/signature/counter all fail without mutation;
- HTTP/app-facing regenerate failure should remain generic enough not to classify account, grant, key, alias, or capability state;
- debug integration must not return raw exception strings containing grant ids, key ids, counters, signed envelopes, mutation ids, aliases, or route/account identifiers.

### Reset and local storage

This slice must wipe any new local grant fields and pending M8 retry state through existing reset seams.

If full protected storage is not implemented:
- tests must still prove reset clears active current-account state, pending regenerate state, and relevant corrupt/temp current-account files;
- Android backup/data-extraction explicit exclusion may be added if low risk, but lack of full storage protection must remain documented;
- partial reset failures remain fail-fast and conservative, matching current behavior.

### Minimum test additions

Implementation should add or update focused tests for:
- backend grant row has `grant_id`, `grant_type`, capability, and private/public boundary;
- provision creates exactly one `user_device` grant with `account.alias.default.regenerate`;
- M8 signed regenerate succeeds and preserves existing alias rotation behavior;
- wrong grant id, wrong key id, wrong capability, wrong environment, wrong operation, bad signature, stale/future counter, and same-counter/different-payload fail without mutation;
- exact duplicate M8 signed regenerate returns the stored response without rotating again;
- legacy M7 pending regenerate retry is not rewritten and remains compatible until cleared;
- local current-account store migrates/persists `grant_id` and wipes it on reset;
- debug/error summaries redact authority ids and raw backend errors.

## Relevant Files
- `docs/m8-account-access-trust-authority-redev.md`
- `docs/m8-account-authority-grant-foundation-contract.md`
- `docs/m8-protected-local-authority-storage-contract.md`
- `backend/spacetimedb/module/src/index.ts`
- `backend/spacetimedb/module/test/m7_provisioning_runtime_test.mjs`
- `packages/shared_core/lib/src/account/models.dart`
- `packages/shared_core/lib/src/account/ports.dart`
- `apps/flutter_app/lib/src/account/contact_code_regeneration.dart`
- `apps/flutter_app/lib/src/local/local_current_account_store.dart`
- `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `apps/flutter_app/lib/src/debug/debug_integration.dart`
- `apps/flutter_app/android/app/src/main/AndroidManifest.xml`
- relevant Flutter/shared-core/backend tests around regenerate, reset, current account, debug summaries, and backend authority reducers.

## External Lookup Policy
- `official-docs-only` for framework/library/platform details.
- `none` for product/privacy decisions unless the project owner explicitly asks for external research.

## Completion Criteria
- Implementation matches M8-002 and M8-003 exactly.
- If full protected storage is not implemented, the task explicitly does not claim protected storage complete.
- Existing M7 Regenerate contact code, Reset local account, alias sink behavior, request submission UX, and first-contact anti-enumeration are preserved.
- Public/private backend inspection shows grant/verifier/replay state is not public/client-readable.
- Authority negative matrix covers wrong grant id, wrong key id, wrong capability, wrong environment, cross-account, cross-grant, cross-operation, stale/future counter, same-counter/different-payload, bad signature, malformed payload, and unknown/missing grant without existence leakage.
- Replay/capability tests pass.
- M7 pending regenerate retry migration behavior is explicitly tested or explicitly left with a conservative documented limitation.
- Sender privacy matrix passes after migration.
- Reset/wipe and debug/release/redaction gates pass.
- Android backup/data-extraction behavior is either explicitly configured or documented as not yet satisfying the M8-003 protected-storage gate.
- Board row is updated.
- `git diff --check` passes.

## Handoff / Recovery Notes
- If interrupted, preserve branch, changed files, failing/passing gates, and exact unresolved contract mismatch here.
- 2026-06-02 pre-handoff review result: conditional go after the clarifications above are recorded in the implementation context packet; no architecture blocker found against the approved first-slice direction.
