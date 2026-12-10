# M8-018 - ReDev account-epoch architecture gate

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-018-account-epoch-architecture-gate
- **Depends on:** M8-017A
- **Unblocks:** retained ciphertext catch-up, readable history sync, contact/profile sync, recovery/account access, broader multi-device send/ack/retention semantics
- **Multi-Agent:** required
- **Created:** 2026-07-05
- **Updated:** 2026-07-05

## Why This Task Exists

M8-017A proved live Windows-to-Android established-message fanout through the
conservative per-device/protocol-lineage model. That gives sigRelay a working
baseline, but it also creates a fork in the road.

The current live path is close to Signal-style per-device fanout:

- sender resolves enabled recipient targets;
- sender encrypts one envelope per recipient device/protocol lineage;
- backend stores private per-target delivery custody;
- each device lists and acknowledges only deliveries targeted at its own
  reachability id and protocol lineage.

This is conservative and now dogfooded, but it makes recipient target shape a
normal sender-side protocol fact. Earlier M8 design notes identified
account/conversation epoch encryption as a serious alternative that may fit
sigRelay's account/private-route identity model better.

This task is the architecture gate before retained catch-up, history sync,
contact/profile sync, recovery, or broader multi-device semantics entrench the
per-device model.

## Core Question

Should sigRelay pay the cost to pivot from Signal-style per-device fanout to
account/conversation epoch encryption, and if yes, when?

This is a project owner and the development manager decision. Advisory agents provide evidence and
tradeoff analysis; they do not decide the architecture.

## Scope

- Read and reconcile the current M8 product/security decisions from M8-011,
  M8-012, M8-015, M8-016, M8-017, and M8-017A.
- Compare the cost, benefit, risk, and timing of:
  - staying with per-device/protocol-lineage fanout;
  - pivoting now to account/conversation epoch encryption;
  - keeping per-device fanout as a short-lived live baseline while freezing
    downstream retention/recovery/sync commitments until epoch architecture is
    mature;
  - a hybrid/transitional architecture with explicit migration boundaries.
- Identify which downstream features become easier, harder, safer, or riskier
  under each model.
- Identify irreversible or expensive-to-unwind choices to avoid until the
  decision is made.
- Produce a owner-facing decision brief with a clear trade-space, not a
  hidden agent verdict.

## Out of Scope

- Code implementation.
- Backend schema migrations.
- App/shared-core protocol changes.
- Finalizing credential login, recovery, contact sync, profile sync, readable
  history sync, encrypted backup, or request-phase fanout.
- Treating account-epoch encryption as automatically better because it hides
  device count.
- Treating Signal-style per-device fanout as automatically correct because it is
  familiar.

## Decision Output Format

The final M8-018 decision brief should answer:

- What do we gain by pivoting to account/conversation epochs?
- What do we lose compared with per-device endpoint fanout?
- What costs do we pay now and later?
- What risks do we accept if we stay per-device?
- What risks do we accept if we pivot?
- What would be expensive or impossible to unwind after retention/recovery/sync
  are built?
- What is the minimum normative contract needed before any implementation?
- Which downstream tasks are blocked, allowed, or need reframing?

The brief should include a decision matrix with at least:

- privacy benefit;
- security cost;
- implementation complexity;
- migration cost;
- recovery/history impact;
- fit with sigRelay identity model;
- risk of later regret.

## Reconciliation Rule

The development manager reconciles agent findings into a single tradeoff brief.
Agent output is advisory input only. The architecture decision is made in the
main the project owner and the development manager thread and written back into this task before any
implementation task starts.

## Last Confirmed Checkpoint

- M8-017A accepted live Windows-to-Android established fanout on 2026-07-05.
- sigRelay closeout commit: `d864914 docs(project): close M8 live fanout dogfood`.
- mcp-app-inspector false-positive hardening commit: `9aa64de Fix M8 live validation false positives`.
- Current branch for this task:
  `task/m8-018-account-epoch-architecture-gate`.

## Mechanically Known Successful Actions

- M8-017A final hardened recipe passed with
  `restoredEstablishedConversation=true`, validation message accepted over
  fanout, backend submitted, target accepted, and all submitted targets
  accepted.
- Android Bob poll/ack confirmed receiver handling after the Windows recipe.

## Confirmed Completed Work

- Task shell created.
- Advisory agents A-D completed read-only cost/benefit passes:
  - account-epoch pivot cost/benefit;
  - per-device baseline cost/benefit;
  - privacy/security adversarial review;
  - product/recovery semantics review.
- The development manager reconciled the advisory findings into the decision brief below.
- The project owner accepted the temporary direction after review:
  keep per-device fanout as the live-only baseline, freeze durable semantics
  that would entrench it, and create M8-019 to define the
  account/conversation epoch encryption contract before pivoting or rejecting
  the pivot.

## Reconciled Decision Brief

### Summary

M8-017A proves that the conservative per-device/protocol-lineage baseline works.
That baseline gives sigRelay concrete endpoint security and a live-tested
delivery path, but it makes recipient target shape a sender-side protocol fact.

