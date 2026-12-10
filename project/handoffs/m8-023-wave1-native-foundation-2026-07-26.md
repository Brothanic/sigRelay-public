# M8-023 Wave 1 Native Foundation Handoff - 2026-07-26

## Task

- ID: M8-023
- Branch: `task/m8-023-implement-native-v2-application-suite-runtime`
- Status at launch: `in-progress`
- Dependencies satisfied: yes; M8-022 closed at `0a679fc`
- Architecture/redev gate: closed by the project owner on 2026-07-26

## Why This Wave Exists

The exact M8-022 package is assigned, but ordinary runtimes still reject every
assigned row. This first implementation wave creates the isolated native
runtime foundation without attempting the whole protocol/crypto suite or
letting the development package leak into normal application loading.

## Required Starting Context

Read first:

- `AGENTS.md`
- `README.md`
- `project/board.md`
- `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`
- `project/handoffs/m8-022-closure-2026-07-23.md`
- `docs/account-conversation-epoch-contract.md`
- `docs/m8-022-minimal-v2-wire-profile.md`
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_qualification/allocation_input/OWNER_ALLOCATION_INPUT.json`
- `docs/agent-implementation.md`
- `docs/coding-conventions.md`

Inspect the isolated qualification workspace only as a normative/evidence
reference. Runtime code must not import or depend on qualification fixtures.

## Wave 1 Objective

Create a self-contained `native/v2_dev_application_suite/` Rust workspace with:

- one safe authoritative core crate;
- one tiny separate C-compatible FFI crate;
- runtime-owned exact profile/type/error definitions for the approved
  `0x0001 / 0x0002 / 0x8000 / SRBE-1` target;
- a strict pointer-plus-length opaque byte boundary, with no ABI-local
  request/response frame, suitable for Dart now and other language bindings
  later;
- fail-closed parsing and tuple rejection tests;
- test-private deterministic seams only where necessary, with no
  deterministic-runtime RNG path.

The FFI foundation contract is exact:

- library `sigrelay_v2dev_application_suite`;
- symbols `sigrelay_v2dev_abi_v1_<typed_operation>`;
- one C function per typed operation, never a generic dispatcher or ABI-local
  request/response protocol;
- pointer-plus-length opaque canonical inputs and caller-owned output buffers;
- no handles, callbacks, Rust-owned foreign buffers, ABI magic/header/revision,
  operation IDs, JSON, maps, strings, or detailed error objects;
- `uint32_t` statuses: `0 OK`, `1 INVALID_ARGUMENT`,
  `2 INVALID_CANONICAL_INPUT`, `3 OUTPUT_TOO_SMALL`,
  `4 INTERNAL_FAILURE`;
- output remains untouched unless status is `OK`; output length is actual bytes
  on `OK`, required capacity on `OUTPUT_TOO_SMALL`, and zero otherwise;
- apply each assigned canonical type's own cap before allocation or parsing;
- input is copied exactly once into Rust-owned memory and never reread;
- checked pointer-range arithmetic and overlap rejection occur before any Rust
  shared/mutable slices are constructed;
- no random/stateful operation may execute twice to answer a sizing query;
- every export catches unwinds and prevents panics/partial output from crossing
  C;
- only complete assigned typed validators may be exported. If Wave 1 does not
  yet implement a complete assigned type, keep the FFI machinery internal and
  export no placeholder operation.

The worker may add a focused compile/test helper under the new workspace only
if it cannot stage or copy artifacts into application/release directories.

## Explicit Non-Goals

- Do not implement the complete HPKE/signature/state-machine suite in this
  wave.
- Do not edit `native/libsignal_bridge`.
- Do not add values to ordinary/default dispatch, persistence, transport,
  loaders, Android `jniLibs`, Windows `third_party`, or release configuration.
- Do not add Dart/Flutter code yet.
- Do not expose maps, JSON, hex fields, individual secret keys, or
  authenticated structure fields over FFI.
- Do not invent a generic ABI frame, ABI operation registry, profile-query
  object, handle lifetime, detailed status taxonomy, or placeholder export.
- Do not create backend/client persistence or OS-custody semantics; those
  remain M8-024/M8-025.
- Do not copy qualification fixtures into product runtime or claim the
  qualification harness itself is runtime code.

## Owned Files

- `native/v2_dev_application_suite/**`

The worker must not edit task/board/README/handoff state. The development manager owns
workflow documentation and landing.

## External Lookup Policy

`none`. Use the pinned local M8-022 normative and qualification references.
Stop and report if those references do not resolve an implementation detail.

## Safety and Change Discipline

- No secrets or credential reads.
- No destructive commands.
- Do not revert unrelated changes.
- Do not commit.
- Keep all generated `target/` and other build outputs untracked/ignored.
- Stop instead of silently choosing new protocol or ABI semantics.

## Validation

At minimum:

- `cargo fmt --check` for the new workspace;
- `cargo check --locked` for the new workspace;
- `cargo test --locked` for the new workspace;
- `git diff --check`.

Record honestly if the local environment prevents any gate.

## Return Format

Return:

1. concise implementation summary;
2. exact changed files;
3. exact validation commands/results;
4. unresolved questions or security concerns;
5. confirmation that ordinary loaders/release paths and
   `native/libsignal_bridge` were untouched.
