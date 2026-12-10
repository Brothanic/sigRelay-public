# M8-023 v5 Stage 3 diagnostic trace-policy contract

Date: 2026-08-06

Status: final `SHIP`

## Purpose and authority

This checkpoint converts the frozen checkpoint-1 diagnostic grammar into a
pure, streaming, fail-closed trace-policy core. The declarative policy artifact
is deliberately not a supervisor: it cannot read a pipe, launch a process, select a repository,
reserve or consume a slot, create a marker, persist a result, or authorize an
execution.

The project owner's standing direction to continue M8-023 covers this bounded,
reversible internal precondition. There is no new product, privacy, protocol,
durability, cost, or live-execution choice in this checkpoint. Separately
reviewed but unexecuted parser, pipe-adapter, and supervisor source may proceed
as internal preconditions. The next genuine owner gate is allocating or
consuming a fresh attempt slot and authorizing one live Cargo/generator launch,
or pausing recovery.

The exact clean synchronized parent is
`318dcc36bb6a0bfb1d47a9db23d50322cc399fef` with root tree
`f353775db911e44d37cd96642324a95deb970e33` and v5 suite tree
`9640c132e4e7cb636451102bbfbf9fbaccd9e2e8`.

Frozen authority includes:

- formatted generator blob `6c0084168565060bdaf7d1d7ea04796b1ca61b5c`,
  SHA-384
  `380d36158afcb543ed01762b9d3ae87657d09c79d9df48e5d451c039a78ce98ae8d62486b72f3d8998d95c38a8fcf77d`;
- diagnostic-instrumentation checker blob
  `ba2c8cd3c1df45f08fc25ce30bbf2ba30d383ab9`;
- consumed second-execution supervisor blob
  `72304ad1acdc0e1539ed49bb316888e9b4b6dbf9`;
- every tracked Cargo/dependency, accepted-v4, fixture, codec, provider,
  generator, historical checker, result, and task-history path. Historical
  external marker facts remain frozen schema assertions; this checkpoint gains
  no authority to inspect or alter an external marker.

Historical truth remains immutable: attempt slots, supervisor-owned Cargo
starts, and generator executions remain `2/2/2`; the value `1` for successful
construction remains one broad-substring heuristic observation rather than
structural proof; retained successor bytes and v5 qualification evidence remain
zero. No third attempt, retry, resume, qualification, acceptance, or runtime
authority exists.

## Docs-only contract checkpoint

The reviewed contract commit must be the immediate single-parent child of
`318dcc36bb6a0bfb1d47a9db23d50322cc399fef` and may change exactly:

1. this new handoff;
2. `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`;
3. `project/board.md`.

All three are regular single-link `0644` files. Review is read-only. No Cargo,
Rust, test, generator, comparator, policy checker, supervisor, project tool, or
probe may run while accepting this contract.

## Exact source checkpoint

The later inert implementation must be the immediate single-parent child of
the reviewed contract and may change exactly four regular single-link `0644`
paths:

1. add
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/stage3_diagnostic_trace_policy.json`;
2. add
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_trace_policy.py`;
3. update
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json`;
4. update
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/README.md`.

The checker proves the complete tracked repository index/tree, exact four-path
delta, and exact full physical inventory beneath the v5 suite. It also rejects
repository-root or suite `.cargo` configuration, repository-root or suite
`target`, generated-output namespaces, and every ignored or untracked entry in
the governed suite. It does not inspect unrelated ignored material elsewhere or
any external historical marker. The generator, checkpoint-1 checker, Cargo
files, accepted-v4 authority, consumed supervisor, historical checkers, and
result records remain byte-identical.

## Declarative capability boundary

`stage3_diagnostic_trace_policy.json` is strict UTF-8 JSON data with no BOM,
duplicate key, insignificant trailing material, or executable content. It has
no parser, API, import, callback, code string, command, path selector, run ID,
commit selector, authorization field, marker, reservation, eligibility,
process-terminal classification, or mutable state. It therefore introduces no
CLI, I/O, filesystem, environment, subprocess, Cargo, Git, shell, network,
clock, RNG, thread, signal, reflection, dynamic-code, persistence, cleanup,
retry, resume, or execution capability.

