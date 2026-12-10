# ML-DSA integrated-consumer verification evidence

Status: `DEVELOPMENT_ONLY_NOT_DELIVERABLE`

This evidence belongs to the native application-suite integration, not to the
accepted downstream `ml-dsa` source package. The downstream package remains the
exact committed 52-file `0.1.1-sigrelay.2` artifact. Its committed verifier,
evidence, source tree, Rust census, and complete package inventory remain pinned
without adding integration-state files to that artifact.

The adjacent non-executable Python verifier proves the current integrated-core
consumer state:

- it reads and hash-pins the exact committed downstream verifier, applies two
  exact single-occurrence in-memory transformations, compiles it with its
  original `__file__`, and requires its integrated-core PASS. The transformations
  only correct the false direct `rand_core` lock-edge premise and replace the
  partial forwarding assertion with exact `crypto-common 0.2.2` and
  `signature 3.0.0` resolved-feature assertions;
- therefore the frozen verifier's source reconstruction, exhaustive native
  manifest census, patch/replace and source-configuration rejection, sanitized
  Cargo environment, Git attribute/mode validation, and negative probes remain
  in force rather than being reimplemented by the supplemental verifier;
- the workspace structurally excludes exactly the downstream `source` directory;
- core has one exact normal, unconditional, unrenamed local dependency on
  `ml-dsa = 0.1.1-sigrelay.2` with only `alloc`, `rand_core`, and `zeroize`;
- no other workspace package consumes `ml-dsa`, and no registry or Git copy is
  resolved;
- resolved ML-DSA features exclude `default`, `getrandom`, and `pkcs8`;
- forwarding activates `rand_core` on the exact crates.io
  `crypto-common 0.2.2` identity and on `signature 3.0.0`;
- the accepted downstream package inventory and evidence identities are intact.

Run from `native/v2_dev_application_suite`:

```text
python3 conformance/ed25519_parity/ml_dsa_integrated_consumer_verify.py --verify --negative-fixtures
```

The mutation matrix must reject missing or extra feature activation, wrong
dependency identity/version/path/kind/target/rename/optionality, duplicate or
additional consumers, workspace-exclusion drift, and tampered downstream
inventory. It also pins the transformed verifier and explicitly retains the
ambient-environment, Cargo-config, patch/replace, and unused workspace-alias
defenses.

The main provenance verifier uses a lexical Rust source model: comments, nested
block comments, ordinary/raw/byte strings, byte/character literals, and
`cfg(test)` items are distinguished before production APIs are counted. It
recursively inventories every core Rust file, accepts secret capabilities only
inside the exact provider/randomness modules, covers generic and nongeneric
inherent implementations, and mutation-tests signing APIs, visibility, trait,
serialization, accessor, test-helper, and cross-module escape failures. This is
a source-level fail-closed proof and not a compiler or machine-code erasure
claim. Passing either verifier authorizes neither delivery nor public runtime
exposure.
