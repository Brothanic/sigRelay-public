# Gates

The machine-checked rules of the development process (r4). Config lives in `gates/`;
code in `scripts/`. All of it is a review path (`gates/review-paths.txt`).

## Tiers (`scripts/check`)

| Tier | Checks |
|---|---|
| `--fast` | gitleaks tree and staged scans, path policy, size/`cfg(test)`/record ratchet and baseline transition, known-failures file, lockfile classification and preflight, pure-crate dependency bans, Rust pins, Go/Flutter/Dart pins when used, `ci:toolchain-pins`, rustfmt, fast tests |
| `--full` | fast + frozen lockfile resolution, clippy, cargo deny, osv-scanner (coverage per lockfile), full tests |
| `--long` | long test items; a quarantined failure is `debt`, never a pass |

Every executed test item needs at least one passing test in Fast, Full and Long.
This also applies when verifying stored evidence. Skips, expected failures and
quarantined failures do not count as passes.

An unprefixed Cargo suite header always starts a new suite, and each suite
allows one result summary. Test output that prints a Cargo suite header or a
result summary in the runner's format can cause the run to be refused. Prefix
the printed text so the parser can distinguish it from the runner's output.

`--staged` (pre-commit) checks the index; `--outgoing RANGE` (pre-push) scans commits.
Logs go to `target/gates/logs/` (ignored). Each invocation reserves its own report
folder and JSON path. Use a fresh path with `--log`. The JSON record carries structured outcomes only
(source identity, wall times, hardware, cache, concurrency, tool versions, config
SHA-384s) and a `raw/` folder of tool output that is never printed. A change of source
inputs during any check fails the run.

Fast items with `paths` match configured prefixes against the union of paths
changed from the merge base to HEAD, from HEAD to the index, and from the index
to the worktree, plus untracked, non-ignored paths.
Machinery uses `scripts/`, `gates/`, `tools/`, and `.github/workflows/`, plus the
inputs of the `test-vectors/v2_dev_2` checks it runs (the corpus, `spec/v2.md`,
`docs/regression-catalogue.json`).
`SIGRELAY_CHECK_BASE`, when set, is an exclusive local/CI override: a missing
commit runs all conditional items rather than falling back. Otherwise local
`main` is tried before `origin/main`. Committing directly on local `main` can
make the delta empty and skip machinery; use a work branch for per-change feedback.
Missing comparison history and explicit `--only` requests run unconditionally.
The matcher is shared with Long obligations. Full always runs every machinery
item, including scheduled and dispatched Full workflows. The four items keep the
same triggers and 300 s watchdog. `machinery-merge` runs the merge workflow
fixtures, `machinery-merge-train` runs the train fixtures, and
`machinery-integration` runs the process, ratchet, formatter, scanner and vector
registry fixtures. `machinery` runs the required vector checks and the remaining
modules, including newly discovered modules. All four record the original
`machinery::` test identities. The runner uses up to three isolated processes
and emits sorted module output with one reconciled unittest summary. Unmatched
selectors and worker crashes fail the item.

The primary `machinery` item overlaps the product sequence. The other three
machinery items run serially in that sequence to bound concurrent workers.
Each overlap uses a supervised Python intermediary with its existing deadline
and process-group cleanup. Results are reconciled in configuration order,
including duplicate identities and failures, and preserve intermediary raw-log
hashes. The Fast measurement item (`prototype-measure`) runs alone after the
other Fast items finish. It reached its 420 s watchdog in 19 of 103 recorded
Fasts when it ran with the relay tests.
Fast measurement fixtures use temporary per-test state and fake tool executables;
the native and PostgreSQL measurement builds/smokes remain excluded from Fast.
Full overlaps machinery, Go vectors and pure fixtures only on unscaled hosts
with at least eight available CPUs (Linux affinity, otherwise host CPU count).
Scaled hosts and smaller hosts run every Full item serially, including the
integration pair. Full relay profiles stay serial and use at most four libtest
threads, capped by available CPUs and any lower RUST_TEST_THREADS setting. Cargo
builds retain the lane's two-job limit. The four-thread policy is a conservative
cluster budget (six owned segments measured); the Mac's SysV segment limit was
raised from 32 to 256 on 2026-11-16. This is not a claim that 32 remains its limit.
On eligible hosts the adjacent integration pair runs after
`prototype-measure-builds`; NativeSession's `--lib` preparation cannot replace
prebuilt executables. Both items own their cluster/socket/temporary state.
Long stays serial. Diagnostic Long runs every selected item. Merge Long evaluates
each result before starting the next item and stops on the first blocking finding.
The check record retains that item's raw output, the failed item ID and the
`unstarted` IDs, plus the normal final source validation. Per-item collection
continues to use the configured command, including Cargo's `--no-fail-fast`.
Results retain configured order; overlapping durations need
not sum to tier wall time.

