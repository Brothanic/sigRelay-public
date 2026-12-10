# M8-023 — bounded actual Contribution-seal correspondence acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

**Accepted after independent source, runner and runtime-outcome review; no pending findings.** Local test-only checkpoint over `645ef9c234a347bb3145960e6612014226d3a491`. No push or product release.

## What this establishes

For Default/responder-P1/P0 sender/step0, two independently owned genuine C2 states feed actual legacy Exact `seal_contribution` and staged `seal_p0_initiator_contribution`. Both Completed outputs agree in the tested common domain: complete canonical wrapper/core/proofs, entire real encoded carrier/publication, returned protected state and common progress. Lane-specific ownership/root checks and explicit noncommon legacy history remain separate; no legacy transferred fact or missing history was fabricated.

Only two additive cfg(test) blocks in bundle6b_bootstrap_control.rs were added (699 lines). Production, old helpers/tests, all17 accepted privacy repairs and21 sibling source files remain byte-identical; exact incremental and full inverses are retained. The fixed64MiB joined zero-capture thread owns construction and destruction. No ABI or production access seam changed.

## Verified run

Exactly one compile and one exact test, no retries/timeouts:

- Compile: exit0,8.453361958s.
- Exact filter `bundle6b_bootstrap_control::independent_default_fixture::default_p1_contribution_seal_correspondence`: exit0,2.744188667s command elapsed; libtest body1.90s.
- Eight stderr records,92 success predicates; one passed test and no failed test. Both process groups ended.
- Two real target seals:12 provider calls each,2 signs/2 verifies/1 HPKEseal per target. Legacy/staged scripted draws1/4 are source-callgraph counts, not a common dynamic draw observer.
- Separately measured returned-state validation:2 helpers,8 provider calls,6 stored derivations; pure comparison observed0 provider/OS/seam work.
- Eight setup calls and10 named lifecycle calls are explicitly source-expanded. Reference validators/signatures/challenge work and observed90 post-setup provider calls remain separate; no whole-run total is inferred.

Coverage includes2wrappers/36fields/4proofs,8invitation/16reply checks,26prior predicates covering9mapped roles,22structural joins and12history probes. The inherited unused-import warning remains nonblocking; no fix or rerun was performed.

## Finding disposition

CSC1 was found before execution: returned-state binding validation derives public keys and had been placed inside a pure-zero observer interval. Reviewed R1 measures that validation separately, retains all original comparisons and84 predicates, adds8 validation predicates, and preserves strict pure-zero checks. Independent runtime review confirms this partition in the actual run. CSC1,PCD1/PCD2 and prior accepted findings are handled; no pending/rejected finding. R0 source and rejection remain immutable history.

## Evidence

Private manager evidence root: `<private-evidence-root>`.

- Accepted source: `contribution-seal-correspondence-source-r1-20260920/`; B SHA384 `108ab2ee0df6c616a527236e5f815ca592072e0de0aa17901860ae1e25b538ed259ccbe7d367e018f79733dfc41b0d07`.
- Source review: `contribution-seal-correspondence-source-r1-review-20260920/`.
- Bound runner/execution: `contribution-seal-correspondence-runner-final-20260920/`; release SHA384 `038dfbbb647e6d1ad4face2696e6c4436442d8491fdc765d56cabb75b285f9d7c0f8711ed50b08f0cd3482298241c26d`.
- Final runner review: `contribution-seal-correspondence-runner-final-review-20260920/`.
- Outcome review: `contribution-seal-correspondence-outcome-review-20260920/`; review SHA384 `846a6a75a85e522b15a3d806e0a098c4ffa4d62d4666b32d09e69a374e2b80b928f9bc12ce4775c4ea166987c00f1d6f`.

Independent review verifies19 execution artifacts,17 preparation artifacts,457 historical ancestors,31 binding inputs,22sources and115-input aggregate. Parent verified94 review inputs/report and live pre-landing index/HEAD. Aggregate `eec3cbb32fe16eb107eb3ed1cc7a929f6fbc7194b880b9d131259824a63a09041fe65b26347a17c3ad209a9ee7fd5142` remained unchanged. Landing intentionally makes old HEAD/index/document pins historical; source pins remain unchanged. Historical failed attempts and binary mirrors are preserved.

## Remaining obligations

One positive actual-consumer/result link is not full equivalence. Every-vector/every-consumed-fact substitutions, original-history differences, other consumers, receives/finalization, mutation coverage, erasure, live authority and storage/ABI/multi-device/product completion remain open. Shared setup/codecs/lower providers are not independent crypto implementations; Bundle3 conditional and inherited BP retention limits remain. Canonical2084/16/0 unchanged. Next: source-only selection/design of the next finite obligation, followed by independent review before implementation/execution.
