# M8-009 — Implement minimal paired-device disable/revoke

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-009-implement-minimal-paired-device-disable-revoke
- **Depends on:** M8-008
- **Unblocks:** broader multi-device dogfood; later transitive paired-device authority
- **Multi-Agent:** required
- **Created:** 2026-06-12
- **Updated:** 2026-06-19

## Why This Task Exists

Adding a trusted device without any escape hatch is a serious one-way trust decision. M8-008 may omit full product-grade device management, but broader multi-device dogfood should not proceed without at least a minimal way for an existing trusted device to disable a paired user-device grant.

## Terminology Note — 2026-06-23

This task uses the historical "paired-device" wording from M8-007/M8-008.
Under the M8-011 account-access vocabulary, it is the minimal disable escape
hatch for devices added through **credentialless trusted-device enrollment**.
It is not a complete synced device-management model, credential-login model, or
recovery model.

## Scope

- Define and implement a minimal account-authority signed disable/revoke operation for a paired `user_device` grant.
- Disable future account-authority mutations from the revoked/disabled grant.
- Preserve the privacy rule that the backend does not expose a public device graph.
- Keep UI minimal and honest: revocation prevents future authority but cannot erase data already stored on the other device.
- Keep local labels/audit state local unless a later task deliberately syncs device labels.
- Add validation for disabled-grant mutation rejection, replay/idempotency, non-enumerating failures, and debug/inspector redaction.

## Out of Scope

- Full device-management UX.
- Public device inventory.
- Remote data wipe.
- Erasing readable history, contacts, protocol state, request-inbox material, or other data already copied to the revoked device.
- Recovery, password login, controller authority, or transitive authority.

## Exact Next Step

After M8-008 lands, run a short redev pass to choose the minimum disable/revoke operation shape and UX needed before broader multi-device dogfood.

## ReDev Decision

M8-009 uses **Disable trusted device** as the product action name and `disable_user_device_grant` as the backend operation name. "Revoke" remains shorthand only. Product copy must say disabling blocks future account-authority mutations from the paired device and does not wipe, log out, notify, delete history, delete contacts, remove protocol state, or manage synced devices.

The backend must retain a private disabled tombstone on `accountAuthorityGrant` instead of deleting grant rows. Disabled grant IDs, key IDs, and public verifiers remain reserved so they cannot be re-minted or reused. The grant table remains private and must not become a device graph, grant list, grant count, grant status, or inspector/debug management surface.

The first-device grant may receive a narrow `account.authority.user_device.disable` capability. M8-008 paired grants do not receive that capability, and M8-009 does not introduce transitive authority. A non-disabled issuer with the disable capability may disable another `user_device` grant for the same account only when the target grant was created by the M8 add-device operation. Self-disable, disabling the original/first grant, wrong-account targets, already-disabled targets, random grant guesses, and stale/future counters must fail through the existing generic account-authority failure shape.

The signed mutation must bind environment, account ID, issuer grant/key, required capability, exact next counter, client mutation ID, operation kind, target grant ID, and the target key/pairing evidence available from the owner-local approval record.

The shared account-authority gate must reject disabled issuer grants, and `finalizeAuthorityOnlyPairing` must reject disabled joining grants so a not-yet-finalized paired device cannot be resurrected after the owner disables it.

Owner-side target selection is local-only. M8-009 records protected local audit entries for paired devices approved by this install going forward, including only the target fields needed to disable later and local UI labels/status. It must not add a backend list, grant status endpoint, public inventory, synced label, inspector grant-management shortcut, or paste-by-grant-id fallback. Already-paired dogfood grants that were not recorded locally are not supported by this slice; temporary accounts can be re-paired after M8-009 starts recording local approval records.

Validation must cover backend success/failure/replay/privacy cases, disabled-grant future mutation rejection, disabled joining-grant finalization rejection, grant/key/verifier non-reuse, local pending-disable persistence and reset clearing, UI copy boundaries, and debug/inspector denial of direct grant mint/list/revoke/status methods.

## Progress Log

### 2026-06-19 — Started

- M8-008, M8-008A, and M8-008B are complete, so this task is ready to start.
- The project owner approved using the required multi-agent workflow and explicitly asked the development manager not to fall back to main-session implementation.
- First phase is a narrow design/redev agent pass to propose the minimum revoke/disable backend, local-state, UX, and validation shape before implementation workers are launched.

### 2026-06-19 — ReDev agents reconciled

- Read-only design and adversarial agents agreed on a private disabled-tombstone backend shape, local-only owner target records, no backend/device graph, no grant deletion, no remote wipe claim, and central disabled-grant rejection.
- Resolved the target-selection blocker by choosing local protected approval records going forward and explicitly not adding a backend list or paste-by-grant-id fallback for already-paired temporary dogfood grants.
- Ready to launch disjoint backend and client implementation workers.

### 2026-06-19 — Implemented, reviewed, and gated

