# M8-023 ML-DSA downstream maintenance

## Status

`DEVELOPMENT_ONLY_NOT_DELIVERABLE`

Nothing containing this downstream component has shipped or been delivered to
users. This component exists only to let Bundle 5 development and qualification
continue without weakening sigRelay's security requirements. Its presence in a
development branch is not permission to enable ordinary runtime paths, stage a
release artifact, or make a delivery decision.

Before any delivery containing this component, stable gate
`M8-023-PREDELIVERY-MLDSA-001` requires a fresh review of the complete current
source, dependency graph, upstream status, qualification evidence, and ongoing
maintenance burden, followed by the project owner's explicit delivery decision.

The historical source-hardening checkpoint is `0.1.1-sigrelay.1`; the
integration-lifecycle successor and current core dependency is
`0.1.1-sigrelay.2`. All 15 Rust source files were byte-identical between them.
The `.2` package stays unchanged in C02. Its archived reconstruction verifier
and evidence remain historical, while the external integrated-consumer and
provenance checkers are retired by process r4 §10 and cleanup owner decision 2.
Do not run the frozen base verifier as a substitute current integration gate:
its feature-forwarding premises needed the now-retired in-memory correction.
The [invariant map](c02-invariant-mapping.md) records retained Rust, parity/Go,
secret-state and FFI coverage and identifies retired exact-source checks.
The [tag index](frozen-references.md) and
[regression catalogue](regression-catalogue.json) preserve the historical tools,
source-pin dispositions and defect cases. No retired check is reported passing.
Cleanup C05 removed the `.1` source tree, so the `.2` evidence verifier
(`evidence/verify.py`, also used by `evidence/record.py`) now stops at its predecessor
check: that check is retired, not passing. The verifier reproduces only at `b5da7d8` or
earlier, or at `ref/m8-023-step3-frozen`; the `.2` README command is historical. The
immutable `.2` files stay unchanged.
Present-tense workflow statements inside the `.2` package (such as "the currently authorized
source-only gate") are historical; the core consumes `.2` under process r4.
Verification is not transition, runtime, release or delivery authority.

## Why this component exists

Bundle 5 needs randomized ML-DSA-65 signing with contained entropy/provider
failure and deliberate cleanup of Rust-owned secret buffers. The latest
published `ml-dsa` crate, version `0.1.1`, does not meet the complete local
contract:

- identified randomized-signing and key-derivation temporaries are not all
  zeroized across success, rejection, error, and unwind paths;
- rejection exhaustion reaches an `unreachable!` panic rather than an opaque
  fallible result; and
- the release predates RustCrypto PR 1386, which fixes two secret-derived
  constant-time defects.

The development response is a small, immutable, checked-in local source
package. It is not a maintained branch, a moving Git dependency, or a general
fork of the upstream project. Builds consume the exact reviewed local tree and
perform no source download, extraction, patch application, or network access.

## Exact upstream baseline

- Package: `ml-dsa 0.1.1`
- Archive:
  `https://static.crates.io/crates/ml-dsa/ml-dsa-0.1.1.crate`
- Archive SHA-256:
  `add6b9d92e496f16f4526d68ff29da1483aba4b119baeab8bed3b9e3544a6f3d`
- Archive SHA-384:
  `eb5b9e93e108ba174846fcd9f4686444ed94406ba05648dee3f0314739c523ef57d7dddd1003eccaad70c3e07dbe0e21`
- Embedded VCS commit:
  `f75d5b829948988f18d9463f286805fb9410bcdd`
- Verified upstream commit root tree:
  `258e9eb981636596a4d951045e0c4c55f93e4873`
- Verified upstream `ml-dsa` subtree:
  `c00dfe409c49416c1c7859a1175a27fc27afbe73`
- License: `Apache-2.0 OR MIT`; both upstream license texts are retained.

The crates.io digest authenticates the normalized archive. The embedded VCS
record and separately verified Git trees bind the claimed upstream source
history without claiming that the normalized archive and Git checkout are
byte-identical.

## Exact upstream backport

The downstream package includes only the ML-DSA portions of RustCrypto PR 1386
as a separately retained, byte-pinned backport:

- Merge commit: `31b75402e44bbd3b52745667c4aefc2f6fc7f081`
- Patch SHA-256:
  `6fb0a69187b1e1a1d2dfb23a06471906f56f8ad01f84810e78f69ea46d6201a5`
- Patch SHA-384:
  `6eafe16775b0a3ff242cd8ab409609ab0de9f81f1a186a9e36b77adf67c92cab530ad7c3dd93c581d06547855e72364f`
- Expected merged `src/algebra.rs` Git blob:
  `e9c918ddd6b7f68bd73a9fe50f0471ab9fa45d94`
- Expected merged `src/sampling.rs` Git blob:
  `8983eb8870bb2a18c0b53b4a0a146ef0a0a6a732`

The merge commit itself is not used as a dependency because it also contains
unrelated post-release changes. PR 1419, the upstream `master` branch, and
other post-`0.1.1` deltas are outside this component.

## Downstream delta

The package name remains `ml-dsa`. Source-hardening version
`0.1.1-sigrelay.1` and integration-lifecycle successor
`0.1.1-sigrelay.2` both use `publish = false`. Every changed byte must be
explained by the ordered evidence patch series. The permitted algorithm/source
delta is limited to:

1. exact package metadata identifying the non-publishable downstream build;
2. the exact PR 1386 ML-DSA backport;
3. a direct `ml-dsa/zeroize -> shake/zeroize` feature edge;
4. RAII cleanup for the audited Rust-owned key-derivation and randomized-signing
   secret buffers;
5. a crate-private fallible randomized-signing core that returns opaque
   `signature::Error` on exhaustion instead of panicking; and
6. the minimum downstream documentation and tests needed to prove those facts.

The additional `.2` delta is lifecycle-only: exact package/lock identity,
truthful consumer-state notices, consumer-aware verification, and directly
required reconstruction evidence. It changes no Rust source byte.

Changes to parameters, encodings, verification semantics, public wire bytes,
algorithm selection, or unrelated production files require a new design
review and downstream version suffix.

## Threat model and security objective

The patch reduces two local implementation risks:

- avoid leaving identified Rust-owned copies of secret-derived signing and
  key-derivation material live after their logical lifetime; and
- contain an internal entropy/provider or rejection-exhaustion failure as an
  ordinary opaque error, without panic or partial hybrid-signature publication.

The review follows every identified owned buffer through normal return,
rejection `continue`, ordinary error, partial RNG fill, and unwind. Secret
wrappers must not implement `Clone`, `Copy`, or `Debug`. Deterministic entropy
injection remains test-only. The production call graph may use only the
reviewed fallible randomized path.

Allowed claim:

> Every identified Rust-owned secret buffer in the audited key-derivation and
> randomized-signing paths is explicitly or RAII-zeroized on normal return,
> rejection, error, and unwind.

This is deliberately narrower than “all secrets are erased.” Rust and
zeroization cannot prove removal of compiler-generated moves, registers, spill
slots, allocator copies, abort paths, crash dumps, swap, hibernation, or
hardware remnants. The work also does not establish constant-time execution,
independent audit, FIPS-module certification, production suitability, natural
exhaustion reachability, or delivery safety.

## Reproducibility and dependency-confusion controls

The authoritative component lives under:

`core/third_party/ml-dsa-0.1.1-sigrelay.2/`

The live `.gitattributes` rules follow this path; historical revisions retain their
old rules, so no old-path rules are needed in the current tree. The immutable
`verify.py` and `record.py` retain their historical `NATIVE` layout and are unchanged.

The retained archive, upstream patch, ordered downstream patches, source
inventory, file modes and tree digests document the historical reconstruction.
The frozen verifier's exact-file/mode/hash/license/patch-order checks are
historical custody evidence, not a current C02 pass. Future changes require
review of the current source and dependency graph through the adopted gates.

`core/crypto/Cargo.toml` retains the reviewed local `.2` path, exact version and
`alloc,rand_core,zeroize` direct feature set. Registry/Git substitution,
duplicate consumers and feature changes require dependency/security review;
the normal locked-resolution/advisory gates continue. C02 retires the exact
singleton/consumer/forwarding census and its source/configuration defenses;
normal gates are not an equivalent proof of every historical metadata pin.
The original crates.io checksum authenticates only the pristine archive, never
the modified downstream tree. Relocated PROVENANCE and integrated-consumer
evidence retain stale source-time digests without regeneration or current-pass
credit. A subsequent Go comparator update changes only its mod/sum and records
`go test -mod=readonly ./...` directly; no generic Go test-tier kind exists.

## Qualification requirements

The original development checkpoint required the evidence below. Its source
censuses and fixed-hash recipes are now historical, superseded procedurally by
process r4 and the invariant map; they are not commands to resurrect. Retained
behavioral tests and all applicable current Fast/Full/Long, independent review
and pre-delivery obligations still apply. Historical requirements included:

- deterministic reconstruction of the exact tree from the retained archive
  and ordered patches;
- unchanged upstream and retained known-answer vectors;
- exact fixed-input comparison against the pristine implementation;
- randomized empty-context sign/verify and CIRCL acceptance/rejection parity;
- exact 32-byte entropy consumption, partial-fill failure, forced exhaustion,
  both rejection branches, and success-path cleanup coverage;
- hybrid output atomicity on signing failure;
- resolved proof of `shake/zeroize`, `module-lattice/zeroize`, and
  `hybrid-array/zeroize`;
- source/call-graph gates excluding infallible runtime signing;
- complete locked/offline portable workspace gates, unchanged FFI source hash,
  empty export census, and prohibited release-path checks; and
- fresh independent source, supply-chain, and adversarial review.

Representative optimized-code inspection is supporting evidence only; it is
not a proof of all machine-level erasure. macOS, Android, and Windows provider
promotion remains at the already approved joint Bundle 5-6 gate.

## Ownership and change process

The sigRelay owner/redevelopment process owns this temporary component. There
is no automated rebase, branch tracking, merge bot, or unattended dependency
update. A downstream change requires:

1. a frozen repository checkpoint;
2. an exact baseline and ordered patch delta;
3. a new downstream version suffix and provenance root (historical: the provenance-root tool
   was retired in cleanup C02; a new version first needs a reviewed replacement for this step);
4. source, supply-chain, qualification, and adversarial review; and
5. all affected locked/offline and interoperability gates.

No upstream issue, pull request, advisory, email, or other contact has been
made or authorized. If disclosure is separately approved, it must follow the
upstream project's private security policy; no unsent advisory draft belongs
in Git or a shared/synced project path.

## Update triggers, rollback, and sunset

Recheck upstream releases, advisories, and relevant merged changes before each
Bundle closure and every delivery review. Re-evaluate immediately if:

- upstream publishes a release containing equivalent accepted fixes;
- an upstream advisory changes the risk analysis;
- a transitive dependency or feature graph changes;
- qualification exposes wire, vector, parity, timing, cleanup, or failure
  behavior drift; or
- another identified secret lifetime falls outside the documented claim.

Because nothing using this component has shipped, current rollback is simple:
stop development integration and return to the last accepted checkpoint. Do
not silently fall back to the unhardened registry crate or weaken the security
contract to keep Bundle 5 moving.

The preferred sunset is replacement with a reviewed upstream release that
contains equivalent fixes and passes full delta comparison and qualification.
If no acceptable upstream release exists, the component remains
development-only. Long-term maintenance or delivery with the downstream source
is a separate owner decision, not an automatic consequence of this patch.

## Mandatory pre-delivery review

`M8-023-PREDELIVERY-MLDSA-001` is satisfied only at one frozen commit with:

- a fresh upstream release/advisory/status check;
- a complete necessity and downstream-delta review;
- a fresh full source, dependency, secret-lifetime, and maintenance audit;
- all required Bundle 5-6 portable and platform evidence;
- documented upstream disposition, including `NOT CONTACTED` if unchanged;
- blind independent-model diversity review plus the normal adversarial lane;
  and
- a plain-language review with the owner and an explicit delivery decision.

The development patch, its tests, and this document do not satisfy or waive
that gate.
