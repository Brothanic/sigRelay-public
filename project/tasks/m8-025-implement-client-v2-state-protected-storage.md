# M8-025 - Implement client v2 state machine and protected storage

## Metadata

- **Status:** planned
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-025-implement-client-v2-state-protected-storage
- **Depends on:** M8-022 and M8-023
- **Unblocks:** M8-026
- **Multi-Agent:** required
- **Created:** 2026-07-22
- **Updated:** 2026-07-30

## Objective

Build a transport-independent one-device bootstrap/open/message state machine
with crash-safe, dedicated protected local state.

## Scope

- Add new shared-core epoch ports/models/state machines; leave the existing
  `MessagingCoordinator` and fanout state untouched.
- Persist exact-byte outbox material, transcript state, role-separated pins and
  keys, static directional epochs, replay state, and terminal freeze reason.
- Preserve the reserved first reply but emit it as an ordinary envelope only
  after both directions are locally open.
- Enforce exact-byte retry and atomic decrypt + durable replay + readable-
  message commit before allowing processed acknowledgement.
- Use a dedicated protected namespace bound to account and reset generation;
  do not reuse libsignal protocol state or readable history as the replay
  ledger.
- Detect and freeze on every in-scope malformed, stale, fork, pin-loss,
  expiry, usage-bound, or storage-binding conflict.

## Primary Seams

- Shared-core transport-independent epoch state machine.
- Flutter protected local epoch storage.

## Completion Criteria

- [ ] Every legal transition and illegal transition has a deterministic test.
- [ ] Crash/restart at each durability boundary preserves exact retry and never
      processes ambiguous state.
- [ ] Reserved-first-reply behavior cannot establish or emit early.
- [ ] Duplicate, replay-with-changed-bytes, stale/lower head, sibling initial
      head, wrong role/direction, and malformed bytes freeze or reject exactly.
- [ ] Account/reset-generation mismatch makes stored epoch state inert.
- [ ] Processed acknowledgement cannot precede durable replay and readable
      message state.
- [ ] Existing libsignal/fanout storage and shared-core tests remain unchanged.
- [ ] Independent state/storage review has no pending or rejected findings.

## Carried Requirement From M8-023 Step 3 (Owner Decision D5, 2026-10-14)

M8-023 step 3 accepted a residual that this task must close. Treat it as an
explicit completion item, not background.

**The residual.** An attacker who can rewrite local storage and recompute the
unkeyed digests can make a coordinated rewrite. They change a current-invitation
value in both the stored invitation core and its matching identity/key-history
entry. Step 3 parse/rehydration accepts such a stage.

**Why it is accepted for now.** It is claimed to be rejected later, as
unauthenticated, at provider/transcript work or by the peer. M8-023 step 3a-1
verification substantiates that claim. Older history entries carry the same
residual: decision D3, finding F-18.

- [ ] Coordinated invitation/history rewrites, including the older history
      entries of D3/F-18, are detected before provider work. Detection uses a
      keyed or otherwise independent integrity reference bound to the protected
      namespace. Every rewritten value class has a deterministic test.

- [ ] **Blocking gate (manager decision D6, 2026-10-14).** Do not wire any
      production path that loads or rehydrates stored invitation, reply or
      control stages until both of the following hold.

      1. The inviter's reply public key and control public key are checked
         against the integrity reference above before anything is sealed to
         them. The same applies to the other current-invitation and history
         values.
      2. Deterministic tests show that:
         - the responder's reply is never sealed to a rewritten reply key;
         - its control contribution is never sealed to a rewritten control key;
         - an attacker who controls both storage and the relay cannot re-seal a
           contribution and have it accepted.

      Without this gate, a storage attacker can redirect and read the
      responder's private reply. Today this is latent, because no production
      loader exists.

- [ ] **Peer progress after a coordinated rewrite (owner decision D7,
      2026-11-07).** M8-023 step 3a found and execution confirmed one case
      outside the D5 condition.

      **The case.** A coordinated broader C7 rewrite on lane IR0, the
      initiator's control-key nonce, leads to this sequence:
      1. The parser accepts the rewritten stage.
      2. The honest responder accepts row 0 and seals row 1.
      3. The rewritten initiator rejects row 1 before HPKE open.

      **The impact.** The peer does wasted work, then desynchronizes: a denial
      of service. It gives no confidentiality or peer-authenticity gain beyond
      the storage sabotage itself.

      **The decision.** The owner accepted this as an extension of the D5
      residual, to be closed here. The integrity reference above must detect
      the rewrite at load, before anything is published.

      **The test.** The test
      `m8_023_3a2b_p4_r2_ir_p0_c07_control_key_nonce` currently asserts that
      the peer accepts row 0. When this task lands, it must change to assert
      rejection before publication. The D6 gate stays blocking until then.

Authority: the management workspace records
the private manager evidence for decisions r7 D5, r8 D6 and r12 D7.

## Deferred Platform Boundary

M8-025 must keep protected-storage and key-custody behavior behind explicit
platform ports. It does not claim or require Linux/iOS qualification. Future
Linux and iOS custody, lifecycle, migration, backup, and live-device gates are
defined in `docs/deferred-linux-ios-enablement-qualification.md`.

## Exact Next Step

M8-022 froze and assigned the exact state transitions on 2026-07-23. Keep this
task planned until M8-023 exposes the assigned native operations.
