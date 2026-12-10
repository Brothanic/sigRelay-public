# Frozen references

This index describes historical artifacts in private development history.
`ref/m8-023-step3-frozen` is the annotated reference for commit
`cdde9ff249035de3daed8828b553f604f548b6c3`. The retained artifacts describe
past qualification work. Current gates are documented in [the gate guide](gates.md).

## Qualification roots

The nine roots below are tag paths, not live harnesses. C04 removed their copies; C07 removed the last eight frozen-only runtime inputs. The original roots are indexed by the frozen reference. Moved fixtures are indexed
by [test-vectors/MANIFEST.tsv](../test-vectors/MANIFEST.tsv); committed binaries
removed in C03 are indexed by [retired-binaries.tsv](retired-binaries.tsv).

- `tools/m8_019_f1_qualification/`
- `tools/m8_019_srae_suite_qualification/`
- `tools/m8_022_application_suite_qualification/`
- `tools/m8_022_application_suite_requalification_v2/`
- `tools/m8_022_application_suite_requalification_v3/`
- `tools/m8_022_application_suite_requalification_v4/`
- `tools/m8_022_application_suite_requalification_v5/`
- `tools/m8_022_application_suite_requalification_v6/`
- `tools/m8_022_application_suite_requalification_v7/`

## Retired C02 machinery

All 19 paths below were checked byte-identical between the frozen commit and
C02 base `7ae6158`. They are removed from the live tree after the
[invariant mapping](c02-invariant-mapping.md); the
[defect/regression catalogue](regression-catalogue.json) preserves the useful cases.

- `native/v2_dev_application_suite/abi/definition_v1/.gitignore`
- `native/v2_dev_application_suite/abi/definition_v1/ACCEPTANCE.md`
- `native/v2_dev_application_suite/abi/definition_v1/README.md`
- `native/v2_dev_application_suite/abi/definition_v1/arithmetic.json`
- `native/v2_dev_application_suite/abi/definition_v1/canonical-types.json`
- `native/v2_dev_application_suite/abi/definition_v1/check_definition.py`
- `native/v2_dev_application_suite/abi/definition_v1/check_source_correspondence.py`
- `native/v2_dev_application_suite/abi/definition_v1/findings.json`
- `native/v2_dev_application_suite/abi/definition_v1/generate_header.py`
- `native/v2_dev_application_suite/abi/definition_v1/layouts.json`
- `native/v2_dev_application_suite/abi/definition_v1/manifest.json`
- `native/v2_dev_application_suite/abi/definition_v1/member-coverage.json`
- `native/v2_dev_application_suite/abi/definition_v1/rules.json`
- `native/v2_dev_application_suite/abi/definition_v1/sigrelay_v2dev_abi_v1.h`
- `native/v2_dev_application_suite/abi/definition_v1/source-expectations.json`
- `native/v2_dev_application_suite/abi/definition_v1/source-pins.json`
- `native/v2_dev_application_suite/conformance/ed25519_parity/ml_dsa_integrated_consumer_verify.py`
- `native/v2_dev_application_suite/conformance/ed25519_parity/provenance.py`
- `scripts/check_m8_022_v5_materializer_source.py`

## Retired source pins

The removed ABI `source-pins.json` and the retained, relocated
`test-vectors/conformance/ed25519_parity/PROVENANCE.json` describe source-time
paths/digests. C01 made their current-path custody assertions stale. They are
retired, not reported passing, and must not be regenerated to imply current-source
acceptance. The historical integrated-consumer evidence remains byte-exact too.
Normal dependency/scanner gates and retained Rust/Go/FFI tests continue; exact
source inventories are not new guarantees. Historical digest-bearing records and
scanner pins remain history, not live regeneration instructions.

## Retired C07 state machines

The 23 private modules below, their inline tests and the finalization sibling probe
were removed in C07. Paths resolve at `ref/m8-023-step3-frozen`, not in the live tree.
The 31 failures remain unresolved rebuild cases in the regression catalogue;
removing their tests does not fix their causes. The retained low-level code now lives across `core/{wire,crypto,protocol,store,ffi}/`;
public wire/value exports, Error variants, ten `core/crypto/tests/` integration-test
files and FFI remain. See the current test locations in the [invariant mapping](c02-invariant-mapping.md).

- `native/v2_dev_application_suite/crates/core/src/bootstrap_pre_transcript.rs`
- `native/v2_dev_application_suite/crates/core/src/bootstrap_reply_hpke_context.rs`
- `native/v2_dev_application_suite/crates/core/src/bootstrap_reply_payload.rs`
- `native/v2_dev_application_suite/crates/core/src/bootstrap_terminal.rs`
- `native/v2_dev_application_suite/crates/core/src/bootstrap_transcript.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle3_finalization.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle3_initial.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle3_possession.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle3_readiness.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle4_bootstrap_control.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle4_bootstrap_reply.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle4_established_epoch.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle4_sealed_invitation.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle4_structural.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle6b_bootstrap_control.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle6b_invitation_reply.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle6b_lifecycle.rs`
- `native/v2_dev_application_suite/crates/core/src/bundle6b_receive_established.rs`
- `native/v2_dev_application_suite/crates/core/src/contribution_proof_bundle.rs`
- `native/v2_dev_application_suite/crates/core/src/encrypted_content.rs`
- `native/v2_dev_application_suite/crates/core/src/invitation_possession_proof.rs`
- `native/v2_dev_application_suite/crates/core/src/prior_key_collision.rs`
- `native/v2_dev_application_suite/crates/core/src/responder_semantic_projection.rs`

