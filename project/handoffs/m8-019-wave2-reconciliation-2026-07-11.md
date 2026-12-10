# M8-019 Wave 2 Review Reconciliation - 2026-07-11

> **Scope correction / partial supersession - 2026-07-11:** M8-019 owns
> relationship-epoch messaging only. The command/controller material below is
> preserved as conditional downstream safety research for M8-020 or later; it
> is not accepted M8-019 architecture and is not an M8-019 blocker. The
> designated the development manager executor recommendation is explicitly retracted, not
> renamed: the local assistant instance is a local persona/deployment, never a sigRelay protocol role,
> executor class, principal type, grant type, or dependency. Local agent tooling is only one
> possible implementation of a future provider-neutral production controller.

## Provenance

- Contract reviewed: `docs/account-conversation-epoch-contract.md` at `40d87df`
- Wave 1 input: `project/handoffs/m8-019-wave1-reconciliation-2026-07-11.md`
  at `2bc82b9`
- Review mode: two parallel read-only independent reviews
- External lookup: disabled
- Roles:
  - the development manager command authorization/execution safety;
  - product, recovery, and `v1`/`v2` migration semantics.

## Historical Review Verdict And Current Scope-Corrected Disposition

**Historical verdict on the reviewed artifact: REVISE.**

The directional relationship-epoch architecture remains viable. Wave 2 found
no reason to restore per-device fanout as the durable receive model.

At review time, the command-focused reviewer recommended a separate normative
authorization/execution contract. That recommendation is historical and
conditional after the scope correction; it is not an M8-019 requirement and no
command architecture has been selected. M8-019 still requires ordinary message
authentication never to elevate privilege by interpretation. Its active
product semantics for removal, recovery, retention, and migration must become
operational state machines before epoch implementation.

**Current disposition:** revise the relationship-epoch contract for the active
epoch findings. Preserve command/controller findings only as conditional input
to M8-020 or later; they impose no active command-contract gate on M8-019.

## Disposition

- **Handled:** no Wave 2 corrections are applied to the reviewed contract yet.
- **Rejected:** none.
- **Pending M8-019 contract correction:** relationship-epoch findings below.
- **Historical/conditional downstream research:** all command/controller
  findings below; none is selected architecture or a current requirement.
- **Still blocked:** epoch implementation planning. Controller/command
  implementation is outside this task and has not been selected or authorized.

## Merged Active Epoch Product Corrections

### Removal and delayed old-epoch messages

Owner-visible removal must distinguish:

1. service access blocked;
2. manager succession established when necessary;
3. replacement epochs created;
4. each relationship direction adopted its replacement;
5. future-message cutoff effective per direction;
6. old retained ciphertext expired.

Immediate backend revocation and cryptographic relationship cutoff are separate
events. The product must not say simply `removed` while rotation is partial.

Current epoch stale-message rule:

- ordinary old-epoch chat may be accepted and marked delayed/pre-security-
  change only with a non-backdateable authenticated immutable custody/order
  proof bound to that exact envelope and the cutoff;
- sender timestamps and other backdateable fields are insufficient;
- until the exact proof is implemented and verified, late old-epoch chat
  quarantines inertly or rejects; proven post-cutoff old-epoch chat rejects;
- no dual-send or fallback is permitted.

The historical stale-command recommendation is downstream-only and creates no
active command requirement in M8-019.

### Recovery identity and manager availability

Discontinuous recovery restores future access, not the old safety identity.
Alias/profile recovery may restore discoverability only when separately
authorized. Existing relationships remain blocked until contacts accept the new
root. An old root that later reappears is a conflict, never an automatic merge
or rollback.

Manager unavailability requires owner-visible states: healthy, administration
queued, takeover available/pending, rotation required, affected conversation
paused, discontinuous recovery/reverification, and fork conflict. Messaging can
continue only until a mandatory epoch boundary, not indefinitely.

### New-device readiness and retention

Future-only device copy must be scoped per conversation:

> A new device can receive messages sent after that conversation becomes ready
> on the device.

Account access does not imply that every conversation is ready. Empty or partial
conversation state is not data corruption and does not provide old epoch keys,
old sessions, retained pre-activation ciphertext, or history.

The seven-day custody value remains a configured engineering maximum, not a
delivery, reinstall, recovery, or history promise. Retention only helps an
already-authorized offline device that still has the exact epoch key and pin.

### Migration and pin recovery

Migration is directional. Existing legacy directions may remain `v1` until
authenticated readiness. Once modern clients pin `v2` capability or cutover,
capability disappearance cannot silently restore `v1`. Old clients must block
with upgrade-required after terminal cutover.

