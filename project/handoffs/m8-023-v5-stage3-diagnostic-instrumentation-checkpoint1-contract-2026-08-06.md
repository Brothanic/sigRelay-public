# M8-023 v5 Stage 3 diagnostic-instrumentation checkpoint-1 contract

## Status and authority

`SHIP` / `HOLD_BEFORE_SOURCE`.

The project owner approved preparation and independent review of an exact docs-only
checkpoint-1 contract on 2026-08-06. This document is the resulting draft and
gains checkpoint authority only after independent `SHIP` and landing. Source
implementation additionally requires the later separate owner decision. This
document authorizes no source edit, diagnostic emission, Cargo command, Rust
test, generator or comparator execution, supervisor/state-machine work,
marker, reservation, eligibility transition, additional attempt slot,
candidate, retained byte, qualification, acceptance, or runtime/release
enablement.

After this contract receives independent `SHIP` and lands, stop for a separate
owner decision. Only that later decision may authorize the source checkpoint
defined below. Nothing in this document authorizes a third execution.

## Contract-checkpoint shape

The contract commit must be the immediate single-parent child of
`048ba2f60a9c34fbf2ca7822746abdfe4b757e8a` and change exactly:

- add this document;
- update `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`;
- update `project/board.md`.

The approved preconditions proposal remains byte-identical. The contract
checkpoint runs no project source checker, Cargo command, generator,
comparator, supervisor, probe, or mutation. Its only local gate is review of
the exact documentation diff and `git diff --check`.

## Immutable authority and history

The source contract is based on these exact objects at the approved parent:

- parent commit: `048ba2f60a9c34fbf2ca7822746abdfe4b757e8a`;
- parent root tree: `beafc7bb2190dc412b75c1b8509a4fd513aca918`;
- v5 suite tree: `a4aa2d6ea1ef3e3c7eb97579b8bf5efa3286808a`;
- accepted-v4 suite tree: `2666b7e24b60737904c56567a2973b85aafaa5bf`;
- accepted-v4 artifact tree: `d1702ae4cf813f56b977907febcf1555f3f03fee`;
- accepted-v4 manifest: `d5c59616608b7d373986e520721b4249fe9e0a2a`;
- v5 generator/comparator: `44f4c174fc7643aac21731ebca1279e6837246fe`;
- v5 `lib.rs`: `e87e10b8b300be106e3ce3d4bd2f585ec8459eea`;
- v5 codec: `e2b3c0d494c9ffbfe0ee358f19582a92b81b87ab`;
- v5 provider: `5074f36c8e6b3c3858f5f8181927c9e9d58302b1`;
- v5 `Cargo.toml`: `a226bf96d791b0883305611536ec5f86802cf484`;
- v5 `Cargo.lock`: `e2e88ce0bc89ae605499148801808275ecd5b9b6`;
- v5 README: `cb78a373f3cffd3962fa238d56c03fff843d695f`;
- v5 successor schema: `ec07f880369d06e28de23016e80b4da90544f14e`;
- comparator-reconciliation checker:
  `378f59d03ee4a1e7e0ea32fbc355b15a7c3f8c05`;
- consumed second-execution supervisor:
  `72304ad1acdc0e1539ed49bb316888e9b4b6dbf9`;
- approved preconditions proposal:
  `87d7b76de5f601a47d8f28e34fb0ac848725765b`.

Historical counters remain append-only truth: two attempt slots consumed, two
supervisor-owned Cargo starts, two generator executions, one construction
observation preserved only as a substring heuristic, zero retained successor
bytes, and zero v5 qualification evidence. Instrumentation must not reinterpret
or increment any of them.

## Separately owner-gated source checkpoint

If the project owner separately approves implementation of this reviewed contract, the
source checkpoint must be the immediate single-parent child of the reviewed
contract commit and may change exactly these four paths:

- modify
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/src/generator.rs`;
- add
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_instrumentation.py`;
- modify
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json`;
- modify
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/README.md`.

