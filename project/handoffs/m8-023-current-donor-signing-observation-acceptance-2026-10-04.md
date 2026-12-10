# M8-023 — current donor-signing observation accepted

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

Date: 2026-10-04. Status: independently reviewed and parent-reconciled, exact observed scope only.

## Accepted result

The exact `bundle6b_bootstrap_control::tests::r2a_row0_donor_signing_observation`
passed once: **1 passed, 715 filtered, 1.80s libtest / 2.559981333s command**.
Its separately accepted current compile took18.60837625s; the test attempt used
zero compilation and the retained accepted binary. Both attempts are consumed;
no replay. All28 records/87 fields, complete raw streams, normal drops and actual
thread joins, process exit and unchanged postflight are independently accepted.
No pending bounded findings remain.

**P-SIGN-1 is satisfied for the exact four selected signing returns.** Both roles
returned actual Completed donor nominal seals. Unchanged error propagation through
the two proof/signing slots establishes all four successful e7/e8 ML-DSA/hybrid
returns with the actual role keys and full TBS inputs. This is a source implication
from actual outer results, not direct inner instrumentation or copy-count inference.
`copies=2` alone would not establish signing success.

Each role retained two genuine Default graphs while constructing the second,
passed the full first-consumer pair checks, completed ordinary base C3, and then
completed the donor nominal seal with state/provenance checks. Base candidate/open
did execute; **donor candidate/open/append/mutation did not**. Q2's conditional
ordinary-base context bridge remains bounded, now with its prerequisite observed
in these exact runs. Full original B57301–57397 extension remains unaccepted.

## Source and measurement scope

One additive380-line/16159-byte test-only block is the only source change.
Removing it recovers all3350988 original bytes and the prior HEAD source exactly.
Current source SHA384:
`e98ab0dd2a5a5c5dda7b01dec22c35b9358f0dfddac250be10d03d906bb61baaea64c8db0e353a9348834cadd0ad83ec`.
Added current B57283–57662 has no original counterpart; old B57283 onward maps
by +380. Production and all previous test bytes remain unchanged.

Whole outer donor-seal active-thread provider TLS windows were P0 21→36 (delta15)
and P1 24→36 (delta12). They are not individual signing, global work or direct
primitive/hash counts. No zero-hashing inference follows. Source-requested32MiB
stacks are not measured peak stack/RSS or a universal resource bound. Normal drops
and joins are not physical/all-copy erasure; ordinary snapshots retain ordinary
Vec semantics and process-global hook/noninterference premises remain explicit.

## Review and custody

Evidence root: (internal process record).

- Parent acceptance: the private manager receipt, SHA384
  `6da974c0ed6843b9057b407d5fe43c9085a6517d7d6674a70a210f48c1837728c90cb0e14ffb1ea7eff9d33f77a88562`.
- Independent actual-outcome review: `review/test-outcome.json`, SHA384
  `de89bd3e05b6057ef69dfd6b8104947063811655b1a8bb1dfc63af477f0d37ea4e2456a1e005947f545db6076736eaac`.
- Compile-only acceptance: the private manager receipt; actual build review
  `review/compile-outcome.json`. Retained binary SHA384 begins07822e62.
- Test release: the private manager receipt, SHA384
  `6854f7cc9a7fe94b551aaeb4eb0736092d0c6c7e7eb450bac4882152dec649aadb015f969930fa43a6deaa621f2a6243`.
- Complete raw evidence: `test-runner-r1/execution/`; stdout196 bytes/df193182,
  stderr1633 bytes/8beb21bb. Accepted parser's saved-stream replay was byte-identical.
- Parent verified7 source files/45 spans/25 evidence pins,390 frozen inputs,
  3048 runtime pins,654 retained files/full modes and121 provenance artifacts.
- Pre-landing HEAD7b0c503af58e8c4b577d7d955147af50aa371541, physical index
  1375759 bytes/d2be47c5, staging empty. Exact executed task/board/index and review
  overlay preserved in `preimages/test-execution/` before documentary landing.
- Group1159 was reaped/ended; parent signal0 established absence. No termination
  signals or escaped-descendant proof claimed.

QCR-ARTIFACT-1/ENTRY-1/STATUS-1/POSTFLIGHT-1 and QTR-MODE-1 are handled; original
rejected runners and all attempts remain immutable. Q-CAND-DOC-1 is a citation
erratum, not a source repair: original arms57329–57332/57375–57378, donor calls
57333–57344/57379–57390, finishes57345/57391 (current +380). The review's line-slice
hash-helper correction is preserved and final reference validation passed; it was
not a product failure. Independent candidate, runner, build and actual outcome
reviews cover this unchanged source; an additional duplicate review is skipped
because no new source or acceptance scope is introduced by this landing.

## Still open and next action

No arbitrary-randomizer theorem, signature inequality, donor candidate/decrypt/
verify/reseal/open/append/mutation, full caller/equivalence or shipping claim.
Canonical2084/16/0 and18deferred remain unchanged. J-DOC-HIST-1,
M-CONTEXT-1/M-EVIDENCE-1 and N-DOC-1 historical limitations remain explicit.
Durable selection/storage, M8-025, ABI/integration and broader obligations remain open.

Next is source-only triage of the earliest unbridged donor continuation after
this accepted seal, with exact original/current coordinates and context premises.
Do not automatically add a fixture or rerun a retained binary. Any later source
proposal, installation, compilation or test requires its separate applicable gates.
This checkpoint contains the reviewed test insertion, task, board and this handoff
only; unrelated setup changes/deleted env remain untouched. No push or runtime release.
