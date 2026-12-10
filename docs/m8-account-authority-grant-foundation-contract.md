# M8 Account-Authority Grant Foundation Contract

This document is the normative M8-002 contract for reshaping the current M7
single-device account-control authority into an explicit account-authority grant
foundation.

The first slice is intentionally narrow. It changes the authority model without
adding new usable account powers.

## Goals

- Represent the current install as one typed account-authority grant.
- Preserve current M7 product behavior:
  - one existing user device;
  - no reusable login;
  - no account recovery;
  - no second user device;
  - no retained-message fanout;
  - no production controller authority;
  - current Regenerate contact code, Reset local account, alias sink, request
    submission, and first-contact anti-enumeration behavior.
- Define the first-slice grant fields, verifier shape, capability model, signed
  envelope binding, replay/idempotency rules, privacy boundaries, and validation
  gates before implementation.
- Reserve future grant concepts only as design space. Future grant types must
  not become accepted schema, API, debug verbs, or product promises in this
  slice.

## Non-Goals

M8-002 does not define or authorize:

- password login, sessions, logout, or server-mediated account access;
- recovery grant, recovery status, restore account copy, or total-device-loss
  handling;
- second-device pairing, multi-device sync, retained ciphertext fanout, or
  device inventory;
- production controller grants;
- controller send, contact mutation, account mutation, or grant-management
  authority;
- public grant listing, grant status, device status, recovery status,
  revocation status, controller status, or account existence checks;
- backend account deletion, backend reset, abandoned-account markers, lost-device
  markers, or server-side reset notifications;
- protected local authority storage implementation. M8-003 owns that companion
  contract.

## Terminology

**Account-authority grant**

A backend-private record saying that one trusted principal may perform specific
account-authority operations for one account.

**Grant type**

The kind of trusted principal. The first slice implements exactly one grant
type:

```text
user_device
```

Future grant types such as `controller`, `recovery`, or additional user-device
forms are reserved design space only. They must not be accepted by first-slice
reducers, schemas, clients, debug integration, or inspector tooling.

**Grant id**

An opaque high-entropy identifier for the trusted principal. It names which
grant is acting.

**Key id**

An opaque verifier lookup identifier. It names which public verifier/key
material is used to check a signed mutation.

`grant_id` and `key_id` must be distinct concepts. A grant is an authority
relationship; a key is verifier material. Future key rotation may change a
grant's verifier without changing which trusted principal the grant represents.

**Capability**

A typed app-owned permission constant. Capabilities are product/security
concepts, not provider strings, arbitrary method names, RPC routes, debug verbs,
or wildcard scopes.

## First-Slice Authority Model

The first slice models the current M7 account-control authority as one
`user_device` grant.

```text
account
  -> user_device grant
       -> public verifier
       -> capability set
       -> per-grant replay/idempotency state
```

The client-local private side holds:

```text
grant_id
key_id
private signing key
public verifier
next local counter
pending signed mutation retry state
```

This first grant is not a login credential, recovery credential, message
encryption key, request-inbox key, protocol/session key, transport credential, or
controller token.

## First-Slice Grant Fields

The first-slice backend-private grant record must represent:

```text
account_id
grant_id
grant_type
key_id
algorithm
public_verifier
capabilities
last_applied_counter
last_applied_client_mutation_id
last_applied_operation_kind
last_applied_request_digest
last_applied_response_json
created_at_ms
updated_at_ms
```

Field requirements:

- `account_id` binds the grant to one account.
- `grant_id` is an opaque random identifier with at least 128 bits of entropy.
- `grant_type` is exactly `user_device` in the first slice.
- `key_id` is an opaque verifier lookup id distinct from `grant_id`.
- `algorithm` identifies the current account-authority signature algorithm.
- `public_verifier` is verification material only. No private grant material is
  backend-readable.
- `capabilities` contains app-owned constants only.
- `last_applied_*` fields are per-grant replay/idempotency state.
- `created_at_ms` and `updated_at_ms` are backend-private metadata.
- `revoked_at_ms` or an equivalent tombstone marker is optional future
  backend-private state. The first slice does not expose revocation, does not
  implement grant revocation, and does not promise permanent tombstone
  retention.

Device labels are local-only in this slice. The backend must not store or expose
human labels such as "phone", "laptop", or "the project owner's macOS development host" for the
first-slice grant.

## Capability Model

The first-slice capability set must be narrow.

Required initial capability:

```text
account.alias.default.regenerate
```

This authorizes the existing M7 Regenerate contact code behavior only.

Forbidden capability forms:

- `*`
- `admin`
- `account.*`
- arbitrary provider-defined strings;
- arbitrary method names;
- generic RPC scopes;
- debug or inspector verb names;
- controller-style action names;
- recovery or restore powers;
- grant-list, grant-mint, grant-revoke, or grant-status powers.