- Backend implementation added `disable_user_device_grant` with a private disabled tombstone on `accountAuthorityGrant`, first-grant-only `account.authority.user_device.disable`, central disabled-issuer rejection, disabled joining-grant finalization rejection, and reserved disabled grant/key/verifier reuse protection.
- Client/shared-core implementation added owner-local approved paired-device records, pending disable attempts, disable signing/service/bridge wiring, Account settings local-only disable UI, and reset/debug/copy boundaries.
- Initial implementation workers both hit `Native hook relay unavailable` after partial edits. The development manager did not fall back to main-session implementation; clean narrower workers finished backend and client stabilization.
- Adversarial review found one blocking retry gap: if the backend committed disable but the response was lost, exact retry failed and stranded the local pending disable. A focused backend worker fixed exact duplicate replay by storing and returning the accepted disable response only when request digest, client mutation ID, and operation kind match; same-counter different payload and non-exact disabled-target retries still fail generically.
- Review found no public/device graph, grant list/status/count, synced labels, paste-by-grant-id fallback, debug/inspector grant management endpoint, or remote-wipe claim.
- Gates passed:
  - `npm test -- --test-name-pattern="M8 disableUserDeviceGrant"` in `backend/spacetimedb/module`;
  - `npm run typecheck` in `backend/spacetimedb/module`;
  - `npm test` in `backend/spacetimedb/module` (63 tests);
  - `npm run build` in `backend/spacetimedb/module`;
  - focused Flutter M8/debug/bridge tests in `apps/flutter_app`;
  - full `flutter test` in `apps/flutter_app` (169 tests);
  - `flutter analyze` in `apps/flutter_app`;
  - `dart test` in `packages/shared_core` (37 tests);
  - `dart analyze` in `packages/shared_core`;
  - `git diff --check`.

## Closeout

M8-009 is complete. Broader multi-device dogfood can now proceed with a minimal
trusted-device disable escape hatch. M8-010 was later suspended; M8-011 owns the
next account-access product-model redev before any broader trusted-device
capability implementation proceeds.

### 2026-06-22 — Android owner-side dogfood after closeout

- Published a fresh local `sigrelay-m8-validation-local` database to the already-running SpacetimeDB server on `127.0.0.1:3001`; Android reachability to `http://relay-lan.example.invalid:3001` passed.
- Launched Android debug build `m8-009-dogfood-20260622` with `spacetimedb-http-m8` and debug integration enabled; app-side `status.read` advertised the expected fixed M8 methods and no direct grant-management method.
- Reset Android local state, generated a normal joining-device pairing request through `m8.pairingRequest.create`, reset back to owner state, created a fresh owner account, and approved the saved request through `m8.pairingRequest.approve.confirmed`. Approval returned only transfer metadata and redaction policy, not grant internals.
- Account settings showed the owner-local trusted-device record under "Trusted devices added here" with local-only/no-remote-wipe copy. The real UI `Disable` flow showed the required confirmation copy and completed successfully.
- Post-disable UI showed "Disabled trusted device" and explicitly stated future authority is blocked while no remote wipe, logout, notification, history deletion, contact deletion, or protocol-state removal was performed.
- App-side direct debug grant-list probe `m8.accountAuthority.grant.list` was denied as `methodNotAllowed`.
- Public SQL against `account_authority_grant` was denied because the table is private, while `st_table` showed the table exists as `user/private`; no backend device graph/list surface was exposed through public SQL.
- Limitation: the Windows joining-device MCP bridge was not reachable from the Mac. The attempted address (`http://relay-tailnet.example.invalid:8787/mcp`) served a Python `SimpleHTTPServer` directory listing. Full two-device "disabled joining grant cannot finalize/use future authority" live proof remains pending until the correct Windows MCP bridge URL/host is exposed.

### 2026-06-23 — Windows disabled-joining finalization proof

- Recovered the Windows MCP bridge by using the Windows Tailscale address `windows-tailnet.example.invalid` instead of the macOS development host address. MCP handshake identified `mcp-app-inspector`, `project.list` returned the configured `sigrelay` project, and `app.integration.status.read` on `flutter-windows-debug` advertised the expected fixed M8 verbs.
- Reset only the Windows sigRelay local account through `app.integration.m7.localAccount.reset.confirmed`, returning it to first-run onboarding. Created a fresh Windows joining-device M8 pairing request through `app.integration.m8.pairingRequest.create`.
- Relaunched Android against local SpacetimeDB `sigrelay-m8-validation-local` with build label `m8-009-dogfood-20260623`, debug integration enabled on TCP port `57831`, and confirmed `status.read` advertised the M8 verbs.
- Android owner account `M8 Dogfood Android Owner` approved the Windows request through `m8.pairingRequest.approve.confirmed`. The Android Account settings UI then showed the new active trusted-device row.
- Disabled the newly approved Windows trusted device through the real Android Account settings UI. The confirmation copy stated that disabling blocks future account-authority mutations and does not remotely wipe, log out, notify, delete history, delete contacts, remove protocol state, or manage a full synced device list.
- After disable, Account settings showed both trusted-device rows as `Disabled trusted device` with the expected future-authority-blocked/no-wipe copy and no active Disable button for the new row.
- Attempted to finalize the already-disabled Windows pairing result through `app.integration.m8.pairingResult.accept.confirmed`. The call failed as expected (`Debug integration method failed` surfaced through the inspector), and a follow-up `m8.authorityOnly.summary.read` on Windows reported `present: false`, `authorityOnly: false`, `screen: firstRunOnboarding`, `messagingReady: false`, and `capabilityCount: 0`.
- This closes the live-validation gap from 2026-06-22: a joining device whose grant is disabled after owner approval but before local finalization cannot finalize into authority-only state or gain future authority.
