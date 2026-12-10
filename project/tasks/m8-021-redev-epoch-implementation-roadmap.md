# M8-021 - ReDev Epoch Implementation Roadmap

## Metadata

- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-021-redev-epoch-implementation-roadmap
- **Depends on:** M8-019
- **Unblocks:** bounded epoch implementation, qualification, and live-validation tasks
- **Multi-Agent:** required after the collaborative direction is accepted
- **Created:** 2026-07-22
- **Updated:** 2026-07-22

## Why This Task Exists

M8-019 produced and reviewed the epoch contract, but accumulated far more
design and qualification history than one operational task should carry.
M8-021 converts that contract into a deliberately small implementation roadmap
without reopening M8-019 or pretending every recorded open parameter is needed
in the first slice.

## Scope

- Collaboratively select the smallest architecture-validating `v2` epoch slice
  worth implementing next.
- Decide which contract gates are hard prerequisites for that slice and which
  remain later production/deployment gates.
- Decide whether application candidate `0x8000`, SRPA candidate `0x8002`,
  candidate object `0x0006`, or additional registry allocations are required
  before implementation, rather than assuming they are.
- Define explicit implementation, qualification, and live-validation task
  boundaries with dependency order and completion criteria.
- Keep the existing per-device fanout path as the live baseline until an
  accepted downstream task deliberately replaces or fences it.

## Out of Scope

- Implementing backend, shared-core, Flutter, adapter, storage, or crypto code.
- Allocating another suite, object, family, prefix, schema, purpose, or provider
  value before the collaborative redev decision.
- Enabling `0x8001` in an ordinary or production runtime.
- Stable promotion or production-readiness claims.
- Production controller integration; that remains M8-020.
- Copying M8-019's entire open-parameter list into one successor task.

## Current Plan

1. Review the concise M8-019 closure handoff and normative contract boundaries.
2. Present the project owner with one recommended first slice and at most two viable
   alternatives, including security/product tradeoffs and device needs.
3. Record the accepted direction.
4. Use narrow design/adversarial reviews to pressure-test the accepted split.
5. Create only the downstream tasks needed for the accepted slice and update
   the board.

## Accepted Slice Direction - 2026-07-22

The project owner approved the recommended first implementation direction:

- one current device per participant/account as development scaffolding;
- one fresh `v2` direct relationship, not migration of existing `v1` state;
- a reduced bidirectional relationship-path bootstrap scaffold and ordinary
  messaging, without claiming the complete normative multi-device bootstrap;
- bounded static directional receive epochs under the accepted relationship-
  level hybrid;
- development-only runtime selection with the existing per-device fanout path
  left intact and still the live baseline;
- allocate and qualify only the application-suite, wire, and schema values the
  selected scaffold proves it needs.

The scaffold explicitly excludes fresh-account activation, SRPA suite
candidate `0x8002`, DeviceSet sibling provisioning, multi-device sender-shape
hiding, readable-history sync, recovery, contact/profile sync, controller
integration, production rollout, and stable promotion. Service-authority suite
`0x8001` remains assigned but ordinary/production runtime-rejected; this slice
does not enable it merely because it may need verified service evidence in a
later dependency.

This is implementation scaffolding, not the completed multi-device `v2`
milestone. A one-device-per-account pass cannot prove sender-side device-shape
hiding. Epoch mode may not replace or weaken the current live baseline until a
separate accepted follow-up implements sibling provisioning and passes the
required multi-device Windows/Android validation.

## Accepted Roadmap Guardrail

M8-021 authorizes only an isolated, release-excluded, one-current-device-per-
account `v2` relationship-path scaffold. It requires two pre-existing
development accounts with exactly one current enabled device each and creates
no account, grant, DeviceSet, provisioning identity, recovery, or service-
authority state.

The scaffold must use backend/project, procedure, storage, and build namespaces
disjoint from the live `v1` baseline. It permits no migration, import, fallback,
dual-send, cross-family retry, or shared relationship state. A failed `v2`
attempt fails closed. The existing per-device fanout remains the sole live and
default path.

