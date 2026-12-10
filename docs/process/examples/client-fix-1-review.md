# CLIENT-FIX-1 cross-family review

This excerpt summarizes the November 2026 CLIENT-FIX-1 round-two independent cross-family review.

**Candidate:** `a98387b63ab3bede1b4c8a0290ba07a857e9fbd5`.
**Base:** `9bc4d07504571a2db5511c1b4c68652ff80eacdc`.
**Verdict:** Approve, findings closed.

| Finding | Closure |
|---|---|
| CF1-OPUS-01 | Only transient Fetch failures back off. An authentication-ending refusal stops polling. Tests pin the backoff schedule and reset, and a reviewer probe confirmed polling stopped after the refusal. |
| CF1-OPUS-02 | Retry retains whether the initial save was unconfirmed. A regression checks that a retry resolving as unsent leaves the draft available. |
| CF1-OPUS-03 | Pending cleanup is tracked per admission. A regression confirms a second failed cleanup preserves the first receipt and both sends are emitted only once. |
| CF1-OPUS-04 | The ABI header now describes the bit as marking a pending result with an ID for Retry. |
| CF1-OPUS-05 | The reviewer accepted deferring exact-tip gate evidence to the merge. This was a process finding. |

On the candidate, 39 focused Flutter tests and all 91 tests in the full Flutter suite passed. The 91
include two reviewer probes. The same focused tests against the base gave 27 passes and 12 failures.
Flutter analysis passed. The reviewer used native results supplied by the lane. The merge gate was
responsible for Full coverage of the candidate.