Every other path, file mode, blob, symlink state, and governed ignored or
untracked path is frozen. In particular `lib.rs`, codec, provider, fixtures,
dependencies, accepted v4, every prior checker, and the consumed supervisor
remain exact objects. Task, board, and handoff closure belong to a later
docs-only manager commit after the source checkpoint is reviewed.

## Observational-equivalence boundary

The source checkpoint adds test-compiled observability only. It may not change
package bytes, manifest bytes or order, comparator predicates or order, error
values/text, constants, fixtures, return values, control decisions, builder
reachability, test selection, or production compilation.

When every diagnostic write completes, each baseline operation must be
evaluated exactly once in its original order, with the original `Ok(T)` or
`Err(E)` value, type, and text forwarded unchanged. A diagnostic wrapper may
not catch panic, map/replace an error, allocate a dynamic diagnostic payload,
use a closure or dynamic dispatch, change a baseline borrow or drop scope, or
evaluate a baseline expression more than once. The sole equivalence exception
is diagnostic-emission failure: it may fail closed as
`DIAGNOSTIC_POLICY_FAILURE`, but may never turn failure into success or create,
retain, or write candidate material. Panic, OOM, and abort remain unknown.

The generator remains one private `build_package()` definition with exactly one
direct call, from the existing
`accepted_v4_prefix_and_exact_v5_additions` test. The retained-v4 self-test
remains builder-unreachable. There remain exactly two tests with the same names;
no new test, builder wrapper, builder alias, callback parameter, public item,
`#[ignore]`, binary, example, bench, integration test, doctest, build script, or
Cargo target is permitted.

The checker must remove only the reviewed `#[cfg(test)]` diagnostic
declarations, literal event calls, and exact diagnostic wrappers/callsites from
`generator.rs` and reconstruct blob
`44f4c174fc7643aac21731ebca1279e6837246fe` byte for byte. Region allowlisting,
AST similarity, formatting equality, or semantic claims without exact
reconstruction are insufficient. Mutation probes must demonstrate that a
semantic edit hidden beside an allowed call does not normalize away.

## Exact diagnostic line grammar

The only new output sink is test-only stderr. Each emission is one bounded
ASCII line with no carriage return and this exact grammar:

```text
SIGRELAY_M8_023_DIAG_V1|<KIND>|<ID>\n
```

`KIND` is exactly `BEGIN`, `OK`, `FAIL`, or `EVENT`. Every complete output line
must be assembled at compile time from string literals; runtime formatting,
concatenation, allocation, attacker/candidate-derived selectors, or free-form
suffixes are forbidden. IDs contain only `[A-Z0-9_]` and are drawn from the
closed registries below. No artifact path, Rust error text, candidate value,
byte, length, digest, counter, environment value, run ID, platform output, or
other dynamic data may appear. A protocol line is at most 128 ASCII bytes
including LF. A trace is at most 302 protocol lines and 38,656 protocol bytes.
The checker must derive the actual maxima from the literal registry and reject
any registry or emission whose derived maxima exceed those caps.

The only emission primitive is private test-only macro expansion to
`eprintln!(concat!(...))`, where `concat!` receives only the fixed prefix,
one literal `KIND`, and one literal registry `ID`. The closed instrumentation
shape is:

- `diag_event!(ID)` emits one literal `EVENT` line;
- `diag_phase_begin!(ID)` emits the phase's one literal `BEGIN` line;
- `diag_result!(ID, expression)` evaluates that one baseline `Result`
  expression exactly once without a closure, returns the identical `Ok(T)`, or
  emits the phase's literal `FAIL` before returning the identical `Err(E)` to
  the unchanged baseline `?` propagation;
- `diag_fail_return!(ID, original_error_expression)` is used at each governed
  explicit error-return path, emits literal `FAIL`, and returns the identical
  baseline error expression;
- `diag_phase_ok!(ID)` emits the phase's one literal `OK` line after its final
  successful baseline operation.

`PHASE_SITES` must record every governed propagating `Result` expression and
explicit error-return site, so every ordinary `Err` path in an active phase
emits exactly one `FAIL`. The macros may not introduce a closure, dynamic
dispatch, error mapping, duplicate evaluation, or borrow/drop-scope change. No
other sink, print macro, formatter, writer object, panic hook, or stderr API is
allowed.

