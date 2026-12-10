# M1-006 — Implement SpacetimeDB adapter path for milestone-1 messaging

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m1-006-adapter-message-path
- **Depends on:** M1-002, M1-003
- **Unblocks:** M1-007, M1-008
- **Created:** 2026-04-16
- **Updated:** 2026-04-17

## Why This Task Exists
- Milestone 1 needs the adapter seam that translates between shared-core intents/state and SpacetimeDB backend interactions.
- The adapter must make the vertical slice real without becoming the owner of messaging semantics, encryption policy, or readable-history logic.

## Scope
- Implement the adapter path for direct-conversation creation, ciphertext message submission, backend acknowledgment handling, and backend subscription/update translation.
- Keep the implementation clearly inside `packages/spacetimedb_adapter/`.
- Preserve the adapter as plumbing/translation rather than product logic.

## Out of Scope
- Shared-core business-rule ownership.
- Backend schema ownership.
- Flutter presentation logic.
- Full protocol/session design.

## Current Plan
1. Use `M1-002` and `M1-003` as the contract baseline.
2. Build the thinnest adapter path that satisfies the milestone flow.
3. Keep translation and transport separate from domain logic.

## Last Confirmed Checkpoint
- `M1-002` defined the milestone-1 encrypted slice.
- `M1-003` defined the adapter seam responsibilities and the send/receive/restart flow.
- `M1-004` implemented the shared-core messaging models, coordinator, and transport boundary the adapter must satisfy.
- `M1-005` implemented the initial backend coordination slice and documented the backend row/procedure shapes the adapter must translate.
- `packages/spacetimedb_adapter/` now contains a real M1 adapter seam built around a minimal client contract and explicit backend/core translation helpers.

## Mechanically Known Successful Actions
- Created this task file.
- Added `M1-006` to `project/board.md` as a real downstream implementation task derived from the completed redev outputs.
- Replaced the placeholder adapter with a narrow milestone-1 transport/translation implementation in `packages/spacetimedb_adapter/src/index.ts`.
- Added adapter-local tests in `packages/spacetimedb_adapter/test/index.test.ts`.
- Updated directly affected adapter docs in `packages/spacetimedb_adapter/README.md` and `packages/spacetimedb_adapter/docs/spacetimedb-notes.md`.

## Confirmed Completed Work
- This task is now tracked.
- The upstream shared-core and backend slices it depends on are now available for adapter alignment.
- Implemented a minimal `SpacetimeDbMessagingClient` contract so the adapter does not fake a generated SDK that does not yet exist in-repo.
- Implemented direct-conversation create-or-get plumbing and translation from backend `directConversation` rows into shared-core-facing conversation refs.
- Implemented ciphertext-envelope submission plumbing with explicit metadata-entry conversion, timestamp conversion, backend `u64`/`bigint` canonical message ID conversion, and backend delivery-state mapping.
- Implemented narrow incoming ciphertext-envelope subscription/update translation for `initial`, `insert`, `update`, and `delete` backend changes.
- Added optional recipient-side `markMessageReceivedLocally` plumbing on the adapter client contract without moving any business rules into the adapter.

## Implementation Intent
This task should establish the adapter path around:
- conversation creation or retrieval requests
- ciphertext envelope submission
- backend acknowledgment and canonical message ID propagation
- subscription/update translation back into shared-core-facing structures

The adapter should own:
- connection plumbing
- procedure/subscription invocation plumbing
- DTO/event translation
- error/result translation between backend-facing and shared-core-facing shapes

The adapter must not own:
- canonical messaging business rules
- plaintext readable history
- encryption policy
- conversation semantics

## Suggested Deliverables
- Adapter-facing interfaces/types needed for the milestone-1 flow.
- Conversation creation and message submission plumbing.
- Subscription/update plumbing for backend-visible message events.
- Small docs updates inside `packages/spacetimedb_adapter/` if needed.
- Any non-sensitive tests/checks that are actually runnable in the current repo state.

## Uncertain / Pending Work
- Wiring this TypeScript adapter into a concrete runtime bridge that `shared_core` can call is still future work outside this task's package-local scope.
- A real generated SpacetimeDB client is still not present in-repo; the adapter currently depends on the minimal client contract added in this task.

## Exact Next Step
- Hand the completed adapter seam to downstream integration work, especially `M1-007`, which can now depend on a concrete conversation/send/receive transport layer contract.

## Blockers / Questions
- No blocker for closing this task.
- Package-local `tsc` verification could not be completed in the current repo state because TypeScript is not installed locally and both `npm exec -- tsc --noEmit -p tsconfig.json` and `npx tsc --noEmit -p tsconfig.json` failed immediately with `SecItemCopyMatching failed -50` on this machine.

## Relevant Files
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`
- `project/tasks/archive/m1-003-define-message-flow-contract.md`
- `packages/spacetimedb_adapter/`
- `docs/architecture.md`

## Review Notes
- The adapter is a seam. If it starts acting like the application brain, something has gone wrong.
- The implementation stayed package-local and translation-focused; it does not own plaintext history, encryption policy, or conversation semantics.

## Completion Criteria
- The adapter can carry the milestone-1 conversation/message path between shared core and backend.
- Ownership boundaries remain aligned with the written contract.
- Validation claims stay limited to what was actually implemented and checked.

## Handoff / Recovery Notes
- This task was recreated from completed redev outputs, not speculative planning.
- If backend or shared-core work reveals a contract mismatch, update the contract explicitly instead of improvising in the adapter.
- Verification actually run:
  - `node --test test/**/*.test.ts` in `packages/spacetimedb_adapter/` — passed
- Verification attempted but blocked by local tool state:
  - `npm exec -- tsc --noEmit -p tsconfig.json` — failed with `SecItemCopyMatching failed -50`
  - `npx tsc --noEmit -p tsconfig.json` — failed with `SecItemCopyMatching failed -50`
