# M1-005 — Implement backend coordination slice for milestone-1 messaging

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m1-005-backend-coordination-slice
- **Depends on:** M1-002, M1-003
- **Unblocks:** M1-006, M1-007, M1-008
- **Created:** 2026-04-16
- **Updated:** 2026-04-17

## Why This Task Exists
- Milestone 1 needs a backend-visible coordination path for two test accounts, explicit direct conversations, ciphertext envelopes, and intentionally small delivery state.
- The backend must support the vertical slice without becoming the owner of plaintext message content or client-side messaging semantics.

## Scope
- Implement the minimal backend schema/state/procedure path needed for Milestone 1 conversation creation and ciphertext message submission/routing.
- Support backend-assigned canonical message IDs on submit acknowledgment.
- Support the minimal backend-visible delivery state required by the milestone contract.
- Keep the implementation clearly inside `backend/spacetimedb/`.

## Out of Scope
- Plaintext message storage.
- Full Signal/session logic.
- Multi-device support.
- Groups, attachments, search, push notifications, or account recovery.
- Rewriting product semantics that belong in shared core.

## Last Confirmed Checkpoint
- `M1-002` defined the limited milestone-1 encrypted slice.
- `M1-003` defined the minimal conversation/message flow, backend-visible state, and canonical-ID expectation.
- `M1-004` provided the shared-core messaging models that this backend slice needed to match.
- The backend coordination slice has now been implemented inside `backend/spacetimedb/module/`.

## Mechanically Known Successful Actions
- Added `backend/spacetimedb/module/package.json` and `backend/spacetimedb/module/tsconfig.json` for a local TypeScript SpacetimeDB module package.
- Added `backend/spacetimedb/module/src/index.ts` with the milestone-1 backend schema and procedures.
- Updated `backend/spacetimedb/README.md` and `backend/spacetimedb/module/README.md` so the backend docs no longer describe this area as only a bootstrap skeleton.
- Updated this task file and `project/board.md` to reflect completion.

## Confirmed Completed Work
- Implemented a private `account` table for backend-visible account IDs used by the slice.
- Implemented a public `directConversation` table with canonical direct-conversation records keyed by a deterministic conversation ID built from the two sorted participant account IDs.
- Implemented a public `ciphertextEnvelope` table with:
  - auto-incrementing canonical backend `serverMessageId`
  - sender-side idempotency keying via `senderMessageKey`
  - ciphertext payload storage
  - structured encryption metadata entries
  - intentionally small backend-visible delivery state
- Implemented `ensureDirectConversation` as a procedure that creates or returns the canonical direct conversation and ensures the two account IDs exist in backend-visible state.
- Implemented `submitCiphertextEnvelope` as a procedure that validates the conversation participants, stores the ciphertext envelope, and returns the inserted row so downstream adapter work can acknowledge the backend-assigned canonical message ID.
- Implemented `markMessageReceivedLocally` as a procedure that lets only the addressed recipient advance backend-visible delivery state to `received_locally`.

## Implementation Intent
This task should establish the backend-visible coordination slice around:
- direct `ConversationRef` creation or lookup
- `CiphertextEnvelope` submission/storage/routing
- backend-assigned canonical message IDs
- minimal delivery state transitions

The backend may own:
- account IDs and non-sensitive account metadata needed by the slice
- direct conversation metadata
- ciphertext envelopes
- timestamps/routing/delivery metadata

The backend must not become the trusted owner of:
- plaintext message content
- private keys
- mature session/ratchet state
- device-local readable history

## Suggested Deliverables
- Backend data structures/schema for direct conversations and ciphertext envelopes.
- Minimal procedures/reducers/subscriptions for conversation creation and ciphertext message flow.
- Small docs updates inside `backend/spacetimedb/` if needed to explain the slice.
- Any non-sensitive tests or checks that are actually runnable in the current repo state.

## Implementation Notes
- The backend slice uses **procedures** rather than reducers for the three M1 entrypoints because the shared-core/adapter contract needs immediate acknowledgment objects for conversation creation and canonical backend message-ID assignment.
- Backend delivery state is intentionally narrow: `delivered_to_backend` and `received_locally`.
- Plaintext bodies, local readable history, keys, and Signal/session logic remain off the server.
- The adapter will need to translate SpacetimeDB row shapes into shared-core shapes, especially:
  - `serverMessageId` as `u64`/`bigint`
  - direct-conversation participant columns into the shared-core two-item participant list
  - tagged SpacetimeDB enum values into shared-core delivery-state values

## Verification
Actually run:
- `./node_modules/.bin/tsc -p tsconfig.json` from `backend/spacetimedb/module/`, using a temporary local `node_modules` symlink to the already-installed SpacetimeDB quickstart experiment dependencies on the same machine
- `git diff --check`

What this verifies:
- the new backend module TypeScript compiles against the locally available SpacetimeDB TypeScript package
- the edited files do not introduce whitespace/patch-format issues

What was not verified:
- `npm install` was not run inside `backend/spacetimedb/module/`
- `spacetime build`, local publish, reducer/procedure invocation, and live subscription behavior were not run for this new backend slice

## Honest Limits / Follow-Up
- This task stops at the backend module implementation and type-check level; it does not prove end-to-end runtime behavior yet.
- `M1-006` will need to confirm the exact adapter subscription/query shape over the public backend tables.
- Runtime publish/invocation validation remains for a later task or explicit validation pass.

## Relevant Files
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`
- `project/tasks/archive/m1-003-define-message-flow-contract.md`
- `backend/spacetimedb/`
- `docs/architecture.md`

## Review Notes
- The backend is a coordinator for this milestone, not the product brain.
- Keep the slice intentionally narrow and aligned with the contract.

## Completion Criteria
- The backend now contains the first real Milestone 1 coordination slice for direct conversations and ciphertext envelopes.
- Canonical backend message IDs and minimal delivery state are implemented.
- Validation claims in this task file are limited to the TypeScript check and `git diff --check` actually run.

## Handoff / Recovery Notes
- The canonical direct-conversation ID is deterministic: `dm:<sorted-account-a>:<sorted-account-b>`.
- The canonical backend message identifier is the auto-incrementing `ciphertextEnvelope.serverMessageId`.
- Sender retry/idempotency in this slice is keyed by `senderMessageKey = <senderAccountId>:<clientMessageId>`.
- If runtime behavior differs once `spacetime build/publish` is exercised, update the backend docs/task state with the observed SpacetimeDB-specific adjustments instead of broadening backend ownership.
