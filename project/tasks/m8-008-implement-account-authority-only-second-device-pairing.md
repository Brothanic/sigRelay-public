# M8-008 — Implement account-authority-only second-device pairing

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-008-implement-account-authority-only-second-device-pairing
- **Depends on:** M8-007
- **Unblocks:** M8-009 minimal disable/revoke; later trusted-device reachability after M8-011 redev
- **Multi-Agent:** required
- **Created:** 2026-06-12
- **Updated:** 2026-06-15

## Why This Task Exists

M8-007 defines the second-device account-authority pairing contract. This task implements the first narrow slice: owner-approved account-authority grant creation for a second trusted user device, without message reachability, history sync, contact sync, recovery, login, controller authority, or public device inventory.

## Terminology Note — 2026-06-23

This task's original title and body use the historical M8-007/M8-008 wording
"second-device pairing." In the M8-011 account-access model, this implemented
slice is better understood as **credentialless trusted-device enrollment**:
approval by an already trusted device so a new user-owned device can receive
account authority.

This is intentionally not the normal long-term login path. The intended normal
path is credential-based account access, still to be designed, which should
restore at least account authority plus account identity/profile/contact-alias
state without making the server owner of readable history or private keys.

M8-008 also did not make the joining device fully logged in by product
standards. It created account-authority-only local state; message reachability,
fanout, profile/contact-alias availability, retained-ciphertext catch-up, and
any credential-based recovery remain future work.

## Scope

- Add private backend multi-grant account-authority storage.
- Add signed `add_user_device_grant` mutation support.
- Require a current existing `user_device` grant with `account.authority.user_device.add`.
- Require joining-device proof of possession for its newly generated authority key.
- Make the new paired device non-transitive for this slice.
- Implement short-lived, one-time pairing rendezvous material that does not reveal account existence.
- Persist joining-device account authority through protected local storage only after backend acceptance.
- Implement fresh signed result-read or an equivalent bounded receipt before relying on pairing retries.
- Add safe debug/inspector support that drives or observes the normal app ceremony and never becomes a hidden grant-minting path.
- Validate backend, shared-core, Flutter, and live dogfood behavior against the M8-007 contract.

## Out of Scope

- Endpoint/request-inbox reachability for the paired device.
- Message fanout, retained ciphertext fanout, readable history sync, or contact sync.
- Transitive paired-device authority.
- Full device-management UI.
- Account recovery, password login, sign-in sessions, controller authority, or delegated sending.
- Public device inventory or safe-client-readable device graph.

## Required Gates

- Contract tests for grant insertion, replay, idempotency, wrong capability, wrong environment, wrong issuer, duplicate grant/key/verifier, expired proof, and cross-account payload rejection.
- Non-enumeration tests for pairing rendezvous and failure responses.
- Protected-storage partial-failure tests on the joining device.
- Debug/inspector release-gate tests and redaction scans.
- UI/ADB/inspector dogfood through the normal ceremony, not an MCP-only grant path.

## Exact Next Step

Start only after M8-007 is closed. Re-read the M8-007 contract and spawn implementation/review agents with narrow backend, app/local-storage, and adversarial validation charters.

## Progress Log

### 2026-06-13 — Started

- M8-007 closed in commit `597e0bb`.
- Created branch `task/m8-008-implement-account-authority-only-second-device-pairing`.
- Launched read-only redev agents:
  - backend/account-authority storage and reducer plan;
  - app/shared-core/local-state/UX ceremony plan;
  - adversarial/security validation plan.

### 2026-06-13 — Redev reconciliation

- Backend authority storage must move to a real private multi-grant `accountAuthorityGrant` table keyed by `grantId`; do not stretch the existing account-keyed `accountControlState` row.
- Initial provisioned first-device grants receive both:
  - `account.alias.default.regenerate`
  - `account.authority.user_device.add`
- Newly paired grants are non-transitive and receive only the current normal-device capability set, currently `account.alias.default.regenerate`.
- `add_user_device_grant` must be a dedicated operation, not a generic authority operation parser.
- Pairing retry/result recovery must use a fresh joining-key signed result-read or equivalent bounded receipt. Captured owner mutation bytes must not repeatedly retrieve sensitive success material.
- The joining device must not fake a messaging-ready `LocalCurrentAccountState`. M8-008 needs a separate authority-only local state/store, because endpoint/request-inbox reachability is out of scope.
- Debug/inspector support may observe or drive the normal ceremony only; no direct grant mint/list/revoke/status methods.

