# M8-023 Bundle 5 ML-DSA downstream-hardening contract

## Purpose

Create one temporary, development-only, exactly reproducible downstream
`ml-dsa` package so Bundle 5 can continue without weakening sigRelay's
secret-lifetime and contained-failure requirements.

This is not a maintained Git fork, delivery authorization, ordinary-runtime
integration, release approval, FIPS certification, or a claim that all
machine-level secret remnants can be erased.

## Owner direction

The project owner approved the private development patch and complete documentation on
2026-08-28. Security standards remain unchanged. Before anything containing
the downstream component is delivered, the complete current source and
upstream state must be reviewed again and the project owner must make a fresh explicit
delivery decision.

No upstream issue, pull request, advisory, email, or other contact is authorized
by this direction. An advisory draft may be prepared locally but must remain
unsent and outside Git/shared/synced project paths.

## Exact pristine authority

- Package: `ml-dsa 0.1.1`
- Crates.io archive URL:
  `https://static.crates.io/crates/ml-dsa/ml-dsa-0.1.1.crate`
- Crates.io/archive SHA-256:
  `add6b9d92e496f16f4526d68ff29da1483aba4b119baeab8bed3b9e3544a6f3d`
- Archive SHA-384:
  `eb5b9e93e108ba174846fcd9f4686444ed94406ba05648dee3f0314739c523ef57d7dddd1003eccaad70c3e07dbe0e21`
- Embedded VCS commit:
  `f75d5b829948988f18d9463f286805fb9410bcdd`
- Verified upstream commit root tree:
  `258e9eb981636596a4d951045e0c4c55f93e4873`
- Verified upstream `ml-dsa` subtree:
  `c00dfe409c49416c1c7859a1175a27fc27afbe73`
- License: `Apache-2.0 OR MIT`; retain both upstream license files byte-for-byte.

The archive checksum authenticates the crates.io archive. Embedded
`.cargo_vcs_info.json` records upstream's claimed source commit; the separate
Git tree verification binds that claim without pretending the normalized crate
archive and Git subtree are byte-identical.

## Required upstream security backport

Crates.io `0.1.1` predates RustCrypto PR 1386, which fixes two secret-derived
constant-time defects in key generation/signing.

- Merge commit: `31b75402e44bbd3b52745667c4aefc2f6fc7f081`
- Official patch SHA-256:
  `6fb0a69187b1e1a1d2dfb23a06471906f56f8ad01f84810e78f69ea46d6201a5`
- Official patch SHA-384:
  `6eafe16775b0a3ff242cd8ab409609ab0de9f81f1a186a9e36b77adf67c92cab530ad7c3dd93c581d06547855e72364f`
- Expected merged blob `src/algebra.rs`:
  `e9c918ddd6b7f68bd73a9fe50f0471ab9fa45d94`
- Expected merged blob `src/sampling.rs`:
  `8983eb8870bb2a18c0b53b4a0a146ef0a0a6a732`

Apply that patch as one distinct, byte-pinned upstream backport. Do not use the
merge commit or track `master`; both include unrelated post-release changes.
PR 1419's heap-layout change and all other post-release changes remain parked.

## Temporary component model

Build from a checked-in local path dependency, not a Git dependency:

```text
native/v2_dev_application_suite/
  third_party/ml-dsa-0.1.1-sigrelay.1/
    README.md
    evidence/
      ml-dsa-0.1.1.crate
      upstream-pr-1386.patch
      BASELINE.json
      PATCH_SERIES.json
      PATCHED_TREE.json
      verify.py
      patches/
    source/
      Cargo.toml
      Cargo.toml.orig
      LICENSE-APACHE
      LICENSE-MIT
      SIGRELAY-DOWNSTREAM.md
      src/
      tests/
```

- Package name remains `ml-dsa`.
- Downstream version is exactly `0.1.1-sigrelay.1` and `publish = false`.
- The workspace excludes the nested package explicitly.
- Cargo compiles checked-in `source/` directly. Builds perform no extraction,
  patch application, Git access, source generation, or network request.
- The core manifest uses one exact path dependency. No registry or Git
  `ml-dsa` may remain in the resolved graph.
- Fix LF/binary handling through `.gitattributes` so reconstruction is stable
  on macOS and Windows.
- Any changed downstream byte requires a new suffix, patch series, provenance
  root, independent review, and qualification.

## Allowed source delta

The source-change allowlist is:

- `Cargo.toml` / retained `Cargo.toml.orig` metadata;
- PR 1386's exact changes in `src/algebra.rs` and `src/sampling.rs`;
- sigRelay hardening in `src/signing.rs`, `src/sampling.rs`, and `src/ntt.rs`;
- the minimum crate-private support/tests required to zeroize `Hint` and
  audited secret wrappers;
- downstream-only documentation and tests.

Any change to parameters, encoding/decoding, verification semantics, public
wire bytes, algorithm selection, or another production source file stops for a
fresh design review.

The downstream `zeroize` feature must directly imply `shake/zeroize`. It may
not rely on unrelated whole-workspace HPKE feature unification.

## Hardening obligation

Use non-`Clone`, non-`Copy`, non-`Debug` crate-private RAII ownership wrappers
backed by `zeroize::Zeroizing<T>` when `zeroize` is active. Cover every
identified Rust-owned secret buffer in audited ML-DSA key derivation and
randomized empty-context signing, including:

- generated seed and key-derivation SHAKE state;
- `rhop`, `K`, `s1`, `s2`, secret NTT/inverse-NTT scratch, `As1_hat`, `t`, and
  `t0` sources before retained key ownership;