No unassigned value may enter runtime, persistence, ordinary-code fixtures, or
transport. The complete minimal application-suite/wire/schema package must be
qualified and separately approved before integration. Service suite `0x8001`
remains qualification-only and ordinary-runtime rejected; SRPA `0x8002`
remains unassigned and rejected.

Completion of the downstream slice may prove only a bounded one-device
cryptographic relationship path and bidirectional messaging under explicit
finite development limits. It proves no multi-device correctness, sender-side
device-shape hiding, recovery, forward secrecy, post-compromise security,
production readiness, or complete `v2` conformance.

## Required-Now Versus Deferred Gates

Required before runtime integration:

- an exact isolated development profile and `protocol_schema_epoch`;
- pre-existing account/current-grant eligibility and canonical zero-sibling
  readiness semantics;
- exact canonical objects, registries, typed initial-chat payload, and vectors
  for the reduced invitation/bootstrap/open/message path;
- exact static epoch/sender-auth time, message, byte, overlap, retention, and
  terminal freeze/reset behavior;
- qualified and explicitly approved application suite `0x8000` package;
- exact-byte retry, durable replay-before-processed, stale-client rejection,
  and fail-closed conflict handling.

Deferred outside this roadmap:

- service suite `0x8001` runtime enablement, SRPA `0x8002`, candidate object
  `0x0006`, and fresh-account/service-authority integration;
- sibling provisioning, multi-device shape hiding, device addition/removal,
  routine successor epochs, recovery, history/backup, contact/profile sync,
  rebootstrap, and losing-branch recovery UX;
- controller payloads, groups, receipts, manual verification, production
  migration, stable promotion, and mature ratchet claims.

The scaffold may detect and freeze on conflict or expiry; it need not heal,
rotate, merge, or recover.

## Accepted Downstream Task Chain

M8-021 creates exactly five downstream tasks:

1. **M8-022:** freeze, qualify, and obtain explicit allocation approval for the
   minimal isolated one-device `v2` wire/application-suite package.
2. **M8-023:** implement the assigned package as a dedicated native Rust
   runtime with an opaque narrow Dart FFI boundary.
3. **M8-024:** implement the isolated backend `v2` relay/custody namespace and
   thin transport adapter without altering baseline fanout.
4. **M8-025:** implement the transport-independent client epoch state machine
   and dedicated protected local state.
5. **M8-026:** wire the release-excluded selector and run adversarial offline
   plus Windows/Android live qualification.

Each task owns one reviewable outcome, may touch at most two primary
architectural seams, and has at most eight completion criteria. If the chain
needs more than five tasks, account/provisioning/service-authority work, or
another product feature, work stops for a separate roadmap decision.

## Multi-Agent Plan

- **Disposition:** required after the project owner and the development manager select a direction.
- **Why:** The resulting split will touch cryptography, authority, storage,
  backend coordination, multi-device behavior, and live validation.
- **Suggested agents:**
  - **Role:** protocol slice reviewer
    **Task type:** design
    **Authority:** read-only; no commits
    **Scope:** identify the minimum coherent protocol state machines and wire
    artifacts needed by the selected slice.
    **Files:** normative contract, closure handoff, relevant architecture docs.
    **Return format:** required gates, deferrable gates, risks, proposed task
    boundaries.
  - **Role:** implementation-boundary reviewer
    **Task type:** review
    **Authority:** read-only; no commits
    **Scope:** map the selected slice across backend, shared core, adapter,
    Flutter, protected storage, and validation without designing code.
    **Files:** relevant code surfaces plus the accepted slice decision.
    **Return format:** dependency-ordered implementation surfaces and likely
    task boundaries.
  - **Role:** adversarial scope reviewer
    **Task type:** adversarial review
    **Authority:** read-only; no commits
    **Scope:** find hidden production claims, missing security gates, and task
    boundaries likely to recreate M8-019-sized scope.
    **Files:** proposed split and governing contract sections.
    **Return format:** `SHIP` or `REVISE`, with bounded findings.
