# M8-023 v5 Stage 3 diagnostic process-adapter contract

Date: 2026-08-25

Status: final `SHIP`

## Purpose

The exact Stage 3 diagnostic parser is now runtime-qualified. The next bounded
internal checkpoint is the missing stream adapter between two already-open
child pipes and that parser. This checkpoint is development infrastructure for
diagnosing one possible future v5 comparator attempt. It does not change
shipping sigRelay code, protocol assignments, privacy or security semantics,
or ordinary/release runtime disposition.

The adapter implementation checkpoint does not launch Cargo, Rust, a test, the
v5 generator, or any other child process. It creates no attempt slot, marker,
reservation, authorization, candidate, successor byte, evidence, or owner
output. A future live Cargo/generator launch remains a separate explicit owner
gate. The earlier disposable feasibility observation recorded below happened
before this checkpoint and is not an execution performed by it.

## Frozen inputs

- synchronized parent commit: `1ff1ac8`;
- parser blob: `cb85a1373d0606e93330bf4c71cfc4b797c66df5`;
- parser raw SHA-384:
  `fc0cbd7d0e739cd57cebcb89c0743469f84311f3010d3ad004ee091e318e4206c6158754490bee123625d3be816a5b59`;
- parser runtime-vector qualification: `PASS`, 130,916 cases;
- historical attempt slots / supervisor-owned Cargo starts / generator
  executions: `2/2/2`;
- retained successor bytes: `0`.

The existing consumed supervisor and both historical attempt records remain
immutable. The adapter must not import, call, wrap, or revive the consumed
supervisor.

## Direct-delivery premise

A disposable no-dependency Rust fixture was run outside the sigRelay
repository with the pinned Cargo executable
`/opt/homebrew/Cellar/rust/1.95.0/bin/cargo`, raw SHA-384
`adf352ad7bdd8a74bcfce9361ea488053bff5995d1a15704b22546aada799744a79a916f29838e5b5d4d7221c53fd3af`,
version `cargo 1.95.0 (f2d3ce0bd 2026-03-21) (Homebrew)`. The exact command was:

```text
/opt/homebrew/Cellar/rust/1.95.0/bin/cargo test --locked --offline --lib tests::route_probe -- --exact --test-threads=1 --nocapture
```

The fixture identities were:

- `Cargo.toml`: 110 bytes, SHA-384
  `e47b6fc9f36e2b7cafb02ea10ada1305ade95711151507aa870a4a2f86e964e6a2757ef0430db8be5db05a63deee4b1d`;
- `src/lib.rs`: 226 bytes, SHA-384
  `0d85903c941ee121c29b45ae9ae7f3c2b0c108f1b8fd0ad68158ba3971087ecc6694ecde14a3cb3338ec174c952f9bd4`.

The deliberately failing exact test emitted one reserved diagnostic line with
`eprintln!` and ordinary text with `println!`. The shell connected the Cargo
process's descriptor 1 directly to `route.stdout` and descriptor 2 directly to
`route.stderr`; there was no merge, tee, intermediate parser, or inherited
terminal capture.

Observed result:

- Cargo exit status: `101`;
- reserved-prefix lines on captured stdout: `0`;
- reserved-prefix lines on captured stderr: `1`;
- panic text was present on stderr;
- both streams contained ordinary runner/compiler text and were kept separate.

The fixture and its captured output were moved to Trash immediately after the
observation. It contained no sigRelay source, generator, candidate, profile
byte, credential, or user data. This observation establishes only that the
pinned Cargo/libtest combination with literal `--nocapture` preserved the
fixture's `eprintln!` reserved line on descriptor 2, kept it off descriptor 1,
and propagated the failing test as exit 101. It is not complete process-
coupling proof and did not spend or simulate a v5 generator attempt.

The exact prospective sigRelay command is:

```text
/opt/homebrew/Cellar/rust/1.95.0/bin/cargo test --locked --offline --lib generator::first_execution_comparator::accepted_v4_prefix_and_exact_v5_additions -- --exact --test-threads=1 --nocapture
```

