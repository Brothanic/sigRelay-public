# M8-023 — accepted AS-R1 representation qualification, 2026-10-08

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

**Adopted: Route A.** the project owner approved retaining the reviewed implementation on
2026-10-08 (internal process record),
and requested that stronger compiler pairing remain a possible future improvement.

This amendment qualifies only the two placements identified below in the
[Bundle 7 authority contract](m8-023-bundle7-authority-carrier-rehydration-closure-2026-09-04.md):
whole `Completed` operands (original lines 325–329, 465–469, 533–536, 586–589,
622–625 and 1522), and provenance member placement (782–790 and 1348–1351).
Same-call completion and together-publication requirements, including original
lines 512–515 and source/type gates 1539–1544, remain mandatory subject only to
those explicit placements. The pinned predecessor stays unchanged; this linked
amendment is the accepted supersession, not a claim of literal original compliance.

The following reviewed addendum is reproduced verbatim from the 4,311-byte R2
proposal, SHA384 `5e2ae6ede07f27e5ffe7134ecc5ae74819f210a789eb333233f2b6cd83c081205b94182ce634ec10150c0a50ef1f8a25`.
Its historical heading says “Proposed”; this adoption record establishes acceptance.
Independent R2 review `315a8afd` / seal `7f6fd657` resolved AR-Q1–Q3.
All four exact source identities and review receipts were rechecked at adoption.

AS-R1 is resolved by this owner-approved qualification, not by a code repair.
No production code, protocol, cryptography, persistence, ABI or user behaviour
changes, build/test run, release or broader structural-gate closure follow.
The stronger compiler-enforced paired handoff remains
[deferred optional hardening](../../docs/deferred-decisions.md#compiler-enforced-state-result-pairing-at-internal-handoffs-as-r1),
not a current blocker or implementation commitment.

---

## Proposed qualification — same-call completion transport (AS-R1)

Only for the existing private staged reply, bootstrap-control, receive-challenge and finalization facade representations at the four exact reviewed source pins below, this addendum expressly qualifies two placements: (1) the lifecycle `Completed<T>` operand need not itself cross every internal named-adapter boundary; and (2) the full private wrapper/core/proof-terminal provenance is retained in the enclosing concrete operation-result owner, rather than embedded in the ordinary metadata owners named by A782–790/A1348–1351. The affected reply-complete, control, challenge, finalization, member-map and source/type clauses retain their same-call completion ownership and complete provenance obligations. These are two explicit representation qualifications, not a claim that the original literal signatures or field placements were implemented.

The operation may retain its sole updated-secret-state owner in its enclosing facade while its exact private nominal produced/authenticated result or completed-fact owner is consumed once by the fixed prior-to-next adapter. That facade must retain and publish **that same operation’s** updated state, never a substituted, caller-resupplied or independently returned state. No success escapes until the exact next authority and complete ordinary result are joined with that state in one opaque lifecycle `Completed` result. Every transition failure publishes none of them and relinquishes all consumed/retained call-local owners under the existing drop discipline. Whole-pair movement across the internal adapter call is therefore not a required compiler-enforced invariant; same-call pair custody at the encompassing facade remains mandatory and source-reviewable.

Exact nominal prior/family/role/origin, predecessor/state/collision validation, NAS reservation binding, current-stage-only authority and complete private wrapper/core/proof-terminal provenance remain required. Provenance may reside in the enclosing private operation-result owner rather than its ordinary three-field metadata and must move directly into the exact next stage before publication. No reusable completion token, generic advancing interface, function-pointer transition, root-only authority, authority-bearing sidecar resupply, provenance getter or ABI/Dart output is permitted. Existing independent workflow and selected candidate inputs retain their separate prescribed meaning.

This is not permission to change production behaviour, expose lifecycle internals, construct durable M8-025 witnesses, alter failure classification, or bypass any vector/mutation, privacy, parser, layout or later publication requirement. Invitation ingress and established-message owner preservation remain governed by their existing clauses. No whole-stage, ABI, runtime or shipping closure follows.

### Exact reviewed source binding

- `$SIGRELAY_REPO_ROOT/native/v2_dev_application_suite/crates/core/src/bundle6b_bootstrap_control.rs` — 4212630 bytes; SHA384 `be2f0fc277f66e1b4a3b2e20727eed613854d6ee39a9139038317211e9c17d4ea1f9d135ed42b7bf4c6eda89578c4d5a`.
- `$SIGRELAY_REPO_ROOT/native/v2_dev_application_suite/crates/core/src/bundle6b_invitation_reply.rs` — 1241791 bytes; SHA384 `985a1586d45456baa1df5d68bbc7280785b0f37afa1e3485b6b6c07b4a296905a66aeeeb32826bdfcd11334a2878739b`.
- `$SIGRELAY_REPO_ROOT/native/v2_dev_application_suite/crates/core/src/bundle6b_receive_established.rs` — 461458 bytes; SHA384 `8ab174b80530ca27708b1a35054494f32f0741d96738d27fca3eb9efd63f8be3fc154b85542ce72b1233fe4baf00ed64`.
- `$SIGRELAY_REPO_ROOT/native/v2_dev_application_suite/crates/core/src/bundle6b_lifecycle.rs` — 96758 bytes; SHA384 `46c63e21c74bc89def99e0f21932a3b25f28c1819ed04677b0de4cdd1dcb0a7121d28e4df67fa4b2d7f442098a1b77bf`.

This qualification is bound only to these exact reviewed bytes and the existing mapped representations. It is not a general permission for future implementations. Any future semantic change requires the appropriate review against the remaining contract and an explicit source/authority disposition; these pins alone grant no prospective waiver.
