# Original-history authenticated receive — bounded acceptance

Accepted by parent on 2026-09-20 after independent design, source/privacy/schema,
runner and outcome reviews. Base `a65d4f210285518a81f83071f8ef39a4acce709a`.
B SHA384 `12eecdd708faa42cbedac7898b156ff9761bae66cf456a0be9c834f609e751aacecab842f37e80d24d322d8adffd51fe`.

## Accepted evidence

One 555-line additive test block; production and all old tests remain byte-identical.
For both actual InitiatorOrigin role branches, the same genuine Default-produced
signed Contribution enters independently constructed Default and Sparse-history
receivers. Complete public operands and each lane's full effective history are
checked; only a copied original-history observation is normalized for comparison.
The signed canonical ContributionId collision is distinct from header operation-ID
replay and from the earlier shared producing-result repair.

Both Default receivers complete and preserve history/state. Both Sparse receivers
reject with AuthenticatedStateConflict after one HPKE and two signature-verification
attempts; no successor is published. No failed-state rollback claim is made.
This establishes one original-history-to-authenticated-receiver classification link.

One compile (8.870 s) and one exact test (2.502 s) passed in one released attempt;
no retries/timeouts, both process groups ended. Seven stderr records satisfy the
reviewed schema and 84 success predicates. Observed provider_calls=13 per receive
was not a guessed pass requirement. Parent and independent reviewer verified
19 execution artifacts, eight sources, physical index and 115-input integrity.
Command duration sum is 11.372 s; execution span 11.498 s, not delivery time.

Accounting: four actual receives +22 setup =26 named calls. Setup includes 16 C1/C2
calls source-expanded from four measured pair-helper invocations, independently
backed by 16 wrapper events; four direct CF0 prerequisites and two producer seals
have literal counters. Record, provider and wrapper counts remain distinct.

## Findings and evidence

No pending findings. Prior R1/C1/B1 remain handled. Pre-seal opaque-error Debug-bound
correction and initial source artifact are preserved; no compiler/test was replayed.

Private manager evidence:

- Execution report (internal process record).
- Independent outcome review (internal process record).
- Parent acceptance (internal process record).

## Limits and continuation

Not full S/M3 or E/M1/M2/P equivalence, historical-event occurrence, durability,
multi-device, integration or product acceptance. Canonical counts remain 2084/16,
with no new fully closed cells. No production changes, push or release.
Next source-only assessment targets an actual missing independent-construction
premise; no automatic local-negative/next-row expansion or weaker replacement
for the accepted literal legacy/staged equivalence requirement is authorized.
