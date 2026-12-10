# M8-026 - Integrate and live-validate release-excluded v2 scaffold

## Metadata

- **Status:** planned
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-026-integrate-live-validate-v2-scaffold
- **Depends on:** M8-023, M8-024, and M8-025
- **Unblocks:** a separate multi-device epoch roadmap decision
- **Multi-Agent:** required
- **Created:** 2026-07-22
- **Updated:** 2026-07-30

## Objective

Connect the assigned native, backend, and client components behind one exact
release-excluded selector and validate the bounded one-device scaffold without
disturbing the live/default fanout path.

## Scope

- Add one compile-time development selector at the app composition root.
- Under that selector only, wire invitation extension, reduced bootstrap,
  readiness/open, reserved first reply, and ordinary bidirectional messaging.
- Use a separate `v2` poller and storage/backend project; never simultaneously
  consume, import, retry into, dual-send, or fall back to legacy/fanout state.
- Fail closed on missing provider, schema mismatch, stale state, unavailable
  backend, conflict, expiry, or usage bounds.
- Add only the minimal pending/open/frozen UI states needed for truthful
  behavior and a fixed redacted debug-validation allowlist.
- Run offline adversarial/regression gates before a coordinated fresh Windows
  and Android development reset and live qualification.

## Primary Seams

- Release-excluded Flutter composition/orchestration.
- Fixed inspector and live-validation harness.

## Completion Criteria

- [ ] Selector-off builds use only the existing baseline and contain no `v2`
      dispatch, persistence, polling, or fallback.
- [ ] Selector-on builds use only the isolated assigned `v2` path and fail
      closed on all unavailable/mismatch cases.
- [ ] Two pre-existing development accounts complete the reduced one-device
      bootstrap, reserved reply, restart, retry, and repeated bidirectional
      ordinary messaging flow.
- [ ] Tamper, replay, changed-byte retry, fork, stale schema/client, provider
      absence, expiry, and usage-bound negatives pass.
- [ ] Debug evidence is fixed-verb, local-only, and redacts keys, grants,
      CRDHs, routing handles, ciphertext, and account/device inventory.
- [ ] Existing fanout regression and live baseline remain green and default.
- [ ] Windows and Android evidence is independently replayed and reviewed.
- [ ] Final claims state only the bounded one-device scaffold result and list
      every deferred multi-device/production property.

## Deferred Platform Boundary

The coordinated M8-026 live run remains a Windows/Android bounded-scaffold
gate. Linux and iOS are not M8-026 blockers, and neither may be inferred from
that evidence. Their later build, binding, custody, lifecycle, packaging,
physical/live, interoperability, and release-acceptance gates are defined in
`docs/deferred-linux-ios-enablement-qualification.md`.

## Exact Next Step

Keep planned until M8-023, M8-024, and M8-025 are complete. Do not prepare a
live run against incomplete implementations or any protocol package other than
the exact M8-022 assignment.