Fast retains pure measurement fixtures; native loopback and real PostgreSQL/TLS
smokes run in Full. Relay Fast runs both profiles serially, with one Cargo
build job and at most four libtest threads per item. Each profile has four
items with 600 s watchdogs. `relay-*-fast-rounds` runs the round cases
except `rounds::move_recovery`, which runs in Full. `relay-*-fast-gate`
runs the gate engine and failure cases. `relay-*-fast-xids` runs XID and
regression cases, including `control_regressions` and the library tests that
match the XID filter. `relay-*-fast-workspace` runs the remaining workspace
tests, including PostgreSQL TLS conformance, residual support and bin unit
tests. The filters and complementary skips cover the same workspace targets
and test identities in each profile. The shared Fast exclusions still apply,
including the real-time case
`control_regressions::expired_attached_permit_refuses_controls_without_mutation`.
In Full each relay test runs in exactly one item per profile. The
workspace items' module skips (`xids::`, `rounds::`, ...) are substrings meant
for the conformance binary, so `relay-default-full-lib` and `relay-proto-full-lib`
run the PostgreSQL library tests those skips also match (today the two
`maintenance::xids` estimate tests, audit4 E4-opus-01); their filters are the
workspace items' skip lists. `capacity_engine::` runs in its own
`relay-*-full-capacity` items, split from `relay-*-full-maint` (MAINT-SPLIT,
measured: the unsplit items took 589.6 s / 501.4 s of their 600 s). The
capacity items are bound by one test of about 478 s / 397 s; the -maint
items then simulated at about 54% / 53%. `scripts/tests/fixtures/maint-durations.json`
holds the measured per-test durations behind that budget pin. MAINT-MARGIN-2
split each `relay-*-full-maint` item again after the MD4 qualification Full
ran them in 503-527 s and then hit the watchdog: `relay-*-full-maint` keeps
`rounds::`, `xids::`, `gate_engine::` and `gate_failures::`, and
`relay-*-full-maint-recovery` runs `regressions::` and the rest of `recovery::`,
skipping the first item's filters on top of the shared skips so each test runs
in exactly one of the two. Both skip `recovery::failure::` and
`recovery::process::`: the dedicated C8 recovery matrix items
`relay-*-full-failure*` and `relay-*-full-crash*` run those failure and crash
cases. On the durations reconstructed from those logs
(`maint-durations-md4.json`: estimates from the completion order and wall,
not measurements) the four items simulate at 40-47%; a `--report-time`
measurement of the split items should replace them. Full partitions
measurement discovery into `prototype-measure-pure` (all pure fixtures,
including U10), `prototype-measure-session` (NativeSession), and
`prototype-measure-full` (NativeSmokeTests and the real PostgreSQL/TLS smoke).
Item duration trend break: before GATE-PARALLEL, `prototype-measure-full` meant
all 165 measurement tests; afterward it means only the five smoke/PostgreSQL
tests. Its old ~430 s and new ~233 s durations are not a same-scope speedup.
Compare the whole Full tier or the union of all three partitions. The item id
is retained for existing invocation links; per-test identities do not change.

For timing-bound Fast failures eligible for an exclusive rerun, sibling items
from one original item may share a grant with repeated selectors, for example
`scripts/check --fast --only relay-proto-fast-workspace --only relay-proto-fast-rounds`.
Use one exclusive rerun per original item. The four machinery items form one
group. Default and PROTO relay items form their own groups.

All retain `identity_prefix = "prototype-measure"`. The registry test proves
that every discovered test occurs in exactly one partition; include/exclude
selectors matching no tests are refused and selectors are recorded configuration.

The build item retains its 120 s bound and compiles the native sender, session
edge/peer and session test harness, and PostgreSQL measurement host, retaining
the session targets' strict Clippy commands. An empty-target cold build took
38.707 s on the macOS development host (two Cargo jobs). Exclusive calibration on 2026-11-16
measured 152.58 s pure, 49.71 s NativeSession and 233.12 s smoke/PostgreSQL. Their
bounds are 540/600/480 s, respectively. The session item retains the original
600 s outer window (1500 s at scale 2.5), allowing preparation and both in-test
300 s session deadlines without changing the documented remote-lane exception into an
item timeout. Its cleanup grace is 60 s, covering the cargo TERM/KILL waits
(10+5 s) and PostgreSQL stop (30 s plus a 2 s listener probe). An overlapping
session intermediary receives that full grace; its parent allows twice that
for cancellation, and the intermediary wait includes cleanup time. The pure bound also covers the identical
Fast fixture set measured at 353.02 s under shared-slot contention; every bound
is at least 1.4 times the observed time. Direct invocation of integration tests
requires running the build item first:
`python3 -B -m unittest discover -v -s scripts/measure_builds`.

The in-process fake accepts only explicitly reviewed state/parsing fault names; new
faults require review or the real subprocess transport. The fake USB parsing/state
matrix executes the same task-owned adb program
in-process, retaining every guard and fresh per-call namespace/state-file update.
The complete network lifecycle, remote shell/exec-out status, install timeout/idle,
launch deadline and signal tests retain real subprocesses; edge/peer pipe protocols
remain subprocess-backed throughout. Test fixtures set cleanup retry pacing to zero;
production cleanup timing is unchanged. Transport parity tests compare bytes,
exit outcomes, state and output-bound refusal. `scripts/merge` still requires Full;
no tests are removed before merge. The warm Fast target remains 120 seconds;
`clean` and Full merge requirements are unchanged. Path-skipped IDs and their
changed-path skip reason are recorded in `tests:fast` details; health accepts
only the exact conditional skip set justified by that reason.

Budget remediation (process §4, FT-N1): the warm baseline machinery alone took
40.6 seconds across three workers. Its slowest modules were merge-flow (21.3 s),
ratchet end-to-end (19.3 s), process supervision (15.6 s), and merge-rebase
(13.2 s). Splitting modules can reduce worker tails but cannot remove their total
work; immutable profile-vector build fixtures cost only 1.25 s in this profile.
Fast overlaps the primary machinery item with the product sequence. Measure both warm
Fast paths with two Cargo jobs, three runs each, and retain per-item timing and
all failed/cold runs separately. The target remains 120 s. A budget miss still
needs remediation before claiming `clean` and never waives Full or triggered Long.

Tests come from `gates/tiers.toml`; results are reconciled with every suite summary. A
non-zero exit passes only when it is the runner's test-failure status (cargo 101,
unittest 1), each failure is a valid `known-failures.toml` entry and no build or harness
error occurred. Signals, 127, 137 and other statuses always fail.

