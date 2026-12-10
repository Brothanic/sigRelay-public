# M2-004 — Define protocol-engine interface and state contract

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m2-004-define-protocol-engine-interface
- **Depends on:** M2-002
- **Unblocks:** M2-005, M2-006, M2-007, M2-008
- **Created:** 2026-04-24
- **Updated:** 2026-04-25

## Why This Task Exists
- M2 now has a chosen implementation direction: a sigRelay-owned Rust bridge over upstream libsignal Rust crates.
- Before implementation starts, sigRelay needs an explicit protocol-engine contract in shared core so the bridge does not become the accidental architecture.
- This task exists to define the exact shared-core-facing protocol surface, state boundaries, and persistence hooks for the M2 slice.

## Scope
- Define the shared-core `ProtocolEngine`-style interface for the M2 slice.
- Define the minimum engine-owned inputs/outputs for:
  - local identity creation/loading
  - signed prekey and one-time prekey generation/publication payloads
  - bootstrap bundle ingestion
  - session establishment
  - outbound encryption
  - inbound decryption
  - protocol-state persistence
  - identity-trust decision hooks
- Define which data stays engine-private versus which data crosses into shared-core models.

## Out of Scope
- Implementing the Rust bridge.
- Wiring Flutter platform packaging.
- Backend schema/reducer implementation.
- Full trust UX or safety-number UX.

## Current Plan
1. Re-read `M2-002` and architecture docs.
2. Define the narrow shared-core-facing protocol-engine contract.
3. Make the persistence/state boundaries explicit enough for downstream tasks to implement honestly.

## Last Confirmed Checkpoint
- `packages/shared_core/` now contains a sigRelay-owned M2 protocol-engine contract as Dart DTOs and ports only.
- The shared-core seam now uses opaque endpoint handles rather than exposing concrete libsignal device IDs as product/backend-facing concepts.
- The contract keeps upstream libsignal types out of shared core and treats protocol-internal records as opaque engine-owned state bytes.
- Trust decisions are explicit through a shared-core `ProtocolIdentityTrustDecider` hook used during bootstrap and inbound decrypt flows.

## Questions This Task Must Answer
- What exact interface should shared core depend on?
- Which protocol records/state blobs are opaque engine-owned data versus shared-core-visible models?
- Where do identity-trust decisions enter the flow?
- What persistence hooks are required for session continuity across app restarts?
- Which data structures should be sigRelay-owned DTOs versus engine-private serialized blobs?

## Draft contract shape to tighten
The intended M2 contract should likely include sigRelay-owned models or equivalents for:

### 1. Local engine identity state
A persistent local state object that is engine-owned but storable by sigRelay, containing at least:
- local registration/account-device protocol identity state
- private identity material
- signed prekey private/public material as needed locally
- one-time prekey private/public material as needed locally
- engine-private serialized session records
- trust/identity tracking state needed by the engine

Shared core should treat most of this as opaque engine-owned state, even if storage is app-controlled.

### 2. Publication payloads
A result shape for publishing local bootstrap material to the backend, containing at least:
- local opaque `endpointId`
- local public identity key
- signed prekey public material
- signed prekey signature
- one-time prekey public entries for upload

### 3. Remote bootstrap bundle model
A sigRelay-owned DTO matching the backend bundle, containing:
- remote `accountId`
- remote opaque `endpointId`
- remote public identity key
- remote signed prekey
- remote signed prekey signature
- remote one-time prekey if available
- remote `prekeyId` if present

### 4. Outbound encryption result
A result shape for shared core/backend submission, containing at least:
- ciphertext bytes/payload
- protocol message kind (`prekey` vs `session`, or equivalent)
- referenced one-time prekey identifier if needed for send-time consumption
- updated opaque engine state after encryption

### 5. Inbound decryption result
A result shape containing at least:
- decrypted plaintext payload
- remote account/endpoint identity information already known from the envelope/context
- updated opaque engine state after decryption
- any trust/identity-change signal the app may need to surface later

### 6. Trust hook contract
An explicit hook where shared core/app policy can answer questions equivalent to:
- is this remote identity acceptable for first use?
- is this remote identity still acceptable after change/rotation?

