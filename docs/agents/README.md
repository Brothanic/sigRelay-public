# sigRelay agent guide

sigRelay is an unaudited messaging research prototype with an Android development app. Windows,
macOS, Linux and iOS are product targets. In the v2 design an account needs no phone number or email
address: its identifier is a random code, and email and phone identifiers are deferred. Clients hold
cryptographic authority over message content, and readable message history stays on devices. Current qualification limits are recorded in the [task
board](../../project/board.md#open-work).

## What exists now

The owner-signed [v2_dev_2 specification](../../spec/v2.md), including its signed
amendments, governs the current prototype and S0/S1 scope. See the
[plain-language overview](../v2-overview.md), [signed summary](../../spec/v2-summary.md) and
[decision log](../decisions.md).

- `core/`: the Rust wire, crypto, protocol, store and FFI crates, including
  profile-bound codecs, messaging transitions and versioned store formats.
- `client/native/`: native client execution, TLS transport, the app bridge and
  protected snapshots, including Android Keystore integration.
- `relay/`: the backend-independent relay port, TLS edge, reference engine,
  conformance suite and PostgreSQL prototype adapter. PostgreSQL is the current
  candidate; SpacetimeDB 2.12.0 was ruled ineligible on 2026-11-12 and is to be
  rechecked at milestones for supported retention. It is not a measured alternative.
- `app/flutter/`: a thin Android development app over the native bridge, with
  memory-only and protected PROTO reference-account paths. U8a/U8b merged;
  first S23 device sessions are recorded below.
- `tools/prototype-measure` and `relay/measure/`: the calibrated measurement
  harness, reference loopback smokes and TLS/PostgreSQL development smokes.
  [Measurement guidance](../../docs/validation/prototype-measurement.md) explains the
  evidence limits; loopback results are not device measurements.

Units U1 through U9b and U10 chunks 1–4 (including r2–r4 device fixes) are
merged, with U5 omitted after SpacetimeDB became ineligible. The [board](../../project/board.md)
lists unit landing commits and open work. The original development history and the frozen v1 tag are outside this snapshot. The [frozen
reference index](../frozen-references.md#retired-c09-v1-stack) documents the retired code.

## What is not done

The first Android development sessions ran on November 14, 2026 with synthetic identities. The
reference session passed checklist steps 1–4 and 7, with steps 5–6 still open. The USB network
session completed TLS login, lifecycle checks and 23 of 23 scripted rounds. Final reconciliation
failed and a clean repeat is pending. [Open qualification work](../../project/board.md#open-work)
includes broader platform coverage and bounded PostgreSQL engine-metadata cleanup. Initial bounded
Kani decoder checks have landed.

Pilot acceptance (spec §19.3) and the state-machine rebuild remain open.

The PostgreSQL adapter is for local development accounts. Its residual gate
does not qualify all engine metadata or media erasure; real-user and deployment
gates remain in [the adapter's limits](../../relay/postgres/README.md#gates-and-limits).
Production use, day-to-day use and release each require their own outstanding
specification and acceptance gates. Multi-device behavior is required for the
first completed v2 milestone; a one-device scaffold is not that milestone.

## Run the gates

Use the pinned tools in [gates/toolchains.toml](../../gates/toolchains.toml), the
[setup guide](../../docs/setup.md) and [gate guide](../../docs/gates.md). From the repo root:

```sh
scripts/check --fast
scripts/check --full
scripts/check --long --only "$obligation_id"
scripts/check --outgoing "$base_commit..HEAD"
```

Set `obligation_id` to an obligation from [the tier list](../../gates/tiers.toml)
and `base_commit` to the base of your change in this checkout.

Fast checks each unit. A single-branch merge requires Full and the triggered
Long obligations on its exact candidate. A [merge train](../../docs/gates.md#merge-trains)
runs Full and the union of triggered Long obligations on the stack tip. Each
member record identifies its boundary commit and names the gated tree in
`tested_tip` and `tested_tree`. Run relevant Long obligations when their supported
properties change and at milestones. The outgoing command scans the named commits. Use a lane-owned
`SIGRELAY_GATE_CACHE`; PostgreSQL provisioning and offline dependencies are
described in the gate and adapter guides. Report actual outcomes and limitations.

## Start here

1. [Agent instructions](../../AGENTS.md), [security/privacy invariants](../../docs/invariants.md).
2. [Task board](../../project/board.md) and the assigned charter: current work and bounds.
3. [Requirements index](../../docs/knowledge-base.md): current spec and historical contracts.
4. [Engineering process and examples](../process/README.md).

Opening a document does not grant implementation authority. Ordinary relative
Markdown links work in Obsidian without plugins or a second copy of the docs.