For every fallible phase the event sequence is exactly one `BEGIN`, followed by
exactly one `OK` or `FAIL` for the same ID. At most one phase is active. The
first emitted `FAIL` is write-once; unwinding or an outer scope may not emit a
second failure. A panic, abort, allocation failure, stderr write failure,
missing/duplicate/reordered/unknown line, terminal child failure without
exactly one valid `FAIL`, or any event after failure/pass is not assigned a
guessed phase: a later supervisor must classify it only as
`DIAGNOSTIC_POLICY_FAILURE`.

## Structural event registry and order

The only `EVENT` IDs, in their only valid order, are:

1. `TEST_ENTERED`;
2. `BUILDER_ENTERED`;
3. the exact complete construction registry on success, or its exact prefix
   ending in the first same-ID `FAIL`;
4. `CANDIDATE_RETURNED`;
5. `COMPARATOR_ENTERED`;
6. the exact complete comparator registry on success, or its exact prefix
   ending in the first same-ID `FAIL`;
7. `COMPARATOR_RETURNED_OK`;
8. `TEST_RETURNED_OK`.

`CANDIDATE_RETURNED` means the existing builder returned its in-memory
`(Manifest, BTreeMap<...>)`; it does not mean retained evidence, construction
qualification, or acceptance. Structural events and phases are added only to
the existing v5 comparator test path. A later parser must extract only complete
lines beginning with the exact `SIGRELAY_M8_023_DIAG_V1|` prefix and enforce
this finite state machine, monotonically ordered phase registry, same-ID phase
closure, and one terminal outcome over those lines. An incomplete, malformed,
duplicated, reordered, or unknown protocol-prefixed line is policy failure.
Cargo, libtest, panic, and Rust error output without the protocol prefix is
never evidence: it must be discarded without parsing, inference, or retention.
Ordinary substring inference is forbidden.

A successful trace contains all 104 construction phases exactly once in the
combined order below, each as adjacent same-ID `BEGIN` then `OK`, before
`CANDIDATE_RETURNED`; then all 44 comparator phases exactly once in the order
below, each as adjacent same-ID `BEGIN` then `OK`, before
`COMPARATOR_RETURNED_OK`. A failing trace is an exact prefix of that registry
ending with the currently active phase's adjacent same-ID `FAIL`; it contains
no later phase, milestone, or event. A milestone cannot advance past an
omitted, duplicated, reordered, or incomplete phase. `TEST_RETURNED_OK` occurs
only after the complete successful comparator trace.
Failure before the first required phase, between completed phases, or after the
last phase `OK` without the next required structural event is
`DIAGNOSTIC_POLICY_FAILURE`, as is any restart, repeat, skip, or forward jump.

## Construction phase registry

The construction registry is exhaustive and ordered. `P0` and `P1` are fixed
literal scopes selected by the two existing `build_graph(Participant::...)`
calls; they are not runtime-formatted suffixes. The combined order is the first
three top-level phases below, every `P0` graph phase in the graph order below,
every `P1` graph phase in that same order, and then the remaining top-level
phases in their listed order.

Top-level package phases:

- `B_CENSUS_INPUTS`;
- `B_ASSIGNMENT_PACKAGE`;
- `B_ASSIGNMENT_PREFIX`;
- `B_GRAPH_P1_CENSUS` (after both graph phase sequences);
- `B_ROLE_MAP_P0`, `B_ROLE_MAP_P1`;
- `B_COMPLETED_INVITATION_P0`, `B_COMPLETED_INVITATION_P1`;
- `B_AUTH_GRAPH_P0`, `B_AUTH_GRAPH_P1`;
- `B_HPKE_GRAPH_P0`, `B_HPKE_GRAPH_P1`;
- `B_NESTED_PROOF_P0`, `B_NESTED_PROOF_P1`;
- `B_ROLE_MAP_VECTORS`;
- `B_INDEPENDENT_PROBES`;
- `B_FINAL_CENSUS`;
- `B_METADATA_ASSIGNMENT`;
- `B_METADATA_CORRECTION`;
- `B_METADATA_SUPERSESSION`;
- `B_METADATA_TYPED_CENSUS`;
- `B_METADATA_RECORDS_MANIFEST`.