### 2026-06-13 — First implementation worker blocked

- Launched implementation worker Faraday for the first vertical slice.
- Faraday made no file changes and ran no tests because its native tool relay failed with `Native hook relay unavailable` after initial reads.
- Relaunching with a narrower backend-first implementation brief before falling back to main-session implementation.

### 2026-06-13 — Backend-first slice implemented in main session

- Second backend worker Hopper was still running after the wait window and was shut down to avoid overlapping edits.
- Main session completed the backend-first substrate:
  - added private `accountAuthorityGrant` multi-grant storage;
  - provisioning inserts a first-device `user_device` grant with regenerate and add-device capabilities;
  - M8 regenerate now advances per-grant replay state from `accountAuthorityGrant`;
  - added dedicated `addUserDeviceGrant` backend procedure for non-transitive paired user-device grants;
  - added joining-proof verification and focused backend runtime tests.
- Verification passed in `backend/spacetimedb/module`:
  - `npm run typecheck`
  - `npm test` (53 tests)
- Remaining M8-008 work: app/shared-core authority-only state, protected pending/success stores, HTTP bridge methods, UI/debug ceremony hooks, and fresh joining-key result-read/finalize path.

### 2026-06-15 — Security-fix worker pass

- Native tool relay worked for this worker (`AGENTS.md` read and `git status --short --branch` succeeded before edits).
- Addressed the blocking security-review findings from the app/shared-core WIP:
  - joining-device success now requires a backend `finalizeAuthorityOnlyPairing` result-read signed by the joining authority key before `AuthorityOnlyPairedAccountState` is saved;
  - pasted owner acceptance JSON is only a transport hint and cannot directly persist authority-only state;
  - joining proof payloads now bind `operationKind: add_user_device_grant`;
  - backend add-grant validation enforces maximum proof TTL and server-time/request-skew checks;
  - captured owner add-grant mutation replay no longer returns the sensitive success receipt;
  - joining result-read/finalize is bound to environment, account, session, grant, key, verifier, capabilities, proof digest, operation, fresh signed time, and a result-read id.
- Focused validation passed:
  - `node --test test/m7_provisioning_runtime_test.mjs` in `backend/spacetimedb/module` (22 tests);
  - `npm run typecheck` in `backend/spacetimedb/module`;
  - `flutter test test/account/second_device_pairing_test.dart test/account/authority_only_pairing_widget_test.dart test/local/local_authority_pairing_store_test.dart test/debug/debug_integration_test.dart test/spacetimedb_http_bridge_test.dart` in `apps/flutter_app`;
  - `flutter analyze` in `apps/flutter_app`;
  - `dart test` in `packages/shared_core`;
  - `git diff --check`.
- Note: broad `npm test -- test/m7_provisioning_runtime_test.mjs` invokes the package script as `node --test test/*.mjs ...` and still runs older source-format contract tests that are sensitive to formatting style outside this worker's scope. The focused runtime file above passed directly.
- Recommended next step: fresh adversarial/security review of the full M8-008 diff before landing.

### 2026-06-15 — Fresh review and broad Flutter cleanup

- Fresh adversarial/security review passed after a first reviewer hit a local agent tooling native relay failure and was relaunched with smaller sequential reads.
- Review found no blocking issues and verified the earlier blockers were fixed:
  - joining-device persistence requires signed `finalizeAuthorityOnlyPairing`;
  - backend proof freshness uses server-time TTL/skew checks;
  - `add_user_device_grant` operation kind is bound through owner operation, joining proof, and result-read;
  - owner add-grant replay does not expose the sensitive success receipt;
  - authority-only state stays separate from messaging-ready `LocalCurrentAccountState`;
  - debug IPC does not add direct grant mint/list/revoke/status powers.
