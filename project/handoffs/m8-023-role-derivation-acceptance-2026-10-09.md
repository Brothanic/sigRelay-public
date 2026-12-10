# M8-023 native role-derivation correction accepted — 2026-10-09

**ACCEPT_ROLE_DERIVATION_CORRECTION_SOURCE_AND_FOCUSED_ACTUALS.** Implements S2-ROLE-DERIVATION under the already-agreed protocol; no M8 milestone or role algorithm change. [Owner sequencing clarification and bounded scope](m8-023-role-derivation-continuation-2026-10-09.md).

## Accepted result

- Pre-reply phase authorities no longer require or retain future P0/P1. Exact phase/inventory checks remain.
- Seal/open derive the role from the existing unsigned 80-byte role-nonce/completed-prelude-digest ordering. Equal nonces or digests reject; no desired-role redraw. Authenticated candidate validation also enforces the existing requirement that both responder nonce representations agree.
- Directions, control-key placement and nominal completion follow the derived role. The consuming binding checks the exact owned invitation, same-call completed result, reservation and published ID before installing the role.
- Four private core source files change. No wire/secret-state layout, ABI declaration, provider primitive, parser, app, runtime or release change.

## Actual validation and preserved history

Independent full source/security/privacy review plus a narrow incremental review accepted the final source. Final review seal `97783dcbf4934690b9ea3199f70abb85a44d6c5f94307bdd88d2374cbbe6bdc8b337b88fedf6865aa9c52c6feb447222`; final candidate manifest `e000ac8042167e9f6a030614efe0943dcf2d96b28827ec78c70e86c930940c2421c9270c69ff0300f21cc13e18fdd292`.

A fresh locked/offline Cargo library-test compile passed in 37.48 seconds. **All ten exact tests passed**, each with one test and 754 filtered out; 9.28 seconds summed command time. Coverage includes seven ordering/equality assertions, phase-only versus post-order constructors, 4,096 role/mask cases, actual equal-nonce seal failure without redraw/publication, four fully signed noncanonical role/nonce graphs, both positive seal/open role outcomes and exact state masks, 24 proof/graph probes, 12 genuine-conflict/damage probes plus positive outcomes, exact reservation association and the private-surface/source-order guard. These are the reviewed finite domains, not a broad historical-suite rerun or new provider-work qualification.

Five selected sensitive assertions retain their exact equality/evaluation/borrow semantics with fixed-label failures. Seven compiler warnings point to unchanged existing test source; no warning-free whole-project claim.

The original compile failed after 26.31 seconds on a leftover early-role accessor; no executable or test was produced. One bounded two-file +4/−2-line repair also removed a coupled stale early-role completion assertion, then received independent incremental review. The earlier author self-check qualification repair, original candidate/review and failed compile remain preserved. One R1 manifest pin covered a mutable manager checkpoint that changed during progress updates; those original metadata bytes were not verified or reconstructed. All source, candidate and contract pins were verified; all R2 pins matched. This is a recorded metadata limit, not source drift.

## Evidence and next boundary

Manager actual acceptance (internal process record), final source review (internal process record), ten actual outcomes (internal process record), and adjacent per-command receipts retain exact sources, commands, outcomes and scope. Build outputs stay task-local and uncommitted; no push.

S2-ROLE-DERIVATION is resolved for this accepted source and focused validation. The [prospective interface definitions](../../docs/frozen-references.md#retired-c02-machinery) remain otherwise unchanged; their old source pins are historical, not rewritten to imply current compatibility. S2-CHALLENGE-TRANSPORT remains a later parser/facade requirement. Parser/rehydration, operation facade, publication, exports, Dart/platform qualification and the remaining M8-023/M8 gates are not completed here.

The next already-agreed engineering step is bounded parser/rehydration work with its technical review gates. Sequencing requires no new owner approval unless it changes an agreed product/privacy/risk/scope decision. This closeout does not claim a live background executor or authorize an unreviewed operation.
