# M1-003 — Define milestone-1 message flow contract across core, backend, and adapter

## Metadata
- **Status:** done
- **Autonomy Class:** 2
- **Owner:** development manager
- **Branch:** task/m1-003-define-message-flow-contract
- **Depends on:** M1-002
- **Unblocks:** M1-004, M1-005, M1-006, M1-007, M1-008
- **Created:** 2026-04-16
- **Updated:** 2026-04-16

## Why This Task Exists
- The first implementation tasks need a shared contract for how conversations, ciphertext messages, delivery state, and local readable history flow across the shared core, backend, and adapter.

## Scope
- Define the milestone-1 conversation/message objects and flow boundaries.
- Define what state is backend-visible versus device-local.
- Define the integration seam between shared core and SpacetimeDB adapter.

## Out of Scope
- Full protocol design.
- UI implementation.
- Broad architecture redesign.

## Current Plan
1. Use the M1-002 contract as the security/acceptance boundary.
2. Define the minimum message and conversation flow needed for Milestone 1.
3. Translate that into handoff-ready implementation tasks.

## Last Confirmed Checkpoint
- M1-002 is complete and Milestone 1 is now explicitly defined as a limited, architecture-validating encrypted messaging slice.
- Work on the concrete message-flow contract has now started on branch `task/m1-003-define-message-flow-contract`.

## Mechanically Known Successful Actions
- Created this task file.
- Switched to branch `task/m1-003-define-message-flow-contract`.
- Re-read `docs/architecture.md` and `project/tasks/archive/m1-002-define-encrypted-slice-contract.md` before defining the flow contract.
- Marked `M1-003` as `in-progress` in `project/board.md`.

## Confirmed Completed Work
- This task is now tracked.
- The upstream milestone-1 contract from `M1-002` is available and in force.
- Initial message-flow contract draft is now captured in this task file.
- The M1 decisions for explicit conversation creation and backend-assigned canonical message IDs have been folded into the contract.

## Milestone-1 Message Flow Contract

### Purpose of the Slice
The milestone-1 flow exists to validate the architecture with the smallest honest encrypted 1-to-1 messaging path between two single-device test accounts.

It must prove:
- the shared core can own messaging logic
- the backend can coordinate delivery without owning plaintext
- the adapter can remain a thin seam
- readable history can remain device-local

It must **not** silently become a full protocol/session design.

### Actors
- **Sender client**: Flutter UI + shared core on device A
- **Recipient client**: Flutter UI + shared core on device B
- **Shared core**: owns message-domain logic, encryption/decryption boundary, send/receive coordination, and local readable history behavior
- **Adapter**: translates between shared-core intents/state and SpacetimeDB procedures/subscriptions
- **Backend**: stores and routes conversation metadata, ciphertext envelopes, and minimal delivery-visible state

### Minimal Objects
#### 1. ConversationRef
Represents a direct conversation between exactly two test accounts for Milestone 1.

Minimum fields:
- `conversationId`
- `participantAccountIds[2]`
- `createdAt`

Ownership:
- backend may store this
- adapter may translate it
- shared core may consume and expose it

#### 2. OutboundMessageDraft
Represents a client-side message before backend submission.

Minimum fields:
- `clientMessageId`
- `conversationId`
- `senderAccountId`
- `plaintextBody`
- `createdAt`

Ownership:
- shared core only
- must not be stored on the backend as plaintext
- adapter must not treat plaintext as durable backend state

#### 3. CiphertextEnvelope
Represents the backend-visible encrypted payload.

Minimum fields:
- `serverMessageId` or backend-assigned message identifier
- `conversationId`
- `senderAccountId`
- `recipientAccountId`
- `ciphertext`
- `encryptionMetadata` (only what is required for the limited milestone-1 slice)
- `sentAt`
- `deliveryState`

Ownership:
- backend may store and route this
- adapter may translate it
- shared core may produce and consume it

Constraint:
- this envelope may be backend-visible, but plaintext message content must not be.

#### 4. LocalReadableMessage
Represents the device-local readable message record.

Minimum fields:
- `clientMessageId`
- `conversationId`
- `direction` (`outbound` or `inbound`)
- `plaintextBody`
- `createdAt`
- `localStatus`

Ownership:
- shared core owns the model/contract
- local persistence owns storage of the readable record
- backend must not be the trusted owner of this object in plaintext form

### Backend-Visible State
Allowed backend-visible state for Milestone 1:
- account IDs for the two test accounts
- direct conversation identity/metadata
- ciphertext envelopes
- minimal routing/delivery state
- timestamps and backend-visible coordination metadata required for the slice

Default retention direction for later milestones:
- encrypted message envelopes may be retained on the backend temporarily for rehydration and delayed device catch-up
- the default working assumption is a 7-day retention window unless a later decision changes it
- the backend is not intended to become the permanent archive of message history

