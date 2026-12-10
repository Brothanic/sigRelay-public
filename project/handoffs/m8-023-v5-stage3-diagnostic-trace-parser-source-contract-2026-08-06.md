# M8-023 v5 Stage 3 diagnostic trace-parser source contract

Date: 2026-08-06

Status: final `SHIP`

## Purpose and decision boundary

This checkpoint adds statically verified source for a pure in-memory parser of
the frozen Stage 3 diagnostic trace policy. The parser source may be decoded and
parsed only into checker-owned AST with `PyCF_ONLY_AST`; it is not bytecode-
compiled, imported, evaluated, invoked, or executed, connected to a pipe, or
used by a supervisor in this checkpoint. A later separately bounded runtime-qualification checkpoint must
hash-gate and execute this exact source against the frozen checker-owned oracle
before any adapter may depend on it.

The checkpoint is bounded, reversible internal work under the project owner's standing
direction to continue M8-023. It creates no product/privacy/protocol/durability
choice, cost, live state, process launch, or execution authority. No owner gate
exists at contract acceptance, source implementation, or static landing. The
genuine owner gate remains allocation/consumption of a fresh attempt slot and
authorization of one live Cargo/generator launch, or pausing recovery.

## Frozen parent and authority

The exact clean synchronized parent is
`acb8db39ecb8ae4d5a1bdcf29da04fbcd6f5c262`, with root tree
`0f896e04029b1706e56650755188f3f39cb95617` and v5 suite tree
`95e5c7f01535a7183abef9303dcff04b746f8a00`.

Frozen authority includes:

- policy blob `e18ecd3abe2b28faac88d7ab886f3007489dc38a`, raw
  SHA-384
  `09fef8d995e913698ec9e1083585a6f9df7ce280932542c9eb5d695cbbd5d6cb7616a0924cb45908366bc97a6253e3a7`;
- policy checker blob `b87d817e938f9901665eb23cc6f4c52470eb19d4`,
  canonical SHA-384
  `90a532f8a0f997725673ce0474cf17798ad4917efaa54ba10fe6e14a73b823db0f3a8f50b9d81e5b8f471dee66d9da64`;
- successor schema blob `66d17b5858bd687ad07e2a98cd4a79f3a5da99d5`;
- README blob `394e436a89f243173c845ed7f2ff944bf5680658`;
- generator blob `6c0084168565060bdaf7d1d7ea04796b1ca61b5c`;
- checkpoint-1 instrumentation checker blob
  `ba2c8cd3c1df45f08fc25ce30bbf2ba30d383ab9`;
- every Cargo/dependency, accepted-v4, fixture, codec, provider, historical
  checker/supervisor/result, and task-history object.

Historical attempt slots, supervisor-owned Cargo starts, and generator
executions remain `2/2/2`; successful construction remains the immutable
heuristic value `1`; retained successor bytes and v5 qualification evidence
remain zero. No retry, resume, qualification, acceptance, or ordinary/release
authority exists.

## Docs-only contract checkpoint

The reviewed contract commit must be the immediate single-parent child of
`acb8db39ecb8ae4d5a1bdcf29da04fbcd6f5c262` and may change exactly:

1. this new handoff;
2. `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`;
3. `project/board.md`.

All are regular single-link physical/Git `0644`. Review is read-only. No
project checker, Python parser/checker, Cargo, Rust, test, generator, comparator,
supervisor, marker, reservation, or probe may run while accepting this contract.

## Exact source checkpoint

The parser-source implementation is the immediate single-parent child of the
reviewed contract and changes exactly four regular single-link `0644` paths:

1. add
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/stage3_diagnostic_trace_parser.py`;
2. add
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_trace_parser.py`;
3. update
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json`;
4. update
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/README.md`.

The declarative policy and its checker remain byte-identical. The new static
checker proves the complete tracked repository index/tree, exact four-path
delta, full physical v5-suite inventory, full-index normal flags, exact local
Git control files, no mixed staging/hidden flags/ignored or untracked governed
material, and the same `.cargo`/target/symlink/hardlink/special/case/config
closure as the landed policy checker. It has no authority over external
historical markers.

## Parser module and public API

The parser module is Python 3.9 source with no shebang, encoding directive,
doc-test, main block, CLI, test hook, or top-level action. It contains exactly:

- private immutable bytes/string/integer/tuple literals;
- `__all__ = ("Stage3DiagnosticTraceParser",)`;
- one class named `Stage3DiagnosticTraceParser`, with no base class,
  decorator, metaclass, annotation, property, custom/user-defined descriptor,
  or nested class beyond Python-created method and slot descriptors;
- one exact canonical self-hash literal slot;
- no other public or mutable module state.

The class has an exact `__slots__` tuple and no `__dict__`. The checker binds
the slot list to only the bounded prefix/candidate buffers, line-start probes,
expected-sequence index, active/terminal state, line/byte counters, two EOF
flags, poison state, canonical failure ID, and frozen result tuple. It contains
no raw-trace, debug, path, command, policy, callback, process, or persistence
slot.

The exact public API is:

```python
class Stage3DiagnosticTraceParser:
    def __init__(self): ...
    def feed_stdout(self, chunk): ...
    def feed_stderr(self, chunk): ...
    def end_stdout(self): ...
    def end_stderr(self): ...
    def finalize(self): ...
```

The constructor takes no argument. There is no generic stream selector,
configuration/policy/registry/prefix/cap/path argument, reset, reuse, retry,
resume, callback, sink, state export, debug/repr, property, or extra public
method. The only private helpers are the template's `_check_open`, `_poison`,
and `_accept_line`.

## Zero-authority source capability

The parser has zero `import` and zero `from ... import` statements. It does not
open, import, parse, or otherwise read the policy JSON, schema, repository,
filesystem, environment, Git, or caller configuration. It embeds exact
immutable literals mechanically copied from the frozen policy and records the
frozen policy blob OID/raw SHA only as static provenance.

The source has no stdin/stdout/stderr operation, filesystem, environment,
subprocess, Cargo, Git, shell, network, clock, RNG, thread, signal,
serialization, persistence, cleanup, marker, reservation, eligibility,
authorization, process-terminal, retry/resume, reflection, dynamic import,
`eval`, `exec`, `compile`, callback invocation, or dynamic attribute/method
selection capability. It uses no regex, decoding, formatting, exception text,
or mutable module collection. No candidate byte/string or decoded candidate
value becomes a lookup key; only the bounded integer DFA index selects the next
literal `_EXPECTED` entry.

The checker rejects imports, decorators/metaclasses/bases, top-level calls,
dynamic code, `open`/`input`/`print`, `getattr`/`setattr`/`delattr`/`hasattr`,
`globals`/`locals`/`vars`/`dir`, `__import__`, caller invocation, arbitrary
AST nodes/operators/calls/attributes outside the exact template, dunder access
outside the exact class construction slots, extra
symbols, mutable globals, and every I/O/process/network/time/RNG/thread/signal/
persistence route.

## Exact embedded policy representation

The parser does not interpret a policy object at runtime. It embeds:

- prefix `b"SIGRELAY_M8_023_DIAG_V1|"`;
- line, protocol-line, and protocol-byte caps `128`, `302`, and `38656`;
- exact frozen policy blob OID and raw SHA-384;
- one immutable `_EXPECTED` tuple of exactly 302 literal entries.

Each `_EXPECTED` entry is exactly a three-tuple:

```text
(success_line_bytes, alternate_fail_line_bytes_or_None,
 canonical_failure_id_or_None)
```

The six event entries have no failure alternative. Each phase `BEGIN` entry has
no failure alternative. Each of the 148 phase `OK` entries has the exact
same-ID `FAIL` line and the canonical allowlisted string ID. The checker
independently synthesizes all 302 entries from the frozen JSON registries and
compares exact literal AST values/order. No phase/event ID is constructed from
a product, decoded input, caller data, mapping, attribute, or generic opcode.

## Canonical parser source renderer

The parser source is uniquely rendered from the following exact ASCII/LF
template. The only substitutions are `@@CONTRACT_COMMIT@@`, the reviewed
contract commit; `@@SELF_CANONICAL_SHA384@@`, initially 96 ASCII zeroes and then
the computed canonical parser SHA-384; and `@@EXPECTED_ENTRIES@@`, the exact
302-entry block described after the template. There are no tabs, CRs, trailing
spaces, encoding cookie, BOM, leading blank line, or extra comment, and there is
exactly one final LF.