The registry must hold `[[test]]` tables and nothing else: an empty registry, a
renamed header or another top-level key is refused when the working tree or a merge
candidate is loaded (audit6 F6-gpt-01), since it would otherwise pass every tier with
zero tests and no Long obligation. An unrestricted Fast or Full also fails before
running when a required vector item (`machinery`; in Full also
`network-build-boundaries`) is missing or has a different start. In the product tree (any of `spec/v2.md`,
`core/Cargo.toml`, `relay/Cargo.toml` present) this holds even if the start
directory is gone; synthetic repositories in the machinery tests are checked only
when the start exists. `scripts/health` applies the same check to the registry its
stored records are judged against. `--only` selections and Fast path skips are
unchanged.

Machinery reproduces each independent vector set through its read-only `--check`
mode. For `test-vectors/v2_dev_2` this includes `kdf.py --check`,
`hpke_aad.py --check` for the HPKE header-AAD vectors, and
`check_coverage.py --check` for the SHA-384 manifest, rule citations against
`spec/v2.md` and the regression mapping (V2-VEC-001/004). A machinery test requires every tracked Python file
outside `scripts/` that has a `--check` mode to be run by a test method that a
Full-selected Python item discovers and selects (the runner's discovery and
include/exclude rules; the method names the path as a string constant), and that
test must be one the gate requires (`testsrun.REQUIRED`): whenever its item runs,
a required check that is skipped, absent or failing fails the item, even with a
known-failure entry. Stored Fast, Full and Long records are judged by the same rule
(`longev.run_problems`, used by `scripts/health` and merge), so a recorded pass
with a required check skipped or missing is not evidence.

The Android development app in `app/flutter` requires the Flutter SDK and its
bundled Dart version pinned in `gates/toolchains.toml`. Both CI gate jobs verify
the SDK archive’s SHA-256 before installation. Fast and Full check the SDK pins
and run the Flutter app test item.

Go modules require the exact Go version in `gates/toolchains.toml`; Fast/Full check it with `GOTOOLCHAIN=local`, and both CI jobs install the official go.dev archive after verifying its pinned SHA-256.

CI pins must match the canonical Go version/checksum in `gates/toolchains.toml` and Rust version in `rust-toolchain.toml`; an explicit GOROOT must contain the pinned Go release, and both environment-record and drift-record Go probes use `GOTOOLCHAIN=local`.
The pin check accepts the reviewed literal Go download/checksum commands only;
changes to their shell format require updating the check. Shell assignments to
pinned names are refused. The pin checker allows the workflow’s literal
`PUB_CACHE` write to `GITHUB_ENV` and refuses other writes through that channel.

Frozen dependency copies are removed on success, failure and exceptions, and cleanup errors fail the check.

The existing private CI artifacts include each `check-<tier>.json` record and its companion `check-<tier>.d/` raw logs and reports.

## Subprocess deadlines

Common subprocesses default to a finite 300-second timeout; explicit bounds must
be finite and positive. Version probes use 30 seconds and record
`unavailable (timeout)` on expiry, which fails the gate. Merge's tier subprocesses
have an explicit 43,200-second (12-hour) ceiling. Timeouts fail; these bounds do
not turn timed-out work into passing evidence. Per-file formatter limits remain
as described below.

## Rust formatting

`rust:fmt` checks every tracked `.rs` under the active Cargo workspaces, including
excluded vendored crates, separately on stdin (`rustfmt --check --edition ...`).
Cargo metadata supplies each owning crate's edition; the owning-manifest search
stops at the workspace and requires a tracked manifest. The gate selects the
nearest `.rustfmt.toml`/`rustfmt.toml` within the project (hidden name first),
validates it with the
gates' strict TOML subset, and passes an exact snapshot with `--config-path`.
Unsupported/malformed configs and the `disable_all_formatting` or `ignore` keys
are errors (even if false/empty). Without a project config, an explicit empty
config prevents fallback to user/global settings. Each checked file records the
selected project `config_path` (null for defaults) and `config_sha384` of the
executed bytes. All `*rustfmt.toml` paths require cross-family review.

Stdin does not follow out-of-line modules. The check is sequential, defaults to
2 GiB and 60 seconds per file, and samples memory every 50 ms without spawning a
memory-reader process. macOS uses `proc_pid_rusage(RUSAGE_INFO_V2)` and the maximum
of `ri_resident_size` and `ri_phys_footprint` (including compressed/swapped pages);
Linux uses `/proc/<pid>/status` `VmRSS + VmSwap`. Invalid readings fail closed. An absent reading allows at most one 50 ms
sampling interval (bounded by the remaining file timeout) to confirm child exit:
Linux can remove an exiting task's memory fields before its exit is waitable.
If exit is not confirmed within that interval, the gate kills the child and fails;
it never resumes monitoring a live child after an absent reading. The historical `peak_rss_kib` field now records this larger memory metric.
It measures only the direct child, not a sum of descendants; fast files may have
only the initial sample, and peaks can be missed/overshoot between polls.
There is no overall deadline: the worst case is the per-file timeout times the
number of checked files, plus discovery/recording overhead.

The formatter owns a separate child session/process group. Watchdog cleanup kills
and reaps that group. SIGTERM/SIGHUP/SIGINT sent to the gate trigger cleanup and
terminate the gate; common subprocess cleanup sends TERM before bounded KILL
and reaping. Nested common runners inherit half their parent's cleanup grace
(default outer grace: 3 seconds), leaving time for inner KILL escalation.
On the normal completion path, Python communicate reaps the leader before the
final descendant group signal. A small process-group-ID reuse race remains on
platforms without portable non-reaping child waits; this is a documented limit
of this runner. Terminating wrappers must first send catchable TERM or INT and allow
cleanup to finish before any forced kill. SIGKILL of the gate (or its group)
cannot run cleanup or clean up children in separate sessions.

Only exit 0 with completely empty output passes. Recognized diffs fail even on
exit 0; other output is an error. Signals, timeouts, excess memory and missing
tools fail closed. Structured results name each file and record its outcome,
sampled peak memory, exit code and duration. Raw output is capped at 1 MiB per
file and is never printed.

