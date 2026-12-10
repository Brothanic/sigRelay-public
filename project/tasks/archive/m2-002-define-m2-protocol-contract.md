# M2-002 — Define exact M2 protocol contract

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m2-002-define-m2-protocol-contract
- **Depends on:** M2-001
- **Unblocks:** M2 shared-core crypto/session implementation task, M2 backend coordination material task, M2 adapter/bridge protocol plumbing task, M2 validation task
- **Created:** 2026-04-21
- **Updated:** 2026-04-25

## Why This Task Exists
- M2 now has an honest milestone boundary, but the project still needs an exact protocol contract before implementation begins.
- Without a written contract, "real Signal protocol" will sprawl into a swamp of assumptions, and swamps are where good roadmaps go to drown.

## Scope
- Choose the concrete protocol/library path for the first M2 implementation slice.
- Define the minimum device identity, prekey, session-bootstrap, message-envelope, and session-state boundaries for that path.
- Define what each architecture layer must own versus merely transport.
- Define the acceptance criteria that downstream implementation tasks should satisfy.

## Out of Scope
- Implementing the protocol.
- Rewriting unrelated architecture layers.
- Full multi-device semantics, trust UX, groups, or production-complete Signal parity.
- Broad contact discovery, username/discoverability design, message-request UX, or private stranger-contact semantics.

## Current Plan
1. Reuse the M2 milestone boundary from `M2-001`.
2. Choose the most honest first implementation path, ideally a standard Signal-compatible library route rather than homebrew crypto design.
3. Write the exact protocol contract needed to create the first implementation tasks.

## Last Confirmed Checkpoint
- `M2-001` is complete and now defines M2 as a single-device, 1-to-1, real Signal-protocol foundation milestone.
- The next real project need is a concrete protocol contract, not more milestone-level prose.
- The project owner and the development manager tightened the intended M2 backend identity/bootstrap shape enough to record concrete contract rules.
- The contract is now implementation-ready for the sigRelay-owned Rust bridge path, with downstream work split across engine seam, bridge, Flutter loading, backend bootstrap, and validation tasks.

## Suggested Starting Direction
The default recommended direction for this task is:
- use a libsignal-backed implementation path for the first honest M2 protocol slice
- keep the implemented path to one device per test account for now
- require real client-owned identity keys, signed prekey bootstrap material, session establishment, and ratcheted message encryption/decryption
- keep backend state limited to ciphertext and allowed public coordination material
- scope first contact to a known-counterparty path where both test accounts can already address each other via an explicit account locator
- treat the M2 locator token as an account-bound identifier, not as a rebindable reachability alias
- do not turn M2 into a broad discovery, contacts, message-request, or anti-enumeration implementation milestone

## Questions This Task Must Answer
- Which concrete libsignal runtime/binding path should power the first protocol implementation?
- What exact public bootstrap material must the backend store and expose?
- What exact private/session state must remain device-local?
- What envelope metadata is required to carry encrypted messages through the current architecture?
- What exact known-counterparty assumption should M2 use for first contact and addressing?
- What protocol-adjacent concerns are explicitly deferred beyond M2?
- What assumptions must M2 preserve so a later anti-enumeration/message-request layer can hide account existence, block state, and first-contact policy without redesigning the protocol path?

## Chosen M2 integration path

### Decision
For the first M2 implementation slice, sigRelay should use a **sigRelay-owned Rust bridge against upstream libsignal Rust crates**, exposed to Flutter through a sigRelay-owned protocol-engine abstraction.

`libsignal_dart` remains a useful evaluated reference and possible fallback/comparison point, but it is no longer the preferred primary path.

### Why this path won
- It gives sigRelay direct ownership of the most security-sensitive bridge boundary instead of inheriting a non-trivial third-party wrapper design.
- It preserves the cleaner long-term architecture the project owner prefers: shared core defines the protocol-engine contract, the Flutter app provides UI plus platform/app wiring, and the local native engine stays an implementation detail rather than a package-shaped architectural dependency.
- It avoids coupling sigRelay to the current trust-boundary and state-bridging behavior of `libsignal_dart`, especially around identity-trust handling and serialized state crossing the Dart boundary.
- The additional work appears meaningful but still acceptable this early in the project, and is not obviously large enough to justify living with a wrapper boundary we do not actually like.

### What this means in practice
The custom path should still preserve:
- one protocol-engine contract in shared core
- one Rust-backed protocol implementation shape across Android and Windows
- platform-specific differences confined to build, packaging, loading, and runner integration rather than leaking into protocol behavior

This is explicitly **not** a vote for split platform-native protocol implementations.

### Required architecture rule
The sigRelay shared core must define and own the protocol-engine interface.

