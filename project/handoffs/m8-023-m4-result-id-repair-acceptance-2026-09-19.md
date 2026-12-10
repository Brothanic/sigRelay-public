# M4 Contribution result-ID repair — bounded acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

Accepted by parent reconciliation on 2026-09-19 after independent final review.
Base checkpoint: `85177ceef5b39b152f7f209c2243c9248a6b4883`.
Candidate: `bundle6b_bootstrap_control.rs`, 2,278,592 bytes, SHA-384
`c7d1a595b7bf772df803c786606e10e7762c948f0b82a077f9bede7c9d1a89e2306326a77c7546994a593fdf1dea4156`.

## Accepted change

A successful pending Contribution result cannot be transferred unless its
operation ID equals both its producing progress slot and the retained carrier
header ID. Both seal and open paths check this before consuming provenance.
Short carriers safely reject. Existing N1 nonce checks, other message families,
peer authentication timing, wire formats, entropy, APIs and collision policy
are unchanged by this repair. This satisfies the existing same-produced-result
invariant; it is not a new protocol choice or a demonstrated remote exploit.

## Evidence and review

The preserved original four-call diagnostic now has two successful controls and
two authenticated conflicts, without contradictory completed publication. Forty
new helper rejection/restoration intervals run through eight genuine producing
calls and restored successful transfers; they are not forty facade failures.
Existing nonce binding, retained wire and retained-primary overlapping-result
comparisons pass. Compilation plus all seven selected tests passed on September
14; September 19 final review independently reconciled their 98 original raw
records, eight command/integrity receipts and 175 execution pins without reruns.

Parent read the incremental diff and final report and verified the 13 final-review
pins. Independent final verdict: **ACCEPT**. M4-FINAL-01 invariant repair is handled;
M4-FINAL-02 historical compiler correction is handled; M4-FINAL-03 review-capacity
blocker is resolved by the successful review. **No pending findings.** Original
failed attempts and diagnostic assertions remain preserved.

Exact private manager-workspace evidence (outside the portable repo):

- The execution report and its final pins are retained as private manager evidence.
- Independent final review (internal process record)
  and lean pins (internal process record).

## Limits

All-three-coherent replacement, other ordinary/provenance/history members,
M1–M3 and complete early-authority/history/result equivalence remain open.
Counts remain 2084 negative obligations / 16 coherent groups / 0 fully closed
equivalence cells. This does not unlock ABI, client/storage, integration,
multi-device, ordinary runtime or shipping. The owner-approved documentation
reorganization is separate. Local checkpoint only; no push.
