# M8-023 — bounded Contribution deadline-binding repair acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

**PDD3 accepted and closed within the reviewed/exercised private-core scope. No pending findings.** Local checkpoint over `3bf62916803dfec89e16672a8987c4b911c99add`; no push or product release.

## Finding and repair

The preserved R2 diagnostic established one internal binding gap: both pending
Contribution seal/open deadline mutations published 9001 while retaining a carrier
bound to 9000. Controls and all nondeadline relations passed. Its 61 predicate
mismatches represented one defect, not 61 defects or evidence of remote reachability.

The accepted repair adds eight production lines across three existing functions:
the Contribution result-binding helper receives the actual copied u64 deadline and
compares it with a checked big-endian read of retained carrier bytes [182,190).
Missing bytes reject with AuthenticatedStateConflict. The check follows unchanged
ID/nonce guards and precedes envelope/provenance consumption, fact construction,
absorption and publication. Full-u64 equality and other-family behavior remain
unchanged; this is not an expiry policy or new authentication step.

The checkpoint also retains the original strict diagnostic and its two reviewed
harness corrections, plus a 586-line focused test block and three inert hooks.
Four exact inverse layers recover R2, R1, R0 and prior HEAD. Twenty-one sibling
sources remain unchanged. The original PDD and Confirmation contracts are preserved.

## Verified one-shot execution

One locked/offline compile (14.053192167s) and four exact tests passed without
retries, overrides, timeouts or termination. All five process groups were absent.

- `contribution_deadline_fact_guard_responder_p0`: 1.447703041s; 21 records, 288 predicates.
- `contribution_deadline_fact_guard_responder_p1`: 0.722682292s; 21 records, 288 predicates.
- `pending_contribution_deadline_binding_diagnostic`: 1.609760292s; 15 records, 436 predicates.
- `shared_result_id_guard_branches`: 0.896225792s; 14 records, 57 predicates.

All filters use `bundle6b_bootstrap_control::tests::`. Total: 71 actual records,
1,325 fields and 1,069 passing predicates; zero unavailable or mismatched checks.
The first three streams are stderr; Confirmation is stdout. These are command
elapsed times, not end-to-end delivery time or a completion estimate.

Eight actual fact surfaces each rejected result-deadline, header-deadline and
short-189-byte probes: 24 direct helper rejections with unchanged provenance and
allocation, exact restoration and zero observed local provider/RNG/entropy work.
All eight subsequent genuine transfers/publications and owner/progress checks
passed. These are borrowed helper probes, not eight unrestored facade mutations.
The original two live seal/open deadline mutations now reject before publication;
both controls still complete. The unchanged Confirmation regression passed.
Accumulated setup/operation work, local probes, publication and final residual
remain separately scoped. Zero provider work is not zero CPU computation.

## Review, preservation and limits

Independent source/privacy/schema, metadata correction, final runner and outcome
reviews accepted with no pending findings. Parent verified 1,122 outcome inputs,
both review outputs, 22 sources and fresh release/source/index/HEAD/tool/environment
gates before landing. Additional model-diversity review: **skip** for this bounded,
already independently reviewed repair; no unresolved semantic finding remains,
and cross-family review remains deferred. This does not substitute for future integration review.

PDD1 (role occupancy), PDD2 (core/wrapper mapping) and the schema-state metadata
mismatch are handled. All three historical runtime failures remain FAILED; the
blocked metadata binding remains preserved. The one-state metadata successor
changes no field or success predicate. Read-only review/census metadata corrections
did not replay execution. Failed-build mirrors retain preservation-time hashes,
not retrospective execution-time digests. The inherited unused-import warning is
nonblocking and unchanged.

## Evidence

Private manager root: `<private-evidence-root>`.

- Source: `pending-contribution-deadline-pdd3-source-20260921/`; B SHA384 `5ccdef6d6421b52e16398a8c0daf423b5b16105311cb52e58e4e02337bf36338fc13af08dacbe3f971e70202db586d63`.
- Source review: `pending-contribution-deadline-pdd3-source-review-20260921/`.
- Metadata successor and acceptance: `pending-contribution-deadline-pdd3-source-metadata-r1-20260921/` and `pending-contribution-deadline-pdd3-source-metadata-r1-review-20260921/`.
- Runner/execution: `pending-contribution-deadline-pdd3-runner-final-r1-20260921/`; 44 execution artifacts. Release SHA384 `3749662eb0c720b7861c5d15776660dd1037f02bf3d0b66827950a532d3019b9802adf69af7891c4f487eba692e2489b`.
- Final runner review: `pending-contribution-deadline-pdd3-runner-final-r1-review-20260921/`.
- Outcome: `pending-contribution-deadline-pdd3-outcome-review-20260921/`; review SHA384 `8e2512ccbc677753cb0c3e9cde138bc8a839cf17d7fe45f7f4cee5e02edc988762353caf37069e7a1030b1ffced2140b`.
- Full 115-input aggregate: `a2961ab7be26c8d631168ee7cd697de66b16c4fd03bbc37a5de970c344640f7188851e424a2ae5d1d74b20cc19e041d1`.
- Exact pre-landing README/task/board snapshots: `pending-contribution-deadline-pdd3-landing-preimages-20260921/`.

Landing intentionally makes execution HEAD/index/current-document pins historical;
source bytes and retained evidence remain unchanged. The unrelated environment-file
deletion is excluded. Canonical 2084/16/0 and full equivalence remain unchanged/open.
No exhaustive all-family, negative-domain equivalence, erasure, remote-exploit,
ABI/storage/multidevice/platform/integration or shipping claim follows.
Next: source-only selection of one finite unresolved core obligation, then
independent design review before any implementation or new execution.