```python
__all__ = ("Stage3DiagnosticTraceParser",)

_CONTRACT_COMMIT = "@@CONTRACT_COMMIT@@"
_POLICY_BLOB_OID = "e18ecd3abe2b28faac88d7ab886f3007489dc38a"
_POLICY_SHA384 = "09fef8d995e913698ec9e1083585a6f9df7ce280932542c9eb5d695cbbd5d6cb7616a0924cb45908366bc97a6253e3a7"
_SELF_CANONICAL_SHA384 = "@@SELF_CANONICAL_SHA384@@"
_PREFIX = b"SIGRELAY_M8_023_DIAG_V1|"
_MAX_LINE_BYTES = 128
_MAX_PROTOCOL_LINES = 302
_MAX_PROTOCOL_BYTES = 38656
_EXPECTED = (
@@EXPECTED_ENTRIES@@)


class Stage3DiagnosticTraceParser:
    __slots__ = (
        "_stdout_line_start",
        "_stdout_probe",
        "_stderr_line_start",
        "_stderr_probe",
        "_stderr_candidate",
        "_expected_index",
        "_protocol_lines",
        "_protocol_bytes",
        "_stdout_eof",
        "_stderr_eof",
        "_poisoned",
        "_terminal",
        "_failure_id",
        "_result",
    )

    def __init__(self):
        self._stdout_line_start = True
        self._stdout_probe = b""
        self._stderr_line_start = True
        self._stderr_probe = b""
        self._stderr_candidate = b""
        self._expected_index = 0
        self._protocol_lines = 0
        self._protocol_bytes = 0
        self._stdout_eof = False
        self._stderr_eof = False
        self._poisoned = False
        self._terminal = None
        self._failure_id = None
        self._result = None

    def _check_open(self):
        if self._result is not None:
            raise RuntimeError()

    def _poison(self):
        self._poisoned = True
        self._terminal = None
        self._failure_id = None
        self._stdout_probe = b""
        self._stderr_probe = b""
        self._stderr_candidate = b""

    def _accept_line(self, line):
        if self._poisoned:
            return None
        if self._terminal is not None:
            self._poison()
            return None
        if self._protocol_lines >= _MAX_PROTOCOL_LINES:
            self._poison()
            return None
        if self._protocol_bytes + len(line) > _MAX_PROTOCOL_BYTES:
            self._poison()
            return None
        if self._expected_index >= len(_EXPECTED):
            self._poison()
            return None
        expected_line, fail_line, failure_id = _EXPECTED[self._expected_index]
        if line == expected_line:
            self._protocol_lines += 1
            self._protocol_bytes += len(line)
            self._expected_index += 1
            if self._expected_index == len(_EXPECTED):
                self._terminal = "TRACE_COMPLETE"
            return None
        if fail_line is not None and line == fail_line:
            self._protocol_lines += 1
            self._protocol_bytes += len(line)
            self._terminal = "TRACE_FAILURE"
            self._failure_id = failure_id
            return None
        self._poison()
        return None

    def feed_stdout(self, chunk):
        self._check_open()
        if self._stdout_eof:
            self._poison()
            return None
        if type(chunk) is not bytes:
            self._poison()
            return None
        if chunk == b"":
            return None
        if self._poisoned:
            return None
        for value in chunk:
            if self._stdout_line_start:
                if value == _PREFIX[len(self._stdout_probe)]:
                    self._stdout_probe += bytes((value,))
                    if len(self._stdout_probe) == len(_PREFIX):
                        self._poison()
                        return None
                else:
                    self._stdout_probe = b""
                    self._stdout_line_start = value == 10
            elif value == 10:
                self._stdout_line_start = True
        return None

    def feed_stderr(self, chunk):
        self._check_open()
        if self._stderr_eof:
            self._poison()
            return None
        if type(chunk) is not bytes:
            self._poison()
            return None
        if chunk == b"":
            return None
        if self._poisoned:
            return None
        for value in chunk:
            if self._stderr_candidate != b"":
                self._stderr_candidate += bytes((value,))
                if len(self._stderr_candidate) > _MAX_LINE_BYTES:
                    self._poison()
                    return None
                if value == 10:
                    line = self._stderr_candidate
                    self._stderr_candidate = b""
                    self._stderr_line_start = True
                    self._accept_line(line)
                    if self._poisoned:
                        return None
            elif self._stderr_line_start:
                if value == _PREFIX[len(self._stderr_probe)]:
                    self._stderr_probe += bytes((value,))
                    if len(self._stderr_probe) == len(_PREFIX):
                        self._stderr_candidate = self._stderr_probe
                        self._stderr_probe = b""
                        self._stderr_line_start = False
                else:
                    self._stderr_probe = b""
                    self._stderr_line_start = value == 10
            elif value == 10:
                self._stderr_line_start = True
        return None

    def end_stdout(self):
        self._check_open()
        if self._stdout_eof:
            self._poison()
            return None
        self._stdout_eof = True
        self._stdout_probe = b""
        return None

    def end_stderr(self):
        self._check_open()
        if self._stderr_eof:
            self._poison()
            return None
        self._stderr_eof = True
        if self._stderr_probe != b"" or self._stderr_candidate != b"":
            self._poison()
        self._stderr_probe = b""
        self._stderr_candidate = b""
        return None

    def finalize(self):
        if self._result is not None:
            return self._result
        if not self._stdout_eof or not self._stderr_eof:
            self._poison()
        if self._poisoned:
            result = ("DIAGNOSTIC_POLICY_FAILURE", None)
        elif self._terminal == "TRACE_COMPLETE" and self._expected_index == len(_EXPECTED):
            result = ("TRACE_COMPLETE", None)
        elif self._terminal == "TRACE_FAILURE" and self._failure_id is not None:
            result = ("TRACE_FAILURE", self._failure_id)
        else:
            result = ("DIAGNOSTIC_POLICY_FAILURE", None)
        self._stdout_line_start = False
        self._stdout_probe = b""
        self._stderr_line_start = False
        self._stderr_probe = b""
        self._stderr_candidate = b""
        self._expected_index = 0
        self._protocol_lines = 0
        self._protocol_bytes = 0
        self._stdout_eof = False
        self._stderr_eof = False
        self._poisoned = False
        self._terminal = None
        self._failure_id = None
        self._result = result
        return self._result
```

