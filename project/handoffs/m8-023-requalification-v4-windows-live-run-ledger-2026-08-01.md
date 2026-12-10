# M8-023 requalification-v4 Windows live run ledger

This compact ledger tracks the Windows/x64 promotion ladder for the immutable
v4 successor candidate. The six retained Windows evidence artifacts, `record`,
and `verify` remain locked until their preceding gates close.

## Current checkpoint

- Functional source checkpoint: `51e9c72`
- Branch: `task/m8-023-implement-native-v2-application-suite-runtime`
- Mac and origin: clean, synchronized, and identical before Windows activation
- Mac source gate on 2026-08-01: `source-self-test` passed against the exact
  three provider/package roots, 30 copied inputs, and 904-file package
- Windows retained evidence: all six canonical files absent
- `record` and `verify`: not invoked for v4
- Initial bridge inspection: the Windows MCP bridge was reachable and
  authenticated, but its generated config stopped at historical v3 targets;
  no v4 action was attempted through that stale surface

## Promotion ladder

1. `source-self-test` — passed on the synchronized functional source checkpoint.
2. `writer-race-self-test` — next live gate after the reviewed inspector v4
   surface is synchronized and the cockpit is restarted.
3. `fast-self-test artifacts` — two consecutive passes required on unchanged
   source and artifacts.
4. `self-test artifacts` — one full acceptance run after both fast passes.
5. Independent pre-record review.
6. `record artifacts platforms/windows_live/evidence` — exactly once into the
   absent destination after approval.
7. Evidence-only commit, clean synchronized `verify`, and independent retained
   evidence review.

## Pre-run record: writer-race premise

- Target:
  `m8-022-application-requalification-v4-windows-live-writer-race-self-test`
- Expected duration: under 45 seconds; configured hard timeout 120 seconds
- Scenario/hypothesis: the exact reviewed NTFS exclusive-writer and
  handle-bound publication/cleanup premises hold on the intended Windows host
- New information: establish or falsify the platform premise before any real
  package build, application launch, or evidence action
- Promotion rung: bounded platform microprobe
- Mutation confinement: the target accepts no base/evidence path, cannot call
  `record` or `verify`, retains no qualification evidence, and must clean its
  synthetic scratch on success or failure
- Circuit-breaker rule: classify any failure as production, harness, or
  environment before requesting another lease; do not repeat an unchanged
  hypothesis

## Locked gates

- Both fast passes, the full self-test, record, and verify remain locked until
  the preceding rung passes.
- The six-root combiner, owner-output generation, exact-digest acceptance, and
  Crypto Wave 2 slice 16 remain locked until Windows qualification and retained
  evidence review close.

## Result: writer-race premise

- Run ID:
  `2026-07-31T22-39-01-372Z-db7b4a29-268e-4015-9fd4-0e239c0fae9c`
- Duration: 8,991 ms
- Terminal result: `writer-race-self-test` passed
- Classification: platform premise established; no failure classification
- Evidence result: all six retained artifacts remained absent; `record` and
  `verify` were not invoked
- Next gate: targeted `fast-self-test artifacts`, pass 1 of 2, on unchanged
  functional source and package bytes

## Pre-run record: fast pass 1 of 2

- Target:
  `m8-022-application-requalification-v4-windows-live-fast-self-test`
- Expected duration: several minutes; configured hard timeout 1,800 seconds
- Scenario/hypothesis: the synchronized v4 source/package can complete the
  exact writer-race phase, one real application build and visible positive,
  and the canonical ordered 12-case runtime-negative registry
- New information: establish the first consecutive fast qualification pass or
  identify one stable terminal scenario before any full or evidence action
- Promotion rung: targeted fast qualification, pass 1 of 2
- Mutation confinement: no evidence destination is accepted; `record` and
  `verify` remain unreachable and all six retained artifacts must remain absent

## Result: fast pass 1 stopped before application build

- Run ID:
  `2026-07-31T22-39-39-992Z-441f8b64-d06c-4e7a-9470-59a51b754834`
- Duration: 14,866 ms
- Terminal result: failed closed with
  `rejected: base manifest qualification boundary drift`
- Stable phase: the nested writer-race premise passed; the run stopped while
  loading the retained base manifest, before application build or launch
- Classification: harness defect. The retained v4 manifest records the
  authoritative exact semantic-mismatch count as 64, while the Windows runtime
  loader retained a stale lower-bound-era literal of 20. The other manifest
  boundary fields matched. Syncthing reported current identical source and
  manifest blocks on both hosts, excluding stale synchronization as the cause.
- Circuit-breaker action: no unchanged retry. Repair and independently review
  the Windows source check, replay the portable source gate, synchronize the
  exact successor, then restart fast pass 1 of 2.
- Evidence result: all six retained artifacts remained absent after the
  failure; `record` and `verify` were not invoked.

## Repair checkpoint and premise replay

- Repair commit: `51e9c72`
- Review result: final `SHIP`; the prior MEDIUM harness finding is handled,
  with nothing pending or rejected
- Local gates: Windows source self-test, release package reconstruction,
  exact artifact comparator, Python compilation, and diff hygiene passed
- Synchronization: Syncthing reported the Windows device had the exact current
  blocks for the repaired `platforms/windows_live/qualify.py`
- Retained evidence: all six Windows artifacts remained absent
- Next gate: replay the bounded writer-race premise on the repaired source,
  then restart fast pass 1 of 2

## Result: repaired-source writer-race replay

- Run ID:
  `2026-07-31T22-54-38-752Z-86de3590-a073-4aa1-863d-bb86bfe61622`
