# M5-007A — Replace validation request-envelope cipher with native crypto

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** coding agent via the development manager
- **Branch:** task/m5-007a-replace-validation-request-envelope-cipher-with-native-crypto
- **Depends on:** M5-006, M5-007
- **Unblocks:** M5-008
- **Created:** 2026-05-09
- **Updated:** 2026-05-09

## Goal
Replace the bounded M5 `ValidationRequestEnvelopeCipher` seam with real local request-envelope cryptography before M5 end-to-end validation.

M5-007 proved the request-flow/privacy shape, but the validation cipher is not production crypto. M5 must not close with encrypted first-contact requests still backed by a validation-only cipher, because that would create a new P0 deferred decision before feature work can resume.


## Crypto library selection decision — 2026-05-09

The project owner approved using an established non-libsignal Rust crypto library for request-envelope HPKE/X25519-style sealing if libsignal does not expose the right primitive for this separate request-inbox layer.

Chosen M5 path: Rust `hpke` crate `0.13.0` using standard HPKE base mode with `X25519HkdfSha256` KEM, `HkdfSha256` KDF, and `ChaCha20Poly1305` AEAD. The native bridge exposes only request-inbox semantics: create a local request-inbox key, seal to a published request seal target, and open with the locally persisted private key.

Rationale:
- The current libsignal Rust stack is appropriate for established-session/prekey flows, but not for a separate request-inbox sealing layer without reintroducing bootstrap/session lookup or fake prekey material. M5-007A therefore does not force request envelopes through libsignal prekey/session APIs.
- `hpke` implements RFC 9180 HPKE patterns over maintained RustCrypto primitives instead of project-local bespoke cryptography.
- `hpke 0.13.0` was available from crates.io, builds cleanly on the current native bridge, and pulls small, current RustCrypto AEAD dependencies (`chacha20poly1305`, `aead`, etc.) aligned with the Rust ecosystem used here.
- The construction gives independent per-envelope sealing and lets the backend store only opaque ciphertext fields. Request seal target token/key id are random/opaque derivatives of generated request-inbox material and do not encode endpoint IDs, device IDs, recipient policy, sink/real state, or libsignal bootstrap availability.

Alternatives rejected:
- Libsignal prekey/session APIs: rejected because request phase must not fetch direct-message bootstrap, publish fake bootstrap material, or create sender-visible bootstrap/prekey availability oracles.
- Ad-hoc X25519 + AEAD code: rejected because M5 must not invent primitives or assemble custom crypto when a standard HPKE implementation is available.
- Keeping `ValidationRequestEnvelopeCipher`: rejected for normal wiring; it remains quarantined as `TestOnlyValidationRequestEnvelopeCipher` for legacy demo/tests only and is no longer exported from `shared_core.dart`.

Validation evidence:
- Native tests cover request-inbox key generation, HPKE seal/open through FFI, wrong-key open rejection, and the existing libsignal bootstrap/session gates.
- App/shared-core tests cover request-phase sends not calling direct bootstrap, local Bob open/decrypt behavior, request thread previews, and repeated pre-acceptance request messages.
- Full gate results are recorded in the Validation section below.

## Scope
- Add native request-envelope seal/open support in the local crypto/protocol layer.
- Use a real asymmetric request-inbox construction for M5, preferably X25519-style KEM plus AEAD or the closest sound primitive already available through the Rust/native dependency stack.
- Generate and persist Bob's request-inbox private key locally.
- Publish only Bob's request-inbox public seal target/key id through the existing M5 request seal target path.
- Seal Alice request-phase messages locally against the returned `RequestSealTarget`.
- Open Bob-visible request envelopes locally using Bob's persisted request-inbox private key.
- Remove or quarantine `ValidationRequestEnvelopeCipher` so normal app wiring cannot accidentally keep using validation crypto.
- Preserve all M5-006/M5-007 non-enumeration constraints.

