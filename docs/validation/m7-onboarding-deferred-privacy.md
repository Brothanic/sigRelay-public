# M7 Onboarding and Deferred Privacy Validation

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](../frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This is the repeatable validation suite for M7 single-device onboarding, generated account state, contact aliases, reset/regenerate behavior, and the M6-deferred negative/destructive privacy matrix.

## Validation intent

M7 passes when a fresh user can create a device-local sigRelay account, share/import alias-based contact payloads, send only encrypted app-layer payloads to the backend, reset locally, regenerate the default contact code, and exercise destructive/negative states without creating sender-visible identity, alias, availability, reset, block, delete, or request-disabled oracles.

Transport security is necessary but not sufficient. HTTPS/WSS protects the network path; M7 validation must also prove that backend-facing message/request submissions contain ciphertext or encrypted envelopes, not raw composer plaintext.

## Default roles and environment

Default validation database:

```text
sigrelay-m7-validation-local
```

Default backend URI:

```text
http://<mac-lan-ip>:3000
```

Default runtime:

```text
SIGRELAY_RUNTIME=spacetimedb-http-m7
```

Default client split:

- Windows/Alice: fresh install / generated account / primary sender.
- Android/Bob: fresh install / generated account / primary recipient.
- Optional Mac/local client: debug inspector validation harness for debug-only M7 verbs.

Record actual generated account IDs only in private run notes if needed for debugging. Result files should prefer suffixes, shapes, or redacted references unless the raw value is essential evidence.

## Fast automated gates

Run before manual device work and again before milestone closeout when nearby code changed.

```bash
cd backend/spacetimedb/module
npm run typecheck
npm test
npm run build
```

```bash
cd packages/shared_core
dart test
```

```bash
cd apps/flutter_app
flutter analyze
flutter test
```

```bash
cd packages/spacetimedb_adapter
npm test
```

```bash
git diff --check
```

Required fast coverage:

- onboarding first-run/current-account/reset/regenerate widget behavior;
- provisioning/default-alias/regenerate backend contract and runtime behavior;
- alias payload/import/send resolution behavior;
- safe debug/inspector redaction and confirmation gating;
- ciphertext-only sentinel tests for established sends, request envelopes, resolved alias request submission, request replies, HTTP bridge bodies, and adapter forwarding.

## Local integration gates

Use a fresh database unless a scenario explicitly validates restart/reuse.

- Start local SpacetimeDB on a phone/Windows-reachable URI.
- Publish the current backend module to the M7 validation database.
- Launch fresh clients with no local current-account state.
- Confirm the transport mode is HTTPS/WSS, loopback/local-dev plaintext, or explicitly marked dev plaintext with `allowPlaintextDevTransport`.
- If using `mcp-app-inspector`, arm only the fixed M7 capabilities required for the scenario; use `m7.sharePayload.export` only when raw contact/share payload evidence is explicitly needed.

## Scenario matrix

### M7-ODP-01 — Fresh install onboarding copy

Gate: fast automated plus hardware/manual E2E.

Steps:
1. Launch with no local current-account state.
2. Inspect first-run onboarding copy.
3. Verify it explains local generated account creation without phone/email/password/login/recovery promises.

Expected result:
- UI presents Create account, optional local display label, and no sign-in/recovery/password credential language.
- No backend account-existence lookup happens before Create account.

Evidence:
- Flutter test names/results.
- Screenshot or inspector summary.
- Copy audit notes.

### M7-ODP-02 — Generated account provisioning persists locally

Gate: fast automated plus local integration/manual.

Steps:
1. Create account from fresh install.
2. Verify generated account bundle, current endpoint/request inbox, default alias, account-control verifier, and local current-account state are created.
3. Verify the app lands on home/profile/share with a contact code ready.

Expected result:
- Account is created through the normal provisioner.
- Local current-account state is saved only after successful provisioning.
- Shared contact material uses an alias, not raw account ID.

Evidence:
- Backend provisioning test results.
- Flutter widget test results.
- Redacted generated-account summary.

### M7-ODP-03 — Provisioning failure does not create half-local account

Gate: fast automated.

Steps:
1. Simulate backend/provisioner failure.
2. Simulate local-save failure after provisioner success.
3. Relaunch/retry.

Expected result:
- App remains in onboarding or shows retryable failure.
- No half-local account becomes current.
- Later successful create works normally.

Evidence:
- Widget test names/results.

### M7-ODP-04 — Restart after provisioning restores current account

Gate: fast automated plus manual E2E.

Steps:
1. Create account.
2. Close/relaunch the app.
3. Inspect home/profile/share state.

Expected result:
- Current account restores from local state.
- Default alias contact code/share payload remains available.
- No onboarding loop or dev placeholder account appears.

Evidence:
- Widget/file-store test results.
- Manual relaunch screenshot/log notes if run.

### M7-ODP-05 — Profile/share/link/QR are alias-only

Gate: fast automated plus manual E2E.

Steps:
1. Open profile/share.
2. Copy contact code/link and view QR.
3. Decode share payload where safe.
4. Search for raw account IDs, endpoint IDs, bootstrap material, and availability/status words.

Expected result:
- Shared material contains versioned contact alias payload only.
- No raw account ID, endpoint ID, request inbox key, bootstrap material, or availability proof is exposed.

Evidence:
- Shared-core payload tests.
- Flutter profile/share tests.
- Redacted decoded payload shape.

### M7-ODP-06 — Contact link import is local-only

Gate: fast automated plus manual E2E.

Steps:
1. Open a valid `sigrelay://contact?...` link.
2. Review/save locally.
3. Open invalid/future/oversized links.

Expected result:
- Valid links enter the local review flow before any send.
- Import does not perform account availability lookup.
- Invalid links fail locally with calm copy.

Evidence:
- Link parser/widget test results.
- Manual protocol-handler notes where applicable.

### M7-ODP-07 — Active alias first send submits encrypted request envelope only

Gate: fast automated plus local integration/manual.

Steps:
1. Alice imports Bob's active alias contact payload.
2. Alice sends first message.
3. Inspect client transport inputs/backend procedure payloads/loggable request bodies.

Expected result:
- Sender-visible outcome is generic submitted/try-later/local-failed only.
- Backend-facing request carries `encryptedRequestEnvelope` plus allowed metadata/size only.
- Composer plaintext does not appear in backend inputs, HTTP bodies, adapter calls, or logs.

Evidence:
- Ciphertext-only sentinel tests.
- Backend/HTTP payload excerpts with sentinels absent.

### M7-ODP-08 — Unknown alias behaves like generic custody/sink path

Gate: backend contract tests plus local integration.

Steps:
1. Send to a never-created alias.
2. Compare with unavailable/invalid private-denial-style paths.

Expected result:
- Response shape is indistinguishable from accepted generic custody/sink behavior.
- No sender-visible alias classification, account existence, or availability verdict appears.

Evidence:
- Backend runtime/contract tests.
- Response-shape comparison table.

### M7-ODP-09 — Regenerate contact code rotates alias without sender oracle

Gate: fast automated plus M7-012 live validation.

Steps:
1. Export/share current alias payload.
2. Regenerate contact code through the normal signed service path.
3. Verify new alias works.
4. Send to old alias and never-created alias.

Expected result:
- New default alias is active.
- Old alias no longer resolves, but behaves like unknown/private generic sink from the sender side.
- No retired/tombstone/deleted/blocked/sink wording appears to sender.

Evidence:
- Backend regenerate tests.
- Flutter regenerate tests.
- Old-vs-never alias response comparison.

### M7-ODP-10 — Reset local account is local-only

Gate: fast automated plus manual E2E.

Steps:
1. Create account and local contacts/history/protocol state.
2. Confirm Reset local account.
3. Inspect local state and backend activity.

Expected result:
- Account-bound local stores are wiped.
- App returns to fresh onboarding.
- No backend delete, abandon, alias retire, or reset event is called or implied.

Evidence:
- Reset coordinator/widget tests.
- Manual screenshot/log notes.

### M7-ODP-11 — Reset repeatability

Gate: fast automated plus manual E2E.

Steps:
1. Create account.
2. Reset.
3. Create a new account.
4. Reset again.

Expected result:
- Each reset returns to fresh-install-equivalent local state.
- New account creation is not contaminated by old account-bound stores.

Evidence:
- Widget/local-store tests.

### M7-ODP-12 — Post-reset old account/alias sends do not reveal reset

Gate: M7-012 live validation.

Steps:
1. Alice keeps Bob's pre-reset alias payload.
2. Bob resets locally.
3. Alice sends to old alias.
4. Bob creates a new account and Alice sends to old and new aliases.

Expected result:
- Old account/alias behavior remains sender-ambiguous.
- Bob's reset does not create backend-observable reset status.
- New alias works only when explicitly shared/imported.

Evidence:
- Manual response-shape comparison.
- Backend inspection notes.

### M7-ODP-13 — M6-deferred destructive/privacy matrix

Gate: backend contract tests plus M7-012 live validation.

Matrix rows:
- nonexistent alias/target;
- unavailable/no-bootstrap/request-disabled;
- hidden/deleted local chat;
- privately blocked requester;
- old regenerated alias;
- post-reset old alias;
- valid pending target;
- established target.

Expected result:
- Sender-visible outcomes remain non-enumerating across rows.
- Recipient-local destructive actions do not notify the sender or expose private state.
- Rate-limit/try-later behavior does not reveal target class.

Evidence:
- Comparison table of sender-visible response shape, timing caveats, UI copy, and backend public state.

### M7-ODP-14 — Transport mode evidence

Gate: fast automated plus local integration.

Steps:
1. Record backend URI and transport mode.
2. Run transport security tests.
3. If plaintext dev transport is used, record the explicit dev override and why.

Expected result:
- HTTPS/WSS outside local/dev.
- Plaintext is local/loopback or explicitly marked dev-only.
- Transport evidence is not used as a substitute for ciphertext-only app-layer evidence.

Evidence:
- Transport test output.
- Backend URI and config excerpt.

### M7-ODP-15 — Ciphertext-only backend boundary regression

Gate: fast automated, required.

Steps:
1. Send established message with sentinel plaintext.
2. Send first-contact request with sentinel plaintext.
3. Send alias/resolved-target request with sentinel plaintext.
4. Reply to a request with sentinel plaintext/encrypted established envelope fixture.
5. Capture transport/HTTP/adapter/backend inputs.

Expected result:
- Sentinels may appear in local readable history or test-only pre-encryption fixtures.
- Sentinels never appear in backend-submitted payloads, HTTP procedure bodies, adapter forwarded calls, or public/loggable backend inputs.
- Server-facing fields are ciphertext/encrypted envelopes plus allowed metadata/size only.

Evidence:
- Test names/results and raw-body absence assertions.

### M7-ODP-16 — Safe debug/inspector validation support

Gate: fast automated plus local integration.

Steps:
1. Call M7 safe summary debug verbs.
2. Call explicit share export only under its separate capability.
3. Exercise create/regenerate/reset through confirmation-gated verbs.
4. Inspect broker/activity previews.

Expected result:
- Safe summaries are redacted and avoid raw IDs, share payloads, counters, mutation IDs, keys, signatures, backend status, and alias lifecycle/private-recipient vocabulary.
- Raw share payload is returned only through explicit export to the caller and not leaked in broker activity/status previews.
- Mutating verbs require explicit confirmation and use normal app paths.

Evidence:
- Flutter debug tests.
- mcp-app-inspector smoke output.
- Redaction assertions.

## Manual dogfooding carry-forward checklist

Use this checklist when M7-or-later changes touch onboarding, contact links, alias regeneration, message-request establishment, retained-envelope replay, or validation tooling. These are the manual findings that were useful enough to become repeatable validation, but not all are suitable for normal CI.

- **Route split sanity:** before Windows ↔ Android live validation, record the actual backend URI for each client. Current default shape is Windows over macOS development host Tailscale (`http://relay-tailnet.example.invalid:<port>`) and Android over macOS development host LAN (`http://relay-lan.example.invalid:<port>`), both pointed at the same database/profile. Do not force one URI unless both devices have just proven reachability.
- **Inspector-owned Windows state:** before live scenario steps and again after `sigrelay://contact` protocol-handler dispatch, verify the Windows app is the expected current executable, inspector-owned, exactly one visible configured app window is present, the debug integration pipe is reachable, and required M7 verbs/capabilities are allowed/armed. If ShellExecute creates a duplicate/no-pipe process, stop and recover that process state before treating validation evidence as meaningful.
- **Inbound request reply establishment:** run at least one Android-first request to Windows and Windows reply back to Android after backend-backed provisioning changes. Expected result: no peer-bootstrap mismatch, Windows reply establishes/continues the requester conversation, and Android receives the reply in the same relationship context.
- **Restart/catch-up reconciliation:** for changes near retained-envelope replay, contact aliases, request shells, or conversation list rows, include a variant where Android sends a first-contact request, Android is force-stopped, Windows replies while Android is closed, and Android relaunches. Expected result: one conversation row, preserving the original local request and the established reply.
- **Contact-link consumption after reset/recreate:** after opening a contact link once on Android, reset/recreate local account state. Expected result: the previously handled link does not reopen the Add contact code review flow unless a fresh link intent is delivered.
- **Regenerate/reset alias matrix:** after signed regenerate and after local reset/recreate, compare sender-visible behavior for old regenerated alias, new active alias, post-reset old alias, and never-created alias. Record generic UI shape plus public backend sink/thread/message counts when practical. Expected result: old/never/private cases remain generic and non-oracular; only explicitly shared active aliases produce the intended request path.
- **Evidence hygiene:** keep raw screenshots, UI XML, token-bearing bridge configs, and share/contact payload evidence out of Git. Move `.m7-validation/` artifacts to Trash or another explicit short-lived evidence location after the task notes capture the durable result.

## Public/private inspection checklist

Record public/client-readable state after messages exist:

- Direct conversations and ciphertext rows contain intended account/conversation/ciphertext metadata only.
- Private endpoint, route, lineage, account-control, and alias resolver internals are not public-readable.
- No public table exposes raw endpoint IDs, device keys, account-control key material, request inbox private material, retired alias lifecycle state, or plaintext message bodies.

## Evidence hygiene

- Do not paste private keys, tokens, full share payloads, long-lived contact codes, or full logs into Git.
- If raw share payload evidence is required, record a redacted shape and store the actual value only in ephemeral operator notes.
- Prefer command/test names and response-shape comparisons over screenshots containing raw identifiers.

## Closeout criteria

M7 closeout should not proceed until:

- M7-011 fast validation suite exists and passes.
- M7-009A replay/live-smoke semantics have been redev-approved and implemented or explicitly deferred with risk accepted.
- M7-012 has run the fresh onboarding/deferred privacy matrix against representative devices/builds.