- Broad `flutter test` initially failed on legacy M7 widget-test setup after the new first-run pairing path and runtime authority-pairing store were added.
- Narrow cleanup fixed only `apps/flutter_app/test/widget_test.dart` by injecting in-memory M8 authority-pairing stores in old bootstrap tests and using an explicit temp-rooted authority-pairing store in the reset file-store test.
- Parent-side validation passed after cleanup:
  - `npm run typecheck` in `backend/spacetimedb/module`;
  - `node --test test/m7_provisioning_runtime_test.mjs` in `backend/spacetimedb/module` (22 tests);
  - `dart test` in `packages/shared_core`;
  - `flutter test test/account/second_device_pairing_test.dart test/account/authority_only_pairing_widget_test.dart test/local/local_authority_pairing_store_test.dart test/debug/debug_integration_test.dart test/spacetimedb_http_bridge_test.dart` in `apps/flutter_app`;
  - `flutter analyze` in `apps/flutter_app`;
  - full `flutter test` in `apps/flutter_app` (160 tests);
  - `git diff --check`.
- Remaining before close: live UI/ADB/inspector dogfood through the normal ceremony; no direct debug grant path.

### 2026-06-15 — Android owner-side live dogfood

- Phone authorization was restored for device `<device-serial>` / `SM S918B` on Android 16.
- Published fresh local SpacetimeDB database `sigrelay-m8-validation-20260615-1931` to a temporary in-memory server on `0.0.0.0:3001`; Android launched against `http://relay-lan.example.invalid:3001` with `SIGRELAY_RUNTIME=spacetimedb-http-m8`.
- First Android launch reached the M8 first-run screen and exposed `Use existing account from another device`.
- First owner-side `Create account` attempt failed live. Android logs showed `CALLER_NONCE_PROHIBITED` from the Keystore-backed protected storage key because the native bridge generated an AES-GCM key with randomized encryption required while the file format supplies and stores its own random IV.
- Fixed the Android protected-storage key generation by moving to alias `sigrelay_protected_local_authority_storage_v2` and allowing caller-provided IVs for the app-generated random IV format.
- Rebuilt/reinstalled Android and reran owner-side creation successfully; the phone reached the normal app state with `sigRelay`, `Account settings`, and `No conversations yet.`
- Account settings live UI showed `Add trusted device` with explicit copy that messaging, contacts, and readable history are not copied.
- Opening `Add trusted device` showed the normal approval dialog with a pairing-request JSON field and the intended limitation copy.
- `git diff --check` passed after the Android native storage fix.
- Remaining before close: full two-device pairing ceremony. macOS could not serve as the second local runtime because `xcodebuild` is missing; use Windows/inspector or another configured device for the complete joining-device request -> owner approval -> joining finalize pass. M8-008A now tracks the safe inspector support needed for this validation path.

### 2026-06-15 — Full Android owner + Windows joining ceremony passed

- Ran the full live M8 authority-only pairing ceremony through normal app-side handlers, with Android phone `<device-serial>` as the existing owner device and Windows sigRelay launched/controlled through `mcp-app-inspector` as the joining device.
- Live environment:
  - temporary in-memory SpacetimeDB server under launchd on `0.0.0.0:3001`;
  - database `sigrelay-m8-validation-20260615-210009`;
  - runtime `spacetimedb-http-m8`.
- Windows joining side created a pairing request through `app.integration.m8.pairingRequest.create`.
- Android owner side approved that request through the app ceremony handler after clearing one stale protected pending add-device attempt left by an earlier failed live try.
- Windows joining side accepted/finalized the owner result through `app.integration.m8.pairingResult.accept.confirmed`.
- Post-finalize Windows summary showed authority-only paired state, not messaging-ready state:
  - `authorityOnly: true`;
  - `screen: authorityOnlyPairedAccount`;
  - `messagingReady: false`;
  - one normal non-transitive paired-device capability.
- Live policy check confirmed no endpoint reachability, request inbox, contact sync, readable history sync, or message fanout for the paired device.
- Live dogfood follow-ups recorded in M8-008A:
  - cockpit-native/current validation profile selection so the project owner can return to the bare Windows cockpit launch command;
  - stale pending owner-side add-device attempt recovery UX/debug support;
  - review the new Android debug-only TCP IPC automation option added because Unix-domain debug IPC was not reachable over ADB.
- Focused validation after live fixes passed:
  - `flutter test test/debug/debug_integration_test.dart test/account/second_device_pairing_test.dart`;
  - `flutter analyze`;
  - `git diff --check`.
- M8-008A then received a narrow late-change adversarial review covering the live-added debug TCP IPC, bootstrap fallback, and Windows generated-config/profile changes. Review passed with no blockers.
- Full `flutter test` in `apps/flutter_app` passed after the live changes (164 tests).
- M8-008 is complete. Deferred follow-ups remain:
  - cockpit-native/current validation profile selection;
  - stale pending owner-side add-device attempt recovery UX/debug support;
  - later paired-device disable/revoke in M8-009.

