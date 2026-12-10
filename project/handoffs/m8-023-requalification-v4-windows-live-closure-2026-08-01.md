# M8-023 requalification-v4 Windows/x64 live closure

The exact v4 package remains provisional and unaccepted at:

`f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`

Its ordinary-runtime status remains `REJECT`. This Windows lane does not
accept the package, enable a runtime or transport path, prove the complete
protocol state machine, or replace the six-root and owner-acceptance gates.

## Harness repair and live qualification

The first fast run failed closed before application build because the Windows
loader retained a stale semantic-mismatch literal of 20 while the authoritative
v4 manifest records 64. Independent review classified this as a harness-only
defect. Source commit
`51e9c7218fb94eb503d72b718c046962b55f086d` centralizes the exact
346/64/112/18/6 boundary, asserts total 546, and rejects same-total category
redistribution. Final re-review returned `SHIP`; the prior MEDIUM finding is
handled, with nothing pending or rejected.

On that exact repaired source, Windows/x64 passed:

- the bounded writer-race premise;
- two consecutive fast runs covering one real build, visible positive
  qualification, and the exact ordered 12-case runtime-negative matrix;
- one full acceptance self-test covering checkpoint, seal, semantic, and
  path-policy rejection cases; and
- independent pre-record review with final `SHIP`.

## Retained evidence

The one authorized record published exactly six canonical evidence files. The
evidence-only commit is:

`83e99313ce013970f2e10d8e4e7ec3b4a5d49239`

Fresh Windows/x64 root:

`9b95ec6101a930193a9b9dd36f9b34c155bc1a729d6506d70b5d32176a7594af3123e5eeff4566915d22cdff54746098  V4_LIVE_WINDOWS`

Postcommit read-only verification passed from the clean synchronized evidence
commit.

## Independent retained review

Final read-only review independently reconstructed:

- the exact six-file evidence-only successor and canonical receipt chain;
- the retained executable digest and x64 PE32+ GUI identity;
- the two-build, Rust archive, static linkage, and Cargo-lock bindings;
- the exact 30-file source and 904-file package closures;
- the deterministic result, exact 12-case negative matrix, and 36-row live
  module set; and
- the external Windows evidence seal.

Verdict is final `SHIP`. No finding is pending, rejected, or handled in this
retained review. Preserve this root and evidence commit unchanged for the
six-root combiner.

## Still locked

- the complete six-root canonical combination and independent full-successor
  review;
- The project owner's separate acceptance of the eventual exact combined digest; and
- Crypto Wave 2 runtime slice 16.
