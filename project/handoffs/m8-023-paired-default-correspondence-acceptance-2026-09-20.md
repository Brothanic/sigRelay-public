# M8-023 — paired Default/P1 graph correspondence acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

## Accepted scope

Parent accepts one bounded deterministic comparison of the independently constructed
Default/P1 post-C2 reference with a separately constructed genuine staged graph.
Base: `546806a480805c72280fd4643f406eff4a83cdae`. Changes are test-only B/I
comparison bridges plus 17 operand-preserving opaque assertion repairs across B/I/R.
Production semantics and the accepted standalone reference remain unchanged.

Independent design, source/privacy/schema, final runner and outcome reviews accepted.
PCD1 (17-site privacy census) and PCD2 (nine retained prior-key roles) are handled,
as are previous D1–D3/R1/C1/B1 and reference/OHR findings. No blocking findings remain.
One unused test-only import warning is nonblocking; frozen source was not changed
or rerun merely to remove it. Additional cross-model review: skip for this bounded
reconciliation; independent review covers the risk and cross-family review remains deferred.

## Verified result

- One locked/offline compile: exit 0, 11.506183292 seconds.
- One exact test: `bundle6b_bootstrap_control::independent_default_fixture::paired_default_p1_correspondence`;
  exit 0, 15.569238875 seconds, one passed and zero failed. No retry or timeout.
- All 11 raw records and 78 success predicates passed. Owned process groups
  33154/33213 ended and were independently found absent.
- Observed comparisons: 52 wrappers, 632 canonical fields, 68 proof slots,
  36 transcript facts, 10 origin facts, 80 direction members, 16 invitation
  members, 32 reply members, 36 prior-role predicates, 44 structural joins,
  120 challenge predicates and 119 own-guard groups.
- Six comparator-only provider/randomness/seam/entropy counters were zero.
  Reference construction observed 90 provider calls after setup; this is not
  a whole-run total or an assumed acceptance value.
- One staged-helper invocation was measured. Eight setup + 52 control + four
  challenge = 64 lifecycle calls is explicitly source-expanded accounting.
  Reference six validators/one constructor/34 signing slots/two challenge
  round-trips remain separately accounted.

Parent verified 36 outcome-review input pins, report, 22 live sources, physical
index/HEAD and all 19 execution artifacts. Independent review additionally verified
115 build/config inputs, tool/environment custody and historical failure evidence.
Aggregate: `6bd4eb414d84686950a84617e9edd1c6156363a53b839af5f3e214e90141594f99a14fe3f8400119ff2e7f7ee510f192`.
Commit intentionally changes HEAD/index after acceptance; source pins stay current.

## Limits and next action

This establishes a graph-correspondence premise, not actual legacy consumer/result
equivalence. Challenge evidence compares authentic retained digests/commitments,
not unavailable staged ciphertext bytes. Representation-specific roots are checked
against their own origins, not asserted equal. Missing original/intermediate history,
publications, full substitution classification, live authority, erasure, integration,
multidevice and product acceptance remain open. A810–815/A1593–1598 are unchanged.
Canonical counts remain **2084 individual / 16 coherent / 0 fully closed equivalence cells**.

Next: source-grounded design of the smallest actual-consumer comparison, provisionally
P0 Contribution step0 using independent genuine C2 owners and actual staged publication
capture. Preserve distinct entropy consumption scripts; no rewinding terminal state,
contract waiver, broad adapter implementation or new test execution is implicit.
Unrelated experiment `.env.local` deletion is excluded; no push.

## Evidence

Under `<private-evidence-root>`:

- `paired-default-correspondence-design-r1-20260920/` and independent R1 review.
- `paired-default-correspondence-source-20260920/` and source review: exact
  additions, 17 assertion repairs, inverses, 22-source pins and record schema.
- `paired-default-correspondence-runner-final-20260920/`: reviewed release,
  raw outputs, execution report and 19-artifact manifest; separate final runner review.
- `paired-default-correspondence-outcome-review-20260920/`: independent ACCEPT.
  Review SHA384: `5828e9d99a027beb22496d839de59df605e4fb4c731cb77484c3c512edbd60b0db1fd5f23f4fcb62146708a8d887cff5`.
- `paired-default-correspondence-parent-acceptance.json`: manager reconciliation.
