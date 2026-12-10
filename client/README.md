# Native client execution

`native/` is the security-relevant execution host registered for cross-family review
by accepted prototype plan r2 (F16), U3/U3b. It is a separate Cargo workspace;
`core/` remains the five-crate wire/crypto/protocol/store/ffi workspace. The
[Flutter development app](../app/flutter/README.md) uses the native C ABI.

The native workspace includes TLS transport with the RFC 9266 exporter,
debug-only prototype executables, and protected file snapshots backed by Android
Keystore. Account provisioning is for synthetic development identities.
The synchronous emitter finishes each submission before returning; commands are
serialized by the owning directional client. No queue of superseded bytes escapes.
`Store::commit` must atomically save replay/logical state, payloads and time floor
before any cursor is published, and all pending bytes before first emission.

The [PROTO fixture README](native/fixtures/README.md) records the generation-2
workaround and the explicitly unsupported generation-1 path.
