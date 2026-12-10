# M8-023 requalification-v3 parser and scaffold checkpoint

Date: 2026-07-27

Status: `SHIP_AS_INCOMPLETE_CHECKPOINT`

## Boundary

This checkpoint remains confined to
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v3/**`. It does not enable an
ordinary runtime, alter either historical qualification tree, authorize Crypto
Wave 2, record platform evidence, or constitute owner acceptance.

## Independently reviewed implementation

- Independent typed parsing and canonical re-encoding cover every emitted
  core, header, authenticated family, TBS, HPKE info/AAD, and envelope.
- Fixed-contract graph validation covers fourteen authenticated families,
  twenty-nine instances, thirty-seven proof slots, twenty-eight HPKE instances,
  and both phase-role maps.
- Authenticated validation reconstructs TBS values and verifies Ed25519 plus
  ML-DSA-65 components, including the nested invitation proof.
- HPKE validation independently closes header/info/AAD/key/binding tuples and
  receiver-opens every positive instance.
- The exact 80-byte `role_nonce || prelude_digest` ordering drives both role
  maps.
- Executable rejection evidence is categorized honestly:
  - 346 parser-malformed rejections;
  - 20 semantic-mismatch rejections;
  - 112 authentication/crypto rejections;
  - 18 executable limit checks;
  - 6 helper fail-closed checks.
- The exact 181-row append-only assignment package, 22-carrier transport
  limitation, historical-tree immutability, and ordinary-runtime `REJECT`
  remain unchanged.

Both the protocol and negative-corpus reviewers returned final `SHIP`. All
earlier equality-oracle, field-coverage, graph-coupling, role-map, hybrid
material, wrong-recipient, and nested-proof findings are handled. None remains
pending or rejected within this bounded claim.

## Fail-closed evidence scaffolding

- Release-excluded macOS, Android, and Windows harness sources exist, but all
  three reject while their final constants are unset.
- CIRCL receipt verification rejects noncanonical receipts, extra files,
  tampering, and receipt/evidence symlinks.
- The owner-evidence combiner exposes only read-only `preflight` and
  fixture-only `self-test`; it cannot record or emit a digest.
- The combiner fixes the ordered roots
  `rust_package`, `circl_checked_subset`, `rust_provenance`, `macos_live`,
  `android_live`, and `windows_live`, and fails closed while any root is
  absent.
- Its 21 self-tests cover exact contract/matrix values, canonical/path/symlink/
  tamper checks, dirty and untracked authoritative inputs, baseline-byte
  mismatch, and replacement refs.

Independent scaffold review returned final `SHIP`; no scaffold finding remains
pending or rejected.

## Validation

- Rust format, 12 tests, and Clippy with warnings denied;
- release self-test, artifact verification, and byte-identical deterministic
  regeneration;
- Go CIRCL tests/vet and 28-HPKE/37-proof bidirectional comparison;
- official-source hashes and Rust provenance record/verify;
- historical tree OID and unchanged-byte gates;
- combiner self-test (21 cases);
- Python/Swift syntax and macOS/Android/Windows host-build scaffold checks;
- diff hygiene and v3-only scope checks.

The active Android toolchain lacks the `aarch64-linux-android` Rust standard
library, so target-specific Android compilation remains a later real-device/
toolchain gate. No toolchain was installed or changed.

Current package SHA-384:

`2074dc42da357c498993618cf01af509355ae190831820af89f04d95e8ddf43aaea338a011add902f6550c177529405e`

This is an unaccepted checkpoint identifier, not complete successor evidence.

## Remaining gates

- commit the stable package and fail-closed harness/combiner sources;
- record and independently verify fresh retained CIRCL and Rust provenance
  roots against that clean checkpoint;
- record and independently verify fresh macOS live evidence;
- later record Android and Windows live evidence on their actual devices;
- pin the Windows-evidence commit, run the complete six-root combiner and full
  successor review;
- obtain the project owner's separate acceptance of the eventual exact canonical
  evidence digest.

Adding separate receiver-readiness transport carriers still requires an
explicit contract decision. Crypto Wave 2 remains stopped.
