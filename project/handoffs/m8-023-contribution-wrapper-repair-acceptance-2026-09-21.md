# M8-023 — bounded Contribution wrapper-binding repair acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

**PWC1 accepted and closed within the reviewed/exercised private-core scope. No pending findings.** Local checkpoint over `16308728e6ab5c35031734b565fd160233d5c44b`; no push or product release.

## Finding and repair

The original diagnostic established one internal pairwise binding gap: two genuine
wrapper-only mutations completed and published with wrapper/terminal disagreement.
Controls and other custody relations passed. Its 75 predicate mismatches represent
one defect, not 75 defects or evidence of remote reachability. That attempt remains
FAILED; its raw evidence and seven build outputs remain preserved.

The production repair inserts 19 lines in `contribution_result_binding_matches`,
inside the Contribution branch after unchanged ID/typed-nonce/deadline guards.
It requires the canonical 16-byte Contribution frame/object prefix, exact 11,208-byte
wrapper length, matching embedded canonical core [16,4406), and matching retained
terminal [11160,11208). Checked slices and existing fixed-length constants are used.
Both fact helpers check before carrier/provenance consumption and publication.
No provider/hash/signature verification, allocation, secret access, new wire/API
format or other-family policy is introduced.

This checkpoint retains the original 1,808-line test-only diagnostic addition and
adds the reviewed repair: guard insertion, isolated 769-line test block and one
inert dispatch. Two exact inverse layers recover the failed-PWC source and prior
HEAD. All 21 sibling source objects and inherited source are unchanged.

## Verified single attempt

One locked/offline compile (12.135923916s) and five exact single-threaded tests
passed, without retries, overrides or timeouts. All six process groups are absent.

| Filter suffix | Seconds | Records | Strict predicates |
|---|---:|---:|---:|
| pending_contribution_wrapper_fact_guard_responder_p1 | 1.333885417 | 16 | 1291 |
| pending_contribution_wrapper_provenance_diagnostic | 2.100791334 | 19 | 877 |
| contribution_deadline_fact_guard_responder_p0 | 0.655979833 | 21 | 288 |
| contribution_deadline_fact_guard_responder_p1 | 0.712697375 | 21 | 288 |
| shared_result_id_guard_branches | 0.893728542 | 14 | 57 |

All use `bundle6b_bootstrap_control::tests::`. Total: **91 records, 3,076 fields,
2,801 passing predicates**, zero mismatched or unavailable. All 1,510 inherited
predicates and filter objects remain exact. Confirmation has 14 stream records
and 11 explicit success descriptors. Elapsed values are command timings, not
end-to-end delivery time or a completion percentage.

Both original live wrapper mutations now return `AuthenticatedStateConflict`
without publication; both controls still complete. Ten direct helper probes cover
missing provenance, truncation, coherent wrong kind, embedded-core mismatch and
terminal mismatch across both ownership forms. Complete malformed-state custody
and non-consumption pass before exact restoration; both real facade continuations
then complete. Helper Result observations are not lifecycle publications.

Thirteen work counters remain zero in designated pure rejection, comparison,
restoration and residual windows. Production and returned-state validation work
remain separately measured. The deadline orientations and unchanged Confirmation
regression pass. No secret-copying helper or value-format assertion was introduced.

## Independent review and parent reconciliation

Source/privacy/schema, runner preparation, final binding/review and outcome review
accepted without pending findings. Parent verified 1,429 outcome inputs, four review
outputs, all 22 sources and fresh release/index/HEAD/tool/environment/schema/115-input
gates before landing. Additional model-diversity review: **skip** for this bounded,
independently reviewed repair; no unresolved semantic finding remains and
cross-family review remains deferred. Future integration review is separate.

The original PWC failure and all earlier R0/R1/R2 failures remain FAILED. Failed-build
mirror hashes are preservation-time only, not execution-time or reproducible-build
claims. Prior PDD/ID/nonce findings remain handled. The inherited unused-import
warning is unchanged and nonblocking. Source pre-seal missing-field clarification
and read-only reviewer display/path corrections did not replay a runtime attempt.

## Evidence and boundaries

Private manager root: `<private-evidence-root>`.

- Source and independent review: `pending-contribution-wrapper-pwc1-source-20260921/` and `pending-contribution-wrapper-pwc1-source-review-20260921/`.
- B SHA384: `09e6a98da46f83cba3c800809a7de2421e7c20c5a352f10a077bb6946492e078b42b7909db2b243a85a5b5fe012de511`.
- Runner/execution: `pending-contribution-wrapper-pwc1-runner-final-20260921/`; 53 execution artifacts.
- Final runner review: `pending-contribution-wrapper-pwc1-runner-final-review-20260921/`.
- Release SHA384: `331a0f7a8de701635ea6e8cddfb33e97413959b35402f0d9a78f75cd46640a62e2c9c33acc1c5d502602b0fdc1477906`.
- Outcome: `pending-contribution-wrapper-pwc1-outcome-review-20260921/`; review SHA384 `1464a55acc2190b9579db4df8704eef9cf484a17164b2d176afd685ff919f0f3ff326b2c8d1b4fec8e5efdcf9568cb9c`.
- Full 115-input aggregate: `5e246e0fe30d6797017ff603b79604247b14c60ac8f6a615165fb1e4dd4d4b94e74e072148e1b2920f16d3f3bd28416f`.
- Exact pre-landing README/task/board: `pending-contribution-wrapper-pwc1-landing-preimages-20260921/`.

Landing makes execution HEAD/index/current-document pins historical; source bytes
and retained evidence remain unchanged. The unrelated `.env.local` deletion is
excluded. Canonical 2084/16/0 is unchanged and full equivalence remains open.

Acceptance is limited to structural/member pairwise consistency. Joint wrapper+
terminal/all-member substitutions, signature-only changes retaining a tail,
terminal-prefix hash validity, carrier correspondence and cryptographic same-call
identity remain separate obligations. No complete A1530 matrix, remote-exploit,
ABI/storage/multidevice/platform/integration or shipping claim follows.
Next: source-only selection of one finite unresolved approved core obligation,
then independent concrete design review before implementation or new execution.