The artifact is the following exact ordered object. The three uppercase array
symbols are contract notation, not strings in the file:

- `EVENTS` is the exact six-string `EVENTS` registry extracted from the frozen
  checkpoint-1 checker, serialized as a JSON array;
- `CONSTRUCTION` is that checker's exact ordered 104-string `CONSTRUCTION`
  registry serialized as a JSON array;
- `COMPARATOR` is that checker's exact ordered 44-string `COMPARATOR` registry
  serialized as a JSON array.

No other substitution is permitted except replacing
`<REVIEWED_CONTRACT_COMMIT>` with the reviewed contract commit:

```text
{
  "format": "sigrelay-m8-023-stage3-diagnostic-trace-policy-v1",
  "authority": {
    "contract_parent_commit": "<REVIEWED_CONTRACT_COMMIT>",
    "root_tree_oid": "f353775db911e44d37cd96642324a95deb970e33",
    "suite_tree_oid": "9640c132e4e7cb636451102bbfbf9fbaccd9e2e8",
    "generator_blob_oid": "6c0084168565060bdaf7d1d7ea04796b1ca61b5c",
    "diagnostic_checker_blob_oid": "ba2c8cd3c1df45f08fc25ce30bbf2ba30d383ab9"
  },
  "line_policy": {
    "reserved_prefix_ascii": "SIGRELAY_M8_023_DIAG_V1|",
    "kinds": ["EVENT", "BEGIN", "OK", "FAIL"],
    "id_ascii_pattern": "[A-Z0-9_]+",
    "terminator_hex": "0a",
    "maximum_line_bytes": 128,
    "maximum_protocol_lines": 302,
    "maximum_protocol_bytes": 38656,
    "stderr_is_only_evidence_stream": true,
    "stdout_complete_prefix_result": "DIAGNOSTIC_POLICY_FAILURE",
    "stderr_partial_prefix_eof_result": "DIAGNOSTIC_POLICY_FAILURE",
    "stdout_partial_prefix_eof_result": "DISCARD_NONPROTOCOL",
    "ordinary_output_policy": "DISCARD_INCREMENTALLY_NO_RETENTION",
    "ordinary_output_buffer_bytes": 0,
    "protocol_candidate_buffer_bytes": 128
  },
  "events": EVENTS,
  "construction_phases": CONSTRUCTION,
  "comparator_phases": COMPARATOR,
  "dfa": {
    "pre_construction_events": ["TEST_ENTERED", "BUILDER_ENTERED"],
    "phase_open_kind": "BEGIN",
    "phase_success_kind": "OK",
    "phase_failure_kind": "FAIL",
    "post_construction_events": ["CANDIDATE_RETURNED", "COMPARATOR_ENTERED"],
    "post_comparator_events": ["COMPARATOR_RETURNED_OK", "TEST_RETURNED_OK"],
    "same_id_close_required": true,
    "success_requires_both_eof": true,
    "failure_requires_both_eof": true,
    "first_failure_write_once": true,
    "protocol_after_terminal": "DIAGNOSTIC_POLICY_FAILURE",
    "invalid_transition": "DIAGNOSTIC_POLICY_FAILURE"
  },
  "future_parser_lifecycle": {
    "accepted_chunk_type": "EXACT_BUILTIN_BYTES",
    "wrong_type_before_finalize": "SEAL_DIAGNOSTIC_POLICY_FAILURE_RETURN_NONE",
    "empty_bytes_before_eof": "NO_OP_RETURN_NONE",
    "feed_return": "NONE",
    "end_return": "NONE",
    "finalize_before_both_eof": "SEAL_DIAGNOSTIC_POLICY_FAILURE",
    "repeated_finalize": "RETURN_IDENTICAL_FROZEN_TUPLE_OBJECT",
    "feed_or_end_after_finalize": "RAISE_MESSAGE_FREE_RUNTIME_ERROR_NO_STATE_CHANGE",
    "feed_after_eof_before_finalize": "SEAL_DIAGNOSTIC_POLICY_FAILURE_RETURN_NONE",
    "repeated_eof_before_finalize": "SEAL_DIAGNOSTIC_POLICY_FAILURE_RETURN_NONE",
    "erase_transient_state_before_result": true
  },
  "result_tuples": [
    ["TRACE_COMPLETE", null],
    ["TRACE_FAILURE", "EXACT_ALLOWLISTED_PHASE_ID_REQUIRED"],
    ["DIAGNOSTIC_POLICY_FAILURE", null]
  ],
  "nonclaims": {
    "candidate_policy_executed": false,
    "live_diagnostic_parser_present": false,
    "pipe_reader_or_adapter_present": false,
    "supervisor_present": false,
    "process_or_cargo_launch_capability": false,
    "slot_marker_reservation_or_eligibility_present": false,
    "raw_output_retained": false,
    "successor_or_qualification_evidence": false,
    "third_execution_authorized": false
  }
}
```

