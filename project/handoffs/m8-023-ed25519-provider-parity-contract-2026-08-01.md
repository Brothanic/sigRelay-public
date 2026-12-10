# M8-023 Ed25519 Provider-Parity Contract - 2026-08-01

## Decision

Three independent read-only reviews confirm the retained Rust/CIRCL
canonicality mismatch and select a two-step correction sequence. This document
authorizes only the first executable step, core-only Slice 19: one crate-private
strict Ed25519 primitive plus a shared Rust/CIRCL negative-parity oracle.

Slice 19 does not add public-material validation, ML-DSA, hybrid verification,
an authenticated wrapper, or any public provider surface. The complete strict
hybrid provider remains blocked until later separately reviewed slices add the
atomic 1,988-byte public-material boundary and the aggregate Ed25519-and-ML-DSA
verification boundary with one normalized outward authentication failure.

No new owner decision is required. Slice 19 enforces rejection semantics that
are already fixed by the accepted development profile and changes no positive
vector, canonical byte, TBS, registry assignment, or owner digest.

## Slice 19 private Rust boundary

Add one private module to the authoritative core. Nothing from this module is
re-exported from `lib.rs`.

```rust
pub(crate) struct StrictEd25519PublicKey {
    verifying_key: ed25519_dalek::VerifyingKey,
}

impl StrictEd25519PublicKey {
    pub(crate) fn parse(
        encoded: &[u8; 32],
    ) -> Result<Self, StrictEd25519Failure>;

    pub(crate) fn verify(
        &self,
        message: &[u8],
        signature: &[u8; 64],
    ) -> Result<(), StrictEd25519Failure>;
}
```

`StrictEd25519Failure` has one crate-private rejected state. Provider-specific
reasons may exist only as test metadata; they are not an API or an oracle.

`parse(A)` must:

1. clear the sign bit only for the little-endian `y` comparison and require
   `y < 2^255 - 19`;
2. call `ed25519_dalek::VerifyingKey::from_bytes` and reject decompression
   failure; and
3. reject `verifying_key.is_weak()`.

`verify(message, signature)` must:

1. apply the same canonical `y < 2^255 - 19` check to signature point `R`;
2. parse the exact 64-byte signature; and
3. call `verify_strict`, retaining its decompression, small-order `A`/`R`,
   canonical `S < L`, and signature-equation checks.

The shared oracle must separately exercise RFC 8032's forbidden sign-bit form
when `x = 0`; an ordinary `y < p` comparison alone does not express that case.
The implementation may rely on `from_bytes`/`verify_strict` to reject it, but
the case may not disappear from the parity corpus.

Do not add a public Ed25519 verifier, public component getter, component-wise
constructor, generic provider selector, or dormant hybrid API. Slice 19 is a
private dependency seam whose only executable consumers are its focused tests.

## Exact dependency boundary

Add only:

```toml
ed25519-dalek = { version = "=3.0.0", default-features = false, features = ["alloc", "fast", "zeroize"] }
```

Do not enable `legacy_compatibility`, `hazmat`, digest/context, serde, PKCS#8,
PEM, or RNG features. Do not add a direct `curve25519-dalek` dependency. Do not
add `ml-dsa` in Slice 19.

The core's direct `sha2 = "=0.10.9"` dependency remains byte-for-byte
unchanged. A transitive second SHA-2 version required by the exact dalek
closure may coexist; it must not replace or upgrade the authoritative SHA-384
dependency.

The landing must record every new locked package's exact version, features,
crate archive checksum, source identity, and license-file hashes. The provider
remains development-only and unaudited; this dependency closure is not a
production-readiness or assurance claim.

## One shared Rust/CIRCL oracle

Add one self-contained immutable JSON oracle below
`native/v2_dev_application_suite/conformance/ed25519_parity/`. Both the Rust
test and a new test-only Go comparator pinned to CIRCL `v1.6.1` must consume
the same file. Neither runner may read a qualification artifact path.

Both runners must reject duplicate, missing, reordered, or unknown case IDs;
assert the exact case count and oracle SHA-384; and compare the complete ordered
case set mechanically. Every negative has one parity outcome: `reject`.

The positive control copies the accepted v4 invitation-possession Ed25519
public key, exact 152-byte TBS, and exact 64-byte Ed25519 signature into this
runtime-local oracle. This is a self-contained conformance value, not a runtime
dependency on the retained qualification tree.

