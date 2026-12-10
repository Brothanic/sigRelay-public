# M8-023 v5 first-execution comparator contract

## Baseline and purpose

This checkpoint starts from clean synchronized commit
`69b60b1a36e9a5d4226d8f13b781e4c8340d085c`. Stage 2B is source-only and has
never invoked its private builder. This contract permits the first and only
construction in this checkpoint, coupled atomically to an independent
accepted-v4 comparator.

No new owner/ReDev decision is required. The owner-approved two assignments,
four opposite-direction carriers, and projected counts are already fixed; this
checkpoint tests those fixed semantics and must not change them.

## Accepted authority

- accepted-v4 output commit:
  `ebc935260cc066b54d7d557cef2c72a6086212fa`;
- accepted-v4 artifact tree:
  `d1702ae4cf813f56b977907febcf1555f3f03fee`;
- accepted-v4 `MANIFEST.json` blob:
  `d5c59616608b7d373986e520721b4249fe9e0a2a`;
- accepted-v4 package root:
  `f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`;
- reviewed v5 private source commit:
  `8b5bca7f306c53ef7dde4e830aa57e04592a304e`.

The structural gate must prove the materialized accepted-v4 manifest and all
files it references have the exact Git blobs and `100644` modes from the pinned
artifact tree. Mutable branches, tags, `HEAD`, candidate metadata, and regenerated
v4 output are not authority.

## Exact execution surface

Add one `#[cfg(test)]` child module inside v5 `src/generator.rs` containing one
private test with the exact fully qualified identity
`generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions`.
That test:

1. calls private zero-argument `build_package()` directly and exactly once;
2. retains the candidate `BTreeMap` only in memory;
3. reads only the pinned/materialized accepted-v4 manifest and its explicit
   files, without filesystem enumeration;
4. performs the complete comparator before returning success;
5. writes no file and exposes no public, binary, CLI, writer, verifier,
   self-test, output-root, environment-selected, feature-selected, or
   caller-selected protocol surface.

The exact test filter is the only authorized builder invocation. No ordinary
test suite or second execution is authorized.

## Independent comparator

The comparator must fail closed unless all of these hold:

- the accepted-v4 manifest has 902 artifact records: five fixed metadata paths
  plus exactly 897 `vectors/` paths;
- every accepted-v4 vector path exists at the identical candidate path with
  identical length, SHA-384, and bytes;
- candidate-minus-v4 equals an independently encoded exact 72-path allowlist:
  four approved carrier instances times the fixed three core and fifteen HPKE
  outputs; the allowlist must not be derived from the candidate manifest or the
  candidate generator's expected-path logic;
- no accepted path is deleted, renamed, replaced, or reordered in the filtered
  predecessor manifest sequence;
- the candidate contains exactly 969 vector paths, 974 manifest artifact
  records, and an exact 976-path in-memory complete-package set consisting only
  of those 974 paths plus literal `MANIFEST.json` and `PACKAGE.sha384`, with no
  unexpected path;
- the four additions reconstruct the approved content tag, operation ID,
  opposite-direction family/instance, HPKE/AAD purpose, bootstrap scope,
  non-relationship direction, recipient bootstrap-control key/ownership,
  recipient phase binding, digest relationships, and envelope semantics.

The comparator may invoke v5 generator code only through its single direct
`build_package()` call. Its accepted-v4 parsing, expected-path construction,
byte/hash comparison, added-core parsing, digest checks, HPKE reconstruction,
and expected constants must live in a separately allowlisted comparator item
census and must not call or alias v5 generator encoding, expected-value,
validation, digest, provider, graph, or HPKE helper functions.

Candidate manifest and package-root values may be checked for internal closure
but are not retained, committed, named as evidence, or treated as acceptance.

## Required pre-execution gates

- a new first-execution checker with separate immutable anchors for authority
  baseline `69b60b1` and the eventual clean contract commit that immediately
  precedes implementation, plus the Stage 2B checker/source anchors, exact
  allowed path/blob/mode closure, and mutual checker/test anchors; the literal
  contract-commit anchor must be inserted before implementation review;
- exact Rust item and call-graph census proving one private test to one private
  builder call, with no alias, wrapper, macro, closure, static initializer,
  callback, subprocess, doctest, binary, example, bench, integration test, or
  public route;
- exact accepted-v4 Git authority and independent 72-path allowlist checks;
- real mutation probes for predecessor change/delete/rename, unexpected or
  missing addition, direction/tag/core/HPKE corruption, builder alias/second
  call, comparator bypass, mixed staging, hidden index flags, symlink/hardlink/
  special/case aliases, and mode-only changes;
- `cargo fmt --all -- --check`;
- locked/offline library check and warnings-denied Clippy;
- locked/offline compile-only `cargo test --lib --no-run`;
- fresh external Cargo home/target plus repository/index snapshot equality;
- fresh adversarial review with final verdict `SHIP` and no pending findings.

## Authorized run and stop

Run exactly once:

```sh
cargo test --locked --offline --lib \
  generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions \
  -- --exact --test-threads=1
```

Any mismatch is a hard stop and does not authorize regeneration, semantic
repair, or a second execution.

After either success or failure, remove disposable Cargo state and run the
repository/index/prohibited-path post-state checks. After success, also rerun
the structural checker and record only the textual census/result. After
failure, record the mismatch and stop; recovery requires a separately bounded
and reviewed checkpoint and no second execution is authorized. In either case,
no generated vector, package, manifest, digest, provider receipt, provenance,
platform evidence, combiner root, owner output, runtime/ABI/Dart,
ordinary-loader, packaging, or release change belongs in this checkpoint.

## Execution result

The sole authorized execution ran at clean synchronized commit
`937a374829232e13b0f92c646ae320a4a8201f75`. The exact filtered test invoked
the builder once and failed after 1.53 seconds:

```text
BootstrapControlCarrierHeaderCore unknown/illegal registry value 0x800B
```

The builder returned no candidate. The comparator therefore made no
897/72/969 claim. Generated or retained successor bytes, files, artifacts,
manifests, digests, evidence, and owner output remain zero.

Read-only diagnosis found the stale Stage 2B codec boundary: `src/codec.rs`
retains the accepted-v4 `CONTENT` allowlist `0x8000..0x800A`, while the approved
v5 generator constructs `RECEIVE_MANIFEST=0x800B` and
`RECEIVER_READINESS=0x800C`. Per this contract, no retry or repair occurred.
Disposable Cargo state was removed, and repository/index/prohibited-path
post-state checks passed unchanged. Any repair and any second execution require
a new separately bounded and reviewed checkpoint.