The `@@EXPECTED_ENTRIES@@` renderer emits one ASCII source line per entry, in
frozen order, with four leading spaces and one trailing LF:

```text
    (b"<SUCCESS_LINE_WITH_BACKSLASH_N>", None, None),
```

or, for each phase `OK` entry:

```text
    (b"<OK_LINE_WITH_BACKSLASH_N>", b"<SAME_ID_FAIL_LINE_WITH_BACKSLASH_N>", "<CANONICAL_ID>"),
```

All protocol source lines are ASCII; `\n` is the only escape and is written as
two source bytes backslash+n inside the bytes literal. The checker derives the
302 success lines and 148 alternatives from the frozen policy registries and
does not use Python `repr` heuristics. Parser canonicalization requires exactly
one 96-lowercase-hex self slot and reconstructs the zero-slot template byte for
byte. The checker renders the complete expected parser source independently and
requires raw equality before AST validation.

## Exact streaming and lifecycle behavior

The source implements the already-frozen policy without reinterpretation:

- only `type(chunk) is bytes` is accepted; bytes subclasses are wrong types;
- every feed/end call before finalization returns exactly `None`;
- wrong type before finalization poisons and returns `None`;
- pre-EOF `b""` is an exact no-op;
- feed after EOF and repeated EOF before finalization poison and return `None`;
- finalize before both EOFs seals `("DIAGNOSTIC_POLICY_FAILURE", None)`;
- repeated finalize returns the identical frozen tuple object;
- every feed/end after finalization, including wrong type, raises message-free
  `RuntimeError()` before type checking and cannot mutate the result;
- finalization erases every transient buffer, probe, expected index, active/
  terminal state, counter, EOF flag, poison flag, and provisional failure ID
  before returning.

The only results are built-in immutable two-tuples:

```text
("TRACE_COMPLETE", None)
("TRACE_FAILURE", <one canonical static allowlisted ID>)
("DIAGNOSTIC_POLICY_FAILURE", None)
```

No dict/list/custom result, reason, malformed token, milestone, count, trace,
path, raw byte, or candidate value escapes. A valid failure stores only the
canonical static string attached to the current `_EXPECTED` entry, never bytes
from the candidate line. Poisoning clears every provisional failure ID.

Framing is bytewise with no decoding. Prefix recognition occurs only at stream
start or immediately after LF. Ordinary output is discarded incrementally;
stdout retains only bounded line-start prefix progress, and stderr retains at
most one 128-byte reserved candidate. A complete reserved prefix on stdout
poisons; a proper stdout prefix at EOF is discarded. A proper stderr prefix or
full incomplete reserved line at EOF poisons. CR, NUL, non-ASCII, wrong kind/
ID, extra field/suffix, missing LF, a 129-byte line, a 303rd protocol line, or
protocol-byte overflow poisons only after a line-start candidate completes the
reserved prefix. Bytes that diverge before the full prefix are ordinary binary
output and are discarded, including CR, NUL, and non-ASCII bytes.

