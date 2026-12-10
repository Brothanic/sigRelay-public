# Requirements and decisions index

[Project entry](../README.md) · [Architecture overview](architecture.md) · [Task board](../project/board.md)

This index points to the signed specification, the task board and retained historical contracts.
It distinguishes agreed requirements, implementation status and tentative work.
Do not infer requirements from implementation, test counts or a report's title.

V1 was deleted by owner decision 5 (2026-11-10). Its app, backend, packages,
bridge and runners are [historical at `ref/m8-023-step3-frozen`](frozen-references.md#retired-c09-v1-stack);
the v2 Flutter Android development app and native bridge now exist (U8a/U8b),
with U10 device qualification still incomplete (first sessions recorded below).

## Which source answers which question?

- **What are we building?** README and architecture summarize; the accepted
  contracts and applicable amendments below govern the exact requirements.
- **What is assigned now?** The live task states goal, scope, exclusions, last
  accepted checkpoint, pending work and next action. The board summarizes it.
- **What was approved or verified?** Dated acceptance records and pinned reports
  establish a specific disposition at a specific version. A local `SHIP` verdict
  may concern development evidence only; it is not product shipping authority.
- **What is merely proposed?** Candidate designs, review charters and
  [deferred decisions](deferred-decisions.md) remain proposals/deferred work unless
  a recorded approval changes that status.
- **Who is actually running?** The manager's recorded execution handoff and
  control state, verified against current receipts. A saved worker name does not
  establish a live worker. The repo task must reflect meaningful state changes.

If sources disagree, identify their dates, scope and explicit supersession.
A newer timestamp alone does not override a contract. Frozen documents can retain
“candidate” headings after separate acceptance; follow the acceptance record,
not the heading alone. Never rewrite pinned predecessors to hide that history.

## Current specification and implementation

The owner-signed [v2_dev_2 spec](../spec/v2.md), including signed amendments
A1–A4, A6, A6b and A7–A12, A13a and A13b, governs prototype and S0/S1 work. [The summary](../spec/v2-summary.md)
and [decision log](decisions.md) record sign-off. Spec §20 names supersessions;
§20A lists outstanding gated work. Read it before applying the older contracts
below. The [board](../project/board.md) lists merged units and open work.

[A6 (spec §21A)](../spec/v2.md#21a-owner-answers-2026-11-21-informative) covers login, account
record lifetimes and other signed clarifications. A6b covers receive-page
completeness and checkpoint intake
([spec §14.4](../spec/v2.md#144-operations-channel-kind-messages) and
[§10.3](../spec/v2.md#103-checkpoints-witnessing-and-the-gap-signal)).
A11 covers pre-release format resets; A12 ([§21D](../spec/v2.md#21d-a12-owner-decisions-2026-11-30-informative))
covers relay rate ceilings and first key-change timing; A13b
([§21E](../spec/v2.md#21e-a13b-owner-decisions-2026-11-30-informative)) covers paused chats
and the remaining audit decisions.
The signatures are recorded in the [decision log](decisions.md#decision-log).

[A7 (spec §21B)](../spec/v2.md#21b-owner-answer-2026-11-25-informative) covers rotation
witness evidence after device removal.

[A8 (spec §21C)](../spec/v2.md#21c-owner-sign-off-2026-11-26-informative) defines
rotation witness retrieval and durable consumption (`V2-RELAY-040`, `V2-META-062`).

[A9 (RECV-STALL, spec §21C)](../spec/v2.md#21c-owner-sign-off-2026-11-26-informative)
defines durable fetch progress past definitively refused messages and bounded repair (`V2-RECV-049`–`051`).

[A10 (QUARANTINE-RESUME, spec §21C)](../spec/v2.md#21c-owner-sign-off-2026-11-26-informative)
defines compact refusal storage, update prompts and hold release, and notice folding (`V2-RECV-052`–`054`).

Draft A5 concerns PostgreSQL engine housekeeping traces under `V2-META-042`. It awaits sign-off.

The Rust core, native client, PostgreSQL relay adapter, Flutter development app
and measurement harness have landed. Source/build checks and local smokes do
not establish device qualification or release readiness. PostgreSQL remains
limited to local development accounts; see [adapter limits](../relay/postgres/README.md#gates-and-limits).
Rate ceilings and refusal layers: [relay service policy](relay-service-policy.md).

## Agreed requirements and historical contracts

- [Account/relationship epoch contract](account-conversation-epoch-contract.md):
  [identity-based directional receive unit](account-conversation-epoch-contract.md#established-direct-message-receive-unit),
  [isolated scaffold](account-conversation-epoch-contract.md#approved-isolated-one-device-development-scaffold),
  [device addition/removal](account-conversation-epoch-contract.md#device-addition-and-removal),
  [recovery/history](account-conversation-epoch-contract.md#recovery-and-history), and
  [accepted decisions](account-conversation-epoch-contract.md#accepted-decisions).
  Its original draft heading is historical: the M8-019 closure and later bounded
  approvals are recorded in the [September milestone account](../project/archive/documentation-2026-09-19/README.md#milestones-and-decisions)
  and [task ledger](../project/archive/documentation-2026-09-19/m8-023-history.md).
  Approval applies to the recorded scope.
- **Multi-device is required, not optional:** the same contract's
  [accepted decisions](account-conversation-epoch-contract.md#accepted-decisions)
  require it for the first completed v2 milestone. The one-device scaffold must
  not be presented as completed/shippable v2.
- [SRBE object inventory](m8-srbe-first-slice-object-inventory.md): symbolic
  classification and exact accepted subregistries, not a complete wire registry.
- [Minimal isolated wire profile](m8-022-minimal-v2-wire-profile.md): bounded
  profile; historical v3–v6 evidence must not be substituted for the accepted
  v7 successor on affected families. See the [M8-023 ledger](../project/archive/documentation-2026-09-19/m8-023-history.md#metadata)
  for the retained qualification chain and claim limits.
- [Account authority/grants](m8-account-authority-grant-foundation-contract.md),
  [protected local authority storage](m8-protected-local-authority-storage-contract.md),
  and [identifier privacy](identifier-privacy-model.md) retain their own scopes.

## Current native-core authority and amendments

Current authority starts with spec/v2.md above. The following records describe
the earlier M8-023 slices and their exact historical acceptance. Apply them only
within their retained scope under spec §20, not as current runtime exclusions:

1. [Bundle 6B endpoint-local contract](../project/handoffs/m8-023-bundle6b-endpoint-local-operations-contract-2026-08-29.md)
   governs endpoint-local operations; its acceptance is recorded in the
   [retained task metadata](../project/archive/documentation-2026-09-19/m8-023-history.md#metadata).
2. [Bundle 7 ABI/Dart contract](../project/handoffs/m8-023-bundle7-abi-dart-contract-2026-09-04.md)
   retains unaffected final-interface decisions. The historical owner-approved
   step-2 slice covered reviewed manifest/header definitions only, with exports
   and Dart work outside that slice.
3. [Bundle 7 stage-owned authority/rehydration addendum](../project/handoffs/m8-023-bundle7-authority-carrier-rehydration-closure-2026-09-04.md)
   repairs the ownership/reconstruction boundary. [Spec §20](../spec/v2.md#20-superseded-and-reconciled-contract-clauses-s0-amendments)
   supersedes its earlier ordinary-message authorship, sender-auth key and
   per-message signature rules. Ordinary v2 chat uses authenticated encryption
   and carries no transferable sender signature. Relay records can still link a
   stored message to the sending account. The separate accepted disposition and
   exclusions are recorded under the retained
   [exact-next-step section](../project/archive/documentation-2026-09-19/m8-023-history.md#current-exact-next-step).
4. [N1 Contribution nonce clarification](../project/handoffs/m8-023-n1-contribution-nonce-clarification-2026-09-13.md)
   is the owner-approved Option 2 amendment: use the authenticated typed nonce,
   not the public-key tail. It supersedes that mapping only; old output records
   remain historical. [Implementation acceptance](../project/archive/documentation-2026-09-19/m8-023-history.md#n1-typed-contributionnonce-correction-accepted-2026-09-13)
   is separate from the approval.

5. [AS-R1 representation qualification (2026-10-08)](../project/handoffs/m8-023-authority-representation-qualification-2026-10-08.md)
   is owner-adopted Route A: only the exact reviewed internal completion-operand
   and provenance placements are qualified. Same-call custody, authentication
   and publication duties remain. No code, shipping or full structural-gate
   closure follows. Stronger compiler pairing is tracked as
   [optional deferred hardening](deferred-decisions.md#compiler-enforced-state-result-pairing-at-internal-handoffs-as-r1).

The [result-ID repair](../project/handoffs/m8-023-m4-result-id-repair-acceptance-2026-09-19.md)
is independently accepted at local checkpoint `430fccf`, with no pending findings.
It repairs the existing producing-result invariant; it is not a new nonce,
identity, wire-format or release decision. See the [live task](../project/tasks/m8-023-implement-native-v2-application-suite-runtime.md) for the next phase.

6. [Step-2 definition authorization (2026-10-09)](../project/handoffs/m8-023-step2-definition-authorization-2026-10-09.md)
   permits the next existing M8-023 definition-only phase; it changes neither
   overall M8 scope nor product/runtime behavior. Core-stage acceptance stays intact.

7. [Prospective step-2 definition acceptance (2026-10-09)](../project/handoffs/m8-023-step2-definition-acceptance-2026-10-09.md)
   fixes the reviewed 37-row/two-deferred, 35-declaration interface definitions
   only. The native role prerequisite is now resolved by item 9 below; same-call
   challenge-envelope transport remains pending. No full current-source ABI compatibility.

8. [Agreed-scope sequencing clarification (2026-10-09)](../project/handoffs/m8-023-role-derivation-continuation-2026-10-09.md)
   makes phase ordering and requirement-preserving M8 repairs manager-owned;
   genuine product/privacy/risk/scope decisions and independent review remain.

9. [Native role-derivation acceptance (2026-10-09)](../project/handoffs/m8-023-role-derivation-acceptance-2026-10-09.md)
   resolves S2-ROLE-DERIVATION with independent source/privacy review and ten
   passing focused tests. No new algorithm, milestone scope, parser or runtime claim.

## Open work and evidence limits

U6-N4 host wiring landed in `004ab22`, with real-heartbeat targeted wake tests.
U10 chunks 1–4 merged, including r2–r4 device fixes. The first S23 sessions
(2026-11-14) passed reference checklist steps 1–4 and 7; steps 5–6 remain pending.
The first network session completed TLS login over USB, lifecycle checks and
23/23 rounds, but final reconciliation failed by operator miscount. Measurements
are indicative only.
Manual-count tooling landed in the development history at `b3561edc`. A clean baseline repeat remains pending. See [measurement scope](validation/prototype-measurement.md).

A macOS development build-tool stall was diagnosed on November 13, 2026. The investigation is retained with the development records.

For META042-OPEN, the owner chose option 2 (bounded engine-metadata maintenance)
on 2026-11-14; implementation is in progress. Real users remain blocked until
it passes and the owner signs the spec addition. The residual scan alone does
not establish full V2-META-042 conformance. See the [board](../project/board.md).

The following are historical M8 obligations, subject to the signed spec's
explicit supersessions:

- Complete legacy/staged result, early-authority and retained-history equivalence
  is still open. Accepted overlapping comparisons do not close every case.
- Broader retained-state and publication evidence, durable client storage,
  multi-device integration and shipping remain separate obligations.
- Abandon/retire authority for the final staged interface remains deferred to
  the pulled-forward M8-025 contract; an interim interface cannot close M8-023.
- [Deferred decisions](deferred-decisions.md) record temporary choices and revisit
  triggers; [Linux/iOS qualification](deferred-linux-ios-enablement-qualification.md)
  is explicitly separate from current M8-023 platform gates.

## Cleanup retirement (2026-11-09)

The owner-approved C02 cleanup retires the obsolete provenance, integrated-consumer,
prospective ABI and v5 materializer source checkers. The
[invariant mapping](c02-invariant-mapping.md) separates retained behavioral coverage
from retired exact-source custody checks. Use the [frozen tag index](frozen-references.md)
for old definitions/recipes and the [regression catalogue](regression-catalogue.json)
for preserved defects and 31 unresolved rebuild cases. Historical source pins and
relocated PROVENANCE digests are retired, not current passes. Existing contracts,
same-call custody and pre-delivery gates retain their scope except for explicit
spec §20 supersessions; deleting a definition
package supplies no ABI implementation or new acceptance.

## History and maintenance

[Preserved pre-reorganization documents](../project/archive/documentation-2026-09-19/README.md)
retain original bytes and section names. Accepted contracts, addenda, raw receipts,
hashes and failed attempts stay where they are; this index links to them rather
than duplicating their bodies. Update this map when an authority is approved or
superseded, not for each test run. Update the live task for operational changes.
Use ordinary relative Markdown links; Obsidian is optional and adds no authority.
