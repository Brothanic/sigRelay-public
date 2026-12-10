# M8-023 v5 Stage 2B private generator-source contract

Date: 2026-08-05

Status: `SHIP_SOURCE_CHECKPOINT`

## Why this checkpoint exists

Stage 2A closed the exact four added-carrier topology without construction
capability. The next checkpoint must make the real v5 generator source
reviewable while preserving the mandatory stop before any successor byte is
constructed.

Two fresh read-only planning lanes agreed on the exact v4-derived semantic
delta. The adversarial lane rejected copying v4's executable surface because
its binary, public `generate`/`verify` functions, `self_test`, and ordinary
tests can construct or write a package. This contract adopts the stricter
compile-only boundary.

## Exact boundary

Stage 2B is one library-only Rust package. It may contain a complete private,
deterministic, in-memory candidate-package implementation, but nothing in this
checkpoint may invoke it.

- Preserve the existing public Stage 2A topology resolver.
- Add only private generator, codec, and qualification-provider modules.
- The complete package builder is private and zero-argument.
- There is no `src/main.rs`, binary, CLI, build script, example, benchmark,
  doctest, integration test, public generator API, output-root parameter,
  filesystem sink, or execution adapter.
- No test, static initializer, checker, build command, or validation command
  may call the package builder, graph builder, generator, verifier, or any
  construction path.
- Compile and Clippy are allowed with locked/offline dependencies and fresh
  disposable Cargo state outside the repository. Test execution is forbidden;
  a no-run compile is unnecessary because Stage 2B adds no test target.

The only authorized v5 path changes are:

- modify `README.md`, `Cargo.toml`, `Cargo.lock`,
  `schema/successor_contract.json`, and `src/lib.rs`;
- add `src/generator.rs`, `src/codec.rs`, `src/provider.rs`,
  `fixtures/limit_boundary_structural_vectors.json`,
  `fixtures/role_mapping_structural_vectors.json`, and
  `scripts/check_stage2b_private_generator_source.py`.

Every pre-existing Stage 1/2A file not named above remains byte-identical.
Accepted v4 and every path outside the v5 directory remain byte-identical
except the task, board, and this handoff used to record the checkpoint.

## Exact semantic delta

The private generator source reuses the accepted v4 codec, provider pins,
deterministic labels, authenticated graph, existing 897 vector paths,
HPKE info/AAD/envelope construction, and package algorithms as historical
source inputs. It changes only:

1. version/package and immutable accepted-v4 authority;
2. exact accepted-v4 181-row assignment prefix plus
   `RECEIVE_MANIFEST/0x800B` and `RECEIVER_READINESS/0x800C`;
3. the four Stage 2A-authorized opposite-direction carrier mappings; and
4. projected censuses `183/14/29/37/13/26/32` and `969/974/976`.

The four carriers use only the fixed Stage 2A tags, operation IDs, header and
envelope types, HPKE/AAD purpose, bootstrap scope, non-relationship direction,
recipient bootstrap-control key role, recipient-owned key, and recipient
phase-owned binding. Existing sender-readiness dispatch remains distinct from
new receiver-readiness dispatch. Caller-selected relationship, direction,
family/instance, key, binding, proof, predecessor, assignment, tuple, tag,
operation, phase-map order, feature, environment, or output authority is
forbidden.

## Required gate

The Stage 2B checker must pin clean baseline
`c4d44ddbcd6918e3951bf1526ceda63fec08581f`, the Stage 2A commit/tree, accepted
v4 source blobs and immutable authority, exact allowed path/mode/blob closure,
and mutual checker/source hashes. It must reject mixed staging, hidden index
flags, ignored/untracked output, symlink/hardlink/special aliases, extra Rust
production items, hidden construction entrypoints, tests or suffix items,
include/environment/filesystem/process/network/time/RNG/thread APIs, target or
feature expansion, unlocked dependencies, and any out-of-scope path.

The manager runs only:

```text
python3 scripts/check_stage2b_private_generator_source.py
cargo fmt --all -- --check
cargo check --locked --offline --lib
cargo clippy --locked --offline --lib -- -D warnings
```

using fresh external Cargo home and target directories, with repository/index
state proven unchanged before and after.

## Mandatory stop

Stop after independent adversarial source review and the compile-only gates.
Do not invoke the builder or construct even an in-memory successor package.
Do not add a binary, output sink, vectors, artifacts, manifest, package digest,
receipts, provenance, platform evidence, combiner output, owner output,
runtime/ABI/Dart, ordinary-loader, packaging, or release change.

The first execution is a separately bounded checkpoint. It must immediately
bind generated output to the exact accepted-v4 byte/path subset and exactly 72
additions before any provider, platform, evidence, or owner-acceptance phase.

## Closure

The exact eleven-path Stage 2B source checkpoint landed and was pushed at
`8b5bca7f306c53ef7dde4e830aa57e04592a304e`. The fully staged and clean
post-commit Stage 2B checker both pass. Formatting, locked/offline library
check, and warnings-denied locked/offline Clippy pass with disposable external
Cargo state.

Fresh adversarial review found stale v4 census/content reconstruction and
metadata branches, incomplete production-item/capability probing, and missing
Git-mode closure. A separate focused checker attack then demonstrated
lowercase assume-unchanged acceptance and hidden lib/visibility adapter
bypasses. All findings and the related mixed-layout probe weakness were
corrected and re-reviewed. Final semantic and checker verdicts are both
`SHIP`; no finding remains pending or rejected.

No test, builder, graph, generator, package, manifest, digest, artifact,
provider receipt, platform, evidence, owner-output, runtime, ABI/Dart,
packaging, ordinary-loader, or release path was invoked or created. Generator
executions and generated successor bytes remain exactly zero.
