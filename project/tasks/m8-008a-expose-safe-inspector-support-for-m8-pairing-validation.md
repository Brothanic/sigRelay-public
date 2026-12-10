# M8-008A — Expose safe inspector support for M8 pairing validation

> V1 implementation was deleted by owner decision 5 (2026-11-10); source paths and live-validation results below describe that retired stack, not a runnable current product. See the [frozen tag](../../docs/frozen-references.md#retired-c09-v1-stack). Accepted requirements retain their stated scope.

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-008-implement-account-authority-only-second-device-pairing
- **Depends on:** M8-008 local implementation and review
- **Blocks:** closing M8-008 live UI/ADB/inspector dogfood
- **Multi-Agent:** required
- **Created:** 2026-06-15
- **Updated:** 2026-06-15

## Why This Task Exists

M8-008 has local implementation, broad Flutter gates, and adversarial review passing, but the full two-device ceremony still needs live validation. The current mcp-app-inspector integration can launch/build/inspect/screenshot Windows sigRelay and run an M8 protected-storage smoke, but it cannot yet drive or observe the M8 authority-only pairing ceremony end to end.

This task adds safe, cockpit-parity inspector support for the validation path without turning inspector or local agent tooling into a hidden account-authority grant minter.

## Current State

Closed on 2026-06-15 after the Android owner approved a fresh pairing request
and the Windows joining device accepted/finalized the result. The Windows device
remained authority-only with no messaging reachability or transitive device-add
power. The accepted implementation contract below keeps
the exact debug verbs, confirmation/privacy gates and nonclaims.

## Scope

- Add only fixed, allowlisted M8 inspector/debug verbs needed to drive or observe the normal ceremony.
- Preserve the app as the authority for request generation, owner approval, finalization, state persistence, and validation.
- Add mcp-app-inspector wrappers, operator-lease capabilities, schemas, cockpit parity where appropriate, and Windows dogfood support.
- Add sigRelay debug integration tests and mcp-app-inspector tests proving the verbs are fixed, bounded, lease-gated, and redacted.
- Run a cross-repo live validation path using Android plus Windows/inspector or another configured second device.

## Candidate Safe Verbs

The redev pass must confirm final names and payloads before implementation. Candidate shape:

- `app.integration.m8.authorityOnly.summary.read`
  - read-only redacted state summary;
  - exposes whether authority-only state exists and high-level capability/count/UX state only;
  - no grant list, key material, verifier, counter, pairing proof, signed envelope, or raw backend response.
- `app.integration.m8.pairingRequest.create`
  - drives the same app-side joining-device request creation path used by first-run UI;
  - returns only the user-transferable pairing request JSON that the UI would show/copy;
  - must not accept caller-provided grant ids, key ids, keys, verifier bytes, proof bytes, counters, capabilities beyond the normal fixed requested set, or arbitrary JSON.
- `app.integration.m8.pairingRequest.approve.confirmed`
  - drives the same owner-side approval handler used by `Add trusted device`;
  - requires an explicit `confirmed: true` and exact operator lease;
  - accepts only a bounded pairing request string/JSON and returns only the user-transferable owner result JSON.
- `app.integration.m8.pairingResult.accept.confirmed`
  - drives the same joining-device finalize/accept handler used by first-run UI;
  - requires explicit `confirmed: true` and exact operator lease;
  - accepts only a bounded owner result string/JSON and returns redacted success/failure state.

## Hard Non-Goals

- No direct grant mint/list/revoke/status methods.
- No backend-only shortcut around app-side signing, proof, result-read, protected storage, or state transitions.
- No arbitrary method forwarding, JSON tunneling, selector/coordinate automation fallback, shell commands, raw filesystem paths, URLs, HTTP bodies, headers, or caller-provided app integration methods.
- No exposure of private authority keys, public verifier bytes, proof digest internals, counters, mutation ids, signed envelopes, backend success receipt material, raw pairing session internals, device graph, grant count, platform, label, last-seen, or public device inventory.
- No message reachability, message fanout, retained ciphertext fanout, readable history sync, contact sync, recovery, login, controller authority, delegated send, or transitive paired-device authority.

## Required Gates

- sigRelay focused debug integration tests for all new app-side M8 verbs.
- sigRelay release/debug gate tests prove the verbs are unavailable in release or when debug integration is disabled.
- mcp-app-inspector typecheck and focused tool/schema tests.
- mcp-app-inspector operator lease denial/allowance tests for every new capability.
- Windows dogfood wrapper or cockpit path exercises at least the fixed wrapper plumbing.
- Full live ceremony dogfood through normal app-side handlers before M8-008 can close.

## Exact Next Step

No remaining action in this closed task. Its accepted requirements and claim
limits retain their scope; use the board and M8-023 for the current
cleanup/rebuild assignment. Historical execution directions are preserved in Git.

## Accepted Implementation Contract

### App-Side Debug Methods

Use app debug method names as `m8.*`; mcp-app-inspector exposes them as `app.integration.m8.*`.

#### `m8.authorityOnly.summary.read`

- Params: none.
- Backing: existing `_m8AuthorityOnlySummary()` path in `apps/flutter_app/lib/src/app_bootstrap.dart`.
- Return only a redacted summary:
  - whether authority-only state is present;
  - current UX mode/screen;
  - `messagingReady: false` for authority-only state;
  - coarse capability count or policy booleans only.
- Must not return account id, grant id, key id, verifier, private key, counter, pairing session id, proof, backend receipt, raw capability names, or decoded persisted state.

#### `m8.pairingRequest.create`

- Params: `{ confirmed: true }`.
- Backing: same path as first-run `Use existing account from another device`, currently `_createAuthorityPairingRequest()` / `createPendingAuthorityPairingAttempt(...)`.
- State guard: only valid when the app has no current messaging account and no authority-only paired state.
- Return only:
  - the exact user-transferable pairing request JSON text that the UI would show/copy;
  - `length`/`byteLength`;
  - `maxLength`;
  - `sensitive: true`;
  - `userTransferable: true`.
- Do not accept caller-provided grant id, key id, verifier, key material, capability list, counter, timestamps, proof bytes, or arbitrary ceremony JSON.

#### `m8.pairingRequest.approve.confirmed`

- Params:
  - `confirmed: true`;
  - `pairingRequestJson: string`.
- Input bound: non-empty trimmed JSON object string; max 32 KiB at inspector boundary and at least 8 KiB at app boundary unless implementation proves the current transfer artifact needs more.
- Backing: same owner-side approval path as Account Settings `Add trusted device`, currently `_addUserDeviceGrant(...)`.
- State guard: owner/current-account app state only; configured add-device grant service required.
- Return only:
  - the exact user-transferable owner result JSON text that the UI would show/copy;
  - `length`/`byteLength`;
  - `maxLength`;
  - `sensitive: true`;
  - `userTransferable: true`;
  - coarse `approved: true`.
- Move/reuse the UI result serialization helper so UI and debug output are identical.
- Do not return signed owner envelope internals, owner private/public authority material, pending add-grant state, proof digest, raw backend body, HTTP details, mutation ids beyond what already exists in the transfer artifact, or decoded field breakout.

#### `m8.pairingResult.accept.confirmed`

- Params:
  - `confirmed: true`;
  - `pairingResultJson: string`.
- Input bound: non-empty trimmed JSON object string; max 32 KiB at inspector boundary and at least 8 KiB at app boundary unless implementation proves the current transfer artifact needs more.
- Backing: same joining-device finalization path as first-run result acceptance, currently `_acceptAuthorityOnlyPairingResult(...)` / `finalizeAcceptedAuthorityOnlyPairing(...)`.
- State guard: joining-device state with pending pairing attempt; no current messaging account; finalizer configured.
- Return only redacted success/summary:
  - `accepted: true`;
  - `authorityOnly: true`;
  - `screen: authorityOnlyPairedAccount`;
  - `messagingReady: false`;
  - coarse capability count or policy booleans.
- Must not return persisted account id, grant id, key id, verifier, private key, counter, pairing session id, proof, backend receipt, or decoded owner result fields.

### mcp-app-inspector Tools

Add exact fixed tools with exact operator lease capability equal to tool name:

- `app.integration.m8.authorityOnly.summary.read`
- `app.integration.m8.pairingRequest.create`
- `app.integration.m8.pairingRequest.approve.confirmed`
- `app.integration.m8.pairingResult.accept.confirmed`

Rules:

- strict schemas; no `.passthrough()` for new M8 pairing outputs;
- no caller-provided `method` field;
- no generic forwarding;
- no caller-provided grant ids, capabilities, keys, counters, labels, backend URLs, paths, headers, commands, selectors, or recipes;
- broker path must verify `response.method === METHOD`;
- direct path must resolve configured project/app and check exact lease;
- response processing must allowlist output fields and drop/reject forbidden fields from fake app replies;
- cockpit may add fixed endpoints/buttons and an M8 pairing validation arm preset, but no freeform method box or arbitrary JSON tunnel.

### Dogfood Shape

Preferred first live validation:

1. Launch Windows sigRelay fresh through inspector as the joining device.
2. Inspector calls `app.integration.m8.pairingRequest.create` on Windows.
3. Android owner approves the returned request through normal UI or, after review, the fixed owner approval verb.
4. Inspector submits the owner result to Windows with `app.integration.m8.pairingResult.accept.confirmed`.
5. Inspector reads `app.integration.m8.authorityOnly.summary.read` on Windows and verifies authority-only state, `messagingReady: false`, and restricted capability posture.

Reverse path may be validated later: Android manually creates joining request, Windows/inspector approves as owner, Android accepts manually.

### Required Implementation Gates

- sigRelay debug handler tests for all four app-side methods.
- sigRelay tests proving malformed/empty/non-object/oversized JSON and missing/false confirmations are rejected.
- sigRelay tests proving unknown direct grant/list/revoke/status methods are denied.
- sigRelay redaction tests for returned summaries.
- mcp-app-inspector schema tests rejecting extra fields and forbidden caller-supplied ceremony internals.
- mcp-app-inspector lease tests proving exact capability required.
- mcp-app-inspector broker routing and response-method mismatch tests.
- mcp-app-inspector redaction tests using fake app replies with forbidden fields.
- Typecheck/gates in both repos.
- Fresh adversarial review of the cross-repo diff before live dogfood.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.
