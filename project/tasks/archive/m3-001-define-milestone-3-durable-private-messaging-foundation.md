# M3-001 — Define Milestone 3 durable private messaging foundation

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m3-001-define-milestone-3-durable-private-messaging-foundation
- **Depends on:** M2-001, M2-008
- **Unblocks:** M3-002, M3-003, M3-004, M3-005, M3-006, M3-007
- **Created:** 2026-04-19
- **Updated:** 2026-04-30

## Why This Task Exists
- After M2 was clarified as the proper Signal-protocol milestone, the previously drafted durability/persistence/retention milestone still remains valuable, just later in the order.
- This task exists as the parked definition for the milestone focused on durable local storage, bounded encrypted retention behavior, and broader device/account realism after the first real protocol layer exists.

## Scope
- Define Milestone 3 against the completed M2 Android ↔ Windows live-validation baseline rather than against older Milestone 1 assumptions.
- Turn M3 into an implementation-ready durable private messaging foundation milestone with explicit acceptance criteria, non-goals, and ordered downstream tasks.
- Keep the privacy model intact: backend-visible state stays coordination/public/bootstrap/ciphertext only, while readable plaintext history remains device-local.
- Place durable local readable-history persistence first, then bounded replay/reconciliation, then broader account/device continuity, error surfacing, controlled toolchain freshness, and milestone validation.

## Out of Scope
- Product-code implementation work in this task.
- Claiming full production Signal parity, polished backup/recovery, or full multi-device synchronization.
- Moving plaintext history, private keys, or session state onto the backend.
- Reframing sigRelay as a general assistant messaging channel milestone; that long-term direction is allowed as future context, not as M3 scope.

## Current Plan
1. Lock M3 to the post-M2 validated baseline.
2. Define what M3 must prove and what it explicitly still does not claim.
3. Create the downstream task set in execution order so implementation can start without re-scoping the milestone again.

## Last Confirmed Checkpoint
- The project owner explicitly resumed sigRelay work on 2026-04-30 after M2-008 completed live validation.
- M2 is now far enough through real Android ↔ Windows validation to scope M3 against the post-protocol baseline.
- Durable local readable-history storage should be treated as an early post-M2 priority, not a vague long-term nice-to-have.
- M2-008 already proved retained-ciphertext delayed receive and protocol-state continuity, but readable plaintext history is still backed by the Flutter `InMemoryReadableHistoryStore`.

## Confirmed Completed Work
- M3 is now defined as the first **durable private messaging foundation** milestone after the validated M2 Signal-protocol slice.
- The milestone is now grounded in six concrete downstream tasks that start with device-local readable-history persistence and end with milestone-level validation.
- The board, task files, and top-level status framing can now consistently describe M2 as done and M3 as the active implementation focus.

## Milestone 3 Contract
Milestone 3 turns the validated M2 protocol slice into an honest durable private messaging foundation without abandoning the project privacy boundaries.

It must prove:
- readable plaintext history can persist locally across app restart on-device without becoming ordinary server-recoverable state
- retained encrypted backend envelopes can still support delayed receive/catch-up within a bounded window without causing duplicate local history or replay confusion
- the app model becomes more realistic about account/device continuity for delayed catch-up and future multi-device work, without pretending full multi-device fanout is solved
- validation/debug error behavior is separated from normal-user error surfacing enough that transient infrastructure noise no longer dominates the normal conversation experience
- the M2 validation stack can survive a controlled toolchain/dependency freshness pass rather than depending on frozen accidental versions

## Recommended Exact M3 Scope
1. **Device-local readable-history persistence first**
   - replace the current in-memory readable-history path used by the Flutter/shared-core messaging slice with a real local persistence seam suitable for normal restart behavior
   - keep plaintext readable history on-device rather than server-recoverable

2. **Bounded encrypted retention and replay reconciliation**
   - preserve the bounded encrypted retention direction already documented in `docs/deferred-decisions.md`
   - define how locally persisted readable history, inbound/outbound acknowledgments, retained ciphertext replay, and duplicate decrypt avoidance fit together after restart or delayed reconnect

3. **Account/device continuity realism**
   - harden the single-device implementation path so delayed catch-up and future additional-device work have a cleaner seam
   - keep endpoint/account modeling honest without exposing public device inventory or broadening backend trust

