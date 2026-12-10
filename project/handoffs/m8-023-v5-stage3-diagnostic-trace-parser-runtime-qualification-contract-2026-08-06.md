# M8-023 v5 Stage 3 diagnostic trace-parser runtime-qualification contract

Date: 2026-08-06

Status: final `SHIP`

## Purpose and decision boundary

This checkpoint qualifies the exact already-landed pure in-memory diagnostic
trace parser against an independent frozen runtime oracle. It deliberately
compiles the approved parser bytes to in-memory bytecode and executes them
ephemerally. The runtime runner does not import the parser, write bytecode or
cache files, register a module, connect a pipe, launch a child, invoke Cargo or
the generator, allocate a slot, create a marker/reservation, retain candidate
output, or create a live diagnostic parser or supervisor. The separate
non-executing static checker retains only the previously established fixed
read-only Git validation child; it has no runtime-runner or candidate-execution
authority.

This remains bounded internal work under the project owner's standing direction to
continue M8-023. It introduces no product, privacy, protocol, durability, or
live-attempt choice. No owner gate exists at contract acceptance, source
construction, source review, the one qualification observation, or landing.
The genuine owner gate remains allocation/consumption of a fresh attempt slot
and authorization of one live Cargo/generator launch, or pausing recovery.

## Frozen parent and authority

The exact clean synchronized parent is
`a5a22bc5f3614c4e392e867bad7b8f0cc4058e12`, with root tree
`51dc079ac4f13a530ebaa70d91544e5e5fc6afa5` and v5 suite tree
`673510922771f6c06237e723b2c7bb60117a5936`.

Frozen parser authority is:

- path
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/stage3_diagnostic_trace_parser.py`;
- regular single-link Git/physical mode `0644`;
- exact length `49,323` bytes;
- blob `cb85a1373d0606e93330bf4c71cfc4b797c66df5`;
- raw SHA-384
  `fc0cbd7d0e739cd57cebcb89c0743469f84311f3010d3ad004ee091e318e4206c6158754490bee123625d3be816a5b59`;
- canonical SHA-384
  `a835381fd7eb0f97c0fce4b0ad0e31d79d56f0322652a42e54fe1f30216add15c98fae22efcb63eba1703b21f2b1db7f`.

Additional frozen blobs are:

- trace policy `e18ecd3abe2b28faac88d7ab886f3007489dc38a`, raw SHA-384
  `09fef8d995e913698ec9e1083585a6f9df7ce280932542c9eb5d695cbbd5d6cb7616a0924cb45908366bc97a6253e3a7`;
- landed static parser checker
  `d8d9db6f0aa3c1f653a955502afbdd70be294656`, raw SHA-384
  `8ad49016f833812d2b4e76afbfde5bcb32b21458be4e4a23a6ec07f72fd1b2630b251935cc48306876bce252d0385859`;
- successor schema `da5dafa032a20d83f3e0178241b6155ecd03a02c`;
- README `a6b5113263d0df1b83cf451d49bffe065b80bb41`.

The old static parser checker is historical frozen authority only. Its clean
child lifecycle is bound to `b6fabfd -> 87bc82f`; this checkpoint must not
import, invoke, or reuse it as the new gate.

Historical attempt slots, supervisor-owned Cargo starts, and generator
executions remain `2/2/2`; successful construction remains immutable heuristic
value `1`; retained successor bytes remain zero. The runtime observation in
this checkpoint is parser-vector qualification only.

## Pinned interpreter

The only qualification invocation is:

Paths in quoted blocks of this record are source-time paths; resolve them at `ref/m8-023-step3-frozen`.

```text
/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9 -I -S -B $SIGRELAY_REPO_ROOT/tools/m8_022_application_suite_requalification_v5/scripts/qualify_stage3_diagnostic_trace_parser_runtime.py
```

It has no arguments, mode/filter selection, stdin protocol, caller-selected
path, or environment selector. The runner requires exactly:

- `sys.implementation.name == "cpython"`;
- `sys.version_info[:3] == (3, 9, 6)`;
- `sys.executable == "/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9"`;
- `sys.implementation.cache_tag == "cpython-39"`;
- isolated flag `1`, no-site flag `1`, optimize flag `0`, and
  `sys.dont_write_bytecode is True`.

The runner also opens that exact interpreter through the fixed root-directory
walk, requires regular single-link physical mode `0755`, length `102,352`, and
SHA-384
`e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b`.
This is intentionally exact host/interpreter-binary evidence. It is not a claim
about other Python builds.

## Docs-only contract checkpoint

The reviewed contract commit must be the immediate single-parent child of
`a5a22bc5f3614c4e392e867bad7b8f0cc4058e12` and may change exactly:

1. this new handoff;
2. `project/tasks/m8-023-implement-native-v2-application-suite-runtime.md`;
3. `project/board.md`.

All are regular single-link physical/Git `0644`. Contract review is read-only.
No parser, runtime runner, checker, Cargo, Rust, test, generator, comparator,
supervisor, marker, reservation, or runtime probe may run while accepting this
contract.

## Mandatory exact-source contract checkpoint

This architecture/qualification contract does not by itself authorize source
construction or parser execution. Its immediate next child is a second
docs-only exact-source contract changing only:

1. new
   `project/handoffs/m8-023-v5-stage3-diagnostic-trace-parser-runtime-qualification-source-contract-2026-08-06.md`;
2. the M8-023 task;
3. the board.

That source contract must promote, before any implementation edit:

- complete canonical ASCII/LF renderers for the runner and non-executing static
  checker, including exact imports, symbols, helpers, statement/expression/call
  shapes, self-hash slots, and final-LF rules;
- the complete immutable event/phase tables and every case-ID/setup/operation/
  assertion renderer described here;
- independently derived exact oracle expansion SHA-384, expanded byte count,
  aggregate input/API/generator totals, instance count, and peak live-material
  bound;
- the exact ordered schema object bytes, lock array, README bytes, hash slots,
  and acyclic substitution procedure;
- exact repository/cache snapshot facts, named mutation inventory/messages,
  terminal protocol, manager command, and PASS/FAIL landing procedures.

The source contract receives independent loader/oracle and checker/capability
review. It may not weaken any invariant in this architecture contract. No runner,
checker, parser, or runtime probe executes during that promotion. This extra
docs checkpoint removes implementer discretion without inventing an owner gate.

## Exact conditional implementation checkpoint

The implementation candidate is the immediate child of the reviewed exact-
source contract
and changes exactly four regular single-link `0644` paths:

1. add
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/qualify_stage3_diagnostic_trace_parser_runtime.py`;
2. add
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_trace_parser_runtime_qualification.py`;
3. update
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/schema/successor_contract.json`;
4. update
   `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/README.md`.

