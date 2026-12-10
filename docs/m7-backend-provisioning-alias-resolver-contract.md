# M7 Backend Provisioning and Alias Resolver Contract

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This document is the M7-003 backend contract for first-run account provisioning, default contact alias creation, send-time alias resolution, and generic sink behavior.

It refines `docs/m7-onboarding-identity-alias-reset-contract.md` without replacing it. If this document conflicts with M7-001 privacy decisions, M7-001 wins until both docs are explicitly reconciled.

## Goals

M7 backend provisioning must create a coherent single-device account bundle without requiring phone, email, username, password, recovery, or multi-device login.

M7 alias resolution must let senders submit encrypted first-contact requests through opaque contact aliases while preserving the M5/M7 anti-enumeration rule: normal sender behavior must not distinguish active aliases from unknown, retired, inactive, unavailable, private-denied, blocked, hidden, deleted, abandoned, or reset-local-account cases.

## Non-goals

This contract does not define:

- HTTPS/WSS enforcement details; M7-002 owns the transport baseline.
- Account-control canonical signing payloads, counter encoding, or key rotation; `docs/m7-account-control-signing-counter-contract.md` / M7-004 own those details.
- Product code implementation.
- Phone/email/password/recovery/multi-device access.
- Public searchable profiles or directories.
- Rich multi-alias management, expiry, single-use invites, or alias labels.
- Production controller pairing authority.

## Terminology

- **Account bundle:** Backend-created account state plus the client-local/private material needed to use it.
- **Internal `accountId`:** Backend canonical account identifier. It is not a contact code, link payload, QR payload, public lookup handle, or user-facing route.
- **Contact alias / alias token:** Opaque high-entropy lookup token shared as the contact code/link/QR payload.
- **Default alias:** The one M7 active contact alias exposed by profile/share surfaces for an account.
- **Active alias serving set:** The production resolver data set containing only aliases currently allowed to resolve to real request submission targets.
- **Request submission target:** Opaque backend target returned by alias resolution. It may route to a real request inbox or to a generic sink, but downstream sender behavior treats both uniformly.
- **Generic sink:** Privacy-preserving submit path for non-active or privately non-deliverable targets. Sinkness is never a client, sender, inspector, public-table, log/metric/audit, or normal downstream semantic class.

## Backend provisioning contract

### Operation shape

Conceptual reducer/API:

```ts
type ProvisionAccountRequest = {
  clientProvisioningId: string;
  protocolVersion: 'm7-single-device-v1';
  devicePublication: {
    endpointRoutingPublic: string;
    protocolPublicMaterial: string;
    publicationVersion: number;
  };
  requestInboxPublication: {
    targetToken: string;
    sealKeyId: string;
    sealPublicKey: string;
    algorithm: 'x25519-hkdf-chacha20poly1305-v1';
    publicationVersion: number;
  };
  accountControlVerifier: {
    keyId: string;
    algorithm: string;
    publicVerifier: string;
  };
};

type ProvisionAccountResponse = {
  status: 'created';
  accountId: string;
  currentEndpointRef: string;
  currentRequestInboxRef: string;
  defaultAliasToken: string;
  accountControlVerifierRef: string;
  createdAtMs: number;
};
```

The concrete implementation may split or rename these fields, but it must preserve the semantics below.

### Required backend-created bundle

A successful provisioning operation atomically creates:

- a generated internal `accountId`;
- one current endpoint/routing/publication record for this single-device account;
- one current request-inbox public seal target/material record;
- one stored account-control public verifier;
- one initial/default active opaque contact alias;
- enough backend-private linkage to resolve the active alias to a real request submission target.

The backend never receives or stores private message keys, request-inbox private keys, account-control private keys, local display names, local contacts, readable history, or plaintext message/request bodies.

### Client success boundary

From the product point of view, a local current account exists only after:

1. backend provisioning succeeds; and
2. the client persists local current-account/private state.

If local persistence fails after backend success, the backend account may be orphaned. M7 accepts orphan backend accounts because accounts are generated, non-identifying, and non-recoverable in this milestone.

The client must not enter a half-created local account state. Retry UX stays in onboarding until both backend success and local persistence succeed.

### Provisioning idempotency

`clientProvisioningId` should be treated as a best-effort duplicate-submission guard for short retry windows. It must not become a reusable login credential or recovery secret.

