# M8-023 v5 Stage 3 codec-recovery contract

## Purpose

Recover fail-closed from the sole authorized v5 first execution without
reopening the executed comparator, constructing another candidate, or
weakening the immutable accepted-v4 boundary.

The sole execution ran at
`937a374829232e13b0f92c646ae320a4a8201f75`. It invoked the private builder
once and stopped before returning a candidate because
`BootstrapControlCarrierHeaderCore` rejected bootstrap-control content value
`0x800B`. Successful candidate constructions and generated or retained
successor bytes remain zero. The post-failure baseline is clean synchronized
commit `bab5d9f87d3fc173f665367e190d683e5efaedaa`, tree
`3dc8ea2d4619c151090d9a792c7831c7905e9945`.

## Reconciled boundary

Two independent read-only reviews agreed that the codec defect is the missing
append-only `bootstrap_control_content` values. They disagreed on whether to
mutate the old Stage 3 checker and generator mutual anchor. The stricter
boundary is selected: the executed comparator, generator, and old first-
execution checker remain byte-for-byte immutable. A new compile-only recovery
checker owns the new state.

The implementation checkpoint may change exactly these four suite paths:

- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/src/codec.rs`
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_codec_recovery.py`
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json`
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/README.md`

No other path is authorized.

## Exact codec delta

The recovery checker must load the failed-baseline codec Git blob
`c882d3bd7b40b2e3c714351ce68292dc492b4bf0`, find the predecessor `CONTENT`
sequence exactly once, synthesize only this ordered append, and require the
materialized candidate codec to equal the synthesized bytes exactly:

```rust
const CONTENT: &[u16] = &[
    0x8000, 0x8001, 0x8002, 0x8003, 0x8004, 0x8005, 0x8006, 0x8007, 0x8008, 0x8009, 0x800A, 0x800B,
    0x800C,
];
```

The expected recovered codec SHA-384 is
`d062a5278aa5c01d6d83f76f73df95deea3390c158b4d41cde07e9ee0e214795d793da3b27b1e33d2a045cf21c2e75bf`
and its expected Git blob is `e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`.
The checker must synthesize this rustfmt-canonical whole-file form, not the
unformatted one-line append.

These numbers are values in the independent `bootstrap_control_content`
registry used by field 5 of object `0x8014`,
`BootstrapControlCarrierHeaderCore`. Existing object-type values `0x800B` and
`0x800C` continue to identify `BootstrapPreludeCore` and
`BootstrapInstanceCore`. Equal numeric values across registries imply no
semantic equivalence. No object layout, cross-field rule, function, module,
macro, attribute, or other codec byte may change.

## Immutable anchors

The new checker must pin and materialize at least:

- failed bookkeeping baseline:
  `bab5d9f87d3fc173f665367e190d683e5efaedaa`;
- failed first-execution source:
  `937a374829232e13b0f92c646ae320a4a8201f75`;
- baseline repository tree:
  `3dc8ea2d4619c151090d9a792c7831c7905e9945`;
- baseline v5 suite tree:
  `a4f2d9a7b5b3b83fbf17d0f5daff70d7c49657af`;
- immutable generator blob:
  `5995ae8ed9112ebf1a4e671faf7aa8da37ddca39`;
- immutable first-execution checker blob:
  `2a78bdcdb2c4657a87c0c518dd625d839095f95c`;
- predecessor codec blob:
  `c882d3bd7b40b2e3c714351ce68292dc492b4bf0`;
- immutable accepted-v4 commit, tree, manifest, source, artifacts, and owner
  authority already pinned by the Stage 3 gate.

The checker must also pin the exact documentation-only commit containing this
contract as its recovery-contract baseline. Git reads must reject repository,
index, object-directory, and replacement-ref environment overrides and use
replacement-object-resistant object lookup.

## Truthful state and checker obligations

The README and machine-readable successor contract must say:

- generator executions: `1`;
- successful candidate constructions: `0`;
- generated or retained successor bytes: `0`;
- failed execution commit: `937a374829232e13b0f92c646ae320a4a8201f75`;
- terminal failure: unknown/illegal bootstrap-control content registry value
  `0x800B`;
- second execution authorized: `false`;
- owner acceptance and qualification evidence remain absent.

The schema change is exact. Preserve the complete `stage_2b` object unchanged
as compile-only history with zero executions. Change top-level `source_stage`
to `STAGE_3_CODEC_RECOVERY_COMPILE_ONLY_POST_FAILED_EXECUTION`. Update the
existing `stage_3` object to retain its authority, contract, capability, test
identity, builder-call, and 897/72/969 fields while setting/adding exactly:

```json
"generator_executions": 1,
"successful_candidate_constructions": 0,
"generated_successor_bytes": 0,
"first_execution_commit": "937a374829232e13b0f92c646ae320a4a8201f75",
"first_execution_result": "FAILED_BEFORE_CANDIDATE",
"terminal_failure_id": "BOOTSTRAP_CONTROL_CONTENT_REGISTRY_0X800B_REJECTED",
"terminal_failure": "BootstrapControlCarrierHeaderCore unknown/illegal registry value 0x800B",
"second_execution_authorized": false,
"acceptance_claim": false
```

Add exactly this current recovery object, with the four `authorized_paths`
listed in the same order as the implementation allowlist above:

Paths in quoted blocks of this record are source-time paths; resolve them at `ref/m8-023-step3-frozen`.

```json
"stage_3_codec_recovery": {
  "baseline_commit": "bab5d9f87d3fc173f665367e190d683e5efaedaa",
  "capability": "COMPILE_ONLY_EXACT_CODEC_ALLOWLIST_RECOVERY",
  "authorized_paths": [
    "tools/m8_022_application_suite_requalification_v5/src/codec.rs",
    "tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_codec_recovery.py",
    "tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json",
    "tools/m8_022_application_suite_requalification_v5/README.md"
  ],
  "codec_predecessor_blob_oid": "c882d3bd7b40b2e3c714351ce68292dc492b4bf0",
  "codec_recovered_blob_oid": "e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab",
  "generator_executions": 1,
  "successful_candidate_constructions": 0,
  "generated_successor_bytes": 0,
  "second_execution_authorized": false,
  "acceptance_claim": false
}
```

Add `locked_during_stage_3_codec_recovery` with the existing Stage 3 locked
items plus `second_execution`, `comparator_changes`, `generator_changes`, and
`accepted_v4_changes`. The new checker must require exact equality for the
updated `stage_3`, new recovery object, and recovery lock list.

The checker must prove exact four-path worktree/index/clean-commit closure,
regular `0644` single-link files, no symlink or case aliases, no hidden index
flags, no ignored governed material, and no mutation of the immutable generator
or old comparator checker. Whole-file codec mutation probes must reject a
missing, reversed, duplicated, or extra value; `0x800D`; changes to either
object-layout arm; movement/removal of `U16(CONTENT)`; and any unrelated source
or capability change.

## Authorized gates

Using fresh disposable external Cargo home and target directories:

1. the new structural recovery checker and its mutation probes;
2. `cargo fmt --all -- --check`;
3. locked/offline `cargo check --lib`;
4. locked/offline warnings-denied Clippy;
5. locked/offline `cargo test --lib --no-run`.

Repository/index snapshots must be identical before and after every compile-
only gate except for the exact authorized draft or staged checkpoint.

## Forbidden work and mandatory stop

Do not run any Rust test, filtered or ordinary. Do not call the private builder,
construct a candidate, write a package, retain bytes, produce qualification or
platform evidence, modify accepted v4, or touch provider, fixture, dependency,
Cargo, runtime, ABI/Dart, packaging, loader, ordinary-runtime, or release paths.

Fresh adversarial `SHIP` is required after implementation. Landing this
recovery checkpoint does not authorize a second execution. Stop after the
compile-only checkpoint is clean, synchronized, and recorded; a second-
execution decision is a separate manager gate.

## Result

The documentation-only boundary landed at
`e5fec7d16eaa3989edd43092593922416e1dc2df`. The exact four-path implementation
landed at `b9e3a247c927dfedf717a5f3a1ec805c0751a5c3`, its immediate single-parent
child, and is pushed and synchronized.

The recovered codec is exactly blob
`e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`, SHA-384
`d062a5278aa5c01d6d83f76f73df95deea3390c158b4d41cde07e9ee0e214795d793da3b27b1e33d2a045cf21c2e75bf`.
The generator remains blob `5995ae8ed9112ebf1a4e671faf7aa8da37ddca39`
and the executed first-execution checker remains blob
`2a78bdcdb2c4657a87c0c518dd625d839095f95c`.

The first implementation review found three gate defects: non-isolated Python
startup, insufficient immediate-parent proof, and incomplete frozen-file mode
closure. All three are handled. Final semantic and adversarial re-reviews are
`SHIP`; no finding is pending or rejected. The isolated recovery checker,
formatting, locked/offline library check, warnings-denied Clippy, and locked/
offline test compilation all pass with unchanged repository/index snapshots.
No Rust test or builder ran.

One pre-existing ignored accepted-v4 Cargo `target/` cache prevented the first
checker run. It was verified as unused build output and moved to Trash; no
tracked file changed.

Generator executions remain exactly one: the historical failed execution.
Successful candidate constructions and generated or retained successor bytes
remain zero. A second execution remains unauthorized. Mandatory stop honored.
