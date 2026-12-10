# M7 Account-Control Signing and Counter Contract

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This document is the M7-004 contract for account-control signing, replay protection, and owner-authorized account/routing mutations.

It refines `docs/m7-onboarding-identity-alias-reset-contract.md` and `docs/m7-backend-provisioning-alias-resolver-contract.md`. If this document appears to broaden M7 into login, recovery, multi-device access, controller pairing, or account deletion, that interpretation is wrong; those tracks remain deferred.

## Goals

M7 account control must let this device authorize narrow backend account/routing mutations without introducing phone, email, username, password, reusable login, account recovery, multi-device access, or controller authority.

The immediate M7 mutation this contract enables is **Regenerate contact code**: create a fresh default contact alias, remove the old default alias from the production active alias serving set, and return the fresh alias to the authenticated owner device.

The design must:

- use a dedicated account-control signing key generated during provisioning;
- bind every signed mutation to the account, key, operation, protocol version, and environment;
- reject replayed, skipped, cross-account, cross-operation, and cross-environment mutations;
- apply mutation effects and replay-state advancement atomically;
- keep account-control authority separate from message E2E, request-inbox, transport, controller, recovery, and future multi-device authority;
- preserve M7 alias privacy: sender-facing resolution/submission never learns whether an old alias was regenerated, unknown, blocked, unavailable, or sink-backed.

## Non-goals

This contract does not define or implement:

- login, logout, reusable sessions, password credentials, or account recovery;
- multi-device counters, fanout, shared administration, or device revocation;
- account deletion or backend reset;
- key rotation beyond replacing the whole local account in a later explicitly reviewed design;
- production controller pairing authority;
- transport-security enforcement, which belongs to M7-002;
- message E2E/session or request-inbox encryption protocols.

## Authority model

M7 uses one account-control signing keypair for each generated single-device account.

- The client generates the keypair during account provisioning.
- The backend stores only the public verifier, key id, algorithm id, and replay state.
- The private signing key stays local on this install.
- Possession of the local private key plus local current-account state is the only M7 authority for account-control mutations.
- Losing or resetting that local state means the old backend account cannot be mutated from this install.

The account-control key is not a user identity credential in the product sense. User-facing copy must not call it a login key, password, recovery key, credential, session key, controller key, admin key, or device grant.

## Key lifecycle

### Provisioning

M7 provisioning includes an account-control verifier publication:

```ts
type AccountControlVerifier = {
  keyId: string;
  algorithm: 'ed25519-account-control-v1';
  publicVerifier: string;
};
```

Requirements:

- `keyId` is opaque random lookup material with at least 128 bits of entropy.
- `publicVerifier` is the raw Ed25519 public key encoded as base64url without padding, or an equivalently strict implementation encoding.
- The backend pins the verifier algorithm stored for the account and must not select algorithms from untrusted payloads alone.
- The backend never receives or stores the private signing key.
- The account-control verifier is stored as backend-private account state unless a later reviewed client need requires a narrower public surface.

### Local persistence

The client persists:

- internal `accountId`;
- account-control private key;
- account-control `keyId` and algorithm id;
- local next counter state;
- enough pending-mutation state to safely retry a response-lost mutation.

The private key and local counter state are account-tied state and must be wiped by Reset local account.

### Reset local account

Reset local account performs no backend account-control mutation. It only wipes local state.

After reset:

- the old backend account may still exist;
- the old default alias may still exist unless explicitly regenerated before reset;
- the local install has lost authority to mutate the old account;
- there is no M7 recovery path for the lost account-control private key.

## Canonical signed mutation envelope

M7 signed mutations use Ed25519 over deterministic, domain-separated bytes.

Recommended signature input:

```text
sigrelay.account-control.mutation.v1\n
<canonical-payload-json>
```

For M7, `lastAppliedRequestDigest` is the base64url-without-padding SHA-256 digest of the exact domain-separated signature input bytes:

```text
SHA-256("sigrelay.account-control.mutation.v1\n" || canonical-payload-json-bytes)
```

