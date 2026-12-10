# M8-023 Bundle 7 ABI and opaque Dart binding contract

## Status and authority

- State: `CANDIDATE_FOR_INDEPENDENT_REVIEW`.
- Frozen input checkpoint:
  `a71bf77368ab0654a0c57250db5eb34126eb3cd4`.
- Scope: release-excluded development ABI and opaque Dart binding only.
- This contract changes no M8-022 wire byte, native Bundle 6 operation,
  endpoint-state encoding, provider algorithm, durable state-machine rule,
  ordinary loader, application package, release selector, or shipping path.

Bundle 7 carries the already-approved native behavior across a language
boundary. It does not create new product semantics. Brothanic already approved:

- one typed C symbol per complete operation and no generic dispatcher;
- opaque canonical bytes and one opaque endpoint state blob;
- caller-owned buffers, atomic publication, coarse statuses, and no handles;
- `AuthenticatedStateConflict` as the sole native disposition that tells
  M8-025 to freeze/quarantine; and
- `ProviderUnavailable` as a distinct local failure that permits a bounded
  outer retry without peer inference.

Two independent read-only reviews agreed on the fixed symbol, ownership,
publication, Dart-opacity, and release-exclusion boundaries. One classified
the old five-code status mismatch as an owner gate. The other classified it as
manager-resolvable because the later Bundle 6 contract already fixes the two
distinct consequences. J.A.R.V.I.S. resolves the disagreement in favor of no
new owner gate: preserving the later owner-approved freeze and retry semantics
is mandatory, no ABI symbol has shipped, and asking Brothanic to approve the
same behavior again would be decomposition ceremony rather than a new choice.

## Exact exported symbol set

The library remains `sigrelay_v2dev_application_suite`. Bundle 7 exports
exactly these 37 C symbols and no others:

```text
sigrelay_v2dev_abi_v1_initialize_capability
sigrelay_v2dev_abi_v1_abandon_attempt_preserving_reusable_capability
sigrelay_v2dev_abi_v1_retire_capability
sigrelay_v2dev_abi_v1_seal_sealed_invitation
sigrelay_v2dev_abi_v1_open_sealed_invitation
sigrelay_v2dev_abi_v1_seal_bootstrap_reply
sigrelay_v2dev_abi_v1_open_bootstrap_reply
sigrelay_v2dev_abi_v1_seal_contribution
sigrelay_v2dev_abi_v1_open_contribution
sigrelay_v2dev_abi_v1_seal_transcript_confirmation
sigrelay_v2dev_abi_v1_open_transcript_confirmation
sigrelay_v2dev_abi_v1_seal_pin_ack
sigrelay_v2dev_abi_v1_open_pin_ack
sigrelay_v2dev_abi_v1_seal_initial_heads
sigrelay_v2dev_abi_v1_open_initial_heads
sigrelay_v2dev_abi_v1_seal_receive_manifest
sigrelay_v2dev_abi_v1_open_receive_manifest
sigrelay_v2dev_abi_v1_seal_receive_possession_response
sigrelay_v2dev_abi_v1_open_receive_possession_response
sigrelay_v2dev_abi_v1_seal_receiver_readiness
sigrelay_v2dev_abi_v1_open_receiver_readiness
sigrelay_v2dev_abi_v1_seal_readiness
sigrelay_v2dev_abi_v1_open_readiness
sigrelay_v2dev_abi_v1_seal_activation_proposal
sigrelay_v2dev_abi_v1_open_activation_proposal
sigrelay_v2dev_abi_v1_seal_activation_armed
sigrelay_v2dev_abi_v1_open_activation_armed
sigrelay_v2dev_abi_v1_seal_activation_commit
sigrelay_v2dev_abi_v1_open_activation_commit
sigrelay_v2dev_abi_v1_seal_activation_commit_ack
sigrelay_v2dev_abi_v1_open_activation_commit_ack
sigrelay_v2dev_abi_v1_seal_open_finalization
sigrelay_v2dev_abi_v1_open_open_finalization
sigrelay_v2dev_abi_v1_seal_receive_key_possession_challenge
sigrelay_v2dev_abi_v1_open_receive_key_possession_challenge
sigrelay_v2dev_abi_v1_seal_established_epoch_message
sigrelay_v2dev_abi_v1_open_established_epoch_message
```

