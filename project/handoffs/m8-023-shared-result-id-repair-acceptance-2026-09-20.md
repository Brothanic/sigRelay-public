# Shared producing-result ID repair — bounded acceptance

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

Parent accepted on2026-09-20 after independent source, runner and outcome reviews.
Base checkpoint `f750353d2d4cacd90305abe3e6835abbb8dd806c`.
Candidate `bundle6b_bootstrap_control.rs`:2,376,341bytes, SHA384
`63f44eb322064c0a3606409eaeed78035f205b61e620d449653999bb644e4ac9255652f847a8afb1a7d1dcfade735a3c`.

## Accepted change

Both common post-success fact transfers now require the returned operation ID to
match its family/sender producing-history slot and retained carrier header before
consuming provenance. Missing history or a short header rejects with authenticated
state conflict. Existing Contribution nonce guard and specialized finalization
logic remain byte-identical. This repairs the already-required same-produced-result
invariant; it is not a new protocol decision or demonstrated remote exploit.

The original four-target diagnostic first reproduced two wrongly published ID
substitutions and failed. Its raw failure evidence remains preserved; assertions
were not weakened. After repair, two valid controls complete and both substituted
IDs reject without publication. Eight new ordinary direct-helper negative
intervals restore genuine observations, then two actual facades succeed. Four
specialized finalization facade calls reject substituted IDs; eight existing
matched peer controls across four lineages still succeed.

## Verification and finding status

One compile and eight exact tests passed in a single released attempt, no retries
or timeouts; all nine process groups ended. Measured command durations sum96.800s;
first-command start to last-test end97.914s, not end-to-end project time.
Independent review reconciled137target-schema rows plus16fixture rows,75execution
artifacts,8sourcepins, unchanged physical index and115buildinputs. Parent verified
raw records and pins before accepting. Existing M4 and N1 regressions passed.

- R1 handled: four secret-state comparisons use fixed-label assertions.
- C1 handled: deliberately missing history remains live around the helper check;
  raw public observations precede panic-safe restoration and checked capture.
- B1 handled: existing finalization fixture records are explicitly mapped.
- **No pending findings for this bounded repair.**

New ordinary accounting:8prerequisites+2facades=10calls, with8helper intervals.
New finalization:112prefix+2preparation+4negative targets=118calls. Original
diagnostic:32prerequisites+2preparation+4targets=38calls. These are not canonical
coverage increments; record/provider/helper counts are distinct.

Private manager evidence (outside this portable repo):

- Execution report (internal process record).
- Independent outcome acceptance (internal process record).
- Parent acceptance (internal process record).

## Limits and continuation

A rejected consuming facade proves no publication, not state rollback or retryability.
All-three-coherent replacement, broader early-authority/history/result E/S/P and
M1–M3 equivalence remain open. Counts stay2084negative obligations/16coherent groups/
0fully closed cells. No ABI, storage, integration, multi-device, ordinary-runtime
or shipping gate is unlocked. Local checkpoint only; no push.

Next: source-only selection and independent review of one finite remaining proof
obligation, without automatic next-row expansion or replaying accepted tests.