Implementations must not digest the parsed object, pretty-printed JSON, transport envelope, signature string, or reducer-specific database row. If a later implementation changes the digest algorithm or signed byte format, it must version the payload/protocol and update this contract.

The canonical payload JSON must use a strict deterministic encoding such as RFC 8785 / JCS canonical JSON, UTF-8 encoded. If the implementation chooses a different canonical byte format, it must preserve the same security properties and document the exact bytes signed.

The decoder/verifier must reject:

- duplicate fields;
- unknown fields for the current payload version unless explicitly versioned;
- null-vs-missing ambiguity;
- alternate encodings for the same semantic value;
- numeric coercion and floating point values;
- map-order ambiguity;
- Unicode normalization surprises;
- signature verification over bytes that differ from the semantic fields applied by the reducer.

Envelope shape:

```ts
type AccountControlSignedMutationEnvelope = {
  envelopeType: 'sigrelay.accountControlSignedMutation.v1';
  payload: AccountControlMutationPayload;
  signatureAlgorithm: 'ed25519-account-control-v1';
  signature: string;
};
```

Payload shape:

```ts
type AccountControlMutationPayload = {
  payloadType: 'sigrelay.accountControlMutation.v1';

  protocol: 'sigrelay';
  domain: 'account-control-mutation';
  protocolVersion: 'm7-single-device-v1';
  environmentId: string;

  accountId: string;
  keyId: string;
  counter: string;
  clientMutationId: string;

  operation: AccountControlOperation;
};
```

Field requirements:

- `signature` is the raw 64-byte Ed25519 signature encoded as base64url without padding. Decoders must reject non-canonical encodings, wrong lengths, padding variants, and alternate textual encodings.
- `environmentId` binds the signature to one backend namespace/database/environment so dev/staging signatures cannot be replayed against production or another deployment.
- `accountId` binds the mutation to the account being changed.
- `keyId` binds the mutation to the verifier stored for that account.
- `counter` is a decimal unsigned 64-bit integer string with no leading zeroes; the first accepted mutation is `"1"`.
- `clientMutationId` is opaque random client-generated idempotency material with at least 128 bits of entropy. It is not an auth secret, recovery handle, login credential, or durable mutation-history query key.
- `operation.kind` domain-separates each mutation type so signatures for one operation cannot authorize another.

The backend must verify that `keyId` and `signatureAlgorithm` match the verifier stored for `accountId` before applying any mutation. Algorithm mismatch, unknown key id, unknown account id, bad signature, or malformed canonical payload must not mutate state or advance counters.

## Supported M7 operations

M7 supports this account-control operation:

```ts
type AccountControlOperation =
  | RegenerateDefaultAliasOperation;

type RegenerateDefaultAliasOperation = {
  kind: 'regenerateDefaultAlias';
  expectedCurrentDefaultAliasToken: string;
};
```

`expectedCurrentDefaultAliasToken` prevents a stale local UI from silently rotating an already-changed default alias. Exact duplicate retry handling, described below, must return the stored prior success before re-checking current-alias preconditions.

A successful response is authenticated owner-visible state, not sender-visible alias-resolution state:

```ts
type RegenerateDefaultAliasResponse = {
  status: 'regenerated';
  accountId: string;
  defaultAliasToken: string;
  appliedCounter: string;
  clientMutationId: string;
};
```

No sender-facing API may expose this mutation result, old-alias lifecycle, sinkness, or alias ownership.

## Counter and replay model

The backend stores per-account account-control replay state. Conceptual private state:

```ts
type AccountControlState = {
  accountId: string;
  keyId: string;
  algorithm: 'ed25519-account-control-v1';
  publicVerifier: string;

  lastAppliedCounter: string;
  lastAppliedRequestDigest: string | null;
  lastAppliedClientMutationId: string | null;
  lastAppliedOperationKind: string | null;
  lastAppliedResponseJson: string | null;

  createdAtMs: number;
  updatedAtMs: number;
};
```

`lastAppliedCounter` starts at `"0"` when provisioning creates the account-control state.

The backend accepts only:

1. the exact next counter, `lastAppliedCounter + 1`; or
2. an exact duplicate retry of the last accepted signed mutation, identified by the same canonical signed-payload digest at `lastAppliedCounter`.