There is no exported free function because Rust never allocates a buffer for
the caller. There is no dispatcher, operation ID, registry, profile query,
generic validator, raw cryptographic operation, callback, handle, per-key
operation, or error-string function.

The `_abi_v1_` component versions only native compatibility. It adds no SRBE
or wire revision. Breaking ABI changes require new symbols; additive symbols
require a fresh reviewed contract.

## Status contract

Every symbol returns an exact `uint32_t` code:

```text
0 OK
1 INVALID_ARGUMENT
2 INVALID_CANONICAL_INPUT
3 OUTPUT_TOO_SMALL
4 INTERNAL_FAILURE
5 AUTHENTICATED_STATE_CONFLICT
6 PROVIDER_UNAVAILABLE
```

Codes `0..4` retain their approved meanings. Codes `5` and `6` are additive
before first export or deployment:

- `AUTHENTICATED_STATE_CONFLICT` carries only the already-approved coarse
  freeze/quarantine disposition. It exposes no field, proof, key, role,
  parser, cryptographic, or phase detail.
- `PROVIDER_UNAVAILABLE` carries only genuine local OS entropy,
  key-generation, signing, or sealing unavailability. It permits the bounded
  outer retry already assigned to M8-025 and never implies peer fault.
- malformed, noncanonical, wrong-profile, unauthenticated, or invalid peer
  input maps to `INVALID_CANONICAL_INPUT`.
- contained panic, impossible invariant, deterministic provider failure, or
  local implementation failure maps to `INTERNAL_FAILURE`.

No failure returns diagnostics or attacker-derived text. Status classification
must be a direct exhaustive mapping from the accepted private Bundle 6 result
taxonomy; the FFI layer may not reclassify based on bytes or Dart input.

## Per-symbol argument manifest

Before any export is implemented, one checked-in machine-readable manifest
must freeze every symbol's ordered arguments. Each row records:

- exact symbol name and corresponding private core operation;
- every named input's canonical source type, normative minimum/maximum length,
  and secrecy class;
- every named output's canonical source type, operation-specific maximum
  capacity, and secrecy class;
- whether the output is replacement state, public envelope/digest, confidential
  validated content, or another complete typed result member;
- exact coarse mappings for all five private result variants; and
- the core adapter and test IDs that prove complete member coverage.

The manifest is descriptive authority for generated declarations and tests;
it is not a runtime dispatcher or operation registry. Production exports are
still individually named functions with fixed prototypes. Runtime code may
not select behavior from a caller-supplied manifest row, operation ID, tag, or
family name.

Every scalar protocol value crosses as its existing canonical fixed-width byte
encoding. The ABI adds no host-endian protocol scalar and no aggregate ABI
request/response frame.

## Native call contract

Each export uses explicit C calling convention and fixed arguments shaped as:

```c
uint32_t sigrelay_v2dev_abi_v1_<typed_operation>(
    const uint8_t *state,
    size_t state_len,
    const uint8_t *typed_input_1,
    size_t typed_input_1_len,
    /* further individually named canonical inputs */
    uint8_t *updated_state,
    size_t updated_state_capacity,
    size_t *updated_state_len,
    uint8_t *typed_output_1,
    size_t typed_output_1_capacity,
    size_t *typed_output_1_len
    /* further individually named complete outputs */
);
```

Operations without a pre-existing state still use the exact manifest-defined
canonical input set and return one complete canonical state on success.
Lifecycle operations with no semantic result bytes do not invent a success
payload merely to fit the example shape.

Execution order is normative:

1. Validate every pointer, alignment requirement, checked address range, and
   pairwise non-overlap across all inputs, outputs, and output-length slots.