`gates/fmt-debt.toml` is empty by default. A reviewed `[[file]]` exception requires
`path`, exact lowercase `sha384`, `expires` (today through at most 30 days ahead)
and a nonempty `reason`. Valid entries are skipped and reported as **debt**, never
passes. Expired entries, changed bytes, missing/untracked/out-of-scope files or
malformed entries fail the gate before any formatting. Frozen files receive no
implicit exception.

## Rules beyond the tiers

- **Ratchet.** `gates/size-baseline.json` was initialized once; its SHA-384 is the
  checkpoint in `gates/lifecycle.toml`. Merge anchors it to main's checkpoint or the
  first commit of `main..candidate` that sets one; every later commit must keep it.
  Against HEAD (check) and the anchor (merge) the baseline may only lose entries or
  lower values. Functions are measured for Rust, Python, Dart, TS/JS, Go, Swift, Kotlin
  and Java. Every brace block is measured unless it is positively a container, a type
  literal or a control block inside a measured span (literals count). A skipped block
  still reports its own uncovered lines as `<qualname>::<body>` (the net), so a wrong
  classification cannot hide a long body. A control statement directly in a class body,
  a file that does not parse, or a `return` outside every span is a hard `unmeasured:`
  finding; shell, PowerShell and C-family files are reported as unmeasured.
- **Lifecycle.** `gates/lifecycle.toml` holds the milestone (opening and clean
  checkpoints, baseline scope at close), the empty list of tests allowed impact `unknown`, and the
  §4 budgets. After `clean` is set, any baseline or known-failure entry blocks a merge,
  and merge also runs `--fast` and enforces both budgets.
- **Path policy.** `gates/path-policy.toml` refuses `.env*`, binaries, build outputs and
  `.bin` evidence outside `test-vectors/`; existing ones are listed in
  `gates/path-debt.txt` (exact paths, shrink only, empty before the first cleaned-tree
  merge and at milestone close). Tree and staged path checks also refuse files with
  common archive names or headers unless the exact path and SHA-384 are reviewed in
  `gates/path-policy.toml`. The archived upstream ML-DSA crate has a pinned entry.
- **Secrets.** Project allowlists in `.gitleaks.toml` bind each exact path and escaped
  value to one rule. The upstream Bedrock definition has one exception for its whole
  definition line in that file. The scanner pins the header and v8.30.1 rules by
  SHA-384 and accepts only project allowlist blocks after them. The upstream
  global allowlist is excluded, including its path exclusions, value patterns and stopwords.
  Files with more than 8 reviewed values, and upstream
  seed fixtures, clear only with the bytes pinned in `gates/secret-fixtures.toml`.
  Inline gitleaks exemptions are disabled. A source-root `.gitleaksignore` is refused,
  including when Git ignores it. Other Git-ignored local files are excluded from tree scans.
  Tree and staged scans write the selected bytes and original paths into a private
  parentless Git commit for each scan. Staged uses complete changed blobs from the
  index, and snapshot creation applies no checkout filters. Git-mode scans force
  text diffs, so file extensions and content-type heuristics cannot skip a file.
  Fixture exemptions are checked against the scanned bytes. The gate verifies the
  outgoing revision set first and refuses Git-mode scanner diagnostics.
- **Pure dependencies (V2-CRATE-002).** Fast and Full use Cargo's offline,
  no-deps metadata in `scripts/lib/purity.py` as the crate-scoped ban equivalent
  to cargo-deny: `wire` has no normal/build dependencies and `protocol` may
  depend only on the local workspace `wire`. This closed graph rejects every
  other package (crypto, IO or otherwise), including aliases, optional edges,
  build dependencies and non-host target edges. Dev-dependencies are excluded.
  `scripts/tests/test_purity.py` includes failing crypto/IO manifests and verifies
  that an external package cannot masquerade as the allowed local wire crate.
- **Dependencies.** Frozen resolution per ecosystem in disposable copies with empty
  caches (`cargo --locked`, `npm ci --ignore-scripts`, `pub get --enforce-lockfile`,
  `go mod download/verify` and `go list -mod=readonly`). A missing tool or network fails;
  so does any change to a copied manifest or lockfile, even with exit 0. The Android
  Gradle verification metadata is bound to a SHA-384 in `gates/toolchains.toml` and
  requires cross-family review. It records accepted artifact checksums and is separate
  from the resolved lockfiles used by the drift and OSV checks.

## Merge (`scripts/merge <branch> --review NOTE...`)

Requires an existing evidence store outside the repository. The default is a sibling
`sigRelay-evidence` directory. For `main`, the base and candidate pin the same
store. Resolve a relative pin from Git's primary checkout so linked worktrees
share the destination. A bare repository needs an absolute pin. See
[local configuration](local-configuration.md). The merge also refuses while
`main` is checked out anywhere.
Freezes candidate, tree and main; applies the lifecycle rules against main; runs
`--full` and the required Long obligations of the candidate's own `tiers.toml` (or
validates `--long-evidence LOG`, which needs its complete `LOG.d` folder) in a temporary
worktree, then rechecks it. Every record is read once with its folder; referenced raw
logs and reports must be present with matching SHA-384. The Full roster retains
every Full selection and test definition from the frozen predecessor, including
Fast items configured to run in Full. Compare the candidate registry before
gating and verify that the passing Full record covers the frozen candidate's
complete roster. A train applies the registry check at every member boundary.
Long selection uses both the accepted and candidate registries. A required accepted item must still be a
binding Long item and retain its test selection. Merge Long stops after the first
failure or quarantined failure and records the remaining selected IDs as
`unstarted`. Each passing Long run must show the
derived command and cwd, typed outcomes, results that reconcile with the counts, and a
raw log that reproduces them. Merge verifies the notes, stores those same bytes (records,
raw logs, reports, exact note bytes) after a secret scan, hashed, fsynced and renamed
atomically. Before it runs the tiers, merge preflights paths and modes and scans
the frozen `main..candidate` history with gitleaks, including side history and
merge-parent deltas. The push hook still performs its outgoing check. One
`git update-ref --stdin` transaction then moves main from the recorded commit. A review
note is a file under `reviews/` (not part of the candidate):

    candidate: <40-hex commit>      base: <40-hex main commit>
    reviewer: <name>                reviewer_family: claude|gpt|human
    author_family: claude|gpt|human verdict: approve|reject
    findings: none|closed|open      soft_limit: <path> <item>: <reason>  (repeatable)