For each graph, these materially distinct phases occur in the existing source
order, once with suffix `P0` and once with suffix `P1`:

- `B_G_REQUEST_TARGET_<P0|P1>`: request target and authenticated capability;
- `B_G_INVITATION_SEEDS_<P0|P1>`: reply-key commitment, prelude seeds, and
  invitation;
- `B_G_SEALED_INVITATION_<P0|P1>`: header, bucket, HPKE, and envelope digest;
- `B_G_REQUEST_REPLY_BINDINGS_<P0|P1>`: request/reply bindings and chat
  commitment;
- `B_G_COMPLETED_PRELUDES_<P0|P1>`: completed preludes and bootstrap instance;
- `B_G_CONTRIBUTIONS_<P0|P1>`: both contribution bundles/cores and completed
  responder projection;
- `B_G_INVITATION_POSSESSION_<P0|P1>`: possession core and authenticated
  wrapper;
- `B_G_BOOTSTRAP_REPLY_<P0|P1>`: payload, header, HPKE, and envelope digest;
- `B_G_TRANSCRIPT_<P0|P1>`: X-Wing/hybrid public commitments and transcript;
- `B_G_CONFIRMATION_PIN_<P0|P1>`: confirmations and `PinAck`;
- `B_G_HEADS_MANIFESTS_<P0|P1>`: sender-auth heads and receive-epoch manifests;
- `B_G_RECEIVE_POSSESSION_<P0|P1>`: plaintext, header, HPKE, and response;
- `B_G_READINESS_<P0|P1>`: sender/receiver readiness;
- `B_G_ACTIVATION_<P0|P1>`: proposal through endpoint finalization;
- `B_G_ESTABLISHED_MESSAGE_<P0|P1>`: established content, header, HPKE, and
  envelope;
- `B_G_BOOTSTRAP_CONTROL_<GRAPH>_<DIRECTION>_<CONTENT>`: the 26 fixed
  bootstrap-control carriers in the existing nested-loop order.

For bootstrap control, `GRAPH` is `P0` or `P1`; `DIRECTION` is
`P0_TO_P1` or `P1_TO_P0`; and `CONTENT`, in exact order for each direction, is
`CONTRIBUTION`, `TRANSCRIPT_CONFIRMATION`, `PIN_ACK`, `INITIAL_HEADS`,
`RECEIVE_POSSESSION_RESPONSE`, `READINESS`, `ACTIVATION_PROPOSAL`,
`ACTIVATION_ARMED`, `ACTIVATION_COMMIT`, `ACTIVATION_COMMIT_ACK`,
`OPEN_FINALIZATION`, `RECEIVE_MANIFEST`, or `RECEIVER_READINESS`. This is an
explicit registry of 52 literal IDs: 26 per graph. The checker must enumerate
those exact combinations and their source order; it may not accept a Cartesian
wildcard. Selection may use only exhaustive match arms over the fixed graph,
sender, recipient, and content constants. The ID may not be assembled at
runtime or include candidate data.

The source checker must contain a closed `PHASE_SITES` manifest keyed by every
registered phase ID. Each entry pins the exact baseline byte span or unique
before/after source anchors wrapped at that callsite, its occurrence count,
direct helper entrypoints, and grouping rationale. Each baseline callsite or
contiguous block appears in exactly one entry; every registry ID appears at its
exact required occurrence count. The manifest groups helper-contained errors
at the reviewed caller boundary and makes no claim to prove runtime dominance
or to distinguish internal helper sites through compile-only inspection.

