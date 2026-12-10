# M8-017A - Automate live established fanout dogfood

> V1 implementation was deleted by owner decision 5 (2026-11-10); source paths and live-validation results below describe that retired stack, not a runnable current product. See the [frozen tag](../../docs/frozen-references.md#retired-c09-v1-stack). Accepted requirements retain their stated scope.

## Metadata

- **Status:** done
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager + split coding agents
- **Branch:** task/m8-017a-automate-live-established-fanout-dogfood
- **Depends on:** M8-017
- **Unblocks:** live multi-device established fanout dogfood, M8-018 account-epoch architecture gate
- **Multi-Agent:** required
- **Created:** 2026-07-03
- **Updated:** 2026-07-05

## Why This Task Exists

M8-017 wired established-route fanout through app/shared-core locally, but the next
gate is live multi-device dogfood. The project owner does not want to manually babysit
Windows and phone state, and manual “looks like it arrived” validation is too
easy to misread for fanout, private custody, targeted receive, and ack behavior.

This task creates the automation and validation surface needed to run the live
fanout dogfood through bounded inspector/debug-integration controls.

## Scope

- Define and implement the bounded automation needed to run M8-017 live dogfood
  across sigRelay and mcp-app-inspector.
- Split work by repository where appropriate:
  - sigRelay app/debug-integration/product validation seams.
  - mcp-app-inspector target automation, Android/Windows orchestration, and
    validation recipe/reporting.
- Add only fixed, reviewed validation verbs/tools. Do not add arbitrary RPC,
  arbitrary ADB, arbitrary UI automation, arbitrary backend query, arbitrary
  shell, or generic app-control tunnels.
- Automate as much of the Windows + Android dogfood as practical:
  build/install/launch, configure fresh M8 database/runtime, complete trusted
  device state where safe, register/refresh reachability, submit a test
  established message, verify private fanout delivery/decrypt/ack, and emit a
  bounded redacted report.
- Preserve the manager/worker split: the development manager manages task state, launches scoped
  agents, reconciles outputs, and verifies gates; coding agents own bounded
  implementation slices.

## Out of Scope

- M8-018 account-epoch architecture decisions.
- Retained ciphertext catch-up, old history sync, contact sync, profile sync,
  encrypted backup, recovery, or request-phase fanout.
- Public device inventory, device count display, labels, platform, last-seen,
  grant inventory, enabled-state display, recovery role, or user-facing target
  lists.
- Production controller authority or local agent tooling production message sending.
- Manual-only dogfood as the final acceptance path.

## Required Safety Boundaries

- Any tool that sends an actual message must be explicit and confirmed for the
  validation run.
- Debug/inspector reports must redact grant ids, raw keys, CRDHs, reachability
  ids, protocol lineage ids, delivery ids, target idempotency keys, and account
  authority material unless a specific short-lived test artifact requires a
  bounded opaque correlation token.
- Inspector tools must operate only on configured projects/apps/devices/builds.
- Android support must not expose arbitrary `adb shell`, arbitrary package
  names, arbitrary intents, arbitrary files, or arbitrary log reads.
- Backend evidence must be validation-only and bounded; do not add sender/public
  APIs that reveal device count or private reachability inventory.

## Historical scout blockers

- None for the scout phase.
- Implementation handoff had to wait for scout reconciliation so write scopes
  stayed split by repository and the manager remained separate from the
  implementation worker.

## Scout Reconciliation - 2026-07-03

### sigRelay Scout Findings

Current app capabilities are close but not enough for automated live dogfood:

- Debug integration already has strong gates: compile-time enable, runtime
  enable, non-release mode, pairing token, fixed allowlist, audit ring, and
  redacted method failures.
- Existing useful verbs include `status.read`, conversation snapshot/draft
  verbs, M8 protected-storage smoke, authority-only summary, pairing request
  create, owner approve, and pairing result accept.
- Joining-device completion already creates protocol/request-inbox state,
  registers trusted-device reachability, and persists
  `EstablishedFanoutReceiveCapability`.
- Established fanout send and receive paths exist locally, including list,
  decrypt/handle, and ack-after-handle behavior.
- Main product gap: existing/root logged-in devices do not yet have a real
  signed current-device reachability register/refresh path, so only joining
  devices naturally obtain the fanout receive capability today.

Required sigRelay additions:

- `m8.joiningDevice.complete.confirmed`
- `m8.currentDeviceReachability.summary.read`
- `m8.currentDeviceReachability.registerOrRefresh.confirmed`
- `m8.establishedFanout.readiness.read`
- `m8.establishedFanout.validationMessage.submit.confirmed`
- `m8.establishedFanout.pollOnce.confirmed`
- `m8.establishedFanout.evidence.read`

These verbs must return bounded booleans/status labels only. They must not
return grant ids, key ids, reachability ids, protocol lineage ids, CRDHs,
fanout delivery ids, target idempotency keys, raw keys, counters, or target
counts. Current/root reachability registration must use real signed product
authority, not debug-created backend rows.

### mcp-app-inspector Scout Findings

Inspector can support the workflow but needs a dedicated fixed automation lane:

- Existing M8 inspector verbs cover protected storage and pairing, but not live
  M8-017 fanout proof.
- Config supports fixed app integration allowlists, but only Unix sockets and
  Windows named pipes; Android needs a fixed loopback TCP transport reachable
  through ADB forwarding.
- Existing `validation.run` is structured and broker-backed, but only has
  Windows smoke recipes.

Required inspector additions:

- `transport.kind: "tcpLoopback"` for app integration with host fixed to
  `127.0.0.1`, a configured port, and no caller-provided URLs/headers/bodies.
- Configured Android target support with fixed `deviceSerial`, `packageName`,
  launch activity/intent, APK artifact id, and fixed debug port forward.
- Lease-gated fixed Android tools such as:
  - `app.android.device.status.read`
  - `app.android.install`
  - `app.android.launch`
  - `app.android.stop`
  - `app.android.debugForward.ensure`
- M8 profile tooling, preferably `validation.sigrelay_profile.set` or
  `validation.m8_profile.set`, instead of reusing the M5 profile setter.
- New recipe id `sigrelay-m8-established-fanout-live` that orchestrates
  Windows + Android launch/readiness, fixed M8 debug verbs, validation message
  submit, poll/ack, and a redacted evidence report.

Android support must not expose arbitrary `adb shell`, arbitrary package names,
arbitrary activities/intents, arbitrary port forwards, arbitrary files, or
arbitrary log reads.


## Current checkpoint and next action

Done on 2026-07-05 (sigRelay closeout `d864914`). The hardened Windows sender
recipe and Android receiver poll/ack proved the selected established-fanout
path. False readiness or acceptance failed the recipe; receiver handling preceded
acknowledgement and did not use the legacy retained path. Inspector hardening is
recorded as `9aa64de` in its own repository; no access to it is required here.
There is no remaining action in this closed task. M8-018 evaluated the successor
architecture; M8-019 selected the directional relationship-epoch model.

## History and authority

The completed-task narrative and its review and validation receipts are retained in private development history at cleanup base `13f8e9e2`. Retired implementation and tooling are indexed at [`ref/m8-023-step3-frozen`](../../docs/frozen-references.md). Historical test results apply to their named source.
