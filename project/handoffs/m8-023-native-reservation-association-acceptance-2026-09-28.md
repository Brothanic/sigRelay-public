# Native reservation association: bounded acceptance — 2026-09-28

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

## Accepted implementation boundary

This checkpoint changes the release-excluded private native production core in
bundle6b_bootstrap_control.rs and bundle6b_invitation_reply.rs. It is not merely
a test addition. Both C1→C2 seams use a one-shot private binding of the actual
owner/workflow/reservation and an immutable six-member expectation. Local-stage
provenance is distinguished from the common peer root. Checked use and checked
finish reject mismatches; callers propagate failure before Completed publication.
The original graph predicates and candidate classification remain preserved.

This implements the native responsibility in the accepted Bundle7 addendum
A1093–1097, not M8-025's prior durable selection/retry responsibility. Legitimate
initial capture cannot prove that the supplied tuple was the earlier durable
choice. No future reservation facts are required in C1. No wire, ABI, storage,
shared-root, external service or new trust-root surface is added.

## Actual verification

The independently accepted initial/use/finish matrix ran once at Sparse/RS1/CF0:

- Compile: exit 0, 17.794517291 seconds.
- Exact test: bundle6b_invitation_reply::tests::native_reservation_association_rs1_cf0;
  exit 0, 1.624495167 seconds; one passed, 711 filtered out.
- 63 ordered records / 248 exact fields / 42 named Boolean checks /
  18 borrowed validator observations.
- Six Ok → AuthenticatedStateConflict → Ok intervals: pre-use, actual completed
  wrapper ID and actual publication ID for each of responder-P1 seal and
  initiator-P0 open. Every mutation is ID byte-zero XOR1, 66→67, other31 bytes fixed.
- Independent pre-bind constants fix all six reservation members. Actual displaced
  originals are retained and restored once before consuming finish. Complete
  unselected-state snapshots surround observations; no expectation refresh,
  resealing or repair-before-negative occurs. Both genuine positive completions
  succeed after restoration and return/retain the prescribed ID.
- Stage discrimination and unconditional finish/error propagation are additionally
  source-derived. Fixed labels/Boolean assertions preserve failure-output privacy.

Work is explicitly not measured. There is no consuming-negative, no-output,
zero-counter, seven-custody-group, runtime cross-stage substitution or universal
six-field mutation claim. Completion mismatch checks occur after genuine work.

## Independent acceptance and custody

Verdict: ACCEPT_BOUNDED_NATIVE_RESERVATION_ASSOCIATION. Parent authenticated
5,358 review inputs / 8 outputs, then fresh release/source/environment/schema and
115-input build-digest gates, both complete HEAD inverses, source/document/index
custody, empty staging and absence of process groups1534/1568. All eleven audit
constraints are reconciled. NAS-D-P1 and NAS-CR-P1 and prior source/preparation
findings are handled; no pending or rejected findings. Executor and outcome
reviewer needed no corrections. Parent optional artifact-shape display correction
was read-only and did not affect completed gates or replay execution.

Evidence root (E):
<private-evidence-root>

- Outcome: post-reply-result-identity-native-reservation-association-outcome-review-20260928/review.md
  SHA384 7c2394a76cff538c2712c2ee309e9c95b8ca562de692e72f5797922c73e6b8abaaa443dda4fb13bc7869f04861e45685.
- Execution: post-reply-result-identity-native-reservation-association-runner-20260928/execution/report.md
  SHA384 628a8f50fb8490537b1e6726eeed3228ce44a22e9ef8d9d81089eb47d793ce03cee7c0307ea8455f3ccefdfb49dc1288.
- Source review: post-reply-result-identity-native-reservation-association-source-review-20260928/review.md
  SHA384 25cc2603f4e83cc8429279490a3fa1bfb24ea6d46952bdaee025b063b760d78c172e8078e45ee6b4d4236a1c93b11da6.
- Runner review: post-reply-result-identity-native-reservation-association-runner-review-20260928/review.md
  SHA384 15f97f37fc22018fd8bf98114b1c73f199591d9a8ca85a1006901238c251fc74c4ac423455b7946a90b9da243d419923.
- Parent receipt: post-reply-result-identity-native-reservation-association-parent-pre-landing-20260928.json.
- Build-input digest: 0a79e1f1bbdf71701a959d98a7e6968808a58d102142f9fc0bb8738b7f4be4ee6350b428a93695f9d2e68509be89126d.

NAS has55 artifacts/56 sealed outputs/57 physical files across its runner root.
Twenty earlier manifests/fifteen outcomes remain preserved, including the failed
SRV1 package52/53/54, SRV1 R1 and GNAC63/64/65. The one consumed NAS attempt is
immutable. Pre-landing HEAD is57a2cf95dfd141ad5f98ea258216516c870a8be7; prior
source/doc/index pins remain historical after intentional landing, with preimages
and the new local checkpoint retaining custody. No historical seal is rewritten.

Only the two reviewed sources and README/board/task/this handoff belong to the
six-file local checkpoint. Unrelated experiment environment-file deletion stays
untouched and excluded. No push or runtime/release activation.

## Remaining obligations

Old SRV1/GNAC and legacy executions apply to their frozen source versions. This
selected run does not establish broader regression equivalence for the newly
adapted production callers. That dependency requires explicit reconciliation;
no full suite rerun or automatic campaign is authorized by this acceptance.
Full association, changed/cross-intent durable reuse rejection, arbitrary IDs,
roles/history cells, all-six-field rejection, persistence/crash recovery/M8-025,
full equivalence, integration/multi-device and shipping remain open. Canonical
2084/16/0 remains unchanged. Additional model-diversity review is optional and
skipped: independent source, runner and outcome review cover this bounded scope;
independent reviewer remains unavailable/deferred and is not a gate.

Next is source-only selection/reconciliation of the next mandatory dependency,
including changed-core regression evidence, followed by independent review.
