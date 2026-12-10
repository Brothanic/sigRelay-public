# DEVELOPMENT_ONLY_NOT_DELIVERABLE

This directory is a private, checked-in downstream copy of crates.io
`ml-dsa 0.1.1`. Package version `0.1.1-sigrelay.2` is the lifecycle-only
successor to accepted `.1`; every Rust source file is byte-identical to `.1`.
It exists only so sigRelay can develop and test the Bundle 5 provider seam
without weakening its security requirements.

Current downstream hardening state:

- the exact crates.io archive is retained and hash-pinned in `../evidence/`;
- both upstream license files are retained byte-for-byte;
- the exact two-commit patch from RustCrypto PR 1386 is applied;
- the package metadata uses version `0.1.1-sigrelay.2` and `publish = false`;
- sigRelay's reviewed source-level zeroization and fallible randomized-signing
  hardening is applied and recorded as an ordered downstream patch;
- a separately recorded lockfile transition binds version `0.1.1-sigrelay.2` and
  the required zeroize dependency edges for locked/offline library gates;
- immutable evidence does not hard-code a present-tense consumer claim;
- the verifier requires explicit `source-only` or `integrated-core` state and
  proves the selected state against the native manifest, lock, and metadata;
- `integrated-core` verification is capability for a later reviewed phase; it is not authorization to switch a consumer; and
- no upstream maintainer has been contacted by this work.

The source patch covers the identified Rust-owned key-derivation and
randomized-signing temporaries on normal return, rejection, ordinary error,
partial RNG failure, and unwind when the `zeroize` feature is active. That
feature directly enables `shake/zeroize`. Randomized signing uses a fallible
core and maps attempt exhaustion to opaque `signature::Error`.

The supported archive-complete validation surface is the library with
`alloc,rand_core,zeroize`: locked/offline check, 40+ focused/library tests, and
library clippy with warnings denied. The published crates.io archive excludes
the upstream Wycheproof/key-generation/signature-generation fixture files, so
full-package fixture tests are neither claimed nor fabricated here.

This is a source-level lifetime claim only. It does not prove erasure of
compiler-generated moves, registers, spill slots, allocator copies, abort
paths, crash dumps, swap, hibernation, or hardware remnants. It also does not
establish constant-time execution, independent audit, FIPS certification,
production suitability, natural exhaustion reachability, or delivery safety.

This component has no shipping, release, ordinary-runtime, or delivery
authority. Before anything containing it can be delivered, the complete source,
dependency graph, current upstream state, security delta, and maintenance plan
must be reviewed again under `M8-023-PREDELIVERY-MLDSA-001`, followed by a new
explicit owner decision.

The retained archive checksum authenticates only the pristine crates.io
archive. It does not authenticate this modified downstream source tree.
