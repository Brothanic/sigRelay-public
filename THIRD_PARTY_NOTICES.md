# Third-party notices

## Material included in this repository

- **RustCrypto ML-DSA 0.1.1, with sigRelay patches.** The vendored source includes
  the original [Apache-2.0](core/third_party/ml-dsa-0.1.1-sigrelay.2/source/LICENSE-APACHE)
  and [MIT](core/third_party/ml-dsa-0.1.1-sigrelay.2/source/LICENSE-MIT) licence texts.
  The [downstream notice](core/third_party/ml-dsa-0.1.1-sigrelay.2/source/SIGRELAY-DOWNSTREAM.md)
  records modifications. The [upstream patch](core/third_party/ml-dsa-0.1.1-sigrelay.2/evidence/upstream-pr-1386.patch)
  retains its contributor attribution.
- **Gitleaks 8.30.1.** The [MIT licence and copyright notice](gates/gitleaks/LICENSE)
  accompany the vendored rules in [`.gitleaks.toml`](.gitleaks.toml).

## Rust dependencies

[cargo-deny policy](deny.toml) allows Apache-2.0, BSD-3-Clause, MIT and Unicode-3.0.
It also permits ISC for the pinned ring, rustls-webpki and untrusted versions.

The inventory covers registry packages in the [core](core/Cargo.lock),
[relay](relay/Cargo.lock) and [native client](client/native/Cargo.lock) lockfiles,
including dependencies used only for builds, development or other targets.
Expressions come from the upstream package manifests. Linked texts come from
the published crate archives for the stated versions. Byte-identical files share
one copy. Where a package ships no top-level licence or notice file, its
upstream licence declaration appears in the table.

