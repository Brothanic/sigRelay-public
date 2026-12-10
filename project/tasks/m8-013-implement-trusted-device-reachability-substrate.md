# M8-013 — Implement trusted-device reachability substrate

## Metadata
- **Status:** done
- **Autonomy Class:** 3
- **Owner:** development manager and implementation worker
- **Branch:** task/m8-013-implement-trusted-device-reachability-substrate
- **Depends on:** M8-012
- **Unblocks:** M8-014 joining-device logged-in completion, M8-015 established-route fanout
- **Multi-Agent:** required
- **Created:** 2026-06-27
- **Updated:** 2026-06-27

## Why This Task Exists

M8-012 accepted that a second trusted device must become a real logged-in
messaging device, not just an account-authority holder.

The backend currently has a single account-wide `accountEndpoint` and
account-level request seal target shape. Reusing those seams for a joining
trusted device would replace or blur old-device reachability instead of creating
private multi-device reachability.

This task creates the backend substrate needed before the app can honestly
complete trusted-device login.

## Scope

- Add backend-private trusted-device reachability storage keyed by account,
  enabled `user_device` grant, and device/protocol reachability id.
- Add signed account-authority procedure(s) to register or refresh one
  device-owned reachability publication.
- Bind signatures to account id, grant id, key id, environment, operation kind,
  reachability id, and publication material.
- Gate registration/refresh on an enabled `user_device` grant.
- Store public bootstrap material and request-inbox public target material only
  as private backend reachability/routing data.
- Preserve legacy single-endpoint behavior for existing flows until downstream
  fanout tasks intentionally migrate readers.
- Add tests and contract sentinels proving no public/safe-client-readable device
  graph, count, label, platform, last-seen, grant inventory, enabled status, or
  recovery role is exposed.

## Out of Scope

- Flutter joining-device UI or local state conversion.
- Established-message multi-device fanout.
- Request-phase multi-device fanout.
- Retained ciphertext catch-up or per-device ack semantics.
- Public device inventory, synced device list UX, remote wipe/logout, or
  transitive add/disable authority.
- Replacing all `accountEndpoint.accountId` reads in one broad refactor.

## Current Plan

1. Inspect current backend account endpoint, request seal target, authority
   grant, disable, and default-alias procedures.
2. Design the narrow private reachability table/procedure names and payload
   shape inside the existing SpacetimeDB module style.
3. Implement signed register/refresh with enabled-grant gating and replay
   protection using the existing account-authority verifier patterns.
4. Add focused runtime tests and source contract sentinels for privacy,
   disabled-grant rejection, replay/stale counter rejection, and compatibility.
5. Update backend docs/task notes with the exact compatibility boundary for
   downstream M8 tasks.

## Multi-Agent Plan

- **Disposition:** required
- **Why:** This task introduces private backend state and signed authority paths
  that affect account/device trust, routing privacy, and later protocol fanout.
- **Suggested agents:**
  - **Role:** backend implementation worker
    **Task type:** implementation
    **Authority:** may edit `backend/spacetimedb/module/src/index.ts`,
    `backend/spacetimedb/module/test/*.mjs`, and directly related backend docs;
    may run backend tests; no commits
    **Scope:** implement the private trusted-device reachability substrate,
    signed register/refresh procedure, enabled-grant gates, replay protection,
    and focused tests.
    **Files:** `backend/spacetimedb/module/src/index.ts`,
    `backend/spacetimedb/module/test/m7_provisioning_runtime_test.mjs`,
    `backend/spacetimedb/module/test/m5_message_request_contract_test.mjs`,
    `backend/spacetimedb/module/README.md`,
    `project/tasks/m8-012-define-trusted-device-enrollment-completion-contract.md`,
    this task file.
    **Return format:** changed files, schema/procedure summary, tests run,
    known compatibility limits, and any blockers.
  - **Role:** privacy/security reviewer
    **Task type:** adversarial review
    **Authority:** read-only; may run focused tests; no commits
    **Scope:** review the resulting diff for public inventory leakage,
    grant/reachability enumeration, disabled-grant bypass, replay/cross-grant
    misuse, and accidental request-phase privacy weakening.
    **Files:** backend diff, `backend/spacetimedb/module/src/index.ts`,
    backend tests, M8/M4/M5 task docs.
    **Return format:** ordered findings by severity, explicit false positives,
    required fixes before landing, and residual risks allowed by M8-012.
