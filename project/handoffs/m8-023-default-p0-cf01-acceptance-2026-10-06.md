# Default responder-P0 CF0–CF1 comparison — accepted

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

One bounded positive comparison is independently accepted on 2026-10-06. The two separately owned implementations run their own CF0 seal/open and thread their own real results into CF1. Complete returned results, successor states, all 16 public fields and common progress through step2 agree; noncommon origins/history remain distinct.

## Verification

- R4 source review: private review record, result `a3326850…`.
- Native build: one compile, 18.531s, zero errors and seven unchanged expected warnings; accepted review `09093166…`, binary `ee720c4f…`.
- Exact test: `bundle6b_bootstrap_control::independent_default_fixture::default_p0_cf01_complete_correspondence`; one passed / 722 filtered. All 17 records / 266 fields, 4,736 stderr bytes; libtest2.49s, capture3.143413s.
- Independent actual review: private review record, result `422aa638…`. Child/outer0, EOF, reap, group absence and postflight passed. Pinned source plus successful normal return establishes the selected comparator/reference drop and dedicated-thread join.
- Parent acceptance and full pins: private engineering record.

## Repairs and scope

Test-only changes touch bootstrap control, invitation/reply and contribution proof fixtures. The fixture-key selector, responder proof-wrapper selection and stage-aware key/public-control comparisons are independently reviewed. Canonical key indices are unchanged. The P0 responder correctly lacks two initiator controls through CF0, while CF1 requires their exact presence/equality. Complete legacy controls are explicitly Some; absence is not inferred from a failed byte match. Existing P1 post-CF0 paths keep their exact-present checks.

The earlier manager directional-readiness condition and later sole-wrapper diagnosis were wrong and are superseded by the source-derived role/stage/endpoint mapping. R2 and R3 failed runs remain NONPASS evidence; they are not relabelled by R4 success.

Observed provider windows: reference90; each lane CF0 seal15/open10, CF1 seal12/open13. Each stage preparation/validation22 provider calls and16 stored derivations. Reference acceptance counters34/2/2/2, six validators and one constructor completed. Source-derived setup/draw counts remain distinct from measured entropy/provider work; zero comparison counters are not total zero hashing or allocation.

No production behavior change, CF2 continuation, broader matrix/caller closure, memory-erasure proof, integration or shipping acceptance follows. M8-023 remains in progress; canonical counts2084/16/0 and18 deferred callers are unchanged.

## Pilot conclusion and next action

An implementation agent produced the accepted candidate under a deliberately constrained author-only workflow. The owner reported Medium effort and 257 seconds for R4. Provider identity, usage and comparative speed were not independently established. Because the author could not build or test the candidate, the pilot did not measure autonomous end-to-end performance. A follow-up pilot should permit bounded author testing and repair followed by independent review. This acceptance selects and launches no successor.