The checker independently synthesizes that complete object from frozen
authority and compares the parsed ordered object exactly before using only the
approved event/phase arrays in its own hard-coded reference DFA. The `dfa`
strings are inert declarations, never code strings, callbacks, attribute or
method names, dynamic lookup keys, or generic opcodes interpreted from candidate
material. The artifact may not generate phase IDs from a Cartesian product or
refer to external schema, source, or caller data at runtime.

Raw bytes are exactly
`json.dumps(expected_object, ensure_ascii=True, indent=2) + "\n"` encoded as
UTF-8, using Python 3.9 insertion order and default indent separators. There is
exactly one final LF, no BOM, no CR, no trailing space, and no non-ASCII escape
alternative. Parsing uses `object_pairs_hook` to reject duplicate/unknown/
reordered keys at every level before exact ordered-object comparison.

The future pure parser's only result representation is exactly one immutable
two-tuple:

- `("TRACE_COMPLETE", None)`;
- `("TRACE_FAILURE", <one exact allowlisted phase-ID string>)`; or
- `("DIAGNOSTIC_POLICY_FAILURE", None)`.

There is no dict, list, custom result object, missing field, extra element,
reason, milestone, count, trace entry, raw byte, malformed token, path, or
candidate-derived value. A later reviewed control plane must combine this trace
result with independently observed process, cleanup, and post-state results.

The later pure-parser contract must also freeze this API behavior: before
finalization, any `type(chunk) is not bytes` call seals
`DIAGNOSTIC_POLICY_FAILURE` and returns exactly `None`; accepted wrong-type
vectors include string, bytearray, memoryview, bytes subclass, integer, `None`,
and a custom object. Pre-EOF `b""` is a no-op; feed/end methods return exactly
`None`; finalize-before-both-EOF seals policy failure; repeated finalize returns
the same frozen tuple object; transient state is erased before the first result
escapes; and every feed/end call after finalization, including a wrong-type
feed, raises message-free `RuntimeError()` without changing the frozen result.
Feed-after-EOF or repeated EOF before finalization poisons the trace and returns
`None`. Post-finalization behavior takes precedence over type checking.

## Streaming framing

The sole reserved line grammar is:

```text
SIGRELAY_M8_023_DIAG_V1|<KIND>|<ID>\n
```

`KIND` is exactly `EVENT`, `BEGIN`, `OK`, or `FAIL`. `ID` is nonempty ASCII
`[A-Z0-9_]+` and belongs to the corresponding closed registry. LF is mandatory.
CR, NUL, non-ASCII, empty ID, extra separator/field, suffix, missing LF, or a
reserved line longer than 128 bytes including LF poisons the trace. At most 302
protocol lines and 38,656 protocol bytes may be accepted.