The parser, policy, landed parser checker, generator, Rust, Cargo/dependencies,
historical evidence, and every other path remain byte-identical.

The four-path candidate is conditional evidence and must not be committed or
pushed before runtime PASS. Construction, static validation, staging, and
independent review do not execute the runner or parser. After final source
`SHIP`, the exact four paths are fully staged; the non-executing static checker
must pass `FULLY_STAGED_CANDIDATE`; only then is the runtime runner invoked once.
On exact PASS, the non-executing checker must pass again with unchanged index,
worktree, modes, links, physical inventory, and cache inventory. Only then may
the four paths be committed and pushed. A clean immediate-child static PASS is
required after landing.

The schema/README PASS claim is therefore never committed before the observed
PASS. Runtime failure leaves no committed qualification claim and authorizes no
repair or rerun under this contract.

## Runtime runner authority

The runtime runner is fixed zero-argument Python 3.9 source. It has no CLI
parser, stdin read, subprocess, Git, Cargo, shell, network, environment read or
write, dynamic import, importlib, runpy, loader/spec, path search, `sys.path`
mutation, `sys.modules` registration, thread, signal, clock, RNG, callback,
plugin, persistence, output file, receipt file, bytecode cache, marker,
reservation, retry, or supervisor capability.

Its only filesystem authority is:

- read the fixed interpreter binary, its own fixed runner source, and the fixed
  parser through separate absolute-root directory-FD walks;
