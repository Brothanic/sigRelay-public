# M8-014 — Complete joining-device logged-in state

> V1 implementation was deleted by owner decision 5 (2026-11-10); source paths and live-validation results below describe that retired stack, not a runnable current product. See the [frozen tag](../../docs/frozen-references.md#retired-c09-v1-stack). Accepted requirements retain their stated scope.

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-014-complete-joining-device-logged-in-state
- **Depends on:** M8-013
- **Unblocks:** M8-015 established-route fanout, logged-in trusted-device dogfood
- **Multi-Agent:** required
- **Created:** 2026-06-27
- **Updated:** 2026-06-27

## Why This Task Exists

M8-008 creates an authority-only paired account state on the joining device.
M8-012 accepted that this is not enough to call the device logged in.

After M8-013 provides backend reachability registration, the joining device
needs a narrow completion flow that creates its own messaging/protocol state,
obtains current account contactability state through fresh enabled-grant
authority, saves protected local account state, and registers reachability.

## Scope

- Convert an existing authority-only paired account into a real
  `LocalCurrentAccountState` only after fresh signed enabled-grant checks.
- Generate joining-device-owned protocol identity/state and endpoint bootstrap
  publication material.
- Generate joining-device-owned request-inbox private state and public seal
  target material if M8-013 makes that registration available.
- Read the current default contact alias through a fresh signed backend read
  after the joining grant exists and is still enabled.
- Save protected local account/protocol/request-inbox state using the existing
  protected local storage boundaries.
- Register or refresh backend reachability through the M8-013 signed substrate.
- Make partial-failure retry idempotent enough that local protected state and
  backend reachability do not diverge silently.
- Keep the product claim future-only: no old readable history, no contact sync,
  no old session transfer, no old request-inbox backlog.

## Out of Scope

- Transitive add/disable authority for the newly completed device.
- Established-route multi-device fanout.
- Request-phase multi-device fanout beyond whatever narrow publication state is
  needed for future work.
- Retained ciphertext catch-up, old history sync, contact sync, profile sync, or
  encrypted backup.
- Public synced device inventory UX or inspector management surface.
- Credential login, passkeys, recovery keys, or all-devices-lost recovery.

## Refined Implementation Packet — 2026-06-27

### Confirmed Backend/API Surface From M8-013

- Backend export: `registerTrustedDeviceReachability`.
- HTTP bridge procedure name should follow existing bridge naming convention:
  `register_trusted_device_reachability`.
- Signed envelope constants:
  - `envelopeType`: `sigrelay.trustedDeviceReachabilitySignedPublication.v1`
  - `payloadType`: `sigrelay.trustedDeviceReachabilityPublication.v1`
  - signature domain: `sigrelay.trusted-device-reachability.publication.v1\n`
  - `domain`: `trusted-device-reachability-publication`
  - `protocolVersion`: `m8-trusted-device-reachability-v1`
  - `operationKind`: `register_or_refresh_trusted_device_reachability`
- Payload fields:
  - account/grant authority: `accountId`, `grantId`, `grantType`, `keyId`,
    `counter`, `clientMutationId`
  - routing lineage: `reachabilityId`, `protocolLineageId`
  - protocol publication: `endpointId`, `registrationId`,
    `publicIdentityKey`, signed prekey, kyber prekey, one-time prekeys,
    `publicationVersion`
  - request-inbox publication: `targetToken`, `sealKeyId`, `sealPublicKey`,
    `expiresAtMs`, `algorithm`, `publicationVersion`
  - `publishedAtMs`
- Response fields: `status`, `accountId`, `reachabilityId`,
  `appliedCounter`, `clientMutationId`.
- The response deliberately does not return grant id, device inventory, enabled
  status, labels, platform, last-seen, recovery role, or public count.

### Confirmed App-Side Starting Point

- `finalizeAcceptedAuthorityOnlyPairing` persists
  `AuthorityOnlyPairedAccountState` with the joining grant id, joining key id,
  private account-control key bytes, capabilities, pairing session id, and
  local `nextCounter`.
- `AuthorityOnlyPairedAccountScreen` currently tells the truth: the device has
  account authority only and messaging is not ready.
- `SpacetimeHttpMessagingTransport` has bridge methods for provisioning,
  regenerate alias, add/disable device grant, finalize authority-only pairing,
  legacy endpoint bootstrap publication, and legacy request-inbox publication.
  It does not yet have `registerTrustedDeviceReachability`.
- `FileLocalCurrentAccountStore`, `FileLocalAuthorityPairingStore`, and
  `FileProtocolStateStore` already provide protected local storage and
  serialized writes. `FileProtocolStateStore` also has reset-generation guards
  for protocol/request-inbox saves.
- `SigrelayProtocolMessagingClient.initializeLocalEndpoint()` can create and
  publish protocol bootstrap and request-inbox state through legacy publication
  seams. M8-014 must reuse its generation/storage logic carefully, but must
  publish via M8-013 trusted-device reachability instead of widening legacy
  account-level readers.

### API Gap Found During Refinement

- No app bridge method currently calls `register_trusted_device_reachability`.
- No suitable fresh signed "read current default alias" backend procedure was
  found. Existing `regenerateDefaultAlias` requires the caller to already know
  the current default alias token and mutates it; it is not a read.
- Therefore the first implementation slice should be a narrow backend/API
  preflight worker, not the full app completion flow.

### Required Worker Sequence

1. **Backend/API preflight implementation worker**
   - Add the minimal fresh enabled-grant default-alias read needed by M8-012,
     unless the worker finds an already-suitable signed read that this
     refinement missed.
   - Add app bridge/model support for `register_trusted_device_reachability`.
   - Keep both surfaces non-enumerating: no device list, no grant inventory, no
     enabled-status echo, no owner labels, no platform, no last-seen.
   - Add focused backend/bridge tests for disabled grant, stale/replayed
     counter, response shape, and product-array/snake/camel decoding as needed.
2. **App completion implementation worker**
   - Build the joining-device completion service from
     `AuthorityOnlyPairedAccountState` to `LocalCurrentAccountState`.
   - Generate device-owned protocol identity/state and request-inbox key state
     locally, store them protected locally, and sign/publish reachability using
     the joining account-control key.
   - Use the same authority counter lineage. Registration should advance
     `accountControl.nextCounter` only after backend acceptance; exact duplicate
     retry must reuse the same signed publication and `clientMutationId`.
   - Either add a small protected pending-completion record or prove that
     existing protected state is sufficient for exact retry after partial
     failure. Do not rely on in-memory retry state.
   - Save `LocalCurrentAccountState` only when the account id, grant id, key id,
     counter, reachability id/endpoint id, and reset generation still match the
     expected authority-only lineage.
   - Clear `AuthorityOnlyPairedAccountState` only after the protected logged-in
     state and local protocol/request-inbox state are durable, and backend
     reachability has either succeeded or is represented by a durable exact
     retry record.
3. **Protocol/storage reviewer**
   - Review private-key storage, counter advancement, reset race handling,
     protocol/request-inbox lineage, and exact retry semantics.
4. **Product/privacy reviewer**
   - Review UI/copy/debug surfaces for false claims about history sync, contact
     sync, profile sync, request backlog, recovery, transitive device
     management, or public device inventory.

### Retry And Partial-Failure Rules

- Exact backend duplicate retry is allowed only with the same signed payload,
  same counter, same `clientMutationId`, and same response shape.
- If local protocol/request-inbox state is created before backend reachability
  succeeds, the retry path must reuse the same local state and reachability
  publication, not generate a second lineage silently.
- If backend reachability succeeds before final `LocalCurrentAccountState` save,
  the next retry must either finish saving the matching local state or fail
  loudly with recoverable local-state guidance. It must not create a second
  reachability row with a new lineage.
- Reset local account or account replacement during completion must prevent old
  async work from resurrecting protected current-account/protocol state.
- Disabled/stale grant errors must leave the device authority-only or explicitly
  recoverable; they must not create a logged-in local account.

## Last Confirmed Checkpoint

- M8-012 accepted fresh signed default-alias read, future-only messaging, no
  transitive device-management authority in this slice, and no profile/contact
  sync.

## Mechanically Known Successful Actions

- Existing M8-008/M8-009 authority-only pairing and disable flows have been
  implemented and dogfooded.
- Task branch created and refined implementation packet committed as `2ab7ba7`
  (`chore(project): refine M8-014 implementation packet`).
- M8-014 marked in progress for the backend/API preflight worker launch.
- Native backend/API preflight worker Parfit
  failed before reading repo context:
  `Native hook relay unavailable` while reading startup context. It made no
  edits and ran no tests. Treat as the coding-agent harness native relay noise, not a
  sigRelay repo blocker.
- Backend/API preflight implementation completed and was manager-verified,
  then committed as `c89f22e`
  (`feat(m8): add trusted-device preflight APIs`).

## Confirmed Completed Work

- Backend/API preflight added `readDefaultAlias` / `read_default_alias` and
  app bridge support for `register_trusted_device_reachability`; committed as
  `c89f22e`.
- App completion flow converts authority-only paired state into protected
  logged-in local state only after fresh signed default-alias read, durable
  local protocol/request-inbox state, and signed trusted-device reachability
  registration.
- Durable pending joining-device completion state preserves exact retry
  envelopes, mutation ids, counters, endpoint/reachability lineage, and public
  publication material.
- Reset/account replacement, missing private protocol state, stale/disabled
  authority, and partial backend response-loss cases are covered by focused
  tests.
- Product/privacy review passed with no false claims about old history, contact
  sync, profile sync, old request backlog, recovery, transitive device
  management, or device inventory.
- Protocol/storage review initially found blockers; follow-up fixes landed in
  the working tree and protocol/storage re-review passed.

## Uncertain / Pending Work

- Live published SpacetimeDB HTTP smoke was not run before the original
  `7238a61` landing, but was completed by follow-up task M8-014A.
- Established-route multi-device fanout, request-phase multi-device fanout,
  retained ciphertext catch-up, encrypted sync/backup, and transitive device
  management remain out of scope for M8-014 and should be separate tasks.

## Exact Next Step

No remaining action in this closed task. Its accepted requirements and claim
limits retain their scope; use the board and M8-023 for the current
cleanup/rebuild assignment. Historical execution directions are preserved in Git.

## Historical blockers / questions

- No implementation blocker remained at landing. Live smoke/dogfood was a
  validation follow-up, completed by M8-014A.

## Relevant Files

- `apps/flutter_app/lib/src/account/second_device_pairing.dart`
- `apps/flutter_app/lib/src/onboarding/authority_only_paired_account_screen.dart`
- `apps/flutter_app/lib/src/local/local_authority_pairing_store.dart`
- `apps/flutter_app/lib/src/local/local_current_account_store.dart`
- `apps/flutter_app/lib/src/protocol/sigrelay_protocol_messaging.dart`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `packages/shared_core/lib/src/account/models.dart`
- `packages/shared_core/lib/src/account/ports.dart`
- `packages/shared_core/lib/src/protocol/`
- [m8-012-define-trusted-device-enrollment-completion-contract](m8-012-define-trusted-device-enrollment-completion-contract.md)
- [m8-013-implement-trusted-device-reachability-substrate](m8-013-implement-trusted-device-reachability-substrate.md)

## Required Starting Context

- development process r4 (internal process record)
- [agent entry](../../AGENTS.md)
- [gate guidance](../../docs/gates.md)
- [board](../board.md)
- [m8-012-define-trusted-device-enrollment-completion-contract](m8-012-define-trusted-device-enrollment-completion-contract.md)
- [m8-013-implement-trusted-device-reachability-substrate](m8-013-implement-trusted-device-reachability-substrate.md)
- [m8-008-implement-account-authority-only-second-device-pairing](m8-008-implement-account-authority-only-second-device-pairing.md)
- [m8-009-implement-minimal-paired-device-disable-revoke](m8-009-implement-minimal-paired-device-disable-revoke.md)

## External Lookup Policy

- `none`
- Use local project docs and code. External lookup should not be necessary for
  this app-side integration slice.

## Review Notes

- The joining device must not become logged in from stale owner approval,
  authority-only local state alone, or a cached result-read.
- Do not smuggle history sync, contact sync, profile sync, or recovery into this
  slice.
- If disabled grant behavior is ambiguous, stop and route back through M8-013 or
  M8-012 rather than inventing app-only policy.
- Preserve reset/account-replacement safety around local protected saves.

## Completion Criteria

- [x] Authority-only paired state can complete into protected logged-in local
  state through fresh enabled-grant authority.
- [x] Device-owned protocol/request-inbox private state is generated and stored
  locally, not server-side.
- [x] Backend reachability registration is wired through M8-013 APIs with
  backend-canonical signed payload fields and bridge-only wire conversion.
- [x] Disabled/stale/replayed authority and partial-failure retry cases are
  covered by focused tests.
- [x] UI/product copy remains honest about future-only messaging and absent
  sync.
- [x] Live published SpacetimeDB smoke/dogfood was completed by M8-014A
  follow-up.


## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.

## Related contracts and review records

- [agent workflow](../../docs/agent-workflow.md)
- [agent implementation](../../docs/agent-implementation.md)
- [coding conventions](../../docs/coding-conventions.md)