Each header field occupies its own line. The first blank line ends the
header. Unknown fields are refused. Keep the header's disposition current if
findings reopen and supply the current note for the assignment.
Use the full function name from the crossing, including its qualification and any
duplicate suffix. For a file-length crossing, use `file` as the item. Each entry
requires a nonempty reason.
`candidate` names the approved commit and `base` the main commit it was reviewed
against. Exact-candidate notes still require the current main as base.

When the candidate differs, approval carries only across a verified clean rebase:
the approved and rebased series must be nonempty and linear, with identical
`git patch-id --verbatim` values commit by commit in order, plus identical
raw file deltas (modes, full blob IDs, status and paths) from
`git diff-tree -r --raw --no-abbrev --no-renames --ignore-submodules=none`.
Raw lines are sorted within each commit so diff file ordering does not matter.
Empty commits, merges,
squashes and reordering require a delta review. The approved base must be an
ancestor of main and of the approved commit, main must be an ancestor of the
candidate, and the approved series must share no commits beyond its base with
main or the candidate. Every path touched by commits moving main must be disjoint
from both series, including reverted changes and both sides of renames. A failed
check refuses with a delta-review reason; there is no override. Verbatim patch IDs
preserve whitespace while ignoring commit metadata and diff file order. The raw
delta comparison additionally proves identical resulting file contents and modes
for each commit. Non-UTF-8 diff text refuses with a delta-review reason.
Submodule changes are included regardless of local ignore configuration.

The merge record retains all existing fields and adds `review.carried_approvals`:
for each carried note, its path, approved commit/base, actual candidate, all three
check results (`same_patch_ids`, `same_raw_diffs`, `disjoint_base_movement`), both
ordered patch-id lists, both ordered per-commit raw-delta lists
(`approved_raw_diffs`, `candidate_raw_diffs`) and `overlapping_paths` (empty).
Original note bytes are stored unchanged.
Full and all required Long obligations still run on the actual candidate.

A change touching a review path needs an approving note from another family.

### Frozen gate policy

The 2026-12-02 transition defines the record boundary at the first commit with
`gates/evidence-policy.json`. New records name its version and SHA-384, and
the validator reads the policy from the frozen Git inputs. The candidate must
keep the predecessor's steps and required test identities. For pre-versioned
records, the validator recognizes exact legacy producer blobs. Each adapter
requires the plan and identities in force for those blobs, including publication
scrub and the store-root vector check from their respective introductions.
An unrecognized producer needs a reviewed adapter or a fresh run on the new
policy. Historical receipts keep their original provenance.

New records also report the resolved comparison base. Merge requires that
base for Fast and Full. A legacy Full receipt may omit it when its complete
roster ran. A legacy Fast receipt with conditional skips must reconcile them
against the frozen base-to-candidate diff. All tiers must account for every
phase and report no source drift.

On dev admission and promotion, predecessor Fast, Full and Long obligations
must retain their selection and trigger coverage. Admission checks both the
dev predecessor and the frozen main-to-candidate range before any gate runs.
Two transitions may each preserve coverage on their own edge, yet still require
promoting the first boundary before dev can admit the second. An independently
reviewed registry transition may name
successors in `registry_transition.items` and pin both registries by SHA-384
in `base_sha384` and `candidate_sha384`. The driver checks that the successors
retain the runner, target, profile, exclusions, trigger coverage and identity
namespace and that their inclusion lists cover the predecessor. An unrestricted
selection needs an unrestricted successor.

During the pilot, send test-list changes that dev refuses directly to main
after promoting outstanding dev work. Direct main uses the reviewed candidate
catalog for Fast, Full and Long, as the pre-pilot main driver did. Each declared
author family still needs an independent approving reviewer for protected
changes such as edits under `gates/`. The gates still verify the frozen policy's
required steps and passing identities, and the evidence for the tests that ran.
A train uses its member boundaries and final catalog to select Long. A catalog
edit that replaces or changes existing items must merge alone.

When a merge refuses or errors after running checks, it keeps the check JSON and
raw `.d` folders under the caller's `target/gates/refused/<unique-attempt>/` and
prints that path before removing the temporary worktree. These local diagnostics
are unvalidated and are not accepted merge evidence. Retention failure is reported
without changing the primary exit code or preventing worktree cleanup.

### Integrating on local dev and promoting to main

Start live dev operations through the activated workspace queue. Protocol 3
requires the queue's checked grant and inherited workflow lock through the ref
transaction. The following product commands describe the interface used by the
launcher. Admission runs from a clean `manager/tracking-dev` checkout at the
pinned dev base, with both target branches unheld. Seed local dev with an explicit reflog. Set
`gc.refs/heads/dev.reflogExpire=never` and
`gc.refs/heads/dev.reflogExpireUnreachable=never` in the repository configuration
for the pilot. Preserve the pinned admission store across recovery.

    scripts/merge --integrate-dev BRANCH --expect-dev BASE --expect-candidate SHA --review NOTE