Capability checks must happen inside the signed authority path. A valid signature
without the required operation capability must not mutate account state.

## Signed Mutation Envelope

The first M8 signed mutation envelope is the M8 account-authority successor to
the M7 account-control signed mutation. It must preserve the M7 safety
properties while naming the authority as a grant.

The signed payload must bind at least:

```text
protocol
domain
protocol_version
environment_id
account_id
grant_id
key_id
grant_type
counter
client_mutation_id
required_capability
operation_kind
operation_payload
```

Signing rules:

- Use deterministic canonical encoding.
- Sign domain-separated bytes, not ad hoc JSON strings.
- The digest/idempotency key is over the exact canonical signed bytes.
- Verification must bind the account, grant, key, environment, operation,
  required capability, counter, client mutation id, and payload bytes together.
- A signature valid for one account, grant, key, environment, capability,
  operation, counter, or payload must not authorize another.

The first-slice operation mapping is:

```text
operation_kind: regenerate_default_alias
required_capability: account.alias.default.regenerate
```

The first operation must preserve the M7 `expectedCurrentDefaultAliasToken`
semantics and current alias privacy behavior.

## Replay And Idempotency

Replay state is per grant.

Required behavior:

- A new accepted mutation must use the exact next counter for that grant.
- Counter state must advance atomically with the mutation effect.
- The same counter with a different canonical payload must be rejected without
  mutation.
- Exact duplicate idempotency may return the stored response only when the
  canonical signed request bytes match the last accepted request for the same
  grant.
- Idempotency responses are private account-authority receipts. They must not
  become history lookup, alias lifecycle lookup, public receipt metadata,
  recovery material, or sender-visible target classification.
- A counter, digest, or client mutation id from one account, grant, key,
  capability, environment, or operation must not authorize another.

### Fresh Signed Result-Read Retry

M7 exact duplicate retry recovers a response-lost mutation by resubmitting the
same signed mutation envelope. That prevents a second mutation, but the backend
cannot distinguish a legitimate retry from a replay of captured signed bytes.
For the current regenerate operation, this is bounded by local pending-envelope
sensitivity, transport protection, and the private owner-only nature of the
response.

M8 should preserve exact mutation idempotency for mutation ordering while
separating response recovery from mutation replay when practical. The preferred
hardening shape is a fresh signed result-read envelope for the already-applied
mutation receipt.

Conceptual operation:

```text
operation_kind: account_authority_result_read
required_capability: account.alias.default.regenerate
original_counter
original_client_mutation_id
original_request_digest
signed_at_ms
```

Requirements:

- The original mutation still uses the exact next per-grant counter.
- The original mutation effect is still applied at most once.
- A result-read retry must be freshly signed by the same current grant/key, or a
  contractually equivalent still-authorized grant/key if a future reviewed key
  rotation design allows that.
- The result-read signature must bind the account, grant, key, environment,
  original counter, original client mutation id, original request digest,
  required capability, result-read operation kind, and `signed_at_ms`.
- `signed_at_ms` is a signed sanity/audit field for the retry request. It does
  not replace counters, digest matching, or idempotency state.
- The backend may reject absurd far-future timestamps and may later define a
  broad stale-window policy for result reads, but it must not create a tight
  clock-synchronization dependency for normal retries.
- Replaying only the old mutation envelope must not be sufficient to retrieve a
  sensitive stored response once the fresh result-read path is implemented.
- The result-read path must not become a general mutation history API. It may
  retrieve only the bounded last accepted receipt, or another explicitly
  reviewed bounded receipt window.

## Revocation Stance

The first slice does not implement revocation.

Contract stance:

- Missing, deleted, revoked, malformed, wrong-account, wrong-key,
  wrong-capability, and wrong-counter grants all fail closed.
- Externally, authority failures must remain privacy-preserving.
- Grant ids and key ids are high entropy and must never be intentionally reused.
- Verifier material must not be reused across grants.
- Signed envelopes must bind the full authority context listed above.

Backend-private revoked tombstones are allowed as future implementation/audit
state, but they are not required for first-slice correctness and must not become
an API surface.

If a future task implements revocation, it must separately define:

- whether revoked tombstones are retained;
- their retention/compaction policy;
- which minimal fields they retain;
- how owner-authorized diagnostics see revocation;
- how public/sender-visible surfaces remain indistinguishable from other
  authority failures.

## Privacy Boundaries

Backend-private only:

- grant inventory;
- grant ids and key ids outside authenticated owner-authority flows;
- public verifiers;
- capability sets;
- replay/idempotency state;
- revocation state;
- grant audit/diagnostic state;
- migration mapping from M7 account-control state.

Owner-local only in the first slice:

- device labels;
- local authority inventory display text;
- private signing key material;
- next local counter;
- pending signed mutation retry state.

