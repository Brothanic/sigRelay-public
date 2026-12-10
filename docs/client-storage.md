# Protected client store (U7-K)

`core/store::protected` owns the encrypted format and atomic CAS contract (V2-STORE-001..004,
INV-4/6/7). `client/native::storage` supplies OS randomness and Unix filesystem execution;
`platform_keys::android::AndroidKeystore` supplies Android Keystore wrapping. No platform
fallback key, automatic repair/reset, plaintext file backend, or Dart key import exists.
These are integration primitives, not permission to start persistent device messaging.

## Format and key lifetime

All integers are big endian. Version 1 envelope:

| Field | Bytes |
|---|---:|
| `SRV2ENC\0`, version 1 | 8 + 2 |
| selected wire profile tuple, environment | 8 + 32 |
| public random namespace, random incarnation | 32 + 32 |
| wrapped-root length, wrapped root | 4 + 1..4096 |
| XChaCha20-Poly1305 random nonce | 24 |
| ciphertext length, ciphertext with tag | 4 + bounded ciphertext |

Everything before ciphertext is authenticated AAD. The wrapping context is the fixed prefix
through incarnation. Ciphertext decrypts to bundle version `u16(1)`, authority length `u32`,
authority secret bytes (max 1 MiB), then the existing `SRV2MSG` v1 snapshot (max 64 MiB).
The whole encrypted file is capped at 66 MiB. Existing snapshot fixtures remain valid; no
persisted plaintext format is migrated or silently reset. The authority slot is a bounded
opaque record; U8 native provisioning must inventory/type-map actual secrets into it.

`ProtectedStore::create` calls `PlatformKeys::create` itself. The provider MUST generate a
fresh namespace key and reject an existing alias; callers must not pre-provision it. Open
never creates either key or file. If creation fails after key generation, an unused alias may
remain; recovery is explicit, never a silent key replacement. U8-K MUST serialize create/reset
across processes. Reset destroys the namespace key before re-creation; deleting files alone
cannot re-create under the old key. A copied pre-reset blob cannot open with the fresh key.
Each store gets a random 256-bit data root, wrapped once, plus a random 256-bit incarnation.
Each commit gets a fresh random 192-bit nonce. XChaCha20-Poly1305 (RustCrypto) authenticates
A/B/C together: authority secrets, pending/replay/floor/cursor, history and quarantine. Normal
Store commits preserve authority; `commit_bundle` changes authority atomically with messaging
state. No plaintext/root cache remains after an operation; transient buffers are Zeroizing.
The app must clear caller-owned secret buffers and manage caches elsewhere in the host.

Missing/invalidated/wrong platform keys, corrupt blobs, namespace/profile mismatch and
unsupported versions fail closed. Fixed errors contain no data. `KeyError::Missing` maps to store `Error::KeyMissing`, distinct
from transient `Unavailable` (including busy locks). U8 bootstrap must use it for explicit
key-loss recovery UX; the current Client/ABI still coarsens store failures. Revision and exact encrypted
preimage CAS reject concurrent stale writes. Incarnation checks reject pre-reset handles.
Within one incarnation, an attacker restoring the entire old encrypted store with its
still-valid wrapping key can roll state back: this provides no trusted hardware monotonic counter/rollback detection.

## Native execution and platform limits

Unix `Files` requires an existing app-owned directory with private permissions and trusted
ancestors. On Android, U8-K MUST create a dedicated **0700 subdirectory under the app's
credential-encrypted no-backup area** and pass that subdirectory to `Files::new`. Passing
`getNoBackupFilesDir()`/`getFilesDir()` itself is forbidden: those roots may be 0771 and `Files`
rejects every group/other permission bit. U8 acceptance MUST verify placement and mode on a
device before persistent messaging. This lane adds no Android app bootstrap. `Files` also rejects non-private files/symlinks. A permanent `state.lock` inode serializes
read/CAS across processes using `libc::flock(LOCK_EX | LOCK_NB)` on **all Unix targets**,
including Android; Rust 1.95's unsupported Android `File::try_lock` is never used. The narrow
safe adapter lives in the existing `core/ffi` unsafe boundary; store keeps `forbid(unsafe_code)`. In
production, native denies unsafe code apart from its JNI declaration, Login clock and Android socket exemptions.
Contention and all syscall failures stop the operation; there is no no-lock fallback. An owned
operation guard explicitly unlocks before closing its File: closing alone can leave a lock held
by a descriptor inherited during concurrent process creation. Host tests cover another process,
contention, and release while a duplicate descriptor survives.
The Android-only create/commit/reopen test is compiled/linked and the build gate checks its
`flock` import and absence of the std unsupported-lock fallback string. **device/emulator
execution pending (U10, Galaxy S23 Ultra test device)**. Writes create `state.next` exclusively,
write ciphertext only, sync it, rename over `state.enc`, then sync the directory. Restart reads
only `state.enc`; it never promotes temp bytes. Temp cleanup runs under the same lock. The
OS/filesystem must honor durable rename+sync; host tests do not simulate physical power loss.
Failure after rename is an ambiguous commit; stop output/publication and reload. Never unlink
the lock inode while another host can use the directory. Reset/placement are U8-K work.