The candidate must be an exact, linear continuation of that base. Review includes
the dev predecessor's path rules and can use the existing approval-carry proof.
Fast and Full run on the pinned candidate, with Fast path selection against the
frozen dev base. Admission records the required Long IDs and their touched-path
provenance with `obligation_state: deferred` (or `none` for an empty selection).
The candidate branch and main are verified when the transaction updates local
`refs/heads/dev`. Ordinary merge and train routes refuse updates to dev.
Direct main merges and trains refuse work that shares unpromoted ancestry with
the local dev ref, its retained reflog or a checkpoint-backed admission folder
in the main-pinned ledger, including when a lane uses a different branch name.
Their transactions verify the frozen dev ref or its absence. Each admission transaction keeps a
local checkpoint under `refs/sigrelay/dev-admissions/` with its exact receipt
ID, digest and commit. Preserve these refs and their evidence when backing up
or restoring the checkout. Main refuses when a checkpoint-backed admission
folder is missing or its receipt fails to match the checkpoint. The workspace
holds direct-main intake while dev is ahead.

Run promotion from a clean `manager/tracking-main` checkout at the frozen main pin.

    scripts/merge --promote-dev --expect-main BASE --expect-dev SHA --promotion-date YYYY-MM-DD \
        --expect-dev-tip LIVE_SHA --admission /path/to/merges/RECORD-ID/merge-record.json --review NOTE

`--expect-dev` names the admission boundary to promote. It may be the live
dev tip or an earlier boundary on its linear ancestry. `--expect-dev-tip` is an
optional independently supplied live pin. If omitted, the product freezes the
live dev tip itself. The transaction verifies the live pin and advances main to
the tested boundary. Repeat `--admission` in chronological order to cover the
entire range from old main through that boundary, including any train members. The admission store is pinned by the main, base and candidate
commits. Promotion verifies the stored gate bundles and archived note bytes, with
exact commit, tree, base and configuration pins. Supply aggregate review against
old main with the exact frozen dev commit as `candidate`. Include this line in
each review note's body, after the blank line that ends its normal header.

    admission_ids: RECORD-ID-1 RECORD-ID-2

Use the ordered receipt directory names. The aggregate review closes findings on
the combined state and explicitly renews any soft-limit reasons that still
apply. Each protected admission keeps its cross-family review. The aggregate
reviewers must collectively include a reviewer from another family for each
protected author family attested by those admissions. The aggregate also goes
through the standard review, lifecycle, path and disclosure rules.

Promotion combines all recorded dev deferrals with the Long selection for every
parent-relative commit delta. It uses each admission member's predecessor and
boundary registries, intervening registries and the final registry, and also
checks the aggregate diff. Both sides of renames, deletions and reverted changes
count. The evidence maps IDs to admission records, commits and triggering paths.
A selected ID must keep its binding test definition across the range. Removal,
reclassification or a changed definition requires a separate direct-main merge
during the pilot.

Full, lifecycle-required Fast and the complete Long union run at capacity scale
1 on frozen dev. All Long items run in final catalog order. The record binds each
admission ID to its receipt hash and records `passed` or `none` after the checks.
The atomic transaction verifies dev and advances main directly to the tested
commit. Refusals leave main in service at its previous accepted pin. The manager
can consume a failure receipt with the exact pins, the failed tier, retained
diagnostics and the unstarted tail. Every automatic promotion failure holds all
intake pending reviewed classification. A named failed test can locate the
symptom without establishing whether the cause was shared or item-specific. Only the successful main promotion is eligible for publication.

For a targeted Long repair of a Cargo item that runs with `--ignored`, pass
`--full-record FULL.json` to `scripts/verify-long-repair`. The verifier checks
the passing offline Full bundle from the exact repair candidate, then matches
the Long outcomes against the selected ignored tests discovered by Full.

When a selector changes, the promotion record reports any recorded-only and
recomputed-only IDs in `deferral_drift`. The gate runs both sets in final catalog
order. A recorded ID must still be binding with the same execution definition.

If a single merge was interrupted after its ref transaction, take the shared
workflow lock and run `scripts/merge --reconcile RECORD-ID`. Before moving a
ref, merge records a durable `prepared` outcome. Reconciliation checks the
record digest, exact target tip and the ref transaction's reflog witness. It
then writes the final outcome without moving a ref or rerunning a gate.
Prepared outcomes cannot establish acceptance. Reconcile before any further
target ref update.

<a id="merge-trains"></a>

### Merge trains (`scripts/merge --train B1 [--head SHA] --review N1 --train B2 --review N2 ... [--expect-main SHA]`)

Owner decision 2026-11-24: several approved, file-disjoint branches share one gated
run. Members stack in the given order; each `--review` and `--head` belongs to the
`--train` before it. `--head` and `--expect-main` pin the member heads and main that
the launcher checked; a pinned ref that moved refuses. Refusals before any gate:
two or more members are required; the members must be pairwise disjoint in every
path their commits touch (reverts and both rename sides count; the same path
ignoring case and Unicode normalization, or one member's file being another's
directory, counts as overlap); and a member merges alone when it touches merge rules,
gate machinery, pass/fail policy or Rust build and lint configuration (manager
decision 2026-11-24, conservative). That covers `scripts/`, `hooks/`, `.github/`,
every `gates/` file except a `gates/tiers.toml` change that only adds test items,
and, in any directory, every `Cargo.toml` and `Cargo.lock`, `rust-toolchain` and
`rust-toolchain.toml`, `.cargo/config*`, `clippy.toml`/`.clippy.toml`, `deny.toml`,
`rustfmt.toml`/`.rustfmt.toml` and `.gitleaks.toml`. A later member could otherwise
change what counts as a pass for an earlier one. Each member must apply cleanly:
the first member is reused when it is based on main, every other one is
cherry-picked onto its predecessor in a temporary worktree; any conflict or failed
pick refuses. The same merge-alone, disjointness and catalog-addition checks then run
again on the commits as stacked, before any gate: each member's replayed commits
(predecessor..boundary) must touch exactly the paths its own commits touch, since a
clean cherry-pick can follow a rename on main into another, possibly protected, path.
Lane branches are never rewritten; a private `refs/merge-train/<attempt>` ref holds the
stack while the gates run.