Not allowed as trusted backend state:
- plaintext message content
- private keys
- mature session/ratchet state
- device-local readable-history records

### Device-Local State
The following remains device-local for Milestone 1:
- plaintext message drafts
- decrypted readable messages
- local readable-history persistence across app restarts
- local send/receive status derived for UI presentation where it does not need backend authority
- limited encryption/decryption context on the client side

### Adapter Contract
The adapter is responsible for:
- submitting conversation-creation or message-send intents from the shared core to the backend
- subscribing to backend-visible conversation/message updates
- translating backend DTO/event shapes into shared-core-facing structures
- returning backend results/errors in adapter-facing forms

The adapter must not:
- own the canonical message business rules
- own plaintext readable history
- define encryption policy
- become the owner of conversation semantics

### End-to-End Flow
#### A. Conversation creation
1. Shared core requests creation or retrieval of the direct conversation for account A and account B.
2. Adapter translates that request to backend procedures.
3. Backend creates or returns the `ConversationRef`.
4. Adapter returns the result to shared core.
5. Shared core exposes conversation state to Flutter.

#### B. Sending a message
1. User enters plaintext in Flutter.
2. Flutter passes a send intent to shared core.
3. Shared core creates an `OutboundMessageDraft`.
4. Shared core performs the milestone-1 encryption step client-side and produces a `CiphertextEnvelope` payload.
5. Shared core records the local readable outbound message in device-local state.
6. Adapter submits the ciphertext envelope to the backend.
7. Backend stores/routes the envelope and updates backend-visible delivery state.
8. Adapter returns the backend acknowledgment/update.
9. Shared core reconciles local outbound status for presentation.

#### C. Receiving a message
1. Backend publishes or exposes a new ciphertext envelope for the recipient conversation.
2. Adapter receives the backend event/update.
3. Adapter translates it into a shared-core-facing structure.
4. Shared core decrypts it client-side.
5. Shared core records a `LocalReadableMessage` in device-local state.
6. Shared core updates the conversation state exposed to Flutter.

#### D. App restart behavior
1. Shared core loads the device-local readable-history state on startup.
2. Flutter renders from shared-core state.
3. Adapter reconnects and resumes backend subscriptions.
4. Shared core reconciles local state with any backend-visible conversation/message updates that matter for the limited milestone-1 slice.
5. Longer-term product direction: if readable history is missing locally, recovery should come only from still-retained encrypted backend envelopes within the retention window or from another device/backup, not from a permanent server-side plaintext archive.

### Minimal Delivery State
Milestone 1 should keep delivery state intentionally small.

Recommended minimum:
- `pending-local`
- `submitted`
- `delivered-to-backend` or equivalent backend-accepted state
- `received-locally` for the recipient path if needed
- `failed` for obvious submission/decryption failures

Avoid prematurely inventing a rich production delivery/read-receipt model.

### Implementation Guidance For Downstream Tasks
- `M1-004` should implement only the backend-visible coordination/data path described here.
- `M1-005` should own the domain models, local readable-history contract, and client-side coordination.
- `M1-006` should implement only the plumbing/translation seam implied here.
- `M1-007` should stay a thin presentation layer over the shared-core state defined here.
- `M1-008` should validate this contract honestly, including the fact that Milestone 1 is not full protocol work.

## Uncertain / Pending Work
- The exact limited encryption approach to use within the milestone-1 slice.
- The exact DTO naming and reducer/procedure naming on the backend.
- Whether the recipient-side local status model needs one additional state once implementation begins.

## Decisions In This Task
- Milestone 1 uses **explicit direct-conversation creation** rather than lazy/emergent conversation existence.
- The backend should assign the canonical message identifier on submit acknowledgment, while shared core may still use `clientMessageId` for local tracking.
- Conversation-emergence semantics should be revisited in a later milestone; see `docs/deferred-decisions.md`.
- Longer-term message retention direction should be temporary encrypted server retention rather than either immediate deletion on first delivery or indefinite server-side archival; see `docs/deferred-decisions.md`.

## Exact Next Step
- Recreate the first true implementation-ready downstream task from the finished redev outputs, one task at a time.

## Blockers / Questions
- No blocker for closing this task.

## Relevant Files
- `docs/architecture.md`
- `project/tasks/archive/m1-002-define-encrypted-slice-contract.md`
- `project/tasks/archive/m1-003-define-message-flow-contract.md`

## Review Notes
- Keep this definition as small as possible while still supporting a real vertical slice.
- If a proposed detail starts to smell like full session/protocol work, it belongs in Milestone 2, not here.

## Completion Criteria
- Downstream backend/core/adapter tasks can rely on a written message-flow contract.
- The contract is specific enough that the first real implementation tasks can be recreated without hidden product-semantic guessing.

## Handoff / Recovery Notes
- Keep the contract minimal and aligned with the limited Milestone 1 slice. Do not silently drift into full protocol design.