- inspect only the exact two suite cache paths
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/__pycache__` and
  `ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/__pycache__` for required
  absence before and after execution;
- emit one bounded ASCII terminal line to its inherited terminal streams.

It contains no general path-taking helper. It has no function accepting or
returning a caller parser object, class, subclass, factory, namespace, callback,
policy, registry, path, method name, stream selector, or expected result.

The runner does not enforce a timeout. A hard timeout would add subprocess,
signal, thread, or supervisor authority. Instead, the static checker proves the
exact finite case generators, loop bounds, input budgets, zero recursion, and
absence of unbounded control flow. Signal death or external termination is a
qualification failure, not retry authority.

## Single-buffer loader and TOCTOU closure

For each fixed file, the runner opens `/` first using
`O_RDONLY | O_DIRECTORY | O_CLOEXEC`, then walks every absolute component from
that root FD using `dir_fd` and
`O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW`. It opens the final file using
`O_RDONLY | O_CLOEXEC | O_NOFOLLOW`. No component or final file is opened by a
second pathname route.

The final FD must be a regular single-link `0644` file of exactly `49,323`
bytes. Pre-read and post-read `fstat` values for device, inode, size, mode,
link count, mtime-ns, and ctime-ns must be identical. One logical forward read
uses only that FD, never seeks or reopens, requests at most the exact remaining
byte count per syscall, requires progress on every nonterminal read, performs
at most `49,323` nonempty content reads, then performs one one-byte EOF probe. The
chunks are joined once into the final `parser_bytes`; that exact approved object
is later passed to `compile`. The interpreter and runner self-source use the
same one-FD bounded-read algorithm with their own exact sizes. All FDs are then
closed.

Before ASCII decoding, AST work, `compile`, or `exec`, the retained bytes must
pass:

1. local Git-blob construction equality;
2. raw SHA-384 equality;
3. exact one-slot canonical-self-hash validation and zeroing;
4. canonical SHA-384 equality.

The runner proves its own exact source length and zero-slot canonical SHA-384,
plus the interpreter binary identity. Its raw SHA-384 and Git blob cannot be
self-embedded without a cycle and are bound exclusively by the static pre/post
checker and manager terminal match. It then calls exactly:

```python
code = compile(
    parser_bytes,
    "<sigrelay-stage3-parser:cb85a1373d0606e93330bf4c71cfc4b797c66df5>",
    "exec",
    flags=0,
    dont_inherit=True,
    optimize=0,
)
exec(code, namespace, namespace)
```

That is the only candidate compilation and execution. The exact approved bytes
object is passed directly to `compile`; there is no decode/re-encode copy,
temporary file, import, name search, loader, stdin copy, or hash-then-open gap.
`-B` prevents disk bytecode cache; this contract truthfully records deliberate
in-memory bytecode construction.

The parser buffer path is TOCTOU-closed. The separate static-checker-to-runner
launch is not claimed to be atomic: concurrent local or privileged writers are
outside this checkpoint's threat model. Runner self-hash, terminal binding, the
fully staged preflight, and the immediate unchanged postflight detect accidental
drift; they are not a defense against a hostile concurrent local writer.

## Closed execution namespace and exact class identity

Before `exec`, the fresh namespace has exactly two keys:

```python
{
    "__name__": "_sigrelay_stage3_qualified_parser",
    "__builtins__": {
        "__build_class__": builtins.__build_class__,
        "bytes": bytes,
        "len": len,
        "type": type,
        "RuntimeError": RuntimeError,
    },
}
```

The private builtins dictionary is retained by the runner and its exact keys and
value identities must remain unchanged after module execution and every case.
It is never returned or otherwise exposed beyond the candidate's fixed
`__builtins__` reference. The runner module, `os`, `sys`, filesystem objects,
oracle objects, expected
values, audit state, and runner functions are never placed in candidate globals.
There is no `__file__`, `__package__`, `__spec__`, or `__loader__`.

After `exec`, the runner requires exact namespace key/value closure, including
exact immutable parser constants and provenance, while never deriving oracle
expectations from candidate globals or `_EXPECTED`. The exact class must satisfy:

- `type(cls) is type`;
- name `Stage3DiagnosticTraceParser`;
- module `_sigrelay_stage3_qualified_parser`;
- qualname `Stage3DiagnosticTraceParser`;
- bases exactly `(object,)` and MRO exactly `(cls, object)`;
- exact `__slots__`, class-dictionary keys, function set, signatures, function
  globals identity, and Python-created descriptors;
- no `__dict__`, base substitution, subclass, decorator, annotation, property,
  custom descriptor, nested class, caller object, or callback.

Every vector receives a fresh internally constructed instance and requires
`type(instance) is cls`. The runner drives only the five fixed API methods via
retained exact class functions. Candidate data never selects a lookup, path,
method, expected value, case, or subsequent action.

## Independent oracle and case-stream binding

The runner embeds immutable literal event and phase registries independently
from the candidate. The non-executing static checker cross-checks those literals
against the frozen policy JSON, generator authority, and landed parser checker.
There is no second JSON oracle file. Candidate `_EXPECTED`, globals, class,
instances, results, or observed values never construct oracle expectations.

The runner includes an independent pure reference DFA and closed expected-result
enumerations. Each case is generated lazily in exact category/order and fed as
identical operations to a fresh reference instance and fresh candidate instance.
Both results must also equal the case's independently fixed expected tuple.

Before candidate compilation, the runner expands the entire ordered case stream
without retaining it, proves the exact count `130,916`, and computes a canonical
SHA-384 expansion digest. The same deterministic generator is recreated after
candidate module execution and must end at the same count/digest while driving
the reference and candidate.

The digest stream is exactly:

1. magic `b"SIGRELAY_M8_023_RUNTIME_ORACLE_V1\x00"` once;
2. each case record in ordinal order;
3. trailer `b"\x00END" + u32be(130916)` once.

Each case record is self-delimiting and contains, in order:

- ordinal `u32be`, with real cases numbered `1..130916`;
- category byte `0x01..0x07` in the inventory order below;
- case-ID length `u16be`, then strict ASCII case-ID bytes;
- assertion mask `u32be`;
- expected-result byte: `0x00` policy failure, `0x01` complete, `0x02`
  trace failure;
- phase index `u16be`, or `0xffff` when absent;
- setup count `u16be`, followed by setup records;
- operation count `u32be`, followed by operation records.

Setup records are three fields: tag byte, slot byte, `u32be` value. Tags are
`0x20` expected-index, `0x21` protocol-lines, and `0x22` protocol-bytes. They
apply identically to the exact corresponding candidate and reference slots.
No other white-box mutation is permitted.

Operation tags are:

- `0x01` feed stdout bytes and `0x02` feed stderr bytes, followed by `u32be`
  length and payload;
- `0x03` feed stdout typed and `0x04` feed stderr typed, followed by one type
  byte: `0x01` exact `str("x")`, `0x02` `bytearray(b"x")`, `0x03`
  `memoryview(b"x")`, `0x04` integer `1`, `0x05` `None`, `0x06` one fixed empty
  custom-object instance, `0x07` one fixed `bytes` subclass containing `b"x"`;
- `0x05` end stdout, `0x06` end stderr, `0x07` finalize;
- `0x08` construct with positional integer `1`, `0x09` construct with keyword
  `unexpected=1`, and `0x0a` assert instance has no `__dict__`.

Assertion-mask bits are: `0x0001` feed/end returns exactly `None`; `0x0002`
fixed result equality; `0x0004` exact built-in result component types; `0x0008`
repeat-finalize identity; `0x0010` exact erasure; `0x0020` exact post-finalize
`RuntimeError`; `0x0040` poisoned before EOF; `0x0080` not poisoned before EOF;
`0x0100` exact `TypeError` construction rejection; `0x0200` no `__dict__`;
`0x0400` class/namespace/builtins post-state unchanged. No reserved bit may be
set. The static checker independently renders every record and digest.

The runtime runner and static checker embed the final expansion SHA-384; the
schema and README record it. Any count, order, ID, operation, payload, expected
tuple, assertion mask, or digest drift fails before candidate compilation.

## Exact runtime vector inventory

The ordered inventory is:

1. **Canonical schedules — `1,490`:** trace `000` is the exact 302-line
   success; traces `001..148` are same-ID failures in construction-then-
   comparator phase order, ending at the matching FAIL. For each trace, schedule
   order is whole, line, field-token, one-byte, mixed; EOF order is
   stdout-then-stderr then stderr-then-stdout. Field-token feeds each line as
   exact chunks `PREFIX`, `KIND`, `b"|"`, `ID`, `b"\n"`. Mixed sizes are
   `(1, 2, 7, 31, 3, 64, 5, 127, 11)`, restarting at index zero for each trace.
   IDs are `C/<trace:03d>/<W|L|F|B|M>/<OS|SO>`.
2. **Every internal protocol-line split — `58,892`:** all 302 success lines then
   148 alternate FAIL lines; cut order is ascending `1..len(line)-1`, then both
   EOF orders. A success cut feeds the full success prefix, the two cut pieces,
   then full success suffix. A FAIL cut feeds the exact valid trace through its
   BEGIN, the two FAIL pieces, then EOF. Empty surrounding chunks are omitted.
   The fixed census is `19,675 + 9,771 = 29,446` cuts. IDs are
   `S/<S|F>/<line:03d>/<cut:03d>/<OS|SO>`.
3. **True stream interleavings — `37,846`:** for each canonical trace, split
   stderr at offsets `floor(n/4)`, `floor(n/2)`, and `floor(3n/4)` into four
   ordered nonempty chunks, followed by stderr EOF. Pair with stdout chunks
   `b"ordinary\x00-A\n"`, `b"SI\xff-B\n"`,
   `PREFIX[:-1] + b"X\r-C\n"`, and `b"tail\x00\xff\r-D\n"`, followed by stdout
   EOF. Enumerate `itertools.combinations(range(10), 5)` lexicographically;
   chosen positions receive the five stderr operations and unchosen positions
   receive stdout, each in original order (`149 * 252 = 37,548`). Append one
   weave per canonical trace under each EOF order: split every stderr line at
   `floor(len(line)/2)`, feed its first half, feed stdout
   `b"interleave\x00\xff\r\n"`, then its second half (`298`). IDs are
   `I/M/<trace:03d>/<merge:03d>` and `I/W/<trace:03d>/<OS|SO>`.
4. **DFA/order negatives — `7,834`:** ordered delete, duplicate, rename,
   replace, insertion for each of 302 tokens (`1,510`); 301 adjacent swaps;
   each token changed to each other kind in `EVENT, BEGIN, OK, FAIL` order
   (`906`); each token changed to the next different ID in the cyclic ordered
   union of the six event IDs then 148 phase IDs (`302`); EOF after success
   prefixes of lengths `0..301` (`302`); after each of 148 failure terminals,
   append in order exact lines `EVENT|TEST_ENTERED`, the same FAIL line,
   `BEGIN|B_CENSUS_INPUTS`, and `OK|B_CENSUS_INPUTS` (`592`); append those same
   four lines after success (`4`). Rename appends `_X`; replace and insertion use
   `EVENT|UNKNOWN`. Run the entire `3,917`-case order under OS then SO EOF, for
   `7,834`. IDs are `D/<OS|SO>/<class>/<token-or-terminal:03d>/<variant:02d>`.
5. **Framing/binary — `24,750`:** exact grammar negatives; all proper prefix and
   first-line incomplete lengths; stdout partial/complete-prefix rules; mid-line
   anchoring; exhaustive divergence; fixed 1 MiB discard. For each EOF order,
   first run these `135` cases:
   - 17 grammar payloads in order: CRLF; NUL in kind; NUL in ID; empty kind;
     empty ID; extra field; suffixed ID; lowercase kind; lowercase ID;
     non-ASCII kind; non-ASCII ID; hyphenated ID; spaced ID; unknown kind;
     unknown ID; exact 128-byte candidate; exact 129-byte candidate. Each is one
     complete stderr line beginning with PREFIX and deterministic `A` padding
     where needed.
   - stderr proper prefixes `PREFIX[:1]..PREFIX[:23]`; first valid-line suffix
     lengths `0..18` after a complete PREFIX; stdout partial prefixes
     `PREFIX[:1]..PREFIX[:23]`; one stdout complete PREFIX.
   - for each `k=0..23`, on stderr then stdout, feed
     `b"M" + PREFIX[:k] + PREFIX + b"\x00\xff\r\n"` before the canonical success
     on stderr. The leading `M` proves every later same-line prefix is ordinary.
   - four exact 1 MiB payloads: stream stderr then stdout, content ASCII then
     binary. ASCII is `b"X" * 1_048_575 + b"\n"`; binary is repetitions of
     `b"\x00\xff\rBINARY"`, truncated to `1_048_575`, plus `b"\n"`; feed in
     exact 4,096-byte chunks before canonical success.

   Then, for prefix position `0..23`, alternative byte `0..255` except the
   matching PREFIX byte, stream stderr then stdout, and EOF OS then SO, feed
   `PREFIX[:position] + bytes((alternative,)) + b"ordinary\n"` before canonical
   success. This is `24 * 255 * 2 * 2 = 24,480`; together with `135 * 2` it is
   `24,750`. IDs preserve precisely those nesting orders.
6. **Cap branches — `7`:** public 127/128/129-byte candidates plus exact
   runner-owned white-box probes. Public lines are PREFIX + `b"EVENT|"` + `A`
   padding + LF to exact total length and must policy-fail. Line-accept sets
   expected index/line count to `301/301`, feeds expected entry 301, and requires
   not-poisoned plus complete after EOF. Line-overflow uses `301/302` and requires
   poison. Byte-accept sets `0/(38656-len(entry0))`, feeds entry 0, and requires
   not-poisoned before EOF; byte-overflow adds one and requires poison. Candidate
   and reference receive identical setup records; no other slot is inspected or
   changed before the universal result/erasure gates.
7. **Lifecycle/type/identity/erasure — `97`:** both feeds and seven wrong types,
   at initial, partial-prefix, and terminal-success timing (`42`); empty bytes on
   both streams at initial, partial-prefix, complete-terminal, and failure-
   terminal timing (`8`); feed-after-EOF on both streams using exact bytes,
   empty bytes, and exact str (`6`); repeated EOF on both streams (`2`);
   premature finalize with neither EOF, stdout-only EOF, and stderr-only EOF in
   initial, success-terminal, and failure-terminal state (`9`); the eight
   post-finalize operations—stdout/stderr feed with `b"x"`, `b""`, and exact
   str, then both ends—across complete, failure, and policy-failure results
   (`24`); one exact result/identity/erasure case per result class (`3`);
   positional and keyword constructor rejection (`2`); one combined no-
   `__dict__` and exact `None` feed/end return case (`1`). Type values and
   operation encodings are the fixed tags above.

The exact total is `130,916`. Maximum canonical success input is `19,977`
bytes; total failure-trace bytes are `1,462,768`; maximum per-case input is
`1,068,553` bytes; maximum byte-feed calls in one case are `19,977`, followed by
at most two EOF and two finalize calls; maximum candidate transient retained
input is `152` bytes: a 129-byte stderr candidate immediately before poison may
coexist with a 23-byte stdout proper-prefix probe. The full two-pass digest plus reference/candidate run is
hard-bounded to fewer than `500,000,000` generator iterations, `100,000,000`
candidate/reference API calls, `16,000,000,000` fed/serialized bytes, and
`1,100,000` live case-material bytes. The static checker derives tighter exact
totals from the canonical renderer and proves they remain below every bound.
Cases are
generated and discarded one at a time; no expanded corpus, trace, output, or
candidate value is retained.

## Result, identity, and post-state gates

For every ordinary case:

- feed/end returns are exactly `None` where specified;
- `type(result) is tuple`, length is two, status/failure strings are exact
  built-in strings, and any failure ID is in the independent 148-ID allowlist;
- reference, candidate, and fixed expected tuple agree;
- a second `finalize()` returns the identical result object;
- all transient slots are erased to the exact contracted values;
- class dictionary, namespace, restricted builtins mapping, `sys.path`, and
  `sys.modules` remain unchanged.

The exact erased values are `_stdout_line_start=False`, `_stdout_probe=b""`,
`_stderr_line_start=False`, `_stderr_probe=b""`, `_stderr_candidate=b""`,
`_expected_index=0`, `_protocol_lines=0`, `_protocol_bytes=0`,
`_stdout_eof=False`, `_stderr_eof=False`, `_poisoned=False`, `_terminal=None`,
`_failure_id=None`, and `_result is result`. Complete and policy-failure results
require `result[1] is None`. Dedicated post-finalize cases require
`type(error) is RuntimeError`, `error.args == ()`, and unchanged result identity.
Constructor misuse requires exact `TypeError` type without serializing message
text.

The runner proves only its fixed interpreter/self/parser identities, exact cache
absence, `sys.path`, `sys.modules`, namespace, builtins, and candidate state.
Repository/index/config/full-physical pre/post facts belong exclusively to the
non-executing static checker run immediately before and after qualification. No
`__pycache__`, `.pyc`, output file, receipt, marker, reservation, or evidence
file may appear. The externally invoked process is the qualification process
itself; the runner has zero child-process launch capability.

## Closed terminal protocol

PASS emits exactly one stdout line, zero stderr bytes, and exit status `0`:

```text
SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V1|PASS|PARSER=cb85a1373d0606e93330bf4c71cfc4b797c66df5|RUNNER=<96-lowercase-canonical-sha384>|PYTHON=e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b|ORACLE=<96-lowercase-hex>|CASES=130916
```

FAIL emits zero stdout bytes, one bounded stderr line, and exit status `1`:

```text
SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V1|FAIL|CASE=<six-decimal-ordinal>|REASON=<CLOSED_REASON>
```

Closed reasons are `INTERPRETER`, `AUTHORITY`, `LOADER`, `HASH`, `ORACLE`,
`COMPILE`, `NAMESPACE`, `CLASS_IDENTITY`, `CASE_OPERATION`, `CASE_RESULT`,
`RETURN_VALUE`, `RESULT_SHAPE`, `RESULT_IDENTITY`, `POST_FINALIZE`,
`STATE_ERASURE`, `POST_STATE`, and `INTERNAL`. No exception text, traceback,
candidate byte/value, raw output, path, or mutable state is emitted.

Pre-case failures use sentinel `CASE=000000`; real cases use `000001..130916`.
The top level contains all `BaseException`, maps it to a closed reason without
printing exception text, and exits `1`. An abnormal exit, signal, malformed or
extra terminal byte, PASS/nonzero mismatch, or FAIL/zero mismatch is
qualification failure. The manager independently matches parser, runner,
interpreter, oracle, and case-count fields to the staged authority.

The runner stops at the first failure. It performs no per-case retry or
continued sampling.

## Non-executing static checker

`check_stage3_diagnostic_trace_parser_runtime_qualification.py` is invoked only
with the same fixed framework Python path plus `-I -S -B` and its one fixed
absolute script path. It never imports, compiles, executes,
evaluates, or invokes the parser or runtime runner. It may decode the runner and
parse it only into checker-owned AST after exact raw/hash/path approval.

Its only child authority is one closed replacement-resistant read-only
`/usr/bin/git --no-replace-objects` wrapper with fixed argv/env/config. It proves:

- exact parent/branch/upstream and unstaged, fully staged, or clean-immediate-
  child lifecycle;
- exact four-path delta, full tree/index/physical inventory, modes/links,
  ignored/untracked/config/alias/index-flag closure, and frozen blobs;
- exact runner source/AST/call sites/constants/vector inventory/finite loops,
  interpreter flags, loader/FD flow, namespace/class/result/post-state gates,
  output protocol, and zero forbidden capability;
- exact policy/oracle registry equality and independent expected-result source;
- exact runner raw/canonical/blob, checker canonical, schema raw, README raw,
  oracle expansion digest, and acyclic construction;
- that its own source has only the fixed Git child and no candidate/runtime
  execution route.

Its pure synthetic mutations must reach exact named validators/messages for all
contracted invariants, including removal or weakening of `-I/-S/-B`, interpreter
identity, a second read/reopen, path import/loader/sys.path/sys.modules, nofollow/
dirfd/mode/link/size/stability/hash checks, expanded builtins, separate exec
globals/locals, caller class/object/subclass/callback, candidate-derived oracle,
weak result types, identity/erasure/post-state, vector counts/order/digests,
unbounded loops/recursion, timeout/thread/signal/process authority, output/write/
cache/persistence, repository lifecycle, config/index/mode/frozen authority,
schema/README counters and nonclaims.

## Schema and README truth boundary

The historical `stage_3_diagnostic_trace_parser_source` object remains byte-for-
byte truthful about its earlier static-only checkpoint. Append a new ordered
`stage_3_diagnostic_trace_parser_runtime_qualification` object and update
`source_stage` to
`STAGE_3_DIAGNOSTIC_TRACE_PARSER_RUNTIME_VECTOR_QUALIFIED`.

The new object's exact ordered keys are:

1. `contract_parent_commit` — reviewed exact-source contract commit;
2. `parser_source_commit` —
   `87bc82fbeab54cba672fc558a659c78f7c557700`;
3. `parser_source_closure_commit` —
   `a5a22bc5f3614c4e392e867bad7b8f0cc4058e12`;
4. `state` — `EXACT_PARSER_RUNTIME_VECTOR_CONFORMANCE_PASS_OBSERVED`;
5. `authorized_paths` — the exact four implementation paths in contract order;
6. `parser_blob_oid`, `parser_raw_sha384`, `parser_canonical_sha384` — frozen
   values above;
7. `runtime_qualifier_blob_oid`, `runtime_qualifier_raw_sha384`,
   `runtime_qualifier_canonical_sha384` — final rendered values;
8. `static_checker_canonical_sha384` — final rendered value;
9. `interpreter_invocation_path`, `interpreter_resolved_path` — both the exact
   framework `python3.9` path;
10. `interpreter_raw_sha384` — fixed `e223...022b` value above;
11. `interpreter_version` — `3.9.6`;
12. `interpreter_cache_tag` — `cpython-39`;
13. `oracle_expansion_sha384` — final canonical expansion digest;
14. `runtime_vector_cases` — `130916`;
15. `candidate_parser_bytecode_compiled_in_memory` — `true`;
16. `candidate_parser_executed_ephemerally` — `true`;
17. `candidate_parser_imported` — `false`;
18. `candidate_parser_registered_in_sys_modules` — `false`;
19. `bytecode_or_cache_file_written` — `false`;
20. `runtime_vector_conformance_pass_observed` — `true`;
21. `runtime_pass_is_witnessed_gate_result_without_machine_attested_receipt` —
    `true`;
22. `runtime_qualifier_present` — `true`;
23. `retained_exact_parser_execution_entrypoint_present` — `true`;
24. `mechanical_rerun_prevention_present` — `false`;
25. `qualification_invocation_count_claim` —
    `NONE_NO_MECHANICAL_ONE_SHOT`;
26. `qualification_failure_rerun_authorized` — `false`;
27. `live_diagnostic_parser_present` — `false`;
28. `pipe_reader_or_adapter_present` — `false`;
29. `supervisor_present` — `false`;
30. `runner_child_process_launch_capability` — `false`;
31. `generator_executions_delta`, `attempt_slots_delta`,
    `supervisor_owned_cargo_process_starts_delta`, and
    `retained_successor_bytes_delta` — each `0` in that order;
32. `historical_generator_executions` — `2`;
33. `historical_successful_candidate_constructions` — `1`;
34. `historical_successful_candidate_constructions_classification` — unchanged
    `IMMUTABLE_HISTORICAL_SUBSTRING_HEURISTIC_NOT_STRUCTURAL_PROOF`;
35. `third_execution_authorized` — `false`;
36. `successor_claim` — `false`;
37. `acceptance_claim` — `false`;
38. `ordinary_runtime_acceptance` — `false`.

Immediately after the historical parser-source lock array, append
`locked_during_stage_3_diagnostic_trace_parser_runtime_qualification` with exact
value:

```json
[
  "live_diagnostic_parser",
  "pipe_reader_or_adapter",
  "supervisor",
  "child_process_launch",
  "cargo_or_generator_invocation",
  "slot",
  "marker",
  "reservation",
  "retry_after_qualification_failure",
  "candidate_or_raw_output_retention",
  "successor",
  "acceptance",
  "ordinary_runtime_acceptance",
  "runtime_release"
]
```

The README is exactly parent README blob bytes plus one LF plus this section,
with placeholders replaced once and the final section ending in one LF:

```text
## Stage 3 diagnostic trace-parser runtime qualification

