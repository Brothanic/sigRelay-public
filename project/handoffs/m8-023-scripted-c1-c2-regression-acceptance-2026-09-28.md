# Bounded scripted C1/C2 regression acceptance — 2026-09-28

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

## Accepted scope

This packet independently accepts the existing scripted four-operation regression
on native-binding production checkpoint ed7aeaf, after the seven-filter packet
landed at918aad87e663cf4818d78424accc122663a3565c. Only four existing test assertions
change: complete receiver state, seal result ID, open plaintext and open result ID
retain their exact equality operands and borrowed once-only evaluation while
failure messages become fixed public labels SCR_PRIV_001..004. Canonical-state
temporary lifetime, equality dispatch, assertion placement and all success checks
are preserved. All36 previous complete REG comparison blocks and all production/
unselected bytes are unchanged; the complete inverse equals HEAD.

SCR-PRIV-1 is handled at installed-source/privacy scope and successful compilation.
SCR-DYN-1 is handled only for this bounded script. No pending/rejected findings.

## Sole actual attempt

One reviewed preflight and one runner invocation, without retry or repair:

- Compile: exit0,5.112053042 seconds.
- Exact test: bundle6b_invitation_reply::tests::scripted_four_operation_roundtrip_commits_each_state_transition_atomically.
- Test command: exit0,2.771274875 seconds; libtest reports1.46seconds separately.
- Raw ordinary libtest:1passed,0failed,0ignored,0measured,711filtered out; exact
  single identity/header/summary. No per-case protocol records were emitted.
- Test stderr retains only the exact known typed_digest warning and normal Cargo
  framing; compile framing is separately preserved. No fixture output or panic
  allowance, suppression, hook change or stack override. Existing8MiB thread and
  lifecycle once-hook/TLS containment remain unchanged.
- Groups12381/12404 freshly absent; no termination required. Each command used
  nice10 once and its300second bound; the bound is not a duration promise.

Independent source attribution through the successful synchronous/joined tail
covers the retained C1/C2 status, complete selected result/state, role/intent,
provider/entropy-failure schedule, local reset counters, private-drop and transition
assertions. The28 phase groups,27 syntactic calls,41 source-expanded calls and
seven prescribed positive completions remain **source assertions, not newly
measured runtime records or work counts**.

Only caller rows13/14 discharge this scripted contract. Eight prior rows retain
their earlier acceptance without new run credit;20 others remain deferred. The
prior seven filters were not rerun. Candidate lifecycle-fill0 is not provider0:
HPKE/authentication may precede it. Only actual reset-local counter/drop windows
and the retained draw trace receive bounded credit. Count-only state predicates
are not complete-state equivalence. Fresh alternate intent/role before binding
is not durable first-selection, changed-reuse, retry/crash atomicity or M8-025
acceptance; the word atomically in the test name adds no such guarantee.

## Independent evidence and custody

Evidence root E:
<private-evidence-root>

- Outcome: post-c1-c2-regression-scripted-outcome-review-20260928/review.md
  SHA3846b9f2e9058d7c64eaec31a7f9411a84485fe867b361ff0c2b8daa009946601f9a61d4f285e71b3e20c9c563e8fdd0188.
  ACCEPT_BOUNDED_SCRIPTED_C1_C2_REGRESSION;5809inputs/6outputs/7physical.
- Execution: post-c1-c2-regression-scripted-runner-20260928/execution/report.md
  SHA384e2b4734bddb9a82e3dc5069cd430bcc6a8804cda2497d45f45d8700cd832d3f8196f3437c2531b3464cbda81b334db57.
  5786inputs/85artifacts/86outputs/87physical across the whole runner root.
- Source/privacy: post-c1-c2-regression-scripted-source-review-20260928/review.md
  SHA38406d2f5e1068314bf172059fdf7dcf07e29cdcb373d185b3a639fb9168fc18878339e55d4c9b6b7e55a2bbf8a4cc5b482.
- Runner: post-c1-c2-regression-scripted-runner-review-20260928/review.md
  SHA3847b16b85513c055d79d9bd65ebcc14b2b0caeaa85bb9008d072f44af834559e358581c02ddad455f2ba0d9b727af3b6f6.
- Parent final checks: post-c1-c2-regression-scripted-parent-pre-landing-20260928.json.
- Fresh115-input execution digest:
  0be3758053a10f52a001edbd0388ec3d9644905455badffe53898aa58bc0ee6e84518d1bfb9d59798be56ef006590697.

Parent authenticated the full outcome and freshly checked actual release/source/
environment/contract/inverse/build digest,22sources/fourdocs/physicalindex/HEAD
and process absence before documentary landing. Historical22manifests/17outcomes
and failedSRV152/53/54,SRV1R1/GNAC63/64/65,NAS55/56/57,REG123/124/125 packages remain
immutable. Saved document preimages preserve pre-landing seals; deliberate landing
makes their doc/index/HEAD pins historical. The new local checkpoint records
current custody; old source receipts are never represented as newly run source.

SCR-DES-M1/M2 pin-reader and SCR-REV-M1/M2 reviewer corrections remain handled.
SCR-REV-C1 clarified that two author pins were partial excerpts; independently
verified complete REG_PRIV_004/028 blocks preserve the full operands. SCR-RUNREV-M1
corrected the checker to probe an actually byte-pinned tool; M2 corrected block
delimiter assumptions. Original evidence is retained. No executor or outcome
reviewer correction or execution replay occurred. All findings are handled.

The local checkpoint contains I plus README/board/task/this handoff only. Other21
sources, including production, and unrelated environment deletion remain untouched.
No push or activation. Additional model-diversity review optional/skipped; separate
source, runner and outcome reviews are complete; cross-family review remains deferred.

## Remaining obligations and next action

Other20caller dispositions, Q01/Q02/retained-production chronology, downstream
C3–C17/history, seed/key/donor regressions, complete legacy/staged equivalence,
full association, durable selection/retry/persistence/M8-025, ABI, integration,
multi-device and shipping remain open. No universal no-output/zero-work,
13-counter/seven-custody credit; canonical2084/16/0 unchanged. Next is source-only
selection of the next literal mandatory dependency and independent reconciliation,
not an automatic inherited-suite replay or new mutation campaign.