## Hard Requirements
- No libsignal prekey/bootstrap fetch for request phase.
- No fake libsignal bootstrap material.
- No server plaintext or server-side request-envelope decryption.
- Backend remains coordination/storage only for request ciphertext.
- Request seal target tokens/key ids must not expose raw endpoint IDs, device IDs, sink/real class, block/delete/request-policy state, or libsignal bootstrap availability.
- Existing sink target behavior remains sender+target+epoch scoped with no globally reused sink target and no per-miss key generation path.
- The app/client path for request-phase sends must not call `resolveDirectMessageBootstrap`.
- Multiple encrypted pre-acceptance messages remain supported in one Bob-visible request thread.

## Out of Scope
- Full multi-device request-inbox fanout.
- Key transparency / public auditable request-inbox key directory.
- Polished key verification UX for pre-relationship request-inbox keys.
- Production abuse/moderation beyond existing M5 sender-scoped limits.

## Validation
- [x] Native bridge: `cd native/libsignal_bridge && cargo fmt && cargo test`
  - 8 native tests passed, including request-envelope FFI seal/open and wrong-key rejection.
- [x] Backend: `cd backend/spacetimedb/module && npm test && npm run typecheck && npm run build`
  - 28 backend tests passed; typecheck passed; SpacetimeDB build passed.
- [x] Shared-core: `cd packages/shared_core && dart test`
  - 20 shared-core tests passed.
- [x] App: `cd apps/flutter_app && flutter analyze && flutter test`
  - Analyze passed with no issues; 35 Flutter tests passed.
- [x] `git diff --check`

## Completion Criteria
- Normal request-phase app/shared-core wiring uses real native/local request-envelope crypto, not `ValidationRequestEnvelopeCipher`.
- Bob's request-inbox private key is generated, persisted, and used locally for open/decrypt.
- Alice can seal request-phase envelopes to Bob's published request-inbox public key.
- Tests fail if request-phase sends call direct libsignal bootstrap.
- Tests prove Bob can open/decrypt request envelopes locally with the real request-inbox key path.
- M5-008 dependency is satisfied.

## Notes
- If upstream libsignal Rust does not expose a suitable HPKE helper directly, use a well-reviewed Rust crypto crate rather than inventing primitives.
- Keep the API named around request-inbox/request-envelope semantics; do not expose raw endpoint/device terminology on app-facing request DTOs.


## Completion checkpoint — 2026-05-09

Crypto choice:
- Chose Rust `hpke` crate `0.13.0` with `X25519HkdfSha256`, `HkdfSha256`, and `ChaCha20Poly1305` for RFC 9180 HPKE-style request-envelope sealing.
- `cargo info hpke` showed `0.13.0` as the current stable release, with only `0.14.0-pre.2` newer, MIT/Apache-2.0 licensing, docs.rs documentation, and repository `https://github.com/rozbb/rust-hpke`.
- Rejected libsignal prekey/session APIs for request envelopes because they are the wrong abstraction and would risk reintroducing bootstrap/session-state oracles.
- Rejected local bespoke crypto; native implementation uses standard HPKE primitives through the reviewed crate.

Implemented:
- Added native request-envelope key generation, seal, and open support.
- Request-inbox private key material is generated and persisted inside local protocol state.
- App protocol initialization publishes only public request-inbox seal target material.
- Alice request-phase sends seal locally through the native bridge.
- Bob opens/decrypts Bob-visible request envelopes locally through the native bridge.
- Removed the exported shared-core validation cipher and kept only a clearly named test/demo-only validation helper for local/demo tests.
- Added native/shared-core/app tests for request-envelope seal/open, wrong-key rejection, runtime FFI mapping, and no direct bootstrap use during request-phase sends.

Validation passed under manager verification:
- `cd native/libsignal_bridge && cargo fmt --check && cargo test`
- `cd backend/spacetimedb/module && npm test && npm run typecheck && npm run build`
- `cd packages/shared_core && dart test`
- `cd apps/flutter_app && flutter analyze && flutter test`
- `git diff --check`