That interface should cover at least:
- local identity and registration creation/loading
- signed prekey / one-time prekey generation and publication payload creation
- bootstrap bundle ingestion
- session establishment
- outbound encryption
- inbound decryption
- protocol-state persistence hooks
- identity-trust decision hook

Raw bridge/package-specific types should stay confined to one adapter layer.

### Delivery rule for the Flutter app layer
For this architecture, `apps/flutter_app` is allowed to contain:
- UI and presentation code
- dependency/app wiring
- platform-specific native integration glue needed to load and run the local Rust protocol engine on Android and Windows

That platform glue is client-side application wiring, not backend logic.

## Final M2 Contract Decisions

### Known-counterparty assumption
For M2, both test accounts already exist and can already address each other through an explicit account locator.

That means M2 should support:
- known-counterparty first contact
- real protocol bootstrap and encrypted messaging

It should not yet support:
- broad discovery
- public username lookup
- message-request UX
- stranger-contact semantics
- anti-enumeration implementation beyond preserving room for it later

### Account record shape for M2
The lean intended M2 account record is:
- `accountId`
- `locatorLookupValue`
- `createdAt`

Notes:
- `accountId` is the stable internal account identifier
- the shareable locator token should be random, opaque, QR-friendly, and human-copyable
- the backend should store only a derived lookup representation of that locator token, not the original plaintext token
- the M2 locator token is account-bound, not a rebindable alias

### Delivery endpoint shape for M2
The lean intended M2 externally visible routing record is a delivery endpoint, not a public device inventory row:
- `endpointId`
- `accountId`
- `publicIdentityKey`
- `signedPrekey`
- `signedPrekeySignature`
- `createdAt`

Notes:
- `endpointId` is an opaque delivery/protocol endpoint handle exposed for routing/bootstrap, not a plain libsignal device number
- the Rust bridge/backend adapter may map an endpoint to the concrete libsignal device address needed for session state, but that mapping should stay below the shared-core/product boundary
- do not add device labels, status fields, protocol-version fields, public device inventory, or convenience metadata unless a concrete M2 need appears
- if an endpoint stops being valid in M2, prefer deleting/revoking it rather than keeping extra backend state

### One-time prekeys for M2
One-time prekeys should live in a separate table, not inside the endpoint record.

Minimum intended shape:
- `prekeyId`
- `endpointId`
- public one-time prekey material

Notes:
- keep this table lean
- if a one-time prekey is consumed, prefer deleting it rather than retaining extra server-side history unless the concrete protocol path proves more bookkeeping is necessary
- preferred behavior: consume a one-time prekey atomically when the first encrypted message that uses it is actually submitted
- acceptable M2 fallback: consume on bootstrap-bundle resolution if the chosen protocol/library/backend path makes atomic consume-on-send too awkward or risky for the first milestone
- whichever path is implemented must be documented honestly in the task/validation notes

### Bootstrap bundle response for M2
When a valid known-counterparty locator resolves for protocol bootstrap, the backend should return only the minimum public bundle needed to establish the first real session.

The intended M2 bootstrap response is:
- `accountId`
- `endpointId`
- `publicIdentityKey`
- `signedPrekey`
- `signedPrekeySignature`
- one available one-time prekey, if the chosen protocol path uses one
- corresponding `prekeyId`, if needed by the library/protocol flow

Why this is enough:
- `accountId` gives the client a stable internal identity anchor after locator resolution
- `endpointId` keeps the protocol/routing model endpoint-scoped without exposing a plain device inventory or making the libsignal device number a product concept
- the identity key + signed prekey + signature provide the public bootstrap anchor
- a one-time prekey supports the intended asynchronous first-contact path

The bootstrap response should not include:
- private keys
- session state
- ratchet state
- phone/email
- profile fluff
- broader device inventory than M2 actually needs
- concrete libsignal device numbers unless a downstream implementation proves they cannot remain adapter/bridge-internal
- unrelated account metadata

### Endpoint handle privacy rule
sigRelay should distinguish between protocol-device state and externally visible delivery handles.

For M2:
- shared core and backend-facing DTOs should use opaque `endpointId` values
- `endpointId` values should be stable during normal communication so sessions and routing do not churn for no reason
- `endpointId` values should be revocable/rotatable at privacy or security boundaries, such as block, unlink/reinstall, account recovery, suspected abuse/enumeration, or later contact-policy changes
- M2 only needs one current endpoint for the known-counterparty path; it must not expose a public device list

The concrete libsignal device address/number may still exist internally because Signal sessions are device-scoped. It should be treated as bridge/backend-adapter implementation detail, not as the social or public routing identifier.

### Engine-state ownership rule for M2
For M2, shared core should treat the protocol engine as the owner of protocol-internal state.

That means:
- shared core may hold opaque engine-state blobs and engine-facing input/output models
- shared core should not understand or mutate upstream libsignal record internals directly
- the Rust bridge should translate between upstream libsignal types and sigRelay-owned engine-state payloads
- Flutter/UI code should never become the owner of protocol semantics merely because it wires the engine into the app

