# ml-dsa 0.1.1-sigrelay.2 lifecycle successor

**DEVELOPMENT_ONLY_NOT_DELIVERABLE**

This directory is the immutable, local source-and-evidence package for the
temporary sigRelay downstream hardening of `ml-dsa 0.1.1`. Version
`0.1.1-sigrelay.2` is a lifecycle-only successor to the accepted `.1` source
checkpoint. Every Rust source file is byte-identical to `.1`; no algorithm,
parameter, encoding, verification, signing, or wire behavior changed.
The verifier hard-pins accepted `.1`'s complete source-tree SHA-384
`9e6a5157bcd6bc0064e84b7afbfa36f951c4af6a5e9a533372928ace4f00e5b75af9e5ea9ca94f031b748f9efe7d8cbd`
and the recursive Rust census SHA-384
`4690e0f2325e4dd33d2d02f91fe717cdaeac2a4317be00ab3bbac81be6c218f1ec7ec1e649eaad0689037e61eeaac675`.
The recorder refuses to regenerate evidence unless both predecessor pins and
the successor Rust census match.

The `.2` change is deliberately limited to:

- exact downstream package and lock identity;
- truthful lifecycle notices;
- an explicit, consumer-aware verification contract; and
- the minimum reconstruction evidence for those changes.

Consumer state is not frozen as a mutable present-tense claim inside the source
tree. The verifier requires the caller to select one exact state:

- `source-only` proves that no native core consumer has switched; or
- `integrated-core` proves the separately reviewed, exact native-core path
dependency and rejects wrong paths, versions, sources, features, consumers,
  registry/Git duplicates, conditional/dev/build/workspace/renamed/optional
  declarations, source replacement, or lock drift.

The existence of `integrated-core` verification is not authorization to switch
a consumer. The current workflow permits only `source-only`; integration starts
only after this successor receives fresh independent security and supply-chain
acceptance. Current workflow state belongs in the outer task/provenance record,
not in this immutable package.

The package retains the exact crates.io `0.1.1` archive, both upstream licenses,
RustCrypto PR 1386, and the accepted sigRelay secret-lifetime,
contained-failure, partial-entropy, locked-resolution, and terminal-nonce
hardening patches. The pristine archive checksum authenticates only that
archive; the ordered patch series and lifecycle verifier authenticate the
modified source.

Cargo resolution is proved only in the verifier-created environment: inherited
Cargo/Rustup/compiler and home-selection override variables are discarded; no Cargo `config` or
`config.toml` may exist in the native-workspace ancestor/default-home discovery
surface or below `native`; the platform-default Cargo home supplies only its
existing package cache; and every Cargo command is locked and offline. This is
not a claim that arbitrary caller environments are safe. Effective repository
attributes are checked with `git check-attr` for every actual `.2` file:
ordinary text must be LF, the retained crate must be binary, the upstream patch
keeps its exact whitespace exception, and root/nested downstream patch globs
remain disabled for whitespace checks. Synthetic future patch paths and a real
`source/src/signing.rs -text` later-override rejection probe close the rule-order
boundary.

Run the currently authorized source-only gate from the native workspace:

```sh
python3 -B third_party/ml-dsa-0.1.1-sigrelay.2/evidence/verify.py \
  --consumer-state source-only
```

The supported archive-complete library gate remains
`alloc,rand_core,zeroize`: locked/offline check, 40+ focused/library tests, and
library Clippy with warnings denied. The published archive omits the external
Wycheproof/key-generation/signature-generation fixtures, so full-package
fixture tests are not claimed or fabricated.

No upstream maintainer has been contacted. Before any delivery, run the full
fresh review and owner gate `M8-023-PREDELIVERY-MLDSA-001`. Nothing here
satisfies that gate or authorizes an ordinary runtime, release, or delivery.
