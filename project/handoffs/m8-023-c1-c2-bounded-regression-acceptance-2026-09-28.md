# Bounded changed-core C1/C2 regression acceptance — 2026-09-28

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

## Accepted scope

This is the first bounded current-source regression packet after native reservation
binding at ed7aeafda241d99b2539d64f73adfb25a5c340d8. It changes only36 existing
comparison failure paths in invitation reply's test module:32 equality and four
inequality assertions become equivalent borrowed comparisons with fixed public
failure labels. Exact operands, once-only evaluation, borrowing, temporary
lifetimes, equality dispatch, assertion multiplicity and reachability are retained.
Complete HEAD inverse and unchanged production/unselected bytes are verified.
No helper, macro, test, protocol record, production comparator or API is added.

REG-PRIV-1 is handled at source/privacy level and successful compilation.
REG-DYN-1 is handled for this seven-filter packet only, not global equivalence.
No pending or rejected findings. Accepted native-binding production semantics
and the distinction from M8-025 durable selection remain unchanged.

## Actual sole attempt

Reviewed preflight passed once; one compile exited0 in7.550291167s, followed by
seven serial exact tests. Every test reported its exact full identity,1passed,
0failed/ignored/measured,711filtered out, exit0 and no timeout. No retries or
unlaunched commands. Exact names below share bundle6b_invitation_reply::tests::.

1. operation_authorities_reject_valid_but_substituted_state_bindings_before_candidates
   —1.340469667s; rejects substituted workflow at binding, not a consuming C2 negative.
2. retained_bootstrap_reply_payload_graph_and_proof_validate_exactly
   —0.085487125s; retained payload/proof Valid and exact chat boundaries, not Q01/Q02 production.
3. reply_candidate_classification_waits_for_strict_proof_then_separates_conflict
   —0.085378625s; signed contradiction versus unauthenticated binding/proof damage.
4. c1_c2_a_local_faults_precede_malformed_candidates_without_publication
   —2.006171417s; both-role local faults and controls, existing no-work checks only
   at their actual reset boundaries; corrupted owners reject at binding.
5. c1_c2_b_c2_named_outer_and_hpke_boundaries
   —2.638330042s; stage0 framing versus actual failed HPKE. Provider-zero applies
   to the stage0 cases, not to the HPKE case.
6. c1_c2_b_c2_named_proof_and_complete_graph_ladder
   —3.852515084s; exact stages2/3/4/5 unauthenticated classification and existing
   no-generation checks, not universal no-work.
7. c1_c2_b_c2_named_coherent_conflicts_require_complete_authentication
   —2.792729000s; genuine coherent initial contradictions become authenticated
   conflict only after complete authentication; damaged signatures/tags remain
   unauthenticated. The positive tail completes both roles with complete selected
   result and shared/local-owner comparisons.

Source loops and assertions were independently reconciled with exact test success;
no additional per-case runtime record or operation count is invented. All30 old
caller sites remain dispositioned:6 FIRST_PACKET,2 FIRST_PACKET_SHARED,
21 DEFERRED_NOT_DISCHARGED,1 CONTRACT_DUPLICATED_SITE_DEFERRED. Shared reachability
is not a disjoint call count. The separate positive-only physical test did not run.

All eight groups6726/6749/6755/6761/6767/6775/6781/6788 are absent. Every command
used the reviewed serial/nice10/300second bound; it is not an elapsed-time promise.
The existing unused typed_digest import warning remains preserved, not hidden.

## Independent evidence and custody

Evidence root E:
<private-evidence-root>

- Outcome review: post-native-reservation-association-c1-c2-regression-outcome-review-20260928/review.md
  SHA3841036ddec83cf6f3e8cdb66cc54761e9fc3cf5155978dc83247068757a4c6d4e2bb2b0628b0234983ac51a420cef7fbc6.
  ACCEPT_BOUNDED_C1_C2_REGRESSION;5603inputs/12outputs/13physical files.
- Execution: post-native-reservation-association-c1-c2-regression-runner-20260928/execution/report.md
  SHA3846a2e9bcd5ad170cdd0515084044fd8145097b093c8b963df6615fc698815660b401a0858704d4745fc25a56d8406958c.
 5530inputs/123artifacts/124outputs/125physical files across the whole runner root.
- Source/privacy review: post-native-reservation-association-c1-c2-regression-source-review-20260928/review.md
  SHA384568629bafb40f0171bad84b529788bcb5dd832e8362506a7a2796464b0501b58a7fc1df1c06afa5935ffde50de552f2f.
- Runner review: post-native-reservation-association-c1-c2-regression-runner-review-20260928/review.md
  SHA38471b5217a4d7dc2f3cdffb198a6381bc5629a14b5506e387b315208887e1954ff2c23957e0cb0ee8b4e528f73fc665996.
- Parent receipt: post-native-reservation-association-c1-c2-regression-parent-pre-landing-20260928.json.
- Current115-input execution aggregate:
  d5b4ef92d4692cb27cce4039d76dc411d8352c60601eed559db9707bc55e7adbdde1bae6ce2e0011fbef8b2c0a86d9f0.

Parent freshly authenticated the review, actual release/source/environment/schema/
complete inverse/build digest,22source/4document/index/HEAD custody and process
absence. All21 historical manifests/16outcomes and exact failedSRV152/53/54,
SRV1R1/GNAC63/64/65 and NAS55/56/57 packages are preserved. Old input seals remain
immutable; deliberate landing makes old document/index/HEAD pins historical,
with saved preimages and the new checkpoint preserving their relationship.

REG-EXEC-M1 corrected only historical GNAC seal field names; originals preserved.
REG-OUT-M1 corrected a read-only checker matching normal zero-failed text;
REG-OUT-M2 corrected a nested source-function indentation reader. Both reviewer
corrections and all prior design/source/preparation corrections are handled.
No replay or repository alteration resulted from those corrections.

The local checkpoint contains I plus README/board/task/this handoff only. All21
sibling sources, including NAS production code, are unchanged. Unrelated experiment
environment-file deletion is untouched/excluded. No push or product activation.
Additional model-diversity review: optional/skipped; independent source, runner
and outcome review cover this bounded packet; cross-family review remains deferred.

## Remaining obligations

Scripted four-operation _with paths, Q01/Q02/Q01–Q32 retained-production fixtures,
downstream C3–C17/history, seed/key lineage and twelve donor/completed-origin
regressions remain explicitly deferred on changed source. This packet does not
establish full legacy/staged equivalence, full association, durable first-selection,
retry/persistence/crash recovery/M8-025, integration/multi-device or shipping.
No universal no-output, zero-work, thirteen-counter or seven-custody-group claim.
Canonical2084/16/0 unchanged. Next is source-only selection/reconciliation of the
next mandatory dependency, followed by independent review; no automatic replay.
