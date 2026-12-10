# M2-007 — Add backend bootstrap and prekey coordination

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager
- **Branch:** task/m2-007-backend-bootstrap-prekey-coordination
- **Depends on:** M2-002, M2-004
- **Unblocks:** M2-008
- **Created:** 2026-04-24
- **Updated:** 2026-04-28

## Why This Task Exists
- M2 needs a real backend bootstrap flow for known-counterparty session establishment.
- This task exists to add the minimal backend coordination material for account locator resolution, device public material, and one-time prekey handling without bloating the server role.

## Scope
- Implement the backend-side public bootstrap coordination required for M2.
- Add the minimum storage and API/reducer flow for:
  - account locator resolution
  - device public identity material
  - signed prekeys
  - one-time prekeys
  - bootstrap bundle response
  - prekey consumption semantics chosen in `M2-002`
- Keep backend state restricted to permitted public/bootstrap material and ciphertext-visible coordination data.

## Out of Scope
- Plaintext message handling.
- Private key storage.
- Broader discovery/message-request systems.
- Multi-device fanout beyond what M2 honestly needs.

## Current Plan
1. Use the M2 contract record shapes and bootstrap rules.
2. Add the narrowest backend support needed for real first-contact bootstrap.
3. Keep the server role minimal and honest.

## Last Confirmed Checkpoint
- M2 defines lean account/device/prekey record shapes and a minimal bootstrap bundle.
- One-time prekey consumption should preferably happen atomically on first encrypted send, with a documented simpler fallback if needed.

## Manager Handoff Note — 2026-04-28
- Important boundary from the project owner review: this task is where backend-visible public endpoint mapping is implemented, not where private/real libsignal device state becomes backend-owned.
- Backend should map known account locator/account ID to the current opaque `endpointId`, public identity key, signed prekey material, and public one-time prekeys.
- The Rust bridge/local device remains responsible for mapping sigRelay `accountId + endpointId` into libsignal internal `ProtocolAddress`/device state and for keeping private keys, registration ID, sessions, ratchets, and trust state local.
- Do not add public device inventory, labels, raw libsignal device IDs, or backend-owned protocol state unless a concrete M2 implementation constraint is documented.

## Questions This Task Must Answer
- What exact backend schema/reducer/API changes are required for the bootstrap path?
- Can the preferred prekey-consumption semantics be implemented cleanly, or should the documented fallback be used?
- What validation/logging is needed to keep the behavior honest during M2?

## Suggested Starting Direction
- Keep the backend stupid in the flattering sense.
- Store only what the protocol/bootstrap flow actually needs.

## Exact Next Step
- Completed for M2-007. Next downstream work is M2-008 end-to-end validation against the new backend bootstrap/public-material path.

## Relevant Files
- `backend/spacetimedb/`
- `docs/architecture.md`
- `project/tasks/m2-002-define-m2-protocol-contract.md`
- `project/tasks/m2-004-define-protocol-engine-interface-and-state-contract.md`
- `project/tasks/m2-007-add-backend-bootstrap-and-prekey-coordination.md`

## Completion Criteria
- The backend can serve the M2 bootstrap bundle for known-counterparty flow.
- Public/prekey material storage and consumption behavior match the M2 contract.
- The server remains limited to coordination/public material rather than protocol ownership.

## What Changed
- Extended `backend/spacetimedb/module/src/index.ts` with private M2 coordination tables:
  - `accountLocator` for derived `locatorLookupValue -> accountId` mapping
  - `accountEndpoint` for one current opaque `endpointId` per account and its published public bootstrap material
  - `endpointOneTimePrekey` for current public one-time prekeys scoped to that endpoint
- Added backend bootstrap/publication procedures:
  - `publishEndpointBootstrap`
  - `resolveBootstrapBundleByLocator`
  - `getBootstrapBundleForAccount`
- Preserved the M2 endpoint boundary:
  - backend stores and returns only public bootstrap material plus opaque endpoint/account mapping
  - backend does not store private keys, registration-private state, libsignal sessions, ratchets, trust decisions, or raw libsignal device IDs
- Tightened `submitCiphertextEnvelope` so M2 protocol-visible routing metadata can be enforced without changing the M1 envelope schema:
  - if the envelope does not carry M2 protocol metadata keys, existing M1 behavior remains unchanged
  - if it does carry M2 protocol metadata, backend validates `senderAccountId -> senderEndpointId` and `recipientAccountId -> recipientEndpointId` against the current endpoint mapping
  - if the envelope is a first-send `prekey` message and references a one-time prekey id, backend consumes that prekey atomically inside the same transaction before inserting the ciphertext envelope
- Updated backend docs in:
  - `backend/spacetimedb/README.md`
  - `backend/spacetimedb/docs/boundaries.md`
  - `backend/spacetimedb/module/README.md`
  so the durable repo guidance now describes current opaque endpoint mapping/public bootstrap material instead of a generic device-registry concept.

## Exact Prekey Consumption Behavior Chosen
- Chosen behavior for M2: **atomic consume-on-first-encrypted-send**.
- `resolveBootstrapBundleByLocator` and `getBootstrapBundleForAccount` return the current available one-time prekey, if any, but do **not** consume it.
- `submitCiphertextEnvelope` consumes the referenced one-time prekey only when:
  - `sigrelay_protocol_message_kind = prekey`
  - `sigrelay_protocol_sender_endpoint_id` and `sigrelay_protocol_recipient_endpoint_id` are present and match the current backend endpoint mapping
  - `sigrelay_protocol_referenced_one_time_prekey_id` is present and still exists for the recipient endpoint
- If that referenced prekey has already been consumed, the ciphertext submission is rejected instead of silently accepting a duplicate first-contact use.

## M2 Contract Adjustment Captured Here
- The backend publication/bootstrap shape now also stores `registrationId` plus public Kyber prekey material.
- This was not added as extra product state for convenience; it is the concrete public-material requirement imposed by the upstream libsignal `PreKeyBundle` contract already documented in `M2-005`.

## Validation
- coding agent initially reported validation blocked by local tooling/runtime limits, but manager-side verification installed the backend module dependencies locally and reran the static/build checks.
- Fixed the TypeScript row typing issue surfaced by verification in `listEndpointOneTimePrekeys` / `takeOldestOneTimePrekey`.
- Passed backend validation from `backend/spacetimedb/module/`:
  - `npm exec -- tsc -p tsconfig.json --noEmit`
  - `spacetime --config-path /tmp/sigrelay-spacetime-cli.toml build`
- This task still does **not** claim live publish/call validation against a running SpacetimeDB instance; downstream M2-008 should perform the real runtime bootstrap/encrypted-message validation.
