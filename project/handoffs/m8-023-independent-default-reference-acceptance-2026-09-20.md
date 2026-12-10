# M8-023 — independent Default/P1 construction reference acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

## Accepted scope

Parent accepts one genuine Default/responder-P1 **nonstaged post-C2 canonical construction reference**, following independent design, source/privacy/schema, runner and runtime-outcome reviews. Base checkpoint: `fcd32743ca7f4c89cd67488bf911c011ca996354`. This note and seven additive cfg(test) modules form the next local checkpoint; no production behavior changes or push.

The reference owns its own genuine C1/C2 pair, constructs 30 candidates using 14 layouts and 34 verified signing slots, and passes actual PT/BT/BI/BP/BR/BF validators plus one transcript constructor. Two independently constructed challenge ciphertexts are sealed/opened and bound into responses. The real final owner remains conditional. No staged target result serves as the oracle.

## Verified execution

Corrected source B SHA384: `7542427eb1884fb10709d9ed6c772c79f25436932c21b5cbe01215f1eb36b7886000af38da7e097da759ead0eb63bf44`.

- One locked/offline compile: exit0, 6.894028917s.
- One exact test: `bundle6b_bootstrap_control::independent_default_fixture::independent_default_p1_construction_reference`; exit0, 2.131065208s; one passed, zero failed.
- Three ordered stderr records satisfy all 17 success predicates; no fixture rows. Six validators, one constructor, 34 verified signing slots, two seals/opens/plaintext matches.
- One real setup helper expands to four named C1/C2 calls. Zero post-C2 staged calls is source-callgraph accounting, not a dynamic facade counter.
- 90 provider calls were observed after setup through construction/validation; not predicted and not interchangeable with boundary counts.
- No timeout or retry. Both process groups29793/29814 ended. Observed command sum9.025094125s is not end-to-end delivery time.

Independent outcome review ACCEPT has no pending findings. Parent verified all378 review-custody files and report,19 execution artifacts,14source pins/index/HEAD and the115-input build aggregate before checkpointing. Aggregate: `c6904339ea91e375327a7cac7474c979b9370cb6fe685effe082acba8b8c402fd23e95b44ebc09641efe9b566756051e`.

## Failure and correction reconciliation

The initial attempt compiled (12.365s) but stack-overflowed/SIGABRT (0.824s) before IDC output. Its provider progress is unknown, not zero. It was never replayed or relabeled successful. Retained-binary inspection showed substantial unoptimized frames; nearby fixtures use explicit larger stacks. A separately reviewed wrapper-only correction puts construction, TLS observation and owner destruction inside one named joined32MiB zero-capture thread returning unit, with opaque failure handling. No protocol/schema/environment/profile changes or automatic stack escalation.

A fresh independently reviewed runner and distinct parent release produced the successful result above. This handles the runtime failure **for this bounded fixture**, not an exact historical crash diagnosis or proof of minimum stack needs. Original37 failed-runner files and four durable binary-mirror artifacts remain preserved. Mutable target-output pins from the original build are historical after recompilation, not current source requirements.

D1 causal C2 origin, D2 protected secret scratch/streaming digest and D3 independent signature-context checks are handled in source and review. Historical R1/C1/B1 and OHR findings remain handled. No findings pending within this accepted slice.

## Limits and remaining obligations

This supplies one independently constructed post-C2 reference lane for M2; it does not by itself perform the paired 24-input comparison or close all M2 recipes/roles. Shared C1/C2 implementation and canonical codecs are not claimed independent. E/M1 absent legacy fields, remaining S/M3, full P, lifecycle/history/custody semantics and literal whole-domain equivalence remain open. Conditional BF authority is not live production authority; inherited BP plaintext retention/Debug and provider/hash internal erasure limitations remain explicit.

Canonical counts remain **2084 individual /16 coherent /0 fully closed equivalence cells**. No shipping/product/rollback/multi-device acceptance or requirement relaxation. Next work requires a source-grounded bounded obligation recommendation and review; no broad adapter/comparison execution is implicitly released.

## Durable evidence

Workspace root: `<private-evidence-root>`.

- `independent-default-construction-design-r2-20260920/` and `independent-default-construction-design-r2-review-20260920/`.
- `independent-default-construction-source-20260920/` and `independent-default-construction-source-review-20260920/`.
- Initial consumed `independent-default-construction-runner-final-20260920/` and failure `independent-default-construction-outcome-review-20260920/`.
- `independent-default-construction-failure-binary-20260920/` preserves the original binary/fingerprint.
- Stack design/source/reviews: `independent-default-construction-stack-{design,design-review,source,source-review}-20260920/`.
- Accepted execution: `independent-default-construction-stack-runner-final-20260920/` (execution-report/manifest/raws); separate final runner review and `independent-default-construction-stack-outcome-review-20260920/`.
- Outcome report SHA384: `ff37c111ddc21c81b408397348a2031bf8a4852eeed809da5c5889cf5a89bf46813b66ca0cf6d0e94abe889946e978be`.

Checkpointing deliberately changes HEAD/index after accepted verification; execution-time HEAD/index receipts then become historical. Source bytes must remain equal to accepted pins. Unrelated experiment `.env.local` deletion is excluded.