- **Reconciliation:** the development manager verifies the diff, resolves review
  findings, runs gates, and updates board/task state before reporting complete.
- **Role clarity rule:** each agent must be launched with the matching role
  entry above. The implementation worker owns backend code; the reviewer is
  adversarial and read-only.

## Last Confirmed Checkpoint

- M8-012 accepted the private reachability substrate direction and documented
  that the current backend single endpoint shape cannot become multi-device
  reachability by simple reuse.

## Mechanically Known Successful Actions

- Current backend provisioning, authority-only pairing, disable, and default
  alias tests existed before this task.
- First native backend worker launch, Huygens
  loaded initial context but made no
  repo edits and ran no tests because the native tool relay failed with
  `Native hook relay unavailable`. Treat as runtime infrastructure noise, not a
  repo blocker.
- Second native backend worker launch, Ampere
  passed `pwd` and clean
  `git status --short` relay smoke, then hit `Native hook relay unavailable` on
  required file reads. It made no edits and ran no tests.
- Follow-up read-only relay diagnostics passed after the runtime failure:
  - local agent tooling subagent diagnostic completed initial reads, delayed reads after
    about 20 seconds, delayed backend reads after about 45 seconds, and final
    clean `git status --short`.
  - coding agent native `spawn_agent` diagnostic repeated the same delayed sigRelay
    filesystem-read pattern and also completed with a clean working tree.
- Third native backend worker launch, Hilbert
  passed `pwd`,
  `git status --short --branch`, and this task read, then hit
  `Native hook relay unavailable` while attempting parallel backend context file
  reads. It made no edits and ran no tests.
- Follow-up coding agent native diagnostic Parfit
  successfully completed the same
  worker-style backend context reads sequentially, waited about 15 seconds, and
  finished with a clean branch status. Treat the current native relay issue as
  fragile around worker launches/parallel reads rather than universally broken.
- Fourth native backend worker launch, Bohr
  ran with strict relay-smoke-first
  and sequential-read/no-parallel-tool-call instructions.
- Backend implementation pass in this session completed the required startup
  smoke and context reads sequentially, hit no `Native hook relay unavailable`
  failures, made the backend diff, and validated it with focused and full
  backend module tests. No commit was made.
- coding agent native privacy/security reviewer Kepler
  failed before review at the initial
  `git status --short --branch` step with `Native hook relay unavailable`; no
  findings were produced.
- local agent tooling subagent privacy/security reviewer
  (private review record)
  completed
  read-only review. It found two landing blockers: same-grant reachability-id
  rotation could create multiple live private rows, and cross-grant
  `protocolLineageId` collisions were not rejected.
- Main session handled both reviewer findings before landing: same-grant
  reachability-id rotation now replaces the old private row and prekeys, and
  private reachability rows now have a protocol-lineage index plus collision
  guard.

## Confirmed Completed Work

- Task created from M8-012 downstream sequence.
- Task branch created and task marked in progress.
- Added private `trustedDeviceReachability` storage and private
  `trustedDeviceReachabilityOneTimePrekey` storage keyed by account, enabled
  `user_device` grant, and reachability id.
- Enforced one live private reachability row per enabled `user_device` grant;
  rotating `reachabilityId` replaces the previous same-grant row and deletes
  its old one-time prekeys.
- Added private `protocolLineageId` conflict checking so two different
  reachability rows cannot claim the same lineage before downstream fanout uses
  this substrate.
- Added signed `registerTrustedDeviceReachability` backend procedure. The
  signature payload binds account id, grant id, key id, M8 environment,
  operation kind, reachability id, protocol lineage id, endpoint/bootstrap
  material, request-inbox public target material, counter, client mutation id,
  and publication time.
- Registration/refresh requires an enabled `user_device` grant, verifies the
  grant signature, uses the grant's monotonic replay state, supports exact
  duplicate retry, rejects stale/future/same-counter-different payloads, and
  rejects disabled, cross-account, cross-grant/key, and conflicting target
  attempts generically.
