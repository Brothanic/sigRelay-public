# Preserved regression vectors

C01 relocated 632 files without changing their bytes from commit
`36402e7560aff51d1ea85945c226ed13a855ad93`. `MANIFEST.tsv` records each original path,
current path, byte length and SHA-384. It is a relocation manifest, not evidence
of current-source acceptance. Qualification version names remain distinct.

`conformance/` contains the existing oracle data and Go comparator; run
`go test -mod=readonly ./...` in `conformance/ed25519_parity/go_circl/`.
`qualification/` holds the static inputs and the complete v5 runtime subtrees
`hpke/bootstrap_control`, `hpke/receive_key_possession` and
`hpke/established_epoch_message`. Core test readers use these new paths.

Historical path references remain intentionally unchanged in moved provenance
and Go files, qualification source/evidence at the frozen tag, archived
records under `project/` and historical requirements under `docs/`. They describe
the source-time layout and resolve against their recorded commits or
`ref/m8-023-step3-frozen`, not the current filesystem. C02 retires the two source-checking
Python recipes formerly in `native/v2_dev_application_suite/conformance/`
and the prospective ABI/materializer checkers. See the
[invariant map](../docs/c02-invariant-mapping.md),
[tag lookup](../docs/frozen-references.md) and
[regression catalogue](../docs/regression-catalogue.json).
The relocated `PROVENANCE.json` and `ML_DSA_INTEGRATED_CONSUMER_EVIDENCE.md`
remain byte-exact historical evidence; their old source/path/feature claims do
not pass on the current tree. Do not regenerate or repin them after cleanup or
Go dependency updates. Old manifest paths in `gates/secret-fixtures.toml` retain
exact historical pins for outgoing Git scans; only the current relocated pin
is added. No regeneration, deduplication or source-custody acceptance is implied.

Eight additional v7 runtime inputs stay in `tools/`: established-message headers
and sender randomness (both lanes), both authenticated established envelopes,
and Q01/Q02 sender randomness. Their only live readers are frozen `bundle6b`
modules removed by C07; the C01 clarification forbids adding such files. Those
readers retain the old paths for unmoved data and use relocated paths for moved
plaintext. C04 keeps these exact eight paths and bytes until C07 removes their
readers; the other harness copies are retired to the [tag index](../docs/frozen-references.md).

`protected-v1.tsv` freezes SRV2ENC v1 for both profiles, including the encrypted bundle
prefix and embedded SRV2MSG snapshot. `protected-v1.sha384` pins those bytes. Reproduce
with `python3 spec/vectors/protected_store.py --check` (public deterministic inputs,
independent of Rust); Rust tests must open them and reproduce them byte-for-byte.
Assign an incompatible layout a new version. Keep the old pin fixed and reproduce retired vectors from their frozen tag. Before the first release, explicitly Reset incompatible state (V2-STORE-001/003).

`store-pending-v1.tsv` holds the STORE-ACTIVATION L4 pending-row vectors: the `SRV2PND` generation
header, the 20-byte head, the 116-byte directory entry, a sealed frame with its SRV2PEND digest, and
per profile a view-1 scenario (puts, a refresh in place, removes, a compaction) with each step's head,
directory and generation-file SHA-384. `store-pending-v1.sha384` pins those bytes. Reproduce with
`python3 spec/vectors/store_pending.py --check` (public deterministic inputs, independent of Rust;
it reuses `protected_store.py`'s integer XChaCha20-Poly1305); `core/store/src/pending/tests/vectors.rs`
must reproduce them byte for byte.

`store-log-v1.tsv` holds the STORE-HISTORY C4 log vectors for both profiles: segment and meta
headers, the SRV2LEAF/SRV2NODE digests, a seal record, a 7-record `h` log in full, and an `e`
log through one seal and eviction and a `j` log past the 8 MiB window (heads in full, large
files as length and SHA-384). `store-log-v1.sha384` pins those bytes. Reproduce with
`python3 spec/vectors/store_log.py --check` (public deterministic inputs, independent of Rust;
it reuses `protected_store.py`'s integer XChaCha20-Poly1305); `core/store/src/log/tests/vectors.rs`
must reproduce them byte for byte.

`store-root-v1.tsv` holds the STORE-ACTIVATION L5 root vectors for both profiles: the HKDF-SHA-384
subkeys, the 82-byte guard, and SRV2ENC v3 (empty and populated reference) and v4 (empty network)
roots with their H and S sections and the empty receive frame. `store-root-v1.sha384` pins those
bytes. Reproduce with `python3 spec/vectors/store_root.py --check` (public deterministic inputs,
independent of Rust; RFC 5869 HKDF over hashlib/hmac and `protected_store.py`'s integer
XChaCha20-Poly1305); `core/store/src/root/tests/vectors.rs` must reproduce them byte for byte.