The success DFA is the exact `_EXPECTED` sequence. A same-ID `FAIL` is valid
only at the current phase's `OK` entry and seals the first failure. Any unknown,
mismatch, duplicate, skip, reorder, early/late/second failure, or protocol token
after success/failure poisons and clears the ID. Success and failure both
require EOF on stdout and stderr.

## Static checker and non-execution boundary

`check_stage3_diagnostic_trace_parser.py` is isolated Python 3.9. Its only child
authority is the same complete closed replacement-resistant read-only
`/usr/bin/git --no-replace-objects` wrapper and fixed environment/config used by
the landed policy checker. It has no mutable Git, shell, PATH lookup, Cargo,
Rust, project tool, file write, network, caller-selected environment, arbitrary
child, or non-Git process capability.

The checker never bytecode-compiles, imports, executes, evaluates, or invokes
candidate parser source. It forbids direct `compile`, `import`, `importlib`,
`runpy`, `exec`, `eval`, `py_compile`, subprocess Python, and candidate
`sys.path` mutation. After raw hash/path authority approval it may decode exact
ASCII and call checker-owned `ast.parse`, which uses Python's AST-only compiler
front end but produces no candidate code object.

It must prove:

- exact parent/branch/upstream, three repository lifecycles, path/blob/mode/
  physical inventory, full-index flags, local Git controls, config/ignored/
  untracked/alias closure, and frozen authority;
- parser raw and canonical hashes, checker canonical self-hash, schema raw hash,
  README raw hash, and exact acyclic construction;
- exact top-level/module/class/method/signature/slot/statement/expression/call/
  attribute/literal AST template and zero-authority capability census;
- exact `_EXPECTED` equality/order against the frozen policy JSON and its
  frozen checker/generator authority;
- exact schema/README construction, historical counters/nonclaims, and zero
  live authority;
- that its own source has only the one fixed Git subprocess site and no parser-
  execution route.

The checker owns an independent reference DFA derived from the strictly parsed
frozen policy. Synthetic vectors run only against that checker-owned model,
never candidate parser source. This source checkpoint therefore proves exact
source/template/policy binding and reviewability, not runtime behavior.

## Static mutations and reference vectors

Targeted parser-source mutations must reach their named AST/template/capability
validator before any generic parser hash check. They include:

- prefix/cap/registry/entry/order/failure-ID/result/slot/API/signature drift;
- missing state erasure, same-ID closure, terminal clearing, EOF/type/finalize
  rule, stdout rule, line-start rule, or retention-bound source shape;
- constructor policy/config/path/callback argument, generic stream selector,
  reset/reuse/debug/property/extra public symbol;
- mutable globals, `__dict__`, raw-output/trace/reason/message retention;
- import or `from` import, CLI/top-level call, file/environment/process/network/
  time/RNG/thread/signal/callback/reflection/dynamic/persistence authority;
- checker import/compile/exec/eval/runpy/py_compile/subprocess-Python or non-Git
  child capability;
- parent/path/mode/hash/config/index-flag/frozen/schema/README/counter/nonclaim
  changes.

Repository/config/mode/capability mutations use the same pure fact validators
as the real path. Nested schema/JSON mutations use recursive ordered validators.
Every mutation has an exact expected failure class/message and cannot pass by
short-circuiting at an unrelated generic hash.

The checker-owned reference model runs the frozen success trace, all 148 valid
failure prefixes, every byte split of every unique protocol line, both EOF
orders, stdout/stderr interleavings, one-byte/line/token/mixed chunk schedules,
all grammar/DFA/type/lifecycle negatives, separate caps, result identity/
erasure, and 1 MiB ordinary-output discard. These vectors validate the frozen
policy/oracle only; they are not runtime evidence for candidate parser source.

## Hash construction

The acyclic hash sequence is:

1. parser canonicalization validates and zeroes only its one self-hash slot;
2. compute parser canonical SHA-384, insert it, then compute parser raw SHA-384;
3. checker embeds real policy and parser blob/raw/canonical hashes and zeroes
   only its own canonical slot plus schema- and README-hash slots;
