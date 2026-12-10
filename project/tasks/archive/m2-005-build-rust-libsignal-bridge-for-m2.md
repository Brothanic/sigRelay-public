# M2-005 — Build Rust libsignal bridge for M2

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager
- **Branch:** task/m2-005-rust-libsignal-bridge
- **Depends on:** M2-002, M2-004
- **Unblocks:** M2-006, M2-008
- **Created:** 2026-04-24
- **Updated:** 2026-04-26

## Why This Task Exists
- The chosen M2 path requires sigRelay to own the client-side native bridge boundary against upstream libsignal Rust crates.
- This task exists to implement the first minimal Rust bridge that satisfies the M2 protocol-engine contract without dragging shared core into upstream crate details.

## Scope
- Create the sigRelay-owned Rust bridge surface for the M2 slice.
- Wrap the upstream libsignal Rust crates needed for:
  - identity creation/loading
  - signed prekey and one-time prekey generation
  - bootstrap bundle ingestion
  - session establishment
  - outbound encryption
  - inbound decryption
  - session/state load-save boundaries required by M2
- Keep bridge types narrow and intentionally shaped for the shared-core contract.

## Out of Scope
- Full Flutter app integration and packaging.
- Backend bootstrap API implementation.
- Trust UX.
- Multi-device semantics beyond the M2 single-device slice.

## Current Plan
1. Use `M2-004` as the contract.
2. Build the narrow Rust surface over upstream libsignal crates.
3. Keep sensitive implementation details and upstream record types behind the bridge boundary.

## Last Confirmed Checkpoint
- M2 is explicitly not using `libsignal_dart` as the primary path.
- The preferred primary path is a sigRelay-owned Rust bridge over upstream libsignal Rust crates.
- A new standalone crate exists at `native/libsignal_bridge/` with sigRelay-owned Rust DTOs, trust-hook traits, opaque state boundaries, and a production engine that now implements the first real upstream-backed slice.
- The production `LibsignalBridgeEngine` pins official `signalapp/libsignal` tag `v0.92.2` and uses upstream `libsignal-protocol` to generate identity, signed-prekey, Kyber-prekey, and one-time-prekey material.
- The deterministic harness tests still exercise bootstrap/encrypt/decrypt/restore/trust-rejection contract flow without claiming real libsignal cryptography for message flow yet.
- Local `cargo`/`rustc` are available (`1.95.0` via Homebrew), and official upstream crate resolution now succeeds.

## Questions This Task Must Answer
- What exact Rust API surface should be exposed to the Dart/app side?
- How should engine-owned state be serialized and restored safely?
- What minimum bridge-side tests are needed before Flutter integration starts?

## Suggested Starting Direction
- Start with the smallest bridge that can honestly support the M2 direct-message bootstrap and message path.
- Avoid inventing a generic crypto platform when the actual need is a narrow M2 protocol engine.
- Treat testing as part of the bridge design, not cleanup work for later.

## Required testing expectations
This task should include enough verification to make the custom bridge believable.

Minimum expected test categories:

1. **Bridge-level operation tests**
   - create/load local identity state
   - generate publication payloads
   - process remote bootstrap bundle
   - encrypt outbound direct message
   - decrypt inbound direct message

2. **Cross-party protocol tests**
   - Alice/Bob-style local test identities
   - session bootstrap from remote public bundle
   - first encrypted message succeeds
   - reply and follow-up session messages succeed

3. **Persistence/state continuity tests**
   - updated opaque state can be serialized and restored
   - restored state can continue encrypt/decrypt flow without re-bootstrap

4. **Trust-hook behavior tests**
   - trust acceptance path works explicitly
   - trust rejection or identity-change path returns an explicit result and does not get silently swallowed

5. **Boundary tests**
   - bridge outputs sigRelay-facing DTOs / opaque blobs rather than leaking upstream types upward
   - no hidden singleton/global engine instance is required for normal correctness tests

These tests do not replace later full-stack validation, but they are the minimum proof that the bridge itself is not built on wishful thinking.