Every member then goes through the single-merge lifecycle and review rules against
its predecessor in the stack (exact note or approval carry, cross-family and
soft-limit rules unchanged), and the whole train through the lifecycle rules against
main. The tip may add test items but may not remove or redefine (`item_config`) any
item, of any tier, that an earlier member's boundary defines. One `--full` (plus
`--fast` and budgets after the clean checkpoint, with Fast path selection against the
frozen main through `SIGRELAY_CHECK_BASE`, as for single merges) runs on the stack
tip, with one `--long` for the union of every obligation any member requires from its
own `tiers.toml` and from the tip's, in tip order. On a pass every member gets its own
record (its notes, review summary, `reviewed_base` = predecessor, `branch_head`,
`commit_map` of original to landed commits, its own `long_obligations`) with the
same check bundle bytes, `tested_tip`/`tested_tree` and a `train` block (attempt,
position, size, `main_before`, `long_union`, `evidence_sha384` over the shared
bundle, sibling record names). A record's `candidate` is its boundary commit, which
no gate ran on by itself; validators read `tested_tip` for the gated tree. All
records are finalized before one `git update-ref --stdin` transaction verifies every
member branch at its frozen head, deletes the private ref and moves main from the
frozen commit to the tip.

Dev trains are disabled for the pilot. Use single-candidate admission through
the workspace queue. Train admission syntax is dormant pending a separate
rollout of the shared lock and hold interlock.

Any refusal or gate failure merges nothing; the console and the final
`train result: {json}` line name the failing checks, items and tests, and the members
then merge one by one. Exit 0 when the train landed, 2 when it was refused or failed.
Retrying smaller trains after a failure (bisect) is a possible later addition; it
would first need a reliable way to tell a definitive test failure from an incomplete
run (setup errors, contradictory sibling outcomes, abnormal outer exits).

## Scope now and cleanup

Full covers the entire retained core/FFI workspace (wire, crypto, protocol, store and
ffi) in the default and PROTO profiles, including the three Cargo integration-test
targets (`core/crypto/tests/hybrid_signature_set.rs`, `core/wire/tests/decoder_fuzz.rs`
and `core/wire/tests/proto_profile.rs`); Fast's workspace items run library tests
only. C07 removed the
23 frozen modules, their tests and the informational Long item. Known failures and
allowed-unknown impact IDs are empty; no tests are quarantined. The unresolved
31 historical failures remain rebuild cases in the [regression catalogue](regression-catalogue.json).
Allowlist and fixture rows of removed files stay, marked historical: new-branch pushes
scan all reachable history (D-1). Outgoing scans include each merge commit’s diff
against each of its parents.

## Known limits

- Brace/Rust scanners are lexer-based: macro-generated items are invisible; anonymous
  functions are keyed by position (`<anon>#n`); Kotlin/Swift trailing closures are also
  measured on their own (over-measurement); Kotlin expression bodies end at a line end.
  The net does not cover top-level file code (file limits only), reports a misclassified
  block made of many small skipped children in pieces, and keys `<body>` by position (a
  rename fails the ratchet loudly). JS/TS methods named `return`, `throw`, `catch` (not
  after `try`), `finally` and similar are measured as methods; members named `if`, `for`,
  `while` or `switch` are read as control blocks and only netted. These are accepted
  heuristic limits; review is the second control for function length.
- `scripts/health` reports clean only when the current index and worktree are clean and
  equal to the source of complete, current-configuration fast/full (and Long) logs, every
  run in them passed with raw logs that reproduce it, and no current hard size,
  unmeasured or record finding exists.
- `gates/dependencies.toml` registers the Flutter lockfile `app/flutter/pubspec.lock`, so
  Full's pub drift check runs `flutter pub get --enforce-lockfile` and needs a writable
  Flutter SDK cache; it uses a temporary `PUB_CACHE`.
- Shared public wire fixtures are exposed only under `cfg(test)` or the opt-in
  `test-fixtures` feature. Crypto enables this through its wire dev-dependency;
  default production builds include no fixture data. Values have a single source
  in `core/wire/src/test_fixtures.rs`, accessed through the module API.
- Production panic lints are inherited from `core/Cargo.toml` by `wire`, `crypto`,
  `protocol` and `store`; the U0/U2 audit leaves zero retained production deferrals.
  `gates/strict-crates.toml` additionally checks `wire` and `protocol` purity and denies warnings.
- GitHub-hosted jobs stop at 6 h.
- A scanner cannot prove the absence of secrets.

U2 runs the workspace under both explicit profiles. The existing libtest parser's
optional Cargo `identity_namespace` qualifies PROTO identities without dropping
any results or weakening duplicate/summary reconciliation. It is part of the
reviewed item configuration and is also used when re-parsing saved raw evidence.
`wire-decoder-fuzz-smoke` exercises the public decoder corpus in Fast; Full runs
it in both workspace profiles. The two Long items run 65,536 deterministic
mutations per profile plus cap-boundary cases. These are mutation-fuzz evidence,
not coverage-guided fuzzing, sanitizer evidence or the separately gated Kani proof.

## Cold dependency caches

Gate dependency caches are project-owned under
`target/gates/cache/{cargo,gomod,gobuild,gopath}` in the invoking checkout.
`SIGRELAY_GATE_CACHE` explicitly selects a shared cache root (resolved to an
absolute path). Merge passes this root to its fresh temporary worktree, which
uses the provisioned cache offline; Go module caches stay outside that worktree.
Go uses `-modcacherw` while retaining go.sum and module verification.
Merge reports cleanup failures separately on stderr (including the leftover path)
and in the stored outcome. Exit 4 means cleanup alone failed; any refusal (2),
merge error (3), or signal status takes precedence. A main update already completed
remains recorded as fast-forwarded even if cleanup fails. Gates override inherited Cargo
and Go cache locations; frozen dependency-resolution copies still use their
explicit disposable caches. The gate clears inherited Rust compiler flags, compilers and wrappers, Cargo profile,
build, target and alias overrides, and Clippy arguments and configuration-directory overrides before
starting child processes.
The run record lists cleared variable names and retains job and test concurrency,
Cargo incremental mode, and whether a target directory was supplied. Ancestor
`.cargo/config` and `.cargo/config.toml` entries are recorded by their distance from the
checkout and relative name. This metadata check opens no config files. Explicit
per-item settings still apply. Relay and Go items check cache writability and
report a cache-write diagnostic; other Cargo commands retain their raw error logs.