4. compute checker canonical SHA-384 and insert it into checker/schema/README;
5. compute full schema raw SHA-384 and insert it into checker/README only;
6. compute full README raw SHA-384 and insert it into checker only;
7. recanonicalize parser/checker and verify every raw/canonical value locally.

The parser slot name is exactly `_SELF_CANONICAL_SHA384`. The checker hash
constants are exactly `PARSER_BLOB_OID`, `PARSER_RAW_SHA384`,
`PARSER_CANONICAL_SHA384`, `SELF_CANONICAL_SHA384`, `SCHEMA_RAW_SHA384`, and
`README_RAW_SHA384`. Every canonical slot is one literal 96-lowercase-hex
string and canonicalization validates then replaces only its assigned slot by
96 ASCII zeroes. Parser Git blob OID is computed locally from final raw bytes.

The successor schema changes `source_stage` to exactly
`STAGE_3_DIAGNOSTIC_TRACE_PARSER_SOURCE_STATIC_ONLY_NO_EXECUTION` and inserts a
`stage_3_diagnostic_trace_parser_source` object immediately after
`stage_3_diagnostic_trace_policy`. The new object has this exact ordered shape:

Paths in quoted blocks of this record are source-time paths; resolve them at `ref/m8-023-step3-frozen`.

```json
{
  "contract_parent_commit": "<REVIEWED_CONTRACT_COMMIT>",
  "trace_policy_closure_commit": "acb8db39ecb8ae4d5a1bdcf29da04fbcd6f5c262",
  "state": "STATIC_PARSER_SOURCE_AST_ONLY_NO_BYTECODE_OR_EXECUTION",
  "capability": "PURE_IN_MEMORY_PARSER_SOURCE_PLUS_STATIC_CHECKER_NO_LIVE_AUTHORITY",
  "authorized_paths": [
    "tools/m8_022_application_suite_requalification_v5/scripts/stage3_diagnostic_trace_parser.py",
    "tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_trace_parser.py",
    "tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json",
    "tools/m8_022_application_suite_requalification_v5/README.md"
  ],
  "policy_blob_oid": "e18ecd3abe2b28faac88d7ab886f3007489dc38a",
  "policy_raw_sha384": "09fef8d995e913698ec9e1083585a6f9df7ce280932542c9eb5d695cbbd5d6cb7616a0924cb45908366bc97a6253e3a7",
  "parser_blob_oid": "<40-lowercase-hex>",
  "parser_raw_sha384": "<96-lowercase-hex>",
  "parser_canonical_sha384": "<96-lowercase-hex>",
  "static_checker_canonical_sha384": "<96-lowercase-hex>",
  "parser_class": "Stage3DiagnosticTraceParser",
  "public_api": [
    "feed_stdout",
    "feed_stderr",
    "end_stdout",
    "end_stderr",
    "finalize"
  ],
  "maximum_line_bytes": 128,
  "maximum_protocol_lines": 302,
  "maximum_protocol_bytes": 38656,
  "result_tuples": [
    ["TRACE_COMPLETE", null],
    ["TRACE_FAILURE", "EXACT_ALLOWLISTED_PHASE_ID_REQUIRED"],
    ["DIAGNOSTIC_POLICY_FAILURE", null]
  ],
  "pure_in_memory_parser_source_present": true,
  "candidate_parser_ast_parsed": true,
  "candidate_parser_bytecode_compiled_imported_or_executed": false,
  "candidate_policy_executed": false,
  "checker_reference_dfa_present": true,
  "parser_runtime_qualified": false,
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
  "runtime_qualification_required_before_adapter": true,
  "third_execution_authorized": false,
  "acceptance_claim": false,
  "ordinary_runtime_acceptance": false
}
```

After the existing diagnostic-trace-policy lock array, append
`locked_during_stage_3_diagnostic_trace_parser_source` with this exact value:

```json
[
  "parser_bytecode_compilation",
  "parser_import_or_execution",
  "live_diagnostic_parser",
  "pipe_reader_or_adapter",
  "supervisor",
  "test_execution",
  "generator_invocation",
  "process_or_cargo_launch",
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

The README is exactly `parent_bytes + b"\n" + section_bytes`, where the parent
already ends in one LF and `section_bytes` begins with the heading and ends in
exactly one LF. Only the five placeholders are replaced:

```text
## Stage 3 diagnostic trace-parser source