The exact parser blob cb85a1373d0606e93330bf4c71cfc4b797c66df5
was compiled to in-memory bytecode and executed ephemerally, without import,
sys.modules registration, bytecode/cache write, child process, pipe, Cargo,
generator, slot, marker, reservation, or retained candidate output. The direct
runner used the pinned CPython 3.9.6 binary with SHA-384
e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b.

One witnessed gate PASS covered 130916 exact cases under oracle expansion
SHA-384 <ORACLE_SHA384>. Runtime qualifier blob: <RUNNER_BLOB_OID>. Runtime
qualifier raw SHA-384: <RUNNER_RAW_SHA384>. Runtime qualifier canonical SHA-384:
<RUNNER_CANONICAL_SHA384>. Static checker canonical SHA-384:
<CHECKER_CANONICAL_SHA384>. Full schema raw SHA-384: <SCHEMA_RAW_SHA384>.

The retained exact-parser qualification entrypoint remains present and no
mechanical one-shot claim is made; rerun after qualification failure remains
unauthorized governance. This is exact parser-vector conformance only, not a
live parser, adapter, supervisor, process/generator success, successor,
acceptance, ordinary-runtime acceptance, or release claim. Historical 2/2/2
counters and heuristic construction value 1 remain unchanged; retained
successor bytes remain zero.
```

The static checker constructs the exact ordered object, lock array, and README
bytes from fixed constants. No implementer-selected key, order, wording,
whitespace, or placeholder count is accepted.

These PASS bytes are conditional while unstaged/staged and become evidence only
after the exact runtime PASS. They may not be committed on FAIL.

## Acyclic hash construction

1. Canonicalize and hash the runtime runner, then compute its raw hash/blob.
2. The static checker embeds parser and runner identities and zeroes only its own
   canonical slot plus schema/README raw-hash slots.
3. Compute checker canonical SHA-384 and insert it into checker/schema/README.
4. Compute full schema raw SHA-384 and insert it into checker/README.
5. Compute full README raw SHA-384 and insert it into checker only.
6. Recompute every raw/canonical/blob/oracle value locally.

No source hash depends on the eventual Git commit ID. The runner embeds the
reviewed exact-source contract commit and fixed parser source commit, not its own future
implementation commit.

## Allowed validation, execution, and landing

Before candidate compilation, allowed repeatable actions are:

1. the non-executing static checker and its checker-owned mutations;
2. exact read-only diff/hash/mode/Git/index/physical/cache checks;
3. independent runner/oracle and static-checker/capability review.

The runtime runner may not be invoked during implementation or review. After
final independent `SHIP`, run the static checker on the exact fully staged four-
path candidate, snapshot state, invoke the runtime runner once with the exact
pinned command, require exact PASS, verify unchanged state, rerun only the
non-executing static checker, then commit/push the exact four paths and run the
non-executing checker as clean immediate child.

Do not run the old parser checker, policy checker, project checker chain, Cargo,
Rust, tests, generator, comparator, supervisor, pipe adapter, marker/reservation,
or any live-equivalent probe.

The retained runner is deterministic for the immutable parser blob, but this
contract makes no mechanically enforced invocation-count claim because markers
and reservations remain forbidden. Operationally, the development manager records the one
qualifying observation and does not invoke it again without a new reviewed
purpose. A runtime failure under this contract is terminal: no fix-in-place,
rerun, adapter, live attempt, Cargo/generator action, or slot follows. Diagnosis
or correction requires a new reviewed source/qualification checkpoint.

On FAIL or abnormal termination, the exact staged index and worktree are frozen
unchanged and the conditional PASS candidate is never committed. A separate
clean side worktree rooted at the exact-source contract commit must create a
new failure-record branch and a docs-only checkpoint changing exactly:

1. new
   `project/handoffs/m8-023-v5-stage3-diagnostic-trace-parser-runtime-qualification-failure-2026-08-06.md`;
2. the M8-023 task;
3. the board.

That record contains the one closed bounded control-terminal line or abnormal-exit class, exit
status, staged-tree OID, parser/runner/static-checker/oracle identities, static
preflight result, postflight facts available without rerunning, and explicit
`NOT_QUALIFIED`/no-rerun/nonclaim state. It contains no exception text,
candidate bytes, candidate/raw child output, or mutable diagnostic output. The failed primary worktree is not
restored, discarded, unstaged, or reused until that record lands and a new
reviewed recovery/source contract authorizes disposition. Thus failure evidence
is durable without landing the conditional PASS schema/README or adding a
marker/reservation.

## Nonclaims and next step

PASS proves exact vector conformance of one pinned parser blob on one pinned
CPython build under one closed runner/oracle manifest. It does not prove pipe
delivery, concurrent draining, capture provenance, child exit, timeout/reaping,
process success, generator success, comparator truth, `897 + 72 = 969`, a
successor, accepted digest, owner acceptance, ordinary runtime acceptance, or
release readiness.

After closure, proceed internally to an unexecuted pipe-adapter/supervisor source
contract that hash-gates this exact qualified parser. Do not stop for owner
approval. Stop only at the genuine fresh-slot/live-Cargo execution decision.

## Independent review closure

Three independent read-only lanes reviewed the exact architecture contract:
loader/TOCTOU and execution identity, oracle/case-stream reconstruction, and
adversarial capability/repository truth. Initial and follow-up reviews found 29
items requiring exact interpreter bytes, root-anchored FD walking, feasible
single-FD reads, private builtins, pre-case terminal identity, reconstructible
case encodings and category arithmetic, cap/lifecycle/state details, finite
resource bounds, runner-launch threat scoping, static/runtime filesystem
separation, retained-rerun truth, acyclic self-authority, corrected 152-byte
retention, narrow output locks, and durable failure handling. Every finding is
handled in the final text.

Final verdicts are three `SHIP`. Findings pending: none. Findings rejected:
none. No candidate/parser, runtime runner, static/project checker, Cargo, Rust,
test, generator, comparator, supervisor, marker, reservation, or qualification
case ran. Only fixed interpreter identity/stat/hash queries and one generic
non-candidate syntax-only mechanism probe occurred; neither compiled or executed
candidate material or created qualification evidence.
