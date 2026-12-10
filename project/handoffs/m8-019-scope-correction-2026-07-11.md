# M8-019 Scope Correction - 2026-07-11

## Status And Provenance

The project owner corrected a category error after the Wave 2 reconciliation. The
reviews had allowed a likely local dogfood deployment to harden into sigRelay
protocol architecture. This handoff is the durable canonical disposition.

M8-019 remains in progress and no epoch implementation is authorized.

## Corrected Boundary

- `mcp-app-inspector` is debug/validation tooling only. It uses fixed typed
  verbs, explicit arming, release gates, bounded evidence, and no production
  authority.
- A future production controller integration is generic and provider-neutral.
  It requires its own pairing, typed app-owned grants, consent, visibility,
  revocation, audit, and privacy contract.
- local agent tooling is one possible controller implementation.
- The local assistant instance is one local persona/deployment/dogfood instance. It is never a
  sigRelay protocol role, executor class, principal type, grant type, or
  dependency.
- M8-019 owns relationship-epoch messaging only. It binds typed payload identity
  and schema and guarantees that chat authorship cannot elevate privilege. It
  does not choose command envelopes, executors, ledgers, confirmation, or
  external side-effect behavior.

Governance references to the project owner and the development manager remain valid where they name
the project decision owners.

## Review Dispositions

- Wave 1 epoch findings remain valid implementation blockers.
- Wave 1/2 command material is preserved as conditional downstream controller/
  automation safety research.
- The designated the development manager executor recommendation is explicitly retracted as
  architecture; it is not renamed to a generic executor decision.
- Command protocol family, executor topology, replay ledger, confirmation
  classes, and ambiguous-side-effect rules are unselected and moved to M8-020
  redev or later.
- Cross-domain separation, typed payload binding, unknown-type fail-closed
  behavior, and no privilege elevation remain normative M8-019 requirements.

## Accepted M8-019 Decisions

- At the signed removal linearization point, an enforcing backend immediately
  revokes every future list, page, subscription, acknowledgement, and share-
  retrieval right, including old ciphertext still inside TTL. This is an API
  entitlement policy, not protection against a colluding backend serving old
  ciphertext to a removed device that retains an old key. Cryptographic future-
  message confidentiality becomes effective per relationship after replacement
  epoch adoption. Cached or already in-flight material cannot be erased.
- Ordinary old-epoch chat may be accepted and marked delayed/pre-security-change
  only with a non-backdateable authenticated immutable custody/order proof that
  binds the exact envelope before the terminal cutoff. Sender timestamps are
  insufficient. The exact proof remains an implementation blocker; until it is
  verified, late old-epoch chat quarantines inertly or is rejected. Proven post-
  cutoff old-epoch chat is rejected.
- Seven days is a configurable first-slice custody maximum, not a delivery,
  reinstall, recovery, history, or availability guarantee.
- The first epoch slice exposes no sender delivery/read/handled receipts and no
  production remote epoch inspector.
- Rotation must validate durable progress at the 20/200-device tiers. No
  wall-clock completion SLA is claimed before measurement against representative
  relationship counts.

## Pending M8-019 Decisions

1. **Selective custody omission:** require authenticated detection, or accept it
   as an undetectable ordinary-chat availability residual for the smallest slice
   under strict delivery/synchronization non-claims. Current recommendation:
   accept the residual initially while detecting observable rollback, gaps, and
   split views.
2. **Isolated signed control forks:** require witnessing/transparency, or
   explicitly accept the confidentiality, integrity, and availability residual.
   This must not be collapsed into the custody-omission decision.
3. **Old-root reappearance:** define the exact post-discontinuous-recovery state
   machine. Silent merge or rollback is forbidden while unresolved; no branch
   preference is inferred here.

All other Wave 1 epoch construction blockers remain open, including canonical
control state, exact cryptographic transcripts, manager transfer/takeover,
sender-auth lifecycle, entitlement/cursor semantics, numeric epoch limits,
ratchet disposition, and migration state machines.

## Downstream Research Route

M8-020 will compare, without selecting in advance:

- an app-local paired production-controller API;
- capability-scoped consumption of ordinary messages;
- optional typed command envelopes;
- a deliberately reviewed combination.

Wave 2 command-safety findings may be imported conditionally after a controller
architecture is selected. `mcp-app-inspector` must never be promoted into that
production trust plane.

## Exact Next Step

Finish the epoch-only contract corrections, settle the selective-omission and
isolated-control-fork owner questions, and define the old-root-reappearance
state machine. Then run a fresh epoch-focused adversarial integration review.
Controller/command work is not an M8-019 completion gate.
