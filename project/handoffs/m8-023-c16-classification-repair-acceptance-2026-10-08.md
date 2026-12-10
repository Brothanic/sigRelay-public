# M8-023 — C16 classification correction accepted

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

2026-10-08. Independent final review accepts C16-R1 closure through the installed seven-digest guard, finite source-classification proof and one actual valid-path regression. Whole Slice1 remains incomplete.

## Correction and classification

The incoming challenge path previously allowed two all-zero candidate-derived commitments to reach an AuthenticatedStateConflict receipt guard. Five other all-zero derived digests could panic during typed authority construction and become InternalFailure. Neither outcome meets the candidate-only unauthenticated classification. No such hash preimage, failing candidate or exploit was demonstrated; these are conditional source paths.

One guard now checks secret and nonce commitments plus header, plaintext, ciphertext, encapsulation and envelope digests before progress insertion, state retention or authority publication. Any zero value returns RejectedUnauthenticated. The encapsulation digest is computed once and reused. Existing collision ordering, shared receipt checks, local seal semantics, protected-local conflicts and provider failures are unchanged. All previously successful staged inputs already satisfy these seven nonzero checks.

The finite C16 envelope/header/plaintext/binding/collision partition is accepted by source composition under its stated valid-local-state/normal-provider premises. Source rosters contain120candidate negatives,32protected-local variants and4positives across the two responder arrangements; those are not newly executed counts. No all-arbitrary-owned-field, physical-erasure or all-failure theorem follows.

## Actual regression

Compile48100 passed once in26.792seconds, no tests during compilation.65rustc/7buildscript commands,65Cargo artifacts,7unchanged warnings,220snapshotfiles/165unique depinfo sources; parent direct compiler analysis is not a separate independent compiler review. Native artifact SHA384d0579739…37dc8f,67,444,136bytes; compile-group absence remains UNKNOWN.

Exact existing Sparse/P0 combined test48948 passed once:1passed/745filtered,199records/4009fields,65,707Bstderr/236Bstdout. Outer26.494seconds, capture26.069seconds, libtest25.39seconds. Both genuine challenge directions, CF0–CF25 and both ordinary directions complete; both owners reach step26. Complete private results/state/history/progress assertions and normal drop/hook/TLS/thread-join are reached without printing private values.

The entire fixed-public stderr is byte-identical to the prior accepted Sparse/P0 run. Measured scoped provider sums remain1718operation/898preparation/962returned-validation, with90independent-reference post-setup. Hashing/CPU/allocations are not included. The positive run does not execute zero-digest rejection branches; their result follows the accepted production source proof. Zero fresh candidate-negative observations or zero-preimage executions are claimed.

Trusted outer completion, seven-file inventory, exact independent record reconstruction, frozen-parser reproduction, EOF/reap, test group76005ABSENT and postflight pass. Neither compile nor test was replayed.

## Source and evidence

Only `bundle6b_receive_established.rs` changes:15 inserted guard lines and one expression replaced. Installed461,915B SHA384 `631753c2c6ad3d488faf907998883c7aab079460bae6bcdecf8c19c0ff8bc20e338b86ce2615c8aa9adf57203ab23948`. Two exact hunks/full inverse/three unchanged intervals and23unchanged C8/AS-R1 dependency spans were independently verified. B/I/L, tests, public APIs, protocol bytes and owner-approved internal pairing qualification are unchanged.

The private manager evidence includes the following:

- `c16-challenge-classification-review/seal.json`20b383c3… expands the original two-commitment finding to all seven candidate digests.
- `c16-guard-candidate/seal-r2.json`1c6caaa5… preserves the original candidate packet and adds unchanged dependency spans.
- `c16-guard-review/seal.json`1cd59d19… accepts source/privacy and inactive reused controls.
- `c16-guard-test-binding-review/seal.json`3055f5c5… accepts the genuine final data-only binding.
- `c16-guard-test-review/seal.json`5fe0608e… accepts actual outcome/source implication with no findings.
- Private manager receipt authenticates33review inputs and links all parent decisions/observations.

One preparation-only seal/result identity assumption was corrected to actual seal-member membership; failed preparation/preimages remain preserved. An inherited nonexistent binding-receipt placeholder was explicitly rekeyed to the genuine parent precompile binding/release decision. No review was fabricated, gate bypassed or product run repeated.

## Remaining work and proportionality

No wholeStep1/newcanonical/full-cell/parser/ABI/storage/runtime/multidevice/shipping claim. Canonical2084/16/0 plus18deferred is unchanged. Continue the remaining explicit ingress/classification obligations in coherent source-family batches, reusing accepted C3/C8/C16/C17 results and existing positive observations; no automatic new test selected.

The original15-minute source/review estimate expanded by20minutes when C16-R1 required a concrete correction. Actual source-through-outcome review took about47minutes, plus checkpoint time; that overhead is retained, not presented as test runtime or measured savings. The independent proportionate recommendation remained one guard, one compile and one existing comparison, without a new framework/helper API or historical campaign. Earlier ledger-lookup time remains separately recorded.
