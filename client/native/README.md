# Native dependencies and boundary

The workspace is a library (rlib/cdylib) plus two feature-gated, release-excluded
development binaries: `proto-sender` (`proto-cli`) and `proto-peer`
(`proto-network,proto-cli`). Client private keys and signers
are available only through crypto's explicit `client` feature. Crypto defaults to
`v2-dev-2,relay-login`, so omitting `default-features = false` never enables a signer.
The relay edge depends on crypto with `default-features = false` and
`relay-login`. The compile-failure probe checks that this selection excludes
the client secret and signing API. Relay integration requires dependency and
feature review, and its manifest gate must reject enabling `client`, including
through Cargo feature unification. The restriction applies at compile time.
Fast and Full test and Clippy-check relay-only crypto for both profiles using the
existing non-pure I/O lint scope. Full reproduces the Go HPKE corpus offline after
`go mod verify`; `scripts/check --full --online` provisions the locked module cache
with go.sum/sumdb verification before checking. Offline runs need that cache; see
[cold cache setup](../../docs/gates.md#cold-dependency-caches).

No new package versions are introduced to the core graph. New production edges
and the standalone native lockfile reuse exact existing pins:

| Dependency | Purpose here | Maintainer/source | License |
|---|---|---|---|
| `sha2 =0.10.9` | Exact ObjectDigestFrame/final-object SHA-384; local payload fingerprints | [RustCrypto](https://github.com/RustCrypto/hashes/tree/master/sha2) | MIT OR Apache-2.0 |
| `subtle =2.6.1` | Constant-time login-secret/exporter and local fingerprint equality | [dalek-cryptography](https://github.com/dalek-cryptography/subtle) | BSD-3-Clause |
| `zeroize =1.9.0` | Owned client plaintext/seed/snapshot buffers | [RustCrypto](https://github.com/RustCrypto/utils/tree/master/zeroize) | Apache-2.0 OR MIT |
| `getrandom =0.4.3` | Native fresh identifiers; existing crypto OS entropy source | [rust-random](https://github.com/rust-random/getrandom) | MIT OR Apache-2.0 |

HPKE remains `hpke =0.14.1`, `x-wing =0.1.0`, and the qualified vendored
`ml-dsa 0.1.1-sigrelay.2`; no primitive/mode substitution or new license/advisory
exception is made. The downstream ML-DSA maintenance and pre-delivery gates remain.

`wire` and `protocol` still have their closed pure dependency graph. Protocol
receives a constant-time fingerprint-equality function from the native crypto
adapter; it never imports crypto or implements a secret comparison primitive.
The store owns the first unreleased versioned `SRV2MSG` snapshot, including inert
quarantine records, and its minimum replay lifetime/time-floor checks. Full format
buffers are secret-bearing, zeroized and never safe to save as plaintext files.

U7a adds an rlib/cdylib and the serialized `host::NativeHost`. The C ABI is in
`core/ffi/include/sigrelay.h`: named commands, bounded caller-owned event records,
nonrecycled integer handles, side-effect-free conservative sizing and explicit
close/cancel. Rust embedding code constructs a host from verified credentials,
fixed-key relationship/admission policy, two stores and a `Port`, then registers
it with `sigrelay_v2dev_application_suite::host::register` (the dependency is
aliased `sigrelay_bridge` inside this workspace). A bare library load provisions
nothing; C cannot import private keys or assert receive authority. The Android
app's provisioning path (`lifecycle`, see [app provisioning](../../docs/app-provisioning.md))
supplies that bootstrap: it opens, creates or resets the protected account files,
and `platform_keys::android` implements `PlatformKeys` with AndroidKeystore.
Device qualification of that protection remains open.

`Transport` implements the host port using its actual TLS exporter. The host
builds requests, signs login proofs, commits sends before SUBMIT, processes pages
through the core and commits local state before cursor publication. SUBSCRIBE
holds at most one page of events, and unread events apply backpressure. Calls
are synchronous; run them on a serialized worker isolate. Cancellation is
between calls (60 s timeout per socket read, not per call), closes authority and cannot retract
admission. History is recoverable by indexed local reads, including after cancel.
Streams do not support concurrent sends on the same connection in this subset;
cancel/reconnect/login before switching roles. Adoption of release-marker pages
and full invitation establishment remain outside U3/U4's fixed-key subset;
the response decoder returns REJECTED before host page mutations rather than
skipping authority changes.

`Client::receive` reports the classification in `Received.outcome`.
`Received.flags` is always zero. The host adds account flags such as
authentication and settled state to the ABI event independently. Receive bit 4
remains reserved for a held-back envelope.

Any port-call error clears session/stream authority and unread events; committed
history remains available through History. Invitation result
validation is available locally; U4's relay still rejects CAPABILITY_FETCH.

The Mac sender has an explicit, synthetic reference smoke mode:

```sh
cargo run --manifest-path client/native/Cargo.toml --no-default-features \
  --features proto-cli --bin proto-sender -- --reference-smoke
```

It generates client fixtures in memory and sends/receives through the same
NativeHost/Client/RelayPort with the U4 preauthenticated reference adapter.
It creates no listener or file store, accepts no real-account input and prints
no content or keys. This is not TLS-login, backend eligibility, real-engine
conformance, restart or target-platform evidence. Fixture/store guards exclude
this CLI from release builds. No new external package version is introduced;
new production edges are the owned FFI and existing zeroize pin, with the owned
reference adapter optional under the explicit debug fixture feature.