2. If any output-length slot is null, unaligned, wrapped, or overlaps another
   range, return `INVALID_ARGUMENT` without touching any caller memory.
3. After all length slots are independently valid, set all of them to zero.
4. Enforce every input's operation-specific normative cap before allocation or
   parsing.
5. If any output is undersized, write every output's fixed
   operation-specific maximum capacity to its length slot, return
   `OUTPUT_TOO_SMALL`, and do not copy inputs, parse, draw randomness, call a
   provider, or mutate state.
6. Copy every foreign input exactly once. State and sensitive content move
   directly into exact-size zeroizing Rust owners; they do not enter an
   ordinary `Vec`, `String`, formatting, logging, or second owner.
7. A safe core-side operation-specific adapter reconstructs complete typed
   authority and calls exactly one corresponding private Bundle 6 operation.
   It may not infer workflow phase from the state subset or accept a raw caller
   phase flag.
8. Contain every unwind. Build and serialize every output completely into
   private scratch owners before touching an output buffer.
9. After all fallible work and final length checks pass, copy all outputs, then
   publish their actual lengths last. State and typed result therefore become
   observable together or neither does.
10. Drop and zeroize sensitive input, scratch, and uncommitted output owners on
    every success, failure, and panic path.

Atomicity here is API-level all-or-none publication for valid caller-provided
memory. It does not claim hardware-atomic writes across separate buffers or
durable transaction atomicity. M8-025 still owns durable commit, retry,
rollback, freeze, replay, and crash recovery.

## Safe core adapter boundary

The sibling FFI crate cannot call the current crate-private operations
directly. Bundle 7 may add a narrow safe core facade solely for the exact 37
symbols. It must:

- expose operation-specific owned-byte entrypoints, not internal graph types;
- construct private workflow/replay witnesses only from complete canonical
  predecessor and M8-025 authority inputs fixed by the slot manifest;
- never infer phase from secret-state contents alone;
- call one private operation and consume its `Completed<T>` once;
- serialize every required complete typed result member without dropping,
  inventing, or duplicating authenticated authority;
- keep `ValidatedChatTextV1` and other confidential owners unobservable except
  through the one consuming publication path; and
- remain unavailable to ordinary runtime consumers through package, loader,
  feature, or re-export paths.

The core crate continues to forbid unsafe code. All pointer handling remains
inside the tiny FFI crate.

## Dart binding contract

Bundle 7 adds a standalone, non-published (`publish_to: none`),
qualification-only Dart package outside `apps/flutter_app`.

- One typed Dart method corresponds to each C symbol. There is no public
  generic `invoke`, operation enum, or dynamic symbol selector.
- Arguments and results are `Uint8List` or small nominal opaque-byte owners.
  Dart never parses or reconstructs authenticated protocol fields, state roles,
  keys, digests, headers, envelopes, or plaintext structure.
- The binding accepts an already-opened `DynamicLibrary`. It contains no
  default library name, environment fallback, platform switch,
  `DynamicLibrary.process`, search path, or ordinary runtime selection.
- Qualification harnesses open one explicit absolute artifact path. Ordinary
  app code never imports or constructs the binding.
- Dart allocates reviewed fixed maxima so randomized/stateful operations run
  exactly once. On `OK`, it copies actual output bytes to new Dart owners and
  wipes/frees native scratch. On failure, it wipes/frees all native buffers and
  exposes only the coarse disposition.
- Dart heap wiping is best-effort and is not a protected-memory claim. Durable
  protected custody remains M8-025. Bundle 7 adds no per-key Dart access.

The existing ordinary libsignal bridge is explicitly not a template: its JSON/
map framing, Rust-allocated strings, free symbol, callbacks, authenticated-field
reconstruction, default loader, and ordinary staging paths remain separate and
unchanged.

## Release-exclusion boundary

Bundle 7 must not change or consume:

- `apps/flutter_app` imports or startup;
- the ordinary application pubspec;
- Android main `jniLibs`;
- Windows runner `third_party` or CMake install rules;
- ordinary protocol bridge build/staging scripts;
- default library names or runtime selectors;
- release bundles, packaging, backend paths, or deployment configuration; or
- `native/libsignal_bridge` behavior or exports.

