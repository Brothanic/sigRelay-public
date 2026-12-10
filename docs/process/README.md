# How agents build sigRelay

The owner sets product direction, decides what privacy guarantees the project
makes, signs off specifications, and authorizes releases. A manager agent turns
that direction into bounded units of work, assigns workers and reviewers, and
advances the merge queue. Each worker implements one unit against an agreed
base. An independent reviewer checks the implementation and records findings
against a specific candidate.

Since November 8, 2026, the development process has required cross-family approval for changes to
the [review-required paths](../../gates/review-paths.txt). The merge tool checks the declared author
and reviewer families against the changed paths and requires an approving note with findings
recorded as none or closed. Reviewers close must-fix findings and record the disposition of other
findings. Changes outside those paths receive manager review, with additional review when warranted.
A missing required approval holds the merge.

## From charter to merge

A charter names the base, scope, expected evidence, and review class. Each
implementation runs in a **lane**, a separate checkout with its own cache and
receipts. Workers return a commit or sealed patch series with test results.
Reviewers number findings so later rounds can show how each one was resolved.
An approval can carry across a clean linear rebase only if the ordered patch IDs and raw file deltas
match and the changes to main touch disjoint paths. Otherwise the changed candidate needs review.

- **Fast** runs prechecks, formatting checks and a fast test set. Some tests are selected by changed paths in lane runs.
- **Full** runs the broader suite, linting, frozen dependency resolution, advisory and license policy checks.
- **Long** runs selected obligations such as decoder fuzzing and PostgreSQL crash recovery. A timeout or recorded debt does not count as a pass.

The merge tool freezes the base, candidate and tree. It runs Full on that tree and either runs the
required Long obligations or validates supplied evidence for that same candidate. A merge train runs
Full and the union of applicable Long obligations at the combined tip and records each member's
review boundary. The tool stores the checked evidence before an atomic ref update conditional on
main still matching the frozen base. The managed queue handles one attempt at a time. Outgoing
commits are scanned before push. Public snapshot publication is a separate, owner-authorized step.
[Gate and merge guide](../gates.md)

### Platform qualification checks

The remote Linux qualification jobs exercise Full and selected Long obligations,
including tests with the pinned PostgreSQL engine. The Windows build probe checks
the MSVC toolchain, locked core and native builds and tests, and unchanged source
and lockfiles. The Windows probe does not cover the Flutter app or device
sessions. Private runner configuration and registration stay in development history.

## Shared capacity and recovery

The development machine uses a slot pool for builds and tests. Ordinary jobs share capacity. A merge
or an eligible timing retry can acquire an exclusive slot. The scheduler gives waiting exclusive
jobs priority after a grace period. Late-November work was normally capped at four concurrent build
lanes. Free-space checks could delay new work, and the manager monitored disk pressure and cleaned
reproducible build caches after preserving receipts.

Recovery starts from a written handoff and durable evidence. The incoming
manager reconciles the active candidate, queue, reviews and running executors,
then resumes within the recorded authority.
The record identifies the approved candidate, pending work and who can authorize continuation.

## What the records show

During November 26–27, nine merge attempts completed successfully over 27.7 hours. The private
activity record counts completed attempts in that window. The queue continued during a manager
interruption using previously authorized retries and restarts.

The examples at the end of this page show a bounded charter, the reviewer’s findings and test counts, and the evidence
recorded for a completed merge.

## What the process caught

### PostgreSQL startup regression

An independent review of PostgreSQL test tooling found that failed starts or interrupted
provisioning could leave artifacts and that cleanup errors could affect later runs.
After those findings were addressed, Full caught a separate startup regression under the merge
supervisor. The wrapper could bypass the pinned-executable check and route a startup through the
wrong path. The candidate failed the focused check three times while the base passed three times.
The worker restored the guard and strengthened the regression test. Independent review cleared the
fix before it returned to the queue.

### Queue replay and health

Replaying a publication candidate onto a newer base restored 32 lines that the scrub was meant to
remove. The manager restored the scrubbed decision log and kept the new amendments. Independent
review found another private link, which was removed before approval. The replay tool now permits
automated decision-log unions only for append-only changes with verified results. A rewrite requires
explicit resolution and review. The replay review identifies candidate `c8328a14`. The
replay guard is recorded in the management tooling history at `f8bc513a`.

The managed merge queue now records a heartbeat every 30 seconds. Its health check reports a missing
runner, stale heartbeat or dead launcher for an active claim. It surfaced a stopped runner after the
PostgreSQL change was refused for missing size-limit explanations. The manager recorded the
explanations and retried the candidate. Checks still determine whether it can advance.

### Dependency advisory

On November 29, 2026, the dependency gate flagged an advisory for the locked curve25519-dalek
dependency. The queue paused. An independent reviewer checked the upstream update, and the team
moved all three Rust lockfiles to the patched 5.1.0 release. The change merged the following
morning, about six and a half hours after the gate refusal. The advisory concerns the AVX-512
backend. The response was a dependency update checked by the project’s normal merge gates. [RustSec
advisory RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) · [Dependency
notices and lockfiles](../../THIRD_PARTY_NOTICES.md)

### Signed pre-release format decision

A11 records a pre-release compatibility decision. Incompatible development formats receive a new
version and require an explicit reset of incompatible state. The client must preserve unreadable
state until the user chooses to reset it. The operator must explicitly reset an incompatible test
relay database. This rule expires at first release. The existing receive rules still allow a
compatible app update to recover supported messages that were saved because the earlier app could
not read their format. The owner decided A11 on November 29, 2026, and it counts as signed under the owner's standing rule after cross-family approval. The amendment specifies behavior
for implementation. See [Development formats before the first
release](../../spec/v2-summary.md#development-formats-before-the-first-release).

## Examples

The charter and review are from CLIENT-FIX-1. The merge record is from the
nearby CURSOR-FIX change and shows the evidence attached to a completed merge.
The commit IDs in the excerpts identify development records outside this snapshot.

- [Lane charter](examples/client-fix-1-charter.md)
- [Cross-family review and findings](examples/client-fix-1-review.md)
- [Completed merge record](examples/cursor-fix-merge-record.json)
- [Lessons from a week on a shared machine](examples/lessons-2026-11-week.md)
