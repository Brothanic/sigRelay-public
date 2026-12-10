# M8-023 Contribution-Proof Bundle Verification Contract - 2026-08-02

## Status

`ACCEPTED` — the project owner explicitly accepted this exact Slice 23 boundary and
authorized its required independent adversarial review on 2026-08-02.

The decision follows three independent read-only lanes at clean synchronized
Slice 22 commit `699e9e6`. Protocol/dependency and adversarial-security lanes
recommended the atomic wrapper; the smaller ordered-TBS-pair-only alternative
was reviewed and parked because it makes no authentication claim and produces
no useful aggregate result.

## Accepted Slice 23 boundary

Add one crate-private, family-specific verifier for the exact 11,208-byte
`ContributionProofBundle`. The caller supplies one independently preselected
exact `ContributionCore`; wrapper bytes must never select authority or expected
context.

The verifier must:

- require the exact SRBE-1 prefix, frame/object `0x8019`, schema `0x8000`, and
  body length `11,192`;
- parse the exact 4,390-byte signed core at `16..4406` and require equality to
  the caller-selected `ContributionCore`;
- recompute the typed `ContributionCore` digest internally;
- derive both exact ordered 152-byte TBS frames exclusively from the expected
  core's bootstrap-instance scope, participant role, outgoing/incoming
  directions, sender-control/receive-control keysets, fixed generation `1`,
  and recomputed content digest;
- verify strict Ed25519 **and** pure empty-context ML-DSA-65 atomically for the
  outgoing sender-control signature set at `4406..7783` and the incoming
  receive-control signature set at `7783..11160`;
- recompute and require the terminal SHA-384 over bytes `0..11160` at
  `11160..11208`; and
- require byte-for-byte canonical reconstruction of the entire wrapper.

Success returns only `Digest<ContributionProofBundleTerminalDigest>`. Every
length, prefix, registry, core, context, key, signature, ordering, terminal-
digest, or canonicality failure returns the same crate-private aggregate
`Rejected` result. No per-slot result, TBS/key/signature getter, or partial
verification oracle may be exposed.

The exact role topology is wildcard-free:

- P0: P0-to-P1 sender-control first, P1-to-P0 receive-control second;
- P1: P1-to-P0 sender-control first, P0-to-P1 receive-control second.

## Accepted positive controls

- P0 wrapper: length `11,208`, SHA-384
  `8d3f5ed730fc45804ad5dd6d84177ab3ce36a3ff3c3fda109ec6178374014985df5c012e33b77bbb2bac2815cc6f62b0`,
  terminal digest
  `9fd4314d7a08a78b76a7bde7b7d4796351ccedcee275c934e2188f4f6c75ca51d5d7f431c1135101cb878fa4661f9f16`;
- P1 wrapper: length `11,208`, SHA-384
  `c15802e78fe3696356a8b50f0808e32400151d95d8d5ef2283018c5b60fb7a735728fdefcd9f5423ed004ba972af6341`,
  terminal digest
  `ee6a1b6a646809b262cf77e3694a3b7d26b35c64f54bd876d4741a31268798c8d6eec4e5cfb20f919ce54978a80e1971`;
- P0 TBS slots SHA-384
  `64d799e0bfa3b88ae910ba52accb5078201384e9d61a0e2534e38321864b74a291bee3097f7901b2769f5290886fb6b8`
  and
  `c80f42bd726b04735492c79978162b59c7e43fa35be26758bebd07987d9f23ab17b35f89f8c62358a3bb95d731e8b168`;
- P1 TBS slots SHA-384
  `2133e207027000764edfc40e8644b2fc818f3bb6f52c41c3858864e3e7990ee08dbd971fd314cf3fa945e0b724e00f46`
  and
  `bada6430d1ca9deb1521b178e1502a306cf1de409ec9bb8f43545d5a993531818b159c083594f2bceda82ee132c1333a`.

These values anchor accepted controls only. Runtime source and Cargo metadata
must not read, include, or depend on the qualification tree.

## Required tests and landing gates

- Both accepted P0/P1 wrappers verify, re-encode byte-identically, and return
  their recomputed typed terminal digests.
- Every truncation `0..11207`, extension, trailing byte, prefix/registry/schema/
  body-length mutation, and wrong expected core rejects.
- Slot swap, duplication, omission, cross-role/cross-proof substitution, and
  P0/P1 substitution reject.
- Either Ed25519 or ML-DSA-65 component mutation in either slot rejects with the
  same aggregate result; no slot-specific outcome escapes.
- Scope, participant role, direction, signer role, keyset ID/generation/public
  key, and content-digest substitutions reject even when terminal framing is
  repaired.
- Terminal-digest mutation and repaired terminal digest over invalid
  authentication both reject; malformed input never panics.
- Formatting, locked/offline check and tests, warnings-denied Clippy,
  locked/offline release build, exact retained-vector/provenance replay,
  unchanged FFI hash/export census, macOS/arm64, Android/arm64, and Windows/x64
  release builds pass before landing.
- Independent adversarial review has no pending or rejected finding.

## Explicit locks and nonclaims

Success proves only canonical equality to the independently selected expected
core, both exact strict-hybrid possession checks, and the terminal wrapper
digest. It does not establish authority, issuance/currentness, wall-clock
validity, replay status, seed-to-contribution projection, parent/bootstrap
graph validity, transcript coupling, or state-transition eligibility.

Authority lookup/selection, currentness, clock, replay, graph/state, signing,
private keys, RNG, HPKE, public Rust API, ABI/FFI, Dart/application/package
integration, qualification mutation/record/verify, ordinary/release enablement,
and receiver-readiness expansion remain locked.
