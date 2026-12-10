# M8-023 v5 Stage 3 future-diagnostic preconditions proposal

## Status

`APPROVED_FOR_CONTRACT_PREPARATION` / `HOLD_FOR_PRECONDITION`.

The project owner explicitly approved the recommended precondition path on 2026-08-06.
That approval authorizes only preparation and independent review of the exact
docs-only checkpoint-1 diagnostic-instrumentation contract. It does not
authorize instrumentation source changes, supervisor/state-machine source,
live eligibility, marker creation, reservation, Cargo/subprocess capability,
a launch-capable mode, an additional attempt slot, or execution.

This is a docs-only owner/ReDev proposal against clean synchronized commit
`0b439da359f41c29a06fe35cbba9c39d373ad723`. It authorizes no source change,
diagnostic supervisor, attempt slot, marker, reservation, Cargo start,
generator execution, candidate, retained successor byte, qualification,
acceptance, or runtime/release enablement.

## Independent review basis

A blind independent reviewer preflight and two fresh blind independent reviews independently
converged on the same result:

- the repaired comparator creates real information value for an eventual exact
  in-memory `897 + 72 = 969` execution;
- the current record does not justify authorizing that execution yet;
- the next safe action is an exact docs-only contract for the first
  instrumentation checkpoint, followed by a separate owner decision before
  source implementation.

The reviews were read-only. No generator, comparator, Cargo command,
supervisor, probe, or test ran, and no repository file changed during review.

## Immutable current truth

- Historical maximum attempt slots: `2`.
- Historical attempt slots consumed: `2`.
- Supervisor-owned Cargo starts: `2`.
- Generator executions: `2`.
- Successful-candidate-construction value: `1`, preserved only as an immutable
  historical substring heuristic, not structural proof.
- Retained successor bytes: `0`.
- Terminal control: `CHILD_TEST_FAILURE`.
- The exact first structural failure of the second run is unknowable because
  raw child output was intentionally not retained.
- The comparator-only reconciliation proved and repaired one harness defect.
  Its retained-v4 self-test did not call `build_package()` and is not v5
  generated evidence.
- Counts `183/14/29/37/13/26/32` and `969/974/976` remain source projections.
  There is zero v5 qualification evidence.

These facts remain append-only history. A future policy must not rewrite the
old two-slot maximum, upgrade heuristic observations into structural facts, or
reinterpret diagnostics as qualification.

## Recommended owner decision

Approve preparation and independent review of one exact docs-only diagnostic-
instrumentation contract. That contract must define the exact source/checker
path allowlist, immutable Git/blob/tree anchors, diagnostic grammar, structural
event protocol, capability census, mutation probes, compile-only validation,
and mandatory stop before any source change.

Approval of this proposal authorizes only that contract-writing and review
step. It authorizes no instrumentation source change, supervisor/state-
machine source, live eligibility, marker creation, reservation transition,
Cargo/subprocess capability, launch-capable mode, slot, or execution.

After the exact checkpoint-1 contract is independently reviewed, stop for a
separate owner decision before implementation.

## Proposed later precondition sequence

The current proposal does not authorize these later steps. It records their
required ordering so the checkpoint-1 contract cannot imply broader authority:

1. **Diagnostic instrumentation implementation.** Only after separate owner
   approval of the exact contract, add fixed, compile-time constant,
   non-candidate-derived failure IDs and structural phase events covering test
   entry, builder entry, every materially distinct fallible package-construction
   phase, candidate return, comparator entry, accepted-v4 authority/equality,
   path/census closure, and every added-carrier verification class. Prove exact
   coverage and unchanged package/comparator semantics with a static checker and
   mutation probes. Formatting, locked/offline check, warnings-denied Clippy,
   and test compilation may run; `build_package()` and the v5 comparator may
   not run. Land only after independent `SHIP`, then stop.
2. **One-way supervisor/state design and implementation.** This requires its
   own later owner decision and exact reviewed contract. Before any slot is
   approved, all live eligibility, marker creation, reservation, Cargo/Popen,
   launch, execute, and resume capabilities remain absent; all authorization
   fields remain false. Any eventual source checkpoint must stop before a real
   reservation, Cargo start, or generator execution.
3. **Possible additional attempt.** Only after every precondition checkpoint is
   final `SHIP`, stop for another explicit owner decision on whether to allocate
   one additional attempt slot.

## Required diagnostic contract

- Diagnostics must cover both construction and comparator phases. Comparator-
  only IDs are insufficient because `build_package()` can fail before returning
  a candidate.
- A generic `BUILD_PACKAGE_FAILED` result is insufficient; it could spend a new
  slot merely to replace one mystery with a slightly better labeled mystery.
- Test entered, builder entered, builder returned, and comparator entered must
  be structural events or remain `unknown`; ordinary diagnostic substring
  inference is forbidden.
- On an in-test failure, retain exactly one allowlisted first-failure ID plus a
  coarse terminal status. Missing, duplicated, reordered, or unallowlisted IDs
  terminalize as `DIAGNOSTIC_POLICY_FAILURE`.
- Pass, spawn/environment, supervisor, interruption, cleanup, and post-state
  outcomes retain no test failure ID.
- Retain no raw child output, candidate bytes, package bytes, digest, receipt,
  evidence, platform output, combiner root, or owner output for diagnosis.
- Freeze the corrected generator/comparator, accepted-v4 authority, exact test
  identity and command, toolchain, environment, dependency cache, repository,
  index, filesystem, cleanup, and post-state premises before any future slot.

## Required future one-way execution shape

If a later owner decision authorizes a third attempt:

- use a fresh run ID and marker path; never reuse the consumed Stage 3
  supervisor or marker;
- create no reusable `authorized: true` state and no standalone execute or
  resume mode;
- durably consume the new slot before Cargo starts;
- increment the Cargo-start counter only after PID acquisition;
- complete once, in the same active manager turn, through the reviewed
  supervisor and a pre-opened control channel;
- make parent loss, missing diagnostics, ambiguous spawn, timeout, interruption,
  cleanup failure, or post-state failure terminal and non-retryable;
- preserve the historical two-slot ledger unchanged and append a distinct new
  budget/slot record rather than rewriting history.

## No-run and success nonclaims

Static checks, test compilation, and the retained-v4 verifier cannot substitute
for the exact v5 builder-plus-comparator. A probe that constructs an equivalent
v5 candidate is a generator execution under another name.

Even a future comparator `PASS` would prove only ephemeral equality of the 897
accepted-v4 vector paths plus the exact 72 additions and the projected
969/974/976 closure at that frozen checkpoint. It would not itself create a
retained package, qualification evidence, owner-accepted digest, ordinary
runtime acceptance, or authorization to continue downstream runtime work.

## Viable owner choices

1. **Recommended — approve an exact checkpoint-1 contract only.** Permit the development manager
   to prepare and independently review the docs-only diagnostic-instrumentation
   contract, then stop again before any source change.
2. **Pause v5 recovery.** Keep M8-023 blocked with the current immutable record
   and revisit the broader Bundle 3 transport/profile strategy later.

Immediate third-execution authorization is not presented as a viable option:
the required phase coverage, structural observability, new one-way state
machine, and fresh reviewed premises do not exist yet.