The backend rejects:

- lower counters unless they are the exact stored last-applied duplicate;
- the same counter with different payload bytes or digest;
- skipped/future counters;
- global counters shared across accounts;
- client-only replay protection;
- non-atomic counter advancement.

## Exact duplicate idempotency

M7 must support exact duplicate idempotency for the last accepted account-control mutation.

Reason: if `regenerateDefaultAlias` succeeds but the response is lost, the old alias has already been removed from the active serving set and the new alias may be unknown to the client. Exact duplicate retry lets the owner device recover the successful response without applying another rotation.

Rules:

- Store the digest of the canonical signed payload and the owner-visible response/result for the last accepted mutation.
- If the client resubmits the exact same signed payload and `counter === lastAppliedCounter`, return the stored response without reapplying the mutation and without advancing the counter.
- If the same counter is used with any different payload, operation, client mutation id, signature input, or digest, reject it.
- Idempotency storage is for owner-authorized mutation retry only. It must not become a queryable mutation history, alias lifecycle table, login session, or recovery mechanism.

The client should serialize local account-control mutations and persist pending mutation state until it receives a final success or retryable failure.

## Reducer validation order

A reducer handling account-control mutations should follow this order or an equivalent security-preserving order:

1. Parse envelope and enforce bounds.
2. Parse payload with strict current-version schema.
3. Require `payloadType`, `protocol`, `domain`, `protocolVersion`, and `environmentId` to match the current backend environment.
4. Load account-control state by `accountId`.
5. Require `keyId` and algorithm to match the stored verifier for that account.
6. Reconstruct canonical payload bytes.
7. Verify Ed25519 signature over the domain-separated signature input.
8. Parse `counter` as unsigned 64-bit decimal string with no leading zeroes.
9. If `counter === lastAppliedCounter` and the signed-payload digest matches `lastAppliedRequestDigest`, return `lastAppliedResponseJson` idempotently.
10. Require `counter === lastAppliedCounter + 1`.
11. Validate operation-specific preconditions.
12. Apply operation effects, advance `lastAppliedCounter`, and store idempotency receipt in one transaction/reducer atomic unit.

Failed verification, malformed payloads, precondition failures, stale counters, future counters, and algorithm/key mismatches must not partially apply mutations or advance replay state.

## Regenerate contact code semantics

A valid `regenerateDefaultAlias` mutation must atomically:

- verify account-control signature and replay state;
- verify `expectedCurrentDefaultAliasToken` matches the account's current default alias pointer and that this alias is currently active for the same account in the active alias serving set, unless returning an exact duplicate stored success;
- generate a fresh globally unique alias token;
- insert the fresh alias into the production active alias serving set;
- remove the previous default alias from the production active alias serving set;
- update the account's default alias pointer;
- advance account-control replay state;
- store the exact-duplicate idempotency receipt;
- return the fresh default alias to the authenticated owner device.

Alias generation collisions retry inside the transaction/atomic reducer before commit.

The mutation must not:

- leave old and new aliases active in M7;
- create production retired/tombstone/history serving state;
- notify holders of old links/codes;
- expose old-alias status to senders;
- produce sender-visible `retired`, `not found`, `blocked`, `request disabled`, `sink`, or lifecycle vocabulary.

After regeneration, senders using the old alias see the same generic active-set miss/sink-shaped behavior as senders using syntactically valid never-created aliases.

## Error and privacy boundaries

Owner-authorized mutation APIs may return precise owner-local mutation errors such as malformed request, bad signature, stale counter, future counter, environment mismatch, or current-alias precondition mismatch. These errors are not sender-facing alias resolution verdicts.

These precise owner mutation errors are limited to the account-control mutation surface. They must not become sender-visible, public-table-visible, safe-inspector-visible, or available through alias resolution/submission APIs.

Even so, production logs, metrics, audit records, public/client-readable tables, safe inspector summaries, and sender-visible APIs must not expose alias lifecycle or sink/real classifications for normal sender requests.

Forbidden sender-facing or safe-inspector vocabulary remains:

