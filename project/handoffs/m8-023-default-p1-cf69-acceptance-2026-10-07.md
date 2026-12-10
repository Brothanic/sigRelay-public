# Default/P1 CF6–CF9 complete correspondence — bounded acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

Accepted 2026-10-07 after independent design, finished-source/privacy, compile, final test-binding and actual-outcome review. One additive test-only witness; production behavior unchanged.

## Scope and independence

`bundle6b_bootstrap_control::independent_default_fixture::default_p1_cf69_complete_correspondence` carries the independently completed legacy reference and separately constructed staged pair through their own actual CF0–CF5 returns, then both initial heads and both receive manifests (CF6–CF9). Each open consumes its own lane's seal carrier. Genuine successors end at `AfterP1ReceiveManifest` / next step10; no later challenge, response, readiness or activation operation is credited.

Complete returned result fields, carriers, canonical cores, single proofs, proof terminals and moved successor facts match the independent reference. Full corresponding returned secret states match. Producer seals insert the independently expected generated private record (108 bytes per head, 76 per receive key), preserving all prior records and header semantics; receiver states remain unchanged. Twenty-six progress positions/holes, reached generated IDs/full public materials, original histories and distinct authority domains are checked. Both endpoints' final possession facts and all20 fields in both directions are compared: four direction calls/80 source-counted field checks. CF8/CF9 receive-manifest directions are opposite their sender roles and are checked explicitly.

## Actual outcome

- One compile: outer/compiler exit0, zero errors, seven unchanged warnings, 20.7866 seconds. Existing warning spans remain at line67084; additions occur later, so no relocation was assumed.
- One exact test: one passed /725filtered, no retries; libtest7.43s, capture8.10937475s, outer8.515633416s.
- All67 ordered records /1276 fields authenticated; stderr22,330 LF-inclusive bytes below27,398, stdout223 bytes. All seven saved runtime files (73,462 bytes) match the trusted completion.
- Outer/child exit0, both EOFs, leader reaped, test process group absent, no timeout/overflow/errors, mandatory postflight and complete inventory passed. This does not upgrade the compile's group-absence UNKNOWN observation.

Corresponding legacy/staged target measurements agree:

| CF | Seal provider / stored derivations / control events | Open provider / stored derivations / control events |
|---:|---:|---:|
| 6 | 16 / 8 / 14 | 13 / 6 / 10 |
| 7 | 22 / 12 / 18 | 11 / 5 / 9 |
| 8 | 20 / 10 / 16 | 15 / 7 / 11 |
| 9 | 26 / 14 / 20 | 14 / 6 / 10 |

Every seal observes four control entropy events, one proper keygen, one sign/verify and one HPKE seal; opens observe no entropy/keygen/sign and one verify/HPKE open. OS/endpoint channels are zero. Legacy wrapper1 versus staged0 is intentional; preparation and returned-state validation are measured separately. Twenty-four printed pure-zero fields cover the four emitted row intervals. Seventeen source-defined pure intervals, including the separately asserted final-direction interval, are reached but are not17 separately emitted measurements. All16 CocWork fields are compared; the immutable review correction preserves the earlier editorial count error.

## Evidence and boundaries

Candidate `48091a07` adds1174 lines/85,919 bytes in two blocks; exact inverse preserves every old source byte. Design `74eab2b8`/`669cf769`, finished source `2211f40d`/`c3c8f3de` (editorial correction `fa19fcc1`), preparation/final compile binding `f28760c1`/`70261f7d`, actual compile `5067dbbf`/`d3c689f6`, final test binding `c11dac12`/`13d86888`, operator `e171f987`/`3176bc9b`, actual acceptance `a0eabb64`/`efa53757`. Original compile23684 and test52595 were collected without replay. Parent receipt: private manager evidence.

Actual success supports the pinned source's complete comparisons, normal target/reference drops, joined thread and TLS restoration. It does not measure physical/all-copy erasure, all-failure cleanup, peak stack/RSS or global absence of work. RNG5/4 scripted draw accounting and direction/check counts are source-derived, not extra sampled metrics. No other role/vector, negative mutation, universal admission-domain, full-cell/canonical count, whole Slice1 or shipping credit follows. Canonical2084/16/0 and18 deferred callers are unchanged. Nominal authority parsing remains OPEN at explicitly scheduled revised step3, not waived. All currently assigned transition/mutation and remaining retained-vector duties remain open where not separately accepted.

Next is a finite source-only next-deliverable assessment; no new implementation/test is automatically selected.