### Intended shape of the M2 protocol-engine seam
The M2 seam should be use-case oriented, not crate-type oriented.

Shared core should depend on operations equivalent to:
- create or load local protocol identity state
- generate publication payloads for signed prekeys and one-time prekeys
- ingest a remote bootstrap bundle
- establish or confirm a session for a known remote endpoint
- encrypt an outbound direct message for a specific remote endpoint/session
- decrypt an inbound direct message from a specific remote endpoint/session
- persist updated engine state after bootstrap/encrypt/decrypt operations
- invoke an explicit identity-trust decision hook when remote identity material changes or must be evaluated

The seam should avoid exposing raw upstream record objects across layers.

### Message-envelope expectation for M2
The exact backend envelope shape may still be tightened in implementation planning, but the protocol contract should assume the first encrypted direct-message submission includes only the minimum routing/protocol metadata needed for M2, such as:
- sender account/endpoint identity needed by the backend coordination layer
- recipient account/endpoint identity needed for routing
- ciphertext payload
- protocol message kind if needed to distinguish initial prekey message vs normal session message
- referenced one-time prekey identifier if the chosen consumption path requires it at send time
- backend-visible envelope identifiers/timestamps needed for delivery coordination

The backend should not need to inspect plaintext or ratchet/session state to carry the message.

### Semantics of returning `accountId`
For M2, the backend may return `accountId` after resolving the locator and preparing the bootstrap bundle.

Reason:
- once the client has already proven possession of a valid account-bound locator, returning the resolved internal account identifier is acceptable in the known-counterparty M2 model
- `accountId` should still remain an internal application/protocol identifier, not the intended long-term human-facing contact handle


## Implementation-Ready M2 Contract

### Contract summary
M2 replaces the Milestone 1 demo encryption path with a real libsignal-backed, single-device, 1-to-1 protocol path. The chosen implementation route is a sigRelay-owned Rust bridge over upstream libsignal Rust crates, hidden behind a sigRelay-owned protocol-engine interface.

The milestone is allowed to use known test accounts and an explicit account-bound locator for first contact. It is not allowed to become a discovery, contacts, message-request, anti-enumeration, or multi-device milestone.

### Layer ownership contract

#### Shared core owns
- sigRelay protocol-engine interface models and use cases
- account/endpoint/session domain boundaries
- local persistence contracts for opaque protocol-engine state
- identity-trust decision hook shape
- orchestration of bootstrap, encrypt, decrypt, and message-flow state transitions

Shared core may store opaque engine state blobs, but it must not parse or mutate upstream libsignal record internals.

#### Rust protocol bridge owns
- upstream libsignal crate integration
- translation between upstream libsignal records/types and sigRelay-owned bridge payloads
- protocol operations required by the shared-core seam
- private protocol-state mutation during identity creation, prekey generation, bootstrap, encrypt, and decrypt
- returning updated opaque state payloads after operations that advance protocol state

The bridge must not expose upstream crate types as public app-wide concepts.

#### Flutter app owns
- UI and presentation
- app-level dependency wiring
- Android/Windows native loading and packaging glue for the Rust bridge
- passing engine dependencies into shared-core-facing application wiring

Flutter must not become the owner of protocol semantics merely because it loads the native engine.

#### Backend owns
- account locator resolution for the M2 known-counterparty path
- account/endpoint public bootstrap material storage
- one-time prekey availability and consumption bookkeeping
- ciphertext envelope routing and backend-visible delivery metadata

Backend must not own plaintext, private keys, session secrets, ratchet state, or identity-trust decisions.

#### SpacetimeDB adapter owns
- backend call/subscription plumbing
- translation between backend DTOs/events and core-facing transport structures

The adapter must not become the owner of product rules, crypto/session behavior, or local readable-history behavior.

### Required protocol-engine operations
The M2 shared-core seam should be able to express these operations without exposing upstream libsignal records directly:

1. Create or load local endpoint protocol identity state.
2. Generate signed-prekey and one-time-prekey publication payloads.
3. Resolve/ingest a remote bootstrap bundle for a known counterparty.
4. Establish or confirm a session for a specific remote account/endpoint.
5. Encrypt an outbound direct message for a specific remote account/endpoint/session.
6. Decrypt an inbound direct message from a specific remote account/endpoint/session.
7. Persist updated opaque engine state after bootstrap/encrypt/decrypt operations.
8. Invoke or honor an explicit identity-trust decision hook when remote identity material is first seen or changes.

### Opaque state contract
M2 should treat protocol state as device-local, private, and engine-owned.

The state boundary should allow at least:
- local identity/private key material
- signed prekey private material
- one-time prekey private material until consumed
- session records / ratchet state
- trusted or observed remote identity material needed for M2 identity handling