- `retired_alias`, `alias_unknown`, `alias_inactive`, `previously_existed`, `tombstone`;
- `sink`, `dead_letter`, `fake`, `missing_target`;
- `blocked`, `request_disabled`, `private_denied`, `hidden`, `deleted_chat`;
- `account_missing`, `account_reset`, `account_abandoned`.

Backend-private validation diagnostics may use precise labels only when explicitly non-production and excluded from normal serving data, production retention, normal clients, public/client-readable tables, contact/share surfaces, and safe inspector summaries.

## Backend storage and public boundaries

Private backend state may include:

- account-control verifier and replay state;
- last exact-mutation digest/response for idempotent retry;
- active default alias pointer;
- active alias serving set;
- account/public routing material needed to operate the service.

Public/client-readable or sender-facing state must not expose:

- account-control private keys, ever;
- account-control counters or mutation history;
- account-control public verifier unless a later reviewed client need explicitly requires it;
- alias ownership maps;
- retired/tombstone/lifecycle state;
- sink-vs-real classification;
- account existence/discoverability verdicts.

The backend must not retain production serving state that lets normal alias resolution distinguish “never existed” from “previously active but removed.”

## Future-deferred work

Before extending this model to multi-device, recovery, controller pairing, device revocation, account deletion, key rotation, or shared administration, sigRelay needs a new authority model review.

Known future issues intentionally not solved by M7:

- concurrent counters from multiple authorized devices;
- rotating account-control keys without losing control;
- revoking lost devices;
- account deletion semantics and sender privacy;
- account recovery without turning the account-control key into a password;
- controller capability grants, audit, and revocation.

## Validation and implementation handoff

### M7-005 backend provisioning

- Generate/store account-control verifier state atomically with account provisioning.
- Initialize `lastAppliedCounter = "0"`.
- Store verifier only; never store the private key.
- Ensure account-control state is backend-private and not public/client-readable.
- Validate duplicate/malformed verifier behavior and algorithm/key id constraints.

### M7-009 Regenerate contact code

- Implement signed `regenerateDefaultAlias` using this envelope.
- Verify canonical payload and Ed25519 signature.
- Enforce exact-next counter and exact-duplicate idempotency.
- Atomically replace the active default alias and replay state.
- Ensure same-counter different payload, stale counter, future counter, bad signature, cross-account, cross-operation, and cross-environment attempts fail with no mutation.
- Ensure old alias is removed from the active serving set without production tombstone/history serving state.

### M7-011 validation suite

Add tests/scenarios for:

- valid signed regenerate succeeds and returns a fresh default alias;
- old alias follows the same generic active-set miss / sink-shaped behavior as a syntactically valid never-created alias after regenerate;
- exact duplicate signed regenerate returns the same response and does not create another alias;
- same counter with different payload is rejected;
- lower counter replay is rejected;
- higher counter gap is rejected;
- cross-account payload is rejected;
- cross-operation/domain payload is rejected;
- cross-environment payload is rejected;
- algorithm/keyId mismatch is rejected;
- malformed canonical payload variants are rejected;
- concurrent local regenerate submissions produce one coherent backend/local outcome;
- counter/result update is atomic with alias changes;
- bad signature/precondition failure does not advance counter;
- Reset local account wipes local account-control key/counter state and performs no backend mutation;
- public/client-readable inspection shows no account-control counters, mutation history, alias lifecycle labels, or sink/real classifications.

## Related docs and tasks

- `docs/m7-onboarding-identity-alias-reset-contract.md`
- `docs/m7-backend-provisioning-alias-resolver-contract.md`
- `docs/m7-transport-security-baseline.md`
- `docs/identifier-privacy-model.md`
- `docs/contact-share-links.md`
- `docs/deferred-decisions.md`
- `docs/debug-inspector-security.md`
- `project/tasks/m7-004-define-account-control-signing-counter-model.md`
- `project/tasks/m7-005-implement-backend-account-provisioning-default-alias.md`
- `project/tasks/m7-009-implement-regenerate-contact-code.md`
- `project/tasks/m7-011-create-m7-onboarding-deferred-privacy-validation-suite.md`
