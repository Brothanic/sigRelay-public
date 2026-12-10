# M8-023 Bundle 5 ML-DSA `.2` lifecycle-successor contract

## Purpose

`ml-dsa 0.1.1-sigrelay.2` repairs the evidence-lifecycle contradiction found
before native-core integration. It remains
`DEVELOPMENT_ONLY_NOT_DELIVERABLE`. It grants no consumer switch, provider
implementation, ordinary-runtime, release, delivery, or upstream-contact
authority.

## Immutable source relation

- `.1` remains the accepted source-hardening checkpoint.
- The verifier and recorder hard-pin `.1`'s complete source-tree SHA-384 as
  `9e6a5157bcd6bc0064e84b7afbfa36f951c4af6a5e9a533372928ace4f00e5b75af9e5ea9ca94f031b748f9efe7d8cbd`.
- Every `.2` Rust source file must be byte-identical to `.1`.
- The sorted recursive Rust census (`UTF-8(relative path)`, NUL, raw bytes,
  with no separator after bytes) is independently frozen for predecessor,
  reconstructed successor, and checked-in successor at SHA-384
  `4690e0f2325e4dd33d2d02f91fe717cdaeac2a4317be00ab3bbac81be6c218f1ec7ec1e649eaad0689037e61eeaac675`.
- Evidence regeneration refuses to run if either predecessor pin or the
  successor Rust census differs.
- `.2` changes only package/lock identity, lifecycle notices, consumer-aware
  verification, and directly required reconstruction evidence.
- The pristine archive, PR 1386 backport, and accepted secret-lifetime,
  contained-failure, partial-entropy, locked-resolution, and terminal-nonce
  patches remain the same ordered authority.

## Consumer-state model

Consumer state is deliberately not a fixed claim in immutable source evidence.
The verifier requires exactly one explicit state:

- `source-only`: native core still resolves exact registry `ml-dsa 0.1.1` with
  only `alloc,zeroize`; no local `.2` consumer is present.
- `integrated-core`: native core alone declares the exact direct `.2` path,
  exact prerelease version, disabled defaults, and only
  `alloc,rand_core,zeroize`; Cargo resolves exactly one local `ml-dsa` with no
  registry/Git duplicate and the matching lock/feature graph.

The manifest census parses TOML structurally. Exactly one unconditional,
normal, non-optional, unrenamed `[dependencies].ml-dsa` entry may exist, and it
must be in core. Target-specific, development, build, workspace, alias,
`[patch]`, `[replace]`, and any other native direct declaration are rejected.
Cargo metadata independently requires the only direct edge to have normal
kind, no target, no rename, and the exact physical package identity.

## Cargo environment claim

Resolution identity is proved only in the verifier-created environment:

- inherited Cargo, Rustup, compiler-wrapper, Rust flags, and home-selection
  overrides are not passed;
- no Cargo `config` or `config.toml` may exist in Cargo's native-workspace
  ancestor/default-home discovery surface or below `native`;
- the platform-default Cargo home is retained only for its existing offline
  package cache; and
- Cargo runs locked and offline with an isolated target directory.

Source-only binds the canonical crates.io source and exact lock checksum;
integrated-core additionally binds metadata to the physical checked-in `.2`
manifest. This does not claim that arbitrary caller environments are safe.
Repository line-ending/binary/patch-whitespace behavior is separately checked
through effective `git check-attr` results for every actual `.2` file. Ordinary
text must be LF; the retained crate must be binary; the upstream patch keeps its
exact `-blank-at-eol` exception; and both root/nested downstream patch globs must
resolve to `-whitespace`. Synthetic future paths retain both patch-rule probes.
A temporary Git repository appends a later path-specific
`source/src/signing.rs -text` override, proves that it becomes effective, and
requires the class validator to reject it.

Selecting a verifier state validates repository reality; it cannot mutate the
consumer and is not transition authority. The current authorized state is
`source-only`. `integrated-core` may be used only after fresh independent `.2`
security and supply-chain acceptance and a separately bounded integration
phase.

## Fail-closed requirements

The lifecycle verifier must reject:

- an omitted or unknown consumer state;
- a state argument that disagrees with manifest, lock, or metadata;
- workspace inheritance, `[patch]`, registry/Git substitution, wrong path,
  `[replace]`, Cargo source replacement, wrong version, default/getrandom
  features, missing `rand_core` after integration, duplicate packages, or
  another direct consumer/kind/target/rename;
- any `.2` Rust-source difference from accepted `.1`;
- reconstruction, archive, patch, license, mode, line-ending, inventory, or
  evidence drift; and
- any notice that loses the development-only status, both explicit states, or
  the statement that verification is not authorization.

## Current gate

```sh
python3 -B third_party/ml-dsa-0.1.1-sigrelay.2/evidence/verify.py \
  --consumer-state source-only
```

Then run locked/offline library check and tests with
`alloc,rand_core,zeroize`, production-library Clippy with warnings denied, and
an exact recursive `.rs` comparison against `.1`.

Delivery remains prohibited by `M8-023-PREDELIVERY-MLDSA-001` and requires a
fresh upstream/delta/maintenance review plus the project owner's explicit decision.