Acceptable M7 behavior:

- retrying the exact same in-flight provisioning submission may return the same created bundle when the backend can safely prove it is the same operation; or
- retrying may create another generated backend account if the prior result is unrecoverable to the client.

Either way, clients only adopt the account bundle they successfully persist locally.

## Alias token requirements

M7 alias tokens are generated by the backend during provisioning and by the future regenerate mutation.

Requirements:

- high-entropy random lookup material, at least 128 bits of security; 192+ bits preferred;
- optional product/version prefix such as `sr1_` is allowed;
- no embedded `accountId`, endpoint/device ID, request-inbox ID, creation time, lifecycle state, shard, region, sequence, rate-limit bucket, checksum-derived metadata, or availability proof;
- never reused;
- collisions retry by generating a fresh token before commit;
- syntactic validation must not reveal existence or lifecycle.

The token string stored in local contacts/share payloads is the only sender-side alias handle. Raw `accountId` migration is covered later in this document.

## Active alias serving set model

Production serving state for aliases is an active-set model:

```text
active_alias(aliasToken) -> accountId + current request-inbox/public target refs
```

The alias lifecycle portion of the normal sender request path may consult only the active serving set. It must not consult production tombstone, retired-alias, previous-owner, reset, or lifecycle-history tables to decide whether an alias miss was never-created versus previously-active.

Rules:

- an active alias maps to a candidate real request submission target before recipient-policy checks;
- deactivation/regeneration removes the old alias from the active serving set;
- every non-active lookup miss follows the same generic sink derivation/path;
- production serving code must not distinguish "never existed" from "previously active but now inactive";
- production logs, metrics, audit records, public/client-readable tables, and safe inspector summaries must not retain alias lifecycle labels for normal sender requests.

Recipient-policy or deliverability checks, such as blocked, request-disabled, private-denied, hidden/deleted-chat policy, or missing/unavailable request-inbox material, may be consulted only after an active alias hit identifies the candidate account/target. If those checks deny or cannot safely produce a real request target, the resolver must return a sink-shaped `requestSubmissionTarget` with the same sender-visible response shape as an active-set miss. These checks must not reintroduce alias lifecycle distinctions, sender-visible policy verdicts, notification differences visible to the sender, or production log/metric/audit labels exposed to ordinary clients.

Dev-only diagnostics may record lifecycle events only when explicitly non-production and excluded from normal serving data, production retention, normal clients, public tables, contact/share surfaces, and safe inspector summaries.

## Alias resolution contract

### Operation shape

Conceptual reducer/API:

```ts
type ResolveAliasRequest = {
  senderAccountRef: string;
  senderConversationRef: string;
  aliasToken: string;
  clientResolveId: string;
  requestedAtMs: number;
};

type RequestSubmissionTarget = {
  targetToken: string;
  sealKeyId: string;
  sealPublicKey: string;
  expiresAtMs: number;
  algorithm: 'x25519-hkdf-chacha20poly1305-v1';
};

type ResolveAliasResponse = {
  status: 'resolved';
  requestSubmissionTarget: RequestSubmissionTarget;
};
```

The response must not include status/verdict fields such as `active`, `retired`, `unknown`, `sink`, `accountExists`, `blocked`, `requestDisabled`, or `requestInboxMissing`.

### Active hit behavior

For an active alias, resolution returns an opaque request submission target backed by the account's current request-inbox public seal target/material.

The target must not expose raw endpoint IDs, internal account IDs, private protocol lineage IDs, request-thread IDs, sink/real classification, or backend lifecycle state.

### Miss and private-denial behavior

There are two backend reasons to return a generic sink-shaped request submission target:

1. **Active-set miss:** the syntactically valid alias has no active serving-set entry.
2. **Active-hit policy/deliverability denial:** the alias is active, but recipient policy or target availability must remain private from the sender.

Both cases return the same response shape and must remain indistinguishable to the sender.

The active-set miss path covers at least:

- syntactically valid but never-created aliases;
- aliases removed from the active serving set by Regenerate contact code;
- reset/abandoned accounts when no active alias remains;
- malformed-but-bounds-valid aliases after generic syntactic normalization.

The active-hit policy/deliverability denial path covers at least:

- accounts with unavailable/missing request-inbox material;
- request-disabled/private-denied targets;
- blocked, hidden, deleted-chat, and unavailable recipient-policy states.