- **Reconciliation:** the development manager reconciles the reviews with the project owner's accepted
  direction before creating downstream tasks. No agent may select architecture
  or milestone scope independently.

## Last Confirmed Checkpoint

- M8-019 is complete and its exact development-only SRAE `0x8001` assignment
  is recorded.
- Ordinary and production runtimes still reject `0x8001`.
- Application `0x8000`, SRPA `0x8002`, candidate object `0x0006`, remaining
  registries, runtime integration, and implementation are unallocated/open.
- The project owner approved the bounded one-device-per-account development scaffold
  recorded above. Review lanes now own protocol scope, implementation seams,
  and adversarial scope control before downstream tasks are created.

## Mechanically Known Successful Actions

- M8-019 qualification passed local, cross-provider, provenance, authority/
  state, macOS, Android, Windows, replay, tamper, and digest-only allocation
  review gates recorded in the closure handoff and task history.

## Confirmed Completed Work

- Normative architecture and boundaries are recorded.
- The directional relationship-epoch hybrid is the selected direction.
- Development-only service suite `0x8001` is assigned without runtime
  enablement.

## Uncertain / Pending Work

- Exact values, bytes, bounds, and qualification evidence belong to M8-022.
- No implementation task may start against guessed or candidate identifiers.

## Exact Next Step

Pick up M8-022. Freeze the exact isolated one-device development profile and
minimal canonical object census, qualify the complete application-suite
package, then present its digest-only allocation input for separate explicit
owner approval. Do not start runtime implementation or assign a value by
implication.

## Blockers / Questions

- None for closing M8-021. M8-022 owns all exact protocol-profile choices and
  must stop for explicit allocation approval before assigning `0x8000` or any
  required registry value.

## Relevant Files

- `project/handoffs/m8-019-closure-2026-07-22.md`
- `docs/account-conversation-epoch-contract.md`
- `docs/deferred-decisions.md`
- `project/board.md`

## Required Starting Context

- Read the closure handoff first.
- Read only the normative contract sections needed to compare the proposed
  first-slice options.
- Consult the M8-019 task record only for evidence or decision-history audit.

## External Lookup Policy

- `none` for the initial redev. Reopen official-doc lookup only when the
  accepted slice identifies a concrete missing provider or standards fact.

## Review Notes

- This task is a roadmap redev, not a new protocol-design epic.
- A downstream task is not `ready` until its hard prerequisites and accepted
  scope are explicit.
- Protocol, implementation-boundary, and adversarial reviewers all returned
  `REVISE`. Their environment-isolation, reduced-bootstrap, unassigned-value,
  exact-bound, and claim-limit findings are handled in the accepted guardrail
  and downstream task chain.
- The protocol review's eleven-task proposal was rejected as operationally too
  large. Its technical prerequisites were preserved inside the five capped
  outcomes instead.
- No review findings remain pending. No security finding was rejected; only the
  over-granular task count was rejected after preserving its gates.
- Final adversarial review of the actual M8-021 through M8-026 diff returned
  `SHIP`: exactly five tasks, two primary seams each, at most eight completion
  criteria each, coherent dependencies, and no unassigned-value or excluded-
  authority leak.

## Completion Criteria

- [x] the project owner approves one bounded first implementation slice or explicitly
      defers epoch implementation.
- [x] Required-now versus later gates are separated.
- [x] Remaining allocations are requested only when the accepted slice needs
      them.
- [x] Narrow downstream tasks have explicit dependencies, scope, completion
      criteria, and review/validation ownership.
- [x] Board and deferred-decision state match the accepted roadmap.

## Handoff / Recovery Notes

- Do not reopen M8-019. Its task file is historical evidence after closure.
- Keep M8-020 independent.
