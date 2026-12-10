# sigRelay Architecture Summary

## Core System Shape
sigRelay is planned as a cross-platform messaging system with:
- Flutter as the phase-1 client UI layer
- a reusable shared core that owns product/domain logic
- a thin TypeScript adapter between the shared core and SpacetimeDB
- a SpacetimeDB backend for coordination and application-visible state

## High-Level Boundaries
### Backend should own
- account IDs and non-sensitive account metadata
- routing, delivery, and presence state
- conversation/group membership metadata
- published public key / prekey discovery material
- ciphertext envelopes and related delivery metadata

### Backend must not own as trusted plaintext/application state
- plaintext message content
- private keys
- session secrets / ratchet state
- security-critical Signal/session logic as authoritative backend logic

## Shared Core Responsibilities
The shared core should own:
- messaging domain models
- client-side coordination/business rules
- crypto/session boundaries
- local persistence contracts
- privacy/discoverability policy logic
- local readable-history behavior and recovery interfaces

## Adapter Responsibilities
The SpacetimeDB adapter exists as a **thin integration seam** between the shared core and SpacetimeDB.

The adapter may own:
- SpacetimeDB client/connection plumbing
- subscription/update plumbing
- reducer/procedure invocation plumbing
- translation between backend DTOs/events and core-facing interface structures

The adapter must **not** become the owner of:
- business rules
- messaging domain semantics
- privacy/discoverability policy logic
- crypto/session logic
- local history/storage logic

The adapter should remain a compatibility layer, not the product brain.

## UI Responsibilities
The Flutter layer should own:
- screens
- navigation
- widgets/presentation
- platform-specific UI behavior
- presentation adapters from core state to UI-facing structures

## Privacy Direction
- readable chat history should be device-local
- backend compromise should not reveal plaintext messages, private keys, or directly readable identifiers where avoidable
- the system should minimize plaintext-sensitive exposure while accepting unavoidable metadata such as timing/routing/delivery visibility
- raw phone numbers and raw email addresses should not become normal backend-readable account data; prefer app-native identifiers plus derived lookup/verification representations where feasible

See also: `docs/identifier-privacy-model.md`

## Current Account / Endpoint Continuity Seam
- `accountId` is the stable user/account identity seam for the current product slice.
- Signal-style protocol state still remains endpoint-scoped underneath that account identity because bootstrap material, one-time prekeys, and ratchet/session state are tied to one endpoint/private-state lineage at a time.
- Milestone 3 still uses **one current backend-visible endpoint per account**, not real multi-device fanout or sync.
- Republishing bootstrap material for the same endpoint preserves that endpoint/private-state continuity and refreshes the current public bootstrap material.
- Publishing a different endpoint for the same account replaces the previous backend current endpoint and its current one-time prekeys.
- That replacement preserves account continuity but **does not** transfer private session state. Old retained ciphertext addressed to the prior endpoint lineage may therefore become undecryptable after replacement.
- Current client-visible raw `endpointId` values are an M3 seam and a known privacy debt, not the intended long-term public addressing model.

## M7 Onboarding / Alias Contract
- M7 creates generated single-device accounts in-app instead of relying on configured/dev accounts.
- User-shared contact codes, links, and QR codes should carry opaque contact aliases rather than raw `accountId` values.
- Alias import remains local-only; alias resolution happens at send time and must preserve first-contact anti-enumeration by falling through to generic sink behavior for unknown, retired, unavailable, or private-denied targets.
- Reset local account is local-only and returns the install to first-run state without deleting or marking the backend account.
- Regenerate contact code creates a fresh default alias and retires the old alias without notifying holders of old links.

See `docs/m7-onboarding-identity-alias-reset-contract.md` for the normative M7 contract.

## Current Milestone Framing
- **Milestone 0:** bootstrap/setup/foundation
- **Milestone 1:** minimal vertical slice for encrypted 1-to-1 text messaging between two test accounts on single devices
- **Milestone 2:** first proper Signal-protocol milestone, replacing the Milestone 1 demo crypto path with a real Signal-style client-side protocol foundation while still allowing test accounts
- **Milestone 3:** durable private messaging foundation, adding real local persistence, bounded encrypted retention behavior, and broader account/device realism after the first proper protocol step
