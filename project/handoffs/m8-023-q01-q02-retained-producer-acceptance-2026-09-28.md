# Bounded retained Q01/Q02 producer acceptance — 2026-09-28

> C07 historical source note: references below to removed state-machine modules
> identify historical evidence, not live source. Resolve those paths through
> `ref/m8-023-step3-frozen`; see the [tag index](../../docs/frozen-references.md#retired-c07-state-machines).

## Accepted scope

Independently accepts one current-bound retained Q01/Q02 producing prefix over
local checkpoint2ad882de46507974bed8d698f0df0a8d3ed25f5e. The checkpoint contains
17 comparison-preserving test-privacy replacements (14 invitation helper, three
shared ledger) and two insertions: one exact test and two test-only ledger methods.
Complete equality operands, dispatch, once-only evaluation, borrowing, lifetimes,
placement and multiplicity remain intact. Shared callers receive only failure-text
changes, not new regression credit. All40 prior complete REG/SCR blocks, production
prefixes and every unselected segment are unchanged; both full HEAD inverses pass.

QP-PRIV-1 is handled at installed-source/privacy acceptance and actual compilation.
QP-DEP-1 is handled only for the precise bounded producer contract below. No pending
or rejected findings. No production API, wire, RNG, storage or shipping change.

## Sole actual attempt and meaning

- One reviewed preflight and one runner invocation, no repair/retry/replay.
- Compile exit0,7.890070292 seconds.
- Exact test: `bundle6b_invitation_reply::tests::retained_q01_q02_producer_prefix_matches_exactly`.
- Test exit0,1.776945709 seconds command elapsed;0.20 seconds reported by libtest.
- Raw result:1passed,0failed,0ignored,0measured,712filtered out. One added test
  explains the change from the predecessor's712 total to713 registered tests.
- Both commands used nice10 once,300-second limits and strict stop-first-failure.
  Groups17816/17843 freshly absent; no cleanup signals or unlaunched commands.
- All four raw streams independently inspected: compile stdout empty, compile
  stderr expected framing/retained B63136 warning only; test exact ordinary result
  and known Cargo framing only. No panic/fixture output or suppression/allowance.
  Compile has status/integrity gates, not a strict diagnostic parser; personal
  independent raw-stream inspection supplies that acceptance.

One fresh64MiB thread observes empty traces before constructor drainage, invokes
qualification_q01_q02 once, and synchronously joins. Exact2/2 ledger counts, full
seal/open names and residual-wrapper emptiness combine with existing per-call
ordering gates. Both full envelopes compare against retained bytes before peer
opens; complete typed values, commitments, projections and plaintext remain
checked. Genuine Q01 endpoint states feed Q02 and actual returned Q02 states/C2
owners survive all terminal observations. C1 test authorities are reconstructed
from already-compared retained facts; earlier C1 allocations are not claimed moved.
This is not an independent complete-state/owner oracle.

Initial empty and exact27-length final trace, actual successful helper return,
one-pop-per-successful-fill/error propagation and exactly27 supplied entries
establish bounded11/12/4 schedule exhaustion. Final TLS absence alone does not.
The27 lengths,2/2 prefix and nine expanded new assertions are source assertions
attributed through the successful tail, not emitted records or work counters.
Fixed signing/encapsulation callbacks are outside that trace. Thread teardown
is not ordinary-Vec zeroization evidence. No universal zero-work/no-output,
13-counter/seven-custody or durable first-selection credit.

Rows15/16 gain this bounded producer contract only. Rows13/14 retain prior SCR
scope; eight earlier rows retain historical credit without a new run. Eighteen
other caller sites remain deferred. Full32 discharge, ledger new/opened_deferred
and all downstream Q03–Q32 paths are unchanged and not selected. No older suite
was rerun and no automatic per-caller campaign is authorized.

## Evidence and custody

Evidence root E: <private-evidence-root>

- Outcome: post-scripted-c1-c2-q01-q02-retained-producer-outcome-review-20260928/review.md,
  SHA3843cd891c233abd0210e4f0c853829620e5278317ecf3fb0513e2d3e1ec7a6b3e5c45830e326c8b7fcbea0db43ad134c63;
 6063inputs/18outputs/19physical.
- Execution: post-scripted-c1-c2-q01-q02-retained-producer-runner-20260928/execution/report.md,
  SHA3846e8419043331c031e6eb0f1c016dea06525289699e818fd91c66176a3b2a7c088aea0360f8842dfddef5cdc2362f4bad;
 6036inputs/88artifacts/89outputs/90physical across runner root.
- Source/privacy: post-scripted-c1-c2-q01-q02-retained-producer-source-review-20260928/review.md,
  SHA3841935b75b01ad2c91b15fbe44fbe14c5eec7e7b3d74b2e3d58b47156cedf63c8223ef269ebea64d962088b22a2f1afa40.
- Final runner: post-scripted-c1-c2-q01-q02-retained-producer-runner-review-20260928/review.md,
  SHA384c33e4b64cad92b5c0c38a64da46141ef0a45983173518ca7042ca645f53f59b8f0ff667639ce13e1566e69bff77fab32.
- Parent final checks: post-scripted-c1-c2-q01-q02-parent-pre-landing-20260928.json.
- Fresh115-input digest:88ccac47c95bdfe8ef020b0f32012567168bd5a2ef5fa5ad90f20ce0c9207d8dc30527c535e0c30036f050c418ef9130.

Parent authenticated outcome and freshly repeated actual release/source/environment/
contract/full inverse/build digest/indexHEAD/group absence before documentation.
The115 map binds87 present suite/build inputs and28 absent configurations; it is
not hermetic. External registry bytes, complete SDK/toolchain/linker/target closure
are unclaimed. Success does not universally prove provider panic safety or stack
sufficiency.22 historical manifests/17earlier outcomes plus SCR and all six prior
packages remain immutable. Old source pins bind complete saved preimages. Saved
landing document/index preimages preserve pre-landing attestations; deliberate
commit makes their live-document/index/HEAD pins historical, not failed custody.

QP-DES-M1/M2,QP-PARENT-M1,QP-REV-M1/M2,QP-SREV-M1/M2/M3,QP-PREP-M1/M2/M3,
QP-RREV-M1/M2/M3,QP-EXEC-M1 and QP-OREV-M1 reader/classification corrections are
preserved and handled. No source/runner repair or execution replay was needed.
Separate design, installed-source, runner and outcome reviews are complete;
additional model-diversity review optional/skipped, cross-family review remains deferred.

## Checkpoint and next action

Six-file local checkpoint: I/Rcv plus README, board, task and this handoff.
Twenty sibling sources, production bytes and unrelated environment deletion remain
untouched. Nothing pushed or activated. Source-only selection and independent
reconciliation of the next literal mandatory dependency follow; prefer defensible
existing evidence composition before any new test design. Eighteen remaining
caller sites/downstream/donor regressions, full32 chronology, complete equivalence,
full association, durable selection/retry/storage/M8-025, ABI/integration,
multi-device and shipping remain open. Canonical2084/16/0 unchanged.
