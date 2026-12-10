# Reply-result ID: bounded existing-evidence discharge — 2026-09-28

## Accepted relation

For the independently prescribed typed ClientSubmissionId [0x66;32], the
same-call input reservation ID equals the complete returned result's ID member
and the retained completed owner's ID. Scope is the prescribed Sparse history,
responder-P1 C2 seal and initiator-P0 C2 open before CF0. Each uses its own
reservation allocation; the two accepted evidence packages are not the same
physical runtime pair or proof of shared durable intent.

Authority A is the accepted
[Bundle7 addendum](m8-023-bundle7-authority-carrier-rehydration-closure-2026-09-04.md).
A1076–1088 requires both producers to consume the nominal reservation and return
the unchanged typed ID; A1205–1221 names their result/stage types. This discharges
only the selected unchanged-return portion of A1616–1619. A1090–1099 keeps the ID
local and opaque, not a wire field or remote authenticated claim.

## Why no new test is needed

- Independent pre-call declarations fix reservation IDs62/63/64/66/65 and
  deadline9000. The constructor stores the supplied members unchanged; the
  expected66 is not derived from a target owner, snapshot or result.
- Accepted SRV1 R1 consumes the actual successful Sparse seal result and asserts
  its returned ID is66 before invoking the observer. The observer checks the
  same AtP1 owner's retained ID against independently declared66. Authenticated
  setup/baseline markers and successful completion establish that these source
  assertions ran; no newly emitted ID field or counter is invented.
- Accepted GNAC's positive branch uses Sparse history, not its Default donor.
  The actual open Completed result is consumed and its ID checked against66.
  Its AtP0 owner's retained ID is checked in the same successful phase.
  Authenticated c2open Completed/output=true and positive helper=Ok receipts
  support the reached assertions; panic paths cannot be silently accepted.
- Production seal/open each destructure their actual input reservation, copy
  the typed ID bytes for the result and move the original into the corresponding
  completed-owner facts. Completed stores/returns that typed result unchanged.
  This is direct typed transport, not a hash-injectivity argument or equality
  of two target-derived fields without an independent expectation.

Relevant current invitation source: reservation5967–5976, seal2874–2883 and
3204–3239, open3403–3458, retained-ID1052–1055/1085–1088, SRV1 seal27538–27553,
GNAC positive open27185–27226 and retained assertion14026–14038. Lifecycle
Completed transport is54–91. Line references describe accepted91c875a sources,
whose bytes remain unchanged by this documentation-only checkpoint.

## Review and custody

Independent verdict: DISCHARGE_EXISTING_EVIDENCE. Parent authenticated
5,077 inputs and five outputs, current22 sources/four documents/physical index/
HEAD91c875abc8fd5190ea3a0a20a5d0014a2b2cd08e, and directly reconciled literal
authority, typed source transport and raw positive receipts. No pending or
rejected findings. Reviewer read-range/path corrections RRID-READ-1/2 and prior
SRV1 findings are preserved and handled, without execution replay.

Evidence root:
 <private-evidence-root>

- Review: post-srv1-reply-result-identity-dependency-review-20260928/review.md
  SHA38413dcd69f2bf61c2828836a6090293cece90b3ea94a53a5164c743b9364bccd2a15c0cdf1eb38d8c8e58748ea280dcb3f.
- Recommendation: next-core-obligation-post-srv1-20260928/recommendation.md
  SHA384ff2014b9d556ab6e5f6951986a39456a427d80e5e7211a0891ebb051cb8f32da6e3108457ba5efcd09fcab639d6d52ee.
- Parent custody: post-srv1-reply-result-identity-parent-pre-landing-20260928.json.
- Preserved packages: original SRV1 failure52/53/54; SRV1 R1 and GNAC63/64/65
  artifacts/sealed outputs/physical files, respectively. Prior document/index/
  HEAD pins remain historical after deliberate documentary landing.

Only README, board, live task and this handoff change. No source modifications,
new compilation/tests/provider calls, runner replay or mutation-inventory
credit. Unrelated environment-file deletion untouched; no push.

## Explicit remaining scope

Full six-member reservation association, changed/cross-intent reuse rejection,
arbitrary IDs/roles/history cells, complete-result identity beyond this ID,
prior-reservation mismatch protection, persistence/crash recovery, M8-025,
full equivalence, integration/multi-device/shipping and ABI/manifest activation
remain open. Existing SRV1 remains a borrowed-validator result with work not
measured; no new consuming-negative/no-output/counter/seven-custody-group credit.
Canonical2084/16/0 is unchanged.

Next is separate source-only selection of the next literal unmet obligation,
then independent dependency review—not automatic execution.
See the [live task](../tasks/m8-023-implement-native-v2-application-suite-runtime.md).
