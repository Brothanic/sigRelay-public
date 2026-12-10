# M8-023 Wave 1 Closure and TBS Erratum Decision - 2026-07-26

## Canonical State

Wave 1 is `SHIP`. The isolated native workspace exists at
`native/v2_dev_application_suite/` with:

- a safe authoritative core;
- a separate internal FFI crate;
- the exact approved construction tuple and 179 typed registry assignments;
- reusable typed canonical values and structural SRBE parsing;
- reviewed caller-owned byte-buffer ABI machinery with no public placeholder
  export;
- 26 passing tests plus locked check/build, formatting, Clippy, diff, and symbol
  gates.

No ordinary loader, release path, Flutter/Dart code, backend, persistence,
`jniLibs`, Windows `third_party`, or `native/libsignal_bridge` path references
the workspace.

The initial parser review finding is handled. `SignatureTbsFrame` now accepts
already-assigned object IDs structurally and defers complete
purpose/scope/direction/role legality to future typed codecs.

## Qualification Conflict

The normative contract states that `ObjectDigestFrame.object_type` and
`SignatureTbsFrame.object_type` identify `SignedCoreBytes`, not the later
authenticated wrapper.

Exact mapping:

- `InvitationPossessionProof` -> `InvitationPossessionProofInputCore`
  `0x800A`;
- `ContributionProofBundle` -> `ContributionCore` `0x800D`;
- `BootstrapTranscriptConfirmation` through `EstablishedEpochEnvelope` use
  their inline signed-core/wrapper IDs `0x801A` through `0x8025`.

The generic standalone qualification positives incorrectly use wrapper
`0x8018` for invitation proof and wrapper `0x8019` for contribution proof.
The embedded invitation proof already uses `0x800A` correctly. The other
twelve standalone families are correct.

Accepting both identifiers in typed verification would break canonicality and
create type confusion. Crypto Wave 2 must not silently choose or support both.

## Assignment and Approval Integrity

The 179 assignments remain valid:

- every affected identifier is already assigned to the correct distinct
  object;
- no reallocation or additional registry row is required;
- `ref/m8-023-step3-frozen:tools/m8_022_application_suite_qualification/allocation_input/OWNER_ALLOCATION_INPUT.json`
  must remain byte-for-byte historical `PENDING_OWNER`;
- the approved allocation-bundle SHA-384 remains
  `a8dfb8e8fdc0c6d57c931bb86b9b710bb0b40079a2ab5e318b315a5e01b8fed05d4033f33ce8943e8967ebacc2c22da8`.

The assignment survives. The claim that the exact package is fully qualified
requires an append-only erratum.

## Recommended Decision

Approve a versioned, append-only M8-022 erratum/requalification package:

1. preserve the current manifest, package seal, owner input, and six evidence
   roots as historical evidence;
2. add explicit `signed_core_object`/`signed_core_object_type` mapping for all
   fourteen authenticated rows;
3. supersede the two incorrect standalone positive-vector families;
4. correct the related negative proof smoke so it does not preserve wrapper
   `0x8018` confusion;
5. regenerate and independently verify Rust and CIRCL vectors/provenance;
6. rerun macOS, Android, and Windows evidence lanes;
7. produce a new versioned corrected evidence digest for separate owner
   acceptance before Crypto Wave 2 resumes.

Do not overwrite `artifacts/MANIFEST.json` or `PACKAGE.sha384` in place.

## Parked Alternative

A narrow signed erratum could replace only the three affected proof slots and
rerun Rust/CIRCL while leaving platform seals tied to the superseded package.
This is faster but weaker, complicates M8-023's positive-vector completion
criterion, and is not recommended.

## Owner Decision

The project owner explicitly approved the full append-only M8-022 requalification on
2026-07-26. This closes the complete decision gate above as one indivisible
choice:

- the exact fourteen-row signed-core/TBS mapping is authoritative;
- the historical standalone `InvitationPossessionProof` and
  `ContributionProofBundle` positive families are superseded, not accepted as
  alternate canonical encodings;
- the original 179 assignments, owner-allocation input, manifests, package
  seals, and evidence roots remain byte-for-byte historical artifacts;
- a versioned successor package must rerun Rust, CIRCL, provenance, macOS,
  Android, and Windows evidence;
- Crypto Wave 2 remains stopped until the successor package is independently
  reviewed and the project owner separately accepts its corrected evidence digest.

The narrower Rust/CIRCL-only erratum remains parked and is not authorized.

## Affected Historical Leaf Families