4. **Normal-vs-validation error surfacing**
   - stop treating raw transport/poller/runtime failures as the default normal-user conversation experience
   - keep raw details available in validation/diagnostic mode for live troubleshooting

5. **Controlled toolchain freshness**
   - run a documented, audited update pass guided by `docs/toolchain-freshness-workflow.md`
   - validate the messaging stack after updates instead of performing a blind version jump

## Explicit M3 Non-Goals
- Full production-ready Signal-clone completeness.
- Full multi-device send fanout, device management UX, or backup/recovery product design.
- Groups, attachments, search, push notifications, anti-spam/message-request design, or broader social/discovery work.
- Sealed sender, polished trust verification UX, or advanced account recovery guarantees.
- Any claim that the backend stores readable chat history or that server retention is meant to become a permanent archive.

## Privacy / Security Boundaries Preserved By M3
- Backend-visible state remains limited to account/endpoint coordination, public bootstrap material, bounded retained ciphertext envelopes, and delivery metadata.
- Private keys, session state, trust decisions, and readable plaintext history remain client/device-local.
- M3 improves durability and realism without turning the backend into the plaintext source of truth.

## What M3 Is And Is Not Claiming
M3 claims a stronger private-messaging foundation on top of the real M2 protocol path: local readable-history durability, honest replay/reconciliation, more realistic device continuity seams, calmer normal-user error behavior, and a controlled maintenance pass.

M3 does **not** claim full Signal parity, permanent archival semantics, full backup/recovery, or finished multi-device behavior. It also does not change the core privacy posture that readable history is device-local and the backend is ciphertext/coordination only.

## Acceptance Criteria
- The milestone/task docs clearly state that M2 is complete and M3 is the durable private messaging foundation milestone.
- The first practical M3 priority is device-local readable-history persistence, and the downstream tasks reflect that order.
- Bounded encrypted retention/replay reconciliation, account/device continuity realism, normal-vs-validation error surfacing, and controlled toolchain freshness are each represented as concrete downstream work.
- The milestone definition and downstream tasks do not overclaim production Signal parity or weaken the documented privacy/security boundaries.
- `project/board.md` and the new `project/tasks/m3-*.md` files line up coherently.

## Ordered Downstream Task Set
1. **M3-002 — Implement device-local readable-history persistence**
   - replace the in-memory readable-history path with a real local persistence layer that survives restart without server-readable plaintext history
2. **M3-003 — Reconcile local history with bounded encrypted retention**
   - make retained-envelope catch-up, replay, acknowledgments, and duplicate suppression coherent against the new local history path
3. **M3-004 — Add account/device continuity seams for delayed catch-up**
   - tighten account/endpoint continuity semantics for realistic delayed reconnect and future multi-device evolution
4. **M3-005 — Separate normal-user errors from validation diagnostics**
   - classify transient runtime errors and stop treating raw validation noise as the default product experience
5. **M3-006 — Run controlled toolchain freshness pass for M3**
   - execute the documented upgrade workflow across the relevant toolchain/dependency families with recorded validation
6. **M3-007 — Validate durable private messaging foundation**
   - re-run the real Android ↔ Windows messaging path against the M3 baseline and record honest results/remaining limits

## Exact Next Step
- Execute `M3-002` to replace the current in-memory readable-history path with real device-local readable-history persistence.

## Blockers / Questions
- No blocker for closing this milestone-definition task.
- Future implementation tasks must stay careful around account/device semantics so the project does not accidentally imply full multi-device support too early.

## Relevant Files
- `README.md`
- `docs/architecture.md`
- `docs/deferred-decisions.md`
- `docs/toolchain-freshness-workflow.md`
- `project/board.md`
- `project/tasks/m2-008-validate-rust-bridge-signal-path.md`
- `project/tasks/m3-001-define-milestone-3-durable-private-messaging-foundation.md`

## Completion Criteria
- Milestone 3 has a concrete contract, acceptance criteria, non-goals, and ordered downstream implementation tasks.
- The downstream task files exist and align with the board.
- Repo docs do not still present M2 as the active planning focus.

## Handoff / Recovery Notes
- Start M3 from the narrow honest M2 baseline: real Signal-style client protocol path is done, but durable readable history and calmer product behavior are not.
- Protect the privacy boundary while improving durability. If an implementation shortcut would make the backend the plaintext source of truth, stop and re-scope instead.