The grouped fallible classes are codec/core construction, canonical
serialization, semantic validation, authenticated TBS construction, hybrid
sign/verify, authenticated re-encoding, HPKE info/AAD construction, seal/open,
ciphertext digest/core, envelope, bounded conversion, and explicit guard
failure. `ACTIVATION`, `INDEPENDENT_PROBES`, and each literal bootstrap carrier
are deliberate semantic-unit diagnoses: they trade inner-helper precision for
a closed, non-candidate-derived registry while still separating graph, role,
direction, carrier, and major comparator class. Any finer diagnosis is outside
checkpoint 1 and requires a separately reviewed contract revision. Existing
infallible indexing is not advertised as diagnosed; if it panics it remains
`DIAGNOSTIC_POLICY_FAILURE`.

## Comparator phase registry

After `COMPARATOR_ENTERED`, the exact ordered comparator phases are:

- `C_MANIFEST_CENSUS`;
- `C_V4_MANIFEST_READ`;
- `C_V4_MANIFEST_HASH_PARSE`;
- `C_V4_RECORD_AUTHORITY_AND_897_EQUALITY`;
- `C_V4_CENSUS`;
- `C_CANDIDATE_RECORD_CLOSURE`;
- `C_72_PATH_AND_ORDER_CLOSURE`;
- `C_976_COMPLETE_SET`.

Then each of the four literal `ADDED` instances, in existing array order, uses
the Cartesian product of that fixed instance and these nine ordered classes:

- instances: `P0_TO_P1_RECEIVE_MANIFEST`, `P1_TO_P0_RECEIVE_MANIFEST`,
  `P0_TO_P1_RECEIVER_READINESS`, `P1_TO_P0_RECEIVER_READINESS`;
- classes: `HEADER`, `CORE_DIGEST`, `INFO`, `AAD`, `KEY_PLAINTEXT`,
  `HPKE_RESEAL`, `HPKE_OPEN`, `CIPHERTEXT_DIGEST`, `ENVELOPE`;
- exact ID form: `C_ADDED_<INSTANCE>_<CLASS>`.

This yields exactly 36 added-carrier phases. IDs are selected from literal
match arms over the four fixed rows, never derived by uppercasing, formatting,
or copying `row.instance`. The retained-v4 readiness verifier emits nothing.
Existing candidate-map indexing must remain byte-identical after diagnostic
normalization. An indexing panic remains undifferentiated and a later
supervisor must classify it as `DIAGNOSTIC_POLICY_FAILURE`; changing it to a
checked lookup or otherwise changing its failure semantics requires a separate
semantic contract.

## Post-source capability census

After the source checkpoint, all of these must remain true:

- one library package and zero binary/CLI/build-script/example/bench/integration
  test/doctest targets;
- one private builder definition, one existing builder call, and two existing
  tests;
- the four accepted-v4 `fs::read` callsites remain the only filesystem reads;
- zero filesystem writes, Rust process/subprocess/Cargo launch, network,
  environment selection, thread spawn, clock, signal, marker, reservation,
  eligibility, execute/resume, filesystem/successor-output writer, candidate
  retention, or cleanup capability;
- no new RNG or crypto capability;
- exactly one new capability: bounded compile-time-literal diagnostic lines to
  test-only stderr;
- zero other output sink or writer beyond that exact test-only diagnostic
  stderr sink;
- no supervisor or diagnostic parser exists yet.

The schema and README changes describe this frozen private diagnostic contract
only. They may not claim evidence, qualification, acceptance, or execution
authority.

## Static checker and mutation obligations

The new checker is a source-static checker with no Cargo, Rust, project tool,
shell, or arbitrary child-launch capability. Its only subprocess authority is
replacement-resistant, read-only `/usr/bin/git` with a closed argv/env
allowlist sufficient to inspect ancestry, objects, HEAD, index, worktree,
configuration, attributes, file modes, and hidden index flags. It may not use
PATH lookup, shell evaluation, Git aliases/hooks/pagers, mutable Git commands,
or any subprocess not enumerated by the checker and its mutation probes. It
must fail closed unless it proves all of the following against the separately
owner-approved source checkpoint:

- exact parent, ancestry, HEAD, index, worktree, path, mode, and blob closure;
- no mixed staging, intent-to-add, skip-worktree/assume-unchanged flags,
  replacement objects, alternate object/index/worktree/config, `.cargo`
  override, symlink/hardlink/special-file/case alias, governed ignored or
  untracked material, target/output artifact, or environment override;