Sink targets should be sender+alias+epoch scoped or otherwise designed to avoid both global sink-key reuse and per-miss expensive generation. The M5 request-phase encryption design remains the reference for sink target properties.

Suggested conceptual derivation:

```text
lookupKey = normalize(aliasToken)
active = active_alias_lookup(lookupKey)
if !active:
  bucket = HMAC(serverSinkSecret, senderAccountRef || lookupKey || epoch)
  return opaque target for bucket

candidate = current_request_target_for(active.accountId)
if recipient_policy_or_deliverability_denies(candidate, senderContext):
  bucket = HMAC(serverSinkSecret, senderAccountRef || lookupKey || epoch)
  return opaque target for bucket

return opaque target for candidate request inbox
```

This pseudocode is intentionally not a mandate for exact implementation; the mandate is the privacy behavior. In particular, both generic branches must return the same target shape and sender-visible behavior, and the policy/deliverability branch must not expose why it selected a generic target.

### Submit behavior after resolution

Downstream submission code receives only a `requestSubmissionTarget` and encrypted request envelope. It must not branch on a client-visible `sink` or `real` class.

Sinkness is an implementation detail, not a target type. No client-visible API, receipt, request target, `targetToken`, `sealKeyId`, public/client-readable row, notification result, metric label, audit reason, log field, or safe inspector summary may reveal or encode whether a submission target is real or sink-backed. Avoid names/classes such as `sink`, `dead_letter`, `fake`, `missing`, `retired`, `blocked`, `unknown`, or `request_disabled` anywhere outside explicitly non-production local validation diagnostics.

Conceptual flow:

```text
resolveAlias(aliasToken, senderContext) -> requestSubmissionTarget
seal request envelope locally to requestSubmissionTarget
submitRequest(requestSubmissionTarget, sealedEnvelope) -> submitted | try_later | local_or_transport_failed
```

`submitted` means accepted into real custody or generic sink behavior. It does not prove recipient existence, delivery, visibility, decryptability, or willingness to receive.

## Public/client-readable boundaries

Public/client-readable or app-facing state may expose:

- opaque alias token in the owner's own profile/share surface;
- opaque request submission target fields needed for local request-envelope sealing;
- sender-owned conversation refs and opaque receipt IDs;
- authorized recipient request-thread/ciphertext refs after authentication;
- internal `accountId` only in authenticated owner-local/internal surfaces needed to persist this device's current account state, never as the normal contact code/link/QR payload.

It must not expose:

- raw endpoint IDs as contact or request routing handles;
- alias active/inactive/retired/tombstone status;
- sink-vs-real classification;
- alias ownership maps to ordinary clients;
- account existence/discoverability verdicts;
- request-disabled/block/delete/hidden/private-denial state to senders;
- request-inbox private material;
- production lifecycle history that distinguishes retired from never-existed aliases.

Backend-private tables may store active alias mappings and account/public routing material needed to run the service. Private implementation tables still must not become public SQL/client-readable validation surfaces by accident.

## Regenerate contact code backend expectations

`docs/m7-account-control-signing-counter-contract.md` / M7-004 own account-control signing and replay protection. This contract only names the backend data semantics M7-004/M7-009 must preserve.

A future `regenerateDefaultAlias` mutation must:

- require account-control authorization;
- verify replay protection before applying changes;
- generate a fresh unique alias token;
- insert the new alias into the active alias serving set;
- remove the previous default alias from the active alias serving set;
- update the account's default alias pointer;
- apply new-alias insertion, old-alias removal, default pointer update, and account-control replay state advancement atomically.

“Retired” is product shorthand only. Production serving state must not retain a tombstone/history record that lets normal serving, logs, metrics, audit, public tables, or inspector summaries distinguish the old alias from an alias that never existed.

It must not:

- leave old and new default aliases active unless a later explicitly reviewed multi-alias feature changes M7 scope;
- return or publish retired/tombstone status to senders;
- notify holders of old links/codes;
- retain production serving history that lets normal sender requests distinguish retired from never-created aliases.

## Reset local account backend non-behavior

Reset local account is local-only in M7.

The client must not call backend account delete, account reset, alias retire, alias deactivate, request-inbox revoke, or lifecycle marking operations as part of Reset local account.

