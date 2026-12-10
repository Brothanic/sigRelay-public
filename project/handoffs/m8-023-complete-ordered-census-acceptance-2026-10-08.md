# M8-023 — Complete ordered census relation accepted

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

2026-10-08. Independent review accepts the finite fixed-history relation for both complete26-entry operation-ID/content-nonce arrays and the CENSUS-INITIAL-1 correction. Whole Slice1 remains incomplete.

## Source relation and correction

With genuine nominal history, stored provenance, workflow/state and current operation inputs fixed, any actual difference in either complete census array is rejected before successful progress copy-back, provider/operation execution or publication. Either an existing provenance guard rejects, or the unchanged authentic history replays and direct full-array equality rejects. This does not assume changed inputs have different hashes. Omissions, gaps, zero/replacement values, duplicates, future-slot insertions and nonidentity permutations are covered under those exact premises; swapping equal values or two absent entries is a no-op, not a rejecting mutation.

Ordinary slots0–23 follow the fixed operation schedule. Challenge stages do not add control slots. Local P0 finalization occupies24, local P1 occupies25; both still have next_step24 before the opposite open. Both terminal26 owners contain all slots. The existing stage-derived finalization mask, not a simplistic sequential prefix25, defines occupancy.

The four initial CF0 routes previously initialized empty temporary arrays without directly comparing the owner's all-unoccupied census. Their rejection of inserted future entries depended on complete-versus-prefix hash inequality. No collision, constructible bypass or observed exploit was established. One private11-line guard now checks the existing nominal prefix and rejects Some in either array at a slot that must be absent. It runs at the beginning of validate_owned_provenance and preserves legitimate nonempty later stages and asymmetric finalization. Existing replay equality continues to enforce occupied values/order; no new API, phase input, test helper or output was introduced.

History-fact role/family/core/result/provenance mutations are separate: they can change replay operands. Complete typed content digests are held fixed in this relation; arbitrary replacement-digest or coherently replaced whole-graph validity is not proved.

## Actual verification

Compile74773 passed once in26.678seconds, no tests. Parent direct compiler analysis verified65rustc/seven build-script commands, seven unchanged warnings,220sourcefiles and165unique depinfo sources. This is not independent compiler review; compile-group absence remains UNKNOWN. Native artifact67,641,640B SHA384 `9f19bb0348343f4f0e5626f8bd923614c08970809fad89d2d8d7775d47471474440e131e54b7ef59d151c8f086ad21f3`.

The existing Sparse/P0 combined regression26577 passed once:1passed/745filtered,199records/4009fields. Outer27.685seconds, capture27.226seconds, libtest26.52seconds. Its entire65,707-byte fixed-public stderr is identical to the accepted C1 run. Both initial endpoints, complete CF0–CF25/challenge flow, asymmetric finalization and both ordinary directions retain their complete private result/state/history/owner/progress assertions and normal drop/hook/TLS/thread-join. Both terminal owners reach26.

Independent full-record reconstruction, trusted outer completion/seven-file inventory, frozen-parser reproduction, complete EOF/reap, test group91551 ABSENT and postflight pass. Measured operation-window provider sum1718 remains scoped; prerequisites/reference/validation are separate. No hash/CPU/allocation/erasure total, fresh malformed-census observation, digest-collision execution or test replay is claimed.

## Source and evidence

Only `bundle6b_bootstrap_control.rs` changes: one439-byte/11-line insertion, full inverse and two unchanged intervals verified. Installed4,264,687B SHA384 `66f94b3f7165ddd5903fb822ad53e5e83f4dc08f8c29ae31b9f6af858ff4d74442ad7b843c5ede10ec4eb13a12277a66`. I/E/L, tests, protocol bytes, APIs and AS-R1 qualification remain unchanged.

Private manager evidence includes

- `complete-ordered-census/seal.json`5265b35e:16inputs/27source spans and exact initial gap.
- `ordered-census-candidate/seal.json`f825c474: isolated candidate and full preservation.
- `complete-ordered-census-review/seal.json`529f2ebb: one combined source/candidate/inactive-control acceptance.
- `ordered-census-test-binding-review/seal.json`e9296db0: genuine final artifact/data binding.
- `ordered-census-test-review/seal.json`55d66902: actual outcome, no findings.
- Private manager receipt: parent authentication of22review inputs and actual receipts.

Five generic runner modules remained byte-identical; six counted path literals and data bindings reused the accepted route. Accepted scalar checks were inherited, not rerun or relabelled new measurements. No failed product attempt or preparation repair occurred in this package.

## Remaining work and time

Source-through-outcome review took approximately34minutes against20minutes source/review plus20minutes correction/validation; checkpoint time follows. Earlier C1/C16 and ledger-detour time remains recorded; no measured token/cost saving is asserted.

Next: reconcile remaining retained-history/result provenance duties through their shared validators and existing named tests, choosing a coherent remaining predicate set rather than another slot/stage test ladder. No new test selected. Arbitrary owned-history mutations, canonical2084/16/0 plus18deferred, later parser/ABI/storage/runtime/multidevice and shipping gates remain separate; no wholeStep1 closure.