A lost pin may be restored only from another authenticated trusted device, a
protected recovery package, or explicit contact reverification. Backend
`latest` is never sufficient.

### Selective omission, receipts, and inspector scope

The smallest ordinary-chat first slice may accept selective ciphertext/share
omission as an undetectable availability attack while detecting observable
cursor rollback, authenticated gaps, and split views. This requires strict
non-claims: no fully-synced, guaranteed-delivery, or globally complete-removal
language, and no stale-epoch fallback.

Sender-visible delivery/read/handled receipts should remain out of the first
slice. If later added, the maximum claim is that at least one authorized device
durably reconciled the message, without device/count/precise-time exposure.

There should be no production remote epoch-inspection API. Any command-state
API question is conditional downstream research, not an M8-019 requirement.
Debug validation may use explicitly armed, capability-scoped, operation-scoped,
release-excluded evidence only.

## Reclassified Downstream Safety Research (Historical)

Everything in this section is conditional research, not selected architecture.
It may inform M8-020's provider-neutral comparison, but M8-020 must independently
compare app-local controller APIs, capability-scoped ordinary-message
consumption, optional typed command envelopes, and a reviewed combination.

### Historical command authority proposal

Ordinary chat sender-auth never authorizes commands. A command envelope needs a
distinct command-authority principal and must bind:

- command protocol/version/domain;
- issuer safety root and exact pinned control-head digest;
- command grant/certificate and policy generation;
- recipient account, relationship, agent identity, and executor policy;
- typed app-owned capability and canonical payload digest;
- globally unique command id;
- issue/expiry, confirmation class, cancellation policy, and external
  idempotency policy;
- command-authority signature over all fields.

Recommended topology: a distinct non-exportable key per authorized issuing
principal/device, certified under relationship-scoped command policy. No shared
copied command key, receive-key derivation, or chat-auth substitution.

### Retracted first executor model

The review proposed one designated the development manager executor for the first command
slice. That proposal is retracted as current architecture. The historical
reasoning assumed a policy binding a stable executor principal/role. Other
account devices may receive chat
but cannot execute commands. Executor reassignment is an authenticated control
transition; pending commands are not silently failed over.

This trades availability for a much smaller security and metadata surface and
fits the macOS development host the development manager north star. An account-wide claim service remains
a later separately reviewed capability.

### Transport-independent replay

Commands should be `v2`-only in the first slice. `v1` chat must never become
executable input.

All accepted commands enter one recipient-account ledger keyed by command
protocol family, issuer safety identity, and command id. Identical authenticated
bytes return the existing state; changed bytes under the same id are permanently
rejected. Transport envelope replay namespaces remain separate, but cannot
bypass the command ledger through another device, epoch, or protocol wrapper.

### Canonical command execution states

```text
received -> validated -> rejected | pending_confirmation | ready
pending_confirmation -> ready | declined | cancelled | expired
ready -> claimed | cancelled | expired
claimed -> ready-before-dispatch | executing | cancelled-before-dispatch
executing -> completed | retryable | terminal_failure | outcome_unknown
retryable -> claimed
outcome_unknown -> completed | terminal_failure | manually_resolved
```

A claim binds the command id/digest, executor, policy generation, attempt id,
lease/fencing generation, and external idempotency key.

After the dispatch boundary, automatic retry is allowed only when the external
target supports the same stable idempotency key or a safe status query. Otherwise
the state becomes `outcome_unknown`; exactly-once execution is not claimed.

### Revocation and confirmation

Authorization is rechecked at acceptance, claim, and dispatch. Backend retrieval
revocation does not erase cached commands or external credentials. Revoked
unclaimed work is quarantined; in-flight/finished work follows honest state.

Confirmation must originate on a trusted local approval surface and bind the
exact command id, payload digest, capability, target, issuer, policy generation,
and expiry. It cannot come from the command sender, message text, STT, backend,
or inspector.

Always-confirm classes should include external communication, export/secrets,
destructive changes, financial actions, account/security/grant changes,
deployment/code execution, physical control, new destinations, and privilege
expansion. Bounded low-risk automations may use explicit visible policies with
scope, quota, expiry, and revocation.

### High-impact control consistency

Ordinary chat may accept the documented isolated-fork residual. High-impact
command-policy changes, executor appointment, and autonomous execution require
a witnessed/transparency-backed control head or must remain confirmation-only /
disabled. Two valid isolated control branches cannot both be allowed to create
autonomous command worlds.

### Command receipts and inspector

Use encrypted executor-signed coarse receipts. Allowed sender-visible states are
limited to accepted-for-evaluation, completed, not-completed, and
outcome-unknown. Never expose executor identity/count, claim/lease/executing
state, confirmation method, or per-device receipts.

