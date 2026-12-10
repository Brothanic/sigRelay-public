# M8-007 — Define second-device account-authority pairing contract

> V1 implementation was deleted by owner decision 5 (2026-11-10); source paths and live-validation results below describe that retired stack, not a runnable current product. See the [frozen tag](../../docs/frozen-references.md#retired-c09-v1-stack). Accepted requirements retain their stated scope.

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-007-define-second-device-account-authority-pairing-contract
- **Depends on:** M8-004, M8-006
- **Unblocks:** M8-008 second-device pairing implementation slice
- **Multi-Agent:** required
- **Created:** 2026-06-12
- **Updated:** 2026-06-12

## Why This Task Exists

M8 now has two prerequisites in place:
- M8-004 created the existing-device `user_device` account-authority grant foundation.
- M8-006 protected the local Class A+B authority/protocol stores on Android and Windows.

The next coherent M8 step is to define how a second device can receive account authority from an existing trusted device without accidentally adding password login, recovery, controller authority, public device inventory, or server-readable private state.

This task writes the normative second-device pairing contract before implementation starts.

## Terminology Note — 2026-06-23

This task is closed historical context. Its "second-device pairing" wording
describes what M8-011 now calls **credentialless trusted-device enrollment**:
using an existing trusted sigRelay device to approve a new user-owned device
because no credential-based account-access path exists yet.

Future-facing docs should not use this task to imply that:

- credentialless enrollment is the intended normal/common login path;
- controller/tool pairing is the same as user-device enrollment;
- account recovery after losing all trusted devices is solved here;
- account-authority-only enrollment is a complete logged-in experience.

Use M8-011 for the current vocabulary and product model before expanding this
area.

## Scope

- Define the second-device pairing trust model.
- Define the grant type and signed account-authority mutation shape for adding a second device.
- Define what the existing device signs, what the joining device proves, and what the backend is allowed to store.
- Define local state changes on the existing device and the joining device.
- Define privacy boundaries for pairing links, QR payloads, codes, backend requests, logs, and inspector/debug surfaces.
- Define failure, retry, idempotency, expiry, replay, and cancellation behavior.
- Define validation gates for the eventual M8-008 implementation.

## Out of Scope

- Implementing second-device pairing.
- Password login or reusable account login.
- Account recovery or restore after all devices are lost.
- Full device revocation UI or long-term grant-management UX.
- controller authority, delegated sending, or automation powers.
- Public device directory, account enumeration, or backend-readable device graph beyond the minimum contract.
- Product-grade local vault/unlock for Class C readable history/contact data.

## Last Confirmed Checkpoint

- M8-006 is done and committed.
- Windows DPAPI dogfood passed through `mcp-app-inspector` M8 mode.
- No M8-007 implementation work has started.

## Normative Contract Draft

This section is the first M8-007 contract draft produced from the multi-agent redev synthesis and the project owner's first decision pass. Unless changed before closeout, M8-008 should implement this contract and nothing broader.

### M8-008 Claim Boundary

M8-008 may claim:
- a second trusted user device can receive account-authority through owner-approved pairing;
- the joining device generates and protects its own account-authority key material;
- the backend can store and verify multiple private account-authority grants for one account;
- the add-device mutation is signed by an existing trusted user-device grant;
- joining-device pairing is bounded, replay-resistant, expiring, and non-enumerating.

M8-008 must not claim:
- password login;
- reusable sign-in sessions;
- account recovery;
- restore after all devices are lost;
- controller authority;
- delegated sending;
- public device inventory;
- product-grade revocation UX;
- history/contact sync;
- protocol/request-inbox private-key transfer from an existing device.

### Default Product Semantics

The product feature is `Add trusted device`.

Approved wording:
- `Add trusted device`
- `Pair device`
- `Use existing account from another device`

Disallowed wording:
- `login`
- `sign in`
- `recovery`
- `restore`
- `password`
- `session`

The existing device approval screen must state:
- adding this device grants account authority to another device;
- it does not copy message history;
- it does not copy contacts;
- it is not recovery;
- total device loss is still unrecoverable;
- full revocation UX is not part of this slice.

### Grant Semantics

The new grant type remains:
- `user_device`

The new grant is non-transitive by default for M8-008:
- it may operate as a normal paired user device within the approved M8-008 authority set;
- it does not receive `account.authority.user_device.add`;
- it cannot add more devices until a later contract explicitly expands that.

This is a temporary safety choice, not the intended final product ceiling. Later work should deliberately define transitive paired-device authority, probably as a separate grant capability and UX choice, after first-pairing safety and minimal revoke/disable are proven.

M8-007 defines exactly one new signing capability:
- `account.authority.user_device.add`

Only an existing current `user_device` grant with that capability can authorize a second-device grant.

### Backend Storage Contract

M8-008 must replace or extend the current account-authority storage shape so multiple user-device grants can exist for one account.

The backend must support private `account_authority_grant`-style records with:
- `grant_id` as the primary identifier;
- private index by `account_id`;
- private index by `key_id`;
- private index by public verifier;
- grant type;
- capabilities;
- per-grant counter/idempotency state;
- created/revoked/disabled state if needed for internal safety.

The backend must not expose a public or safe-client-readable device graph:
- no public device list;
- no grant count;
- no platform name;
- no human label;
- no last-seen state;
- no pairing availability status;
- no controller/recovery status;
- no “this account has other devices” oracle.

### Pairing Surfaces

Pairing has two separate surfaces:

1. Joining-device rendezvous.
   - Unauthenticated or minimally authenticated.
   - Must not reveal whether an account exists.
   - Must not reveal whether a pairing target exists, expired, was consumed, was cancelled, or belongs to another account.
   - Produces only bounded rendezvous/check material.

2. Existing-device owner authorization.
   - Requires a current local trusted user-device grant.
   - Requires local user confirmation.
   - Signs `add_user_device_grant`.
   - Is the only path that can mint a new account-authority grant.

### Pairing Payload Contract

Pairing payloads are transport/rendezvous material only.

They may include:
- version;
- opaque pairing session id;
- expiry shape;
- joining-device public verifier or proof material;
- optional local display label hint.

They must not include:
- account id;
- existing grant id;
- existing key id;
- private keys;
- contact aliases;
- endpoint ids;
- request-inbox private material;
- protocol state;
- counters;
- signed owner mutation bytes;
- recovery material;
- reusable login secrets.

Manual codes are check/rendezvous codes only. They are never sufficient authorization.

### Joining Device Contract

The joining device must:
- generate its own authority keypair locally before approval;
- protect the private authority key locally before final success is claimed;
- produce a joining-device proof over the pairing session;
- never receive an existing device private authority key;
- never receive protocol ratchet state from the existing device;
- never receive request-inbox private keys from the existing device;
- never receive contacts or readable history from the existing device.

The joining proof must bind:
- pairing session id/nonce;
- proposed grant id;
- proposed key id;
- algorithm;
- public verifier;
- requested capabilities;
- created time;
- expiry time.

### Existing Device Signed Mutation Contract

The existing device signs an account-authority mutation:
- operation: `add_user_device_grant`;
- required capability: `account.authority.user_device.add`;
- signer: an existing current `user_device` grant that has this capability.

The signed mutation must bind:
- domain;
- protocol version;
- environment;
- account id;
- authorizing grant id;
- authorizing key id;
- authorizing counter;
- mutation id;
- operation;
- required capability;
- pairing session id;
- joining grant id;
- joining key id;
- joining public verifier;
- requested joining capabilities;
- joining proof digest;
- expiry.

Second-device grant creation must reject:
- legacy M7 envelopes;
- grantless rows;
- wrong environment;
- wrong operation;
- missing or wrong capability;
- wrong issuer grant/key;
- same counter with different payload;
- replayed joining proof;
- expired joining proof;
- duplicate grant id;
- duplicate key id;
- duplicate public verifier;
- cross-account payloads;
- malformed payloads.

### Replay, Retry, and Result Contract

- The authorizing grant counter advances atomically with insertion of the joining grant.
- Same counter with different payload fails closed.
- Exact duplicate mutation retry may return the same bounded success receipt.
- A pairing proof is short-lived and single-use.
- Cancellation and expiry are terminal for that pairing session.
- Retry after cancellation/expiry creates a fresh session and preferably fresh joining key/grant material.
- Fresh signed result-read or an equivalent bounded result receipt is mandatory before M8-008 implementation.
- Grant-add receipts must not become reusable account bundles.

### Endpoint / Request-Inbox Scope

M8-008 scope is account-authority pairing only.

M8-008 must not include endpoint/request-inbox reachability, message fanout, retained ciphertext fanout, readable history sync, or contact sync. Those belong in later slices after the authority ceremony is proven.

M8-008 must not transfer existing protocol/request-inbox private material from the old device to the joining device.

A later reachability slice may create joining-device endpoint/request-inbox state, but that state must be generated by the joining device for itself, protected locally through M8-006 storage, account-authority-signed where backend publication is involved, and validated as non-enumerating.

### Local State Contract

Existing device:
- may store local pending pairing state;
- may store local audit/display state;
- must protect Class B pending/counter/audit state;
- reset clears pending pairing state;
- reset must not claim backend revocation.

Joining device:
- stores account id, grant id, key id, private authority key, counter, and any approved endpoint/request-inbox material through protected storage;
- starts with empty local readable history/contact state;
- claims success only after backend acceptance and local protected state durability.

### Debug / Inspector Contract

Safe debug read hooks may expose only:
- ceremony phase;
- booleans;
- expiry shape;
- payload length;
- payload scheme;
- redacted result shape.

Any hook that starts or approves pairing must:
- require exact operator lease capability;
- require configured allowed verb;
- require explicit confirmation;
- use the normal app ceremony path;
- have cockpit parity;
- avoid direct `mintGrant`/`listGrants`/`revokeGrant` debug powers.

Inspector screenshots or recordings of QR/code screens are sensitive artifacts.

### Validation Contract

M8-008 validation must include:
- backend private/public inspection proving no public device inventory or account/device oracle;
- joining-side non-enumeration tests for unknown, expired, consumed, wrong-account, cancelled, blocked, malformed, unavailable, and replayed sessions;
- wrong grant/key/capability/environment/operation tests;
- same-counter different-payload failure;
- exact duplicate bounded retry;
- cross-account payload rejection;
- QR/code/link redaction and leak tests;
- protected-storage partial-failure tests on the joining device;
- reset-during-pairing tests on both devices;
- release/debug gate tests;
- inspector/log artifact scans;
- live dogfood through UI/ADB/inspector rather than an MCP-only grant path.

### Required Follow-Ups

M8-008 may omit full device-management UX, but the project must plan a minimal revoke/disable follow-up before broad multi-device dogfood.

Required follow-ups:
- minimal disable/revoke of a paired user-device grant;
- later endpoint/request-inbox reachability for a paired device;
- later transitive paired-device authority, where a paired device can add another trusted device through an explicit capability and UX decision.

## Exact Next Step

No remaining action in this closed task. Its accepted requirements and claim
limits retain their scope; use the board and M8-023 for the current
cleanup/rebuild assignment. Historical execution directions are preserved in Git.

## Blockers / Questions

- No current blockers for closing M8-007.
- M8-008 paired devices are non-transitive by default; later transitive authority is deferred to M8-010.
- M8-008 remains account-authority-only; endpoint/request-inbox reachability is deferred to a later slice.
- Fresh signed result-read or an equivalent bounded receipt is a prerequisite for M8-008.
- Minimal revoke/disable is planned as M8-009 before broader multi-device dogfood.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.