Android uses direct JNI calls to [Android Keystore](https://developer.android.com/privacy-and-security/keystore)
and [KeyGenParameterSpec](https://developer.android.com/reference/android/security/keystore/KeyGenParameterSpec).
An app bootstrap passes a JavaVM from its JNI environment to `AndroidKeystore::new`; no new
JNI export/ABI is added. Alias `sigrelay.store.v1.<namespace hex>` contains a non-exportable
AES-256 GCM key. Explicit create rejects an existing alias. No biometric authentication,
unlock-window cache or StrongBox requirement. The key has no user-auth binding: credential
and biometric changes do not invalidate it. In credential-encrypted storage after first
unlock, the key and data remain usable while the device is locked. Provider-generated 12-byte IV + 16-byte tag
wrap exactly 32 root bytes, authenticated with store context. Wrapped form is byte version 1,
12-byte IV and 48-byte ciphertext+tag. This is an opaque, versioned platform blob owned by
the native adapter inside the store-owned envelope (V2-STORE-001). Open never regenerates. Destroy is explicit/idempotent.
JNI local frames bound references; temporary Java input/output arrays are cleared and Java
exceptions become fixed errors without logging. The JNI output cast failure path cannot
currently wipe the untyped result (review N4); tightening typed JNI cleanup remains open. Provider/JVM internal copies cannot be wiped
explicitly. In-process lifecycle is serialized; U8 must serialize creation/reset across all
app processes. Rust/NDK compilation cannot verify API signatures, Keystore policy or device
behaviour; real device execution remains required. No hardware security-level claim is made.

Windows retains the same `PlatformKeys` interface with no unchecked implementation. Only
Windows target std is installed here, without a frozen MSVC/Windows SDK/native linker. The
planned implementation wraps roots using same-user [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
/ CryptUnprotectData, `CRYPTPROTECT_UI_FORBIDDEN`, never `CRYPTPROTECT_LOCAL_MACHINE`, store
context as optional entropy, exact 32-byte unwrapped length, and SecureZeroMemory before
LocalFree of outputs. Use ReplaceFileW or MoveFileExW(REPLACE_EXISTING | WRITE_THROUGH), plus
FlushFileBuffers for durable Windows replacement. Domain-joined PCs retain the risk of DPAPI
domain backup-key recovery. It needs a reviewed narrow unsafe
FFI adapter (native production code denies unsafe code outside its JNI, Login clock and Android socket exemptions), target type-check/link and owner-PC
execution. Windows atomic replacement must also be qualified before use. DPAPI is user-scope
protection, not protection against other code already running as that user.

## Dependencies and downstream gates

`chacha20poly1305 =0.11.0` is the existing locked RustCrypto library, now directly used by
store with alloc/zeroize features; MIT/Apache-2.0, upstream
[RustCrypto/AEADs](https://github.com/RustCrypto/AEADs). No crypto replacement or new core graph
version. `jni =0.22.4` is a target-only safe JNI binding, default features off (no JVM launch),
MIT/Apache-2.0, maintained by [jni-rs](https://github.com/jni-rs/jni-rs), genuine crate source
bound by `client/native/Cargo.lock`. It uses the documented
[0.22 scoped attachment API](https://docs.rs/jni/0.22.4/jni/vm/struct.JavaVM.html).
The locked thiserror/thiserror-impl 2.0.17 pair shares syn 2 with JNI macros and the existing
graph; later 2.0.21 selects syn 3, introducing a denied duplicate. No bans/expiry exceptions
are added. Full advisory/licence checks cover the selected lock graph. JNI dependencies
(including build-only Windows packages) are subject to the existing Full dependency gates.

Historical U7 checklist for U8-K: wire native provisioning to actual A/B/C records, the dedicated
0700 no-backup subfolder above, Android manifest/backup/data-extraction exclusion (both old/new
Android rules), Windows same-user binding and atomic files, coordinated reset including
temp/quarantine/old roots and stale handles, lock/drop behaviour and caller buffer clearing.
Android provisioning, the manifest backup exclusions and coordinated reset now exist; see
[app provisioning](app-provisioning.md) and `client/native/src/lifecycle.rs`. Windows binding
and atomic files remain unimplemented. Real Android and Windows
messaging/restart/missing-key/tamper/trust-rejection tests, reset/uninstall/key invalidation and
backup/transfer tests remain open. Mac sender stays memory-only. This document's storage lane
itself supplies no Flutter, backup integration, reset UI or device qualification.

Frozen `test-vectors/protected-v1.tsv` fixtures (both profiles) and their SHA-384 manifest pin
SRV2ENC v1 exactly. `spec/vectors/protected_store.py` independently constructs them using public
deterministic inputs, integer XChaCha20-Poly1305 and the existing frozen empty SRV2MSG fixture.
Rust tests both open the frozen bytes and compare deterministic creation byte-for-byte; a
layout/AAD/plaintext-prefix change that breaks compatibility requires a new version. Before the first release, explicitly Reset incompatible state. Never repin the old layout.
The test-only context-blind wrapping provider ensures AEAD alone rejects incarnation edits
and nonce/length/ciphertext splicing under a different valid header.

`libc =0.2.189` was already locked; FFI now directly uses it on Unix for flock only. It is the
widely used Rust C ABI definitions crate maintained by rust-lang/libc, MIT/Apache-2.0, genuine
registry name/version/checksum retained in the lockfiles. No new package/version or licence
exception. Only the fixed flags and a borrowed live File descriptor cross this unsafe call.
Symlink check/open still assumes app-owned, non-hostile ancestors (N5); O_NOFOLLOW hardening
is deferred, and U8 must preserve this path ownership boundary.

## PROTO network storage (U10b chunk 1)

The opt-in `proto-network` feature in `core/store` and `client/native` adds storage
primitives only. Default and reference `proto-app`/`proto-cli` builds omit the
network codecs and lifecycle API. The network feature requires the PROTO wire
profile and debug assertions; ordinary release builds reject it. No transport,
relay, Android bootstrap, app selection or fallback is wired by this chunk.

The shared private envelope engine retains the exact reference `SRV2ENC` v1
bytes and frozen fixtures. Network storage uses `SRV2ENC` **version 2** in both
the wrapping context and ciphertext AAD. Envelope version 2 is reserved for PROTO
network storage and must not be reused by a future reference format. Its
plaintext is `SRNETBND`, payload
version `u16(1)`, selected tuple/environment, a `u64` bundle revision, then three
`u32`-length-prefixed fields: network authority, outgoing `SRV2MSG` v1 Snapshot,
incoming `SRV2MSG` v1 Snapshot. All integers are big endian. The two Snapshots
retain the existing codec and individual 64 MiB cap; the combined payload is
capped at 66 MiB minus 4,258 bytes reserved for the largest envelope overhead.
Both views share this aggregate 66 MiB budget: growth in either view can exhaust
it and reject a commit without changing state. No authority bytes hide messaging
state. Corrupt/trailing/unsupported/foreign
formats reject; there is no conversion or automatic Reset. The synthetic
`core/store/src/protected/network/v1.hex` fixture pins the new encrypted format.

`NetworkStore::views()` yields outgoing and incoming `Store` implementations
under one `Arc<Mutex<...>>`. Each commit reads/authenticates the complete current
bundle, checks the selected view's revision and monotonic successor, changes
only that Snapshot, increments its revision and the bundle revision, then uses
exact-ciphertext CAS. The other Snapshot and authority re-encode identically.
A commit in the other view does not invalidate an otherwise current Snapshot;
a second writer to the same view does. Cross-handle/process races still fail
CAS. Authority has one explicit Local-to-Ready transition, `initialize_peer`,
with bundle-revision CAS; it cannot replace seeds, session, config or directions.
It accepts an opaque peer key id only when it equals the outgoing descriptor's id
fixed at creation, and validates the public bytes with the existing HPKE provider
(canonical ML-KEM encoding and canonical, non-low-order X25519 component). Invalid
keys or ids leave phase, revisions, views and ciphertext unchanged. These ids are
public labels, not hashes of keys; pairing them does not authenticate the peer or
prove a release-item commitment. The later public setup must supply the verified
id/key pair for that fixed descriptor. The incoming id likewise labels the local
receive key generated at Create; public setup must bind its derived public key to
the incoming descriptor. Bundle revision is exactly the sum of both view revisions
plus one in Ready phase; overflow rejects.
Ambiguous publication still requires reload; this adds no rollback counter.

The fixed `SRNETKEY` authority version 1 carries the selected tuple/environment
and the following client-only inventory. Its exact length is 774 bytes in Local
phase or 1,990 bytes in Ready phase:

| Field | Meaning / bytes |
|---|---|
| `share_seed`, `auth_seed`, `predecessor_seed` | Existing local share/auth/predecessor authority seeds: 32, 64, 64 |
| `receive_seed` | Local receive X-Wing seed: 32 |
| `device`, `share_id`, `auth_id`, `predecessor_id`, `account` | Five public local identifiers: 32 each |
| `side` | P0/P1, selecting the compiled synthetic A per direction and fixed indices `[0,0]`; no stored/imported A |
| `phase` | Local (no peer key) or Ready (exact peer key present) |
| `session`, `config` | Session token and compiled public configuration digest: 32 each |
| `certificate_at` | Fixed public certificate-core clock; signatures remain randomized |
| `outgoing`, `incoming` | Each: context 32, direction 2, item 48, key id 32, slot 2 |
| `route`, `queue` | Outgoing route / incoming queue public identifiers: 32 each |
| `peer_receive_public` | Ready only: peer X-Wing public key 1,216 |

The manager accepted the extra public `route`, `queue` and `certificate_at`
fields for this network format: they retain the selected routing identifiers and
certificate-core clock across reopen and carry no transport/session secrets.

The clock fixes the unsigned certificate core, not the randomized signature
bytes. Later public setup must freeze/cache its exact operational record wherever
it reuses those bytes; this storage chunk supplies no certificate-byte cache.

P0 outgoing/incoming are `0x8300`/`0x8301`; P1 reverses them. Contexts must be
distinct, as must item ids and key ids across the two directions; each Snapshot
must match its descriptor. These are synthetic PROTO fixture records, not
enrollment, grants, daily-key exchange or multi-device completion. Fixture use and
peer authentication belong to the next integration chunk. No TLS session, ticket,
exporter, LOGIN proof/secret,
transport authentication flag, plaintext sidecar or public certificate cache
is persisted.

Native `lifecycle::network::NetworkAccount` generates seeds and ids using OS
randomness. It uses a dedicated 0700 CE no-backup subdirectory
`sigrelay-proto-network-v1` and namespace `[0x59;32]` (reference stays
`sigrelay-proto-v1`, `[0x58;32]`). The Android caller must provide the actual CE
no-backup root and AndroidKeystore provider; device qualification is pending.
Open requires the exact session/config/side association and never creates a key
or ciphertext. Directory and permanent lock creation follow the existing lease
mechanism. Network Store views retain that lease even if the account is dropped.
Reset takes the lifecycle and blob locks, validates every directory entry,
including both lock files, destroys the network key first, deletes only
`state.enc`/`state.next`, and preserves both lock inodes. Interrupted creation,
orphan aliases/temps, missing/corrupt keys and interrupted Reset fail closed
until explicit Reset. Neither network Open nor Reset touches reference data.
Reference and network authority encoders allocate the complete final plaintext
capacity before copying seeds; bundle allocations also reserve the AEAD tag.
Appending the Snapshots or tag cannot reallocate secret-bearing plaintext.
Transient buffers remain Zeroizing; reference bytes on disk remain unchanged.

All authority remains encrypted with messaging state in the no-backup bundle;
backup exclusions and AndroidKeystore limitations above continue to apply.

Additional opt-in verification (the existing tier registry is unchanged):

```sh
cargo test --locked --manifest-path core/Cargo.toml -p sigrelay-store --no-default-features --features proto-network
cargo test --locked --manifest-path client/native/Cargo.toml --lib --no-default-features --features proto-network
cargo test --locked --manifest-path core/Cargo.toml -p sigrelay-store --no-default-features --features proto-network -- --ignored
```

The last command runs the enclosing-bundle mutation/over-cap and exact aggregate
cap (including maximum wrapped-root overhead) Long tests as well
as the existing Snapshot corpus. Both registered default/PROTO store decoder
Long obligations still apply. These host tests do not qualify Android execution,
physical power loss, backup/restore or network messaging.
