# M8-023 Bundle 6A private secret-state codec contract

## Status and frozen predecessor

- Disposition: `CODEC_ONLY_CONTRACT_ACCEPTED`
- Frozen predecessor:
  `41b0b51df8e6c08da7ec480f1d583c550129df04`
- Scope: private native-core structural codec and secret lifetime only
- Delivery disposition: `DEVELOPMENT_ONLY_NOT_DELIVERABLE`
- Ordinary runtime: `REJECT`

This contract does not authorize a state transition, key generation, key
selection, signing operation, HPKE operation, Bundle 4 consumption, public Rust
API, FFI/ABI symbol, Dart/app path, loader, staging, packaging, release, or
delivery change. It freezes only the smallest state-codec foundation required
before those subjects can be reviewed safely.

## Why a codec-only checkpoint is necessary

The approved Bundle 6 boundary requires one opaque secret-state blob, but the
roadmap did not assign exact bytes. Fresh state/lifetime, provider/call-graph,
and adversarial reviews agreed that provider operations before the byte contract
would force ad hoc private-key injection or disposable state semantics.

The same reviews found that the eleven role tags are a global namespace union,
not one normal endpoint inventory. Endpoints own different directional roles
and acquire them at different phases. Structural state validity therefore means
only “canonical subset of the closed global role union,” never “complete for an
operation” or “owned by one endpoint.” Later
typed operations must establish completeness from retained authority.

## Exact internal domain and header

The state is an internal native persistence format. It is not SRBE, not a wire
object, and not a public registry allocation.

```text
offset  width  field
0       8      domain = ASCII "SRV2SECR"
8       2      format_version = u16be(1)
10      2      entry_count = u16be(0..11)
12      4      body_length = u32be(exact bytes after the header)
16      ...    zero or more canonical entries
```

The empty state is exactly 16 bytes. The complete input length must equal
`16 + body_length`; truncation, extension, trailing data, overflow, or a value
above the normative cap rejects.

`SRV2SECR` version 1 is exclusive to the frozen v2 application suite and the
closed role union below. A future suite, additional role, different seed
representation, rotation model, or incompatible semantic requires a new domain
or version after review. Unknown lower or higher versions reject.

## Exact entry format

Entries are concatenated in strictly ascending numeric-role order:

```text
width  field
2      assigned_role = u16be
32     nonzero logical key/keyset ID
8      generation = u64be(1)
2      secret_length = u16be
N      secret seed bytes
```

There is deliberately no separate kind field. The assigned role uniquely fixes
the key kind and exact secret length. A redundant kind would add a second
mismatch axis without adding authority.

### HPKE seed entries

Roles and exact values:

- `REQUEST_SEAL = 0x8000`
- `ONE_TIME_BOOTSTRAP_REPLY = 0x8001`
- `BOOTSTRAP_CONTROL_RECEIVE = 0x8002`
- `RELATIONSHIP_RECEIVE_EPOCH = 0x8003`

For these roles, `secret_length` is exactly 32. The secret is the exact X-Wing
`DeriveKeyPair` input key material. It is not a serialization of an expanded or
provider-private key.

Each HPKE entry is `2 + 32 + 8 + 2 + 32 = 76` bytes.

### Hybrid-signing seed entries

Roles and exact values:

- `INVITATION_AUTH = 0x8500`
- `P0_TO_P1_SENDER_CONTROL = 0x8501`
- `P0_TO_P1_RECEIVER_CONTROL = 0x8502`
- `P1_TO_P0_SENDER_CONTROL = 0x8503`
- `P1_TO_P0_RECEIVER_CONTROL = 0x8504`
- `P0_TO_P1_SENDER_AUTH = 0x8505`
- `P1_TO_P0_SENDER_AUTH = 0x8506`

For these roles, `secret_length` is exactly 64. The secret is exactly one
32-byte Ed25519 seed followed by one 32-byte ML-DSA-65 seed.

Each hybrid entry is `2 + 32 + 8 + 2 + 64 = 108` bytes.

The role ranges are closed and disjoint. Unknown roles and role/secret-length
cross-namespace mismatches reject. A mutation that fully rewrites an entry into
another canonical role and exact length is structurally that other valid role;
only later typed-operation authority may reject it as wrong for an endpoint or
operation.

## Exact size cap

The largest structural subset contains all four HPKE roles and all seven hybrid
roles:

```text
header       = 16
HPKE body    = 4 * 76  = 304
hybrid body  = 7 * 108 = 756
maximum      = 16 + 304 + 756 = 1,076 bytes
```

This maximum proves only a bounded structural codec. A normal endpoint must not
be assumed to own the global eleven-role union.

## Canonical structural rules

The codec accepts exactly the 2,048 possible role subsets when each subset is
otherwise canonical, including the empty subset. It enforces all of the
following before returning a state:

- exact domain, version, entry count, body length, total length, and cap;
- checked arithmetic only;
- strictly ascending assigned-role values;
- no repeated role;
- exact role-specific secret length;
- one nonzero 32-byte ID per entry;
- generation exactly `1`; every other value rejects as malformed v1 without
  claiming that it is stale or rolled back;
- pairwise raw-ID uniqueness across every present entry;
- provider reconstruction from every seed and pairwise uniqueness of complete
  derived public material within each key kind; and
- canonical parse/encode identity.

At the maximum inventory, the raw-ID census covers all 55 pairs, the X-Wing
public-material census covers all 6 pairs, and the hybrid public-material census
covers all 21 pairs. Cross-kind public equality is inapplicable because the
complete public encodings have different fixed widths.

An all-zero secret seed is structurally valid. Both providers define all
fixed-width seeds as inputs; rejecting zero would invent a new cryptographic
restriction. Equal seeds within one kind are rejected through derived-public
collision closure.

IDs are independent typed authority and are not derived from secret or public
material. This codec does not allocate IDs.

`RELATIONSHIP_RECEIVE_EPOCH` implicitly uses the sole frozen
`BOUNDED_EPOCH_CUSTODY` class. No custody discriminator is encoded or accepted
from a caller.

## Endpoint-local meaning and explicit nonclaims

Structural validity does not infer endpoint, phase role, transcript role,
direction, lifecycle phase, required inventory, operation authority, or public
graph consistency. Unrelated canonical entries may coexist.

Later operations must derive the local role set from complete retained typed
authority and require exact role, typed ID, generation, and provider-derived
public-key equality. They must reject missing required entries, opposite-peer
private roles, and public collisions against the complete known graph. None of
that lookup or selection authority belongs to this checkpoint.

For later contract work only, the directional local roles are:

- local P0: outgoing sender-control `0x8501`, incoming receiver-control
  `0x8504`, outgoing sender-auth `0x8505`, and local incoming relationship
  receive `0x8003`;
- local P1: outgoing sender-control `0x8503`, incoming receiver-control
  `0x8502`, outgoing sender-auth `0x8506`, and local incoming relationship
  receive `0x8003`.

P0/P1 must never be inferred from initiator/responder ordering. The authenticated
role map remains authoritative.

## Rust ownership and zeroization contract

- Blob input and output use exact-size `Zeroizing<Box<[u8]>>`, not a growable
  `Vec`; no reallocation may leave an unwiped prior allocation. The zeroizing
  owner must exist before the first secret byte is copied into the allocation.
- Parsed entries live in fixed role slots. Growable or variable-cardinality
  secret collections are forbidden; the exact-size zeroizing boxed blob is the
  sole dynamic allocation owned by the codec/state representation.
- Provider-internal transient allocations remain governed by the accepted
  Bundle 5 provider and must be dropped before a seed-to-public helper returns.
- Each seed is immediately owned by an exact-width zeroizing wrapper.
- Provider reconstruction for public derivation is transient and contained
  inside a narrow private helper. Expanded provider private keys are never
  serialized into the blob.
- Encoding consumes the parsed state, computes and allocates the exact final
  size once, and writes directly into the zeroizing output.
- No state, entry, seed, or provider-secret wrapper implements `Clone`, `Copy`,
  `Debug`, formatting, equality, hashing, serde/serialization traits,
  `Deref`, `Borrow`, `AsRef`, snapshot output, or a raw-secret getter.
- Ordinary return, error, injected failure, and unwind drop every Rust-owned
  temporary or failed candidate through a zeroizing owner.

The honest claim is limited to identified Rust-owned buffers. It does not cover
caller copies, compiler-created copies, registers, aborts, crash dumps, swap,
hibernation, power loss, or hardware remnants.

## Codec-only implementation authority

The first worker may add only:

- one new private aggregate-state module and focused tests;
- one private `mod` declaration;
- narrowly scoped private provider seed-to-public derivation helpers; and
- provenance guards and negative fixtures for this exact contract.

Production code in this checkpoint may only parse, structurally validate,
own, and consume-to-encode the state. Construction of test states may exist
only under `#[cfg(test)]`.

The worker must not add production lookup, insertion, generation, replacement,
removal, rotation, state transition, HPKE, signing, Bundle 4 consumption,
plaintext handling, typed operation, public export, FFI/ABI, Dart/app, loader,
staging, package, ordinary-runtime, release, or delivery behavior.

Version 1 assigns no same-role replacement or rotation; generation is fixed at
1. “Atomic replacement” at this checkpoint means only that a caller may later
replace one complete opaque encoded blob with another through the M8-025
protected-record transaction. Rollback/currentness, persistence, authentication
or encryption of the blob, crash recovery, retry/outbox behavior, and lifecycle
retirement remain outside this codec.

## Required focused and provenance gates

At minimum, the checkpoint must prove:

- exact empty/minimum/maximum encodings and all 2,048 structural subsets;
- every domain/version/count/body-length/total-length/cap boundary;
- checked truncation, extension, trailing-data, and overflow rejection;
- every unknown, duplicate, and reordered role, plus every role/secret-length
  namespace mismatch;
- canonical full relabeling remaining structurally valid while producing the
  newly encoded role, without any endpoint/operation authorization claim;
- wrong secret lengths including `0`, `31`, `33`, `63`, `65`, and
  `u16::MAX`;
- zero and duplicate IDs across same and different key kinds;
- generations `0`, `2`, and `u64::MAX` reject;
- zero seeds accept when otherwise unique;
- same-seed and same-derived-public collision rejection;
- X-Wing derivation-IKM versus provider-private serialization separation;
- hybrid Ed25519/ML-DSA seed order;
- partial decode/encode failure and injected unwind cleanup;
- exact-size non-growing buffer ownership;
- absence of forbidden traits, raw accessors, dynamic secret collections,
  public modules/re-exports/functions, and production test helpers/fixtures;
- absence of provider call sites except the exact private seed-to-public
  helpers and their codec collision-validation consumers, with key generation,
  HPKE, signing, and state-transition call sites forbidden;
- recursive source/provenance inventory;
- unchanged FFI source, empty export census, and unchanged app/loader/staging/
  packaging/release paths; and
- locked/offline formatting, check, test, warnings-denied Clippy, and release
  build gates.

## Deferred operation-contract blockers

Provider-backed key generation, signing, HPKE seal/open, and complete typed
operation execution remain blocked until a later ReDev freezes all complete
typed seal/open inputs and results, state transitions,
ID/nonce/challenge-secret randomness, initial
`REQUEST_SEAL`/`INVITATION_AUTH` provisioning, invitation-possession ownership,
retry/retirement semantics, and the missing `EncryptedContentCore` codec. The
exact private seed-to-public derivation used for codec collision validation is
the sole provider execution authorized by this checkpoint.

There is also a two-endpoint ownership mismatch to resolve. The provider-free
Bundle 4 terminal retains both directional pending HPKE obligations atomically,
while one production endpoint state must never contain both peers' receive
secrets or the global eleven-role union. Later design must preserve endpoint-
local typed operations and either use a private conformance/global discharge
over two distinct endpoint states with atomic combined publication, or revise
the retained-terminal consumption boundary without copying or independently
discharging obligations. Co-custody of both participants' private keys in one
endpoint blob is forbidden.

This blocker does not prevent the codec-only checkpoint. If its resolution
changes product-visible operation or retry semantics, it returns to Brothanic
as a plain-language owner/ReDev decision before operation implementation.

## Review and stop conditions

Stop this checkpoint if implementation requires:

- more than the frozen role union or generation 1;
- endpoint/phase inference or operation selection inside the codec;
- production construction or mutation of a state;
- raw secret/provider-key exposure;
- a growable secret buffer or variable-cardinality secret collection;
- HPKE/signing/Bundle 4/plaintext work;
- a public/ABI/app/release surface; or
- a weakened provider, zeroization, collision, or provenance claim.

The exact candidate bytes require fresh independent state/lifetime and
adversarial review before implementation begins. No product-level owner decision
is required for this codec-only checkpoint.