- all immutable anchors and the exact four-path source allowlist;
- byte-for-byte generator reconstruction after stripping only reviewed
  diagnostics;
- the test, builder, retained-v4 authority, comparator, and capability censuses;
- closed literal line/event/phase registries, exact order, one active phase,
  same-ID closure, write-once failure, and no dynamic diagnostic material;
- the exact closed `PHASE_SITES` source-span, occurrence, helper-entrypoint,
  grouping-rationale, wrapper, and callsite census;
- no output/event capability on the retained-v4 test path;
- README/schema truthfulness and no broadened authority.

Pure in-memory source mutations must each be rejected. At minimum, probes must
delete, duplicate, reorder, rename, dynamically format, or insert an event,
phase, ID, wrapper, fallible boundary, builder call/alias, test, output sink,
process/environment/filesystem-write capability, and semantic source token.
They must also inject a semantic edit inside an otherwise allowed diagnostic
region, change an `ADDED` instance/class mapping, bypass first-failure
write-once behavior, add retained-v4 emission, and weaken the normalizer.
Mutation probes may inspect bytes in memory only; they may not compile or run
the Rust source or construct a candidate.

## Allowed compile-only validation

After separate owner approval and source implementation, the only allowed
validation is, in this order:

1. the isolated static checker and its pure in-memory mutation probes;
2. `cargo fmt --all -- --check`;
3. `cargo check --locked --offline --lib`;
4. `cargo clippy --locked --offline --lib -- -D warnings`;
5. `cargo test --locked --offline --lib --no-run`.

Cargo validation must use fresh disposable Cargo home and target directories
outside the repository, with repository/index/filesystem equality proved
before and after and disposable state moved to Trash. No Rust test, doctest,
example, generator, comparator, supervisor, equivalent candidate-construction
probe, or other executable diagnostic path may run. Compilation is not
construction evidence.

## Failure semantics and retained diagnostic data

This checkpoint retains nothing. A later separately reviewed supervisor may
retain only validated structural tokens, exactly one allowlisted first-failure
ID for an in-test failure, and a coarse terminal status. It must discard raw
stderr/stdout, raw pipe bytes, Rust error text, candidate/package bytes,
digests, receipts, evidence, platform output, combiner roots, and owner output.

Pass, spawn/environment, supervisor, timeout/interruption, reaping, cleanup,
and post-state outcomes retain no test-failure ID. Unknown, missing, ambiguous,
or structurally invalid diagnostics are `DIAGNOSTIC_POLICY_FAILURE`, never a
best-effort diagnosis.

## Nonclaims and mandatory stop

Diagnostics do not prove that the builder returned, that accepted-v4 equality
or `897 + 72 = 969` held, that the manifest had 974 records, that the complete
projection had 976 paths, or that a successor exists. They create no retained
package, qualification evidence, accepted digest, attempt slot, ordinary
runtime authority, or downstream authorization.

After this contract lands with independent `SHIP`, M8-023 becomes
`blocked-on-owner`. The next viable owner choice is either to approve the
exact four-path source checkpoint above or pause v5 recovery. Even approval of
that source checkpoint must end after compile-only review and another mandatory
stop; supervisor design, an additional slot, and any execution each require
later, separate owner decisions.

## Independent review closure

Three fresh blind read-only lanes reviewed the exact docs-only contract: a
phase-map/implementability review, an authority/capability review, and an
adversarial policy-bypass review. Their initial findings were reconciled into
the current text, including the explicit 104/44-phase FSM, 52 literal
bootstrap-control IDs, exact output caps, reserved-prefix parsing, immutable
indexing semantics, read-only Git checker authority, implementable diagnostic
macros, observational-equivalence exception, and closed `PHASE_SITES`
obligation.

Final verdicts are three `SHIP`. Findings pending: none. Findings rejected:
none. All earlier findings are handled. Reviews ran no Cargo command, Rust test,
generator, comparator, supervisor, probe, mutation, or source change.