## Exact Next Step
- Completed for M2-005. Next downstream task is M2-006/M2-007 integration: wire the Rust bridge into Flutter/platform loading and backend bootstrap/public-material coordination.

## Relevant Files
- `docs/architecture.md`
- `project/tasks/m2-002-define-m2-protocol-contract.md`
- `project/tasks/m2-004-define-protocol-engine-interface-and-state-contract.md`
- `project/tasks/m2-005-build-rust-libsignal-bridge-for-m2.md`

## Completion Criteria
- A sigRelay-owned Rust bridge exists for the required M2 protocol-engine operations.
- The bridge does not leak upstream libsignal types into shared core.
- Bridge-level tests cover the intended bootstrap/encrypt/decrypt/state-restoration slice.
- Cross-party, persistence, and trust-hook behavior tests make the bridge credible before Flutter/platform integration proceeds.

## Current Implementation Notes
- Added `native/libsignal_bridge/Cargo.toml` and `native/libsignal_bridge/src/` as the first sigRelay-owned Rust bridge crate scaffold.
- The Rust surface mirrors the shared-core M2 contract at the use-case level:
  - local identity creation request/result
  - publication bundle request/result, including signed-prekey, Kyber-prekey, and one-time-prekey material
  - remote bootstrap bundle DTO, including signed-prekey, Kyber-prekey, and optional one-time-prekey material
  - establish/encrypt/decrypt request/result DTOs
  - trust-hook request shape
  - opaque serialized engine-state container
- `LibsignalBridgeEngine` now implements the M2 bridge operations with real upstream-backed libsignal APIs.
  - It generates an upstream `IdentityKeyPair`, signed prekey, Kyber prekey, and one-time prekey records via official `signalapp/libsignal`.
  - It establishes sessions via upstream `process_prekey_bundle`.
  - It encrypts first outbound prekey messages and follow-up session messages via upstream `message_encrypt`.
  - It decrypts inbound prekey/session messages via upstream `message_decrypt_prekey` and `message_decrypt_signal`.
  - It persists upstream identity, prekey, Kyber, session, and trusted-identity state only inside the sigRelay opaque engine-state container and exposes only sigRelay DTOs upward.
- Added Rust-side seam tests using a deterministic harness engine to prove:
  - Alice/Bob bootstrap flow shape
  - first outbound prekey-style message
  - reply/follow-up session-style messages
  - opaque state serialize/restore continuation
  - explicit trust rejection on identity change

## Blockers / Constraints Found
- **Resolved dependency-resolution blocker:** this shell previously could not resolve `github.com` or `crates.io`, but resolution now succeeds and the official git dependency is pinned.
  - historical failed command: `git ls-remote --tags https://github.com/signalapp/libsignal.git | tail -n 10` once returned `Could not resolve host: github.com`
  - follow-up validation: the same command now resolves and confirms tag `v0.92.2`
  - historical failed command: `cargo search libsignal-protocol --limit 5` once returned `Could not resolve host: crates.io`
  - follow-up validation: Cargo resolved the official git dependency and its crates.io transitive dependencies successfully
- **Official upstream target confirmed from repo inspection:** `signalapp/libsignal` currently publishes release `v0.92.2` (2026-04-16), with workspace crate names `libsignal-protocol`, `libsignal-core`, and `signal-crypto`; `rust/protocol/Cargo.toml` currently reports `libsignal-protocol` version `0.1.0`, `edition = "2024"`, and `rust-version = "1.85"`.
- **Local-cache constraint:** the only locally cached `libsignal-protocol` crate is the unaffiliated crates.io wrapper by Michael Bryan around `libsignal-protocol-c`, which is explicitly not the chosen production path for sigRelay.
- **Implementation consequence:** the bridge now has a real identity/publication slice; the remaining honest gap is upstream session-store/message integration, not dependency resolution.
- **Resolved contract adjustment:** official `signalapp/libsignal` `PreKeyBundle::new` for this tag requires Kyber prekey id/public key/signature material. The M2/shared-core and Rust bridge DTOs now carry those fields explicitly rather than hiding them in an opaque blob.

