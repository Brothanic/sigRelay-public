# Four CF0 canonical-core substitutions — bounded acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

Accepted 2026-10-07 after independent design, finished-source/privacy, build, final-binding and actual-outcome review. No production-code change or full provenance-parser closure is claimed.

## Cases and preservation

One additive 644-line test block adds `bundle6b_bootstrap_control::tests::cf0_core4_genuine_donor_owned_guards`. Actual CF0 owners are retained before CF1. The P0/ResponderCoreRow0 arrangement covers R0 local seal and I1 authenticated open; P1/InitiatorCoreRow0 covers I0 local seal and R1 authenticated open.

Each independently valid donor has a genuinely different 4,390-byte canonical core. Only that core is copied into the target's existing allocation. The ordinary result, digests, wrapper, terminal, original contribution, root/local seal, predecessor/history, ID/nonce slots and other owners remain exact; the mixed-state comparator permits only the intended core mismatch. A no-op signing-only donor with equal cores is not used.

All four borrowed rehydrations returned `AuthenticatedStateConflict`. Complete original core bytes and identity were restored; original full-state checks and positive reuse passed. Observed preservation and normal restoration do not imply a newly measured complete endpoint-state/result correspondence or an exercised panic/unwind/abort/OOM cleanup path.

## Actual validation

- One native compile passed: zero errors, seven existing warnings, 20.1993 seconds. One unchanged warning moved by exactly the additive 644 lines/35,218 bytes; its source and diagnostic equivalence were checked.
- One exact test passed, 724 filtered: 2.26 seconds libtest / 2.9287 seconds capture / 3.3261 seconds outer. No build/test retry.
- Nine complete records, 169 field positions and 60 scoped work scalars; all measured scalars zero. Twenty separately captured pure intervals form ten six-channel aggregates, with no reset loss. Four conflicts/restorations and 32 baseline/restored progress/public-projection reuses passed.
- Setup cryptography, donor checks and snapshot work are excluded from those measured windows. Zeros are instrumentation-scoped, not global absence of computation.
- Stderr was 3,706 LF-inclusive bytes within the 4,846-byte source ceiling. Child/outer exit0, both EOFs, leader reaped, test group absent, postflight passed and all seven saved files authenticated. Normal drop/join passed. This does not upgrade the earlier compile's group-absence UNKNOWN observation.

## Source relations and remaining duty

The observed owned-guard conflict, exact unchanged later readsets and original positive reuse support conditional transport into the four next-CF1 first guards. No consuming CF1 negative was executed. A genuine donor's syntax accepts; target-context semantic public-facts parsing conditionally rejects via the preserved ordinary digest. That is a source relation, not a mutant public_facts observation.

The nominal owner-returning redacted-authority parser required by A844–857/A1535 remains **OPEN / UNMATCHED — revised step 3**, after accepted step 1 and reviewed step-2 layout/manifest. A1464–1503 explicitly orders these steps (parser at A1483–1485); retained task history10906–10911 corroborates the current in-memory Slice 1 boundary. This is explicit scheduling, not an inference from API absence or ABI exclusion, and is not `DEFERRED_M8_025_AUTHORITY`. This test neither implements nor closes that duty. Every currently assigned in-memory owned-field, consumer and next-transition mutation obligation remains unchanged; only this nominal-parser component of A1535 belongs to the later step. Other fields/categories/roles/stages and the broader matrix remain open; canonical2084/16/0 and18 deferred callers are unchanged. No full-cell, ABI, storage, multidevice or shipping credit follows.

## Evidence

Design `493d409c` / `1cf1ffe4`; full source review `545099c7` identified one Option-fallback arity error, fixed by removing one underscore in immutable R2. Narrow source acceptance `412b9487` / `5a930804` reuses the unaffected full review. The full additive inverse preserves all pre-existing bytes; original R1 remains unchanged.

Compile acceptance `0f55a47d` / `005ad47c`; final binding `5ffb0933` / `551df989`; operator `d7826a52` / `fddd9b3a`; actual acceptance `03a7430c` / `d181d5c2`, no findings. Parent receipt: private manager evidence. Original test handle47850 was collected without replay.

Accepted source SHA384: `6d33395765e85b110acc33f25fd7dcf58c19524b61ab4eface61bdb842478ab2c0087d91148077a9ca02d7f8efef1326`. The bounded source/requirement reconciliation is independently accepted (`da5db98a` / `ce9f2750`), with no findings. Parent authentication: private manager evidence (22 files / 19 spans). This corrects disposition only; it supplies no implementation, test, Slice 1 closure or count credit.