## Implementation Brief

Use one implementation worker for the first vertical slice, followed by a separate adversarial/security review worker.

### Backend Slice

- Add private `accountAuthorityGrant` storage:
  - primary key `grantId`;
  - private indexes by `accountId`, `keyId`, and `publicVerifier`;
  - fields for grant type, algorithm, capabilities, per-grant counter/idempotency/result metadata, created/updated timestamps.
- Provisioning inserts the first `user_device` grant into `accountAuthorityGrant`.
- Refactor `regenerateDefaultAlias` to verify and advance replay state against `accountAuthorityGrant`, not `accountControlState`.
- Preserve external provisioning/regenerate response shape where possible.
- Add a private pairing session/result shape for joining-device rendezvous and bounded result-read.
- Add a dedicated `add_user_device_grant` reducer:
  - accepts only M8 account-authority envelopes;
  - requires issuer capability `account.authority.user_device.add`;
  - verifies issuer grant/key/account/counter/signature;
  - verifies joining proof/session and uniqueness of joining grant/key/verifier;
  - inserts a non-transitive `user_device` grant;
  - advances issuer counter atomically;
  - consumes the pairing session/result in a bounded way.

### App / Shared-Core Slice

- Add authority-only pairing models/ports instead of forcing paired success into `LocalCurrentAccountState`.
- Add protected pending-pairing and authority-only stores following the existing protected current-account store pattern.
- Joining-device flow generates its own Ed25519 keypair, grant id, key id, verifier, and proof before approval.
- Existing-device approval signs `add_user_device_grant` using the current M8 canonical signing pattern and persists a pending add-grant attempt before send.
- First-run gets `Use existing account from another device`; account settings gets `Add trusted device`.
- Authority-only success must not enter the messaging UI, create fake endpoint/request-inbox state, or claim history/contact sync.

### Hard Non-Goals For Worker

- No endpoint/request-inbox reachability.
- No message fanout, retained ciphertext fanout, readable history sync, or contact sync.
- No transitive paired-device authority.
- No recovery, login, password, sign-in session, controller authority, or delegated sending.
- No public grant/device list, grant count, platform, last-seen, labels, or pairing status oracle.
- No direct debug/MCP grant minting, listing, revocation, or status methods.
- No copied existing-device private authority key, protocol ratchet state, request-inbox private key, contacts, or readable history.

### Required First Verification

- Backend runtime tests for provisioning, regenerate via new grant storage, add-device success, replay/idempotency, wrong capability/environment/issuer/key, duplicate grant/key/verifier, expired/replayed proof, cross-account payload, and non-enumerating generic failures.
- App/shared-core tests for authority-only state/store, protected pending state, signing canonical fields, reset during pairing, local save failure after backend acceptance, wording bans, and authority-only success not entering messaging.
- Debug/release gate tests for redaction and denied direct mint/list/revoke/status methods.

## Post-Implementation Security Review Checklist

The separate review pass must inspect the diff for:

- `accountAuthorityGrant` is the canonical grant state, not duplicated with account-keyed `accountControlState`.
- Initial provisioned device gets `account.authority.user_device.add`; newly paired devices do not.
- `add_user_device_grant` is dedicated and exact, not a generic account-authority command surface.
- Grant-add replay cannot use captured owner mutation bytes to recover sensitive account material repeatedly.
- Fresh result-read or bounded receipt is scoped to the joining key/session/proof and is not a mutation history API.
- Joining proof proves possession of the joining private key and binds session, grant id, key id, verifier, capabilities, created time, and expiry.
- Unauthenticated pairing/rendezvous failures do not reveal account existence, grant existence, expiry, consumed state, wrong account, or device count.
- Public/safe-client-readable schema still has no device graph, grant list, grant count, labels, platform, last-seen, or pairing status.
- Authority-only local state is separate from messaging-ready `LocalCurrentAccountState`; no fake endpoint/contact-code values.
- Reset during pairing and protected-storage failure cannot claim success or resurrect stale authority.
- Debug/inspector paths cannot mint/list/revoke/status grants directly and do not leak QR/code/session/grant/key/counter/signature material.
