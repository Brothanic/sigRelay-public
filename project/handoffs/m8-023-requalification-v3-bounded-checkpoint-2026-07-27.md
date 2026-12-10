# M8-023 requalification-v3 bounded implementation checkpoint

Date: 2026-07-27

Status: `SHIP_AS_INCOMPLETE_CHECKPOINT`

## Boundary

The checkpoint exists only under
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/**`.

It is not complete v3 successor evidence, does not enable any ordinary runtime,
does not alter either historical qualification tree, and does not authorize
Crypto Wave 2.

The package contains the exact historical 179 assignment rows in their original
order followed only by:

1. `request_protocol_family / M8_022_REQUEST_INBOX_HPKE / 0x8000`;
2. `request_envelope_version / M8_022_REQUEST_ENVELOPE_V1 / 0x8000`.

Both appended rows preserve the historical decision-artifact shape with
`current_state = PENDING_OWNER`, proposed immutable development assignment, and
ordinary-runtime `REJECT`. The separate approved owner-decision handoff is
bound as authority.

## Implemented checkpoint

- fourteen authenticated families, twenty-nine positive instances, and
  thirty-seven proof slots;
- twenty-eight HPKE instances spanning all five purpose families and both
  orientations of all eleven bootstrap-control content mappings;
- explicit canonical HPKE envelopes, typed `CiphertextDigestCore` values,
  terminal envelope digests, and exact child bindings;
- corrected producer/direction mapping for receiver-produced control objects;
- exact `BootstrapTranscriptCore` field order with both direction contexts
  preceding the four ordered relationship-control commitments;
- typed X-Wing and hybrid-signing public-material commitments;
- complete 29/37/28 graph execution under both phase-to-transcript role maps;
- parsed-value semantic/re-encode gates for authenticated wrappers, TBS, HPKE
  info/AAD, and purpose-specific envelopes;
- deterministic artifact regeneration, independent CIRCL crypto comparison,
  provenance tooling, and historical-tree immutability checks.

The exact twenty-two bootstrap-control carrier census uses the carrier sender's
outgoing-direction sender-readiness object for the two `READINESS` rows. All
four readiness authenticated positives exist, but the two receiver-readiness
objects are not separately transport-qualified. No unassigned aggregate or
silent census expansion was invented.

## Validation

The implementation worker and focused independent reviewer confirmed:

- `cargo fmt --all -- --check`;
- `cargo test --locked` — 12 tests pass;
- `cargo clippy --locked --all-targets -- -D warnings`;
- release self-test, deterministic generation, and package verification;
- Go CIRCL test/vet and comparison of 28 HPKE instances and 37 proof slots;
- provenance record/verify and all nine official-source hash checks;
- historical tree OIDs and byte-diff gates;
- no tracked or out-of-scope changes.

The first independent review returned `REVISE` with seven findings. Repairs
handled the two critical envelope/producer defects, the transcript/material
graph, both role maps, and all overstated claims. Focused re-review found one
remaining transcript-field ordering defect; that was repaired with an exact
offset regression. Final focused re-review returned `SHIP` for preserving this
explicitly incomplete checkpoint. No finding from those review rounds remains
pending or rejected within the bounded checkpoint claim.

Current package SHA-384:

`1ae6901111e9c3775350f916af459c9b6670d6e0e0203005cfc134cec5685e04c32b6d8636db4af707570d0a0a170706`

This digest is a local checkpoint identifier only. It is not complete successor
evidence and has not been presented for or granted owner acceptance.

## Remaining gates

- independent per-field parsers and semantic validators for every canonical
  core/header and authenticated family;
- real malformed-object mutation negatives through those parsers, replacing
  the remaining structural predicate checks;
- an explicit contract decision before adding separate receiver-readiness
  transport carriers, if complete transport qualification requires them;
- retained CIRCL and Rust provenance roots;
- fresh macOS, Android, and Windows evidence;
- the six-root canonical owner-evidence combiner with canonical/path/symlink/
  tamper/replacement-ref tests;
- independent full-successor review;
- separate owner acceptance of the eventual exact canonical evidence digest.

Crypto Wave 2 remains stopped until every successor gate above closes.