It runs only from `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5` with the
future supervisor's separately frozen environment and direct, distinct
`stdout=PIPE` and `stderr=PIPE` descriptors. Reserved-line provenance remains
the frozen instrumented generator blob
`6c0084168565060bdaf7d1d7ea04796b1ca61b5c`, SHA-384
`380d36158afcb543ed01762b9d3ae87657d09c79d9df48e5d451c039a78ce98ae8d62486b72f3d8998d95c38a8fcf77d`.
This contract records that prospective command and wiring but does not
authorize or execute it. Complete process coupling remains pending the future
non-retryable supervisor review.

## Non-blocking adapter/control boundary

The implementation may add one private Python module and focused tests. The
module receives exactly two distinct, already-open pipe read descriptors:
stdout and stderr. It owns one fresh
`Stage3DiagnosticTraceParser` instance and exposes a private, non-blocking
stepwise state machine. It never retains control in a wait for child output.

Construction registers both descriptors with `selectors.DefaultSelector`.
Each `pump_ready()` call performs exactly one `selector.select(0)` and at most
one bounded `os.read` from each descriptor reported ready in that selector
turn, then returns control immediately. If both are ready, each gets one read
before either can get another. Stdout bytes feed only `feed_stdout`; stderr
bytes feed only `feed_stderr`.

A zero-length read is that exact stream's EOF: the descriptor is unregistered
and the matching parser end method is called exactly once. The other stream
remains independently pumpable. `note_child_exit(exit_status)` records one
exact normal child exit without finalizing the parser. Final classification is
available only after one exact child exit and both stream EOFs; otherwise the
query returns exactly `None`. This permits a future same-thread supervisor to
poll the child, enforce its own deadline/parent-loss policy, terminate/reap if
needed, and call one bounded drain step between control checks.

The adapter continues draining both streams after parser poisoning. It closes
its selector exactly once after both EOFs or immediately on adapter failure,
including setup, selector, read, parser-feed, EOF, and classification failures.
It never closes, duplicates, replaces, wraps, or changes blocking/inheritable
flags on either caller-owned descriptor. Reading bytes and selector
registration/unregistration are its only descriptor operations.

The adapter is deliberately not a standalone path-searching import. Its source
references `Stage3DiagnosticTraceParser` as one required namespace global. The
focused test loader, and later the reviewed supervisor loader, must first read,
hash-gate, compile, and execute the exact runtime-qualified parser bytes into a
fresh private namespace, then compile and execute the exact adapter bytes into
that same namespace. The namespace supplies no caller-selected parser class,
policy, registry, path, callback, or stream map. The adapter itself performs no
parser-file lookup, dynamic import, compile, or exec.

The maximum read chunk is 4,096 bytes. No raw output collection, decoded text,
line list, transcript, exception message, path, command, environment value,
timestamp, counter, or diagnostic history may be retained or returned. The
adapter must not use `communicate()`, threads, callbacks, async/event-loop
frameworks, temporary files, logging, print, stdin, signals, timers, or a
generic stream map.

`InterruptedError` from either selector polling or reading leaves the state
open and returns control for a later step. Invalid descriptors, selector
failure, other read failure, duplicate descriptors, wrong descriptor types,
parser lifecycle failure, duplicate child exit, or malformed exit value seals
one internal adapter-failure state. No exception object, message, context,
cause, raw error, errno, descriptor number, or prior diagnostic ID escapes or
is retained. The only eventual external result for that state is
`("DIAGNOSTIC_POLICY_FAILURE", None)` after the future supervisor has handled
termination/reaping and called the bounded terminalization seam.

The same private module contains one exact no-throw child-result classifier.
It accepts only `type(exit_status) is int` and an exact built-in two-element
tuple. The first tuple element must be an exact built-in string; the second
must be exactly `None` or an exact built-in string as required by the result
kind. Booleans, subclasses, tuple-like objects, wrong lengths, custom equality
or hash objects, and every malformed value return policy failure without
calling user code.

