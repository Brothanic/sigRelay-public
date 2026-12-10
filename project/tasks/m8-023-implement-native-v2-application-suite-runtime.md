# M8-023 — Implement native v2 application-suite runtime

[Project entry](../../README.md) · [Board](../board.md) · [Requirements and decisions](../../docs/knowledge-base.md)

## Objective and essential intent

Implement the exact M8-022 assignment as a release-excluded native Rust runtime
with canonical framing and a replaceable opaque Dart binding over the approved
narrow C-compatible byte-buffer boundary. The relationship belongs to identities;
multi-device behavior is required for the first completed v2 milestone. One
device per side is development scaffolding.

## Current checkpoint and assignment

**In progress; prototype and device qualification.** The
[owner-signed v2_dev_2 specification](../../spec/v2.md) and its amendments
govern current prototype and S0/S1 work. The cleanup transition landed.
The Rust core, native client and C ABI bridge, reference and PostgreSQL
relay paths, and Flutter Android development app have landed. U10 delivered
the session-bound network profile. The first S23 reference and network
sessions ran, with final network reconciliation still open.

## Exact next action

Work from the assigned unit charter and the [board's open work](../board.md#open-work).
U10 needs a clean device baseline repeat and the remaining qualification
checks. The metadata maintenance and spec sign-off gate, verification pilot,
state-machine rebuild and multi-device completion remain open. Workers
return bounded results to the manager for review and merge.

## Historical cleanup checkpoint

On `cleanup/step5` (2026-11-10), C01–C07 removed obsolete machinery and 23
frozen state-machine modules/tests. C09 deleted the v1 app. The kept core/FFI
suite passed 242 tests and Fast/Full passed after C16. The next action was
independent cleanup review and merge, then the signed spec and rebuild
(process r4 step 7).

The [frozen tag](../../docs/frozen-references.md) preserves removed source and
tooling. The [invariant mapping](../../docs/c02-invariant-mapping.md) tracks
successor coverage. The [regression catalogue](../../docs/regression-catalogue.json)
retains 31 unresolved historical failures as rebuild obligations. Cleanup recorded
153 dead-code items for step 7. At that checkpoint, the known-failures list had no active entries.

[Step 3a acceptance](../handoffs/m8-023-step3a-acceptance-2026-11-07.md) remains
historical: 118 parser lanes and 155 new tests, plus 43 D5 and 6 interim tests,
were accepted for that source. The D5 residual and D7 extension (C7/IR0 peer
progress, desynchronization only) remain carried to M8-025; D6 forbids wiring a
stage loader without its confidentiality gate. Removed 3a code is at the tag.

The November 10 cleanup retired the v1 stack and retained the sources indexed above.

## Approved current scope and exclusions

The [accepted contracts and amendments](../../docs/knowledge-base.md#current-native-core-authority-and-amendments)
retain their scope. The [original completion criteria](../archive/documentation-2026-09-19/m8-023-history.md#completion-criteria)
and [closure roadmap](../archive/documentation-2026-09-19/m8-023-history.md#approved-closure-roadmap-and-runtime-boundary)
remain requirements subject to explicit later supersession, not completed gates.

- No fixture-fed production authority, new caller authority or implicit protocol
  redesign. Keep app/backend/loader/storage/packaging/release gates. (`SRV2SECR` retired for v2_dev_2 by spec
  amendment A2, owner-signed 2026-11-10; V2_DEV_1 development state is reset, not migrated: `V2-STORE-002`.)
- C02 retired prospective definitions; their acceptance supplies no executing
  exports, Dart integration or current ABI compatibility.
- Same-call challenge-envelope transport remains a parser/facade obligation.
  AS-R1 qualifies only its exact reviewed internal placements, not universal
  compiler pairing or custody/authentication/publication closure.
- Abandon/retire remain `DEFERRED_M8_025_AUTHORITY`; the separate authority
  contract is required before final exact-37 ABI/M8-023 completion.
- N1 typed-nonce behavior (`7a2a595`) is accepted, not an open owner decision.
- V1 and the experiment were deliberately deleted. Their old preservation and
  unchanged-default-libsignal clauses describe historical scope only.

## Completion remains broader than this repair

M8-022 vector/negative conformance, provider/secret handling, complete assigned
state/result equivalence, the approved ABI/Dart boundary, platform qualification,
and independent review are still the overall task gates.

Finite core/parser results do not establish complete state/result equivalence,
durable selection, protected storage, delivery, recovery, integration or release.
M8-024 relay/custody, M8-025 client/protected storage and M8-026 integration keep
their separate gates. [Linux/iOS qualification](../../docs/deferred-linux-ios-enablement-qualification.md)
is separately deferred. A test count is not completion percentage.

## State ownership and maintenance

This task owns engineering scope, checkpoint and next action; the board is its
summary. Live assignments, execution authority and holds are maintained in the development records.
Record corrections in place; link evidence rather than appending a test diary.
Standing instructions remain in docs/decisions.md; invariants are unchanged.

## Detailed authority and history — read on demand

The complete earlier narrative is retained in private development history at cleanup base `13f8e9e2`.
The records below retain every project-local contract/acceptance reference from
that narrative. They describe their named historical sources and finite claims;
none reinstates removed code, supersedes the current assignment or grants a
new run. Restricted private execution evidence is not required for startup.

- [frozen references](../../docs/frozen-references.md#retired-c07-state-machines)
- [role derivation](../handoffs/m8-023-role-derivation-acceptance-2026-10-09.md)
- [step2 definition](../handoffs/m8-023-step2-definition-acceptance-2026-10-09.md)
- [step2 definition authorization](../handoffs/m8-023-step2-definition-authorization-2026-10-09.md)
- [core step1 source bound](../handoffs/m8-023-core-step1-source-bound-acceptance-2026-10-09.md)
- [stored contribution actual](../handoffs/m8-023-stored-contribution-actual-acceptance-2026-10-09.md)
- [stored contribution design](../handoffs/m8-023-stored-contribution-design-2026-10-09.md)
- [stored contribution gap](../handoffs/m8-023-stored-contribution-gap-2026-10-09.md)
- [inherited outer actual](../handoffs/m8-023-inherited-outer-actual-acceptance-2026-10-09.md)
- [inherited outer design](../handoffs/m8-023-inherited-outer-design-acceptance-2026-10-09.md)
- [g4 g5 inherited outer gap](../handoffs/m8-023-g4-g5-inherited-outer-gap-2026-10-08.md)
- [remaining owned value](../handoffs/m8-023-remaining-owned-value-acceptance-2026-10-08.md)
- [post challenge owned source](../handoffs/m8-023-post-challenge-owned-source-acceptance-2026-10-08.md)
- [challenge receipt value](../handoffs/m8-023-challenge-receipt-value-acceptance-2026-10-08.md)
- [ingress batch c1 repair](../handoffs/m8-023-ingress-batch-c1-repair-acceptance-2026-10-08.md)
- [c16 classification repair](../handoffs/m8-023-c16-classification-repair-acceptance-2026-10-08.md)
- [c8 response core](../handoffs/m8-023-c8-response-core-acceptance-2026-10-08.md)
- [post pinack residual](../handoffs/m8-023-post-pinack-residual-acceptance-2026-10-08.md)
- [pinack value witness](../handoffs/m8-023-pinack-value-witness-acceptance-2026-10-08.md)
- [pinack source and design](../handoffs/m8-023-pinack-source-and-design-2026-10-08.md)
- [confirmation value witness](../handoffs/m8-023-confirmation-value-witness-acceptance-2026-10-08.md)
- [confirmation value witness design](../handoffs/m8-023-confirmation-value-witness-design-2026-10-08.md)
- [confirmation provenance source residual](../handoffs/m8-023-confirmation-provenance-source-residual-2026-10-08.md)
- [sparse p0 c17 composition](../handoffs/m8-023-sparse-p0-c17-composition-acceptance-2026-10-08.md)
- [sparse p0 combined positive](../handoffs/m8-023-sparse-p0-combined-positive-acceptance-2026-10-08.md)
- [sparse p0 combined positive design](../handoffs/m8-023-sparse-p0-combined-positive-design-2026-10-08.md)
- [sparse p0 cf69 qualified](../handoffs/m8-023-sparse-p0-cf69-qualified-acceptance-2026-10-08.md)
- [sparse p0 cf05 composition](../handoffs/m8-023-sparse-p0-cf05-composition-acceptance-2026-10-08.md)
- [sparse p1 c17 composition](../handoffs/m8-023-sparse-p1-c17-composition-acceptance-2026-10-08.md)
- [sparse p1 established](../handoffs/m8-023-sparse-p1-established-acceptance-2026-10-08.md)
- [sparse p1 cf2425](../handoffs/m8-023-sparse-p1-cf2425-acceptance-2026-10-08.md)
- [sparse p1 cf1623](../handoffs/m8-023-sparse-p1-cf1623-acceptance-2026-10-08.md)
- [sparse p1 cf1015](../handoffs/m8-023-sparse-p1-cf1015-acceptance-2026-10-08.md)
- [sparse p1 cf69](../handoffs/m8-023-sparse-p1-cf69-acceptance-2026-10-08.md)
- [sparse p1 cf15 composition](../handoffs/m8-023-sparse-p1-cf15-composition-acceptance-2026-10-08.md)
- [sparse p1 cf0 composition](../handoffs/m8-023-sparse-p1-cf0-composition-acceptance-2026-10-08.md)
- [post asr1 step1 residual](../handoffs/m8-023-post-asr1-step1-residual-acceptance-2026-10-08.md)
- [authority representation qualification](../handoffs/m8-023-authority-representation-qualification-2026-10-08.md)
- [deferred decisions](../../docs/deferred-decisions.md#compiler-enforced-state-result-pairing-at-internal-handoffs-as-r1)
- [authority representation decision](../handoffs/m8-023-authority-representation-decision-2026-10-08.md)
- [confirmation first pin source](../handoffs/m8-023-confirmation-first-pin-source-acceptance-2026-10-07.md)
- [p0 c3 classification source](../handoffs/m8-023-p0-c3-classification-source-acceptance-2026-10-06.md)
- [p0 initiator domain reconciliation](../handoffs/m8-023-p0-initiator-domain-reconciliation-2026-10-06.md)
- [default p1 cf2](../handoffs/m8-023-default-p1-cf2-source-composition-2026-10-06.md)
- [default p0 cf01](../handoffs/m8-023-default-p0-cf01-acceptance-2026-10-06.md)
- [default p0 c2 canonical bridge design](../handoffs/m8-023-default-p0-c2-canonical-bridge-design-2026-10-06.md)
- [default cf1 comparison design](../handoffs/m8-023-default-cf1-comparison-design-2026-10-06.md)
- [row1 p0 output repair contract](../handoffs/m8-023-row1-p0-output-repair-contract-2026-10-05.md)
- [original p0 execution repair contract](../handoffs/m8-023-original-p0-execution-repair-contract-2026-10-05.md)
- [caller lifecycle source](../handoffs/m8-023-caller-lifecycle-source-acceptance-2026-10-05.md)
- [mixed seal transfer source](../handoffs/m8-023-mixed-seal-transfer-source-acceptance-2026-10-05.md)
- [mixed seal witness candidate](../handoffs/m8-023-mixed-seal-witness-candidate-2026-10-05.md)
- [m4 result id repair](../handoffs/m8-023-m4-result-id-repair-acceptance-2026-09-19.md)
- [cf0 diversity value witness candidate](../handoffs/m8-023-cf0-diversity-value-witness-candidate-2026-10-04.md)
- [stage seal witness candidate](../handoffs/m8-023-stage-seal-witness-candidate-2026-10-04.md)
- [own append baseline source](../handoffs/m8-023-own-append-baseline-source-acceptance-2026-10-04.md)
- [donor peer open conditional source](../handoffs/m8-023-donor-peer-open-conditional-source-acceptance-2026-10-04.md)
- [cf0 observation transfer source](../handoffs/m8-023-cf0-observation-transfer-source-acceptance-2026-10-04.md)
- [wrapper complement source](../handoffs/m8-023-wrapper-complement-source-acceptance-2026-10-04.md)
- [snapshot prevalidation source](../handoffs/m8-023-snapshot-prevalidation-source-acceptance-2026-10-04.md)
- [positive loop source](../handoffs/m8-023-positive-loop-source-acceptance-2026-10-04.md)
- [mutation cycle partial source](../handoffs/m8-023-mutation-cycle-partial-source-acceptance-2026-10-04.md)
- [cf0 core substitution](../handoffs/m8-023-cf0-core-substitution-acceptance-2026-10-07.md)
- [default p1 cf69](../handoffs/m8-023-default-p1-cf69-acceptance-2026-10-07.md)
- [default p1 cf1015](../handoffs/m8-023-default-p1-cf1015-acceptance-2026-10-07.md)
- [default p1 cf1623](../handoffs/m8-023-default-p1-cf1623-acceptance-2026-10-07.md)
- [default p1 cf2425](../handoffs/m8-023-default-p1-cf2425-acceptance-2026-10-07.md)
- [default p1 established](../handoffs/m8-023-default-p1-established-acceptance-2026-10-07.md)
- [default p1 c17 source](../handoffs/m8-023-default-p1-c17-source-acceptance-2026-10-07.md)
- [default p1 c17 proof](../handoffs/m8-023-default-p1-c17-proof-acceptance-2026-10-07.md)
- [default p0 cf25 source](../handoffs/m8-023-default-p0-cf25-source-acceptance-2026-10-07.md)
- [default p0 cf25](../handoffs/m8-023-default-p0-cf25-acceptance-2026-10-07.md)
- [default p0 cf69](../handoffs/m8-023-default-p0-cf69-acceptance-2026-10-07.md)
- [default p0 cf1015](../handoffs/m8-023-default-p0-cf1015-acceptance-2026-10-07.md)
- [default p0 cf1623](../handoffs/m8-023-default-p0-cf1623-acceptance-2026-10-07.md)
- [default p0 cf2425](../handoffs/m8-023-default-p0-cf2425-acceptance-2026-10-07.md)
- [default p0 established](../handoffs/m8-023-default-p0-established-acceptance-2026-10-07.md)
- [default p0 c17 source](../handoffs/m8-023-default-p0-c17-source-acceptance-2026-10-07.md)
- [default p0 c17 proof](../handoffs/m8-023-default-p0-c17-proof-acceptance-2026-10-07.md)
- [owned census omission source](../handoffs/m8-023-owned-census-omission-source-acceptance-2026-10-07.md)
- [owned census cohort source](../handoffs/m8-023-owned-census-cohort-source-acceptance-2026-10-07.md)
- [owned census zero source](../handoffs/m8-023-owned-census-zero-source-acceptance-2026-10-07.md)
- [owned census cross slot source](../handoffs/m8-023-owned-census-cross-slot-source-acceptance-2026-10-07.md)
- [original p1 execution contract](../handoffs/m8-023-original-p1-execution-contract-2026-10-05.md)
- [shared result id repair](../handoffs/m8-023-shared-result-id-repair-acceptance-2026-09-20.md)
- [original history receive](../handoffs/m8-023-original-history-receive-acceptance-2026-09-20.md)
- [independent default reference](../handoffs/m8-023-independent-default-reference-acceptance-2026-09-20.md)
- [paired default correspondence](../handoffs/m8-023-paired-default-correspondence-acceptance-2026-09-20.md)
- [contribution seal correspondence](../handoffs/m8-023-contribution-seal-correspondence-acceptance-2026-09-20.md)
- [contribution open correspondence](../handoffs/m8-023-contribution-open-correspondence-acceptance-2026-09-20.md)
- [contribution deadline repair](../handoffs/m8-023-contribution-deadline-repair-acceptance-2026-09-21.md)
- [contribution wrapper repair](../handoffs/m8-023-contribution-wrapper-repair-acceptance-2026-09-21.md)
- [contribution same call repair](../handoffs/m8-023-contribution-same-call-repair-acceptance-2026-09-21.md)
- [post pcc1 equivalence map](../handoffs/m8-023-post-pcc1-equivalence-map-acceptance-2026-09-21.md)
- [d1 integrated witness](../handoffs/m8-023-d1-integrated-witness-acceptance-2026-09-21.md)
- [d1 finite composition](../handoffs/m8-023-d1-finite-composition-acceptance-2026-09-26.md)
- [genuine donor original slot](../handoffs/m8-023-genuine-donor-original-slot-acceptance-2026-09-26.md)
- [genuine donor slot1](../handoffs/m8-023-genuine-donor-slot1-acceptance-2026-09-27.md)
- [genuine donor slot2](../handoffs/m8-023-genuine-donor-slot2-acceptance-2026-09-27.md)
- [genuine donor slot3](../handoffs/m8-023-genuine-donor-slot3-acceptance-2026-09-27.md)
- [genuine donor nonce0](../handoffs/m8-023-genuine-donor-nonce0-acceptance-2026-09-27.md)
- [genuine donor nonce1](../handoffs/m8-023-genuine-donor-nonce1-acceptance-2026-09-27.md)
- [genuine donor wrong result42](../handoffs/m8-023-genuine-donor-wrong-result42-acceptance-2026-09-27.md)
- [genuine donor nonce2](../handoffs/m8-023-genuine-donor-nonce2-acceptance-2026-09-27.md)
- [genuine cross role id0](../handoffs/m8-023-genuine-cross-role-id0-acceptance-2026-09-27.md)
- [genuine donor nonce3](../handoffs/m8-023-genuine-donor-nonce3-acceptance-2026-09-27.md)
- [genuine wrong result nonce43](../handoffs/m8-023-genuine-wrong-result-nonce43-acceptance-2026-09-27.md)
- [local role](../handoffs/m8-023-local-role-existing-evidence-2026-09-27.md)
- [c2 construction](../handoffs/m8-023-c2-construction-existing-evidence-2026-09-27.md)
- [completed origin](../handoffs/m8-023-completed-origin-acceptance-2026-09-27.md)
- [reply reservation presence](../handoffs/m8-023-reply-reservation-presence-existing-evidence-2026-09-27.md)
- [request capability](../handoffs/m8-023-request-capability-existing-evidence-2026-09-27.md)
- [local role presence](../handoffs/m8-023-local-role-presence-existing-evidence-2026-09-27.md)
- [sparse reservation value](../handoffs/m8-023-sparse-reservation-value-acceptance-2026-09-28.md)
- [reply result identity](../handoffs/m8-023-reply-result-identity-existing-evidence-2026-09-28.md)
- [native reservation association](../handoffs/m8-023-native-reservation-association-acceptance-2026-09-28.md)
- [c1 c2 bounded regression](../handoffs/m8-023-c1-c2-bounded-regression-acceptance-2026-09-28.md)
- [scripted c1 c2 regression](../handoffs/m8-023-scripted-c1-c2-regression-acceptance-2026-09-28.md)
- [q01 q02 retained producer](../handoffs/m8-023-q01-q02-retained-producer-acceptance-2026-09-28.md)
- [default p1 producer return](../handoffs/m8-023-default-p1-producer-return-acceptance-2026-10-03.md)
- [default p1 staged return relation](../handoffs/m8-023-default-p1-staged-return-relation-2026-10-03.md)
- [csc preseal input](../handoffs/m8-023-csc-preseal-input-acceptance-2026-10-03.md)
- [current csc first seal](../handoffs/m8-023-current-csc-first-seal-acceptance-2026-10-03.md)
- [current coc open](../handoffs/m8-023-current-coc-open-acceptance-2026-10-03.md)
- [current pdc graph](../handoffs/m8-023-current-pdc-graph-acceptance-2026-10-03.md)
- [row7 first transition](../handoffs/m8-023-row7-first-transition-source-relation-2026-10-03.md)
- [row7 second transition](../handoffs/m8-023-row7-second-transition-source-relation-2026-10-03.md)
- [row7 legacy transcript](../handoffs/m8-023-row7-legacy-transcript-source-relation-2026-10-03.md)
- [row7 c4c5 suffix](../handoffs/m8-023-row7-c4c5-suffix-source-relation-2026-10-03.md)
- [row7 bundle2 final](../handoffs/m8-023-row7-bundle2-final-source-relation-2026-10-03.md)
- [current default p1 observation](../handoffs/m8-023-current-default-p1-observation-acceptance-2026-10-03.md)
- [current default p0 observation](../handoffs/m8-023-current-default-p0-observation-acceptance-2026-10-04.md)
- [default pair prefix](../handoffs/m8-023-default-pair-prefix-source-relation-2026-10-04.md)
- [current donor signing observation](../handoffs/m8-023-current-donor-signing-observation-acceptance-2026-10-04.md)
- [current donor candidate observation](../handoffs/m8-023-current-donor-candidate-observation-acceptance-2026-10-04.md)
- [role derivation continuation](../handoffs/m8-023-role-derivation-continuation-2026-10-09.md)
- [Historical M8-023 objective](../archive/documentation-2026-09-19/m8-023-history.md#objective)
- [Historical next-step record (2026-09-19 archive)](../archive/documentation-2026-09-19/m8-023-history.md#current-exact-next-step)
- [M8-023 history (2026-09-19 archive)](../archive/documentation-2026-09-19/m8-023-history.md)
- [Pre-reorganization archive index](../archive/documentation-2026-09-19/README.md)
- [N1 typed ContributionNonce acceptance (2026-09-13)](../archive/documentation-2026-09-19/m8-023-history.md#n1-typed-contributionnonce-correction-accepted-2026-09-13)
- [CF0/CF1 retained-primary overlap acceptance (2026-09-14)](../archive/documentation-2026-09-19/m8-023-history.md#cf0cf1-retained-primary-complete-ordinary-overlap-accepted-2026-09-14)
- [CF0 fixed-terminal diagnostic acceptance (2026-09-14)](../archive/documentation-2026-09-19/m8-023-history.md#cf0-fixed-terminal-acceptance-diagnostic-accepted-2026-09-14)