Android may use only a distinct qualification package and ephemeral
harness-private `jniLibs` tree. Windows may load only the exact DLL by explicit
absolute path from a dedicated qualification harness. macOS host qualification
uses the same explicit-path rule. Cleanup must prove no harness artifact was
left in an ordinary app or release path.

## Implementation slices

1. Freeze and independently review the exact 37-row slot/cap/secrecy manifest,
   generated C header, status table, and absence gates. No export executes a
   core operation in this slice.
2. Add the narrow safe core facade and complete member-coverage tests without
   FFI exports.
3. Replace the one-input/one-output helper with internal multi-input/
   multi-output atomic-publication machinery and exhaustive boundary tests.
4. Add the three lifecycle exports and independently review state ownership.
5. Add invitation/reply exports.
6. Add the thirteen bootstrap-control family pairs.
7. Add receive-possession-challenge and established-message pairs.
8. Add the standalone opaque Dart binding and compile/source absence gates.
9. Run the approved release-excluded macOS, Android, and Windows ABI cadence.
10. Run final conformance, source/provenance, export, ordinary-path absence,
    existing-libsignal regression, and independent security/privacy review.

Each implementation slice requires bounded independent review before the next
security surface broadens. A finding that changes product behavior, wire bytes,
custody, detailed diagnostics, retry/freeze semantics, ordinary runtime
selection, packaging, or delivery returns to Brothanic. Mechanical repairs
inside this frozen contract do not.

## Acceptance gates

- Exact 37-symbol allowlist on Mach-O, ELF, and PE, with no other defined
  application-suite exports.
- Generated header/Dart typedef/manifest equality across 32-bit and 64-bit
  `size_t` layouts and platform calling conventions.
- Every input, output, and length range participates in mechanically generated
  pairwise null/alignment/wrap/overlap coverage for every symbol.
- Every under-capacity permutation proves all maxima are reported, operation/
  RNG/provider call counts remain zero, and output buffers stay untouched.
- Injected failure and panic after each state/provider/result construction
  point proves all valid length slots are zero, every output sentinel is
  untouched, and secret/plaintext owners are zeroized.
- Exact status coverage distinguishes unauthenticated rejection,
  authenticated state conflict, provider unavailability, and internal failure
  without adding diagnostic detail.
- Every success proves replacement state and the complete typed result are
  published together and neither can escape alone.
- All seventeen families pass positive and applicable direction-specific
  negatives through the exact accepted private wrappers; lifecycle inventory,
  finalization, challenge follow-up, replay, and validated-content authority
  remain complete.
- Dart source gates reject protocol decoding, JSON/maps/hex/base64 DTOs,
  generic dispatch, default loaders, ordinary app imports, and per-key access.
- macOS host, real Android qualification Dart-to-native, and Windows ABI
  round trips pass under explicit-path release-excluded harnesses.
- Ordinary app loaders, `jniLibs`, Windows `third_party`, CMake/package rules,
  release bundles, backend, `native/libsignal_bridge`, and ordinary-runtime
  selection remain byte-identical or pass exact reviewed absence gates.

## Nonclaims and next gate

This contract authorizes only the first bounded slot-manifest/header/status/
absence-gate implementation slice after independent exact-byte acceptance. It
does not yet authorize all 37 exports, the Dart binding, platform loading, or
the later slices merely because they are listed.

It establishes no ordinary runtime, ABI compatibility with a shipped client,
protected persistence, cross-device atomicity, co-custody, backend behavior,
production readiness, release selection, delivery, or shipping claim.

Next gate: independent exact-byte ABI/security and Dart/privacy review of this
contract. `ACCEPT` unlocks only slice 1. `REPAIR_REQUIRED` returns to bounded
contract repair and fresh re-review. Any genuinely changed owner consequence
stops at `OWNER_GATE`; drift stops fail-closed.