The backend should not infer reset from client absence. Old backend accounts and active aliases may continue to exist after local reset. The old install has merely lost local private/account-control state and therefore cannot decrypt, receive as before, or mutate that old account.

## Abuse and rate limiting

Rate limiting and abuse controls are allowed, but must not create alias/account lifecycle or existence oracles.

Allowed sender-visible limiting classes:

- sender-scoped burst/sustained limits;
- global/service backpressure;
- message size limits;
- transport/local failures before trusted backend acknowledgement.

Forbidden sender-visible limiting behavior:

- stricter or looser limits for unknown vs retired vs active aliases;
- error vocabulary tied to alias/account/request policy state;
- retry-after differences based on alias existence/lifecycle;
- logging/metrics labels retained in production that classify normal sender requests as `retired_alias`, `unknown_alias`, `blocked`, `request_disabled`, or `sink`.

Backend-private abuse defenses should prefer sender-scoped/global controls and coarse aggregate counters that do not preserve alias lifecycle distinctions. If future production abuse tooling needs more precision, it requires a new privacy review rather than quiet expansion through diagnostics.

## Migration from raw `accountId` contact codes

M6-era contact codes/links may still contain raw account IDs. M7 must migrate the normal share/import/send path to aliases.

Minimum M7 migration rules:

- new profile/share/contact-code/link/QR surfaces emit alias payloads only;
- imported M7 payloads store alias tokens locally and do no lookup until send;
- M6/raw-account payload support, if temporarily kept for dogfood compatibility, must be clearly classified as legacy/dev compatibility and must not be re-shared as the normal contact code;
- saving a legacy raw-account contact must not perform existence lookup at import time;
- first send from a legacy contact should either go through a compatibility resolver that preserves M5 phase-invariant behavior or require explicit migration to an alias before send;
- validation should prove no new M7 contact-share payload includes raw `accountId`, endpoint IDs, or request-inbox material.

Preferred implementation direction: when the owner opens the M7 profile/share surface after provisioning, the app only displays the current default alias. Existing local contacts that still store raw account IDs remain local compatibility records until they are replaced by alias-based contacts.

## Validation/TODO handoff

### M7-005 backend implementation

- Implement provisioning as one atomic reducer/transaction where possible.
- Create account, endpoint/publication, request-inbox publication, account-control verifier, and default active alias together.
- Add alias collision retry tests.
- Add public/client-readable table tests proving alias ownership/lifecycle/sink labels are not exposed.
- Keep private keys and plaintext out of backend state.

### M7-006 client/import/send implementation

- Update contact payload parsing and local storage to alias-first.
- Ensure import/open-link remains local-only with no backend lookup.
- Resolve alias only at send time.
- Treat `requestSubmissionTarget` as opaque; do not expose sink/real/verdict semantics in shared-core/app UI.
- Preserve legacy raw-account compatibility only behind explicit compatibility handling.

### M7-011 validation suite

Add scenarios for:

- provisioning success/failure/orphan tolerance;
- generated default alias shape and no embedded metadata;
- active alias send vs random alias send vs retired alias send response-shape equivalence;
- old alias after regenerate sinks generically and owner receives no notification;
- public SQL/client-readable inspection for absence of alias lifecycle and sink labels;
- reset local account causing no backend reset/delete/retire signal;
- rate-limit response equivalence across active, unknown, and retired alias attempts;
- no raw `accountId` in M7 contact-share links/QR/payloads.

## Related docs and tasks

- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-account-control-signing-counter-contract.md`
- `docs/m7-transport-security-baseline.md`
- `docs/identifier-privacy-model.md`
- `docs/message-request-state-api-contract.md`
- `docs/request-phase-encryption-design.md`
- `backend/spacetimedb/docs/boundaries.md`
- `backend/spacetimedb/docs/spacetimedb-backend-notes.md`
- `backend/spacetimedb/module/README.md`
- `project/tasks/m7-003-define-backend-provisioning-alias-resolver-contract.md`
- `project/tasks/m7-004-define-account-control-signing-counter-model.md`
- `project/tasks/m7-005-implement-backend-account-provisioning-default-alias.md`
- `project/tasks/m7-006-implement-alias-based-contact-payload-import-send-resolution.md`
- `project/tasks/m7-011-create-m7-onboarding-deferred-privacy-validation-suite.md`