Chunk boundaries are semantically invisible, including one-byte chunks and
splits inside the prefix, kind, ID, and LF. The stderr framer retains at most
one possible reserved line, capped at 128 bytes. Ordinary nonprotocol stderr is
discarded bytewise without decoding, inference, or whole-line buffering. A
line-start prefix candidate that reaches the complete reserved prefix becomes a
protocol candidate and any malformed completion fails closed. At stderr EOF,
every nonempty exact proper prefix of the reserved prefix and every full prefix
without one valid LF-terminated completion is policy failure; a candidate that
diverged earlier is ordinary discarded noise.

Stdout is never a protocol source. It is scanned and discarded incrementally
without whole-line buffering. Any complete reserved prefix at stdout line start
poisons the trace, preventing provenance ambiguity. A proper partial prefix at
stdout EOF is discarded because stdout never supplies evidence. The policy retains neither
stdout nor stderr after classification. After poisoning, both feeds continue
bounded discard semantics so a later pipe adapter can drain safely without
accumulating content.

## Exact trace DFA

The only successful sequence is:

```text
EVENT TEST_ENTERED
EVENT BUILDER_ENTERED
104 × (BEGIN construction[i], OK construction[i])
EVENT CANDIDATE_RETURNED
EVENT COMPARATOR_ENTERED
44 × (BEGIN comparator[i], OK comparator[i])
EVENT COMPARATOR_RETURNED_OK
EVENT TEST_RETURNED_OK
EOF on both streams
```

The six event IDs and their order are fixed exactly as shown. Construction is
the checkpoint-1 ordered registry: the first three package phases, all P0 graph
and bootstrap phases, all P1 graph and bootstrap phases, and the frozen package
tail. Comparator order is the eight fixed comparator phases followed by the
four literal `ADDED` instances, each with its nine literal ordered classes.
The implementation materializes all 148 phase IDs literally; it may not create
them at runtime from a Cartesian product or caller data.

At each phase, only the exact same-ID `OK` or `FAIL` may follow its `BEGIN`.
Same-ID `OK` advances exactly one registry position. Same-ID `FAIL` seals
`TRACE_FAILURE` with that one ID. Every unknown kind/ID, mismatch, duplicate,
skip, restart, reorder, forward jump, event during an active phase, second
failure, or protocol line after a sealed success/failure poisons the trace.

EOF is valid only after the full success sequence or immediately after one
valid same-ID failure. EOF at any other position is policy failure. A successful
trace has exactly 302 protocol lines. Every valid failure is the exact required
prefix ending at one of the 148 active phases. The first failure is therefore
write-once mechanically rather than by best-effort inference.

## Future process-coupling precondition

This checkpoint does not select a command or classify child exits. Before any
later live attempt, the separately reviewed process-adapter contract must pick
and prove one exact capture-disabling/direct-delivery mechanism and all of the
following:

- the exact command, toolchain, one-test identity/selection, libtest routing,
  stderr wiring, and reserved-prefix provenance; literal `--nocapture` is the
  current candidate but is necessary rather than sufficient, and no command is
  changed or authorized by this checkpoint;
- stdout and stderr are drained concurrently and independently;
- only stderr feeds the protocol parser;
- any reserved-prefix line on stdout is policy failure;
- raw output is streamed and discarded rather than accumulated by
  `communicate()` or an equivalent whole-buffer API;
- finalization occurs only after child termination and EOF on both pipes;
- only exit `0` plus `TRACE_COMPLETE` may become a child-pass control result;
- only normal exit `101` plus `TRACE_FAILURE(id)` may become a
  child-test-failure result retaining `id`;
- every other normal exit/trace pairing is `DIAGNOSTIC_POLICY_FAILURE` with no
  ID. Exit `101` with no, partial, or invalid trace is not called an environment
  failure; `CHILD_ENVIRONMENT_FAILURE` would require a separate structured
  proof that the test process never began;
- spawn, environment, timeout, interruption, parent loss, pipe-read, reaping,
  supervisor, cleanup, and post-state failure retain no failure ID, and cleanup
  or post-state failure overrides and clears an earlier child diagnosis.