- Legacy `accountEndpoint` and account-level `messageRequestSealTarget` readers
  remain unchanged. The new reachability rows are private substrate only; no
  established-message fanout, request-phase fanout, or retained catch-up reader
  migration was added.
- Added runtime tests and privacy/source sentinels proving the reachability
  table/prekey table stay private and no public/safe-client-readable device
  graph, count, label, platform, last-seen, grant inventory, enabled status, or
  recovery role is exposed.
- Added runtime regressions for same-grant reachability-id rotation replacement
  and cross-grant protocol-lineage collision rejection.
- Updated `backend/spacetimedb/module/README.md` with the M8 reachability
  compatibility boundary.

## Uncertain / Pending Work

- App/client signing and HTTP bridge integration remain M8-014 work.
- Downstream fanout tasks still need to intentionally migrate readers from the
  legacy single-endpoint paths to this private reachability substrate.
- No live published SpacetimeDB module smoke was run; validation was local
  module typecheck/runtime/source contract tests.

## Exact Next Step

- Start M8-014 after Syncthing/update visibility is acceptable. M8-014 should
  wire joining-device logged-in completion to this backend-private substrate
  without widening request-phase sender visibility.

## Blockers / Questions

- No active product or repo blocker.
- Native relay remains a watch item because previous backend worker attempts
  failed with `Native hook relay unavailable`, while this implementation pass
  succeeded with strictly sequential reads/tools.

## Validation — 2026-06-27

- `node --test test/m7_provisioning_runtime_test.mjs` in
  `backend/spacetimedb/module` — passed, 34 tests.
- `node --test test/m4_privacy_contract_test.mjs test/m5_message_request_contract_test.mjs`
  in `backend/spacetimedb/module` — passed, 26 tests.
- `npm run typecheck` in `backend/spacetimedb/module` — passed.
- `npm test` in `backend/spacetimedb/module` — passed, 72 tests.
- `git diff --check` — passed.

## Relevant Files

- `backend/spacetimedb/module/src/index.ts`
- `backend/spacetimedb/module/test/m7_provisioning_runtime_test.mjs`
- `backend/spacetimedb/module/test/m5_message_request_contract_test.mjs`
- `backend/spacetimedb/module/test/m4_privacy_contract_test.mjs`
- `backend/spacetimedb/module/README.md`
- `project/tasks/m8-012-define-trusted-device-enrollment-completion-contract.md`

## Required Starting Context

- `docs/agent-workflow.md`
- `docs/agent-implementation.md`
- `docs/coding-conventions.md`
- `project/board.md`
- `project/tasks/m8-012-define-trusted-device-enrollment-completion-contract.md`
- `project/tasks/m8-008-implement-account-authority-only-second-device-pairing.md`
- `project/tasks/m8-009-implement-minimal-paired-device-disable-revoke.md`
- `docs/references/spacetimedb/` if SpacetimeDB table/procedure syntax needs
  confirmation.

## External Lookup Policy

- `official-docs-only`
- Use local docs first. External lookup is allowed only for official
  SpacetimeDB documentation if implementation syntax or constraints are unclear.

## Review Notes

- Do not expose device count, grant ids, labels, platforms, last-seen timestamps,
  enabled/disabled status, or recovery roles through public tables, safe client
  responses, debug summaries, or inspector surfaces.
- Do not give a disabled grant any path to publish or refresh messaging
  reachability.
- Do not weaken request-phase non-enumeration while moving publication state.
- Do not claim app-side login completion; this task is backend substrate only.

## Completion Criteria

- Private reachability storage and signed register/refresh procedure exist.
- Disabled/stale/cross-grant/cross-account authority attempts fail safely.
- Legacy single-endpoint readers remain compatible until downstream migration.
- Focused backend tests and privacy sentinels pass.
- Task file and board record what changed and what remains for M8-014/M8-015.

## Handoff / Recovery Notes

- If the backend implementation worker blocks on a product/privacy decision,
  leave this task `blocked-on-owner` with the exact decision needed.
- If the implementation lands but the adversarial reviewer finds blockers,
  keep this task `in-progress` and launch a focused fix worker rather than
  broadening the main-session scope.
