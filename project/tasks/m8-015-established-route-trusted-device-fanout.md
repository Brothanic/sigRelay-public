# M8-015 - Define established-route trusted-device fanout contract

> V1 implementation was deleted by owner decision 5 (2026-11-10); source paths and live-validation results below describe that retired stack, not a runnable current product. See the [frozen tag](../../docs/frozen-references.md#retired-c09-v1-stack). Accepted requirements retain their stated scope.

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-015-established-route-trusted-device-fanout
- **Depends on:** M8-014, M8-014A
- **Unblocks:** M8-016 private-custody established fanout backend foundation, established-message multi-device fanout implementation, fanout privacy follow-up, account-epoch architecture gate, retained ciphertext catch-up design
- **Multi-Agent:** required
- **Created:** 2026-06-28
- **Updated:** 2026-07-01

## Why This Task Exists

M8-014 makes a newly enrolled trusted device locally logged in and publishes a
private `trusted_device_reachability` row. That proves the device can become
reachable, but established conversations still resolve and send as if the
recipient has one effective messaging device.

The next milestone slice must define how established conversation sends fan out
to enabled trusted-device reachability rows without turning private device
reachability into public inventory, weakening disabled-device behavior, or
accidentally claiming request-phase fanout, retained catch-up, history sync, or
contact sync.

During early M8-015 redev, the project owner challenged the assumption that established
multi-device E2E must be Signal-style per-device fanout. The emerging
alternative is account-epoch encryption: contacts encrypt to an account or
conversation epoch, while devices are trusted terminals attached to the account
and receive rotated epoch material internally. This may fit sigRelay's
credentialless/private-route identity model better than exposing recipient
device shape to sender clients.

See [account-epoch-encryption-design](../../docs/account-epoch-encryption-design.md).

## Scope

- Define the first established-route fanout shape for conversations that are
  already established.
- Evaluate Signal-style per-device fanout against account-epoch encryption
  before launching an implementation worker.
- If Signal-style fanout is selected, define backend-private target selection
  from `relationship_route` / `conversation_route_delivery_handle` state to
  enabled `trusted_device_reachability` rows.
- If account-epoch encryption is selected, define the account/conversation epoch
  receive unit, membership/rotation behavior, and sender-visible epoch shape.
- Define sender-visible response shape while keeping grant ids, labels,
  platform, last-seen, device inventory, enabled state, and recovery roles
  hidden.
- Define how clients encrypt and submit established-route E2E ciphertext under
  the selected model.
- Define duplicate/idempotency expectations, disabled-device or epoch-rotation
  races, and private route metadata updates.
- Preserve a later padded/opaque fanout escape hatch.
- Split implementation, privacy review, and validation tasks after the contract
  is accepted.

## Out of Scope

- Request-phase multi-device fanout.
- Padded/opaque fanout implementation.
- Retained ciphertext catch-up and per-device ack bookkeeping.
- Readable history sync, contact sync, profile sync, encrypted backup, or old
  session transfer.
- Transitive add/disable authority or product-grade device-management UX.
- Public synced device inventory, device list APIs, or inspector shortcuts that
  expose private reachability rows.
- Credential login, passkeys, recovery keys, or all-devices-lost recovery.

## Initial Recommended Shape

This was the initial Signal-style first-slice recommendation before the
account-epoch detour. It remains a viable conservative option, but it is no
longer the only design under consideration.

- Keep established-message addressing anchored on the existing private
  relationship route / CRDH model.
- Add a backend-private established-route fanout resolver that selects enabled
  trusted-device reachability rows for the recipient account.
- Return only opaque per-target delivery handles and protocol publication
  material needed by the sender's client to encrypt one envelope per target.
- Do not return grant ids, reachability row ids if avoidable, device labels,
  platform, last-seen, enabled/disabled state, pairing role, recovery role, or
  total inventory beyond the unavoidable first-slice real target count.
- Let the client submit a batch of per-target encrypted envelopes. The backend
  stores/routs each envelope against private per-lineage metadata without
  decrypting, duplicating, or transforming ciphertext.
- Treat disabled/revoked devices as ineligible for future target selection.
  Race handling should reject or sink a per-target submit when a target becomes
  invalid between resolve and submit, without exposing a device inventory API.
- Preserve a future padded/opaque fanout path by keeping target handles
  abstract and avoiding UI/product language that equates target count with
  device count.

## Draft First-Slice Contract Direction

- Add an explicit fanout resolution surface rather than overloading the
  existing single-target bootstrap model.
- The resolver should return a bounded list of established-recipient target
  descriptors. Each descriptor should include an opaque
  `recipientContactRouteDeviceHandle` or successor target handle plus the
  protocol publication material needed for that one lineage.
- Existing `contactRouteDeviceHandle` can probably remain the sender-scoped
  per-lineage handle primitive, but handle issuance must migrate from
  account-wide `accountEndpoint` to enabled `trustedDeviceReachability` rows for
  established routes.
- Add a batch submit path or coordinator loop that preserves per-target
  `clientMessageId` uniqueness. Do not reuse one `senderMessageKey` for multiple
  target envelopes unless the backend gets an explicit per-target idempotency
  key.
- Add a device-targeted established-message listing/ack path for fanout rows.
  The current account-wide listing is too broad for multi-device fanout because
  sibling devices can see ciphertext not addressed to their lineage. This still
  must not claim retained catch-up, old history sync, or full per-device
  retention semantics.
- Treat disabled or rotated reachability between resolve and submit as generic
  route unavailability for that target. The sender may see a per-target failed
  send, but must not get a device inventory/status explanation.

## Advisory Review Reconciliation - 2026-07-01

Three read-only advisory reviewers inspected the account-epoch design, current
route/protocol seams, and privacy/security risks. The development manager reconciled them
with local repo inspection.

### Account-Epoch Finding

Account-epoch encryption is viable and fits sigRelay's account-oriented privacy
model, but it is not implementation-ready for M8-015. It requires a normative
contract for:

- account/conversation epoch identity, versioning, and contact-visible
  authentication;
- rotation authority and rotation triggers for add, disable, recovery, and
  suspicious state;
- per-device encrypted epoch-share distribution and local protected storage;
- ghost-device or ghost-epoch prevention by the backend;
- migration from current endpoint/CRDH/libsignal semantics;
- retained/listing/ack behavior and multi-device send-ratchet safety.

Do not bolt account-epoch semantics onto the current
`recipientContactRouteDeviceHandle` path. That would hide target count in the
API shape while leaving the actual security model underdefined.

### Recommended Immediate M8-015 Path

Ship a conservative established-route per-device fanout first, but only after
the contract below is accepted:

- Add `resolve_established_route_targets` or equivalent for established
  relationship routes only. It must privately select enabled
  `trustedDeviceReachability` rows for the recipient, revalidate the backing
  `accountAuthorityGrant`, and upsert/reuse one sender-scoped CRDH per
  recipient protocol lineage.
- Return only target encryption material:
  `recipientContactRouteDeviceHandle`, protocol address handle, registration id,
  public identity key, signed prekey, Kyber prekey, and optional one-time prekey.
  Do not return grant ids, reachability ids, labels, platform, last-seen,
  enabled state, total inventory, recovery role, or pairing role.
- Add batch submit or an equivalent fanout submit helper with a logical message
  id plus distinct per-target idempotency keys. Reusing the current
  `senderAccountId:clientMessageId` idempotency key would drop all but the first
  target envelope.
- Revalidate enabled reachability/grant state at resolve, submit, list, and ack.
  Disabled, rotated, missing-prekey, or stale-target races must produce generic
  target-unavailable behavior.
- Add device-targeted listing and ack for fanout rows, filtered through private
  route metadata and recipient protocol lineage. The existing account-wide
  retained polling/ack is not acceptable as the fanout receive contract.
- Keep one visible local outbound message in the UI even if multiple target
  envelopes are stored.

### Privacy/Security Blockers For Implementation

- Public per-target ciphertext row multiplicity leaks target count beyond the
  sender if `ciphertextEnvelope` remains public. Either explicitly accept this
  first-slice leak, make per-target custody private/access-controlled, or use a
  public logical shell plus private delivery copies. This must be decided before
  implementation.
- Stable target handles can reveal additions, removals, and rotations over time.
  The contract needs target-handle lifetime, ordering, rotation, and generic
  failure rules.
- Request-phase fanout remains out of scope and must not reuse this resolver or
  return real target sets.
- Debug/inspector/snapshot surfaces must not expose target handles,
  reachability ids, protocol lineages, target counts, per-device submit results,
  or private route metadata.

### Validation Gates To Carry Into Downstream Tasks

- Backend tests prove resolver output excludes inventory/private reachability
  fields.
- Submit tests prove multiple target envelopes with one logical message id do
  not collapse under idempotency.
- Disable-race tests prove disabled grants are excluded at resolve, submit,
  list, and ack.
- Prekey tests prove trusted-device one-time prekeys are consumed from
  `trustedDeviceReachabilityOneTimePrekey`, not legacy endpoint prekeys.
- Device-targeted listing tests prove one trusted device does not list a sibling
  device's targeted envelope.
- Privacy sentinel tests cover request-phase non-use and debug/inspector
  metadata exclusions.

## Known Accepted Boundaries From M8-012

- Established contacts may infer approximate enabled trusted-device count from
  real fanout target count in the first implementation.
- That leakage is an accepted first-slice tradeoff, not a solved privacy
  property. The route model must preserve a later padding/opaque escape hatch.
- Request-phase fanout must not ship as unpadded real target sets.
- First implementation remains future-only for newly completed devices.
- Retained catch-up waits for per-device/per-lineage retention, ack, disabled
  device, dummy/sink, and oracle semantics.
- No public device list, count, labels, platform, last-seen, grant id, enabled
  status, pairing role, recovery role, or out-of-band count query.

## Decisions Needed From Project owner

- Whether retained ciphertext for post-activation targets should be designed in
  this task or split immediately into a follow-up after live established fanout.

## Accepted Decisions - 2026-07-01

- Use conservative established-route per-device fanout for the immediate M8 live
  fanout slice.
- Keep account-epoch encryption as a separate first-class architecture track,
  not as part of the immediate implementation.
- Treat the immediate M8 live fanout security unit as the device endpoint /
  protocol lineage.
- Use private/access-controlled per-target delivery custody for the first slice
  instead of public per-target ciphertext rows. This avoids widening target-count
  leakage through public row multiplicity.
- Schedule account-epoch architecture after live multi-device delivery is proven,
  but before retained catch-up, history sync, contact/profile sync, recovery, or
  broader multi-device protocol commitments make the per-device model expensive
  to unwind.

## Account-Epoch Architecture Timing

Account-epoch architecture should not block the immediate live established
fanout slice. The project needs a working multi-device delivery baseline before
it commits to a larger protocol pivot.

The architecture gate must run immediately after live established fanout is
dogfooded and before any feature that would entrench the per-device receive
model:

- retained ciphertext catch-up;
- readable history sync;
- contact/profile sync;
- recovery/all-devices-lost flows;
- broad multi-device send/ack/retention semantics;
- product language that promises per-device security or account-epoch security.

At that gate, the project owner and the development manager should decide whether sigRelay continues
with endpoint/lineage-based per-device E2E or pivots to account/conversation
epoch encryption before downstream features are built on the wrong substrate.

## Last Confirmed Checkpoint

- `M8-014A` live-smoked joining-device completion against a published local
  SpacetimeDB module. The phone reached normal app state and the backend
  inserted a private `trusted_device_reachability` row.
- [board](../board.md) marks M8-013, M8-014, and M8-014A done.

## Mechanically Known Successful Actions

- Branch `task/m8-015-established-route-trusted-device-fanout` created.
- M8-012 closed as done because its accepted contract has produced M8-013,
  M8-014, M8-014A, and this M8-015 follow-up.
- Initial repo inspection identified the current single-target CRDH send,
  legacy `accountEndpoint` dependency, and account-wide retained polling/ack
  seams that M8-015 must handle deliberately.

## Confirmed Completed Work

- Initial M8-015 task packet created.
- Board row added.
- First-slice boundaries and decisions-needed list drafted.
- Repo-reality findings recorded for backend route tables, submit path,
  shared-core send path, and retained polling/ack limitations.
- Account-epoch, route/protocol, and privacy/security read-only advisory reviews
  completed on 2026-07-01.
- Reconciled recommendation recorded: ship conservative established per-device
  fanout as the immediate slice, but require per-target idempotency,
  enabled-reachability revalidation, device-targeted listing/ack, and an explicit
  public-row-multiplicity decision before implementation.
- The project owner accepted private/access-controlled per-target delivery custody for
  the first implementation slice.
- Downstream task sequence recorded:
  - `M8-016` backend private-custody established fanout foundation, ready.
  - `M8-017` app/shared-core established fanout wiring, planned.
  - `M8-018` account-epoch architecture gate, planned after live fanout dogfood
    and before catch-up/sync/recovery work.

## Uncertain / Pending Work

- Exact response DTO names, backend reducer names, private delivery custody
  shape, and private route metadata row changes are M8-016 implementation
  details.
- Whether live dogfood for the first implementation must include Android and
  Windows simultaneously is not yet decided.

## Exact Next Step

No remaining action in this closed task. Its accepted requirements and claim
limits retain their scope; use the board and M8-023 for the current
cleanup/rebuild assignment. Historical execution directions are preserved in Git.

## Blockers / Questions

- Retained catch-up should either be explicitly deferred or split into its own
  design task after live established fanout.

## Relevant Files

- `backend/spacetimedb/module/src/index.ts`
- `apps/flutter_app/lib/src/bridge/spacetimedb_http_bridge.dart`
- `apps/flutter_app/lib/src/conversation/`
- `packages/shared_core/lib/src/messaging/`
- `packages/shared_core/lib/src/protocol/`
- [account-epoch-encryption-design](../../docs/account-epoch-encryption-design.md)
- [m8-012-define-trusted-device-enrollment-completion-contract](m8-012-define-trusted-device-enrollment-completion-contract.md)
- [m8-013-implement-trusted-device-reachability-substrate](m8-013-implement-trusted-device-reachability-substrate.md)
- [m8-014-complete-joining-device-logged-in-state](m8-014-complete-joining-device-logged-in-state.md)
- [m8-014a-fix-trusted-device-reachability-live-bridge-shape](m8-014a-fix-trusted-device-reachability-live-bridge-shape.md)
- [deferred-decisions](../../docs/deferred-decisions.md)
- [request-phase-encryption-design](../../docs/request-phase-encryption-design.md)
- [identifier-privacy-model](../../docs/identifier-privacy-model.md)

## Required Starting Context

- `README.md`
- `AGENTS.md`
- development process r4 (internal process record)
- [agent-docs](../../docs/agent-docs.md)
- [agent entry](../../AGENTS.md)
- [gate guidance](../../docs/gates.md)
- [board](../board.md)
- this task file
- [account-epoch-encryption-design](../../docs/account-epoch-encryption-design.md)
- M8-012 through M8-014A task files listed above

## External Lookup Policy

- `none`
- Use local project docs and code. External lookup should not be necessary for
  this contract pass.

## Review Notes

- Do not let fanout become public device inventory.
- Do not ship request-phase fanout as unpadded real target sets.
- Do not claim retained catch-up, old history sync, contact sync, profile sync,
  or device-management capability.
- Keep backend-private target selection or account-epoch membership state
  separate from sender-visible UI/product state.
- Treat every debug, inspector, validation SQL, log, and bridge DTO surface as a
  possible metadata leak.

## Completion Criteria

- [x] Current established-route resolve/send/listing seams are inspected and
  summarized.
- [x] Initial account-epoch encryption design note is captured.
- [x] Multi-agent advisory review completed and reconciled.
- [x] the project owner and the development manager accept the first-slice cryptographic model.
- [x] Account-epoch architecture timing gate is recorded.
- [x] Contract defines resolve/epoch, encrypt, submit, disabled or rotation
  race, and validation behavior.
- [x] Contract explicitly records request-phase, retained-catch-up, history
  sync, contact sync, and inventory non-goals.
- [x] Downstream implementation/review task sequence is written to the board.

## Handoff / Recovery Notes

- If interrupted, resume with M8-016. The M8-015 redev decisions are accepted.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.

## Related contracts and review records

- [m8 account access trust authority redev](../../docs/m8-account-access-trust-authority-redev.md)
- [m8 account authority grant foundation contract](../../docs/m8-account-authority-grant-foundation-contract.md)
- [agent workflow](../../docs/agent-workflow.md)
- [agent implementation](../../docs/agent-implementation.md)
- [coding conventions](../../docs/coding-conventions.md)