This checkpoint adds exact import-free Python source for
`Stage3DiagnosticTraceParser` plus one isolated static checker. Candidate source
was decoded and parsed only into checker-owned AST; it was not bytecode-
compiled, imported, evaluated, invoked, or executed. The checker runs synthetic
vectors only against its own frozen reference DFA. No live parser, pipe reader,
adapter, supervisor, process/Cargo launch, slot, marker, reservation,
eligibility, persistence, or execution authority is added.

Parser blob: <PARSER_BLOB_OID>. Parser raw SHA-384: <PARSER_RAW_SHA384>. Parser
canonical SHA-384: <PARSER_CANONICAL_SHA384>. Checker canonical SHA-384:
<CHECKER_CANONICAL_SHA384>. Full schema raw SHA-384: <SCHEMA_RAW_SHA384>. A
separate hash-gated runtime-qualification checkpoint must execute this exact
source against the frozen oracle before any adapter may depend on it.
Historical counters remain 2/2/2, the construction value 1 remains heuristic,
and retained successor bytes and v5 qualification evidence remain zero. Any
live slot allocation/consumption and Cargo/generator execution still requires
an owner decision.
```

The checker constructs the exact schema object/key order, lock array, README
bytes, and hash slots from constants. No implementer-selected field, ordering,
wording, or whitespace is accepted.

## Allowed validation and landing

Only these may run:

1. the isolated static parser checker and its own source mutations/reference
   vectors;
2. exact diff, mode, Git lifecycle, and repository/index/filesystem snapshot
   checks;
3. independent parser-source/FSM and checker/capability review.

The parser source itself may not be bytecode-compiled, imported, executed,
evaluated, or invoked; only checker-owned AST parsing is allowed.
No policy checker/project checker chain, Cargo, Rust, test, generator,
comparator, supervisor, pipe adapter, marker/reservation, process-routing probe,
or live-equivalent action may run. After final independent `SHIP`, land/push the
exact four paths, rerun the static checker as the clean immediate child, and
record a docs-only closure.

## Required later runtime qualification

Before any adapter imports the parser, a separate reviewed internal checkpoint
must pin this exact physical path, blob, raw hash, and canonical hash; suppress
all bytecode cache writes with isolated `-B` or an equally exact no-cache
mechanism; load the exact already-verified byte buffer in a fresh closed
namespace without ordinary `sys.path` name search/fallback or hash-then-open
TOCTOU; instantiate the exact class internally rather than accept a caller
object/subclass/callback; and differentially run the same frozen oracle vectors
against it. That checkpoint
adds deliberate candidate-source execution but no pipe, subprocess, Cargo,
slot, marker, reservation, or generator authority. Failure does not authorize a
fix, retry, adapter, or live attempt outside its own reviewed boundary.

Qualification failure requires a new reviewed source checkpoint; it cannot be
patched in place or rerun under the same qualification checkpoint. Only after
exact runtime qualification may a later adapter hash-gate that same qualified
parser blob and deliver already-read
stdout/stderr byte chunks and EOF notifications through the five fixed methods.
Pipe concurrency/provenance, capture routing, child exits, timeout/reaping,
cleanup/post-state, and process result coupling remain outside this checkpoint.

## Nonclaims and next step

This checkpoint proves static source construction and policy binding only. It
does not prove parser runtime behavior, pipe delivery, process success,
candidate return, comparator truth, `897 + 72 = 969`, a successor, evidence,
qualification, acceptance, or ordinary/release readiness.

After closure, proceed internally to the separately reviewed hash-gated parser
runtime qualification. Do not stop for owner approval. The meaningful owner
gate remains allocating/consuming a fresh slot and authorizing one live Cargo/
generator execution.

## Independent review closure

Three independent read-only lanes reviewed the exact three-document contract:
parser/FSM semantics, implementation/byte construction, and adversarial
checker/capability. Initial findings required the canonical parser renderer,
exact slots/helpers/method bodies and entry serialization, literal schema/lock/
README/hash construction, accurate AST-only wording, reserved-prefix failure
scoping, and a stronger future no-cache/TOCTOU/runtime-identity boundary. Every
finding is handled in the final text.

Final verdicts are three `SHIP`. Findings pending: none. Findings rejected:
none. Review ran no parser, checker, project checker, Cargo, Rust, test,
generator, comparator, supervisor, marker, reservation, or execution.
