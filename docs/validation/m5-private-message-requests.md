# M5 Private Message Requests Validation Draft

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](../frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This is the initial validation draft for the planned M5 milestone: private message requests and P0 privacy cleanup. It should be revised during M5-001 redev before being used as a final closeout checklist.

## Validation intent

M5 passes when Android and Windows can use a real message-request flow without weakening M4 privacy guarantees:

The implementation contract is `docs/message-request-state-api-contract.md`; validation should treat that document as the source of truth for M5-002 state/API/privacy semantics.


- first contact is represented as pending request UX, not raw bootstrap leakage;
- request responses do not reveal account existence, bootstrap availability, block state, or request policy to an untrusted sender;
- recipient-side request handling can reply, add-to-contacts/allow, delete chat, or block without creating a crisp oracle;
- established routes still use relationship route + CRDH semantics;
- raw endpoint IDs remain hidden from normal app-facing flows and public/client-readable backend state;
- user-facing chat behavior remains usable under bursts, rapid sends, restart, and catch-up.

## P0 coverage

M5 validation must explicitly cover the current P0 deferred decisions:

1. **First-contact anti-enumeration and privacy gate**
   - Nonexistent target, unavailable target, disabled-request policy, delete-chat dismissal, and block should not be distinguishable to the untrusted sender through response shape, app state, or send acknowledgement timing beyond intended server-custody acknowledgement.
2. **Non-enumerating encrypted first-message requests**
   - M5 should implement a bounded encrypted request-phase message path after a dedicated M5 design task chooses the safe construction.
   - Validate the construction end-to-end and prove it does not create a bootstrap/prekey/account-existence oracle.
   - The path must support multiple encrypted pre-acceptance messages in the same pending request thread, not just a single first-message blob.
   - M5 validation defaults: 16 KB plaintext body cap per message, 20 messages/minute burst limit per sender, 100 messages/hour sustained limit per sender, 7 day pending request retention, and no hard request-thread message count cap.
   - Limit values should be configurable/tunable rather than hard-coded product truths: message size caps, burst/sustained rate limits, retention windows, and storage pressure thresholds should be adjustable later based on real usage/abuse pressure.
   - Tests should override these defaults with lower values when useful so limit behavior can be exercised cheaply and deterministically.
   - Sender-visible limit behavior must be phase-invariant: request-phase, privately allowed, established, deleted-chat, blocked, unavailable, request-disabled, and nonexistent paths must not differ in a way that reveals which phase/state Alice is in.
   - Prefer Alice-scoped/global rate limits: Alice may be told she is rate limited and should try again later, but that response must not depend on Bob's existence or relationship/request state.
   - Bob should receive all messages the server accepted for delivery/visibility under his own policy; rate limiting should reject/defer Alice's excess sends before acceptance rather than silently hiding accepted messages from Bob.
   - Any remaining limitations should be documented as follow-up hardening, not used as a default reason to push the entire feature out of M5.
3. **Opaque delivery endpoint handles vs concrete protocol device IDs**
   - Public/client-readable state and app-facing DTOs must not expose raw endpoint IDs as routing handles.
   - CRDH/relationship-route/protocol-lineage boundaries must remain intact.

## Fast automated gates

Run before hardware/manual validation:

- Backend privacy/request contract tests:

  ```bash
  cd backend/spacetimedb/module
  npm test
  ```

- Backend type/build gates:

  ```bash
  cd backend/spacetimedb/module
  npm run typecheck
  npm run build
  ```

- Shared core tests:

  ```bash
  cd packages/shared_core
  dart test
  ```

- Flutter static/tests gate:

  ```bash
  cd apps/flutter_app
  flutter analyze
  flutter test
  ```

- Validation helper/script checks, if M5 adds helpers:

  ```bash
  bash -n scripts/validation/<helper>.sh
  git diff --check
  ```

## Agent-assisted continuation notes

For live Android/Windows validation, use `docs/validation/agent-driven-device-testing.md` as the operational runbook. The 2026-05-15 run proved the following important process updates:

- Use the `mcp-app-inspector` cockpit **Set M5 profile** button or exact MCP equivalent `validation.m5_profile.set` to update Windows Alice's bounded M5 DB/account Dart-defines profile, then rebuild `flutter-windows-debug` before `app.launch`; do not ask the operator to restart the cockpit just to change environment variables.
- Keep `app.launch` narrow: callers provide only `projectId`/`appId`; no arbitrary command, args, env, paths, or shell text.
- Clear Android app-local state with `adb shell pm clear com.example.flutter_app` and use unique account IDs for fresh evidence.
- Use `%s` rather than `%20` for spaces with `adb shell input text`.
- Store artifacts under `${SIGRELAY_EVIDENCE_DIR}/m5-matrix-YYYY-MM-DD/` and update the result file as the run proceeds.

## Scenario matrix draft

### M5-MR-01 — Fresh backend and client setup

Gate: local integration plus hardware/manual E2E.

Steps:
1. Publish current backend to a fresh validation database.
2. Launch Windows/Alice and Android/Bob against the same database.
3. Record accounts, locators, endpoint suffixes, backend URI, database identity, branch, and commit.

Expected result:
- Both clients initialize cleanly.
- No stale local state contaminates the request scenarios unless explicitly testing durability.

Evidence:
- Commands, database name/identity, device names, screenshots/log excerpts.

### M5-MR-02 — Alice sends encrypted request-phase messages

Gate: hardware/manual E2E plus backend contract tests.

Steps:
1. From fresh non-established state, Alice initiates contact with Bob and includes the first encrypted request message body.
2. Before Bob replies/allows, Alice sends at least one additional encrypted request-phase message into the same pending request thread.
3. Record Alice UI state after each send.
4. Inspect public/client-readable backend state.

Expected result:
- Alice sees an ambiguous server-custody/request-sent state for each pre-acceptance send, not proof that Bob exists, saw the request, decrypted anything, or accepted it.
- Repeated pre-acceptance sends append to the same pending request thread rather than creating confusing duplicate requests.
- Alice does not receive raw endpoint ID, arbitrary fake bootstrap material, or Bob-specific bootstrap material through an oracle-shaped response.
- Public state exposes no raw endpoint IDs.

Evidence:
- Alice screenshot/log.
- Public SQL or evidence helper excerpt.

### M5-MR-03 — Bob sees inbound request

Gate: hardware/manual E2E.

Steps:
1. Open or refresh Android/Bob after Alice's request.
2. Confirm Bob sees the inbound request in the intended UI surface, including the decrypted request-phase message sequence when policy allows local visibility.
3. Confirm ordering/catch-up for multiple pre-acceptance messages.
4. Confirm Bob can distinguish local request actions: reply/send first message, add to contacts/allow, delete chat, and block.

Expected result:
- Bob sees a pending inbound request only when policy allows local display.
- Bob can decrypt/read Alice's request-phase message sequence in the allowed path.
- Bob's local visibility does not imply Alice gets a reciprocal proof.

Evidence:
- Bob screenshot/log.
- Notes on available actions.

### M5-MR-04 — Reply establishes route; add/allow stays private

Gate: hardware/manual E2E plus backend contract tests.

Steps:
1. Bob replies to Alice's pending request.
2. Confirm the relationship route transitions to established and Alice receives the reciprocal message.
3. Send messages both directions after establishment.
4. Separately exercise add-to-contacts/allow without replying.

Expected result:
- Reply/send first message is the explicit reciprocal signal that establishes the visible conversation.
- Add-to-contacts/allow privately authorizes the route but does not notify Alice or resolve Alice's ambiguity by itself.
- Established sends use CRDH/private-route semantics.
- Both clients can read messages after the reciprocal path is used.

Evidence:
- Screenshots/logs from both clients.
- Public/private SQL snippets showing allowed public state and private route state denial.

### M5-MR-05 — Delete chat/block stays non-enumerating to sender

Gate: backend contract tests plus hardware/manual E2E where feasible.

Steps:
1. Exercise recipient delete-chat/block/request-deny behavior.
2. Observe Alice's app state and any subsequent send/request attempts.
3. Compare with nonexistent or unavailable target behavior.

Expected result:
- Alice does not receive a crisp `deleted`, `rejected`, `blocked`, `recipient_exists`, `recipient_missing`, or `bootstrap_unavailable` oracle unless M5 deliberately defines an explicit recipient-sent response.
- Delete chat is recipient-local dismissal only; if Bob wants to ignore a request, he can leave it alone or delete the chat.
- Block privately prevents future messages from the same account while preserving sender-side ambiguity.
- Previously-issued stale CRDH/request handles sink-ACK or remain ambiguous according to M4/M5 privacy rules.

Evidence:
- Automated test names/results.
- Manual screenshots/logs if run.
- Comparison table of response shapes.

### M5-MR-06 — Nonexistent/unavailable target probes

Gate: backend contract tests and local integration probes.

Steps:
1. Initiate request to nonexistent target/account/locator.
2. Initiate request to an unavailable/no-bootstrap/request-disabled fixture if available.
3. Compare to the valid-but-not-yet-accepted target path.

Expected result:
- Response shape remains pending/server-accepted and non-enumerating where required.
- No fake bootstrap material is returned.
- Sink/dead-letter records do not create public state that reveals the target class.

Evidence:
- Procedure calls/probe commands.
- Response excerpts.
- Public SQL inspection.

### M5-MR-07 — Endpoint/device abstraction exposure audit

Gate: fast automated plus local integration.

Steps:
1. Run static/test searches for raw endpoint ID exposure in app-facing DTOs and public views.
2. Query public/client-readable backend state after request and established traffic.
3. Attempt private table reads through unauthenticated/public SQL.

Expected result:
- Public/app-facing state uses account IDs, relationship route IDs, request state, conversation IDs, and CRDHs where intended.
- Raw endpoint IDs remain private backend routing state.
- Private endpoint/lineage/route metadata rejects public reads.

Evidence:
- Search/test output.
- SQL excerpts.
- Private-table denial messages.

### M5-MR-08 — Encrypted request-phase negative validation

Gate: backend contract tests plus hardware/manual E2E where feasible.

Steps:
1. Send a first request with an encrypted body from Alice.
2. Send one or more additional encrypted request-phase messages before Bob replies/allows.
3. Confirm Bob can decrypt/display the sequence if the request is locally visible.
4. Run negative probes proving nonexistent, unavailable, no-bootstrap, request-disabled, deleted-chat, privately allowed, established, and blocked paths do not create bootstrap/prekey/account-existence oracles across repeated sends or limit responses.
5. Exercise Alice-scoped/global rate limiting using low test override values and confirm Alice receives the same rate-limit response shape regardless of Bob's state.
6. Confirm messages accepted before rate limiting remain visible/retrievable to Bob according to Bob's own policy rather than being silently hidden because Alice is pre-acceptance.
7. Confirm sink/dead-letter behavior for encrypted request-phase message bodies is indistinguishable from the sender side.

Expected result:
- The implemented encrypted request-phase message path is private, interoperable, supports repeated pre-acceptance sends, keeps sender-visible limit behavior phase-invariant, and does not rely on fake libsignal bootstrap material.

Evidence:
- Test names/results, screenshots, and design/deferred-decision links.

### M5-MR-09 — Restart, catch-up, and chat UX regression gates

Gate: fast automated plus hardware/manual E2E.

Steps:
1. Restart one or both clients after pending request creation.
2. Restart after request acceptance/establishment.
3. Validate readable history/request state after restart.
4. Repeat M4 chat UX gates: burst autoscroll, rapid composer focus, catch-up opens at newest, intentional scroll-up preservation.

Expected result:
- Request and established conversation state survive restart as designed.
- Chat UX remains usable under realistic message bursts and catch-up.

Evidence:
- Flutter test command/results.
- Screenshots/recordings/logs from Android and Windows.

### M5-MR-10 — Evidence capture and closeout

Gate: all.

Steps:
1. Fill a result file under `docs/validation/results/`.
2. Record pass/fail/deferred for each scenario.
3. Record limitations separately from blockers.
4. Recommend closeout, rerun, or split blockers first.

Expected result:
- Future readers can reconstruct what M5 claimed and what was actually validated.

Evidence:
- Completed result file and artifact paths.