- partially or fully filled `rnd`, `rhopp`, `y`, transformed `y`, `w`, `w1`,
  encoded candidate material, `cs1`, `cs2`, candidate/rejected `z`, `r0`,
  `ct0`, negated/combined hint inputs, and rejected hint values;
- `expand_mask` buffers and secret-bearing NTT scratch arrays.

Every success, rejection `continue`, ordinary error, RNG partial-fill error,
and unwind path must cross deterministic RAII cleanup. Values intentionally
copied into an accepted public signature are public after acceptance; their
secret-derived source candidates still require cleanup.

Replace the randomized signing core's exhaustion panic with one crate-private
fallible path returning the existing opaque `signature::Error`. SigRelay
production may call only that reviewed fallible randomized path. Existing
infallible deterministic compatibility surfaces may remain for upstream API
compatibility but are forbidden sigRelay runtime callsites.

No transitive source fork is authorized. Exact current transitive crates
already expose the necessary `Zeroize` primitives; feature/provenance gates
must prove `shake/zeroize`, `module-lattice/zeroize`, and
`hybrid-array/zeroize` directly.

## Honest claim and nonclaims

Allowed claim:

> Every identified Rust-owned secret buffer in the audited key-derivation and
> randomized-signing paths is explicitly or RAII-zeroized on normal return,
> rejection, error, and unwind.

Required nonclaims: this does not prove erasure of compiler-generated moves,
registers, spill slots, allocator copies, abort paths, crash dumps, swap,
hibernation, hardware remnants, or every machine-level copy. It does not prove
constant-time execution, independent audit, FIPS-module certification,
production suitability, natural exhaustion reachability, or delivery safety.

## Evidence and verifier

The deterministic verifier must fail closed unless it reconstructs the exact
patched tree from the recorded archive and ordered patch series and proves:

- exact archive, VCS/tree, patch, license, file, mode, and patched-tree hashes;
- no undeclared files, symlinks, executables, or line-ending drift;
- exact downstream version, `publish = false`, manifest path, and feature edge;
- exactly one resolved `ml-dsa`, source `null`, at the checked-in path;
- no registry/Git duplicate or dependency-confusion escape;
- all baseline/backport/downstream bytes appear in provenance and source census;
- the original crates.io checksum is never presented as authenticating the
  modified downstream tree.

## Stable gates

- `MLD11_BASELINE_HASH_MISMATCH`
- `MLD11_CT_1386_MISSING`
- `MLD11_SHAKE_ZEROIZE_MISSING`
- `MLD11_KEYGEN_TEMP_ESCAPE`
- `MLD11_RNG_PARTIAL_FAILURE_ESCAPE`
- `MLD11_RHOPP_ESCAPE`
- `MLD11_REJECTION_TEMP_ESCAPE`
- `MLD11_EXHAUSTION_PANIC`
- `MLD11_RANDOMIZED_API_DRIFT`
- `MLD11_VECTOR_OR_WIRE_DRIFT`
- `MLD11_TRANSITIVE_FEATURE_DRIFT`
- `MLD11_FALSE_ERASURE_CLAIM`
- `M8-023-B5-MLDSA-CIRCL-VERIFY-001`
- `M8-023-B5-MLDSA-OUTPUT-ATOMIC-001`
- `M8-023-B5-MLDSA-RUNTIME-CALLGRAPH-001`

Required tests include unchanged upstream and retained vectors; exact pristine
versus patched signatures for fixed seed/message/context/randomness; randomized
empty-context sign/verify; CIRCL acceptance and wrong-input rejection; exact
32-byte RNG consumption; partial-fill failure; test-only forced exhaustion
returning opaque `Err` without panic; both rejection branches and success;
hybrid component nonpublication on failure; resolved feature proof; source
inventory; and representative release zeroize/barrier inspection as supporting,
not conclusive, evidence.

Run existing locked/offline portable workspace gates, unchanged FFI hash,
empty export census, and prohibited-path checks. macOS/Android/Windows provider
promotion remains at the already-approved joint Bundle 5-6 gate.

## Documentation and maintenance

Create and maintain:

- `docs/m8-023-ml-dsa-downstream-maintenance.md` for rationale, threat model,
  exact baseline/delta, claims/nonclaims, ownership, update triggers, rollback,
  sunset, upstream state, and `DEVELOPMENT_ONLY_NOT_DELIVERABLE` status;
- this handoff as the exact implementation/acceptance contract;
- downstream README and `SIGRELAY-DOWNSTREAM.md` notices;
- task/board/provenance updates reflecting only completed evidence.

No rebase, branch tracking, automatic merge, or automatic dependency update is
allowed. Check upstream releases/advisories before every Bundle closure and
every delivery review. Replace the downstream component only after an upstream
release contains equivalent accepted fixes and passes full comparison and
qualification. If no acceptable upstream exists, remain development-only;
permanent maintenance or delivery requires a new owner decision.

## Mandatory pre-delivery gate

Stable gate `M8-023-PREDELIVERY-MLDSA-001` requires one frozen commit with:

- fresh upstream release/advisory/status review;
- complete current downstream-delta and necessity review;
- fresh full source, dependency, secret-lifetime, and maintenance review;
- all required Bundle 5-6 portable/platform evidence;
- documented upstream disposition, including `NOT CONTACTED` if unchanged;
- blind independent-model diversity review plus the normal adversarial lane;
- plain-language the project owner review and explicit delivery decision.

Nothing in this development checkpoint satisfies that gate.
