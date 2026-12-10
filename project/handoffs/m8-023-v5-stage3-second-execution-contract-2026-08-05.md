# M8-023 v5 Stage 3 second-execution contract

## Decision

This decision permits preparation for one final exact command attempt against
the recovered source. It never creates a reusable `authorized: true` state.
The workflow is one-way:

1. land this documentation-only decision;
2. land an immediate-child four-path `ELIGIBLE_TO_ARM` checkpoint;
3. land an immediate-child three-path `ATTEMPT_SLOT_CONSUMED_RESULT_PENDING`
   reservation before Cargo starts;
4. let the reviewed supervisor complete that reserved launch at most once in
   the same active manager turn; and
5. land an immediate-child six-path terminal no-run result checkpoint.

Every state keeps `second_execution_authorized: false`. A durable external
run marker plus the consumed Git state prevents replay. Interruption after the
reservation is non-resumable and never creates a replacement attempt.

The first launch at `937a374829232e13b0f92c646ae320a4a8201f75` entered the
builder once and stopped before a candidate returned because codec registry
value `0x800B` was rejected. The proposed launch changes only the already-
reviewed codec to blob `e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`, which
append-admits `0x800B` and `0x800C`. Generator, comparator, accepted-v4
authority, and exact test identity remain frozen.

Success would prove only ephemeral in-memory closure: `897` byte-identical
predecessor vector paths plus exactly `72` additions, for `969` vector paths,
`974` manifest records, and `976` package files. It would not create retained
output, qualification evidence, an accepted digest, or owner acceptance.

## Frozen authority

- decision parent: `dae7bc32b1f6e0bb1a2f460da4f5d3b4175d257f`;
- recovered source: `b9e3a247c927dfedf717a5f3a1ec805c0751a5c3`;
- recovered suite tree: `878e24f8b8891543c69ac7f7c5054908520f539d`;
- recovery boundary: `e5fec7d16eaa3989edd43092593922416e1dc2df`;
- first-failure bookkeeping: `bab5d9f87d3fc173f665367e190d683e5efaedaa`;
- first-execution source: `937a374829232e13b0f92c646ae320a4a8201f75`;
- generator blob: `5995ae8ed9112ebf1a4e671faf7aa8da37ddca39`;
- recovered codec blob: `e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`;
- executed comparator-checker blob:
  `2a78bdcdb2c4657a87c0c518dd625d839095f95c`;
- recovery checker blob: `c27f2d26c38923e93a06059c5504becda800534f`;
- `Cargo.toml` blob: `a226bf96d791b0883305611536ec5f86802cf484`;
- `Cargo.lock` blob: `e2e88ce0bc89ae605499148801808275ecd5b9b6`;
- accepted-v4 commit: `ebc935260cc066b54d7d557cef2c72a6086212fa`;
- accepted-v4 artifact tree: `d1702ae4cf813f56b977907febcf1555f3f03fee`;
- accepted-v4 manifest blob: `d5c59616608b7d373986e520721b4249fe9e0a2a`;
- accepted-v4 package-root SHA-384:
  `f37d938d6261c772231689af592216ed6f040f0b5a3d3659d744e55792aaad952bb6ce7d2d9e3720e1cfec4df419cb7d`.

This decision commit must be the immediate single-parent child of the decision
parent and differ in exactly the active task, board, and this new handoff. Its
suite tree remains `878e24f8b8891543c69ac7f7c5054908520f539d`. It must be
reviewed, committed, pushed, clean, and synchronized before C2 begins.

The exact ordered lock list is:

```json
[
  "generator",
  "comparator",
  "codec",
  "provider",
  "fixtures",
  "cargo",
  "accepted_v4",
  "command_identity",
  "output",
  "evidence",
  "runtime",
  "loader",
  "packaging",
  "release",
  "acceptance"
]
```

Every later checker requires this exact array/order and mutation-probes each
member. Historical Stage 2B, Stage 3, and codec-recovery objects remain byte-
for-byte equal in semantic value.

## Bound execution environment

The reviewed checker and supervisor bind all of the following:

- physical suite directory
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5`;
- Cargo invocation symlink `/opt/homebrew/bin/cargo`, whose current target is
  `../Cellar/rust/1.95.0/bin/cargo`;
- invoked Cargo realpath `/opt/homebrew/Cellar/rust/1.95.0/bin/cargo`, regular
  executable mode, and SHA-384
  `adf352ad7bdd8a74bcfce9361ea488053bff5995d1a15704b22546aada799744a79a916f29838e5b5d4d7221c53fd3af`;
- Cargo version `cargo 1.95.0 (f2d3ce0bd 2026-03-21) (Homebrew)`, commit
  `f2d3ce0bd7f24a49f8f72d9000448f8838c4e850`, host
  `aarch64-apple-darwin`;
- rustc realpath `/opt/homebrew/Cellar/rust/1.95.0/bin/rustc`, regular
  executable mode, SHA-384
  `b8de2ec9f8c4eb1c4ee86aa2b0c513ee5b17adcaac2387ddabd43cf75335911a9212c9f8c8da821e43fcad3634d18eef`,
  version `rustc 1.95.0 (59807616e 2026-04-14) (Homebrew)`, commit
  `59807616e1fa2540724bfbac14d7976d7e4a3860`, LLVM `22.1.3`;
- selected developer directory `/Library/Developer/CommandLineTools` (root-owned
  real non-symlink directory, mode `0755`) and root-owned selector symlink
  `/var/db/xcode_select_link` with exact target
  `/Library/Developer/CommandLineTools`;
- physical linker `/Library/Developer/CommandLineTools/usr/bin/clang`, root-owned
  regular executable mode `0755`, size `290664032`, SHA-384
  `b67f467fc6ebb4adf059d456752151e6a7e6cbd70937e015254c1fd8be065a4674b832dd03a729680fbc5824c39b0ab8`,
  Apple clang `21.0.0 (clang-2100.0.123.102)`;
- Python `3.9.6`;
- physical Python interpreter
  `/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9`,
  root-owned regular executable mode `0755`, size `102352`, SHA-384
  `e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b`;
- Rust tool-bin directory `/opt/homebrew/Cellar/rust/1.95.0/bin` and:
  - `rustfmt` SHA-384
    `745acf5d0a8236fa05148481fb155b32e40fd232cb7f5780d51d678931b2f1fc70113f43fa7f2501551789f6c74bf6bc`,
    version `rustfmt 1.9.0`;
  - `cargo-fmt` SHA-384
    `fbbe3ab933ff778083892d45fbea9332125575612fb6d0c299da4f0e98477b7bedc66dacfcd68b2b808a40dc081aa3cf`,
    version `rustfmt 1.9.0`;
  - `cargo-clippy` SHA-384
    `2e74cb753c1905d9572da9c8040009514ea1d263b0b512f7de8a7a02050bc5ac9a88f8e58fed40a72a9abc509f9578fc`,
    version `clippy 0.1.95`;
  - `clippy-driver` SHA-384
    `956cf40fd383b535e83946a195282a32d94f0accd4ff32b72529292d27fa9de7ffa4a5543e7b09607e8d84444b4422ac`,
    version `clippy 0.1.95`;
- execution run ID `d60eef58-650c-47af-bf05-bcb37e467452`;
- durable run-marker path
  `$HOME/Library/Application Support/sigRelay/m8-023-stage3-second-execution/d60eef58-650c-47af-bf05-bcb37e467452.json`;
- fixed child timeout `120` seconds and termination grace `5` seconds.

The exact Cargo-home seed authority is:

- archive cache
  `$HOME/.cargo/registry/cache/index.crates.io-1949cf8c6b5b557f`,
  exactly `262` regular single-link files, canonical tree SHA-384
  `e6ad97edc1ae238c64646d8f8fd7af190a29de18d4c19b534c1fb43f323fd5c4abee02ecdc67a2add98f87f8cef5bab1`;
- sparse index
  `$HOME/.cargo/registry/index/index.crates.io-1949cf8c6b5b557f`,
  exactly `251` regular single-link files, canonical tree SHA-384
  `1937111059268c31fac1dd72bcd75232d05d554d85ca2f9b5c4432d40b25e91c5bc1149433265b9272b3ec7dc4779e7f`.

Canonical tree hashing is sorted relative POSIX path, then for each file:
8-byte big-endian path length, path bytes, 8-byte big-endian content length,
and content bytes. The supervisor revalidates both source trees, copies them to
the corresponding paths under the disposable Cargo home, and verifies the copy
tree hashes before Cargo starts. It also requires every registry package in the
locked dependency graph to have an archive whose SHA-256 equals its Cargo.lock
checksum. No `registry/src`, Git dependency, network fetch, or Cargo-home config
is seeded.

Every component from `$HOME` through both seed roots must resolve to
the literal expected path, be an owner-uid-501 non-symlink directory, and have
no case alias. `$HOME` is mode `0750`; `.cargo`, `registry`, `cache`,
`index`, and both named seed roots are each mode `0700`. The two roots and their inventories must
remain unchanged across validation, copy, and the immediately-pre-spawn recheck;
any substitution or drift fails closed before Cargo.

The child receives a freshly constructed environment containing exactly:

```text
PATH=/opt/homebrew/Cellar/rust/1.95.0/bin:/usr/bin:/bin
HOME=<validated-parent>/home
TMPDIR=<validated-parent>/tmp
CARGO_HOME=<validated-parent>/cargo-home
CARGO_TARGET_DIR=<validated-parent>/cargo-target
CARGO_NET_OFFLINE=true
CARGO_TERM_COLOR=never
RUSTC=/opt/homebrew/Cellar/rust/1.95.0/bin/rustc
CC=/Library/Developer/CommandLineTools/usr/bin/clang
LANG=C
LC_ALL=C
RUST_BACKTRACE=0
```

The supervisor creates `home`, `tmp`, `cargo-home`, and `cargo-target` beneath
the validated parent. No other inherited variable is allowed. It rejects Cargo
or Rust wrappers, encoded/ordinary rustflags, toolchain selectors, alternate
manifest/target/profile/linker variables, Cargo aliases, repository/ancestor/
Cargo-home `.cargo/config` or `.cargo/config.toml`, path substitution, symlinked
temp children, and unexpected files. Immediately before spawn it repeats
toolchain, config, seed, cwd, Git, and environment closure. Cargo-home root
`config` and `config.toml`, as well as repository/ancestor `.cargo/config` and
`.cargo/config.toml`, are explicitly forbidden and rechecked before every
child.

The canonical command tokens stored in schema are:

```json
[
  "cargo",
  "test",
  "--locked",
  "--offline",
  "--lib",
  "generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions",
  "--",
  "--exact",
  "--test-threads=1"
]
```

The actual child argv replaces only `cargo` with the bound Cargo realpath.

## Phase C2: exact eligibility checkpoint

The immediate child of the decision commit may change exactly:

- v5 `README.md`;
- v5 `schema/successor_contract.json`;
- new v5 `scripts/check_stage3_second_execution.py`;
- new v5 `scripts/run_stage3_second_execution.py`.

Top-level schema key order remains the historical order through
`stage_3_codec_recovery`, followed exactly by `stage_3_second_execution`,
`stage_3_second_execution_checker_canonical_sha384`,
`stage_3_second_execution_supervisor_canonical_sha384`, the three historical
lock arrays in their existing order, and
`locked_during_stage_3_second_execution`. The C2 object is exactly:

```json
{
  "decision_parent_commit": "dae7bc32b1f6e0bb1a2f460da4f5d3b4175d257f",
  "recovered_source_commit": "b9e3a247c927dfedf717a5f3a1ec805c0751a5c3",
  "state": "ELIGIBLE_TO_ARM",
  "execution_run_id": "d60eef58-650c-47af-bf05-bcb37e467452",
  "capability": "REVIEWED_NON_RETRYING_EXACT_FILTERED_IN_MEMORY_SECOND_EXECUTION",
  "test_identity": "generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions",
  "command_tokens": ["cargo", "test", "--locked", "--offline", "--lib", "generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions", "--", "--exact", "--test-threads=1"],
  "maximum_attempt_slots": 2,
  "attempt_slots_consumed": 1,
  "cargo_process_starts": 1,
  "current_launch_state": "NOT_STARTED",
  "historical_generator_executions": 1,
  "historical_successful_candidate_constructions": 0,
  "current_launch_test_body_entered": false,
  "current_launch_builder_entered": false,
  "current_launch_candidate_returned": false,
  "retained_successor_bytes": 0,
  "accepted_v4_vector_paths": 897,
  "added_vector_paths": 72,
  "projected_vector_paths": 969,
  "manifest_artifact_records": 974,
  "complete_package_files": 976,
  "eligible_to_arm": true,
  "second_execution_authorized": false,
  "acceptance_claim": false
}
```

`source_stage` is exactly `STAGE_3_SECOND_EXECUTION_ELIGIBLE_TO_ARM`.
Both canonical SHA-384 fields are 96 lowercase hex characters. The ordered
second-execution lock array is the exact literal list above.

The checker and supervisor each contain exactly one canonical literal self-hash
slot. Canonicalization validates and zeros exactly that slot; the finalized hash
appears nowhere else in that source, and neither source embeds the full schema.
The resulting SHA-384 equals its separately named external schema field.

The isolated checker proves exact single-parent/four-path ancestry, all frozen
blobs/trees/counts, clean upstream synchronization, exact inventories/modes,
comparator single-builder capability, supervisor AST/process capability, schema
bytes/semantics, toolchain/cache/environment closure, self-hashes, and negative
mutation probes. Every governed v5 file is regular, single-link, and `0644`.
Accepted-v4 material instead matches its exact Git `100644`/`100755` mode and
materialized execute-bit parity, including exactly five authoritative
executables. Symlinks, hardlinks, special files, case aliases, hidden index
flags, and ignored governed material are forbidden.

The reviewed supervisor has exactly two closed modes: `preflight` and
`arm-and-wait`; there is no standalone `execute` mode. It must itself be invoked
from the physical suite directory with the bound physical Python and `-I`, never through
PATH. Its argument parser rejects every unknown, duplicate, reordered, or extra
argument. Exact preflight argv is:

```text
/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9 -I scripts/run_stage3_second_execution.py preflight --decision-commit <exact-C1> --staged-tree <exact-C2-index-tree>
```

Preflight seeds one external parent and invokes only, in order, formatting
check, locked/offline library check, locked/offline warnings-denied Clippy, and
locked/offline library test compilation with `--no-run`; it rejects any
executable test filter. The checker pins and mutation-probes the interpreter,
`-I`, cwd, argument grammar, all four Rust subcommand tools, their modes/hashes/
versions, and every exact child argv.

The exact preflight child argv arrays, each using the bound Cargo realpath, are:

```json
[
  ["/opt/homebrew/Cellar/rust/1.95.0/bin/cargo", "fmt", "--all", "--", "--check"],
  ["/opt/homebrew/Cellar/rust/1.95.0/bin/cargo", "check", "--locked", "--offline", "--lib"],
  ["/opt/homebrew/Cellar/rust/1.95.0/bin/cargo", "clippy", "--locked", "--offline", "--lib", "--", "-D", "warnings"],
  ["/opt/homebrew/Cellar/rust/1.95.0/bin/cargo", "test", "--locked", "--offline", "--lib", "--no-run"]
]
```

Each child receives the exact sanitized environment above. Preflight uses its
own O_EXCL-generated UUIDv4 invocation ID and exact paths
`/tmp/sigrelay-m8-023-stage3-second-execution-preflight.<invocation-id>.XXXXXX`
and
`$HOME/.Trash/sigrelay-m8-023-stage3-second-execution-preflight.<invocation-id>`.
The supervisor reports that ID and both resolved paths in its preflight result;
each correction-round run receives a new ID, and collision fails closed.
It applies the same owner/mode/realpath/collision, in-process atomic-rename, and
no-copy/delete fallback rules as execution cleanup. It may never create the
durable execution marker; cleanup failure blocks C2 landing.

Run the isolated checker and the supervisor's exact `preflight` mode. Snapshot
and re-prove repository/index equality, then atomically rename the entire
validated parent to its exact preflight Trash destination.
No test body or builder may run. Fresh semantic and adversarial reviews must end
`SHIP`, every finding handled and none pending or rejected. Commit, push, prove
clean synchronization, and rerun the checker. C2 still authorizes no execution.

## Phase C3: exact consumed/pending reservation

The immediate child of clean C2 may change exactly README, schema, and new
`scripts/check_stage3_second_execution_consumed.py`. The C2 checker and reviewed
supervisor are frozen by exact Git blob and canonical hash. No Rust or Cargo
command runs during C3.

Schema keeps the exact C2 top-level ordering and adds
`stage_3_second_execution_consumed_checker_canonical_sha384` immediately after
the supervisor hash. `source_stage` is exactly
`STAGE_3_SECOND_EXECUTION_ATTEMPT_SLOT_CONSUMED_RESULT_PENDING`. The C2 stage
object is replaced exactly by:

```json
{
  "decision_parent_commit": "dae7bc32b1f6e0bb1a2f460da4f5d3b4175d257f",
  "recovered_source_commit": "b9e3a247c927dfedf717a5f3a1ec805c0751a5c3",
  "state": "ATTEMPT_SLOT_CONSUMED_RESULT_PENDING",
  "execution_run_id": "d60eef58-650c-47af-bf05-bcb37e467452",
  "capability": "CONSUMED_SLOT_MAY_COMPLETE_ONCE_VIA_REVIEWED_SUPERVISOR_IN_SAME_MANAGER_TURN",
  "test_identity": "generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions",
  "command_tokens": ["cargo", "test", "--locked", "--offline", "--lib", "generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions", "--", "--exact", "--test-threads=1"],
  "maximum_attempt_slots": 2,
  "attempt_slots_consumed": 2,
  "cargo_process_starts": 1,
  "current_launch_state": "ARMED_WAITING_FOR_C3_COMMIT",
  "historical_generator_executions": 1,
  "historical_successful_candidate_constructions": 0,
  "current_launch_test_body_entered": "unknown",
  "current_launch_builder_entered": "unknown",
  "current_launch_candidate_returned": "unknown",
  "retained_successor_bytes": 0,
  "accepted_v4_vector_paths": 897,
  "added_vector_paths": 72,
  "projected_vector_paths": 969,
  "manifest_artifact_records": 974,
  "complete_package_files": 976,
  "eligible_to_arm": false,
  "second_execution_authorized": false,
  "acceptance_claim": false
}
```

The consumed checker has the same one-slot self-hash, exact authority,
ancestry, filesystem, mode, environment/cache, supervisor, lock, and mutation
closure as C2. In staged mode it requires the durable marker absent before
arming. In clean mode it still requires the durable marker absent and proves
the exact consumed C3 Git state; the live anonymous pipe is the only capability
that can progress from there. Fresh semantic and adversarial reviews and the
fully staged gate must end `SHIP` before arming and committing. Clean
synchronized C3 is the durable slot consumption; it is not itself evidence that
a Cargo process started.

## Sole completion via reviewed supervisor

After the reviewed C3 staged gate but before its commit, the manager starts the
frozen supervisor with an anonymous stdin pipe using exact argv:

```text
/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9 -I scripts/run_stage3_second_execution.py arm-and-wait --run-id d60eef58-650c-47af-bf05-bcb37e467452 --c2-commit <exact-C2> --staged-tree <exact-C3-index-tree>
```

The supervisor validates the exact staged C3 tree but does not create the
durable marker. At arm time it requires HEAD/upstream exactly clean C2 plus the
exact three-path C3 index/worktree delta; it refuses a clean C3 checkout or any
other ancestry. It binds exact local branch
`task/m8-023-implement-native-v2-application-suite-runtime`, upstream
`refs/remotes/origin/task/m8-023-implement-native-v2-application-suite-runtime`,
branch remote `origin`, merge ref
`refs/heads/task/m8-023-implement-native-v2-application-suite-runtime`, and
remote-tracking tip exact C2. It rejects any existing ref/history/schema/marker
record of a C3 or terminal descendant for this run ID. The detached incident
path is the only branch exception. It generates a 32-byte random
process-instance nonce and emits
exactly
`READY_FOR_C3_COMMIT d60eef58-650c-47af-bf05-bcb37e467452 <64-lowercase-hex-nonce>\n`.
Only then may the manager commit/push C3, run the clean consumed checker, and
send exactly `COMMIT <40-lowercase-hex>\n` through that already-open anonymous
pipe. The same supervisor validates current
branch HEAD and upstream equal that supplied C3 commit, its parent equals the
reviewed C2 commit, and schema/run ID/state are exact before it may spawn Cargo.
Only after those checks does it atomically create/fsync the one-use marker. EOF,
malformed input, parent loss, or any fresh process exits without a marker and
never launches. If C3 now exists, its consumed Git state requires terminal C4
with process starts still `1`; if C3 does not exist, no slot was consumed. A
fresh process has no mode that can resume or execute an already-consumed C3.
Historical checkout is never eligibility.

If commit creation fails and HEAD remains exact C2, no attempt slot was
consumed; the supervisor exits on EOF and creates no marker. If an exact C3
commit is created but push, synchronization, clean checking, handshake, or the
parent turn then fails, that C3 permanently consumes the slot: Cargo remains
forbidden and process starts remain `1`. Recovery validates the exact C3
three-path tree/parent without launching a supervisor, preserves any affected
checkout, and lands the six-path terminal result as
`INTERRUPTED_UNKNOWN` or the stricter supervisor/post-state variant. A valid
unpushed C3 may be pushed only to support that terminal child; an invalid or
dirty C3 is preserved and terminalized on the exact incident recovery ref. The
marker, if one exists, permanently forbids launch throughout.

Before the READY handshake, the supervisor installs its own `atexit` cleanup
and `HUP`, `INT`, and `TERM` signal handling. Existing
components `$HOME` (owner uid `501`, mode
`0750`), `Library` (uid `501`, `0700`), and `Application Support` (uid `501`,
`0700`) must be real non-symlink directories. After valid C3 input, the
supervisor securely creates `sigRelay` and
`m8-023-stage3-second-execution` as uid `501`, mode `0700`, using directory FDs,
`openat`/no-follow checks, and an fsync of the containing directory after each
mkdir. It creates the marker with
`O_NOFOLLOW|O_CLOEXEC|O_CREAT|O_EXCL`, mode `0600`, writes canonical JSON,
flushes and fsyncs the file and parent directory. Updates
use a same-directory exclusive temporary file, flush/fsync, atomic replace, and
parent-directory fsync. Malformed, partial, redirected, or pre-existing marker
state fails closed permanently. The marker contains only run ID, C2/C3 identity,
slot state, supervisor identity, process-start boolean, and terminal control
status; it contains no candidate bytes and is never deleted.

Every marker is canonical UTF-8 JSON with a trailing LF and this exact key
order and type closure. Angle-bracket values below are typed metasyntax; the
actual PID is an unquoted positive JSON integer and all other placeholders are
JSON strings of the stated length:

```json
{
  "format": "sigrelay-m8-023-stage3-second-execution-marker-v1",
  "run_id": "d60eef58-650c-47af-bf05-bcb37e467452",
  "c2_commit": "<40-lowercase-hex>",
  "c3_commit": "<40-lowercase-hex>",
  "c3_staged_tree": "<40-lowercase-hex>",
  "supervisor_blob_oid": "<40-lowercase-hex>",
  "supervisor_canonical_sha384": "<96-lowercase-hex>",
  "supervisor_pid": 12345,
  "supervisor_instance_nonce": "<64-lowercase-hex>",
  "marker_state": "MARKER_DURABLE_PRE_SPAWN",
  "previous_marker_sha384": null,
  "cargo_spawn_attempted": false,
  "cargo_process_started": false,
  "cargo_pid": null,
  "terminal_control_status": "PENDING"
}
```

No unknown key or value is permitted. Each later object has identical key order
and records the SHA-384 of the exact preceding marker bytes in
`previous_marker_sha384`. The only transitions are:

1. `MARKER_DURABLE_PRE_SPAWN` → `SPAWN_ATTEMPTED`, with attempted true,
   started `"unknown"`, PID null;
2. `SPAWN_ATTEMPTED` → `CARGO_RUNNING`, with attempted true, started true, and
   the positive acquired Cargo PID; or
3. `SPAWN_ATTEMPTED` → `SPAWN_FAILED`, with attempted true, proved started
   false, and PID null;
4. any of those states → `TERMINAL`, retaining the last spawn fields and one
   exact terminal-control status.

`PENDING` is permitted only in nonterminal marker states. The exhaustive
terminal-control statuses are `ABORTED_BEFORE_SPAWN`, `SPAWN_FAILED`,
`SPAWN_AMBIGUOUS`, `CHILD_PASS`, `CHILD_TEST_FAILURE`,
`CHILD_ENVIRONMENT_FAILURE`, `INTERRUPTED`, `SUPERVISOR_FAILURE`,
`CLEANUP_FAILURE`, and `POST_STATE_FAILURE`. `ABORTED_BEFORE_SPAWN` may follow
only `MARKER_DURABLE_PRE_SPAWN`; `SPAWN_FAILED` and `SPAWN_AMBIGUOUS` only
`SPAWN_ATTEMPTED`; child/interruption/cleanup/post-state statuses only
`CARGO_RUNNING`; except `CLEANUP_FAILURE` and `POST_STATE_FAILURE` may follow
any nonterminal marker state whose corresponding attempted field is true and
whose process state is durably proved safe. That includes
`MARKER_DURABLE_PRE_SPAWN`, `SPAWN_FAILED`, and `CARGO_RUNNING`; it includes
`SPAWN_ATTEMPTED` only when spawn is durably proved absent. The checker
mutation-probes every illegal attempted/state combination.
`SUPERVISOR_FAILURE` may follow any marker state. The C4 result
mapping follows the exact first-failed-gate matrix below. If a marker update
itself fails, the last durable nonterminal marker is preserved and C4 records
`marker_terminalized: false`, its exact hash, and `SUPERVISOR_FAILURE`.

The C4 schema records the SHA-384 of the exact terminal marker bytes. A marker
update failure is permanently fail-closed. Cumulative Cargo process starts
increments to `2` only after the acquired PID is durably recorded as started
true; a crash between spawn attempt and proof remains unknown.

The supervisor process is started with anonymous stdin/stdout/stderr pipes and
`close_fds=True`. READY is exactly one ASCII line of the form and length above.
Manager input is exactly one 48-byte ASCII COMMIT line, followed by control-pipe
close. EOF, partial/overlong input, extra bytes, or a second line aborts. Cargo
receives `DEVNULL` stdin, diagnostic stdout/stderr pipes, `close_fds=True`, and
never inherits the control pipe or marker directory FDs.

After the marker is durable, the supervisor creates the exact disposable parent
`/tmp/sigrelay-m8-023-stage3-second-execution.XXXXXX`. It validates realpaths,
seeds the exact Cargo home, repeats every closure check, snapshots repository/
index state, durably writes `SPAWN_ATTEMPTED` with attempted true, started
`"unknown"`, and PID null, then calls spawn exactly once. Only after spawn
returns an acquired positive PID does it durably write `CARGO_RUNNING`, started
true, and that PID. A proved spawn exception durably writes `SPAWN_FAILED`,
started false, and PID null; a crash between attempt and proof remains unknown.
Only a durable started-true PID increments Cargo process starts to `2`; the
already-consumed slot count never changes.

The child is placed in a new session/process group with `start_new_session`.
On timeout or signal, the supervisor signals the whole group with `SIGTERM`,
waits exactly five seconds, then sends group `SIGKILL`, waits for the direct
Cargo child, and bounded-polls `killpg(pgid, 0)` until `ESRCH` proves the group
absent. If absence cannot be proved, descendant reaping is false or unknown and
cleanup/post-state inspection does not begin. The supervisor launches at most
one Cargo child in `arm-and-wait` mode and never retries.

On every observable terminal path after process-group absence, cleanup uses no
child process. The supervisor validates `$HOME/.Trash` as a uid-501,
mode-`0700`, real non-symlink directory and atomically renames the entire temp
parent in-process to the exact initially absent destination
`$HOME/.Trash/sigrelay-m8-023-stage3-second-execution.d60eef58-650c-47af-bf05-bcb37e467452`.
Collision, cross-device, rename, or directory-validation failure is
`CLEANUP_FAILURE`; there is no copy/delete fallback. `SIGKILL`, host death, and
gateway loss cannot guarantee inline cleanup. Recovery may inspect only exact
`/tmp/sigrelay-m8-023-stage3-second-execution.*` paths, preserve unexpected
material, and move an exact validated remainder to Trash. The durable marker
and consumed C3 state still forbid another launch.

Observability is tri-state: `true`, `false`, or `unknown`; missing output never
means false. A pre-test failure records false only when terminal diagnostics
prove no entry. A diagnostic after `build_package()` returns proves cumulative
generator executions `2` and successful constructions `1`. Ambiguity records
unknown. Retain no log, binary, candidate map, manifest, digest, vector byte,
package, receipt, provenance, evidence, combiner root, or owner output.

## Phase C4: terminal no-run result

Normal C4 is the immediate child of C3 and changes exactly README, schema, new
`scripts/check_stage3_second_execution_result.py`, active task, board, and this
handoff. C2/C3 checkers, supervisor, all Rust/Cargo/accepted-v4 material, and
the run marker are frozen. No Rust or Cargo command runs.

Before C4 implementation, append one result-specific micro-contract to this
handoff that contains the literal complete observed stage object and receive
fresh read-only review. Schema then adds
`stage_3_second_execution_result_checker_canonical_sha384` immediately after
the consumed-checker hash and sets exact `source_stage`
`STAGE_3_SECOND_EXECUTION_TERMINAL_NO_RUN_RESULT`. The result object retains the
C3 identity/count fields and replaces pending observations with exact observed
values plus these ordered fields:

```json
{
  "terminal_result": "<one exact allowed variant>",
  "child_result": "<PASS|TEST_FAILURE|ENVIRONMENT_FAILURE|NOT_STARTED|UNKNOWN>",
  "terminal_diagnostic": "<exact diagnostic or NO_TERMINAL_DIAGNOSTIC_OBSERVED>",
  "marker_terminalized": "<true|false|unknown>",
  "last_durable_marker_sha384": "<96-lowercase-hex or NO_MARKER_CREATED>",
  "descendant_reaping_attempted": "<true|false>",
  "descendant_reaping_complete": "<true|false|unknown|not_attempted>",
  "cleanup_attempted": "<true|false>",
  "cleanup_complete": "<true|false|unknown|not_attempted>",
  "post_state_attempted": "<true|false>",
  "post_state_equal": "<true|false|unknown|not_attempted>",
  "eligible_to_arm": false,
  "second_execution_authorized": false,
  "acceptance_claim": false
}
```

The exact allowed variants are `SUCCESS`, `TEST_FAILURE`,
`ENVIRONMENT_FAILURE`, `INTERRUPTED_UNKNOWN`, `SUPERVISOR_FAILURE`,
`CLEANUP_FAILURE`, and `POST_STATE_FAILURE`. `INTERRUPTED_UNKNOWN` uses sentinel
`NO_TERMINAL_DIAGNOSTIC_OBSERVED` when necessary and requires all unproved
launch observations to be `unknown`. `SUCCESS` requires child PASS, Cargo
process starts `2`, cumulative generator executions `2`, successful candidate
constructions `1`, exact `897/72/969/974/976`, descendant reaping true, cleanup
true, exact post-state equality true, and retained bytes `0`.

Classification retains a separate exact `child_result`; the first failed or
unproved gate determines terminal result and later unattempted gates cannot
override it. Therefore a comparator PASS followed by cleanup or post-state
failure cannot be labeled `SUCCESS`.

The predicate mapping follows the first failed gate. Process-group absence,
marker/update/handshake/control invariant failure, or ambiguous spawn accounting
is `SUPERVISOR_FAILURE`, with downstream unattempted fields explicitly
`not_attempted`. Next, an attempted cleanup false or unknown is
`CLEANUP_FAILURE`; post-state is independently attempted only when safe, else
`not_attempted`. Next, an attempted post-state comparison false or unknown is
`POST_STATE_FAILURE`. Next, an external interruption with any unproved launch
observation is `INTERRUPTED_UNKNOWN`. Only then: a proved pre-test environment/
compile failure is `ENVIRONMENT_FAILURE`; nonzero exact-test completion is
`TEST_FAILURE`; and the complete proved PASS predicate is `SUCCESS`.

If post-state differs or unknown material exists, do not revert, delete, or
silently normalize it. Preserve the affected worktree and its checked-out task
branch. An exact C3 commit with a dirty worktree uses a disposable detached
worktree from that exact C3, records the incident in the same exact six paths,
and commits detached after fresh review. An invalid C3 commit/tree/parent is
preserved only as observed incident evidence; its incident record is based on
the last accepted C2 recovery anchor, is labeled
`C3_RESERVATION_INCIDENT_NOT_NORMAL_C4`, and never claims to be a normal C4
child. Push either incident commit only to exact recovery ref
`refs/heads/incident/m8-023-stage3-second-execution-d60eef58-650c-47af-bf05-bcb37e467452`.
Do not move the local or remote task branch and do not claim task-branch clean
synchronization. Stop blocked for non-destructive owner/manager reconciliation;
the affected checkout remains preserved. The incident checker binds recorded
before/after snapshot hashes and marker without claiming the affected worktree
was clean.

Fresh semantic and adversarial reviews must end `SHIP`, all findings handled
and none pending or rejected. Stage exactly six paths, run only the isolated
result checker and documentation gates, and commit. Normal C4 pushes the task
branch and proves it clean and synchronized. Incident C4 pushes only the exact
incident ref, proves that ref synchronized, preserves the task branch without a
synchronization claim, and stops blocked. Retention, qualification, evidence, digest
acceptance, runtime/ABI/Dart, loader, packaging, and release work remain outside
this contract.

## C4 result-specific micro-contract: observed test failure

This micro-contract is the sole implementation authority for normal C4. The
consumed C3 commit is
`8885da31b2284ea47311d2b1ecfd622633531313`, its single parent is C2
`364dd2b32717b5da08b58c61b13d89455cc7a3ac`, its root tree is
`c83321455c65e8f2e3c509b8f487f0fa6a478962`, and its v5 suite tree is
`d0c93808b718bf4a4f5ef58aa2b4f3f2e3997ee2`. Normal C4 must be the
immediate single-parent child of that exact C3 commit and may change exactly
these six paths:

1. `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/README.md`;
2. `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json`;
3. `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_second_execution_result.py`;
4. `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`;
5. `project/board.md`;
6. `project/handoffs/m8-023-v5-stage3-second-execution-contract-2026-08-05.md`.

The complete observed `stage_3_second_execution` object is exactly the
following literal object and key order:

```json
{
  "decision_parent_commit": "dae7bc32b1f6e0bb1a2f460da4f5d3b4175d257f",
  "recovered_source_commit": "b9e3a247c927dfedf717a5f3a1ec805c0751a5c3",
  "state": "TERMINAL_NO_RUN_RESULT",
  "execution_run_id": "d60eef58-650c-47af-bf05-bcb37e467452",
  "capability": "TERMINAL_OBSERVED_TEST_FAILURE_NO_RETRY_NO_ACCEPTANCE",
  "test_identity": "generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions",
  "command_tokens": [
    "cargo",
    "test",
    "--locked",
    "--offline",
    "--lib",
    "generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions",
    "--",
    "--exact",
    "--test-threads=1"
  ],
  "maximum_attempt_slots": 2,
  "attempt_slots_consumed": 2,
  "cargo_process_starts": 2,
  "cargo_pid": 32799,
  "current_launch_state": "TERMINAL_CHILD_TEST_FAILURE",
  "terminal_control_status": "CHILD_TEST_FAILURE",
  "historical_generator_executions": 2,
  "historical_successful_candidate_constructions": 1,
  "current_launch_test_body_entered": true,
  "current_launch_builder_entered": true,
  "current_launch_candidate_returned": true,
  "retained_successor_bytes": 0,
  "accepted_v4_vector_paths": 897,
  "added_vector_paths": 72,
  "projected_vector_paths": 969,
  "manifest_artifact_records": 974,
  "complete_package_files": 976,
  "terminal_result": "TEST_FAILURE",
  "child_result": "TEST_FAILURE",
  "terminal_diagnostic": "STAGE3_RESULT {\"run_id\":\"d60eef58-650c-47af-bf05-bcb37e467452\",\"c3_commit\":\"8885da31b2284ea47311d2b1ecfd622633531313\",\"cargo_process_started\":true,\"cargo_pid\":32799,\"child_result\":\"TEST_FAILURE\",\"test_body_entered\":true,\"builder_entered\":true,\"candidate_returned\":true,\"descendant_reaping_complete\":true,\"cleanup_attempted\":true,\"cleanup_complete\":true,\"post_state_attempted\":true,\"post_state_equal\":true,\"terminal_marker_sha384\":\"0722b4c298179aa31e89e5a58c40836370a4e8cb14bd4a0254805a941e2be7b31ef44cee36abfdaac936bc6c4eb29a78\",\"terminal_control_status\":\"CHILD_TEST_FAILURE\"}",
  "marker_terminalized": true,
  "last_durable_marker_sha384": "0722b4c298179aa31e89e5a58c40836370a4e8cb14bd4a0254805a941e2be7b31ef44cee36abfdaac936bc6c4eb29a78",
  "descendant_reaping_attempted": true,
  "descendant_reaping_complete": true,
  "cleanup_attempted": true,
  "cleanup_complete": true,
  "post_state_attempted": true,
  "post_state_equal": true,
  "eligible_to_arm": false,
  "second_execution_authorized": false,
  "acceptance_claim": false
}
```

The durable manager-observed terminal provenance is exactly this one line:

```text
STAGE3_RESULT {"run_id":"d60eef58-650c-47af-bf05-bcb37e467452","c3_commit":"8885da31b2284ea47311d2b1ecfd622633531313","cargo_process_started":true,"cargo_pid":32799,"child_result":"TEST_FAILURE","test_body_entered":true,"builder_entered":true,"candidate_returned":true,"descendant_reaping_complete":true,"cleanup_attempted":true,"cleanup_complete":true,"post_state_attempted":true,"post_state_equal":true,"terminal_marker_sha384":"0722b4c298179aa31e89e5a58c40836370a4e8cb14bd4a0254805a941e2be7b31ef44cee36abfdaac936bc6c4eb29a78","terminal_control_status":"CHILD_TEST_FAILURE"}
```

Its canonical provenance bytes are exactly the `576` ASCII/UTF-8 bytes shown
between the code fences followed by one trailing LF byte (`0x0A`), for `577`
bytes total: no leading bytes, CR, second LF, whitespace normalization, or
re-serialization. Their SHA-384 is
`e49774b94aa95a4d616f94c79dc2838179d7ad0d2a15561ef695e01bb84ef146c44350d396b0b2531681a67008dd083a`.
The `terminal_diagnostic` field above is the exact same full line without its
trailing LF.

Removing the exact ASCII prefix `STAGE3_RESULT ` and parsing the remaining
bytes yields exactly this literal object and key order:

```json
{
  "run_id": "d60eef58-650c-47af-bf05-bcb37e467452",
  "c3_commit": "8885da31b2284ea47311d2b1ecfd622633531313",
  "cargo_process_started": true,
  "cargo_pid": 32799,
  "child_result": "TEST_FAILURE",
  "test_body_entered": true,
  "builder_entered": true,
  "candidate_returned": true,
  "descendant_reaping_complete": true,
  "cleanup_attempted": true,
  "cleanup_complete": true,
  "post_state_attempted": true,
  "post_state_equal": true,
  "terminal_marker_sha384": "0722b4c298179aa31e89e5a58c40836370a4e8cb14bd4a0254805a941e2be7b31ef44cee36abfdaac936bc6c4eb29a78",
  "terminal_control_status": "CHILD_TEST_FAILURE"
}
```

The terminal marker remains external, durable, and immutable at
`$HOME/Library/Application Support/sigRelay/m8-023-stage3-second-execution/d60eef58-650c-47af-bf05-bcb37e467452.json`.
It is an owner-uid-501, group-gid-20, regular single-link `0600` file of exactly
`866` bytes. Its exact canonical bytes have SHA-384
`0722b4c298179aa31e89e5a58c40836370a4e8cb14bd4a0254805a941e2be7b31ef44cee36abfdaac936bc6c4eb29a78`
and bind C3 `8885da31b2284ea47311d2b1ecfd622633531313`, staged tree
`c83321455c65e8f2e3c509b8f487f0fa6a478962`, Cargo-started `true`, Cargo PID
`32799`, terminal marker state `TERMINAL`, and terminal control status
`CHILD_TEST_FAILURE`. It must not be rewritten, replaced, removed, normalized,
or used to authorize any launch.

The observed child result is a proved `TEST_FAILURE`, not an environment,
supervisor, cleanup, post-state, or interruption failure. The exact test body,
builder, and candidate-return diagnostics were each observed, so cumulative
generator executions are `2` and successful candidate constructions are `1`.
The process group was completely reaped, the entire disposable parent was
atomically moved to Trash, and the repository/index post-state equaled the
pre-spawn snapshot. Raw child stdout/stderr was not retained, but the exact
supervisor summary above was observed in this live manager turn and is the
honest terminal diagnostic bound by schema. No successor bytes, candidate
package, raw child log, evidence, digest, receipt, or owner output was retained.
The failed exact comparator proves no `897/72/969/974/976` closure and creates
no qualification or acceptance claim. Both attempt slots are consumed; retry,
resume, execution, eligibility, authorization, and acceptance remain false.

The C4 result checker must be a new dependency-free static checker with exactly
one canonical self-hash slot. Schema sets `source_stage` exactly to
`STAGE_3_SECOND_EXECUTION_TERMINAL_NO_RUN_RESULT` and inserts
`stage_3_second_execution_result_checker_canonical_sha384` immediately after
`stage_3_second_execution_consumed_checker_canonical_sha384`. It must reconstruct
the literal object above, preserve exact top-level/schema key order and
canonical JSON bytes, and mutation-probe every terminal observation, counter,
classification, terminal diagnostic, marker identity, and false authorization/
acceptance field. It must bind the exact `577` provenance bytes, their SHA-384, the exact
prefix, the parsed literal/key order, and the exact no-LF `terminal_diagnostic`
value, and mutation-probe each independently.

The checker must prove exact C1/C2/C3 single-parent ancestry, exact C3 root and
suite trees, the exact six-path C4 delta, exact regular single-link modes,
worktree/index equality, branch/upstream synchronization in clean mode, and no
later result/replay history. It must validate the marker in place by exact
path, owner uid `501`, group gid `20`, mode, size, canonical key order and
semantic values, and exact SHA-384 without modifying it. It must also prove the
exact frozen C2 eligibility
checker blob `da4325ae5fad76c1def46022cfbda3a5ba9879cc` and canonical SHA-384
`ecba5607d2c196c208b1dd2c495c433879d48a372250767172ef1014642971c9d7693cbe7a9286a6fc1efa6682505b55`,
the exact frozen supervisor blob `72304ad1acdc0e1539ed49bb316888e9b4b6dbf9`
and canonical SHA-384
`807f0efb43453c353ca4c06495cb6f55dcf29729451119f0090e0dd3bfe0f9a4ec752f27588031f5d96a7de8f7d89372`,
and the exact frozen C3 consumed-checker blob
`4a7914a9c08689f4458b295d64b981a9152d64f2` and canonical SHA-384
`2f6a9a959a7d29911a0dc4b030967ed6ddd6f40f6cca40a7da68a90f308c70ac7d2cefc13b96a0dbeb607909743e44d5`.

Every path outside the exact six-path delta remains equal in Git mode and blob
to C3. This freezes the marker, C2/C3 checkers, supervisor, generator,
comparator, codec, provider, fixtures, all Rust source, `Cargo.toml`,
`Cargo.lock`, accepted-v4 authority, command identity, output/evidence/runtime/
loader/packaging/release/acceptance paths, and every prior historical object.
The result checker may invoke only its reviewed static Git/filesystem/hash
authority probes; it may not invoke Cargo, rustc, a Rust test, the supervisor,
the comparator, generator, builder, or any construction/output path. C4 records
the terminal failure and stops. It authorizes no retry and no later phase.