The direct-delivery premise and adapter are technical preconditions, not proof
of a successor and not authority to launch one.

## Static checker and mutation obligations

`check_stage3_diagnostic_trace_policy.py` is an isolated Python 3.9 checker.
Its only subprocess authority is replacement-resistant read-only
`/usr/bin/git --no-replace-objects` using canonical absolute `--git-dir` and
`--work-tree`, complete closed argv forms, NUL-delimited path parsing, and one
fixed sanitized Git environment/config with fsmonitor, hooks, aliases, pagers,
external diff, attributes, and optional locks disabled. It computes Git blob
IDs locally from raw bytes rather than invoking `git hash-object`. It has no
PATH lookup, shell, mutable Git, Cargo, Rust, project tool, network,
caller-selected or non-Git child environment, file-write, or arbitrary
child-launch authority.

It must fail closed unless it proves:

- exact branch, upstream, parent, ancestry, HEAD, index, worktree, path, blob,
  mode, and three-layout lifecycle closure: exact unstaged candidate, exact
  fully staged candidate with index/worktree equality, or clean immediate
  child;
- canonical Git directory, worktree, index, objects, config, attributes, and
  no replacement refs, alternates, hidden index flags, mixed staging,
  intent-to-add, aliases/hooks/pagers/external diff/fsmonitor, `.cargo`
  override, ignored governed material, symlink/hardlink/special/case alias,
  target/output, or environment override;
- exact four-path source construction and byte/mode immutability of every
  frozen path;
- policy raw hash, checker canonical self-hash, schema/README raw hashes, and
  exact whole-file schema/README construction from the parent;
- exact ordered JSON shape, key/type/value closure, no duplicate keys, and zero
  executable or authority-bearing field;
- literal registry equality and order extracted independently from the frozen
  generator/checkpoint-1 checker, with six events, 104 construction phases, 44
  comparator phases, and 148 unique phase IDs;
- exact framing, caps, terminal sealing, same-ID closure, bounded-discard rules,
  exact result tuples, stdout rejection, and future parser lifecycle semantics;
- unchanged historical counters, nonclaims, and zero live authority.

The checker never compiles, imports, or executes candidate policy material. Its
own fixed reference DFA consumes only the exact parsed literal object after
full data-shape and authority approval. No candidate string becomes code, an
attribute name, a filesystem path, a command, or a dynamic lookup.

Pure in-memory vectors and targeted mutations must cover at least:

- the exact success trace and all 148 valid first-failure prefixes;
- whole-stream, one-byte, every-line-boundary, and every-token split delivery;
- delete, duplicate, reorder, rename, replace, or insert every event/phase,
  wrong kind, wrong active ID, unknown ID, early/late/second FAIL, and protocol
  after success/failure;
- CRLF, missing LF, NUL, empty ID, extra field, lowercase, non-ASCII, a
  129-byte reserved line, a 303rd line, every proper-prefix length on both
  streams, and malformed reserved-prefix lines;
- static derivation of the 38,656-byte ceiling plus a cap/accounting mutation
  that reaches the cap validator; no impossible otherwise-valid runtime
  overflow vector is claimed;
- reserved-prefix stdout, prefix-like noise, and exactly 1,048,576 ordinary
  `X` bytes delivered in 4,096-byte chunks to prove bounded discard;
- feed after EOF, repeated EOF, finalize before either EOF, idempotent repeated
  finalize, post-finalize rejection without result mutation, and transient-
  state/result introspection after finalize;
- mutations weakening prefix anchoring, registry equality, ASCII/caps,
  same-ID closure, terminal sealing, stdout rejection, failure-ID clearing, or
  result-field closure;
- injected import/process/Cargo/Git/filesystem/environment/network/clock/RNG/
  signal/thread/output/persistence/marker/reservation/authorization/retry/
  resume/dynamic-code capability;
- schema, README, counter, parent, path, mode, hash, and frozen-authority
  mutations.

