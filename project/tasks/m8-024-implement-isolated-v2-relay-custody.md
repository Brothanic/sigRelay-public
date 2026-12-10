# M8-024 - Implement isolated v2 relay and custody namespace

## Metadata

- **Status:** planned
- **Autonomy Class:** 3
- **Owner:** project owner and the development manager
- **Branch:** task/m8-024-implement-isolated-v2-relay-custody
- **Depends on:** M8-022 explicit assignment approval
- **Unblocks:** M8-026
- **Multi-Agent:** required
- **Created:** 2026-07-22
- **Updated:** 2026-07-23

## Objective

Implement the isolated development backend path for reduced bootstrap/open and
one-ciphertext-per-relationship epoch custody without altering live fanout.

## Scope

- Add separate private `v2` tables and fixed procedures under the M8-022 schema
  epoch; do not add optional epoch columns or modes to baseline fanout tables.
- Enforce the exact schema epoch and stale-client rejection on every `v2` call.
- Relay opaque bootstrap/control objects and serialize relationship open state
  with the assigned compare-and-set rules.
- Store one opaque ciphertext row per logical ordinary message, route by opaque
  CRDH/successor references, list/page only to entitled callers, and accept
  processed acknowledgement only after the client durability boundary.
- Add a thin dedicated Dart transport adapter that carries opaque bytes and
  does not reconstruct authenticated objects.

## Primary Seams

- SpacetimeDB private `v2` relay/custody namespace.
- Thin Dart HTTP transport adapter.

## Completion Criteria

- [ ] Schema mismatch and stale clients are rejected before mutation.
- [ ] Baseline fanout tables/procedures and their tests remain unchanged.
- [ ] Bootstrap/open compare-and-set, duplicate, retry, and conflict behavior
      matches M8-022 exactly.
- [ ] Custody authorization exposes no account/device target inventory to the
      sender or unrelated caller.
- [ ] Replay/changed-byte, unknown-schema, ack-before-durable-state, and
      unauthorized-access negatives fail closed.
- [ ] Retention/custody limits match the assigned profile.
- [ ] Full relevant backend regression and privacy suites pass.
- [ ] Independent backend/privacy review has no pending or rejected findings.

## Exact Next Step

M8-022 assigned the exact schemas, custody class, registry tuples, and
development schema epoch on 2026-07-23. Keep this task planned behind the
next-ready M8-023 native-runtime task in the accepted M8-021 chain.