## Before-prototype crate obligations (V2-CRATE-002 / V2-CRATE-004)

The step-7 split deleted 147 of the original 153 dead-code diagnostic groups.
Core hygiene deletes the last six groups: D009/D059 (`GeneratedXWingKeyOwner`
seed/private-key/public-material fields), D010/D061
(`GeneratedHybridSigningKeyOwner` fields), D011 and D019 (their public-material
accessors). Their only callers were key-generation tests; no production caller
remained after removal of the state machines and `into_state_material` methods.
The unused owners, generation wrappers and wrapper-only failure enum are removed.
All 153 original groups are now deleted, closing that V2-CRATE-004 inventory.

The retained tests exercise the underlying provider derivation and public codec
paths directly, including the existing exact-seed vector, atomic entropy fill,
ordered hybrid seeds, signing and entropy failure cases. The removed wrappers no
longer retain extra seeds/provider keys. No new post-drop memory observation or
claim about allocator erasure is made; remaining provider/`Zeroizing` drop
behaviour is unchanged. Test-only reachability beyond the original 153 groups
still requires the review below before the prototype.

V2-CRATE-002 retained production deferrals are now zero. U0a deleted three
orphaned store attributes; U0b checked the five crypto sites; U2 replaced/deleted
the 76 historical wire sites. The [location table](retained-operation-disposition.md)
names each base location. This is a lint/bounds audit, not a proof of dependencies'
panic freedom or allocator erasure. U2's independent vectors and registered
mutation-fuzz smoke/Long cover its new public decoder entry points.

### Remaining capability reachability (U0a)

The historical `secret_state` module and its tests are deleted: no production caller
remained, its sender-auth roles are retired by v2_dev_2, and U3 owns new protected
persistence. Its seed-role enums, identity wrappers and the unused Base-only marker
are also deleted from crypto. They are historical at `a6ea7b7`, not migrated stores.
The original 153-group retirement is unchanged.

| Surviving crypto capability | PROTO consumer / retained behavioral evidence |
|---|---|
| X-Wing validation, private keypair derivation, public derivation | U3 message and login HPKE; `bundle5_provider::tests` covers wrong widths, noncanonical ML-KEM, high-bit/modulus/low-order X25519, exact-seed derivation |
| Hybrid keypair derivation, signing and strict verification | U3 login public bindings; `bundle5_provider::tests` covers ordered atomic seed fill, sign/verify and entropy/provider failure; `hybrid_signing_public_key_tests` and `strict_ed25519_tests` cover component rejection |
| OS entropy, typed generation randomness and one-shot ML-DSA randomizer | U3 native execution; `private_os_random::tests` covers exact fill widths, partial failure, wrong/repeated consumption |
| Encapsulation randomness | U3 HPKE seal; fixed-width consumption and OS-failure coverage in `private_os_random::tests` |
| Historical SHA-384 object digests | Deleted in U2 together with their V2_DEV_1 frame APIs and integration tests; U3 supplies new profile-bound crypto composition |

These are future named consumers plus current behavioral tests, not runtime
integration. No seed owner, allocator erasure or new persistence claim follows.

## Retired C09 v1 stack

Owner decision 5 (2026-11-10) deletes the connected v1 stack instead of moving it
into `legacy/v1/`. The 245 source/config/asset/runner paths remain available at
`ref/m8-023-step3-frozen`. This is historical lookup, not current build or runtime
acceptance. The kept v2 workspace and Go comparator are independent of v1.

The original app, package and backend documents, bridge sources and runners
were stored under these five tree roots:

- `apps/flutter_app/`
- `native/libsignal_bridge/`
- `packages/shared_core/`
- `packages/spacetimedb_adapter/`
- `backend/`

The retired root runners are:

- `scripts/build-protocol-bridges.ps1`
- `scripts/build-protocol-bridges.sh`
- `scripts/fix-flutter-impellerc.sh`
- `scripts/register-sigrelay-protocol.ps1`
- `scripts/run-m1-android-debug.sh`
- `scripts/run-m1-android.sh`
- `scripts/run-m1-windows.ps1`
- `scripts/run-m2-android-debug.sh`
- `scripts/run-m2-android.sh`
- `scripts/run-m2-windows.ps1`
- `scripts/run-m4-android-debug.sh`
- `scripts/run-m4-android.sh`
- `scripts/run-m4-windows.ps1`
- `scripts/run-m5-android-debug.sh`
- `scripts/run-m5-android.sh`
- `scripts/run-m5-validation-android-bob.sh`
- `scripts/run-m5-validation-windows-alice.ps1`
- `scripts/run-m5-windows.ps1`
- `scripts/unregister-sigrelay-protocol.ps1`
- `scripts/validation/m4-capture-evidence.sh`
- `scripts/validation/m5-capture-evidence.sh`