That state may be serialized for local device/endpoint persistence, but it must not be uploaded to SpacetimeDB or treated as backend-recoverable application data.

### Backend schema contract for M2
The implementation tasks may adjust names for SpacetimeDB conventions, but the conceptual state should stay lean:

- account record: `accountId`, `locatorLookupValue`, `createdAt`
- endpoint record: `endpointId`, `accountId`, `publicIdentityKey`, `signedPrekey`, `signedPrekeySignature`, `createdAt`
- one-time prekey record: `prekeyId`, `endpointId`, public one-time prekey material
- ciphertext envelope: sender account/endpoint, recipient account/endpoint, ciphertext payload, protocol message kind when required, referenced one-time prekey ID when required, backend envelope ID/timestamp/delivery fields

Do not add profiles, phone/email fields, device labels, protocol-version metadata, public device inventory, or social/discovery state unless a downstream task records a concrete M2 need.

### One-time prekey consumption contract
Preferred behavior is atomic consumption when the first encrypted message that uses a one-time prekey is submitted.

If implementation complexity makes that too risky for the first milestone, M2 may consume on bootstrap-bundle resolution as a documented fallback. The validation notes must state which behavior was implemented and why.

### First-contact/privacy boundary
M2 may resolve a known account-bound locator and return the corresponding `accountId` plus one device bootstrap bundle. That is acceptable only inside the known-counterparty M2 model.

M2 must preserve room for a later privacy-gated first-contact layer where nonexistent accounts, blocked senders, non-accepting recipients, and unavailable bootstrap material can be made externally indistinguishable. M2 does not implement that layer.

### Validation expectations inherited by downstream tasks
The M2 validation task must prove, at minimum:
- the live 1-to-1 path no longer uses demo/base64 encryption
- two known test accounts can establish a real libsignal-backed session path
- encrypted messages can flow through Flutter, shared core, adapter/backend coordination, and back
- protocol state advances across bootstrap, encrypt, and decrypt operations
- backend-visible state remains limited to allowed public bootstrap material, ciphertext, and routing/delivery metadata
- docs clearly avoid claiming full Signal parity, multi-device completeness, sealed sender, safety-number UX, or production-grade first-contact privacy

## Downstream Task Shape

The next implementation sequence should be:

1. `M2-004` — define the shared-core protocol-engine interface and state contract in code/docs.
2. `M2-005` — build the Rust libsignal bridge behind that interface.
3. `M2-006` — wire Flutter app/platform loading for Android and Windows.
4. `M2-007` — add backend bootstrap and one-time-prekey coordination.
5. `M2-008` — validate the end-to-end Rust-bridge Signal path.

Implementation tasks should not start by importing libsignal behavior directly into Flutter UI or backend code. The seam comes first.

## Exact Next Step
- Execute `M2-004` next: define the shared-core protocol-engine interface and state contract against this M2 contract.

## Blockers / Questions
- No blocker for closing this contract task.
- Remaining risk moves into implementation: the Rust bridge may reveal upstream libsignal API/build constraints that require narrowing implementation slices without weakening the protocol boundary.

## Relevant Files
- `README.md`
- `docs/architecture.md`
- `docs/deferred-decisions.md`
- `docs/identifier-privacy-model.md`
- `project/board.md`
- `project/tasks/m2-001-define-milestone-2-signal-protocol-foundation.md`
- `project/tasks/m2-002-define-m2-protocol-contract.md`

## Review Notes
- Prefer using standard protocol machinery to reinventing sensitive cryptographic behavior from scratch.
- Keep the contract specific enough that downstream tasks can be created one by one without hidden assumptions.

## Completion Criteria
- Completed: the exact first M2 libsignal-based protocol path is chosen and written down.
- Completed: the chosen path explicitly states the **hard protocol-engine seam** and keeps platform-specific loading/packaging concerns below that seam.
- Completed: endpoint/protocol identity, bootstrap, session, engine-state, and envelope boundaries are explicit.
- Completed: downstream implementation tasks can proceed honestly from the written contract.

## Handoff / Recovery Notes
- This task is collaborative by design. If uncertainty remains high, tighten the contract before allowing implementation work to begin.
- M2 may define a real prekey-based first-contact path without fully implementing the later privacy gate, but it must not lock the project into a raw public bootstrap lookup model that would become an account-enumeration oracle.
- For M2, assume a known-counterparty setup: both test accounts already exist and can already address each other through an explicit account locator. Do not silently smuggle a full contacts/discovery system into the protocol milestone.
- Do not let any external wrapper package become the de facto protocol contract. The implementation tasks should target sigRelay's own engine interface, backed primarily by a sigRelay-owned Rust bridge against upstream libsignal Rust crates.