M2 does not need polished UX here, but it does need the architectural entry point.

## Suggested Starting Direction
- Keep the interface narrow and use-case oriented.
- Prefer opaque engine-state blobs over leaking upstream libsignal record types into shared core.
- Make trust-policy hooks explicit even if M2 does not ship polished trust UX.
- Favor sigRelay-owned DTOs for bundle/envelope-facing data and opaque blobs for engine-internal state.
- Define the interface with testing in mind, so bridge correctness, state continuity, and trust-hook behavior can be verified without reverse-engineering the seam later.

## Testing expectations this task should enable
The contract should be specific enough that downstream work can implement at least the following test categories cleanly:

1. **Bridge contract tests**
   - each engine operation accepts sigRelay-owned DTOs plus opaque state
   - each operation returns the expected app-facing result plus updated opaque state
   - no raw upstream libsignal types need to leak into shared core tests

2. **Cross-party protocol tests**
   - local Alice/Bob-style session bootstrap
   - first outbound prekey-style message
   - reply and follow-up session messages

3. **Persistence/reload tests**
   - state saved after bootstrap/encrypt/decrypt can be reloaded
   - messaging can continue after restoring opaque engine state

4. **Trust-hook tests**
   - first-use identity acceptance path is explicit
   - identity change/rejection path has an explicit contract outcome

The interface should not force testing through hidden global engine instances or platform-only runtime state.

## Exact Next Step
- `M2-005`: implement the Rust bridge against this shared-core seam without widening the contract or leaking upstream libsignal crate types.

## Relevant Files
- `docs/architecture.md`
- `project/tasks/m2-002-define-m2-protocol-contract.md`
- `project/tasks/m2-004-define-protocol-engine-interface-and-state-contract.md`

## Completion Criteria
- Shared core has a clearly defined protocol-engine contract.
- The contract distinguishes sigRelay-owned DTOs from opaque engine-owned state.
- Trust-hook placement is explicit even without full trust UX.
- The seam is testable through bridge contract, cross-party, persistence, and trust-hook test categories.
- Downstream Rust-bridge, Flutter wiring, backend, and validation tasks can target this seam directly.

## What Changed
- Added `packages/shared_core/lib/src/protocol/models.dart` with sigRelay-owned DTOs for:
  - local protocol identity state with an opaque endpoint handle
  - publication payloads
  - remote bootstrap bundles keyed by opaque endpoint handle
  - establish-session, encrypt, and decrypt requests/results
  - opaque engine-state persistence
  - trust events and trust-rejection exception shape
- Added `packages/shared_core/lib/src/protocol/ports.dart` with:
  - `ProtocolEngine`
  - `ProtocolStateStore`
  - `ProtocolIdentityTrustDecider`
- Exported the new protocol module from `packages/shared_core/lib/shared_core.dart`.
- Updated the package README/boundaries notes so the shared-core surface now reflects the M2 seam.
- Added focused package tests that exercise the contract with a fake engine and verify trust rejection and bootstrap-bundle validation.

## Contract Decisions Captured In Code
- Shared core owns DTOs and interface shapes, not upstream libsignal record types.
- Local protocol state crosses the seam only as sigRelay-owned account/endpoint metadata plus `OpaqueProtocolEngineState`.
- Publication payloads and remote bootstrap bundles are explicit backend-facing DTOs rather than bridge-private blobs.
- Trust policy enters through a decider hook on session establishment and inbound decrypt, which are the two places M2 most directly needs remote identity evaluation.
- Encrypt/decrypt/session operations always return updated local identity state so downstream layers can persist state after every protocol mutation.

## Validation
- Attempted package validation with the default `dart` shim, but the environment tried to write Flutter cache state outside the writable sandbox and failed.
- Resolved package dependencies offline from `packages/shared_core/` with:
  - `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart pub get --offline`
- Ran package validation successfully from `packages/shared_core/` with the direct SDK binary:
  - `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart analyze`
  - `/opt/homebrew/share/flutter/bin/cache/dart-sdk/bin/dart test`
- The contract tests are structural seam tests only; they do not validate real libsignal behavior, which remains for `M2-005` and later M2 validation work.