The authoritative failure-ID set is the exact ordered 148 non-`None` IDs from
the runtime-qualified parser namespace's frozen `_EXPECTED` tuple. Loader and
tests require exactly 148 unique exact built-in strings before the adapter
source executes. Classification is:

- exit `0` plus `("TRACE_COMPLETE", None)` ->
  `("CHILD_PASS", None)`;
- exit `101` plus `("TRACE_FAILURE", <one exact member of that set>)` ->
  `("CHILD_TEST_FAILURE", <same ID>)`;
- every other pairing -> `("DIAGNOSTIC_POLICY_FAILURE", None)`.

Every malformed input and every classifier-internal exception returns
`("DIAGNOSTIC_POLICY_FAILURE", None)`; classification never raises. The
classifier does not infer whether a test body, builder, comparator, or
environment phase began. Spawn, timeout, interruption, parent loss, reaping,
cleanup, post-state, and durable terminal-state handling remain future
supervisor responsibilities and always override/clear a diagnostic ID.

## Implementation and validation scope

The implementation checkpoint may change only:

1. add `scripts/stage3_diagnostic_process_adapter.py`;
2. add `scripts/test_stage3_diagnostic_process_adapter.py`;
3. update `schema/successor_contract.json`; and
4. update `README.md`.

Validation is deliberately ordinary and bounded:

- Python AST/bytecode syntax checks;
- deterministic scripted-selector/read tests, loaded through the exact
  parser/adapter hash gate above, for simultaneous-ready fairness, sustained
  output beyond ordinary pipe capacity, continued bounded drainage after
  parser poisoning, `InterruptedError` from selector and read, setup/select/
  read/feed/EOF failures, selector closure on every path, exactly-once stream
  ends, and malformed descriptor handling;
- real small-pipe tests for failure-prefix routing, stdout-prefix rejection,
  both EOF orders, caller-owned descriptor usability and unchanged descriptor
  flags after success/failure, with no child process or thread;
- the complete exact-type exit/trace classification matrix, including booleans,
  subclasses, wrong tuple lengths/types, unknown IDs, and custom equality/hash
  objects that must never be invoked;
- a source review confirming no child-launch, output-retention, thread,
  signal, timeout, persistence, slot, marker, reservation, or authorization
  capability;
- unchanged repository/index state outside the four paths; and
- one independent adversarial review before landing.

No bespoke full-repository self-hashing gate, VM, container, platform build,
Cargo command, Rust test, generator execution, or successor evidence is needed
for this adapter checkpoint. Those would add cost without testing this small
boundary.

## Stop conditions

Stop before implementation if review finds that the adapter would need to
launch or supervise a child, buffer raw output, accept a caller-selected parser
or stream map, mutate the consumed supervisor, or weaken fail-closed result
coupling.

After a reviewed implementation lands, stop at the next internal checkpoint:
the separately bounded launch-capable one-way supervisor/state source. The
adapter/control seam will already be non-blocking, but it will contain no
Popen, child poll/termination/reaping, clock, signal, deadline, slot, marker,
reservation, or durable state. Even a complete adapter does not allocate a
third attempt. The next genuine owner decision is still whether to spend one
additional non-retryable Cargo/generator attempt or pause v5 recovery.

## Independent review closure

The initial adversarial review returned `REVISE` with five findings: blocking
supervisor composition, incomplete exact-type/allowlist closure, incomplete
failure cleanup and descriptor ownership, insufficient stress/error tests, and
an overbroad direct-delivery claim. The corrected contract changes the adapter
to a bounded non-blocking state machine, closes all classifier inputs and the
148-ID authority, makes errors state-based and non-retaining, expands scripted
and real-pipe tests, and records the exact feasibility observation and future
command without treating either as execution authority.

Focused re-review returned final `SHIP`: 5 findings handled, 0 pending, and 0
rejected. Implementation may proceed only inside this contract.