- Duration: 8,782 ms
- Terminal result: `writer-race-self-test` passed
- Evidence result: no retained output; `record` and `verify` remained locked
- Next gate: fresh `fast-self-test artifacts`, pass 1 of 2

## Pre-run record: repaired-source fast pass 1 of 2

- Target:
  `m8-022-application-requalification-v4-windows-live-fast-self-test`
- Expected duration: several minutes; configured hard timeout 1,800 seconds
- Scenario/hypothesis: the repaired exact manifest boundary admits the retained
  package and the synchronized source completes the writer-race phase, one
  real application build and visible positive, and the ordered 12-case
  runtime-negative registry
- New information: establish the first consecutive fast qualification pass on
  repaired source or identify one new stable terminal scenario
- Promotion rung: targeted fast qualification, pass 1 of 2
- Mutation confinement: no evidence destination is accepted; all six retained
  artifacts must remain absent

## Result: repaired-source fast pass 1 of 2

- Run ID:
  `2026-07-31T22-55-08-127Z-6ee8dc13-3a1f-487b-b43c-0b60b1103f7e`
- Duration: 115,558 ms
- Terminal result: passed writer-race premises, one real Windows build,
  positive qualification, and the exact 12-case runtime matrix
- Classification: qualification pass; no failure classification
- Evidence result: all six retained artifacts remained absent
- Next gate: consecutive fast pass 2 of 2 on unchanged functional source and
  package bytes

## Pre-run record: repaired-source fast pass 2 of 2

- Target:
  `m8-022-application-requalification-v4-windows-live-fast-self-test`
- Expected duration: several minutes; configured hard timeout 1,800 seconds
- Scenario/hypothesis: the same synchronized source/package reproduces the
  complete bounded fast path without drift
- New information: establish the required second consecutive fast pass before
  the one full self-test
- Promotion rung: targeted fast qualification, pass 2 of 2
- Mutation confinement: no evidence destination is accepted; all six retained
  artifacts must remain absent

## Result: repaired-source fast pass 2 of 2

- Run ID:
  `2026-07-31T22-57-46-983Z-466c94e6-e051-4e5e-bda8-0c957296711e`
- Duration: 122,213 ms
- Terminal result: passed writer-race premises, one real Windows build,
  positive qualification, and the exact 12-case runtime matrix
- Classification: second consecutive qualification pass; no failure
  classification
- Evidence result: all six retained artifacts remained absent
- Promotion decision: the required two consecutive fast passes are complete;
  promote once to the full self-test

## Pre-run record: full Windows self-test

- Target:
  `m8-022-application-requalification-v4-windows-live-self-test`
- Expected duration: several minutes; configured hard timeout 1,800 seconds
- Scenario/hypothesis: the same synchronized source/package completes the full
  portable, NTFS, build, live-positive, and negative qualification suite
- New information: close the final non-evidence live gate before independent
  pre-record review
- Promotion rung: one full acceptance run after two consecutive fast passes
- Mutation confinement: the target accepts no evidence destination; all six
  retained artifacts must remain absent

## Result: full Windows self-test

- Run ID:
  `2026-07-31T23-00-57-954Z-883cc896-1790-487b-8f62-04fe11ba6de2`
- Duration: 464,498 ms
- Terminal result: live Windows checkpoint, seal, semantic, and path-policy
  rejection cases passed
- Classification: full qualification pass; no failure classification
- Evidence result: all six retained artifacts remained absent
- Next gate: independent pre-record review. `record` remains locked until that
  review returns final `SHIP`.

## Pre-record authorization

- Independent review: final `SHIP`
- Finding status: the earlier manifest-count harness finding is handled;
  nothing is pending or rejected
- Authorized action: exactly one fixed `record` invocation after a docs-only
  checkpoint, exact Windows synchronization, and immediate six-file absence
  confirmation
- Fixed target:
  `m8-022-application-requalification-v4-windows-live-record`
- Fixed command:
  `python platforms/windows_live/qualify.py record artifacts platforms/windows_live/evidence`
- Configured hard timeout: 1,800 seconds
- Expected output: exactly the six configured canonical evidence files and no
  extras
- Circuit breaker: do not retry automatically on failure; classify first and
  keep `verify` locked

## Result: one authorized record

- Run ID:
  `2026-07-31T23-13-28-168Z-d71943b7-2b41-43c0-85d5-0e1d8003e015`
- Duration: 144,445 ms
- Terminal result: succeeded
- Publication result: exactly the six canonical Windows evidence files, with
  no missing or extra configured output
- Evidence-only commit:
  `83e99313ce013970f2e10d8e4e7ec3b4a5d49239`
- Fresh Windows root:
  `9b95ec6101a930193a9b9dd36f9b34c155bc1a729d6506d70b5d32176a7594af3123e5eeff4566915d22cdff54746098`

## Result: postcommit read-only verification

- Run ID:
  `2026-07-31T23-17-26-477Z-e65f6615-e8a0-42a8-8b4c-29a88d1f42a4`
- Duration: 80,868 ms
- Terminal result: succeeded against the clean synchronized evidence commit
- Mutation result: no record action or evidence mutation was invoked

## Independent retained-evidence review

- Verdict: final `SHIP`
- Reconstructed scope: exact six-file evidence successor, four-receipt chain,
  executable digest and x64 PE32+ GUI identity, two-build/archive/link records,
  30-file source closure, 904-file package closure, deterministic result,
  12-case negative matrix, 36-row live module set, and external seal
- Finding status: nothing pending, rejected, or handled in the retained review
- Windows lane status: closed; preserve commit `83e9931` and root
  `9b95ec6101a930193a9b9dd36f9b34c155bc1a729d6506d70b5d32176a7594af3123e5eeff4566915d22cdff54746098`
  unchanged for the six-root combiner