The required negative matrix is:

- all eight retained CIRCL small-order encodings independently substituted as
  public key `A` and signature point `R`;
- noncanonical `y = p`, `y = p + 1`, and `y = 2^255 - 1`, including both sign-
  bit forms, independently as `A` and `R`;
- at least one canonical `y` that cannot decompress, in both sign-bit forms,
  independently as `A` and `R`;
- `x = 0, y = 1` and `x = 0, y = -1` with forbidden sign bit `1`, independently
  as `A` and `R`;
- scalar controls `S = 0`, `S = L - 1`, `S = L`, `S = L + 1`,
  `S = 2^253 - 1`, and `S = 2^256 - 1`, where
  `L = 2^252 + 27742317777372353535851937790883648493`;
- canonical tampering of `A`, `R`, the message, and the remaining signature
  bytes; and
- a fixed valid positive control.

`S = 0` and `S = L - 1` prove that scalar-range acceptance does not bypass the
signature equation. `S >= L` must reject as noncanonical/out of range. Width
failures remain at later exact-array callers and are not invented inside this
private array API.

The Go comparator must reproduce the retained CIRCL ordering: canonical
Edwards encoding, the exact eight small-order encodings, and then
`ed25519.Verify`. It may report precise classifications only inside tests.

## Owned files

- this contract;
- `native/v2_dev_application_suite/Cargo.lock`;
- `native/v2_dev_application_suite/crates/core/Cargo.toml`;
- new `native/v2_dev_application_suite/crates/core/src/strict_ed25519.rs`;
- private module declaration only in
  `native/v2_dev_application_suite/crates/core/src/lib.rs`;
- the self-contained shared oracle under
  `native/v2_dev_application_suite/conformance/ed25519_parity/`;
- the focused Rust test consumer; and
- the test-only CIRCL `v1.6.1` Go module and provenance record under that same
  conformance directory.

No existing Slice 18 component API or qualification source/evidence file is
owned. No `leaf_codec.rs`, `hybrid_signature.rs`, error, FFI, wrapper, state,
loader, packaging, or ordinary/release file may change.

## Required gates

- Rust formatting, locked/offline check and test, warning-free Clippy, and
  locked/offline release build;
- the exact shared-oracle Rust/CIRCL result and ordered-case-set equality;
- `GOTOOLCHAIN=local`, `GOPROXY=off`, `GOSUMDB=off`, `go test -mod=readonly`,
  and `go vet -mod=readonly` for the test-only comparator;
- an exact Cargo feature census proving the forbidden dalek features absent;
- complete archive/source/checksum/license closure for every newly locked Rust
  and Go dependency;
- locked/offline Rust builds for macOS/arm64, Android/arm64, and Windows/x64
  target families before landing;
- unchanged direct SHA-384 pin, unchanged FFI source hash and export census,
  and no new ordinary/release symbol; and
- diff/reference checks proving all v4 artifacts, receipts, provenance,
  platform evidence, owner output, and historical source closure unchanged.

If the local host cannot honestly execute one target-family build, Slice 19
must remain blocked-on-validation until that exact gate is supplied; a host
build is not silently substituted.

## Later ordered slices

1. Slice 20: atomic crate-private validation of one exact 1,988-byte hybrid
   public-material value, adding the exact ML-DSA-65 dependency while preserving
   the nonclaim that total exact-width decode is mathematical key validation.
2. Slice 21: crate-private strict hybrid verification over one caller-selected
   atomic keyset, one caller-selected exact TBS, and one `HybridSignatureSet`;
   pure Ed25519 and empty-context pure ML-DSA-65 cover the identical bytes,
   require strict `AND`, and expose one aggregate authentication failure.
3. Only then may a separately reviewed authenticated wrapper/graph slice use
   the provider.

## Locks and owner boundary

Signing, private keys, RNG, HPKE, wrapper/graph authentication, state, ABI/FFI,
qualification mutation, receiver-readiness expansion, loaders, packaging, and
ordinary/release enablement remain locked.

The exact retained Rust and CIRCL provider versions and features, accepted
positive bytes, and development-only/ordinary-runtime `REJECT` disposition are
fixed. Any algorithm, version, feature, assurance, stable/ordinary disposition,
or release-enablement change requires a new collaborative security ReDev and
owner decision.
