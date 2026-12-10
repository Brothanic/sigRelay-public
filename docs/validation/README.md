# Validation Suite

> C09 (2026-11-10): v1 source paths and run/build commands in this note are
> historical; resolve them at `ref/m8-023-step3-frozen` via the [tag index](../frozen-references.md#retired-c09-v1-stack).
> V1 is deleted from the live tree. Product requirements retain their scope.

This directory is the reusable validation suite for sigRelay milestones. It turns milestone closeout from an ad-hoc smoke test into a repeatable protocol: fast automated gates first, honest hardware/manual end-to-end gates second, and evidence captured in the same shape every time.

## Directory layout

- `README.md` — suite philosophy, gate levels, evidence rules, and extension process.
- `<milestone-topic>.md` — scenario matrix and runbook for one milestone or feature area, including `m7-onboarding-deferred-privacy.md` for generated onboarding, aliases, reset/regenerate, and deferred negative privacy validation.
- `results/<date>-<milestone-topic>.md` — completed run log or copied template for a concrete validation run.
- `../../scripts/validation/` — small helpers that gather evidence or run cheap checks without pretending physical device validation is automated.

## Gate levels

Use these levels in every milestone validation document.

- **Fast automated gates**
  - Purpose: catch regressions cheaply before hardware time.
  - Examples: unit tests, focused contract tests, static analysis, build/script syntax checks, backend module build, Flutter analyze/tests, widget tests for user-visible chat behavior, SQL visibility probes that can run against a local database.
  - Expected cadence: every task branch before review, and again before milestone closeout.
  - Evidence: command, commit, working directory, pass/fail, and relevant output excerpt.

- **Local integration gates**
  - Purpose: validate multiple components together without relying on two real devices.
  - Examples: local SpacetimeDB publish/start, reducer/procedure smoke calls, backend public/private SQL inspection, bridge build/staging, one local client launch.
  - Expected cadence: milestone closeout or when changing transport/backend seams.
  - Evidence: database name/identity, server URI, commands, logs, and inspected rows/errors.

- **Hardware/manual E2E gates**
  - Purpose: validate the real user path and device-specific assumptions.
  - Examples: Android phone plus Windows desktop messaging, burst incoming messages, autoscroll/sticky-bottom behavior, restart durability, screenshots, observed UI state, device network reachability.
  - Expected cadence: milestone closeout and demo candidates.
  - Evidence: device names/roles, account IDs, screenshots/log snippets, exact manual steps, pass/fail notes.

A milestone is not validated just because a happy-path send worked. Call the confidence level what it is: smoke, focused regression, or full milestone validation.

Protocol correctness is not enough on its own. If a milestone claims a chat path is usable, include at least one user-facing UX gate for the risky behavior in that path: message arrival, ordering, scroll position, restart presentation, stale/error banners, or any platform-specific interaction that would make a successful backend send feel broken.

Transport security is also not enough on its own. HTTPS/WSS hides traffic from the network path; it does not prove the backend never receives composer plaintext. Milestones that claim message-body privacy must include ciphertext-only boundary checks proving backend/adapter/loggable transport inputs contain encrypted envelopes or ciphertext plus allowed metadata, never raw message bodies.

## Evidence rules

Each result file should include:

- Date, operator, branch, commit, and whether the tree had uncommitted changes.
- Milestone document used as the source checklist.
- Backend URI, database name, database identity when available, and whether the DB was fresh or reused.
- Client roles, account IDs, locator values, endpoint suffixes, and device/platform names.
- Fast automated commands and results.
- Manual/hardware scenario results with screenshots or log references where useful.
- User-facing UX observations for chat behavior covered by the milestone, especially burst delivery, ordering, and whether the UI follows new messages only when the reader is already at/near the bottom.
- Public/private inspection results, including both allowed public reads and expected private-table denials.
- Negative privacy probe results, especially any case where a response could reveal account existence, route state, or bootstrap availability.
- Blockers, limitations, and follow-up task candidates.

Keep raw secrets out of result files. Do not paste tokens, private keys, database auth material, or full logs that contain credentials. Store large artifacts outside Git and link or name them from the result file.

## Standard workflow

1. Start from a clean branch and record the commit:

   ```bash
   git status --short
   git rev-parse --short HEAD
   ```

2. Copy the relevant result template:

   ```bash
   cp docs/validation/results/template-m4-private-addressing.md \
     docs/validation/results/$(date +%F)-m4-private-addressing.md
   ```

3. Run fast automated gates before touching hardware.
4. Prepare a fresh backend/database unless the scenario explicitly says reused state is being tested.
5. Run manual/hardware scenarios in order and record pass/fail immediately.
6. Run public/private backend inspection after messages exist.
7. Run negative privacy probes and record whether behavior is non-enumerating.
8. Close with limitations and follow-up recommendations.

The evidence helper can prefill environment details:

```bash
./scripts/validation/m4-capture-evidence.sh > /tmp/m4-validation-evidence.md
```

For a specific local database, including unauthenticated public SQL probes:

```bash
SIGRELAY_SPACETIMEDB_URI='http://127.0.0.1:3000' \
SIGRELAY_SPACETIMEDB_DATABASE='<m4-regression-db>' \
SIGRELAY_VALIDATION_RUN_SQL=1 \
  ./scripts/validation/m4-capture-evidence.sh > /tmp/m4-validation-evidence.md
```

The helper intentionally uses the HTTP SQL endpoint for public/private visibility probes, not the local `spacetime sql` CLI path, so private-table denials match what unauthenticated/client-readable access would see.

## How future milestones extend this suite

For each new milestone:

1. Add or update a scenario document under `docs/validation/`.
2. Name the file by milestone and topic, for example `m5-multi-device.md`.
3. Define the scope and confidence level: smoke, focused regression, or full milestone validation.
4. Split checks into fast automated, local integration, and hardware/manual E2E gates.
5. Add a scenario matrix with stable IDs such as `M5-MD-01`.
6. Include setup defaults, account/device roles, exact command snippets, expected results, and evidence requirements.
7. Add or copy a result template under `docs/validation/results/`.
8. Add small helper scripts only when they reduce repeated evidence work and can be syntax-checked or tested cheaply.
9. Link the new validation document from the milestone task or closeout notes.

Do not hide known gaps in prose. If a scenario is deferred, mark it as deferred with the reason and expected follow-up task.
