# M8-023 Windows requalification-v3 run ledger

This compact ledger tracks the active Windows/x64 qualification circuit breaker.
The six retained evidence artifacts, `record`, and `verify` remain locked until
the promotion ladder reaches those gates.

## Current checkpoint

- Harness checkpoint: `074eca7`
- Branch: `task/m8-023-implement-native-v2-application-suite-runtime`
- Mac checkpoint: pushed to origin; the ledger-only follow-up commit and exact
  Windows synchronization are required before the next run
- Retained Windows evidence artifacts after the last run: all six absent
- `record` and `verify`: never invoked during this diagnostic sequence

## Relevant prior runs

| Target | Commit | Duration | Terminal result | Classification | Resulting gate |
| --- | --- | ---: | --- | --- | --- |
| fast writer-race | pre-expanded target | ~4.3s twice | pass twice | harness/process | Invalid acceptance signal: eight late race scenarios were absent from fast coverage. |
| full self-test | pre-expanded target | 230.97s | `handle-bound cleanup race did not delete only the owned inode and report its actual handle-resolved locations` | harness/process | Expand canonical fast coverage; return to fast qualification. |
| expanded fast writer-race | prior checkpoints | ~6–7s | progressively isolated NTFS race premise/assertion defects | harness | Keep diagnosis on the fast path; no full run. |
| expanded fast writer-race | `b11ed1e` | 6.76s | raw `PermissionError` after exact competitor-descriptor proof | harness | Close the intentionally live delete-sharing descriptor before redundant lexical readback. |
| expanded fast writer-race | `25cb609` | 7.79s | `publication-parent-swap`, WinError 5 | harness | Circuit breaker: stop live testing and remove every scenario requiring a live descendant's ancestor to be renamed. |

## Pre-run record: `c3cdf7e` fast pass attempt 1

- Target:
  `m8-022-application-requalification-v3-windows-live-writer-race-self-test`
- Expected duration: about 6–10 seconds; configured hard timeout 120 seconds
- Scenario/hypothesis: the competitor-state proof is valid after splitting its
  aggregate into exact path, byte, and identity-distinctness predicates
- New information: either establish the first consecutive fast pass on the
  exact synchronized commit, or identify the one exact remaining predicate and
  its observed Windows state
- Promotion rung: targeted fast qualification, pass 1 of 2
- Mutation confinement: no `record`, `verify`, or retained-evidence action;
  all six retained artifacts were confirmed absent immediately before launch

## Result: `c3cdf7e` fast pass attempt 1

- Run ID:
  `2026-07-29T21-37-57-788Z-bcaaf5f7-0efc-419e-aa15-b26f94e88cef`
- Duration: 6,814 ms
- Terminal failure:
  `handle-bound-child-reuse/competitor-bytes-preserved`
- Classification: `harness`
- Evidence result: all six retained artifacts remained absent; `record` and
  `verify` were not invoked
- Diagnosis: the synthetic cleanup race uses lexical `os.rename` on a child
  while exact child handles remain pinned, then assumes a subsequent lexical
  write necessarily created and preserved a distinct replacement inode. The
  Windows result disproves that premise. The production cleanup still targeted
  only the pinned owned handle; no production or evidence path was exercised.
- Next gate: no repeat run. Replace the lexical-rename premise with the already
  proven exact POSIX-delete/name-reuse shape, include actual observed
  size/digest/identity diagnostics on first failure, pass static/portable gates,
  then begin the two-fast-pass ladder again on the new synchronized commit.

## Circuit-breaker redesign

- Production invariant: cleanup may delete only the exact pinned owned child;
  a distinct competitor reusing the lexical name must survive unchanged.
- Rejected mechanism: lexical `os.rename` of the still-handle-pinned child,
  because the live result disproved that it establishes the assumed immediate,
  distinct name-reuse state.
- Replacement mechanism: use separate observer and disposition handles bound
  to the old child, request exact POSIX deletion through only the disposition
  handle, close it, prove the observer sees a zero-link delete-pending old
  object, then create and pin a byte-distinct `CREATE_NEW` competitor.
- Smallest falsifying target: the existing fast writer-race target; no full
  suite is permitted until two consecutive passes.
- Cleanup isolation: the test closes its competitor descriptor and old-object
  observer before removing only its synthetic recovery root. Production
  `OwnedDirectoryEntry`, `delete_exact_handle`, `record`, and `verify` bodies
  remain byte-identical to `c3cdf7e`.
- Diagnostic improvement: byte mismatch reports actual/expected sizes and
  SHA-384 values in the first terminal failure; wrapper mismatch reports both
  actual and expected exact error text.
- Portable gates passed: Python compilation, `source-self-test`,
  `git diff --check`, fast/full source-parity gates, and byte-identity checks
  for production cleanup plus `record`/`verify`.

## Circuit-breaker result after `25cb609`

- The redesigned exact POSIX child-delete/name-reuse scenario passed its full
  competitor, recovery, and owned-handle contract.
- The next standalone scenario attempted to rename a candidate ancestor while
  descendant candidate handles were still open. NTFS rejected the prerequisite
  with WinError 5 before the intended assertion could be exercised.
- Audit found the same disproved premise in `publication-parent-swap`,
  `cleanup-parent-swap`, and the setup for `second-child-delete-failure`.
- Classification: `harness`. Production cleanup, `record`, `verify`, and all
  retained evidence remained outside the run.
- The circuit breaker stopped further live attempts until a fresh design
  removed the impossible operations.

## `074eca7` offline redesign

- Removed the two standalone ancestor-swap scenarios. They demanded an NTFS
  operation the live host has repeatedly rejected and did not add a distinct
  production safety invariant.
- Converted `second-child-delete-failure` to a stable-namespace test. It now
  injects failure on the second exact owned-child disposition, requires one
  handle-resolved recovery root containing the quarantined candidate, verifies
  exact single-close ownership with no live owned handles, and proves an
  independent competitor tree remains byte-for-byte unchanged.
- Split every remaining partial-child assertion into a stable individual
  failure ID with actual state where useful.
- Added a source contract that forbids the removed ancestor-swap hooks and
  proves the stable child-failure scenario has no prequarantine rename.
- Fast/full parity remains mechanical: both modes execute the same front-loaded
  race phase and the fast-only return remains immediately before full
  `record`/`verify`.
- Portable gates passed: Python compilation, `source-self-test`, and
  `git diff --check`.
- Diff-scope review: only `self_test`, `source_self_test`, and the Windows
  harness README changed. `OwnedDirectoryEntry`, `delete_exact_handle`,
  `record`, and `verify` remain unchanged from `25cb609`.
- Next gate after the ledger-only checkpoint is pushed and Windows is exactly
  synchronized: targeted fast qualification, pass 1 of 2. No full run is
  permitted until two consecutive fast passes on that exact synchronized
  commit.