Each mutation must reach and fail at its named validator rather than a generic
earlier hash check. No vector or mutation may run Rust, call the builder or
comparator, launch a process, construct a candidate, or retain raw output.

## Exact schema and README construction

The implementation changes `source_stage` to exactly
`STAGE_3_DIAGNOSTIC_TRACE_POLICY_DATA_ONLY_NO_EXECUTION`. It inserts one new
`stage_3_diagnostic_trace_policy` object immediately after
`stage_3_diagnostic_instrumentation`, with keys in this exact order:

Paths in quoted blocks of this record are source-time paths; resolve them at `ref/m8-023-step3-frozen`.

```json
{
  "contract_parent_commit": "<REVIEWED_CONTRACT_COMMIT>",
  "state": "INERT_DECLARATIVE_POLICY_NO_LIVE_PARSER_NO_SUPERVISOR_NO_EXECUTION",
  "capability": "STRICT_JSON_TRACE_POLICY_PLUS_STATIC_CHECKER_NO_LIVE_AUTHORITY",
  "authorized_paths": [
    "tools/m8_022_application_suite_requalification_v5/schema/stage3_diagnostic_trace_policy.json",
    "tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_trace_policy.py",
    "tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json",
    "tools/m8_022_application_suite_requalification_v5/README.md"
  ],
  "policy_format": "sigrelay-m8-023-stage3-diagnostic-trace-policy-v1",
  "policy_sha384": "<96-lowercase-hex>",
  "static_checker_canonical_sha384": "<96-lowercase-hex>",
  "line_prefix": "SIGRELAY_M8_023_DIAG_V1",
  "line_kinds": ["EVENT", "BEGIN", "OK", "FAIL"],
  "structural_events": 6,
  "construction_phases": 104,
  "comparator_phases": 44,
  "maximum_line_bytes": 128,
  "maximum_protocol_lines": 302,
  "maximum_protocol_bytes": 38656,
  "trace_results": [
    ["TRACE_COMPLETE", null],
    ["TRACE_FAILURE", "EXACT_ALLOWLISTED_PHASE_ID_REQUIRED"],
    ["DIAGNOSTIC_POLICY_FAILURE", null]
  ],
  "candidate_policy_executed_by_checker": false,
  "checker_reference_dfa_present": true,
  "live_diagnostic_parser_present": false,
  "pipe_reader_or_adapter_present": false,
  "supervisor_present": false,
  "live_or_cargo_process_launch_capability": false,
  "generator_executions_delta": 0,
  "attempt_slots_delta": 0,
  "supervisor_owned_cargo_process_starts_delta": 0,
  "retained_successor_bytes_delta": 0,
  "historical_generator_executions": 2,
  "historical_successful_candidate_constructions": 1,
  "historical_successful_candidate_constructions_classification": "IMMUTABLE_HISTORICAL_SUBSTRING_HEURISTIC_NOT_STRUCTURAL_PROOF",
  "third_execution_authorized": false,
  "acceptance_claim": false,
  "ordinary_runtime_acceptance": false
}
```

`EXACT_ALLOWLISTED_PHASE_ID_REQUIRED` is policy notation, not an accepted
runtime ID; the checker proves that element 1 in an actual failure tuple must be
one member of the exact 148-ID union.

After the existing `locked_during_stage_3_second_execution` array, the schema
appends `locked_during_stage_3_diagnostic_trace_policy` with this exact value:

```json
[
  "test_execution",
  "generator_invocation",
  "candidate_construction",
  "live_diagnostic_parser",
  "supervisor",
  "live_process_launch",
  "cargo_start",
  "slot",
  "marker",
  "reservation",
  "eligibility",
  "authorization",
  "retry_resume",
  "output_retention",
  "qualification",
  "acceptance",
  "runtime_release"
]
```

The README is reconstructed as exactly
`parent_bytes + b"\n" + section_utf8_with_one_final_lf`. Because the parent
already ends in one LF, this creates exactly one blank line before the appended
heading. No other leading/trailing byte is permitted. The section has this
exact content, with only the three hash placeholders replaced:

```text
## Stage 3 diagnostic trace-policy data

This checkpoint adds one strict declarative JSON trace policy and one isolated
static/mutation checker. No live/deployable diagnostic parser or pipe reader is
added; the checker contains one fixed reference DFA used only on synthetic
in-memory vectors after exact policy-data approval. It adds no supervisor, CLI,
runtime I/O, live or Cargo process launch, slot, marker, reservation,
eligibility, persistence, or execution authority. The checker retains only its
closed read-only `/usr/bin/git` validation child. The policy contains the exact six events,
104 construction phases, 44 comparator phases, streaming limits, DFA closure,
and three fixed future result-tuple forms. Candidate policy material is never
executed.

Policy SHA-384: <POLICY_SHA384>. Checker canonical SHA-384:
<CHECKER_CANONICAL_SHA384>. Full schema raw SHA-384:
<SCHEMA_RAW_SHA384>. No Cargo, Rust test, generator, comparator, or
supervisor ran. Historical counters remain 2/2/2, the construction value 1
remains heuristic, and retained successor bytes and v5 qualification evidence
remain zero. Any live slot allocation/consumption and execution still requires
an owner decision.
```

Hash construction is acyclic and exact:

1. the policy contains no self/checker/doc hash and its raw SHA-384 is computed;
2. checker canonicalization zeroes only its own canonical-hash slot plus its
   schema- and README-hash slots, while retaining the real policy hash;
3. the checker canonical hash is computed and inserted into checker, schema,
   and README;
4. the full schema raw SHA-384 is computed and inserted into the checker and
   README, but not the schema itself;
5. the full README raw SHA-384 is computed and inserted only into the checker;
6. re-canonicalizing the checker must reproduce step 3, and the checker verifies
   every raw/canonical value from local bytes.

No other root key, historical object, lock array, introductory README text, or
line may change.

## Allowed validation and landing

The inert source checkpoint may run only:

1. the isolated static checker and its pure in-memory policy vectors/mutations;
2. exact diff, mode, Git-layout, and repository/index/filesystem snapshot
   checks;
3. independent semantic/FSM and checker/capability review.

No Cargo, rustc, Rust test, generator, comparator, consumed/new supervisor,
marker, reservation, project checker chain, or live-equivalent probe may run.
After final independent `SHIP`, land and push the exact four paths, rerun the
checker in the clean immediate-child state, and record a later docs-only
closure.

## Nonclaims and next gate

This checkpoint proves only that one frozen declarative policy and the checker's
fixed reference DFA classify supplied synthetic bytes as one exact trace or
policy failure. It does not prove pipe provenance, process execution, child success, candidate
return beyond the trace token, comparator truth, `897 + 72 = 969`, manifest or
path counts, a retained package, qualification, acceptance, or a successor.

It creates no supervisor, slot, marker, reservation, eligibility,
authorization, live/Cargo/non-Git process capability, retry/resume path, retained output,
evidence, or runtime/release authority. After its closure, separately reviewed
but unexecuted parser and one-way adapter/supervisor source may continue as
internal preconditions. The meaningful owner gate is allocation or consumption
of a fresh slot and authorization of the one live launch/execution.

## Independent review closure

Three independent read-only lanes reviewed the exact three-document contract:
streaming grammar/FSM, implementation/byte construction, and adversarial
authority/capability. Initial findings covered unsafe candidate-code execution,
governed filesystem scope, exact result/finalization and wrong-type behavior,
partial-prefix/EOF rules, nested JSON/raw serialization, checker-reference-DFA
truth, Git authority, schema/README/hash construction, physical modes, stale
task gating, reachable cap vectors, process-coupling nonclaims, and the exact
future owner gate. Every finding is handled in the final text.

Final verdicts are three `SHIP`. Findings pending: none. Findings rejected:
none. Review ran no project checker, Cargo, Rust, test, generator, comparator,
supervisor, marker, reservation, or execution.
