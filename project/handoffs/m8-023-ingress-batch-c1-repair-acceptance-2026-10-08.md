# M8-023 — Remaining ingress batch and C1 correction accepted

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

2026-10-08. Independent source and actual-outcome review accept the finite classification boundaries for C1/C2/C4–C7/C9–C15 and the exact C1-AAD-1 correction. Whole Slice 1 remains incomplete.

## Accepted source scope

C1 candidate framing, Base-mode opening and candidate-derived collision/graph disagreements remain unauthenticated rejections. The candidate-header AAD helper has one fallible expression: construction of the typed digest of that header. Its open-side failure previously returned InternalFailure. Only that return now becomes RejectedUnauthenticated. Local sealing, trusted authority/state validation, genuine provider failures, all successful paths and every other source byte are unchanged. No all-zero hash preimage or exploit was demonstrated; the exceptional branch is established by conditional source reasoning, not a new negative execution.

C2 retains strict invitation-possession proof and complete unique role-graph binding before covered state disagreements become AuthenticatedStateConflict. Eleven later families share the reviewed control consumer: exact outer/inner framing and proof-external faults remain unauthenticated; covered semantic discrepancies become conflicts only after the required role proofs. Actual internal/provider failures remain separate. C15's pre-proof barrier comparison is a protected persisted-owner consistency check over the same owned envelope/digest, not an independently supplied network candidate. No future M8-025 persistence ingress is approved.

These are finite branch implications under genuine local authority and normal provider/completion premises. They neither assume hash injectivity nor demonstrate that arbitrary changed signatures fail. Previously accepted C3/C8/C16/C17, four-vector positives and provenance witnesses retain their exact scopes.

## Actual verification

One compile (26955) passed in 26.834 seconds, without running tests. Parent direct compiler reconciliation verified 65 rustc and seven build-script commands, seven unchanged warnings, 220 source files and 165 unique depinfo sources. Native artifact: 67,443,864 bytes, SHA384 `16c223f2d906f5a44d48cb163f39503ee4bdc41a1d98c05debf6f4141e13bd91e89b5ea2b6167b23a861c172466e2a13`. This is not a separate independent compiler review; compile-group absence remains UNKNOWN.

The existing `sparse_p0_combined_positive_complete_correspondence` test (54407) passed once: one passed / 745 filtered, 199 records / 4,009 fields; outer 26.728 seconds, capture 26.289 seconds, libtest 25.54 seconds. It reaches genuine invitation opening, complete CF0–CF25/challenges and both ordinary directions, including complete private result/state/history/owner/progress assertions and normal drop/hook/TLS/thread-join. Both owners reach step26. Its entire 65,707-byte fixed-public stderr is identical to the accepted C16 regression.

Independent record reconstruction, exact artifact/source binding, trusted outer exit, seven-file inventory, EOF/reap, test group82086 ABSENT and postflight pass. Provider windows retain 1718 operation / 898 preparation / 962 returned-validation events and 90 independent-reference post-setup; these are not CPU/hash/allocation totals. No fresh candidate-negative or zero-preimage observation, test registration or execution replay occurred.

## Source and retained evidence

Only `bundle6b_invitation_reply.rs` changes: one return expression, +8 bytes. Installed source is 1,241,799 bytes, SHA384 `e55563be5bd429e210321abe5901348cbd41b618602c3393eb539a82b3038799df8a2e438d68c33fe84b5b5dad0149c8`. Full inverse and both unchanged intervals were checked. B/E/L, tests, APIs, protocol bytes and AS-R1 qualification are unchanged.

The private manager evidence includes the following:

- `remaining-ingress-classification/seal-r2.json`34b068dc: 13-family source assessment,18pins/32spans.
- `remaining-ingress-classification-review/seal.json`14a0ef58: combined batch and finished one-expression source acceptance.
- `c1-aad-control-review/seal.json`8e5ee34e: narrow reused runner deltas; five generic modules unchanged.
- `c1-aad-test-binding-review/seal.json`ec405dd2: genuine final artifact/data binding.
- `c1-aad-test-review/seal.json`e7129d92: independent actual outcome, no findings.
- Private manager receipt: parent authentication of35review inputs and actual observations.

Two preparation-only mistakes are preserved: overlapping namespace inverse literals in control authoring before writes, and the parent's nested release-pin path assumption before receipt creation/run. Neither was a failed compile/test or a replay; no gate was waived.

## Remaining scope and time

The source batch and finished source review completed within the20-minute estimate. Source-through-outcome review took approximately30minutes against20minutes source/review plus20minutes for the concrete correction/validation; checkpoint time follows. Earlier C16 approximately47minutes and the ledger detour remain recorded. No measured token/cost saving is claimed.

Next: reconcile complete ordered operation-ID/content-nonce census validation as one source relation using accepted positive states, before considering more tests. All-arbitrary-owned-field/provenance duties, canonical2084/16/0 plus18deferred, later parser/ABI/storage/runtime/multidevice and shipping gates remain separate. No whole-Step1 credit.