`--online` allows the Python Go HPKE and relay-only Cargo items to fetch their
locked dependencies; no separate preparation or item order is required for an
online run. The Go item downloads with go.sum/sumdb verification, verifies the
module cache, and checks that go.mod/go.sum remain unchanged after each operation
before reproducing the corpus. Test-item offline misses fail with provisioning instructions;
cargo-deny, clippy and metadata failures retain their command-specific diagnostics
and raw logs;
permission failures are diagnosed separately. From the repository root, populate
the project-owned caches with:

```sh
scripts/check --full --online --only hpke-independent-go
scripts/check --fast --online --only crypto-relay-only
```

Subsequent offline runs reuse these caches. Direct `go mod download` using ambient
cache settings does not provision the gate's project-owned caches. Offline mode
controls test-item dependency resolution; Full's disposable dependency-drift checks
still use network access.

Full lints client+relay crypto as a workspace member in both V2_DEV_2 and
V2_DEV_2_PROTO. The independent relay-only test/clippy matrix covers both profiles.

## Native Android library

`gates/toolchains.toml` freezes Rust 1.95.0, aarch64-linux-android, NDK r28c
(28.2.13676358), API 28, linker and archiver. `.cargo/config.toml` is the
repo-local cross configuration; no global Cargo edits are required. Fast/Full
check config consistency and require `core/ffi` to be rlib-only. The sole C ABI
cdylib is `client/native`; never package a standalone FFI DSO with a second
handle registry. This policy also removes that interposition path on Linux.

From the repo root, set the pinned Rust bin first on PATH and
`RUSTUP_TOOLCHAIN=1.95.0`. Set `GIT_CEILING_DIRECTORIES` to a single path, the
checkout's parent directory, and set explicit `SIGRELAY_GATE_CACHE` and
`PUB_CACHE` directories beneath that parent. Leave the host TMPDIR unchanged.
Then run `scripts/build-android --ndk INSTALLED_NDK --output OUTPUT`, with
OUTPUT outside the source tree but beneath the same parent; the runner refuses
any other layout.
The runner never installs tools/targets, validates the installed NDK revision
and target std, and builds locked release libraries for default and PROTO
profiles without fixtures. It records commands, duration, ELF header, SHA-384
and exact dynamic exports compared with the public header in android-build.json.
Unexpected exports or a standalone FFI cdylib fail the build gate. This target
build is explicit, since ordinary host CI has no NDK. App packaging must use
only the verified native DSO; Flutter/app/tool pins and live execution are U8/U10.
Neither compile success nor export checks prove device execution or protection.

## PROTO network storage

Full runs the opt-in store and native library tests plus `network-build-boundaries`:
strict Clippy for both crates, external-consumer API visibility probes (default,
reference PROTO and network profiles, with positive controls), a release-exclusion
compile check and independent reproduction of the frozen network envelope.
The generator lives beside `core/store/src/protected/network/v1.hex`; run it with
`python3 -I core/store/src/protected/network/generate_fixture.py --check`.
Store network Clippy includes its core-workspace dependencies with `-D warnings`.
Native network Clippy denies warnings in `sigrelay-native`; its non-member crypto
path dependency is linted at warn level. Crypto helpers are compiled only for
the client/relay features that consume them; validator-only builds retain the
public-key and signature validation paths. Test-only X-Wing derivation helpers
live in the client test module. Full's workspace Clippy also lints crypto at
deny level in both profiles. The separate Fast item `crypto-relay-only` runs the
independent relay-only matrix. The network
boundary item also tests and strictly lints crypto as a primary package in
standalone validator-only and client-only builds for each wire profile.
Both network Clippy commands use the existing non-pure-crate exceptions for
`disallowed_methods` and `disallowed_types`; production panic lints remain denied.

`store-network-decoder-long` is a Long obligation, including authority and
bundle mutation corpora and the aggregate envelope cap. Store, crypto, protocol,
wire and fixture changes trigger it, as do its workspace and defining machinery
under the common Long rules. No network build item is added to Fast.

`postgres-oracle-defects` and the four `postgres-twin-crash-*` items set
`trigger_workspace = false` and trigger on the inputs of their test binaries,
derived from the sources: the module tree, the oracle, `cluster.py` and what it
imports or reads (build script and engine pin, R4 remover, `postgresql.conf`,
helper SQL), the crate's non-test modules, the files either Rust tree
includes, and the relay manifests and lock file. All five share one list apart
from the binary; only `src/control.rs` and `src/sql/lexer.rs` stay out.
`scripts/tests/test_longev.py` derives the same set and pins it (audit4
E4-opus-02).


Remote lane runners may set `SIGRELAY_CAPACITY_SCALE` to a plain decimal from 1
to 3 (default 1) to multiply only item/obligation watchdog timeouts. Each gate
JSON records `capacity_scale`; in-test timing assertions and product timeouts
are unchanged. The private remote Linux qualification lanes ran Full and Long
with `capacity_scale` 2.5, based on the following measurements. In a recorded
remote qualification run, 60 of 138 measurement tests completed in 420 seconds.
The local macOS run completed 138 in 359 seconds.
These measurements describe lane timing. Merge gates require scale 1, including
for any supplied Long evidence.