## Validation
- Ran `cargo fmt && cargo test --offline` successfully in `native/libsignal_bridge/`; 4 Rust tests pass, including real upstream Alice/Bob session bootstrap, encrypt/decrypt, reply, and restore continuity.
- Ran `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format lib/src/protocol/models.dart test/protocol_contract_test.dart && /opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart test` in `packages/shared_core`; all 10 Dart tests pass.
- Added and validated official upstream git dependency pin: `libsignal-protocol = { git = "https://github.com/signalapp/libsignal.git", tag = "v0.92.2" }`.
- Cargo resolved official companion crates `libsignal-core` and `signal-crypto` from the same upstream tag via the upstream workspace.

## 2026-04-26 Checkpoint
- Re-verified the required repo/task context and the current bridge scaffold.
- Confirmed local Rust tooling availability:
  - `cargo 1.95.0 (f2d3ce0bd 2026-03-21)`
  - `rustc 1.95.0 (59807616e 2026-04-14)`
- Confirmed the official upstream target from `signalapp/libsignal` repo files:
  - release inspected: `v0.92.2` published 2026-04-16
  - relevant workspace crates: `libsignal-protocol`, `libsignal-core`, `signal-crypto`
  - `libsignal-protocol` metadata in upstream repo: version `0.1.0`, edition `2024`, rust-version `1.85`
- Confirmed the transient environment blocker that existed earlier in the day:
  - `git ls-remote` against `signalapp/libsignal` temporarily failed because `github.com` could not be resolved
  - `cargo search` temporarily failed because `crates.io` could not be resolved
  - this blocker is now resolved; see the implementation checkpoint below
- Confirmed the local cache is not a valid escape hatch:
  - `~/.cargo/registry/src/.../libsignal-protocol-0.1.0` exists locally
  - its manifest identifies it as Michael Bryan's high-level wrapper around `libsignal-protocol-c`, not the official Signal upstream crate path
- Updated `native/libsignal_bridge/README.md` so the official upstream target and the exact blocker are recorded near the code.

## 2026-04-26 Implementation Checkpoint
- Network/DNS resolution recovered during the follow-up pass; `git ls-remote` confirmed official tag `v0.92.2`.
- Added `Cargo.lock` and pinned official upstream `libsignal-protocol` from `signalapp/libsignal` tag `v0.92.2`.
- Replaced the all-placeholder production engine for the first slice:
  - `create_local_identity` now generates a real upstream `IdentityKeyPair`.
  - `build_publication_bundle` now generates real upstream signed prekey and one-time prekey records, signs the signed prekey with the identity private key, and returns sigRelay DTO publication material.
  - opaque engine state now stores serialized upstream identity/prekey records behind a sigRelay-owned binary envelope.
- Added production-engine test coverage for identity/publication material.
- Validation: `cargo fmt && cargo test` passes with 3 tests.

## 2026-04-26 Kyber DTO Checkpoint
- Added explicit Kyber prekey material to shared-core Dart protocol DTOs and Rust bridge DTOs:
  - `kyberPrekeyId` / `kyber_prekey_id`
  - `kyberPrekeyPublicKey` / `kyber_prekey_public_key`
  - `kyberPrekeySignature` / `kyber_prekey_signature`
- Added `KyberPrekeyPublication` to publication bundles and remote bootstrap bundles.
- Updated `BuildProtocolPublicationRequest` to accept `kyberPrekeyId`/`kyber_prekey_id`.
- Updated `LibsignalBridgeEngine::build_publication_bundle` to generate a real upstream `KyberPreKeyRecord` using `kem::KeyType::Kyber1024`, sign it with the identity private key, expose its public material through sigRelay DTOs, and persist its serialized upstream record inside opaque bridge state.
- Bumped Rust bridge opaque state schema from `1` to `2` because the internal state envelope now includes Kyber prekey records.
- Validation:
  - `cargo fmt && cargo test` in `native/libsignal_bridge/`: 3 tests passed.
  - `dart format lib/src/protocol/models.dart test/protocol_contract_test.dart && dart test` in `packages/shared_core/`: 10 tests passed.