Account/conversation epoch encryption could fit sigRelay's account/private-route
identity model better by making contacts send to an account or conversation
epoch instead of to a visible set of recipient endpoints. The cost is a real
protocol pivot: weaker device-level compartmentalization, much harder rotation
and recovery semantics, and a new backend-abuse class around ghost epochs,
membership rollback, and contact-visible epoch authentication.

The advisory consensus is not "pivot" or "do not pivot." It is:

- per-device is safer to promise narrowly today;
- account-epoch may fit the long-term product/privacy model better;
- retained catch-up, readable history sync, contact/profile sync, and recovery
  should not be built on top of M8 fanout until the project owner and the development manager explicitly
  decide whether per-device remains the long-term receive model.

The unacceptable middle is pretending either model gives both account-route
privacy and endpoint-level compartmentalization for free.

### Decision Matrix

| Dimension | Stay per-device/protocol-lineage fanout | Pivot to account/conversation epochs |
|---|---|---|
| Privacy benefit | Keeps device inventory private from public tables, but established senders can infer approximate enabled target count and target churn. | Hides normal recipient device count/shape from established senders and better matches "send to account/route." |
| Security cost | Better endpoint compartmentalization; compromise is naturally scoped to one device/protocol lineage. Backend target omission remains hard to prove without exposing inventory. | Compromise blast radius grows to the account/conversation epoch until rotation. Removed devices may decrypt captured old-epoch ciphertext if material was copied. |
| Implementation complexity | Already implemented and live-proven. Complexity grows across per-target idempotency, partial acceptance, retries, retention, ack, and disable races. | Requires a normative epoch contract before code: epoch identity, membership, rotation, contact authentication, share distribution, replay/rollback defense, and ratchet safety. |
| Migration cost | Low now. High later if retention/recovery/sync harden per-device delivery rows as durable semantics. | High now because current CRDH/protocol-lineage/private-custody fanout is real and would need coexistence or replacement. Lower regret if done before downstream durable features. |
| Recovery/history impact | Honest but harsh: new devices do not naturally gain readable old history; recovery remains separate. | May support cleaner account-level recovery/history language later, but only if backup/sync/epoch rotation are designed. Must not imply server-restorable history. |
| Fit with sigRelay identity model | Operationally solid, but "send to account" remains a UI abstraction over endpoint fanout. | Stronger fit for account/private-route identity: contacts relate to account/conversation epoch, devices are trusted terminals. |
| Risk of later regret | Metadata leakage and semantic mismatch may become permanent if downstream features depend on per-device rows. | Protocol complexity may delay useful features and weaken endpoint isolation if the epoch contract is rushed. |

### Benefits Of Pivoting

- Hides enabled trusted-device count and shape from established senders.
- Fits sigRelay's account/private-route model more cleanly than exposing device
  targets to sender clients.
- Avoids entrenching `reachabilityId` and `protocolLineageId` as the long-term
  receive unit before retention, history, recovery, and sync.
- Makes future product language around "send to this account/conversation"
  easier to keep honest.
- May simplify logical retained-history semantics if ciphertext is tied to a
  conversation/account epoch rather than N endpoint envelopes.

### Costs Of Pivoting

- It is a protocol pivot, not a DTO reshuffle.
- Requires secure per-device epoch-share distribution and protected local epoch
  material storage.
- Requires contact-visible epoch authentication, rollback/fork detection, and
  membership proofs.
- Requires explicit rotation triggers for add-device, disable/revoke, recovery,
  key suspicion, and device loss.
- Makes backend ghost-epoch and ghost-membership attacks central design risks.
- Weakens device-level attribution unless a separate authorship layer is added.
- Delays retained catch-up, readable history sync, contact/profile sync,
  recovery, and broader multi-device semantics until the contract is written.

### Benefits Of Staying Per-Device

- Already implemented and live-proven by M8-017A.
- Has concrete security boundaries: each device has its own protocol identity,
  prekeys, lineage, reachability, delivery rows, and ack state.
- Disable/revoke is easier to enforce per endpoint through resolve, submit,
  list, and ack paths.
- Does not require backend-held or backend-mediated account epoch material.
- Matches existing CRDH/contact-route machinery and preserves compatibility
  with the current established-send path.
- Allows retained delivery to be described narrowly as ciphertext addressed to a
  device after activation.

### Costs Of Staying Per-Device

- Established senders can infer approximate enabled recipient device count from
  target count and target behavior.
- Stable target-handle/protocol-lineage behavior can leak additions, removals,
  rotations, and long-term device shape to established contacts.
- Sender-side complexity grows with recipient device count.
- Per-device catch-up, retention, ack, deletion, and disable races become
  first-class complexity.
- Recovery/history sync remain separate hard problems; per-device fanout does
  not naturally make a new device able to read old history.
- Debug/inspector tooling keeps a permanent redaction burden around reachability
  ids, protocol lineages, target keys, delivery ids, and fanout evidence.

### Irreversible Or Expensive-To-Unwind Choices To Avoid

- Do not build retained ciphertext catch-up on per-device delivery rows until
  the receive model is accepted.
