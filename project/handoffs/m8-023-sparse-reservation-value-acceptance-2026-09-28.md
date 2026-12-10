# Bounded Sparse reservation-value validator acceptance — 2026-09-28

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

## Accepted scope

F0331/F0869 name one retained ClientSubmissionId relation: Some([0x66;32])
becomes Some([0x67,0x66×31]) through byte-zero XOR1, keeping Some and all other
bytes fixed, at SparseContributionHistory/RS1/CF0. This acceptance supplies
the exact Sparse failure premise that Default853 guard evidence alone did
not establish. It is not complete reservation-association closure.

The test uses real C1 seal/open and C2 responder seal to obtain one genuine
owner and its old seal. An independent reservation expectation is fixed before
construction. The same borrowed validator accepts the original, returns
AuthenticatedStateConflict for the mutant, and accepts the restored original.
The actual displaced original is retained and restored once, not reconstructed.
Six complete snapshots preserve public/history/address/root/seal/future-state
facts. Existing Default-only snapshot helpers remain unchanged.

## Observed result

- R1 sole compile: exit 0, 10.439280958 seconds.
- R1 sole exact diagnostic: exit 0, 1.448765500 seconds.
- Filter: bundle6b_bootstrap_control::tests::genuine_sparse_reservation_value_validator_rs1_cf0.
- Observed 45 records, 128 fields, 33 ordered named checks; Ok → AuthenticatedStateConflict → Ok.
- Six complete snapshots, one mutation, one restoration; 13 functions is source census.
- No consuming facade calls in the diagnostic; work explicitly not measured.
  Setup performs real work. No counter measurement is inferred.
- Compile/test groups 94741/94772 and original failure group 92289 freshly absent.

The consuming path invokes this validator before role access/projections and
operation work. Early consumer rejection follows separately from source
composition, not from an observed consuming-negative. There is no new
no-output, zero-work-counter, seven-custody-group or measured internal-branch
coverage claim.

## Reviews, repair and preservation

Concrete design, source/privacy/schema, runner and actual outcome were
independently reviewed. Parent authenticated all 5,060 final-review inputs and
seven outputs, then freshly verified release/source/environment/build digest,
both complete HEAD inverses, failed-source inverse and process absence.
All nine blind-audit constraints are satisfied; no pending or rejected findings.

SRV1-P1 was handled before execution by isolated fixed-label setup avoiding
ciphertext-formatting pair-fixture helpers. The original sole compile failed
with two unresolved Id constructors (exit 101, 4.591116791 seconds); its diagnostic
never launched. Exactly two crate::Id qualifications added 14 bytes. The fresh
reviewed R1 runner/release produced the successful compile/test above.
SRV1-COMPILE-1 is handled by actual successful compilation. Original failed
source and consumed failure package remain immutable; no consumed attempt was
replayed. Preflight/preparation/executor metadata corrections remain preserved
and handled.

Historical evidence includes 19 manifests/14 prior outcomes. The old failure
remains 52 artifacts/53 sealed outputs/54 physical files; GNAC remains63/64/65.
R1 execution is 63 artifacts/64 outputs/65 physical files. Failed-source pins
remain historical and distinct from repaired live-source pins.

## Evidence custody

Private manager evidence root:
 <private-evidence-root>

- Execution: post-local-role-presence-reservation-value-runner-r1-20260928/execution/report.md
  SHA384 c4961de28a0db3371028b5c5742bae3bf86eef97473edcae466ee0741a5cea4c8fc0eed0ded495c7d8ddeee91af91a89.
- Independent outcome: post-local-role-presence-reservation-value-r1-outcome-review-20260928/review.md
  SHA384 8df41844ba2f920546c3922b386e739c4cdc9f1aa08bfd95701a7bd106c2e9c145c20d1f55b5a8fb6ae32926939df5ec.
- Parent gates: post-local-role-presence-reservation-value-parent-pre-landing-20260928.json.
- Current 115-input aggregate: 6b903acad293efce554075a094bf68ce98b4b5420503317d34cbeab617844cda8a6a21897a75a48aa2e95793f5985540.

Only two reviewed test additions and four acceptance/status documents land over
9044cc2. Twenty sibling sources and the unrelated environment-file deletion
remain untouched. No production change, push or product release. Pre-landing
document/index/HEAD pins become historical after the deliberate checkpoint;
the manager records fresh post-commit pins separately.

## Still open / next step

Full A1616–1619 reservation association, complete-result identity,
changed/cross-intent reuse, other substitutions/rows, full equivalence,
integration, persistence, multi-device/shipping and M8-025 remain open.
Canonical 2084/16/0 is unchanged. Next is source-only reconciliation against
the next literal mandatory obligation, followed by independent dependency
review; no automatic new test or execution is released.

See the [live task](../tasks/m8-023-implement-native-v2-application-suite-runtime.md).