- Next step remains upstream-backed session establishment and message encrypt/decrypt using the now-complete bootstrap DTO shape.

## 2026-04-26 Session Flow Checkpoint
- Implemented the next real upstream-backed bridge slice in `native/libsignal_bridge/`:
  - `establish_session` now restores a sigRelay-owned persisted store snapshot, builds an official upstream `PreKeyBundle`, and calls `process_prekey_bundle`.
  - `encrypt_message` now uses upstream `message_encrypt`, including first-send prekey wrapping and subsequent session-message flow.
  - `decrypt_message` now parses incoming prekey/session ciphertext and routes through upstream `message_decrypt_prekey` or `message_decrypt_signal`.
  - updated upstream session, trusted-identity, one-time prekey, signed prekey, Kyber prekey, and Kyber-base-key-usage state is reserialized into the sigRelay opaque engine-state blob after each operation.
- Preserved the sigRelay DTO boundary:
  - no upstream libsignal types were exposed to `shared_core`
  - shared-core and Rust DTOs gained only one new explicit public field: `registrationId` / `registration_id`, because upstream `PreKeyBundle::new` requires a real registration id
- Preserved explicit trust-hook semantics:
  - the bridge mediates upstream identity-store trust callbacks through `ProtocolIdentityTrustDecider`
  - first-use / identity-change approval remains explicit for bootstrap and decrypt, rather than silently inheriting upstream in-memory TOFU behavior
- Internal address mapping for the current M2 single-device slice is deterministic and documented in code:
  - the bridge encodes sigRelay account+endpoint handles into the internal `ProtocolAddress` name
  - the bridge uses a fixed internal libsignal device id for this single-device milestone slice
- Bumped opaque engine-state schema from `2` to `3` because persisted state now includes registration id, sessions, trusted identities, and Kyber base-key usage metadata.
- Added/updated Rust tests to exercise real upstream Alice/Bob flow:
  - identity creation
  - publication bundle generation
  - session establishment from bootstrap bundle
  - first outbound prekey message
  - inbound decrypt
  - reply/session-message decrypt
  - opaque state restore continuity
- Validation:
  - `cargo fmt && cargo test --offline` in `native/libsignal_bridge/`: 4 tests passed
  - `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart format lib/src/protocol/models.dart test/protocol_contract_test.dart` in `packages/shared_core/`: formatted cleanly
  - `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart test` in `packages/shared_core/`: 10 tests passed
- Environment note:
  - plain `dart` remained blocked in this sandbox because it tried to update Flutter engine cache files under `/opt/homebrew/share/flutter/bin/cache/`; using the direct Dart SDK binary avoided that unrelated tooling write attempt

## 2026-04-26 Completion Checkpoint
- Marked M2-005 done after manager-side review confirmed the bridge satisfies the written completion criteria:
  - sigRelay-owned Rust bridge crate exists at `native/libsignal_bridge/`
  - official upstream `signalapp/libsignal` dependency is pinned at `v0.92.2`
  - identity, signed prekey, Kyber prekey, and one-time prekey publication use upstream records/APIs
  - session establishment uses upstream `process_prekey_bundle`
  - outbound encryption uses upstream `message_encrypt`
  - inbound decrypt routes prekey/session messages through upstream `message_decrypt_prekey` / `message_decrypt_signal`
  - opaque bridge state persists identity, registration id, prekeys, sessions, trusted identities, and Kyber base-key usage metadata
  - shared-core and Rust public surfaces remain sigRelay-owned DTOs; upstream libsignal types remain behind the bridge boundary
  - trust decisions remain explicit through `ProtocolIdentityTrustDecider`
- Validation at completion:
  - `cargo fmt && cargo test --offline` in `native/libsignal_bridge/`: 4 tests passed
  - direct Dart SDK `format && test` in `packages/shared_core/`: 10 tests passed
- Known follow-up is integration, not bridge completion: M2-006 should wire native loading into Flutter/platforms, and M2-007 should coordinate backend bootstrap/prekey publication.