- Do not build readable history sync by replaying or aggregating per-device
  fanout deliveries as the durable history contract.
- Do not build recovery flows that restore or reinterpret per-device protocol
  lineage state as account recovery.
- Do not expose device count, target order, per-device delivery status, or target
  churn through public, semi-public, debug, or UX surfaces.
- Do not make user-facing claims about full history sync, account recovery,
  remote wipe, or server-restorable messages before those contracts exist.
- Do not blur request-phase non-enumeration with established-route fanout.

### Minimum Contract Before Account-Epoch Implementation

- Define account epoch vs conversation epoch as the receive unit.
- Define epoch id/version, key derivation, ciphertext headers, AAD, and sender
  validation rules.
- Define membership authority: who can add/remove devices and who can rotate
  epochs.
- Define contact-visible authentication for epoch changes, rollback, forks, and
  suspicious rotations.
- Define per-device encrypted epoch-share distribution without backend plaintext
  custody.
- Define ghost-device and ghost-epoch prevention.
- Define rotation triggers and race-window behavior for in-flight messages.
- Define send/list/ack/retention semantics: logical message id, device delivery
  state, account ack vs device ack, offline devices, and disabled-device
  behavior.
- Define migration/coexistence with current per-device fanout and existing
  ciphertext.
- Define debug/inspector redaction rules for epoch ids, membership proofs,
  device shares, rotation evidence, and target-like count or churn oracles.

### Product Semantics To Preserve

- Per-device can honestly promise: enabled trusted devices receive future
  established messages addressed to them.
- Account-epoch can honestly promise: contacts send to the account/conversation
  epoch, and current trusted terminals receive epoch material.
- Disable/remove-device must not be described as remote wipe, instant deletion,
  or retroactive access removal in either model.
- Recovery must not imply server-held private keys, readable old history, or all
  devices becoming recoverable by default.
- Account-epoch message authorship is naturally account-level unless sigRelay
  deliberately adds separate device-authorship signatures.

### Candidate Outcomes for the project owner and the development manager

1. **Stay per-device long-term.**
   Accept sender-visible target shape as intentional debt/tradeoff. Proceed to
   retention/recovery/sync only after documenting the product wording and privacy
   boundaries.

2. **Pivot now to account/conversation epochs.**
   Freeze downstream retained catch-up/history/recovery/contact sync and create
   a normative account-epoch contract task before more implementation.

3. **Keep per-device as live-only baseline, freeze durable semantics.**
   Continue using M8 fanout only for live established delivery while explicitly
   blocking retention, readable history sync, contact/profile sync, and recovery
   until the epoch contract is mature or rejected.

4. **Hybrid/transitional path.**
   Preserve per-device as a compatibility transport for existing/live messages,
   but design new durable account/history/recovery semantics around an explicit
   epoch model. This needs sharp boundaries so the models do not quietly merge.

## Uncertain / Pending Work

- Full epoch architecture is not accepted yet; M8-019 must define the contract.
- Per-device fanout remains accepted only as the live established-delivery
  baseline, not as the durable retention/recovery/history architecture.

## Exact Next Step

No remaining action in this closed task. Its accepted requirements and claim
limits retain their scope; use the board and M8-023 for the current
cleanup/rebuild assignment. Historical execution directions are preserved in Git.

## Blockers / Questions

- No M8-018 blocker remains.
- M8-019 blocks retained catch-up, readable history sync, contact/profile sync,
  recovery, and broader multi-device durable semantics.

## Relevant Files

- [account-epoch-encryption-design](../../docs/account-epoch-encryption-design.md)
- [deferred-decisions](../../docs/deferred-decisions.md)
- [request-phase-encryption-design](../../docs/request-phase-encryption-design.md)
- [identifier-privacy-model](../../docs/identifier-privacy-model.md)
- [m8-011-redev-account-access-product-model](m8-011-redev-account-access-product-model.md)
- [m8-012-define-trusted-device-enrollment-completion-contract](m8-012-define-trusted-device-enrollment-completion-contract.md)
- [m8-015-established-route-trusted-device-fanout](m8-015-established-route-trusted-device-fanout.md)
- [m8-016-private-custody-established-fanout-backend](m8-016-private-custody-established-fanout-backend.md)
- [m8-017-app-shared-core-established-fanout](m8-017-app-shared-core-established-fanout.md)
- [m8-017a-automate-live-established-fanout-dogfood](m8-017a-automate-live-established-fanout-dogfood.md)
- `backend/spacetimedb/module/src/index.ts`
- `packages/shared_core/lib/src`
- `apps/flutter_app/lib/src`

## External Lookup Policy

- `no-external-lookup`
- Use local docs and code. External cryptography or Signal docs are not needed
  for the first cost/benefit pass unless the project owner explicitly asks.

## Completion Criteria

- [x] Advisory agents complete read-only cost/benefit analysis.
- [x] the development manager reconciles findings into one decision brief.
- [x] the project owner and the development manager decide the architecture direction or an explicit
      temporary freeze/hybrid path.
- [x] Decision and non-goals are written into this task and related docs.
- [x] Board status reflects the accepted outcome and next task split.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.