- `InvitationPossessionProof/digest_frame.bin`
- `InvitationPossessionProof/slot-0/tbs.bin`
- `InvitationPossessionProof/slot-0/signature_components.bin`
- `InvitationPossessionProof/authenticated_object.bin`
- `ContributionProofBundle/digest_frame.bin`
- `ContributionProofBundle/slot-0/tbs.bin`
- `ContributionProofBundle/slot-0/signature_components.bin`
- `ContributionProofBundle/slot-1/tbs.bin`
- `ContributionProofBundle/slot-1/signature_components.bin`
- `ContributionProofBundle/authenticated_object.bin`

Historical sealed roots that require a versioned successor include the vector
package, manifest, CIRCL receipt, Rust provenance receipt, and macOS/Android/
Windows seal files.

## Safe Stop

Do not implement or land authenticated-object hashing, TBS generation,
signing, verification, or vector-conformance code until the project owner approves:

- the exact fourteen-row mapping;
- classification of the two old standalone families as superseded positives;
- full append-only requalification or the weaker narrow erratum;
- preservation of the 179 assignments and original owner input.

## Reviewed Successor Checkpoint

The approved append-only successor now exists under
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v2/`. The Mac-side closure is
independently `SHIP` after two review/fix cycles:

- exact package SHA-384:
  `f180398ddfd47c00e54769f85599900758f5f4691398a57bbcdc097cf119942eaba093c1fa1056668d83809a3ccff741`;
- CIRCL checked-subset SHA-384:
  `745087a84fdf251819da57044bdd973234ef797a85306e56d57bbf28424a8c39a7578855061e5b896985c1df71e052b5`;
- Rust provenance seal:
  `2000924a18633763670204d4303af944c23835814916bd47ad41e5120dc1392c60199d64ebf811328d1366bf14296832`;
- macOS live root:
  `df6be494a061eee7b640bbd995975a254eb4fab59dd3263f0d9ee0ddb5634c6cb210c05540b7713dbbd5575041be7524`.

The successor contains executable Rust and independent CIRCL rejection of the
historical wrapper-typed `0x8018` invitation proof and both `0x8019`
contribution-proof slots. The manifest and platform source contracts bind 33
negative outcomes. Android and Windows app-side constants bind the successor
package digest.

The fresh Android/arm64 lane is independently `SHIP`:

- self-test passed the live checkpoint, 10 seal/tamper cases, 13 resealed
  semantic cases, and 12 live/race cases;
- the append-only record pass and immediate read-only verifier both passed on
  the bound Galaxy S23 Ultra;
- the retained six-file evidence root is
  `117d317e0c0a53addc4fe3c97b43ab6ca49ed5d044bfcc7d2700d5d19a5e63c1fc513fcc75354d4bfc918dab862df2f6`;
- the pre-record gate and retained-evidence closure reviews both returned
  `SHIP` with no findings pending or rejected; and
- post-run cleanup removed the qualification package, process, and scratch
  while restoring the device stay-awake setting.

All four review findings are handled; none remain pending or rejected. All 356
historical qualification files remain byte-for-byte unchanged, including the
owner allocation input and original seals.

The separate fixed Windows inspector target is reviewed and committed in
`mcp-app-inspector` as `5a760bb`; it adds only successor-specific
self-test/record/verify targets and six artifacts, with no app-launch or generic
execution surface.

The fresh Windows/x64 lane is independently `SHIP` at root
`e5eb1b91d407122cf21f2b74d446d4120d8f309b882fa32a1bb8b7459515a05118276062d07861a9aef6b44f7637be07`.
Fixed-target self-test, append-only record, immediate read-only verification,
Syncthing closure comparison, and independent PE/static-link/receipt review all
passed with no Windows findings.

Combined review verified all six roots, the corrected fourteen-row mapping,
legacy-wrapper rejection, 179 unchanged assignments, ordinary-runtime
rejection, historical immutability, and all nonclaims. It found one missing
owner-evidence combiner and then one Git replacement-ref fail-closed defect in
the first implementation. Both findings are handled. The repaired combiner has
20 passing self-test cases and independently reproduces exact digest
`5b7fb340960f42a01f4fce77b5e4f5f55ba809901978e0eeb26066370523e39714a31f1404224818cdb73c41e220bdfb`.
No combined-review finding remains pending or rejected.

The project owner separately accepted that exact corrected evidence digest on
2026-07-26. The immutable digest input retains its internal
`PENDING_OWNER_ACCEPTANCE` status so the accepted bytes do not change. The
separate decision closes the gate; Crypto Wave 2 may proceed against only the
corrected positive-vector set.
