# M8-023 — bounded Contribution same-call association repair acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

**PCC1 accepted within the reviewed/exercised private-core scope. No pending findings.**
Local checkpoint over `b4e139bd1c532ac6bb1a7d947dfc3c814a0dc77a`; no push or product release.

## Finding and repair

The original PCC diagnostic established one same-call association gap: two genuine,
coherent donor wrapper+terminal substitutions completed and published while retaining
the target core/result/carrier. Controls passed. This did not invalidate PWC1's
bounded pairwise consistency acceptance and does not establish remote exploitability.
The failed attempt, including its enriched partial-summary evidence, remains FAILED.

The repair adds a private nominal optional completion binding outside mutable
provenance on both pending owners. Actual construction/authentication captures it
before pending completion. A domain-separated streaming SHA-384 binds eleven framed
public tuple components, including the whole carrier, wrapper, core and terminal.
Both existing fact helpers check it after unchanged ID/nonce/history/deadline/PWC1
guards and before carrier/provenance consumption. Other families carry None and
skip this check; publishers discard the ephemeral binding. Facts still derive from
the actual producer/authenticator, not from the digest as a new source of authority.

Seven existing functions, two pending-owner fields and the private type/helper change;
the new fixture is isolated with an inert dispatch and optional bytes/count-only
hash observer. No new wire/API/storage field, provider work, secret input/copy,
production concatenation buffer or cryptographic reauthentication is introduced.
Optional inline layout overhead is unmeasured. Four exact inverse layers recover
the failed PCC source, its two test corrections and the actual prior HEAD source.
All 21 sibling sources remain unchanged.

## Verified single attempt

One locked/offline compile (15.298751708s) and nine exact single-threaded filters
passed without retries, overrides or timeouts. All ten process groups are absent.

| Filter suffix | Seconds | Records | Strict predicates |
|---|---:|---:|---:|
| pending_contribution_same_call_fact_guard_responder_p1 | 1.840294792 |22|2574|
| pending_contribution_coherent_pair_provenance_diagnostic | 2.167568042 |19|1172|
| pending_contribution_wrapper_fact_guard_responder_p1 | 0.551919791 |16|1291|
| pending_contribution_wrapper_provenance_diagnostic | 2.124668250 |19|877|
| contribution_deadline_fact_guard_responder_p0 | 0.652047916 |21|288|
| contribution_deadline_fact_guard_responder_p1 | 0.731102583 |21|288|
| shared_result_id_guard_branches | 0.917452083 |14|57|
| n1_contribution_result_binding_p1 | 0.675221917 |13|89|
| m4_contribution_result_id_binding_p1 | 0.725041250 |29|248|

All use `bundle6b_bootstrap_control::tests::`. Total: **174 records,7,370 fields,
6,884 passing strict predicates; zero mismatched/unavailable.** All eight inherited
filter objects remain exact. N1/M4's reviewed schema adapter preserves singleton
values and unpredicted nonnegative observations; the runtime parser is unchanged.
Command timings are not end-to-end delivery time or completion percentages.

The two original coherent-pair mutants now return AuthenticatedStateConflict without
publication, while controls complete. Six direct negatives per helper cover missing
binding, changed binding, foreign pair, genuine donor binding+pair, proof-body byte
and carrier ciphertext byte. All twelve preserve the mutated owner before exact
restoration. Actual enclosing seal/open continuations then complete; helper Result
observations are separate from lifecycle outcomes and no synthetic refill is used.

All 124 new-hash windows reconcile causally to 18 completed hashes / 518,814 bytes: four
producer captures, four natural transfers and ten present-binding negative helper
checks. Missing-binding checks do not hash. The observer measures only this new
helper, not every SHA-384 or CPU operation. Provider/entropy/derivation work and
returned-state validation are separately observed. No zero-total-work/allocation
claim follows. Donor/target/unused-peer custody and old-hook isolation pass.

## Review, reconciliation and retained history

Design/blind audit, concrete design, source/privacy/schema, runner preparation,
final runner and independent outcome review accepted without pending findings.
Parent verified 1,997 outcome inputs/two outputs, 85 execution artifacts, independently
reconstructed all raw predicates, and reran only fresh pure release/source/index/
HEAD/environment/schema/115-input integrity gates before landing. No target rerun
was needed. Additional model-diversity review: **skip** for this bounded,
independently reviewed repair; cross-family review remains deferred and no semantic finding remains.

PCC1 and prior PCC-S1/R1-T1/R1-E1/PWC1/PDD findings are handled. The original PCC,
PWC and deadline R0/R1/R2 failed mirrors remain in place; all 53 PWC1 and 19 original PCC
execution artifacts remain preserved. Mirror hashes are preservation-time only,
not retroactive execution-time hashes or reproducible-build claims. The inherited
unused-import warning remains nonblocking. Read-only receipt/path normalization
corrections did not mutate evidence or replay any execution.

Private manager root: `<private-evidence-root>`.

- Source: `pending-contribution-coherent-pair-pcc1-source-20260921/`; B SHA384 `aa76c521000c32b7baa392f7cf6302fde982a2d349e52916f83dce0edec23dd5f17da0ba0be263bd2fa3dcfbb87a00e2`.
- Source review: `pending-contribution-coherent-pair-pcc1-source-review-20260921/`.
- Runner/execution: `pending-contribution-coherent-pair-pcc1-runner-final-20260921/`; 85 execution artifacts.
- Release SHA384: `6afa18e65042abfe2541bcb35538b481898892a33e53d03823208f1e39ebd7e403dda42986fb26e3989b384093417175`.
- Outcome: `pending-contribution-coherent-pair-pcc1-outcome-review-20260921/`; review SHA384 `9c6ee0d8d6898105638818306f5c1d8955fd2be8a57a80734a4de868790e7c532645f86b34ca2811295f4599c011bfbc`.
- 115-input aggregate: `dc2aa4c7d0d8489b21609acb3836ad960f0892252edfc96dbc411bdbad37630f51381ee6e3344d5a91e48fcd48d7f81a`.
- Exact pre-landing README/task/board: `pending-contribution-coherent-pair-pcc1-landing-preimages-20260921/`.

Landing makes execution HEAD/index/current-document pins historical; accepted source
bytes and retained evidence remain unchanged. The unrelated `.env.local` deletion
is excluded. Canonical 2084/16/0 remains unchanged; full equivalence remains open.

## Limits and next action

Actual facade mutation coverage is Default/responder-P1 P0 seal/authenticated-open;
both shared helper forms have six direct cases. Eight Contribution facades have
source reachability evidence, not eight-path measured runtime coverage. This private
unkeyed commitment does not resist arbitrary anchor recomputation/full-owner
replacement, compromised source/provider or collisions, and does not independently
revalidate signatures or HPKE. No complete mutation matrix, remote exploit,
ABI/storage/integration/multi-device/platform or shipping claim follows.
Next: source-only selection and independent design review of one finite unresolved
approved core obligation; do not infer an automatic broader matrix or new execution.