Never public/sender-visible/safe-inspector-visible:

- whether an account exists;
- whether a grant exists;
- grant count;
- device count;
- current grant status;
- revoked status;
- recovery availability;
- controller availability;
- pairing availability;
- key ids, grant ids, counters, signatures, mutation ids, or public verifiers;
- request-policy, block, retired-alias, lost-device, reset, or unavailable
  distinctions.

Before ownership is proven, failures must collapse to a generic authority
failure. Precise diagnostics are allowed only after valid current-grant
authorization and must still avoid exposing unrelated accounts, grants, devices,
controllers, recovery state, or sender-visible target classifications.

## M7 Migration Mapping

Existing M7 account-control state maps to exactly one first-slice
`user_device` grant.

Required mapping:

```text
M7 account id                  -> account_id
M7 account-control key id       -> key_id
M7 public verifier              -> public_verifier
M7 signing algorithm            -> algorithm
M7 account-control authority    -> one user_device grant
M7 counter/idempotency state     -> per-grant replay/idempotency state
M7 local private key state       -> local private grant material
M7 pending regenerate retry      -> pending account-authority mutation retry
```

Migration must not:

- require re-onboarding;
- rotate contact aliases;
- change share payloads;
- expose raw `account_id`;
- expose `grant_id` or `key_id` in contact codes, QR payloads, links, sender
  receipts, public tables, or safe inspector summaries;
- change Reset local account behavior;
- change Regenerate contact code behavior;
- change alias sink behavior;
- change request submission UX;
- change first-contact anti-enumeration behavior.

## Reset Local Account

Reset local account remains local-only.

Reset must wipe this install's local account-authority private material and
local account-bound state according to the protected-storage contract in M8-003.

Reset must not create or imply:

- backend account deletion;
- backend account reset;
- grant revocation;
- lost-device marker;
- abandoned-account marker;
- recovery status change;
- public account lifecycle event;
- sender-visible alias lifecycle distinction.

After reset, the old account remains unrecoverable by this install unless a
future reviewed recovery/pairing contract explicitly adds a new authority path.

## Forbidden Surfaces

The first slice must not add:

- list grants;
- list devices;
- grant status;
- device status;
- recovery status;
- controller status;
- revoke grant;
- mint grant;
- pair device;
- restore account;
- login;
- logout/session;
- password/passphrase credential;
- recovery secret;
- retained message fanout;
- backend account delete/reset;
- lost-device report;
- public device inventory;
- public grant inventory;
- debug grant mint/list/revoke/exercise;
- generic account-authority RPC;
- arbitrary method forwarding;
- counter bypass.

## Debug And Controller Boundary

Existing local agent tooling/mcp-app-inspector integration remains validation/debug tooling.

It must not:

- mint, hold, list, revoke, or exercise production grants;
- map debug controller ids or inspector tokens to account-authority grants;
- bypass account-authority counters or capability checks;
- expose grant inventory, verifier state, counters, signatures, mutation ids, or
  authority diagnostics through safe summaries;
- become production controller authority by naming accident.

Production controller grants require their own future contract.

## Required Validation Gates

Downstream implementation must include gates for:

- backend public/private inspection proving grant/verifier/replay state is not
  public or client-readable;
- authority negative matrix covering unknown account, wrong grant id, wrong key
  id, bad signature, stale counter, future counter, wrong environment, wrong
  capability, cross-grant, cross-account, cross-operation, and malformed payload
  failures;
- exact duplicate idempotency and same-counter/different-payload rejection;
- if the fresh signed result-read retry path is implemented, captured old
  mutation-envelope replay must not retrieve the stored sensitive response, while
  a freshly signed matching result-read retry does retrieve it without
  reapplying the mutation;
- capability mismatch rejection without mutation;
- M7 migration compatibility for Regenerate contact code, Reset local account,
  alias sink behavior, request submission UX, and first-contact
  anti-enumeration;
- sender privacy matrix comparing active alias, random alias, retired alias,
  reset/lost local account, blocked, request-disabled, missing request inbox,
  and unavailable authority state for equivalent sender-visible response shape
  and rate-limit class;
- reset/wipe behavior for local private grant material and pending signed
  mutation state;
- debug/release gates proving production builds cannot enable grant minting,
  generic IPC, counter bypass, or controller send authority;
- redaction checks for debug summaries and task/log output.

Protected-storage implementation cannot be claimed until M8-003 defines the
local storage and wipe contract and Android/Windows behavior is validated or
documented against official platform/library docs.

## Downstream Handoff

M8-003 must define protected local authority storage and wipe semantics before
M8-004 implements this grant foundation.

M8-004 may implement only the existing-device `user_device` foundation described
here. Anything that adds recovery, second-device pairing, controller authority,
revocation APIs, grant listing, or public status surfaces is out of scope.
