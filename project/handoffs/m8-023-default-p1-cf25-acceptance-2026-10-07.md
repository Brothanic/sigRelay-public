# Default/P1 CF2–CF5 comparison acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

Accepted 2026-10-07 after independent finished-source, build, final-binding and actual-result review. This is one bounded positive test, not production or whole-milestone closure.

## Implemented scope

Two additive test-only blocks (790 lines) in `bundle6b_bootstrap_control.rs` extend the independent Default/responder-P1 comparison through four confirmation/pin exchanges. The independent legacy reference is completed before the staged lane. Eight real CF01 prerequisite calls feed sixteen target calls, each lane consuming its own carriers and successor state, ending at genuine `AfterP1PinAcknowledgement` owners and next step 6.

Complete typed results, wrappers/proofs/terminals, protected states, applicable public fields, all progress slots and holes, and retained own histories are compared. Reference-compatible nonce, signing/key and full signed-input choices are explicit; no staged answer is copied into the reference. Production bytes and existing test bodies are unchanged. Invitation and proof sources are unchanged.

## Observed validation

- One native compile: zero errors, seven expected warnings, 19.5466 seconds; artifact `e8b9e3ce…` independently accepted.
- One exact test `bundle6b_bootstrap_control::independent_default_fixture::default_p1_cf25_complete_correspondence`: passed, 723 filtered, 4.82 seconds libtest / 5.4747 seconds capture / 5.8755 seconds outer.
- All 42 records and 748 field positions observed; application stderr 13,256 LF-inclusive bytes, within the source-derived 15,032-byte ceiling.
- Child and outer exited 0; leader reaped, both streams reached EOF, process group observed absent, postflight passed, all seven saved files authenticated. Final normal completion supports the source-defined drops, thread-local restoration and successful join.
- Target measurements match between lanes. CF2/CF4 seal: 12 provider calls, 5 stored derivations, 12 control events; open: 13/6/11. CF3/CF5 seal: 15/7/14; open: 10/4/9. Preparation and returned-state validation separately report 22 provider calls and 16 derivations per row; neither is hidden inside the pure-comparison interval.

Counts are instrumentation-scoped observations. Source-callgraph counts and draw/setup labels are not independent dynamic counters; pure zeros do not imply no uninstrumented work.

## Evidence and limits

Finished source review `54c4f091` / `63130c31`; compile review `50dee502` / `1bec0e30`; final binding `d8da00ab` / `0abae220`; operator `f54b806d` / `710b7e7a`; actual independent acceptance `231e16a9` / `c4e08db4`, no pending findings. Parent acceptance is private manager evidence in the shared manager workspace. Original one-use handle 23293 was collected without retry.

Bootstrap source is SHA384 `c7e43bf6506230f30156d6e631a633bce492c7bac0895ab1a7ecd98c72889584e2b38fc3e060252a09c1130cdc2f6b54`. The full additive inverse recovers the pre-change source. Prior failures and all sealed evidence remain unchanged.

No P0, other recipe, CF6+, every-owned-field/provenance mutation, all-category equivalence, physical erasure, all-failure cleanup, measured stack/RSS, storage, ABI, multidevice or shipping claim follows. Canonical 2084/16/0 and 18 deferred callers are unchanged; no full-cell credit is added. The next step is a bounded remaining-deliverable assessment against literal Slice1 requirements and existing evidence, not automatic row-by-row testing or infrastructure expansion.