| Package and version | Upstream licence declaration | Licence and notice files |
|---|---|---|
| `aead-0.6.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/aead-0.6.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/aead-0.6.1/LICENSE-MIT) |
| `async-trait-0.1.92` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `autocfg-1.5.1` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/autocfg-1.5.1/LICENSE-MIT) |
| `base64-0.22.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/base64-0.22.1/LICENSE-MIT) |
| `base64ct-1.8.3` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/base64ct-1.8.3/LICENSE-MIT) |
| `bitflags-2.13.2` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/bitflags-2.13.2/LICENSE-MIT) |
| `block-buffer-0.10.4` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/block-buffer-0.10.4/LICENSE-MIT) |
| `block-buffer-0.12.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/block-buffer-0.12.1/LICENSE-MIT) |
| `bumpalo-3.20.3` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/bumpalo-3.20.3/LICENSE-MIT) |
| `byteorder-1.5.0` | Unlicense OR MIT | [COPYING](docs/third-party/byteorder-1.5.0/COPYING), [LICENSE-MIT](docs/third-party/byteorder-1.5.0/LICENSE-MIT), [UNLICENSE](docs/third-party/byteorder-1.5.0/UNLICENSE) |
| `bytes-1.12.1` | MIT | [LICENSE](docs/third-party/bytes-1.12.1/LICENSE) |
| `cc-1.11.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `cfg-if-1.0.4` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `chacha20-0.10.2` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/chacha20-0.10.2/LICENSE-MIT) |
| `chacha20poly1305-0.11.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/chacha20-0.10.2/LICENSE-MIT) |
| `cipher-0.5.2` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cipher-0.5.2/LICENSE-MIT) |
| `cmov-0.5.4` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/cmov-0.5.4/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cmov-0.5.4/LICENSE-MIT) |
| `combine-4.6.9` | MIT | [LICENSE](docs/third-party/combine-4.6.9/LICENSE) |
| `const-oid-0.10.2` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/const-oid-0.10.2/LICENSE-MIT) |
| `cpufeatures-0.2.17` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cpufeatures-0.2.17/LICENSE-MIT) |
| `cpufeatures-0.3.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cpufeatures-0.2.17/LICENSE-MIT) |
| `crypto-common-0.1.7` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/crypto-common-0.1.7/LICENSE-MIT) |
| `crypto-common-0.2.2` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/crypto-common-0.2.2/LICENSE-MIT) |
| `ctutils-0.4.4` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/cmov-0.5.4/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/ctutils-0.4.4/LICENSE-MIT) |
| `curve25519-dalek-5.1.0` | BSD-3-Clause | [LICENSE](docs/third-party/curve25519-dalek-5.1.0/LICENSE), [ACKNOWLEDGEMENTS.md](docs/third-party/curve25519-dalek-5.1.0/ACKNOWLEDGEMENTS.md) |
| `curve25519-dalek-derive-0.1.1` | MIT/Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `der-0.8.1` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/const-oid-0.10.2/LICENSE-MIT) |
| `digest-0.10.7` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/digest-0.10.7/LICENSE-MIT) |
| `digest-0.11.3` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/digest-0.11.3/LICENSE-MIT) |
| `ed25519-3.0.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/ed25519-3.0.0/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/ed25519-3.0.0/LICENSE-MIT) |
| `ed25519-dalek-3.0.0` | BSD-3-Clause | [LICENSE](docs/third-party/ed25519-dalek-3.0.0/LICENSE) |
| `fallible-iterator-0.2.0` | MIT/Apache-2.0 | [LICENSE-APACHE](docs/third-party/fallible-iterator-0.2.0/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/fallible-iterator-0.2.0/LICENSE-MIT) |
| `fiat-crypto-0.3.0` | MIT OR Apache-2.0 OR BSD-1-Clause | [COPYRIGHT](docs/third-party/fiat-crypto-0.3.0/COPYRIGHT), [LICENSE-APACHE](docs/third-party/fiat-crypto-0.3.0/LICENSE-APACHE), [LICENSE-BSD-1](docs/third-party/fiat-crypto-0.3.0/LICENSE-BSD-1), [LICENSE-MIT](docs/third-party/fiat-crypto-0.3.0/LICENSE-MIT) |
| `find-msvc-tools-0.1.15` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `futures-channel-0.3.34` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/futures-channel-0.3.34/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/futures-channel-0.3.34/LICENSE-MIT) |
| `futures-core-0.3.34` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/futures-channel-0.3.34/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/futures-channel-0.3.34/LICENSE-MIT) |
| `futures-sink-0.3.34` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/futures-channel-0.3.34/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/futures-channel-0.3.34/LICENSE-MIT) |
| `futures-task-0.3.34` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/futures-channel-0.3.34/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/futures-channel-0.3.34/LICENSE-MIT) |
| `futures-util-0.3.34` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/futures-channel-0.3.34/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/futures-channel-0.3.34/LICENSE-MIT) |
| `generic-array-0.14.7` | MIT | [LICENSE](docs/third-party/generic-array-0.14.7/LICENSE) |
| `getrandom-0.2.17` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/getrandom-0.2.17/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/getrandom-0.2.17/LICENSE-MIT) |
| `getrandom-0.4.3` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/getrandom-0.2.17/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/getrandom-0.4.3/LICENSE-MIT) |
| `hkdf-0.13.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/hkdf-0.13.0/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/hkdf-0.13.0/LICENSE-MIT) |
| `hmac-0.13.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/digest-0.10.7/LICENSE-MIT) |
| `hpke-0.14.1` | MIT/Apache-2.0 | [LICENSE-APACHE](docs/third-party/hpke-0.14.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/hpke-0.14.1/LICENSE-MIT) |
| `hybrid-array-0.4.13` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cmov-0.5.4/LICENSE-MIT) |
| `inout-0.2.2` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/inout-0.2.2/LICENSE-MIT) |
| `jni-0.22.4` | MIT OR Apache-2.0 | See package metadata |
| `jni-macros-0.22.4` | MIT OR Apache-2.0 | See package metadata |
| `jni-sys-0.4.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/fallible-iterator-0.2.0/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/jni-sys-0.4.1/LICENSE-MIT) |
| `jni-sys-macros-0.4.1` | MIT OR Apache-2.0 | See package metadata |
| `js-sys-0.3.107` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `keccak-0.2.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/keccak-0.2.0/LICENSE-MIT) |
| `kem-0.3.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/kem-0.3.0/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/crypto-common-0.2.2/LICENSE-MIT) |
| `libc-0.2.189` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/libc-0.2.189/LICENSE-MIT) |
| `libredox-0.1.25` | MIT | [LICENSE](docs/third-party/libredox-0.1.25/LICENSE) |
| `lock_api-0.4.14` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/lock_api-0.4.14/LICENSE-MIT) |
| `log-0.4.35` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/bitflags-2.13.2/LICENSE-MIT) |
| `md-5-0.11.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/md-5-0.11.0/LICENSE-MIT) |
| `memchr-2.8.3` | Unlicense OR MIT | [COPYING](docs/third-party/byteorder-1.5.0/COPYING), [LICENSE-MIT](docs/third-party/byteorder-1.5.0/LICENSE-MIT), [UNLICENSE](docs/third-party/byteorder-1.5.0/UNLICENSE) |
| `mio-1.2.4` | MIT | [LICENSE](docs/third-party/mio-1.2.4/LICENSE) |
| `ml-kem-0.3.2` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/ml-kem-0.3.2/LICENSE-MIT) |
| `module-lattice-0.2.3` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/ml-kem-0.3.2/LICENSE-MIT) |
| `num-traits-0.2.19` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/bitflags-2.13.2/LICENSE-MIT) |
| `objc2-core-foundation-0.3.2` | Zlib OR Apache-2.0 OR MIT | See package metadata |
| `objc2-system-configuration-0.3.2` | Zlib OR Apache-2.0 OR MIT | See package metadata |
| `once_cell-1.21.4` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `parking_lot-0.12.5` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/lock_api-0.4.14/LICENSE-MIT) |
| `parking_lot_core-0.9.12` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/lock_api-0.4.14/LICENSE-MIT) |
| `percent-encoding-2.3.2` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/percent-encoding-2.3.2/LICENSE-MIT) |
| `phf-0.13.1` | MIT | [LICENSE](docs/third-party/phf-0.13.1/LICENSE) |
| `phf_shared-0.13.1` | MIT | [LICENSE](docs/third-party/phf-0.13.1/LICENSE) |
| `pin-project-lite-0.2.17` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/pin-project-lite-0.2.17/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `pkcs8-0.11.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/const-oid-0.10.2/LICENSE-MIT) |
| `poly1305-0.9.1` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/poly1305-0.9.1/LICENSE-MIT) |
| `postgres-0.19.12` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/postgres-0.19.12/LICENSE-MIT) |
| `postgres-protocol-0.6.12` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/postgres-0.19.12/LICENSE-MIT) |
| `postgres-types-0.2.14` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/postgres-0.19.12/LICENSE-MIT) |
| `proc-macro2-1.0.107` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `quote-1.0.47` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `r-efi-6.0.0` | MIT OR Apache-2.0 OR LGPL-2.1-or-later | See package metadata |
| `rand-0.10.3` | MIT OR Apache-2.0 | [COPYRIGHT](docs/third-party/rand-0.10.3/COPYRIGHT), [LICENSE-APACHE](docs/third-party/rand-0.10.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/rand-0.10.3/LICENSE-MIT) |
| `rand_core-0.10.1` | MIT OR Apache-2.0 | [COPYRIGHT](docs/third-party/rand_core-0.10.1/COPYRIGHT), [LICENSE-APACHE](docs/third-party/rand_core-0.10.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/rand_core-0.10.1/LICENSE-MIT) |
| `redox_syscall-0.5.18` | MIT | [LICENSE](docs/third-party/redox_syscall-0.5.18/LICENSE) |
| `ring-0.17.14` | Apache-2.0 AND ISC | [LICENSE](docs/third-party/ring-0.17.14/LICENSE), [LICENSE-BoringSSL](docs/third-party/ring-0.17.14/LICENSE-BoringSSL), [LICENSE-other-bits](docs/third-party/ring-0.17.14/LICENSE-other-bits) |
| `rustc_version-0.4.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/lock_api-0.4.14/LICENSE-MIT) |
| `rustls-0.23.46` | Apache-2.0 OR ISC OR MIT | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-ISC](docs/third-party/rustls-0.23.46/LICENSE-ISC), [LICENSE-MIT](docs/third-party/rustls-0.23.46/LICENSE-MIT) |
| `rustls-pki-types-1.16.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/rustls-pki-types-1.16.0/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/rustls-pki-types-1.16.0/LICENSE-MIT) |
| `rustls-webpki-0.103.16` | ISC | [LICENSE](docs/third-party/rustls-webpki-0.103.16/LICENSE) |
| `rustversion-1.0.23` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `same-file-1.0.6` | Unlicense/MIT | [COPYING](docs/third-party/byteorder-1.5.0/COPYING), [LICENSE-MIT](docs/third-party/same-file-1.0.6/LICENSE-MIT), [UNLICENSE](docs/third-party/byteorder-1.5.0/UNLICENSE) |
| `scopeguard-1.2.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/scopeguard-1.2.0/LICENSE-MIT) |
| `semver-1.0.28` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `serde-1.0.228` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `serde_core-1.0.228` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `serde_derive-1.0.228` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `sha2-0.10.9` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/sha2-0.10.9/LICENSE-MIT) |
| `sha2-0.11.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/md-5-0.11.0/LICENSE-MIT) |
| `sha3-0.11.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/sha3-0.11.0/LICENSE-MIT) |
| `sha3-0.12.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/sha3-0.11.0/LICENSE-MIT) |
| `shake-0.1.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/shake-0.1.0/LICENSE-MIT) |
| `shlex-2.0.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/shlex-2.0.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/shlex-2.0.1/LICENSE-MIT) |
| `signature-3.0.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/ed25519-3.0.0/LICENSE-MIT) |
| `simd_cesu8-1.2.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `simdutf8-0.1.5` | MIT OR Apache-2.0 | [LICENSE-Apache](docs/third-party/simdutf8-0.1.5/LICENSE-Apache), [LICENSE-MIT](docs/third-party/simdutf8-0.1.5/LICENSE-MIT) |
| `siphasher-1.0.4` | MIT OR Apache-2.0 | [COPYING](docs/third-party/siphasher-1.0.4/COPYING), [LICENSE-APACHE](docs/third-party/cmov-0.5.4/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/siphasher-1.0.4/LICENSE-MIT) |
| `slab-0.4.12` | MIT | [LICENSE](docs/third-party/slab-0.4.12/LICENSE) |
| `smallvec-1.16.5` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/smallvec-1.16.5/LICENSE-MIT) |
| `socket2-0.6.5` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `spki-0.8.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/spki-0.8.0/LICENSE-MIT) |
| `sponge-cursor-0.1.0` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/shake-0.1.0/LICENSE-MIT) |
| `stringprep-0.1.5` | MIT/Apache-2.0 | [LICENSE-APACHE](docs/third-party/fallible-iterator-0.2.0/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/stringprep-0.1.5/LICENSE-MIT) |
| `subtle-2.6.1` | BSD-3-Clause | [LICENSE](docs/third-party/subtle-2.6.1/LICENSE) |
| `syn-2.0.119` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `syn-3.0.10` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `thiserror-2.0.17` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `thiserror-impl-2.0.17` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `tinyvec-1.13.3` | Zlib OR Apache-2.0 OR MIT | [LICENSE-APACHE.md](docs/third-party/cmov-0.5.4/LICENSE-APACHE), [LICENSE-MIT.md](docs/third-party/tinyvec-1.13.3/LICENSE-MIT.md), [LICENSE-ZLIB.md](docs/third-party/tinyvec-1.13.3/LICENSE-ZLIB.md) |
| `tokio-1.54.1` | MIT | [LICENSE](docs/third-party/tokio-1.54.1/LICENSE) |
| `tokio-postgres-0.7.18` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/postgres-0.19.12/LICENSE-MIT) |
| `tokio-util-0.7.20` | MIT | [LICENSE](docs/third-party/tokio-1.54.1/LICENSE) |
| `turboshake-0.7.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/shake-0.1.0/LICENSE-MIT) |
| `typenum-1.20.1` | MIT OR Apache-2.0 | [LICENSE](docs/third-party/typenum-1.20.1/LICENSE), [LICENSE-APACHE](docs/third-party/typenum-1.20.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/typenum-1.20.1/LICENSE-MIT) |
| `unicode-bidi-0.3.18` | MIT OR Apache-2.0 | [COPYRIGHT](docs/third-party/unicode-bidi-0.3.18/COPYRIGHT), [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/unicode-bidi-0.3.18/LICENSE-MIT) |
| `unicode-ident-1.0.24` | (MIT OR Apache-2.0) AND Unicode-3.0 | [LICENSE-APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT), [LICENSE-UNICODE](docs/third-party/unicode-ident-1.0.24/LICENSE-UNICODE) |
| `unicode-normalization-0.1.26` | (MIT OR Apache-2.0) AND Unicode-3.0 | [COPYRIGHT](docs/third-party/unicode-normalization-0.1.26/COPYRIGHT), [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/unicode-bidi-0.3.18/LICENSE-MIT), [LICENSE-UNICODE](docs/third-party/unicode-ident-1.0.24/LICENSE-UNICODE) |
| `unicode-properties-0.1.5` | (MIT OR Apache-2.0) AND Unicode-3.0 | [COPYRIGHT](docs/third-party/unicode-normalization-0.1.26/COPYRIGHT), [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/unicode-bidi-0.3.18/LICENSE-MIT), [LICENSE-UNICODE](docs/third-party/unicode-properties-0.1.5/LICENSE-UNICODE) |
| `universal-hash-0.6.1` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/universal-hash-0.6.1/LICENSE-MIT) |
| `untrusted-0.9.0` | ISC | [LICENSE.txt](docs/third-party/untrusted-0.9.0/LICENSE.txt) |
| `version_check-0.9.5` | MIT/Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/version_check-0.9.5/LICENSE-MIT) |
| `walkdir-2.5.0` | Unlicense/MIT | [COPYING](docs/third-party/byteorder-1.5.0/COPYING), [LICENSE-MIT](docs/third-party/byteorder-1.5.0/LICENSE-MIT), [UNLICENSE](docs/third-party/byteorder-1.5.0/UNLICENSE) |
| `wasi-0.11.1+wasi-snapshot-preview1` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-Apache-2.0_WITH_LLVM-exception](docs/third-party/wasi-0.11.1+wasi-snapshot-preview1/LICENSE-Apache-2.0_WITH_LLVM-exception), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `wasi-0.14.7+wasi-0.2.4` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-Apache-2.0_WITH_LLVM-exception](docs/third-party/wasi-0.11.1+wasi-snapshot-preview1/LICENSE-Apache-2.0_WITH_LLVM-exception), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `wasip2-1.0.4+wasi-0.2.12` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-Apache-2.0_WITH_LLVM-exception](docs/third-party/wasi-0.11.1+wasi-snapshot-preview1/LICENSE-Apache-2.0_WITH_LLVM-exception), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `wasite-1.0.2` | Apache-2.0 OR BSL-1.0 OR MIT | See package metadata |
| `wasm-bindgen-0.2.130` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `wasm-bindgen-macro-0.2.130` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `wasm-bindgen-macro-support-0.2.130` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `wasm-bindgen-shared-0.2.130` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `web-sys-0.3.107` | MIT OR Apache-2.0 | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/cc-1.11.1/LICENSE-MIT) |
| `whoami-2.1.3` | Apache-2.0 OR BSL-1.0 OR MIT | [LICENSE_APACHE](docs/third-party/async-trait-0.1.92/LICENSE-APACHE), [LICENSE_BOOST](docs/third-party/whoami-2.1.3/LICENSE_BOOST), [LICENSE_MIT](docs/third-party/whoami-2.1.3/LICENSE_MIT) |
| `winapi-util-0.1.11` | Unlicense OR MIT | [COPYING](docs/third-party/byteorder-1.5.0/COPYING), [LICENSE-MIT](docs/third-party/same-file-1.0.6/LICENSE-MIT), [UNLICENSE](docs/third-party/byteorder-1.5.0/UNLICENSE) |
| `windows-link-0.2.1` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows-sys-0.52.0` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows-sys-0.61.2` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows-targets-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_aarch64_gnullvm-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_aarch64_msvc-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_i686_gnu-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_i686_gnullvm-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_i686_msvc-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_x86_64_gnu-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_x86_64_gnullvm-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `windows_x86_64_msvc-0.52.6` | MIT OR Apache-2.0 | [license-apache-2.0](docs/third-party/windows-link-0.2.1/license-apache-2.0), [license-mit](docs/third-party/windows-link-0.2.1/license-mit) |
| `wit-bindgen-0.57.1` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/autocfg-1.5.1/LICENSE-APACHE), [LICENSE-Apache-2.0_WITH_LLVM-exception](docs/third-party/wasi-0.11.1+wasi-snapshot-preview1/LICENSE-Apache-2.0_WITH_LLVM-exception), [LICENSE-MIT](docs/third-party/async-trait-0.1.92/LICENSE-MIT) |
| `x-wing-0.1.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/base64ct-1.8.3/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/ml-kem-0.3.2/LICENSE-MIT) |
| `x25519-dalek-3.0.0` | BSD-3-Clause | [LICENSE](docs/third-party/x25519-dalek-3.0.0/LICENSE) |
| `zeroize-1.9.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/cmov-0.5.4/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/zeroize-1.9.0/LICENSE-MIT) |
| `zeroize_derive-1.5.0` | Apache-2.0 OR MIT | [LICENSE-APACHE](docs/third-party/cmov-0.5.4/LICENSE-APACHE), [LICENSE-MIT](docs/third-party/chacha20-0.10.2/LICENSE-MIT) |