Production command authority never uses an inspector token or debug mapping.
The first production design has no remote inspector access to command state.

## Historical Owner Decision Package And Current Disposition

1. **Split and pending:** selective custody omission remains an ordinary-chat
   availability question, with a recommendation to accept it for the smallest
   slice under strict non-claims. Isolated signed control forks are separately a
   confidentiality, integrity, and availability question; witnessing versus
   explicit residual acceptance remains pending. The historical command clause
   is downstream-only.
2. **Approved intent, clarified boundary:** at the signed removal linearization
   point, an enforcing backend revokes future list/page/subscribe/ack/share
   retrieval, including old ciphertext inside TTL. This is an API entitlement
   policy, not a defense against backend collusion; cryptographic
   confidentiality becomes effective per relationship after replacement-epoch
   adoption. Accept delayed old-epoch chat only with a non-backdateable
   authenticated immutable custody/order proof; until verified, quarantine or
   reject it. Proven post-cutoff old-epoch chat rejects. The stale-command
   clause is downstream-only.
3. **Withdrawn from M8-019:** designated executor, command keys, command replay
   ledger, protocol choice, and failover. No architecture is selected.
4. **Withdrawn from M8-019:** confirmation and ambiguous-side-effect behavior.
   Preserve only as conditional downstream safety research.
5. **Partly accepted / partly pending:** discontinuous recovery always changes
   the safety identity and aliases restore discoverability only. The exact
   old-root-reappearance conflict state machine remains pending. Authenticated
   `v2` cutover is terminal for old clients; pin restoration
   requires trusted state or contact reverification.
6. **Approved epoch portion:** keep seven days as a configurable first-slice maximum, not
   a guarantee; omit sender handling receipts initially; no production remote
   epoch inspector. The command-inspector clause is downstream-only.
7. **Approved:** validate 20/200 device tiers with durable progress but make no
   wall-clock removal/rotation SLA until measured against relationship counts.

## Active M8-019 Epoch Tests

- Every Wave 1 test remains required.
- Removal-state and enforcing-backend retrieval-entitlement races, including
  the colluding-backend residual and per-relationship replacement-epoch cutoff.
- Delayed old-epoch proof tests for sender backdating, backend withholding,
  branch conflict, and equivocation; without a verified non-backdateable proof,
  late old-epoch chat quarantines inertly or rejects.
- Recovery with same alias/new root, contact accept/reject, pin loss, and
  old-root return.
- Directional capability/cutover, old clients, stripping, reinstall, and cross-
  family duplicates.
- Retention/omission/cursor/UI non-claim and inspector-release sentinels.
- Fork freeze for sending, ordinary inbound acceptance, reconciliation, and
  processed acknowledgement; inert quarantine and losing-branch treatment.
- Typed payload encrypted-field and inert-quarantine negatives for rendering,
  preview, indexing, controller exposure, privileged handling, processed
  acknowledgement, and cross-schema coercion.

## Historical Conditional Downstream Tests

These tests are retained as research for M8-020 or later only if a selected
controller architecture requires them. They are not M8-019 gates:

- Chat-auth/receive-key rejection as command authority.
- Command substitution across capability, agent, recipient, policy, and control
  head.
- Same command across devices, epochs, and protocol wrappers.
- Crash at every acceptance/claim/dispatch/side-effect/outcome/receipt boundary.
- Lease expiry and executor races before and after dispatch.
- External targets with idempotency, status query, and no recovery mechanism.
- Revocation racing retrieval, confirmation, claim, dispatch, and outcome.
- Forked control heads issuing different command policies/executors.
- Confirmation replay/substitution and STT/inspector-supplied confirmation.
- Command expiry, tombstone lifetime, cancellation ordering, and clock skew.
- Stale-command rejection if a future selected command protocol has epochs or
  equivalent authority generations.

## Strong Decisions To Preserve

- Directional relationship epochs and protocol separation.
- Transferable manager and backend non-appointment.
- Future-only devices and prospective per-relationship removal.
- Distinct management, recovery, receive, and sender-auth authority; typed
  payload transport grants no downstream privilege.
- Discontinuous recovery reverification.
- Ack-independent bounded retention and no history/reinstall promise.
- Pin-loss blocking and no silent downgrade.
- Honest static-epoch, split-view, metadata, and transport-replay non-claims.

## Current Exact Next Step

Finish the epoch-only contract corrections, settle the pending selective-
omission and isolated-control-fork questions, and define the exact old-root-
reappearance state machine. Then run a fresh epoch-focused adversarial
integration review before implementation planning. Controller and command work
is routed to M8-020 and is not an M8-019 completion gate.
