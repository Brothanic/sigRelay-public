# M8-012 — Define trusted-device enrollment completion contract

> V1 implementation was deleted by owner decision 5 (2026-11-10); source paths and live-validation results below describe that retired stack, not a runnable current product. See the [frozen tag](../../docs/frozen-references.md#retired-c09-v1-stack). Accepted requirements retain their stated scope.

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-012-define-trusted-device-enrollment-completion-contract
- **Depends on:** M8-011
- **Unblocks:** trusted-device enrollment implementation, multi-device reachability/fanout implementation, later credential-based account access planning
- **Multi-Agent:** required
- **Created:** 2026-06-26
- **Updated:** 2026-06-28

## Why This Task Exists

M8-011 accepted that `Use existing account from another trusted device` should
become a real logged-in trusted-device path, not remain account-authority-only.

The next implementation must not begin until sigRelay has a concrete contract
for the missing logged-in-device pieces:

- joining-device-owned messaging/protocol state;
- protected local storage for that state;
- backend reachability/public material;
- inbound routing/fanout across enabled trusted devices;
- retained-ciphertext catch-up limits;
- request-phase non-enumeration and private-denial behavior;
- validation gates that prove the path is usable without overclaiming history,
  contact sync, recovery, or public device inventory.

This task turns the M8-011 product decision into an implementation-ready design.

## Scope

- Define the minimum state a newly enrolled trusted device must create locally
  before it can be considered logged in.
- Define which protocol/request-inbox material is device-owned, which material
  is account-owned, and what must be protected locally.
- Define the backend schema/API shape for trusted-device reachability/public
  material without exposing a public synced device graph.
- Define how inbound first-contact/request-phase and established-conversation
  routing should include enabled trusted devices while preserving sink-shaped
  private denial states.
- Define whether retained ciphertext catch-up is allowed in the first
  completion slice, and under which bounded conditions.
- Define validation themes and likely downstream task slices.

## Out of Scope

- Implementing reachability, fanout, protocol-state creation, or catch-up.
- Credential login, password/passkey/recovery-key access, or all-devices-lost
  recovery.
- Readable history sync, local contact sync, encrypted backup, or old session
  transfer.
- controller pairing.
- Full synced device inventory UX.
- Remote wipe/logout claims.
- Re-opening the M8-011 account-access mode decision unless a blocker makes it
  unavoidable.

## Last Confirmed Checkpoint

- M8-011 closed in commit `0e3719b` with accepted decisions for logged-in-device
  minimums, trusted-device enrollment completion as the next track, explicit
  future transitive device-management capability, and credential recovery
  target boundaries.

## Confirmed Completed Work

The contract is closed. M8-013, M8-014 and M8-014A completed the private
reachability substrate, joining-device state and published HTTP smoke.
The accepted privacy/authority boundaries below remain requirements; later
fanout/epoch work follows M8-015 through M8-023, not another launch from here.

## Decision Brief

### Repo Reality

- Current backend endpoint publication is not authority-signed and is
  account-wide: `publishEndpointBootstrap` accepts `accountId` plus publication
  material, then replaces the prior `accountEndpoint` for that account.
- Current established-route resolution returns one recipient CRDH/protocol
  lineage. M4's route shape is still the right privacy primitive, but M8-012
  needs multiple private recipient lineages behind a relationship route.
- Current request-phase encryption has one account-level request seal target and
  sink-shaped private denial. Multi-device request fanout must preserve that
  sender-visible shape for missing, blocked, disabled, stale, and unavailable
  states.
- Current paired-device completion writes
  `AuthorityOnlyPairedAccountState`, not `LocalCurrentAccountState`, protocol
  identity state, request-inbox private key state, default alias/profile state,
  or registered reachability.
- Current disable/revoke blocks account-authority use, but M8-012 must also
  gate messaging reachability, prekeys, request-inbox publication, future
  fanout eligibility, and catch-up authorization.

### Recommended Contract Shape

- Treat enrollment completion as a second phase after M8-008 authority success.
  The joining device must generate its own protocol identity/private engine
  state, endpoint/prekey publication material, request-inbox private key and
  public seal target, and protected `LocalCurrentAccountState` before it enters
  the normal logged-in app.
- Add a backend-private trusted-device reachability concept keyed by account,
  user-device grant, and protocol lineage/device reachability id. It can store
  public bootstrap material, request-inbox public target, enabled/disabled
  reachability, private routing indexes, and timestamps, but it must not expose
  a public/safe-client-readable device graph, count, platform, label, last-seen,
  enabled status, pairing status, recovery role, or inventory API.
- Reachability registration and refresh must be account-authority signed by an
  enabled `user_device` grant and bound to account id, grant id, key id,
  environment, operation kind, protocol lineage/reachability id, and publication
  material. Old owner results or local authority-only state are not enough to
  publish messaging reachability.
- Keep CRDH/relationship-route addressing as the established-message primitive.
  Multi-device means the backend privately selects enabled recipient lineages
  behind one relationship route; the sender gets route targets only through
  non-public resolution, not a synced device list.
- Use staged hybrid fanout: backend owns private target selection, disabled
  filtering, CRDH issuance, route metadata, and sink/private-denial behavior;
  clients encrypt one E2E envelope per returned target because the backend must
  not duplicate or transform ciphertext.
- Preserve first-contact/request-phase non-enumeration. Request bootstrap,
  submit, expiry, errors, and sink behavior must stay invariant across zero,
  one, or many enabled recipient devices and across missing, blocked, disabled,
  deleted, stale, or request-disabled states.
- Defer broad retained-ciphertext catch-up from the first completion slice.
  Allow only future delivery after the new device has active reachability, and
  later allow catch-up only for ciphertext explicitly addressed to that
  device/lineage after activation. No pre-enrollment readable history, contact
  sync, old request-inbox backlog, or old session transfer.
- Disable/revoke stops future reachability refresh/publication, request-inbox
  publication, prekey publication, fanout eligibility, catch-up authorization,
  and account-authority use. It does not claim remote wipe, remote logout, or
  deletion of data already stored on the disabled device.

### Viable Alternatives

- Established-contact fanout without padding: backend returns all enabled real
  recipient lineages to established senders; clients encrypt once per lineage.
  This is simpler and fits the existing CRDH direction, but established contacts
  can infer approximate device count/rotation from target count.
- Account-level request inbox for the first implementation: keep one active
  account request target while adding established-message multi-device fanout.
  This avoids request-phase fanout now, but the new device would not receive all
  future first-contact requests, so product copy must not call it fully logged
  in for all messaging.
- Backend-mediated opaque fanout for established contacts: backend hides device
  count more aggressively with opaque handles/padding. This is stronger privacy
  but a larger protocol/API slice and still must avoid backend ciphertext
  transformation.

### Accepted Decisions

- Established-message fanout may expose approximate currently enabled
  recipient trusted-device count to established contacts in the first
  implementation. M8-012 will not block logged-in trusted-device completion on
  padded or opaque established fanout.
- This is an explicitly reluctant product/security tradeoff, not a claim that
  device-count privacy is solved. The API and route model should preserve a
  later padding/opaque-fanout escape hatch, and M8 should keep that as a
  milestone follow-up rather than losing it to an unbounded future bucket.
- The boundary remains strict: no public device list, count, label, platform,
  grant id, last-seen, enabled/disabled status, pairing role, recovery role, or
  out-of-band count query. Sender-visible target count is only an artifact of
  established-message encryption fanout.
- Request-phase and non-established behavior must stay stricter than
  established fanout: missing, blocked, disabled, deleted, stale, unavailable,
  and request-disabled states still need sink-shaped non-enumeration.
- The first logged-in trusted-device completion slice will not add transitive
  device-management authority. A newly completed trusted device may use its own
  enabled grant for account access and messaging reachability, but expanding
  add/disable authority over other trusted devices remains a separate later
  capability task.
- The joining device should obtain the current account default contact alias
  through a fresh signed backend read after its `user_device` grant exists and
  is still enabled. The approving-device result may carry optional convenience
  display/profile text, and the joining device may choose a local profile label,
  but M8-012 does not add real profile sync, contact sync, or a server-backed
  synced profile object.
- Profile/contact sync remains a later encrypted sync/backfill design. The
  first logged-in completion slice should only recover the account-level
  contactability state needed for future messaging and honest local account
  rendering.
- The first implementation should be future-only for messaging on the newly
  completed trusted device. It should not promise retained-ciphertext catch-up
  for messages from before the device had active reachability, old readable
  history, old session state, old request-inbox backlog, or contact sync.
- Retained catch-up for ciphertext addressed to a device after activation should
  be designed with the established fanout privacy follow-up, because both need
  per-target ciphertext, retention, ack, dummy/sink, disabled-device, and oracle
  semantics. Do not reuse the current account-wide retained polling/ack model as
  the multi-device catch-up contract.
- M8 should design device-count limits as policy-configured account limits, not
  hard-coded protocol assumptions. A reasonable product default is 20 enabled
  trusted devices per account; the schema/API/fanout design should be able to
  support at least 200 enabled devices for explicit paid/admin/self-host policy
  tiers without redesign. Self-hosted/operator deployments may raise the limit
  further through configuration, including intentionally extreme values, but
  those values are operator-owned cost/performance/privacy choices rather than
  default product guarantees.
- Request-phase multi-device fanout must not ship as unpadded real target sets.
  The first logged-in completion slice may keep request-phase delivery narrower
  instead of fanning out to every trusted device, but then the next slice must
  be the padded/opaque fanout privacy substrate shared by established fanout,
  request-phase fanout, and retained catch-up. Do not add more multi-device
  messaging behavior on top of known unpadded request-phase leakage.

### Recommended Downstream Sequence

1. Backend reachability substrate: private multi-device reachability schema,
   signed register/update, disabled-grant gating, no public inventory, and a
   compatibility guard around legacy single-endpoint publish.
2. Joining-device completion: generate protocol/request-inbox state, read the
   current default alias with fresh enabled-grant authority, choose or copy only
   local display/profile convenience state, save protected local state, register
   reachability, and make partial-failure retry idempotent and fresh-signed.
3. Established-route fanout: resolve fanout bundles, encrypt per target CRDH,
   submit batch/per-target envelopes, and store private per-lineage route
   metadata.
4. Established fanout privacy follow-up: design the padded/opaque target model
   for established contacts and request-phase sends, decide whether it is
   required before M8 closes, and define dummy/sink target, ciphertext,
   retention, ack, abuse, and oracle constraints if it ships.
5. Request-phase fanout: choose per-device request-inbox target behavior,
   padding/sink strategy, and inbound listing/decrypt behavior across enabled
   devices.
6. Retained catch-up/ack model: per-device or per-lineage delivery/ack
   bookkeeping with no account-wide ack races and no history-sync claims,
   coordinated with the established fanout privacy model.
7. Limit policy and validation: enforce a configurable enabled-device limit,
   validate the default 20-device shape, and include backend/fanout stress
   coverage around a 200-device policy tier without requiring routine manual
   dogfood at that size.
8. Validation: public/private SQL sentinels, request-phase privacy matrix,
   disabled-device gates, stale/replay gates, fanout privacy gates,
   partial-failure gates, and Android/Windows enrollment-to-message dogfood.

### Decisions Needed From Project owner

- Accepted: established contacts may learn approximate enabled-device count
  through real fanout target count for now; padded/opaque established fanout is
  deferred but should remain possible later.
- Accepted: transitive add/disable authority stays out of the first logged-in
  trusted-device completion slice; device-management capability expansion is a
  separate later task.
- Accepted: joining device reads current default alias through a fresh signed
  backend read after grant enablement; profile label is local/optional
  owner-convenience only; real profile/contact sync is deferred.
- Accepted: first implementation is future-only for newly completed trusted
  devices; retained catch-up waits for the per-device/per-lineage retention and
  fanout privacy design.
- Accepted: enabled-device count is policy-configured; default design target is
  20 enabled trusted devices, with schema/API/fanout support for at least 200
  under explicit paid/admin/self-host policy and operator-configurable higher
  values for self-hosted deployments.
- Accepted: request-phase fanout may wait only if the first product claim stays
  narrower; unpadded request-phase real target fanout must not ship, and the
  next slice after first completion should be the padded/opaque fanout privacy
  substrate.

## Uncertain / Pending Work

- Continue splitting later fanout/privacy/catch-up/validation work through
  `M8-015` and downstream implementation tasks.
- Exact row/procedure names for the private reachability substrate.
- Exact signed backend-read shape for current default alias bootstrap.
- Exact default/admin/self-host limit configuration surface and validation
  matrix for 20-device and 200-device policy tiers.
- Exact padded/opaque fanout substrate design for established, request-phase,
  retained-catch-up, dummy/sink, ack, abuse, and oracle semantics.

## Exact Next Step

No remaining action in this closed task. Its accepted requirements and claim
limits retain their scope; use the board and M8-023 for the current
cleanup/rebuild assignment. Historical execution directions are preserved in Git.

## Blockers / Questions

- No longer blocked on the project owner decisions. Remaining work is task-splitting
  and implementation-ready handoff writing.

## Relevant Files

- [board](../board.md)
- [m8-011-redev-account-access-product-model](m8-011-redev-account-access-product-model.md)
- [m8-008-implement-account-authority-only-second-device-pairing](m8-008-implement-account-authority-only-second-device-pairing.md)
- [m8-009-implement-minimal-paired-device-disable-revoke](m8-009-implement-minimal-paired-device-disable-revoke.md)
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- `project/tasks/m5-006-design-non-enumerating-encrypted-request-messages.md`

## Required Starting Context

- development process r4 (internal process record)
- [board](../board.md)
- [m8-011-redev-account-access-product-model](m8-011-redev-account-access-product-model.md)
- [m8-007-define-second-device-account-authority-pairing-contract](m8-007-define-second-device-account-authority-pairing-contract.md)
- [m8-008-implement-account-authority-only-second-device-pairing](m8-008-implement-account-authority-only-second-device-pairing.md)
- [m8-009-implement-minimal-paired-device-disable-revoke](m8-009-implement-minimal-paired-device-disable-revoke.md)
- `project/tasks/m4-001-define-private-addressing-contact-bootstrap-foundation.md`
- `project/tasks/m5-006-design-non-enumerating-encrypted-request-messages.md`
- `docs/references/spacetimedb/` when backend persistence/API constraints are relevant.

## External Lookup Policy

- `official-docs-only`
- Use local project docs first. External lookup should be limited to official
  protocol/backend documentation if a concrete implementation constraint needs
  verification.

## Review Notes

- Do not let "device fanout" become public device inventory.
- Do not claim history sync, contact sync, recovery, or old-session continuity.
- Treat retained ciphertext as bounded catch-up input only if protocol state
  makes it decryptable without weakening local-private-state boundaries.
- Preserve the M8-011 distinction between trusted user devices and controller
  pairing.
- Do not retrofit multi-device support by making `accountEndpoint.accountId`
  non-unique without an explicit privacy and disabled-grant gating design.
- Do not treat owner-approved pairing result, old result-read, or
  authority-only local state as permission to publish messaging reachability.
- Do not expose grant/device/reachability lists through debug or inspector
  shortcuts.

## Completion Criteria

- [x] the project owner and the development manager accept a written trusted-device enrollment completion
  contract.
- [x] Contract names the chosen reachability/fanout shape and rejected
  alternatives.
- [x] Contract defines non-goals and product copy boundaries honestly.
- [x] Downstream implementation/validation task sequence is written to the
  board.
- [x] This task and board row are updated with the accepted decisions.

## Handoff / Recovery Notes

- M8-012 is complete. Resume active M8 work through `M8-015`.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.

## Related contracts and review records

- [agent workflow](../../docs/agent-workflow.md)
