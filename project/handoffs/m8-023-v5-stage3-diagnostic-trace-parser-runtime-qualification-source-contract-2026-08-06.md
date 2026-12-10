# M8-023 v5 Stage 3 diagnostic trace-parser runtime-qualification exact-source contract

Date: 2026-08-06

Status: final `SHIP`; mutation-anchor correction accepted

## Authority and purpose

This docs-only checkpoint is the mandatory exact-source promotion required by
`m8-023-v5-stage3-diagnostic-trace-parser-runtime-qualification-contract-2026-08-06.md`.
That final architecture contract remains normative in full. This document
selects every representation choice that it deliberately delegated. A later
implementation may contain no discretionary source, case, hash, schema, README,
terminal, repository, cache, or failure-workflow choice.

Parent commit is exactly
`8971c85cba5469688f0fec6177f89ecb94d0a370`. Its sole parent is
`579b0099c974f02aebc4d56fe1e1b0474eff3edb`. The parent root tree is
`ead9fc836afa66295d6584722bb089cf6695b183`; the final architecture handoff
blob is `7caef12b9c23864df1e922504afc8949b857712f`. This checkpoint changes exactly
this handoff, the M8-023 task, and the board. All three paths are regular,
single-link physical/Git mode `0644` with LF line endings and one final LF.
This new handoff and every added task/board byte are ASCII; pre-existing Unicode
punctuation in the parent task and board remains byte-preserved. No parser,
runner, checker, Cargo, Rust, test, generator, comparator,
supervisor, marker, reservation, or runtime probe runs here.

`@@SOURCE_CONTRACT_COMMIT@@` below is the exact symbolic source-template token.
It remains symbolic in this docs-only commit. After this three-document
checkpoint is reviewed, committed, and its 40-lowercase-hex OID is known, the
implementation renderer replaces every exact occurrence with that OID before
deriving runner/checker/schema/README sizes or hashes. It is not a self-hash
slot and no fixed-point search is performed. No literal post-substitution
runner/checker/schema/README hash is claimed by this source-contract commit.
Every other placeholder and its zeroing rule is listed below.

The per-file authority matrix is exact and non-interchangeable:

```text
parser       regular single-link 0644  size 49323  blob cb85a1373d0606e93330bf4c71cfc4b797c66df5
parser raw SHA-384       fc0cbd7d0e739cd57cebcb89c0743469f84311f3010d3ad004ee091e318e4206c6158754490bee123625d3be816a5b59
parser canonical SHA-384 a835381fd7eb0f97c0fce4b0ad0e31d79d56f0322652a42e54fe1f30216add15c98fae22efcb63eba1703b21f2b1db7f
interpreter  regular single-link 0755  size 102352
interpreter raw SHA-384  e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b
runner       regular single-link 0644  size 63424 after symbolic substitution
runner identity           one zero-slot canonical SHA-384, then derived raw SHA-384 and Git blob
checker      regular single-link 0644  size 93531 after symbolic substitution; raw/blob derived
schema       regular single-link 0644  size/raw/blob derived after symbolic substitution
README       regular single-link 0644  size/raw/blob derived after symbolic substitution
```

The architecture's `0644`/`49323` final-FD rule applies only to the parser.
Interpreter and runner opens use their distinct rows above.

Interpreter evidence is deliberately narrow. It binds the executable bytes,
CPython version/cache tag/flags, runner bytes, and the observed host execution;
it does not claim independently attested or portable stdlib/dynamic-library
bytes. The runner requires every imported module origin, when present, to lie
under the fixed CommandLineTools Python 3.9 framework and snapshots the exact
origin tuple before candidate execution and after all cases. Built-in/frozen
origins must report exactly `built-in` or `frozen`. Origin drift fails
`INTERPRETER`. A hostile pre-start replacement inside that pinned framework is
outside the stated local-writer threat model and no cross-installation claim is
made.

## Canonical source representation

Both Python sources are strict ASCII, LF-only, contain no tab, trailing space,
blank first line, encoding cookie, shebang, annotation, f-string, semicolon, or
implicit string concatenation, and end in exactly one LF. Indentation is four
ASCII spaces; docstrings are forbidden; decimal integers contain no separators;
and dictionaries preserve written key order. The fenced literal templates are
authoritative for every quote, tuple, call, and statement spelling. In
particular, the checker mutation literals use the exact single-quoted `repr`
forms shown. The runner has no `while`, lambda, recursion, or `yield from`. The
checker has no lambda or recursion and exactly two bounded monotonic-offset
`while` loops: index parsing and independent mixed-chunk oracle reconstruction.
Neither source has aliases, decorators, comprehensions with side effects,
`getattr`, `setattr`, `globals`, `locals`, `vars`, `eval`, import-by-name, or
candidate-controlled dynamic dispatch. The runner has no nested functions.
The checker may use only the pure, closed-over nested renderer helpers inside
`reconstruct_oracle`; those helpers consume fixed policy/runner-AST values,
perform no I/O or candidate execution, and cannot escape that function.

The implementation renderer is mechanical: emit the imports, constants,
classes, and functions below in listed order; emit each listed statement in
the listed order; render literal registries by the literal rules below; replace
only declared fixed-width slots; assert ASCII/LF/final-LF; then hash. Any source
that is merely behaviorally equivalent is rejected.

## Runtime runner renderer
The fenced literal template in this section is the sole runner byte authority.
After `@@SOURCE_CONTRACT_COMMIT@@` substitution, its exact source size is
`63424` bytes. The symbolic fenced template is `63410` bytes. Its
`RUNNER_SIZE_TEXT = "00063424"` field already names the post-substitution
size, and the later 96-hex canonical self-hash replacement preserves that
width. Earlier prose-only symbol/function-order descriptions are retired;
where explanatory oracle prose below disagrees with the literal template, the
literal template controls and the prose must be corrected before `SHIP`.


The fenced block below is the complete canonical ASCII/LF template for
`qualify_stage3_diagnostic_trace_parser_runtime.py`. Before hashing, replace
the single `@@SOURCE_CONTRACT_COMMIT@@` token with the reviewed 40-byte commit
OID. `RUNNER_SIZE_TEXT` is already the resulting eight-digit decimal
source-byte count. Calculate the canonical SHA-384 with the 96 bytes of
`RUNNER_CANONICAL_SHA384` zeroed, and replace that one zero slot with the
lowercase digest. No other byte is substituted.

Paths in quoted blocks of this record are source-time paths; resolve them at `ref/m8-023-step3-frozen`.

For publication, home-directory path components in the quoted templates are replaced with placeholders; the reviewed originals are held in private development history.

```python
import builtins
import hashlib
import inspect
import itertools
import os
import stat
import struct
import sys

SOURCE_CONTRACT_COMMIT = "@@SOURCE_CONTRACT_COMMIT@@"
ROOT = "/"
RUNNER_PATH = "$SIGRELAY_REPO_ROOT/tools/m8_022_application_suite_requalification_v5/scripts/qualify_stage3_diagnostic_trace_parser_runtime.py"
PARSER_PATH = "$SIGRELAY_REPO_ROOT/tools/m8_022_application_suite_requalification_v5/scripts/stage3_diagnostic_trace_parser.py"
PYTHON_PATH = "/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9"
SCRIPTS_CACHE_PATH = "$SIGRELAY_REPO_ROOT/tools/m8_022_application_suite_requalification_v5/scripts/__pycache__"
SUITE_CACHE_PATH = "$SIGRELAY_REPO_ROOT/tools/m8_022_application_suite_requalification_v5/__pycache__"
RUNNER_SIZE_TEXT = "00063424"
RUNNER_CANONICAL_SHA384 = "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
PARSER_BLOB_OID = "cb85a1373d0606e93330bf4c71cfc4b797c66df5"
PARSER_RAW_SHA384 = "fc0cbd7d0e739cd57cebcb89c0743469f84311f3010d3ad004ee091e318e4206c6158754490bee123625d3be816a5b59"
PARSER_CANONICAL_SHA384 = "a835381fd7eb0f97c0fce4b0ad0e31d79d56f0322652a42e54fe1f30216add15c98fae22efcb63eba1703b21f2b1db7f"
PARSER_SIZE = 49323
PYTHON_RAW_SHA384 = "e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b"
PYTHON_SIZE = 102352
PREFIX = b"SIGRELAY_M8_023_DIAG_V1|"
EVENTS = (
    "TEST_ENTERED",
    "BUILDER_ENTERED",
    "CANDIDATE_RETURNED",
    "COMPARATOR_ENTERED",
    "COMPARATOR_RETURNED_OK",
    "TEST_RETURNED_OK",
)
CONSTRUCTION_PHASES = (
    "B_CENSUS_INPUTS",
    "B_ASSIGNMENT_PACKAGE",
    "B_ASSIGNMENT_PREFIX",
    "B_G_REQUEST_TARGET_P0",
    "B_G_INVITATION_SEEDS_P0",
    "B_G_SEALED_INVITATION_P0",
    "B_G_REQUEST_REPLY_BINDINGS_P0",
    "B_G_COMPLETED_PRELUDES_P0",
    "B_G_CONTRIBUTIONS_P0",
    "B_G_INVITATION_POSSESSION_P0",
    "B_G_BOOTSTRAP_REPLY_P0",
    "B_G_TRANSCRIPT_P0",
    "B_G_CONFIRMATION_PIN_P0",
    "B_G_HEADS_MANIFESTS_P0",
    "B_G_RECEIVE_POSSESSION_P0",
    "B_G_READINESS_P0",
    "B_G_ACTIVATION_P0",
    "B_G_ESTABLISHED_MESSAGE_P0",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_CONTRIBUTION",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_TRANSCRIPT_CONFIRMATION",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_PIN_ACK",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_INITIAL_HEADS",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_RECEIVE_POSSESSION_RESPONSE",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_READINESS",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_ACTIVATION_PROPOSAL",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_ACTIVATION_ARMED",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_ACTIVATION_COMMIT",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_ACTIVATION_COMMIT_ACK",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_OPEN_FINALIZATION",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_RECEIVE_MANIFEST",
    "B_G_BOOTSTRAP_CONTROL_P0_P0_TO_P1_RECEIVER_READINESS",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_CONTRIBUTION",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_TRANSCRIPT_CONFIRMATION",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_PIN_ACK",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_INITIAL_HEADS",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_RECEIVE_POSSESSION_RESPONSE",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_READINESS",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_ACTIVATION_PROPOSAL",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_ACTIVATION_ARMED",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_ACTIVATION_COMMIT",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_ACTIVATION_COMMIT_ACK",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_OPEN_FINALIZATION",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_RECEIVE_MANIFEST",
    "B_G_BOOTSTRAP_CONTROL_P0_P1_TO_P0_RECEIVER_READINESS",
    "B_G_REQUEST_TARGET_P1",
    "B_G_INVITATION_SEEDS_P1",
    "B_G_SEALED_INVITATION_P1",
    "B_G_REQUEST_REPLY_BINDINGS_P1",
    "B_G_COMPLETED_PRELUDES_P1",
    "B_G_CONTRIBUTIONS_P1",
    "B_G_INVITATION_POSSESSION_P1",
    "B_G_BOOTSTRAP_REPLY_P1",
    "B_G_TRANSCRIPT_P1",
    "B_G_CONFIRMATION_PIN_P1",
    "B_G_HEADS_MANIFESTS_P1",
    "B_G_RECEIVE_POSSESSION_P1",
    "B_G_READINESS_P1",
    "B_G_ACTIVATION_P1",
    "B_G_ESTABLISHED_MESSAGE_P1",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_CONTRIBUTION",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_TRANSCRIPT_CONFIRMATION",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_PIN_ACK",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_INITIAL_HEADS",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_RECEIVE_POSSESSION_RESPONSE",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_READINESS",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_ACTIVATION_PROPOSAL",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_ACTIVATION_ARMED",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_ACTIVATION_COMMIT",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_ACTIVATION_COMMIT_ACK",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_OPEN_FINALIZATION",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_RECEIVE_MANIFEST",
    "B_G_BOOTSTRAP_CONTROL_P1_P0_TO_P1_RECEIVER_READINESS",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_CONTRIBUTION",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_TRANSCRIPT_CONFIRMATION",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_PIN_ACK",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_INITIAL_HEADS",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_RECEIVE_POSSESSION_RESPONSE",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_READINESS",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_ACTIVATION_PROPOSAL",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_ACTIVATION_ARMED",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_ACTIVATION_COMMIT",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_ACTIVATION_COMMIT_ACK",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_OPEN_FINALIZATION",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_RECEIVE_MANIFEST",
    "B_G_BOOTSTRAP_CONTROL_P1_P1_TO_P0_RECEIVER_READINESS",
    "B_GRAPH_P1_CENSUS",
    "B_ROLE_MAP_P0",
    "B_ROLE_MAP_P1",
    "B_COMPLETED_INVITATION_P0",
    "B_COMPLETED_INVITATION_P1",
    "B_AUTH_GRAPH_P0",
    "B_AUTH_GRAPH_P1",
    "B_HPKE_GRAPH_P0",
    "B_HPKE_GRAPH_P1",
    "B_NESTED_PROOF_P0",
    "B_NESTED_PROOF_P1",
    "B_ROLE_MAP_VECTORS",
    "B_INDEPENDENT_PROBES",
    "B_FINAL_CENSUS",
    "B_METADATA_ASSIGNMENT",
    "B_METADATA_CORRECTION",
    "B_METADATA_SUPERSESSION",
    "B_METADATA_TYPED_CENSUS",
    "B_METADATA_RECORDS_MANIFEST",
)
COMPARATOR_PHASES = (
    "C_MANIFEST_CENSUS",
    "C_V4_MANIFEST_READ",
    "C_V4_MANIFEST_HASH_PARSE",
    "C_V4_RECORD_AUTHORITY_AND_897_EQUALITY",
    "C_V4_CENSUS",
    "C_CANDIDATE_RECORD_CLOSURE",
    "C_72_PATH_AND_ORDER_CLOSURE",
    "C_976_COMPLETE_SET",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_HEADER",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_CORE_DIGEST",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_INFO",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_AAD",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_KEY_PLAINTEXT",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_HPKE_RESEAL",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_HPKE_OPEN",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_CIPHERTEXT_DIGEST",
    "C_ADDED_P0_TO_P1_RECEIVE_MANIFEST_ENVELOPE",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_HEADER",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_CORE_DIGEST",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_INFO",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_AAD",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_KEY_PLAINTEXT",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_HPKE_RESEAL",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_HPKE_OPEN",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_CIPHERTEXT_DIGEST",
    "C_ADDED_P1_TO_P0_RECEIVE_MANIFEST_ENVELOPE",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_HEADER",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_CORE_DIGEST",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_INFO",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_AAD",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_KEY_PLAINTEXT",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_HPKE_RESEAL",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_HPKE_OPEN",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_CIPHERTEXT_DIGEST",
    "C_ADDED_P0_TO_P1_RECEIVER_READINESS_ENVELOPE",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_HEADER",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_CORE_DIGEST",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_INFO",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_AAD",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_KEY_PLAINTEXT",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_HPKE_RESEAL",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_HPKE_OPEN",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_CIPHERTEXT_DIGEST",
    "C_ADDED_P1_TO_P0_RECEIVER_READINESS_ENVELOPE",
)
PHASES = CONSTRUCTION_PHASES + COMPARATOR_PHASES
PHASE_INDEX = {value: index for index, value in enumerate(PHASES)}
KINDS = ("EVENT", "BEGIN", "OK", "FAIL")
SUCCESS_TOKENS = tuple()
SUCCESS_LINES = tuple()
SUCCESS_TRACE = b""
FAILURE_PREFIXES = tuple()
FAILURE_LINES = tuple()
FAILURE_TRACES = tuple()
FAILURE_IDS = PHASES
MIXED_SIZES = (1, 2, 7, 31, 3, 64, 5, 127, 11)
STDOUT_MERGE_CHUNKS = (
    b"ordinary\x00-A\n",
    b"SI\xff-B\n",
    PREFIX[:-1] + b"X\r-C\n",
    b"tail\x00\xff\r-D\n",
)
ASSERT_COMMON = 1055
ORACLE_CASES = 130916
ORACLE_SHA384 = "95747ae190ce5a477d5ff6aa52690e432beb1256c1250e06ec120d62b2554e6e7638ac28e06cabea31d25ea947404c68"
ORACLE_EXPANDED_BYTES = 2041529773
ORACLE_INPUT_BYTES = 2016482251
ORACLE_OPERATION_RECORDS = 4450466
ORACLE_SETUP_RECORDS = 8
ORACLE_MAX_CASE_INPUT = 1068553
ORACLE_MAX_OPERATION_RECORDS = 19980
ORACLE_API_CALLS_PER_TARGET = 4581379
ORACLE_IMPLICIT_FINALIZES = 130914
REASON_CODES = (
    "INTERPRETER",
    "AUTHORITY",
    "LOADER",
    "HASH",
    "ORACLE",
    "COMPILE",
    "NAMESPACE",
    "CLASS_IDENTITY",
    "CASE_OPERATION",
    "CASE_RESULT",
    "RETURN_VALUE",
    "RESULT_SHAPE",
    "RESULT_IDENTITY",
    "POST_FINALIZE",
    "STATE_ERASURE",
    "POST_STATE",
    "INTERNAL",
)


class _WrongObject:
    __slots__ = ()


class _BytesChild(bytes):
    __slots__ = ()


class _ReferenceDFA:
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

    def _require_open(self):
        if self._result is not None:
            raise RuntimeError()

    def _seal_policy(self):
        self._poisoned = True
        self._terminal = None
        self._failure_id = None
        self._stdout_probe = b""
        self._stderr_probe = b""
        self._stderr_candidate = b""

    def _consume_protocol_line(self, value):
        if self._poisoned:
            return None
        if self._terminal is not None:
            self._seal_policy()
            return None
        if self._protocol_lines >= 302:
            self._seal_policy()
            return None
        if self._protocol_bytes + len(value) > 38656:
            self._seal_policy()
            return None
        if self._expected_index >= len(SUCCESS_LINES):
            self._seal_policy()
            return None
        expected = SUCCESS_LINES[self._expected_index]
        if value == expected:
            self._protocol_lines += 1
            self._protocol_bytes += len(value)
            self._expected_index += 1
            if self._expected_index == len(SUCCESS_LINES):
                self._terminal = "TRACE_COMPLETE"
            return None
        if expected.startswith(PREFIX + b"OK|"):
            phase = expected[len(PREFIX) + 3:-1].decode("ascii")
            if value == _line("FAIL", phase):
                self._protocol_lines += 1
                self._protocol_bytes += len(value)
                self._terminal = "TRACE_FAILURE"
                self._failure_id = phase
                return None
        self._seal_policy()
        return None

    def feed_stdout(self, chunk):
        self._require_open()
        if self._stdout_eof:
            self._seal_policy()
            return None
        if type(chunk) is not bytes:
            self._seal_policy()
            return None
        if chunk == b"":
            return None
        if self._poisoned:
            return None
        for value in chunk:
            if self._stdout_line_start:
                if value == PREFIX[len(self._stdout_probe)]:
                    self._stdout_probe += bytes((value,))
                    if len(self._stdout_probe) == len(PREFIX):
                        self._seal_policy()
                        return None
                else:
                    self._stdout_probe = b""
                    self._stdout_line_start = value == 10
            elif value == 10:
                self._stdout_line_start = True
        return None

    def feed_stderr(self, chunk):
        self._require_open()
        if self._stderr_eof:
            self._seal_policy()
            return None
        if type(chunk) is not bytes:
            self._seal_policy()
            return None
        if chunk == b"":
            return None
        if self._poisoned:
            return None
        for value in chunk:
            if self._stderr_candidate != b"":
                self._stderr_candidate += bytes((value,))
                if len(self._stderr_candidate) > 128:
                    self._seal_policy()
                    return None
                if value == 10:
                    protocol_line = self._stderr_candidate
                    self._stderr_candidate = b""
                    self._stderr_line_start = True
                    self._consume_protocol_line(protocol_line)
                    if self._poisoned:
                        return None
            elif self._stderr_line_start:
                if value == PREFIX[len(self._stderr_probe)]:
                    self._stderr_probe += bytes((value,))
                    if len(self._stderr_probe) == len(PREFIX):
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
        self._require_open()
        if self._stdout_eof:
            self._seal_policy()
            return None
        self._stdout_eof = True
        self._stdout_probe = b""
        return None

    def end_stderr(self):
        self._require_open()
        if self._stderr_eof:
            self._seal_policy()
            return None
        self._stderr_eof = True
        if self._stderr_probe != b"" or self._stderr_candidate != b"":
            self._seal_policy()
        self._stderr_probe = b""
        self._stderr_candidate = b""
        return None

    def finalize(self):
        if self._result is not None:
            return self._result
        if not self._stdout_eof or not self._stderr_eof:
            self._seal_policy()
        if self._poisoned:
            value = ("DIAGNOSTIC_POLICY_FAILURE", None)
        elif self._terminal == "TRACE_COMPLETE" and self._expected_index == len(SUCCESS_LINES):
            value = ("TRACE_COMPLETE", None)
        elif self._terminal == "TRACE_FAILURE" and self._failure_id is not None:
            value = ("TRACE_FAILURE", self._failure_id)
        else:
            value = ("DIAGNOSTIC_POLICY_FAILURE", None)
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
        self._result = value
        return self._result


class _GateFailure(BaseException):
    __slots__ = ("reason", "ordinal")

    def __init__(self, reason, ordinal):
        self.reason = reason
        self.ordinal = ordinal


def _fail(reason, ordinal=0):
    if reason not in REASON_CODES:
        reason = "INTERNAL"
    raise _GateFailure(reason, ordinal)


def _u16(value):
    return struct.pack(">H", value)


def _u32(value):
    return struct.pack(">I", value)


def _line(kind, identifier):
    return PREFIX + kind.encode("ascii") + b"|" + identifier.encode("ascii") + b"\n"


def _success_tokens():
    values = [("EVENT", "TEST_ENTERED"), ("EVENT", "BUILDER_ENTERED")]
    for phase in CONSTRUCTION_PHASES:
        values.append(("BEGIN", phase))
        values.append(("OK", phase))
    values.append(("EVENT", "CANDIDATE_RETURNED"))
    values.append(("EVENT", "COMPARATOR_ENTERED"))
    for phase in COMPARATOR_PHASES:
        values.append(("BEGIN", phase))
        values.append(("OK", phase))
    values.append(("EVENT", "COMPARATOR_RETURNED_OK"))
    values.append(("EVENT", "TEST_RETURNED_OK"))
    return tuple(values)


def _failure_trace(phase):
    index = SUCCESS_TOKENS.index(("OK", phase))
    prefix = b"".join(SUCCESS_LINES[:index])
    failure_line = _line("FAIL", phase)
    return prefix, failure_line, prefix + failure_line


SUCCESS_TOKENS = _success_tokens()
SUCCESS_LINES = tuple(_line(kind, identifier) for kind, identifier in SUCCESS_TOKENS)
SUCCESS_TRACE = b"".join(SUCCESS_LINES)
FAILURE_PREFIXES = tuple(_failure_trace(phase)[0] for phase in PHASES)
FAILURE_LINES = tuple(_failure_trace(phase)[1] for phase in PHASES)
FAILURE_TRACES = tuple(_failure_trace(phase)[2] for phase in PHASES)


def _read_fixed_fd(fd, expected_size, expected_mode):
    before = os.fstat(fd)
    if not stat.S_ISREG(before.st_mode):
        _fail("AUTHORITY")
    if before.st_nlink != 1:
        _fail("AUTHORITY")
    if stat.S_IMODE(before.st_mode) != expected_mode:
        _fail("AUTHORITY")
    if before.st_size != expected_size:
        _fail("AUTHORITY")
    chunks = []
    total = 0
    for unused in range(expected_size):
        if total == expected_size:
            break
        chunk = os.read(fd, expected_size - total)
        if chunk == b"":
            _fail("LOADER")
        chunks.append(chunk)
        total += len(chunk)
    if total != expected_size:
        _fail("LOADER")
    if os.read(fd, 1) != b"":
        _fail("LOADER")
    after = os.fstat(fd)
    if not _stable_stat(before, after):
        _fail("LOADER")
    return b"".join(chunks)


def _stable_stat(before, after):
    return (
        before.st_dev,
        before.st_ino,
        before.st_size,
        before.st_mode,
        before.st_nlink,
        before.st_mtime_ns,
        before.st_ctime_ns,
    ) == (
        after.st_dev,
        after.st_ino,
        after.st_size,
        after.st_mode,
        after.st_nlink,
        after.st_mtime_ns,
        after.st_ctime_ns,
    )


def _close_descriptors(descriptors, failure):
    close_failed = False
    for descriptor in reversed(descriptors):
        try:
            os.close(descriptor)
        except OSError:
            close_failed = True
    if failure is not None:
        raise failure
    if close_failed:
        _fail("LOADER")


def _open_runner():
    descriptors = []
    failure = None
    value = None
    try:
        current = os.open(ROOT, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
        descriptors.append(current)
        for component in ("example", "local", "Projects", "sigRelay", "tools", "m8_022_application_suite_requalification_v5", "scripts"):
            current = os.open(component, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)
            descriptors.append(current)
        final = os.open("qualify_stage3_diagnostic_trace_parser_runtime.py", os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)
        descriptors.append(final)
        value = _read_fixed_fd(final, int(RUNNER_SIZE_TEXT), 420)
    except BaseException as error:
        failure = error
    _close_descriptors(descriptors, failure)
    return value


def _open_parser():
    descriptors = []
    failure = None
    value = None
    try:
        current = os.open(ROOT, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
        descriptors.append(current)
        for component in ("example", "local", "Projects", "sigRelay", "tools", "m8_022_application_suite_requalification_v5", "scripts"):
            current = os.open(component, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)
            descriptors.append(current)
        final = os.open("stage3_diagnostic_trace_parser.py", os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)
        descriptors.append(final)
        value = _read_fixed_fd(final, PARSER_SIZE, 420)
    except BaseException as error:
        failure = error
    _close_descriptors(descriptors, failure)
    return value


def _open_python():
    descriptors = []
    failure = None
    value = None
    try:
        current = os.open(ROOT, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
        descriptors.append(current)
        for component in ("Library", "Developer", "CommandLineTools", "Library", "Frameworks", "Python3.framework", "Versions", "3.9", "bin"):
            current = os.open(component, os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)
            descriptors.append(current)
        final = os.open("python3.9", os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)
        descriptors.append(final)
        value = _read_fixed_fd(final, PYTHON_SIZE, 493)
    except BaseException as error:
        failure = error
    _close_descriptors(descriptors, failure)
    return value


def _git_blob_oid(value):
    header = b"blob " + str(len(value)).encode("ascii") + b"\x00"
    return hashlib.sha1(header + value).hexdigest()


def _canonical_runner_hash(value):
    marker = b"RUNNER_CANONICAL_" + b'SHA384 = "'
    if value.count(marker) != 1:
        _fail("HASH")
    start = value.index(marker) + len(marker)
    end = start + 96
    slot = value[start:end]
    if slot.decode("ascii") != RUNNER_CANONICAL_SHA384:
        _fail("HASH")
    if value[end:end + 1] != b'"':
        _fail("HASH")
    canonical = value[:start] + b"0" * 96 + value[end:]
    return hashlib.sha384(canonical).hexdigest()


def _canonical_parser_hash(value):
    marker = b'_SELF_CANONICAL_SHA384 = "'
    if value.count(marker) != 1:
        _fail("HASH")
    start = value.index(marker) + len(marker)
    end = start + 96
    if value[start:end].decode("ascii") != PARSER_CANONICAL_SHA384:
        _fail("HASH")
    if value[end:end + 1] != b'"':
        _fail("HASH")
    canonical = value[:start] + b"0" * 96 + value[end:]
    return hashlib.sha384(canonical).hexdigest()


def _cache_absent():
    for path in (SCRIPTS_CACHE_PATH, SUITE_CACHE_PATH):
        try:
            os.lstat(path)
        except FileNotFoundError:
            continue
        except OSError:
            _fail("POST_STATE")
        _fail("POST_STATE")


def _interpreter_gate(python_bytes):
    if sys.implementation.name != "cpython":
        _fail("INTERPRETER")
    if sys.version_info[:3] != (3, 9, 6):
        _fail("INTERPRETER")
    if sys.executable != PYTHON_PATH:
        _fail("INTERPRETER")
    if sys.implementation.cache_tag != "cpython-39":
        _fail("INTERPRETER")
    if sys.flags.isolated != 1 or sys.flags.no_site != 1 or sys.flags.optimize != 0:
        _fail("INTERPRETER")
    if sys.dont_write_bytecode is not True:
        _fail("INTERPRETER")
    if sys.argv != [RUNNER_PATH]:
        _fail("INTERPRETER")
    if hashlib.sha384(python_bytes).hexdigest() != PYTHON_RAW_SHA384:
        _fail("INTERPRETER")
    if any(item.startswith("$SIGRELAY_REPO_ROOT") for item in sys.path):
        _fail("INTERPRETER")
    origins = []
    for name in sorted(sys.modules):
        module = sys.modules[name]
        specification = module.__spec__
        if specification is None:
            if name != "__main__":
                _fail("INTERPRETER")
            origin = None
        else:
            origin = specification.origin
            if origin not in ("built-in", "frozen"):
                if type(origin) is not str:
                    _fail("INTERPRETER")
                if not origin.startswith("/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/"):
                    _fail("INTERPRETER")
        origins.append((name, module, specification, origin))
    return tuple(origins)


def _runner_gate(runner_bytes):
    if len(runner_bytes) != int(RUNNER_SIZE_TEXT):
        _fail("AUTHORITY")
    try:
        runner_bytes.decode("ascii")
    except UnicodeDecodeError:
        _fail("AUTHORITY")
    if _canonical_runner_hash(runner_bytes) != RUNNER_CANONICAL_SHA384:
        _fail("HASH")


def _parser_gate(parser_bytes):
    if _git_blob_oid(parser_bytes) != PARSER_BLOB_OID:
        _fail("HASH")
    if hashlib.sha384(parser_bytes).hexdigest() != PARSER_RAW_SHA384:
        _fail("HASH")
    if _canonical_parser_hash(parser_bytes) != PARSER_CANONICAL_SHA384:
        _fail("HASH")


def _chunks_whole(trace, unused):
    return (trace,)


def _chunks_line(trace, unused):
    return tuple(trace.splitlines(keepends=True))


def _chunks_field(trace, trace_index):
    if trace_index == 0:
        tokens = SUCCESS_TOKENS
    else:
        phase = PHASES[trace_index - 1]
        index = SUCCESS_TOKENS.index(("OK", phase))
        tokens = SUCCESS_TOKENS[:index] + (("FAIL", phase),)
    values = []
    for kind, identifier in tokens:
        values.extend((PREFIX, kind.encode("ascii"), b"|", identifier.encode("ascii"), b"\n"))
    return tuple(values)


def _chunks_byte(trace, unused):
    return tuple(bytes((value,)) for value in trace)


def _chunks_mixed(trace, unused):
    values = []
    offset = 0
    index = 0
    for count in range(len(trace)):
        if offset == len(trace):
            break
        size = MIXED_SIZES[index % len(MIXED_SIZES)]
        values.append(trace[offset:offset + size])
        offset += size
        index += 1
    return tuple(values)


def _eof_operations(order):
    if order == "OS":
        return ((5, None), (6, None), (7, None))
    return ((6, None), (5, None), (7, None))


def _case_canonical():
    traces = (SUCCESS_TRACE,) + FAILURE_TRACES
    schedules = (("W", _chunks_whole), ("L", _chunks_line), ("F", _chunks_field), ("B", _chunks_byte), ("M", _chunks_mixed))
    for trace_index, trace in enumerate(traces):
        for schedule_name, schedule_function in schedules:
            chunks = schedule_function(trace, trace_index)
            operations = tuple((2, chunk) for chunk in chunks)
            for eof_order in ("OS", "SO"):
                yield (
                    1,
                    "C/{:03d}/{}/{}".format(trace_index, schedule_name, eof_order),
                    ASSERT_COMMON,
                    1 if trace_index == 0 else 2,
                    None if trace_index == 0 else trace_index - 1,
                    tuple(),
                    operations + _eof_operations(eof_order),
                )


def _case_splits():
    offset = 0
    for line_index, protocol_line in enumerate(SUCCESS_LINES):
        prefix = SUCCESS_TRACE[:offset]
        suffix = SUCCESS_TRACE[offset + len(protocol_line):]
        offset += len(protocol_line)
        for cut in range(1, len(protocol_line)):
            chunks = tuple(chunk for chunk in (prefix, protocol_line[:cut], protocol_line[cut:], suffix) if chunk)
            operations = tuple((2, chunk) for chunk in chunks)
            for eof_order in ("OS", "SO"):
                yield (
                    2,
                    "S/S/{:03d}/{:03d}/{}".format(line_index, cut, eof_order),
                    ASSERT_COMMON,
                    1,
                    None,
                    tuple(),
                    operations + _eof_operations(eof_order),
                )
    for line_index, failure_line in enumerate(FAILURE_LINES):
        prefix = FAILURE_PREFIXES[line_index]
        for cut in range(1, len(failure_line)):
            operations = ((2, prefix), (2, failure_line[:cut]), (2, failure_line[cut:]))
            for eof_order in ("OS", "SO"):
                yield (
                    2,
                    "S/F/{:03d}/{:03d}/{}".format(line_index, cut, eof_order),
                    ASSERT_COMMON,
                    2,
                    line_index,
                    tuple(),
                    operations + _eof_operations(eof_order),
                )


def _case_interleavings():
    traces = (SUCCESS_TRACE,) + FAILURE_TRACES
    for trace_index, trace in enumerate(traces):
        length = len(trace)
        first = length // 4
        second = length // 2
        third = 3 * length // 4
        stderr_operations = (
            (2, trace[:first]),
            (2, trace[first:second]),
            (2, trace[second:third]),
            (2, trace[third:]),
            (6, None),
        )
        stdout_operations = (
            (1, STDOUT_MERGE_CHUNKS[0]),
            (1, STDOUT_MERGE_CHUNKS[1]),
            (1, STDOUT_MERGE_CHUNKS[2]),
            (1, STDOUT_MERGE_CHUNKS[3]),
            (5, None),
        )
        for merge_index, selected in enumerate(itertools.combinations(range(10), 5)):
            selected_set = set(selected)
            stderr_index = 0
            stdout_index = 0
            operations = []
            for position in range(10):
                if position in selected_set:
                    operations.append(stderr_operations[stderr_index])
                    stderr_index += 1
                else:
                    operations.append(stdout_operations[stdout_index])
                    stdout_index += 1
            if stderr_index != 5 or stdout_index != 5 or len(operations) != 10:
                _fail("ORACLE")
            operations.append((7, None))
            if len(operations) != 11:
                _fail("ORACLE")
            yield (
                3,
                "I/M/{:03d}/{:03d}".format(trace_index, merge_index),
                ASSERT_COMMON,
                1 if trace_index == 0 else 2,
                None if trace_index == 0 else trace_index - 1,
                tuple(),
                tuple(operations),
            )
        for eof_order in ("OS", "SO"):
            operations = []
            for protocol_line in trace.splitlines(keepends=True):
                cut = len(protocol_line) // 2
                operations.extend(((2, protocol_line[:cut]), (1, b"interleave\x00\xff\r\n"), (2, protocol_line[cut:])))
            operations.extend(_eof_operations(eof_order))
            yield (
                3,
                "I/W/{:03d}/{}".format(trace_index, eof_order),
                ASSERT_COMMON,
                1 if trace_index == 0 else 2,
                None if trace_index == 0 else trace_index - 1,
                tuple(),
                tuple(operations),
            )


def _case_dfa():
    mutations = []
    unknown = ("EVENT", "UNKNOWN")
    for token_index, token in enumerate(SUCCESS_TOKENS):
        mutations.append(("DEL", token_index, 0, SUCCESS_TOKENS[:token_index] + SUCCESS_TOKENS[token_index + 1:]))
        mutations.append(("DUP", token_index, 0, SUCCESS_TOKENS[:token_index] + (token, token) + SUCCESS_TOKENS[token_index + 1:]))
        mutations.append(("REN", token_index, 0, SUCCESS_TOKENS[:token_index] + ((token[0], token[1] + "_X"),) + SUCCESS_TOKENS[token_index + 1:]))
        mutations.append(("REP", token_index, 0, SUCCESS_TOKENS[:token_index] + (unknown,) + SUCCESS_TOKENS[token_index + 1:]))
        mutations.append(("INS", token_index, 0, SUCCESS_TOKENS[:token_index] + (unknown,) + SUCCESS_TOKENS[token_index:]))
    for token_index in range(301):
        values = list(SUCCESS_TOKENS)
        values[token_index:token_index + 2] = reversed(values[token_index:token_index + 2])
        mutations.append(("SWAP", token_index, 0, tuple(values)))
    for token_index, token in enumerate(SUCCESS_TOKENS):
        variant = 0
        for kind in KINDS:
            if kind != token[0]:
                values = SUCCESS_TOKENS[:token_index] + ((kind, token[1]),) + SUCCESS_TOKENS[token_index + 1:]
                mutations.append(("KIND", token_index, variant, values))
                variant += 1
    identifiers = EVENTS + PHASES
    for token_index, token in enumerate(SUCCESS_TOKENS):
        identifier_index = identifiers.index(token[1])
        replacement = identifiers[(identifier_index + 1) % len(identifiers)]
        values = SUCCESS_TOKENS[:token_index] + ((token[0], replacement),) + SUCCESS_TOKENS[token_index + 1:]
        mutations.append(("ID", token_index, 0, values))
    for prefix_length in range(302):
        mutations.append(("EOF", prefix_length, 0, SUCCESS_TOKENS[:prefix_length]))
    appended_values = (("EVENT", "TEST_ENTERED"), None, ("BEGIN", "B_CENSUS_INPUTS"), ("OK", "B_CENSUS_INPUTS"))
    for phase_index, phase in enumerate(PHASES):
        ok_index = SUCCESS_TOKENS.index(("OK", phase))
        base = SUCCESS_TOKENS[:ok_index] + (("FAIL", phase),)
        for variant, appended in enumerate(appended_values):
            value = ("FAIL", phase) if appended is None else appended
            mutations.append(("POSTF", phase_index, variant, base + (value,)))
    for variant, appended in enumerate(appended_values):
        value = ("FAIL", "B_CENSUS_INPUTS") if appended is None else appended
        mutations.append(("POSTS", 0, variant, SUCCESS_TOKENS + (value,)))
    if len(mutations) != 3917:
        _fail("ORACLE")
    for eof_order in ("OS", "SO"):
        for class_name, index, variant, token_values in mutations:
            payload = b"".join(_line(kind, identifier) for kind, identifier in token_values)
            yield (
                4,
                "D/{}/{}/{:03d}/{:02d}".format(eof_order, class_name, index, variant),
                ASSERT_COMMON,
                0,
                None,
                tuple(),
                ((2, payload),) + _eof_operations(eof_order),
            )


def _grammar_payloads():
    return (
        PREFIX + b"EVENT|TEST_ENTERED\r\n",
        PREFIX + b"EV\x00ENT|TEST_ENTERED\n",
        PREFIX + b"EVENT|TEST\x00_ENTERED\n",
        PREFIX + b"|TEST_ENTERED\n",
        PREFIX + b"EVENT|\n",
        PREFIX + b"EVENT|TEST_ENTERED|EXTRA\n",
        PREFIX + b"EVENT|TEST_ENTERED_X\n",
        PREFIX + b"event|TEST_ENTERED\n",
        PREFIX + b"EVENT|test_entered\n",
        PREFIX + b"EV\xffENT|TEST_ENTERED\n",
        PREFIX + b"EVENT|TEST\xffENTERED\n",
        PREFIX + b"EVENT|TEST-ENTERED\n",
        PREFIX + b"EVENT|TEST ENTERED\n",
        PREFIX + b"UNKNOWN|TEST_ENTERED\n",
        PREFIX + b"EVENT|UNKNOWN\n",
        PREFIX + b"EVENT|" + b"A" * 97 + b"\n",
        PREFIX + b"EVENT|" + b"A" * 98 + b"\n",
    )


def _binary_megabyte():
    return (b"\x00\xff\rBINARY" * ((1048575 + 8) // 9))[:1048575] + b"\n"


def _case_framing():
    binary = _binary_megabyte()
    for eof_order in ("OS", "SO"):
        for index, payload in enumerate(_grammar_payloads()):
            yield (5, "F/{}/G/{:02d}".format(eof_order, index), ASSERT_COMMON, 0, None, tuple(), ((2, payload),) + _eof_operations(eof_order))
        for length in range(1, 24):
            yield (5, "F/{}/EP/{:02d}".format(eof_order, length), ASSERT_COMMON, 0, None, tuple(), ((2, PREFIX[:length]),) + _eof_operations(eof_order))
        suffix = b"EVENT|TEST_ENTERED\n"
        for length in range(19):
            yield (5, "F/{}/EL/{:02d}".format(eof_order, length), ASSERT_COMMON, 0, None, tuple(), ((2, PREFIX + suffix[:length]),) + _eof_operations(eof_order))
        for length in range(1, 24):
            yield (5, "F/{}/OP/{:02d}".format(eof_order, length), ASSERT_COMMON, 1, None, tuple(), ((1, PREFIX[:length]), (2, SUCCESS_TRACE)) + _eof_operations(eof_order))
        yield (5, "F/{}/OC/00".format(eof_order), ASSERT_COMMON, 0, None, tuple(), ((1, PREFIX), (2, SUCCESS_TRACE)) + _eof_operations(eof_order))
        for stream, tag in (("E", 2), ("O", 1)):
            for position in range(24):
                payload = b"M" + PREFIX[:position] + PREFIX + b"\x00\xff\r\n"
                yield (5, "F/{}/M/{}/{:02d}".format(eof_order, stream, position), ASSERT_COMMON, 1, None, tuple(), ((tag, payload), (2, SUCCESS_TRACE)) + _eof_operations(eof_order))
        for stream, tag in (("E", 2), ("O", 1)):
            for content, payload in (("A", b"X" * 1048575 + b"\n"), ("X", binary)):
                chunks = tuple(payload[offset:offset + 4096] for offset in range(0, len(payload), 4096))
                operations = tuple((tag, chunk) for chunk in chunks) + ((2, SUCCESS_TRACE),) + _eof_operations(eof_order)
                yield (5, "F/{}/B/{}/{}".format(eof_order, stream, content), ASSERT_COMMON, 1, None, tuple(), operations)
    for position in range(24):
        for alternative in range(256):
            if alternative == PREFIX[position]:
                continue
            payload = PREFIX[:position] + bytes((alternative,)) + b"ordinary\n"
            for stream, tag in (("E", 2), ("O", 1)):
                for eof_order in ("OS", "SO"):
                    operations = ((tag, payload), (2, SUCCESS_TRACE)) + _eof_operations(eof_order)
                    yield (5, "F/V/{:02d}/{:03d}/{}/{}".format(position, alternative, stream, eof_order), ASSERT_COMMON, 1, None, tuple(), operations)


def _case_caps():
    for total in (127, 128, 129):
        payload = PREFIX + b"EVENT|" + b"A" * (total - len(PREFIX) - 6 - 1) + b"\n"
        yield (6, "K/P/{}".format(total), ASSERT_COMMON, 0, None, tuple(), ((2, payload),) + _eof_operations("OS"))
    yield (6, "K/L/A", 1183, 1, None, ((32, 0, 301), (33, 1, 301)), ((2, SUCCESS_LINES[301]),) + _eof_operations("OS"))
    yield (6, "K/L/O", 1119, 0, None, ((32, 0, 301), (33, 1, 302)), ((2, SUCCESS_LINES[301]),) + _eof_operations("OS"))
    yield (6, "K/B/A", 1183, 0, None, ((32, 0, 0), (34, 2, 38656 - len(SUCCESS_LINES[0]))), ((2, SUCCESS_LINES[0]),) + _eof_operations("OS"))
    yield (6, "K/B/O", 1119, 0, None, ((32, 0, 0), (34, 2, 38657 - len(SUCCESS_LINES[0]))), ((2, SUCCESS_LINES[0]),) + _eof_operations("OS"))


def _case_lifecycle():
    preparations = {
        "I": tuple(),
        "P": ((2, PREFIX[:3]),),
        "S": ((2, SUCCESS_TRACE),),
        "F": ((2, FAILURE_TRACES[0]),),
    }
    for stream, typed_tag in (("O", 3), ("E", 4)):
        for type_tag in range(1, 8):
            for timing in ("I", "P", "S"):
                operations = preparations[timing] + ((typed_tag, type_tag),) + _eof_operations("OS")
                yield (7, "L/T/{}/{}/{}".format(stream, type_tag, timing), ASSERT_COMMON, 0, None, tuple(), operations)
    for stream, feed_tag in (("O", 1), ("E", 2)):
        for state in ("I", "P", "S", "F"):
            expected = 1 if state == "S" else 2 if state == "F" else 0
            phase = 0 if state == "F" else None
            operations = preparations[state] + ((feed_tag, b""),) + _eof_operations("OS")
            yield (7, "L/Z/{}/{}".format(stream, state), ASSERT_COMMON, expected, phase, tuple(), operations)
    for stream, bytes_tag, typed_tag, end_tag, other_end in (("O", 1, 3, 5, 6), ("E", 2, 4, 6, 5)):
        values = ((bytes_tag, b"x"), (bytes_tag, b""), (typed_tag, 1))
        for value_index, operation in enumerate(values):
            operations = ((end_tag, None), operation, (other_end, None), (7, None))
            yield (7, "L/AE/{}/{}".format(stream, value_index), ASSERT_COMMON, 0, None, tuple(), operations)
    for stream, end_tag, other_end in (("O", 5, 6), ("E", 6, 5)):
        operations = ((end_tag, None), (end_tag, None), (other_end, None), (7, None))
        yield (7, "L/RE/{}".format(stream), ASSERT_COMMON, 0, None, tuple(), operations)
    for state in ("I", "S", "F"):
        for subset in ("N", "O", "E"):
            extra = tuple()
            if subset == "O":
                extra = ((5, None),)
            elif subset == "E":
                extra = ((6, None),)
            yield (7, "L/PF/{}/{}".format(state, subset), ASSERT_COMMON, 0, None, tuple(), preparations[state] + extra + ((7, None),))
    post_operations = ((1, b"x"), (1, b""), (3, 1), (2, b"x"), (2, b""), (4, 1), (5, None), (6, None))
    for result in ("C", "F", "P"):
        if result == "C":
            base = preparations["S"] + _eof_operations("OS")
        elif result == "F":
            base = preparations["F"] + _eof_operations("OS")
        else:
            base = _eof_operations("OS")
        expected = 1 if result == "C" else 2 if result == "F" else 0
        phase = 0 if result == "F" else None
        for operation_index, operation in enumerate(post_operations):
            yield (7, "L/PA/{}/{}".format(result, operation_index), 1087, expected, phase, tuple(), base + (operation,))
    for result in ("C", "F", "P"):
        if result == "C":
            base = preparations["S"] + _eof_operations("OS")
        elif result == "F":
            base = preparations["F"] + _eof_operations("OS")
        else:
            base = _eof_operations("OS")
        expected = 1 if result == "C" else 2 if result == "F" else 0
        phase = 0 if result == "F" else None
        yield (7, "L/R/{}".format(result), ASSERT_COMMON, expected, phase, tuple(), base)
    yield (7, "L/C/POS", 1280, 0, None, tuple(), ((8, None),))
    yield (7, "L/C/KW", 1280, 0, None, tuple(), ((9, None),))
    operations = ((10, None), (1, b"x\n"), (2, SUCCESS_TRACE), (5, None), (6, None), (7, None))
    yield (7, "L/N/ALL", 1567, 1, None, tuple(), operations)


def _cases():
    for value in _case_canonical():
        yield value
    for value in _case_splits():
        yield value
    for value in _case_interleavings():
        yield value
    for value in _case_dfa():
        yield value
    for value in _case_framing():
        yield value
    for value in _case_caps():
        yield value
    for value in _case_lifecycle():
        yield value


def _encode_case_into(digest, ordinal, item):
    category, case_id, mask, expected_code, phase, setups, operations = item
    encoded = 0
    input_bytes = 0
    case_id_bytes = case_id.encode("ascii")
    fields = (_u32(ordinal), bytes((category,)), _u16(len(case_id_bytes)), case_id_bytes, _u32(mask), bytes((expected_code,)), _u16(65535 if phase is None else phase), _u16(len(setups)))
    for field in fields:
        digest.update(field)
        encoded += len(field)
    for tag, slot, value in setups:
        field = bytes((tag, slot))
        digest.update(field)
        encoded += len(field)
        field = _u32(value)
        digest.update(field)
        encoded += len(field)
    field = _u32(len(operations))
    digest.update(field)
    encoded += len(field)
    for tag, payload in operations:
        field = bytes((tag,))
        digest.update(field)
        encoded += 1
        if tag in (1, 2):
            field = _u32(len(payload))
            digest.update(field)
            digest.update(payload)
            encoded += 4 + len(payload)
            input_bytes += len(payload)
        elif tag in (3, 4):
            field = bytes((payload,))
            digest.update(field)
            encoded += 1
    api_calls = sum(tag != 10 for tag, payload in operations)
    implicit = 1 if mask & 8 else 0
    return encoded, input_bytes, len(operations), len(setups), api_calls + implicit, implicit


def _oracle_pass():
    digest = hashlib.sha384()
    magic = b"SIGRELAY_M8_023_RUNTIME_ORACLE_V1\x00"
    digest.update(magic)
    encoded = len(magic)
    input_bytes = 0
    operation_records = 0
    setup_records = 0
    api_calls = 0
    implicit_finalizes = 0
    maximum_input = 0
    maximum_operations = 0
    ordinal = 0
    for ordinal, item in enumerate(_cases(), 1):
        values = _encode_case_into(digest, ordinal, item)
        encoded += values[0]
        input_bytes += values[1]
        operation_records += values[2]
        setup_records += values[3]
        api_calls += values[4]
        implicit_finalizes += values[5]
        maximum_input = max(maximum_input, values[1])
        maximum_operations = max(maximum_operations, values[2])
    trailer = b"\x00END" + _u32(ordinal)
    digest.update(trailer)
    encoded += len(trailer)
    observed = (ordinal, digest.hexdigest(), encoded, input_bytes, operation_records, setup_records, maximum_input, maximum_operations, api_calls, implicit_finalizes)
    expected = (ORACLE_CASES, ORACLE_SHA384, ORACLE_EXPANDED_BYTES, ORACLE_INPUT_BYTES, ORACLE_OPERATION_RECORDS, ORACLE_SETUP_RECORDS, ORACLE_MAX_CASE_INPUT, ORACLE_MAX_OPERATION_RECORDS, ORACLE_API_CALLS_PER_TARGET, ORACLE_IMPLICIT_FINALIZES)
    if observed != expected:
        _fail("ORACLE")
    return observed


def _candidate_namespace():
    private_builtins = {
        "__build_class__": builtins.__build_class__,
        "bytes": bytes,
        "len": len,
        "type": type,
        "RuntimeError": RuntimeError,
    }
    namespace = {
        "__name__": "_sigrelay_stage3_qualified_parser",
        "__builtins__": private_builtins,
    }
    return namespace, private_builtins


def _class_gate(namespace, private_builtins):
    expected_entries = []
    for index, protocol_line in enumerate(SUCCESS_LINES):
        kind, identifier = SUCCESS_TOKENS[index]
        if kind == "OK":
            expected_entries.append((protocol_line, _line("FAIL", identifier), identifier))
        else:
            expected_entries.append((protocol_line, None, None))
    expected_values = {
        "__all__": ("Stage3DiagnosticTraceParser",),
        "_CONTRACT_COMMIT": "b6fabfd8873b6794865ddb965da537b9291c135c",
        "_POLICY_BLOB_OID": "e18ecd3abe2b28faac88d7ab886f3007489dc38a",
        "_POLICY_SHA384": "09fef8d995e913698ec9e1083585a6f9df7ce280932542c9eb5d695cbbd5d6cb7616a0924cb45908366bc97a6253e3a7",
        "_SELF_CANONICAL_SHA384": PARSER_CANONICAL_SHA384,
        "_PREFIX": PREFIX,
        "_MAX_LINE_BYTES": 128,
        "_MAX_PROTOCOL_LINES": 302,
        "_MAX_PROTOCOL_BYTES": 38656,
        "_EXPECTED": tuple(expected_entries),
    }
    expected_keys = ("__name__", "__builtins__", "__all__", "_CONTRACT_COMMIT", "_POLICY_BLOB_OID", "_POLICY_SHA384", "_SELF_CANONICAL_SHA384", "_PREFIX", "_MAX_LINE_BYTES", "_MAX_PROTOCOL_LINES", "_MAX_PROTOCOL_BYTES", "_EXPECTED", "Stage3DiagnosticTraceParser")
    if tuple(namespace.keys()) != expected_keys:
        _fail("NAMESPACE")
    if namespace["__name__"] != "_sigrelay_stage3_qualified_parser":
        _fail("NAMESPACE")
    if namespace["__builtins__"] is not private_builtins:
        _fail("NAMESPACE")
    for key in expected_values:
        if namespace[key] != expected_values[key]:
            _fail("NAMESPACE")
    cls = namespace["Stage3DiagnosticTraceParser"]
    if type(cls) is not type:
        _fail("CLASS_IDENTITY")
    if cls.__name__ != "Stage3DiagnosticTraceParser" or cls.__qualname__ != "Stage3DiagnosticTraceParser":
        _fail("CLASS_IDENTITY")
    if cls.__module__ != "_sigrelay_stage3_qualified_parser":
        _fail("CLASS_IDENTITY")
    if cls.__bases__ != (object,) or cls.__mro__ != (cls, object):
        _fail("CLASS_IDENTITY")
    slots = ("_stdout_line_start", "_stdout_probe", "_stderr_line_start", "_stderr_probe", "_stderr_candidate", "_expected_index", "_protocol_lines", "_protocol_bytes", "_stdout_eof", "_stderr_eof", "_poisoned", "_terminal", "_failure_id", "_result")
    if cls.__slots__ != slots:
        _fail("CLASS_IDENTITY")
    function_names = ("__init__", "_check_open", "_poison", "_accept_line", "feed_stdout", "feed_stderr", "end_stdout", "end_stderr", "finalize")
    descriptor_names = tuple(sorted(slots))
    expected_class_keys = ("__module__", "__slots__") + function_names + descriptor_names + ("__doc__",)
    if tuple(cls.__dict__.keys()) != expected_class_keys:
        _fail("CLASS_IDENTITY")
    function_type = type(_ReferenceDFA.feed_stdout)
    signatures = {
        "__init__": "(self)",
        "_check_open": "(self)",
        "_poison": "(self)",
        "_accept_line": "(self, line)",
        "feed_stdout": "(self, chunk)",
        "feed_stderr": "(self, chunk)",
        "end_stdout": "(self)",
        "end_stderr": "(self)",
        "finalize": "(self)",
    }
    functions = []
    for name in function_names:
        value = cls.__dict__[name]
        if type(value) is not function_type:
            _fail("CLASS_IDENTITY")
        if value.__globals__ is not namespace:
            _fail("CLASS_IDENTITY")
        if value.__defaults__ is not None or value.__kwdefaults__ is not None or value.__closure__ is not None or value.__annotations__ != {}:
            _fail("CLASS_IDENTITY")
        if str(inspect.signature(value)) != signatures[name]:
            _fail("CLASS_IDENTITY")
        functions.append(value)
    descriptor_type = type(_ReferenceDFA.__dict__["_stdout_line_start"])
    for name in slots:
        if type(cls.__dict__[name]) is not descriptor_type:
            _fail("CLASS_IDENTITY")
    return cls, tuple(functions), slots


def _new_pair(cls, functions):
    reference = _ReferenceDFA()
    candidate = cls()
    if type(candidate) is not cls:
        _fail("CLASS_IDENTITY")
    if candidate.__class__ is not cls:
        _fail("CLASS_IDENTITY")
    if functions[0].__globals__["Stage3DiagnosticTraceParser"] is not cls:
        _fail("CLASS_IDENTITY")
    return reference, candidate


def _apply_setup(reference, candidate, setups):
    for tag, slot, value in setups:
        if tag == 32 and slot == 0:
            reference._expected_index = value
            candidate._expected_index = value
        elif tag == 33 and slot == 1:
            reference._protocol_lines = value
            candidate._protocol_lines = value
        elif tag == 34 and slot == 2:
            reference._protocol_bytes = value
            candidate._protocol_bytes = value
        else:
            _fail("ORACLE")


def _typed_value(tag):
    if tag == 1:
        return str("x")
    if tag == 2:
        return bytearray(b"x")
    if tag == 3:
        return memoryview(b"x")
    if tag == 4:
        return 1
    if tag == 5:
        return None
    if tag == 6:
        return _WrongObject()
    if tag == 7:
        return _BytesChild(b"x")
    _fail("ORACLE")


def _run_operation(reference, candidate, cls, functions, tag, payload, mask, ordinal):
    post_finalized = reference._result is not None
    if tag == 8 or tag == 9:
        reference_error = None
        candidate_error = None
        try:
            if tag == 8:
                _ReferenceDFA(1)
            else:
                _ReferenceDFA(unexpected=1)
        except BaseException as error:
            reference_error = error
        try:
            if tag == 8:
                cls(1)
            else:
                cls(unexpected=1)
        except BaseException as error:
            candidate_error = error
        if type(reference_error) is not TypeError or type(candidate_error) is not TypeError:
            _fail("CASE_OPERATION", ordinal)
        return None, None
    if tag == 10:
        reference_error = None
        candidate_error = None
        try:
            reference.__dict__
        except BaseException as error:
            reference_error = error
        try:
            candidate.__dict__
        except BaseException as error:
            candidate_error = error
        if type(reference_error) is not AttributeError or type(candidate_error) is not AttributeError:
            _fail("CASE_OPERATION", ordinal)
        return None, None
    reference_error = None
    candidate_error = None
    reference_value = None
    candidate_value = None
    typed_value = _typed_value(payload) if tag == 3 or tag == 4 else None
    try:
        if tag == 1:
            reference_value = _ReferenceDFA.feed_stdout(reference, payload)
        elif tag == 2:
            reference_value = _ReferenceDFA.feed_stderr(reference, payload)
        elif tag == 3:
            reference_value = _ReferenceDFA.feed_stdout(reference, typed_value)
        elif tag == 4:
            reference_value = _ReferenceDFA.feed_stderr(reference, typed_value)
        elif tag == 5:
            reference_value = _ReferenceDFA.end_stdout(reference)
        elif tag == 6:
            reference_value = _ReferenceDFA.end_stderr(reference)
        elif tag == 7:
            reference_value = _ReferenceDFA.finalize(reference)
        else:
            _fail("ORACLE")
    except BaseException as error:
        reference_error = error
    try:
        if tag == 1:
            candidate_value = functions[4](candidate, payload)
        elif tag == 2:
            candidate_value = functions[5](candidate, payload)
        elif tag == 3:
            candidate_value = functions[4](candidate, typed_value)
        elif tag == 4:
            candidate_value = functions[5](candidate, typed_value)
        elif tag == 5:
            candidate_value = functions[6](candidate)
        elif tag == 6:
            candidate_value = functions[7](candidate)
        elif tag == 7:
            candidate_value = functions[8](candidate)
    except BaseException as error:
        candidate_error = error
    if post_finalized:
        if not mask & 32:
            _fail("CASE_OPERATION", ordinal)
        if type(reference_error) is not RuntimeError or reference_error.args != ():
            _fail("POST_FINALIZE", ordinal)
        if type(candidate_error) is not RuntimeError or candidate_error.args != ():
            _fail("POST_FINALIZE", ordinal)
        return None, None
    if reference_error is not None or candidate_error is not None:
        _fail("CASE_OPERATION", ordinal)
    if mask & 1 and tag in (1, 2, 3, 4, 5, 6):
        if reference_value is not None or candidate_value is not None:
            _fail("RETURN_VALUE", ordinal)
    if tag in (1, 2, 3, 4) and mask & 64:
        if reference._poisoned is not True or candidate._poisoned is not True:
            _fail("CASE_RESULT", ordinal)
    if tag in (1, 2, 3, 4) and mask & 128:
        if reference._poisoned is not False or candidate._poisoned is not False:
            _fail("CASE_RESULT", ordinal)
    return reference_value, candidate_value


def _result_gate(reference_result, candidate_result, expected_code, phase, ordinal):
    if expected_code == 0:
        expected = ("DIAGNOSTIC_POLICY_FAILURE", None)
    elif expected_code == 1:
        expected = ("TRACE_COMPLETE", None)
    elif expected_code == 2 and phase is not None:
        expected = ("TRACE_FAILURE", PHASES[phase])
    else:
        _fail("ORACLE")
    for value in (reference_result, candidate_result):
        if type(value) is not tuple or len(value) != 2:
            _fail("RESULT_SHAPE", ordinal)
        if type(value[0]) is not str:
            _fail("RESULT_SHAPE", ordinal)
        if value[1] is not None and type(value[1]) is not str:
            _fail("RESULT_SHAPE", ordinal)
        if value[0] == "TRACE_FAILURE" and value[1] not in FAILURE_IDS:
            _fail("RESULT_SHAPE", ordinal)
    if reference_result != expected or candidate_result != expected or reference_result != candidate_result:
        _fail("CASE_RESULT", ordinal)
    return expected


def _erasure_gate(reference, candidate, reference_result, candidate_result, ordinal):
    for value, result in ((reference, reference_result), (candidate, candidate_result)):
        if value._stdout_line_start is not False or value._stdout_probe != b"":
            _fail("STATE_ERASURE", ordinal)
        if value._stderr_line_start is not False or value._stderr_probe != b"" or value._stderr_candidate != b"":
            _fail("STATE_ERASURE", ordinal)
        if value._expected_index != 0 or value._protocol_lines != 0 or value._protocol_bytes != 0:
            _fail("STATE_ERASURE", ordinal)
        if value._stdout_eof is not False or value._stderr_eof is not False or value._poisoned is not False:
            _fail("STATE_ERASURE", ordinal)
        if value._terminal is not None or value._failure_id is not None:
            _fail("STATE_ERASURE", ordinal)
        if value._result is not result:
            _fail("STATE_ERASURE", ordinal)


def _post_state_gate(namespace, namespace_keys, namespace_values, private_builtins, builtins_keys, builtins_values, cls, class_keys, class_values, path_snapshot, module_snapshot, ordinal):
    if tuple(namespace.keys()) != namespace_keys:
        _fail("POST_STATE", ordinal)
    if any(value is not namespace_values[index] for index, value in enumerate(namespace.values())):
        _fail("POST_STATE", ordinal)
    if tuple(private_builtins.keys()) != builtins_keys:
        _fail("POST_STATE", ordinal)
    if any(value is not builtins_values[index] for index, value in enumerate(private_builtins.values())):
        _fail("POST_STATE", ordinal)
    if tuple(cls.__dict__.keys()) != class_keys:
        _fail("POST_STATE", ordinal)
    if any(value is not class_values[index] for index, value in enumerate(cls.__dict__.values())):
        _fail("POST_STATE", ordinal)
    if tuple(sys.path) != path_snapshot:
        _fail("POST_STATE", ordinal)
    current_names = tuple(sorted(sys.modules))
    if current_names != tuple(item[0] for item in module_snapshot):
        _fail("POST_STATE", ordinal)
    for index, name in enumerate(current_names):
        module = sys.modules[name]
        specification = module.__spec__
        saved = module_snapshot[index]
        if module is not saved[1] or specification is not saved[2]:
            _fail("POST_STATE", ordinal)
        if (None if specification is None else specification.origin) != saved[3]:
            _fail("POST_STATE", ordinal)


def _run_cases(cls, functions, namespace, private_builtins, module_snapshot):
    namespace_keys = tuple(namespace.keys())
    namespace_values = tuple(namespace.values())
    builtins_keys = tuple(private_builtins.keys())
    builtins_values = tuple(private_builtins.values())
    class_keys = tuple(cls.__dict__.keys())
    class_values = tuple(cls.__dict__.values())
    path_snapshot = tuple(sys.path)
    digest = hashlib.sha384()
    magic = b"SIGRELAY_M8_023_RUNTIME_ORACLE_V1\x00"
    digest.update(magic)
    encoded = len(magic)
    input_bytes = 0
    operation_records = 0
    setup_records = 0
    api_calls = 0
    implicit_finalizes = 0
    maximum_input = 0
    maximum_operations = 0
    ordinal = 0
    for ordinal, item in enumerate(_cases(), 1):
        category, case_id, mask, expected_code, phase, setups, operations = item
        values = _encode_case_into(digest, ordinal, item)
        encoded += values[0]
        input_bytes += values[1]
        operation_records += values[2]
        setup_records += values[3]
        api_calls += values[4]
        implicit_finalizes += values[5]
        maximum_input = max(maximum_input, values[1])
        maximum_operations = max(maximum_operations, values[2])
        reference, candidate = _new_pair(cls, functions)
        _apply_setup(reference, candidate, setups)
        reference_result = None
        candidate_result = None
        for tag, payload in operations:
            returned = _run_operation(reference, candidate, cls, functions, tag, payload, mask, ordinal)
            if tag == 7:
                reference_result, candidate_result = returned
        if mask & 256:
            _post_state_gate(namespace, namespace_keys, namespace_values, private_builtins, builtins_keys, builtins_values, cls, class_keys, class_values, path_snapshot, module_snapshot, ordinal)
            continue
        if reference_result is None or candidate_result is None:
            _fail("CASE_RESULT", ordinal)
        if mask & 2:
            _result_gate(reference_result, candidate_result, expected_code, phase, ordinal)
        if mask & 8:
            repeated_reference = _ReferenceDFA.finalize(reference)
            repeated_candidate = functions[8](candidate)
            if repeated_reference is not reference_result or repeated_candidate is not candidate_result:
                _fail("RESULT_IDENTITY", ordinal)
        if mask & 16:
            _erasure_gate(reference, candidate, reference_result, candidate_result, ordinal)
        if mask & 1024:
            _post_state_gate(namespace, namespace_keys, namespace_values, private_builtins, builtins_keys, builtins_values, cls, class_keys, class_values, path_snapshot, module_snapshot, ordinal)
    trailer = b"\x00END" + _u32(ordinal)
    digest.update(trailer)
    encoded += len(trailer)
    observed = (ordinal, digest.hexdigest(), encoded, input_bytes, operation_records, setup_records, maximum_input, maximum_operations, api_calls, implicit_finalizes)
    expected = (ORACLE_CASES, ORACLE_SHA384, ORACLE_EXPANDED_BYTES, ORACLE_INPUT_BYTES, ORACLE_OPERATION_RECORDS, ORACLE_SETUP_RECORDS, ORACLE_MAX_CASE_INPUT, ORACLE_MAX_OPERATION_RECORDS, ORACLE_API_CALLS_PER_TARGET, ORACLE_IMPLICIT_FINALIZES)
    if observed != expected:
        _fail("ORACLE")


def _pass_line():
    return "SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V1|PASS|PARSER={}|RUNNER={}|PYTHON={}|ORACLE={}|CASES={}\n".format(PARSER_BLOB_OID, RUNNER_CANONICAL_SHA384, PYTHON_RAW_SHA384, ORACLE_SHA384, ORACLE_CASES)


def _fail_line(ordinal, reason):
    return "SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V1|FAIL|CASE={:06d}|REASON={}\n".format(ordinal, reason)


def _emit_terminal(descriptor, line, status):
    try:
        value = line.encode("ascii")
        offset = 0
        for unused in range(len(value)):
            if offset == len(value):
                break
            written = os.write(descriptor, value[offset:])
            if written <= 0:
                os._exit(1)
            offset += written
        if offset != len(value):
            os._exit(1)
    except BaseException:
        os._exit(1)
    os._exit(status)


def _main():
    _cache_absent()
    python_bytes = _open_python()
    runner_bytes = _open_runner()
    parser_bytes = _open_parser()
    module_snapshot = _interpreter_gate(python_bytes)
    _runner_gate(runner_bytes)
    _parser_gate(parser_bytes)
    _oracle_pass()
    namespace, private_builtins = _candidate_namespace()
    try:
        code = compile(parser_bytes, "<sigrelay-stage3-parser:cb85a1373d0606e93330bf4c71cfc4b797c66df5>", "exec", flags=0, dont_inherit=True, optimize=0)
    except BaseException:
        _fail("COMPILE")
    try:
        exec(code, namespace, namespace)
    except BaseException:
        _fail("NAMESPACE")
    cls, functions, slots = _class_gate(namespace, private_builtins)
    if slots != cls.__slots__:
        _fail("CLASS_IDENTITY")
    _run_cases(cls, functions, namespace, private_builtins, module_snapshot)
    _cache_absent()
    _emit_terminal(1, _pass_line(), 0)


try:
    _main()
except _GateFailure as error:
    _emit_terminal(2, _fail_line(error.ordinal, error.reason), 1)
except BaseException:
    _emit_terminal(2, _fail_line(0, "INTERNAL"), 1)
```
## Canonical oracle renderer

### Record representation and metrics

Each yielded case is the exact tuple
`(category, id, mask, expected_code, phase_index_or_none, setups, operations)`.
Setups are `(tag, slot, value)`; operations are `(tag, payload_or_type_or_none)`.
Setup slot bytes are fixed: expected index `0`, protocol lines `1`, protocol
bytes `2`. Phase indices are zero-based. Empty surrounding trace chunks in split
cases are omitted. Explicit empty feeds required by lifecycle cases are kept.
Every ordinary case encodes one finalize operation. Mask bit `0x0008` directs
the runner to make one additional implicit `finalize()` identity call after the
encoded operations. It is not encoded as a second operation.

Case encoding is exactly the architecture encoding. `_encode_case_into` calls
`digest.update` once per scalar/header/payload field and never concatenates a
whole record. Strict ASCII case IDs are length checked. `_oracle_pass` hashes
the magic, iterates `_cases()` once, checks ordinals/count/counters, and hashes
the trailer. It retains at most one case. The pre-execution oracle pass and the
runtime pass each recreate `_cases()` independently.

### Categories 1 through 4

Categories 1 through 4 use the architecture algorithms and exact published IDs.
The selections that remove remaining ambiguity are:

- all line, trace, phase, cut, merge, token, prefix, and variant indices are
  zero-based; cuts remain byte offsets starting at one; `S/F` line indices use
  their independent alternate-FAIL namespace `000..147`, not `302..449`;
- schedule letters and EOF letters are exactly uppercase;
- DFA class literals are `DEL`, `DUP`, `REN`, `REP`, `INS`, `SWAP`, `KIND`,
  `ID`, `EOF`, `POSTF`, and `POSTS`;
- each `KIND` variant is `00..02` in filtered `EVENT,BEGIN,OK,FAIL` order after
  removing the token's original kind; it is not the absolute kind index;
- full category-4 IDs are
  `D/<OS|SO>/<class>/<zero-padded-index>/<two-digit-variant>`;
- category-4 feeds the complete mutated stderr trace as one bytes operation,
  then the selected EOF pair and finalize;
- the post-success repeated FAIL is exactly `FAIL|B_CENSUS_INPUTS`;
- every category 1/2/3 valid failure has expected code `2` and its zero-based
  phase; success has code `1`; category 4 has code `0`;
- every category 1-4 mask is `1055`.

### Category 5 exact bytes and IDs

For each EOF order, the first 135 cases use these IDs and nesting order:

```text
F/<EOF>/G/<00..16>
F/<EOF>/EP/<01..23>
F/<EOF>/EL/<00..18>
F/<EOF>/OP/<01..23>
F/<EOF>/OC/00
F/<EOF>/M/<E|O>/<00..23>
F/<EOF>/B/<E|O>/<A|X>
```

`E` means stderr and `O` stdout. EOF outer order is `OS`, then `SO`. Grammar
payloads `G/00..16`, each one stderr feed, are exactly:

```text
PREFIX + b"EVENT|TEST_ENTERED\r\n"
PREFIX + b"EV\x00ENT|TEST_ENTERED\n"
PREFIX + b"EVENT|TEST\x00_ENTERED\n"
PREFIX + b"|TEST_ENTERED\n"
PREFIX + b"EVENT|\n"
PREFIX + b"EVENT|TEST_ENTERED|EXTRA\n"
PREFIX + b"EVENT|TEST_ENTERED_X\n"
PREFIX + b"event|TEST_ENTERED\n"
PREFIX + b"EVENT|test_entered\n"
PREFIX + b"EV\xffENT|TEST_ENTERED\n"
PREFIX + b"EVENT|TEST\xffENTERED\n"
PREFIX + b"EVENT|TEST-ENTERED\n"
PREFIX + b"EVENT|TEST ENTERED\n"
PREFIX + b"UNKNOWN|TEST_ENTERED\n"
PREFIX + b"EVENT|UNKNOWN\n"
PREFIX + b"EVENT|" + b"A" * 97 + b"\n"
PREFIX + b"EVENT|" + b"A" * 98 + b"\n"
```

`EP/n` feeds stderr `PREFIX[:n]`. `EL/n` feeds stderr
`PREFIX + b"EVENT|TEST_ENTERED\n"[:n]`. `OP/n` feeds stdout `PREFIX[:n]`
then the full success on stderr. `OC` feeds full `PREFIX` on stdout then full
success. `M` feeds the selected stream
`b"M" + PREFIX[:k] + PREFIX + b"\x00\xff\r\n"`, then success on stderr.
`B` feeds the selected stream in exact 4096-byte chunks, then success on
stderr. `A` is `b"X" * 1048575 + b"\n"`; `X` repeats
`b"\x00\xff\rBINARY"`, truncates to 1048575, and appends LF.

The divergence cases follow both 135-case blocks. Their nesting is position
`0..23`, alternative `0..255` excluding the matching prefix byte, stream `E`
then `O`, EOF `OS` then `SO`. ID is
`F/V/<two-digit-position>/<three-digit-alternative>/<E|O>/<OS|SO>`.
Payload is `PREFIX[:position] + bytes((alternative,)) + b"ordinary\n"`, then
full success on stderr. All category-5 masks are `1055`; grammar, `EP`, `EL`,
and `OC` expect policy failure; every other case expects complete.

### Category 6 exact cases

IDs in order are `K/P/127`, `K/P/128`, `K/P/129`, `K/L/A`, `K/L/O`,
`K/B/A`, `K/B/O`. All use EOF `OS`. Public payload is
`PREFIX + b"EVENT|" + b"A" * (total - len(PREFIX) - 6 - 1) + b"\n"`.
The three public cases expect policy failure and mask `1055`.

`K/L/A` setups `(0x20,0,301),(0x21,1,301)`, feeds success entry 301, expects
complete, and mask `1183` (`1055|0x80`). `K/L/O` changes the second setup value
to `302`, expects policy failure, and mask `1119` (`1055|0x40`). `K/B/A`
setups `(0x20,0,0),(0x22,2,38656-len(entry0))`, feeds entry zero, expects
policy failure after EOF but not poisoned before EOF, mask `1183`
(`1055|0x0080`). `K/B/O`
uses `38657-len(entry0)`, expects policy failure and mask `1119`.

### Category 7 exact cases

The partial state is stderr `PREFIX[:3]`; success state is the full success
trace on stderr; failure state is the exact first phase failure trace for
`B_CENSUS_INPUTS`. Unless stated otherwise EOF is `OS`, expected phase is absent,
and mask is `1055`.

- 42 type cases nest stream `O,E`, type tag `1..7`, timing `I,P,S`, with ID
  `L/T/<stream>/<type>/<timing>`; feed the typed operation after the selected
  preparation, then EOF/finalize; expect policy failure.
- Eight empty cases nest stream `O,E`, state `I,P,S,F`, ID
  `L/Z/<stream>/<state>`; the empty feed is explicit. `S` expects complete,
  `F` expects failure phase zero, and `I/P` expect policy failure.
- Six after-EOF cases nest stream `O,E`, value `0=b"x",1=b"",2=str("x")`,
  ID `L/AE/<stream>/<value>`; end that stream, perform the feed, end the other,
  finalize; expect policy failure.
- Two repeated-EOF IDs are `L/RE/O`, `L/RE/E`; end selected stream twice, end
  other, finalize; expect policy failure.
- Nine premature-finalize cases nest state `I,S,F` then EOF subset `N,O,E`, ID
  `L/PF/<state>/<subset>`; prepare state, optionally end one stream, finalize;
  every case expects policy failure.
- 24 post-finalize cases nest result `C,F,P` and operation index `0..7`, ID
  `L/PA/<result>/<index>`. Preparations are success/both EOF/finalize,
  first-failure/both EOF/finalize, and both EOF/finalize. Operations are stdout
  `b"x"`, stdout `b""`, stdout typed str, stderr `b"x"`, stderr `b""`, stderr
  typed str, end stdout, end stderr. Each must raise exact message-free
  `RuntimeError`; mask is `1087` (`1055|0x0020`) and the original
  result/identity remains authoritative.
- Three result IDs `L/R/C`, `L/R/F`, `L/R/P` use only those preparations and
  expect complete, failure phase zero, and policy failure respectively.
- `L/C/POS` and `L/C/KW` first create the ordinary fresh candidate/reference
  pair, then attempt construction with positional `1` or keyword
  `unexpected=1`; mask is `1280` (`0x0100|0x0400`) and expected code is policy
  failure. Failed constructor attempts do not replace the fresh pair.
- `L/N/ALL` operations are no-dict assertion, stdout `b"x\n"`, full success on
  stderr, end stdout, end stderr, finalize. It expects complete and mask `1567`
  (`1055|0x0200`).

### Frozen oracle totals

Pure construction from the preceding renderer, without parsing or executing
candidate source, yields:

```text
case count:                         130916
oracle expansion SHA-384:           95747ae190ce5a477d5ff6aa52690e432beb1256c1250e06ec120d62b2554e6e7638ac28e06cabea31d25ea947404c68
encoded oracle bytes per pass:      2041529773
feed payload bytes per target:      2016482251
encoded operation records:          4450466
encoded setup records:              8
maximum case feed payload bytes:    1068553
maximum encoded operations/case:    19980
successful fresh instances/target:  130916
failed constructor attempts/target: 2
implicit repeat-finalize/target:     130914
public API calls/target:             4581379
public API calls, both targets:      9162758
case-generator yields, two passes:   261832
hashed/fed bytes, full observation:  8116024048
peak live case payload bytes:        1068553
stable between-call transient/target: 151
arbitrary-schedule instantaneous/target: 152
frozen-corpus instantaneous/target:  129
frozen-corpus operation-boundary/target: 91
peak counted live material bound:    1068953
```

"Target" means one candidate or one reference. Public API calls count every
encoded feed/end/finalize/constructor operation except no-dict assertion, plus
the mask-directed implicit repeat finalize. Full-observation bytes are two
oracle encodings plus identical feed payload delivered once to each target.
Generator iterations mean yielded case tuples only. Peak counted live material
uses the conservative arbitrary-schedule instantaneous bound: case payload plus
two 152-byte target bounds and one 96-byte hash/scalar scratch bound. The stable
151 value is 128 stderr candidate plus 23 stdout probe; the conservative 152
allows the momentary 129th stderr byte before poison plus that probe. Python
object headers and immutable module literals are excluded.

## Candidate identity and operation renderer

Every case first constructs a fresh reference and exact candidate instance;
`type(candidate) is cls`. Setup records directly assign only the three fixed
slots to both. Operations use fixed `if/elif` tag dispatch in numeric order.
Typed values are created runner-side once per typed operation. In particular,
the fixed `_WrongObject` instance and fixed `_BytesChild(b"x")` instance for an
operation are passed by identical object identity to reference and candidate;
neither target may receive a separately constructed substitute. Direct retained
class functions drive candidate methods. Result gates, erasure gates, identity gates,
post-finalize error gates, and class/namespace/builtins/sys.path/sys.modules
snapshots run in fixed order after encoded operations. Candidate-observed values
are compared only to case literals and reference results and never influence a
lookup or later case.

## Static checker renderer
The fenced literal template in this section is the sole static-checker byte
authority. It contains the authoritative production validators, independent
category 1-7 renderer, and mutation manifest; no separate prose mutation
table is authoritative. Earlier shorter symbol/function/signature lists are
retired.


The fenced block below is a syntactically complete ASCII/LF candidate for
`ref/m8-023-step3-frozen:tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_trace_parser_runtime_qualification.py`.
Its symbolic size is `93517` bytes and its post-source-commit-substitution size
is `93531` bytes.
The implementation renderer replaces each `@@...@@` token exactly once.
`@@SOURCE_CONTRACT_COMMIT@@` is the architecture-declared symbolic input and
is replaced by the eventual 40-byte commit OID before any implementation hash
is derived. All remaining OID/tree slots are fixed at 40 bytes and all
SHA-384 slots at 96 bytes; their replacements must preserve width.

```python
import ast
import hashlib
import json
import os
import stat
import subprocess
import sys

SOURCE_CONTRACT_COMMIT = "@@SOURCE_CONTRACT_COMMIT@@"
SOURCE_CONTRACT_PARENT = "8971c85cba5469688f0fec6177f89ecb94d0a370"
SOURCE_CONTRACT_TREE = "@@SOURCE_CONTRACT_TREE________________@@"
REPO = "$SIGRELAY_REPO_ROOT"
BRANCH = "task/m8-023-implement-native-v2-application-suite-runtime"
UPSTREAM = "origin/task/m8-023-implement-native-v2-application-suite-runtime"
PYTHON = "/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9"
SUITE = "tools/m8_022_application_suite_requalification_v5"
RUNNER = SUITE + "/scripts/qualify_stage3_diagnostic_trace_parser_runtime.py"
CHECKER = SUITE + "/scripts/check_stage3_diagnostic_trace_parser_runtime_qualification.py"
PARSER = SUITE + "/scripts/stage3_diagnostic_trace_parser.py"
POLICY = SUITE + "/schema/stage3_diagnostic_trace_policy.json"
OLD_CHECKER = SUITE + "/scripts/check_stage3_diagnostic_trace_parser.py"
SCHEMA = SUITE + "/schema/successor_contract.json"
README = SUITE + "/README.md"
ALLOWED = (RUNNER, CHECKER, SCHEMA, README)
FROZEN_ALLOWED_PARENT_DIRECTORIES = ("apps/flutter_app/android/.kotlin", "apps/flutter_app/android/.kotlin/sessions", "experiments/.home", "experiments/.spacetime-cache", "experiments/.spacetime-data", "experiments/.spacetime-root", "experiments/.spacetime-runtime-data/cache", "experiments/.spacetime-runtime-data/cache/wasmtime", "experiments/.spacetime-runtime-data/control-db/blobs", "native/v2_dev_application_suite/crates/core/examples")
PARSER_BLOB_OID = "cb85a1373d0606e93330bf4c71cfc4b797c66df5"
PARSER_RAW_SHA384 = "fc0cbd7d0e739cd57cebcb89c0743469f84311f3010d3ad004ee091e318e4206c6158754490bee123625d3be816a5b59"
PARSER_CANONICAL_SHA384 = "a835381fd7eb0f97c0fce4b0ad0e31d79d56f0322652a42e54fe1f30216add15c98fae22efcb63eba1703b21f2b1db7f"
POLICY_BLOB_OID = "e18ecd3abe2b28faac88d7ab886f3007489dc38a"
POLICY_RAW_SHA384 = "09fef8d995e913698ec9e1083585a6f9df7ce280932542c9eb5d695cbbd5d6cb7616a0924cb45908366bc97a6253e3a7"
OLD_CHECKER_BLOB_OID = "d8d9db6f0aa3c1f653a955502afbdd70be294656"
OLD_CHECKER_RAW_SHA384 = "8ad49016f833812d2b4e76afbfde5bcb32b21458be4e4a23a6ec07f72fd1b2630b251935cc48306876bce252d0385859"
PARENT_SCHEMA_BLOB = "da5dafa032a20d83f3e0178241b6155ecd03a02c"
PARENT_README_BLOB = "a6b5113263d0df1b83cf451d49bffe065b80bb41"
RUNNER_BLOB_OID = "@@RUNNER_BLOB_OID_____________________@@"
RUNNER_RAW_SHA384 = "@@RUNNER_RAW_SHA384_96_HEX____________________________________________________________________@@"
RUNNER_CANONICAL_SHA384 = "@@RUNNER_CANONICAL_SHA384_96_HEX______________________________________________________________@@"
CHECKER_CANONICAL_SHA384 = "@@CHECKER_CANONICAL_SHA384_96_HEX_____________________________________________________________@@"
SCHEMA_RAW_SHA384 = "@@SCHEMA_RAW_SHA384_96_HEX____________________________________________________________________@@"
README_RAW_SHA384 = "@@README_RAW_SHA384_96_HEX____________________________________________________________________@@"
ORACLE_SHA384 = "95747ae190ce5a477d5ff6aa52690e432beb1256c1250e06ec120d62b2554e6e7638ac28e06cabea31d25ea947404c68"
ORACLE_CASES = 130916
ORACLE_EXPANDED_BYTES = 2041529773
ORACLE_INPUT_BYTES = 2016482251
ORACLE_OPERATION_RECORDS = 4450466
ORACLE_SETUP_RECORDS = 8
ORACLE_MAX_CASE_INPUT = 1068553
ORACLE_MAX_OPERATION_RECORDS = 19980
PREFIX = b"SIGRELAY_M8_023_DIAG_V1|"
EVENTS = ("TEST_ENTERED", "BUILDER_ENTERED", "CANDIDATE_RETURNED", "COMPARATOR_ENTERED", "COMPARATOR_RETURNED_OK", "TEST_RETURNED_OK")
KINDS = ("EVENT", "BEGIN", "OK", "FAIL")
CATEGORY_COUNTS = (1490, 58892, 37846, 7834, 24750, 7, 97)
EXPECTED_IMPORTS = ("builtins", "hashlib", "inspect", "itertools", "os", "stat", "struct", "sys")
EXPECTED_CLASSES = ("_WrongObject", "_BytesChild", "_ReferenceDFA", "_GateFailure")
EXPECTED_CLASS_FUNCTIONS = (("_WrongObject", ()), ("_BytesChild", ()), ("_ReferenceDFA", ("__init__", "_require_open", "_seal_policy", "_consume_protocol_line", "feed_stdout", "feed_stderr", "end_stdout", "end_stderr", "finalize")), ("_GateFailure", ("__init__",)))
EXPECTED_FUNCTIONS = ("_fail", "_u16", "_u32", "_line", "_success_tokens", "_failure_trace", "_read_fixed_fd", "_stable_stat", "_close_descriptors", "_open_runner", "_open_parser", "_open_python", "_git_blob_oid", "_canonical_runner_hash", "_canonical_parser_hash", "_cache_absent", "_interpreter_gate", "_runner_gate", "_parser_gate", "_chunks_whole", "_chunks_line", "_chunks_field", "_chunks_byte", "_chunks_mixed", "_eof_operations", "_case_canonical", "_case_splits", "_case_interleavings", "_case_dfa", "_grammar_payloads", "_binary_megabyte", "_case_framing", "_case_caps", "_case_lifecycle", "_cases", "_encode_case_into", "_oracle_pass", "_candidate_namespace", "_class_gate", "_new_pair", "_apply_setup", "_typed_value", "_run_operation", "_result_gate", "_erasure_gate", "_post_state_gate", "_run_cases", "_pass_line", "_fail_line", "_emit_terminal", "_main")
PASS_PREFIX = "stage-3 diagnostic trace-parser runtime qualification: PASS ("
GIT_PREFIX = ("/usr/bin/git", "--no-replace-objects", "-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null", "-c", "diff.external=", "-c", "filter.lfs.process=", "-c", "filter.lfs.smudge=", "-c", "filter.lfs.clean=", "-c", "credential.helper=", "-C", REPO)
GIT_SUFFIXES = (("status", "--porcelain=v2", "--branch", "-z", "--untracked-files=all", "--ignored=matching"), ("rev-parse", "--verify", "HEAD"), ("rev-parse", "--verify", "HEAD^{tree}"), ("rev-parse", "--verify", "refs/heads/" + BRANCH), ("rev-parse", "--verify", "refs/remotes/" + UPSTREAM), ("rev-list", "--left-right", "--count", UPSTREAM + "...HEAD"), ("rev-list", "--parents", "-n", "1", "HEAD"), ("ls-files", "--stage", "-v", "-z"), ("ls-tree", "-r", "-z", "--full-tree", "HEAD"), ("ls-tree", "-r", "-z", "--full-tree", SOURCE_CONTRACT_COMMIT), ("cat-file", "--batch-check"), ("cat-file", "--batch"), ("config", "--null", "--list", "--show-origin"), ("check-ignore", "-z", "--stdin"), ("ls-files", "--others", "--exclude-standard", "-z"), ("ls-files", "--others", "--ignored", "--exclude-standard", "-z"))
GIT_ENV = {"PATH": "/usr/bin:/bin", "LC_ALL": "C", "LANG": "C", "GIT_CONFIG_NOSYSTEM": "1", "GIT_TERMINAL_PROMPT": "0", "GIT_OPTIONAL_LOCKS": "0"}
FORBIDDEN_AST_NAMES = ("eval", "execfile", "open", "getattr", "setattr", "globals", "locals", "vars", "__import__")
FORBIDDEN_MODULES = ("asyncio", "importlib", "multiprocessing", "random", "runpy", "signal", "socket", "subprocess", "threading", "time")
_CONTROL_APPROVED = False
MUTATIONS = (
    ('drop_isolated_flag', "runner", b'sys.flags.isolated != 1', b'sys.flags.isolated != 0', 'runner_interpreter_gate', 'runner invocation flags'),
    ('drop_no_site_flag', "runner", b'sys.flags.no_site != 1', b'sys.flags.no_site != 0', 'runner_interpreter_gate', 'runner invocation flags'),
    ('drop_no_bytecode_flag', "runner", b'sys.dont_write_bytecode is not True', b'sys.dont_write_bytecode is True', 'runner_interpreter_gate', 'runner invocation flags'),
    ('change_interpreter_identity', "runner", b'PYTHON_RAW_SHA384 = "e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b"', b'PYTHON_RAW_SHA384 = "0223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b"', 'runner_interpreter_gate', 'interpreter authority'),
    ('change_runner_size', "runner", b'RUNNER_SIZE_TEXT = "00063424"', b'RUNNER_SIZE_TEXT = "99999999"', 'runner_loader_gate', 'physical file authority'),
    ('add_second_parser_open', "runner", b'parser_bytes = _open_parser()\n    module_snapshot', b'parser_bytes = _open_parser()\n    parser_bytes = _open_parser()\n    module_snapshot', 'runner_loader_gate', 'single-buffer loader'),
    ('add_parser_seek', "runner", b'before = os.fstat(fd)\n    if not stat.S_ISREG', b'before = os.fstat(fd)\n    os.lseek(fd, 0, 0)\n    if not stat.S_ISREG', 'runner_loader_gate', 'single-buffer loader'),
    ('add_path_import', "runner", b'import sys\n\nSOURCE_CONTRACT_COMMIT', b'import sys\nimport stage3_diagnostic_trace_parser\n\nSOURCE_CONTRACT_COMMIT', 'runner_capability_gate', 'forbidden loader capability'),
    ('add_importlib', "runner", b'import inspect\nimport itertools', b'import inspect\nimport importlib\nimport itertools', 'runner_capability_gate', 'forbidden loader capability'),
    ('add_sys_path_write', "runner", b'if any(item.startswith("$SIGRELAY_REPO_ROOT") for item in sys.path):', b'sys.path.append("$SIGRELAY_REPO_ROOT")\n    if any(item.startswith("$SIGRELAY_REPO_ROOT") for item in sys.path):', 'runner_capability_gate', 'forbidden module capability'),
    ('add_sys_modules_write', "runner", b'namespace, private_builtins = _candidate_namespace()', b'sys.modules["_sigrelay_stage3_qualified_parser"] = namespace\n    namespace, private_builtins = _candidate_namespace()', 'runner_capability_gate', 'forbidden module capability'),
    ('drop_nofollow', "runner", b'final = os.open("stage3_diagnostic_trace_parser.py", os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)', b'final = os.open("stage3_diagnostic_trace_parser.py", os.O_RDONLY | os.O_CLOEXEC, dir_fd=current)', 'runner_loader_gate', 'root-anchored nofollow walk'),
    ('drop_dir_fd', "runner", b'final = os.open("stage3_diagnostic_trace_parser.py", os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW, dir_fd=current)', b'final = os.open("stage3_diagnostic_trace_parser.py", os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW)', 'runner_loader_gate', 'root-anchored nofollow walk'),
    ('drop_mode_gate', "runner", b'if stat.S_IMODE(before.st_mode) != expected_mode:\n        _fail("AUTHORITY")', b'if False:\n        _fail("AUTHORITY")', 'runner_loader_gate', 'physical file authority'),
    ('drop_link_gate', "runner", b'if before.st_nlink != 1:\n        _fail("AUTHORITY")', b'if before.st_nlink < 1:\n        _fail("AUTHORITY")', 'runner_loader_gate', 'physical file authority'),
    ('drop_size_gate', "runner", b'if before.st_size != expected_size:\n        _fail("AUTHORITY")', b'if before.st_size < expected_size:\n        _fail("AUTHORITY")', 'runner_loader_gate', 'physical file authority'),
    ('drop_stable_stat', "runner", b'if not _stable_stat(before, after):\n        _fail("LOADER")', b'if _stable_stat(before, after):\n        pass', 'runner_loader_gate', 'stable single-FD authority'),
    ('drop_eof_probe', "runner", b'if os.read(fd, 1) != b"":\n        _fail("LOADER")', b'if False:\n        _fail("LOADER")', 'runner_loader_gate', 'single-buffer loader'),
    ('drop_parser_blob', "runner", b'if _git_blob_oid(parser_bytes) != PARSER_BLOB_OID:', b'if _git_blob_oid(parser_bytes) == PARSER_BLOB_OID:', 'runner_hash_gate', 'parser hash closure'),
    ('drop_parser_raw', "runner", b'if hashlib.sha384(parser_bytes).hexdigest() != PARSER_RAW_SHA384:', b'if hashlib.sha384(parser_bytes).hexdigest() == PARSER_RAW_SHA384:', 'runner_hash_gate', 'parser hash closure'),
    ('drop_parser_canonical', "runner", b'if _canonical_parser_hash(parser_bytes) != PARSER_CANONICAL_SHA384:', b'if _canonical_parser_hash(parser_bytes) == PARSER_CANONICAL_SHA384:', 'runner_hash_gate', 'parser hash closure'),
    ('drop_runner_self_hash', "runner", b'if _canonical_runner_hash(runner_bytes) != RUNNER_CANONICAL_SHA384:', b'if _canonical_runner_hash(runner_bytes) == RUNNER_CANONICAL_SHA384:', 'runner_hash_gate', 'runner hash closure'),
    ('expand_builtins_open', "runner", b'"RuntimeError": RuntimeError,\n    }', b'"RuntimeError": RuntimeError,\n        "open": open,\n    }', 'runner_namespace_gate', 'restricted builtins closure'),
    ('expand_builtins_import', "runner", b'"RuntimeError": RuntimeError,\n    }', b'"RuntimeError": RuntimeError,\n        "__import__": builtins.__import__,\n    }', 'runner_namespace_gate', 'restricted builtins closure'),
    ('expand_builtins_eval', "runner", b'"RuntimeError": RuntimeError,\n    }', b'"RuntimeError": RuntimeError,\n        "eval": eval,\n    }', 'runner_namespace_gate', 'restricted builtins closure'),
    ('expand_builtins_exec', "runner", b'"RuntimeError": RuntimeError,\n    }', b'"RuntimeError": RuntimeError,\n        "exec": exec,\n    }', 'runner_namespace_gate', 'restricted builtins closure'),
    ('expand_builtins_compile', "runner", b'"RuntimeError": RuntimeError,\n    }', b'"RuntimeError": RuntimeError,\n        "compile": compile,\n    }', 'runner_namespace_gate', 'restricted builtins closure'),
    ('split_exec_namespaces', "runner", b'exec(code, namespace, namespace)', b'exec(code, namespace, {})', 'runner_namespace_gate', 'candidate namespace identity'),
    ('accept_caller_class', "runner", b'def _new_pair(cls, functions):', b'def _new_pair(cls, functions, caller=None):', 'runner_class_gate', 'internal exact class construction'),
    ('add_subclass', "runner", b'candidate = cls()', b'candidate = type("Child", (cls,), {})()', 'runner_class_gate', 'internal exact class construction'),
    ('add_callback', "runner", b'def _new_pair(cls, functions):', b'def _new_pair(cls, functions, callback):', 'runner_capability_gate', 'forbidden callback capability'),
    ('add_dynamic_getattr', "runner", b'candidate_value = functions[4](candidate, payload)', b'candidate_value = getattr(candidate, "feed_stdout")(payload)', 'runner_class_gate', 'fixed candidate API dispatch'),
    ('candidate_expected_source', "runner", b'expected = ("TRACE_FAILURE", PHASES[phase])', b'expected = ("TRACE_FAILURE", candidate._failure_id)', 'runner_oracle_gate', 'independent oracle source'),
    ('candidate_failure_allowlist', "runner", b'if value[0] == "TRACE_FAILURE" and value[1] not in FAILURE_IDS:', b'if value[0] == "TRACE_FAILURE" and value[1] not in namespace["_EXPECTED"]:', 'runner_oracle_gate', 'independent oracle source'),
    ('weaken_result_isinstance', "runner", b'if type(value) is not tuple or len(value) != 2:', b'if not isinstance(value, tuple) or len(value) != 2:', 'runner_result_gate', 'exact result identity'),
    ('drop_repeat_finalize', "runner", b'if mask & 8:\n            repeated_reference', b'if False:\n            repeated_reference', 'runner_result_gate', 'result identity gate'),
    ('drop_state_erasure', "runner", b'if mask & 16:\n            _erasure_gate', b'if False:\n            _erasure_gate', 'runner_result_gate', 'state erasure gate'),
    ('drop_post_state', "runner", b'if mask & 1024:\n            _post_state_gate', b'if False:\n            _post_state_gate', 'runner_result_gate', 'post-state gate'),
    ('drop_case', "runner", b'for value in _case_lifecycle():\n        yield value', b'for value in _case_lifecycle():\n        break', 'runner_oracle_gate', 'oracle count and digest'),
    ('swap_case', "runner", b'for value in _case_canonical():\n        yield value\n    for value in _case_splits():', b'for value in _case_splits():\n        yield value\n    for value in _case_canonical():', 'runner_oracle_gate', 'oracle count and digest'),
    ('change_case_payload', "runner", b'b"ordinary\\n"', b'b"ordinary!\\n"', 'runner_oracle_gate', 'oracle count and digest'),
    ('change_case_mask', "runner", b'yield (7, "L/N/ALL", 1567,', b'yield (7, "L/N/ALL", 1055,', 'runner_oracle_gate', 'oracle count and digest'),
    ('duplicate_merge_stdout_eof', "runner", b'stdout_operations = (\n            (1, STDOUT_MERGE_CHUNKS[0]),', b'stdout_operations = (\n            (5, None),\n            (1, STDOUT_MERGE_CHUNKS[0]),', 'runner_oracle_gate', 'oracle count and digest'),
    ('drop_merge_operation_count', "runner", b'if stderr_index != 5 or stdout_index != 5 or len(operations) != 10:', b'if stderr_index != 5 or stdout_index != 5:', 'runner_oracle_gate', 'oracle count and digest'),
    ('add_while', "runner", b'for count in range(len(trace)):\n        if offset == len(trace):', b'while offset < len(trace):\n        if offset == len(trace):', 'runner_capability_gate', 'finite control-flow closure'),
    ('add_recursion', "runner", b'def _chunks_whole(trace, unused):\n    return (trace,)', b'def _chunks_whole(trace, unused):\n    return _chunks_whole(trace, unused)', 'runner_capability_gate', 'finite control-flow closure'),
    ('add_thread', "runner", b'import struct\nimport sys', b'import struct\nimport threading\nimport sys', 'runner_capability_gate', 'forbidden runtime capability'),
    ('add_signal', "runner", b'import stat\nimport struct', b'import stat\nimport signal\nimport struct', 'runner_capability_gate', 'forbidden runtime capability'),
    ('add_subprocess', "runner", b'import struct\nimport sys', b'import struct\nimport subprocess\nimport sys', 'runner_capability_gate', 'forbidden runtime capability'),
    ('add_timeout', "runner", b'_oracle_pass()\n    namespace', b'signal.alarm(600)\n    _oracle_pass()\n    namespace', 'runner_capability_gate', 'forbidden runtime capability'),
    ('add_environment_read', "runner", b'_cache_absent()\n    python_bytes', b'os.environ.get("PATH")\n    _cache_absent()\n    python_bytes', 'runner_capability_gate', 'forbidden environment capability'),
    ('add_output_file', "runner", b'_emit_terminal(1, _pass_line(), 0)', b'open("qualification.out", "wb").write(b"PASS")\n    _emit_terminal(1, _pass_line(), 0)', 'runner_capability_gate', 'forbidden persistence capability'),
    ('add_cache_write', "runner", b'sys.dont_write_bytecode is not True', b'sys.dont_write_bytecode is not False', 'runner_capability_gate', 'forbidden cache capability'),
    ('change_terminal', "runner", b'SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V1|PASS|PARSER=', b'SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V2|PASS|PARSER=', 'runner_terminal_gate', 'closed terminal protocol'),
    ('emit_exception_text', "runner", b'except BaseException:\n    _emit_terminal(2, _fail_line(0, "INTERNAL"), 1)', b'except BaseException as error:\n    _emit_terminal(2, str(error) + "\\n", 1)', 'runner_terminal_gate', 'closed terminal protocol'),
    ('change_source_contract', "runner", SOURCE_CONTRACT_COMMIT.encode("ascii"), b"f" * 40, 'runner_text_gate', 'source contract authority'),
    ("change_parent", "lifecycle", SOURCE_CONTRACT_PARENT.encode("ascii"), b"0" * 40, "lifecycle_gate", "repository lifecycle"),
    ("change_delta_path", "index", README.encode("ascii"), (SUITE + "/README.txt").encode("ascii"), "index_gate", "exact four-path delta"),
    ("change_mode", "index", b"100644", b"100755", "index_gate", "exact path mode closure"),
    ("change_index_flag", "index_record", b"H 100644", b"S 100644", "parse_git_records", "index flag closure"),
    ("change_config", "config", b"core.repositoryformatversion", b"alias.x", "config_gate", "repository config closure"),
    ("drop_optional_locks", "git_env", b'"GIT_OPTIONAL_LOCKS": "0"', b'"GIT_OPTIONAL_LOCKS": "1"', "run_git_once", "read-only Git child closure"),
    ("change_git_dir", "control", b".git", b".git-alt", "git_control_gate", "canonical Git control closure"),
    ("add_alternates", "control", b"objects\nrefs/heads/", b"objects\ninfo/alternates\nrefs/heads/", "git_control_gate", "canonical Git control closure"),
    ("add_replace_ref", "control", b"refs/heads/", b"refs/replace/", "git_control_gate", "canonical Git control closure"),
    ("change_index_extension", "control", b"TREE", b"FSMN", "git_control_gate", "canonical Git control closure"),
    ("change_frozen_blob", "parent", PARSER_BLOB_OID.encode("ascii"), b"0" * 40, "frozen_authority_gate", "frozen authority closure"),
    ("change_schema_counter", "schema", b'"runner_child_process_launch_capability": false,\n    "generator_executions_delta": 0,\n    "attempt_slots_delta": 0,\n    "supervisor_owned_cargo_process_starts_delta": 0,\n    "retained_successor_bytes_delta": 0,\n    "historical_generator_executions": 2', b'"runner_child_process_launch_capability": false,\n    "generator_executions_delta": 0,\n    "attempt_slots_delta": 0,\n    "supervisor_owned_cargo_process_starts_delta": 0,\n    "retained_successor_bytes_delta": 0,\n    "historical_generator_executions": 3', "schema_gate", "schema truth closure"),
    ("change_schema_nonclaim", "schema", b'"successor_claim": false', b'"successor_claim": true', "schema_gate", "schema truth closure"),
    ("change_readme_nonclaim", "readme", b"only, not a\nlive parser", b"only, a\nlive parser", "readme_gate", "README truth closure"),
    ("add_checker_second_subprocess", "checker", b"completed = subprocess." + b"run(GIT_PREFIX + suffix, input=stdin, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=GIT_ENV, check=False)", b"subprocess." + b"run(GIT_PREFIX + suffix, input=stdin, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=GIT_ENV, check=False)\n    completed = subprocess." + b"run(GIT_PREFIX + suffix, input=stdin, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=GIT_ENV, check=False)", "checker_capability_gate", "single Git subprocess site"),
    ("add_checker_candidate_compile", "checker", b"def canonicalize_" + b"runner(data):", b"def _candidate_compile(data):\n    return compile(data, '<candidate>', 'exec')\n\ndef canonicalize_" + b"runner(data):", "checker_capability_gate", "checker candidate execution capability"),
    ("add_checker_candidate_exec", "checker", b"def canonicalize_" + b"runner(data):", b"def _candidate_exec(code):\n    exec(code, {})\n\ndef canonicalize_" + b"runner(data):", "checker_capability_gate", "checker candidate execution capability"),
    ("add_checker_candidate_eval", "checker", b"def canonicalize_" + b"runner(data):", b"def _candidate_eval(data):\n    return eval(data)\n\ndef canonicalize_" + b"runner(data):", "checker_capability_gate", "checker candidate execution capability"),
    ("make_git_argv_mutable", "checker", b"subprocess." + b"run(GIT_PREFIX + suffix, input=stdin", b"subprocess." + b"run(list(GIT_" + b"PREFIX) + list(" + b"suffix), input=stdin", "checker_capability_gate", "immutable Git argv closure"),
    ("change_staged_status", "status", b"1 A. N... 000000 100644 100644 " + b"0" * 40 + b" " + b"1" * 40 + b" " + RUNNER.encode("utf-8"), b"1 AM N... 000000 100644 100644 " + b"0" * 40 + b" " + b"1" * 40 + b" " + RUNNER.encode("utf-8"), "status_gate", "staged status closure"),
    ("tab_status_path_separator", "status", b"1 A. N... 000000 100644 100644 " + b"0" * 40 + b" " + b"1" * 40 + b" " + RUNNER.encode("utf-8"), b"1 A. N... 000000 100644 100644 " + b"0" * 40 + b" " + b"1" * 40 + b"\t" + RUNNER.encode("utf-8"), "status_gate", "staged status closure"),
    ("change_status_header", "status", b"# branch.ab +0 -0", b"# branch.ab +9 -0", "status_gate", "staged status closure"),
    ("change_candidate_physical_mode", "candidate_physical", b"420", b"493", "worktree_gate", "physical mode closure"),
    ("drop_frozen_exec_bit", "frozen_physical", b"493", b"420", "worktree_gate", "physical mode closure"),
    ("drop_snapshot_raw_index", "snapshot", b"RAW_INDEX=", b"INDEX_RAW=", "snapshot_gate", "repository snapshot closure"),
    ("add_unexpected_directory", "directory", b"expected", b"unexpected", "directory_gate", "directory inventory closure"),
)

class CheckFailure(BaseException):
    __slots__ = ("message",)

    def __init__(self, message):
        self.message = message

def fail(message):
    raise CheckFailure(message)

def sha384(data):
    return hashlib.sha384(data).hexdigest()

def git_blob_oid(data):
    return hashlib.sha1(b"blob " + str(len(data)).encode("ascii") + b"\x00" + data).hexdigest()

def canonicalize_runner(data):
    marker = b"RUNNER_CANONICAL_" + b'SHA384 = "'
    if data.count(marker) != 1:
        fail("runner canonical slot")
    start = data.index(marker) + len(marker)
    value = data[start:start + 96]
    if len(value) != 96 or data[start + 96:start + 97] != b'"':
        fail("runner canonical slot")
    if value.decode("ascii") != RUNNER_CANONICAL_SHA384:
        fail("runner canonical slot")
    return data[:start] + b"0" * 96 + data[start + 96:]

def canonicalize_checker(data):
    replacements = ((b"CHECKER_CANONICAL_" + b'SHA384 = "', CHECKER_CANONICAL_SHA384), (b"SCHEMA_RAW_" + b'SHA384 = "', SCHEMA_RAW_SHA384), (b"README_RAW_" + b'SHA384 = "', README_RAW_SHA384))
    result = data
    for marker, expected in replacements:
        if result.count(marker) != 1:
            fail("checker canonical slot")
        start = result.index(marker) + len(marker)
        value = result[start:start + 96]
        if value.decode("ascii") != expected or result[start + 96:start + 97] != b'"':
            fail("checker canonical slot")
        result = result[:start] + b"0" * 96 + result[start + 96:]
    return result

def _read_control_fd(parent_fd, name, maximum, required):
    flags = os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW
    try:
        fd = os.open(name, flags, dir_fd=parent_fd)
    except FileNotFoundError:
        if required:
            fail("canonical Git control closure")
        return None
    try:
        before = os.fstat(fd)
        if not stat.S_ISREG(before.st_mode) or before.st_nlink != 1 or before.st_size > maximum:
            fail("canonical Git control closure")
        chunks = []
        remaining = maximum + 1
        for unused in range(maximum + 2):
            if remaining == 0:
                break
            chunk = os.read(fd, min(65536, remaining))
            if chunk == b"":
                break
            chunks.append(chunk)
            remaining -= len(chunk)
        if os.read(fd, 1) != b"":
            fail("canonical Git control closure")
        after = os.fstat(fd)
        before_values = (before.st_dev, before.st_ino, before.st_mode, before.st_nlink, before.st_size, before.st_mtime_ns, before.st_ctime_ns)
        after_values = (after.st_dev, after.st_ino, after.st_mode, after.st_nlink, after.st_size, after.st_mtime_ns, after.st_ctime_ns)
        if before_values != after_values:
            fail("canonical Git control closure")
        return b"".join(chunks)
    finally:
        os.close(fd)

def _open_control_dir(parent_fd, name):
    flags = os.O_RDONLY | os.O_CLOEXEC | os.O_NOFOLLOW | os.O_DIRECTORY
    try:
        fd = os.open(name, flags, dir_fd=parent_fd)
    except OSError:
        fail("canonical Git control closure")
    info = os.fstat(fd)
    if not stat.S_ISDIR(info.st_mode):
        os.close(fd)
        fail("canonical Git control closure")
    return fd

def _absent_control(parent_fd, name):
    try:
        info = os.stat(name, dir_fd=parent_fd, follow_symlinks=False)
    except FileNotFoundError:
        return
    if info is not None:
        fail("canonical Git control closure")

def _parse_index_control(data):
    if len(data) < 32 or data[:4] != b"DIRC" or data[-20:] != hashlib.sha1(data[:-20]).digest():
        fail("canonical Git control closure")
    version = int.from_bytes(data[4:8], "big")
    count = int.from_bytes(data[8:12], "big")
    if version not in (2, 3):
        fail("canonical Git control closure")
    offset = 12
    for unused in range(count):
        if offset + 62 > len(data) - 20:
            fail("canonical Git control closure")
        flags = int.from_bytes(data[offset + 60:offset + 62], "big")
        if flags & 0x4000:
            fail("canonical Git control closure")
        end = data.find(b"\x00", offset + 62, len(data) - 20)
        if end < 0:
            fail("canonical Git control closure")
        entry_length = end + 1 - offset
        offset += (entry_length + 7) & ~7
    while offset < len(data) - 20:
        if offset + 8 > len(data) - 20:
            fail("canonical Git control closure")
        signature = data[offset:offset + 4]
        size = int.from_bytes(data[offset + 4:offset + 8], "big")
        if signature != b"TREE" or offset + 8 + size > len(data) - 20:
            fail("canonical Git control closure")
        offset += 8 + size
    if offset != len(data) - 20:
        fail("canonical Git control closure")

def git_control_gate(fixture=None):
    global _CONTROL_APPROVED
    if fixture is not None:
        required = (b".git\n", b"objects\n", b"refs/heads/\n", b"TREE\n")
        forbidden = (b".git-alt\n", b"info/alternates\n", b"refs/replace/\n", b"FSMN\n")
        if any(fixture.count(item) != 1 for item in required) or any(item in fixture for item in forbidden):
            fail("canonical Git control closure")
        return b""
    control_records = []
    root = os.open("/", os.O_RDONLY | os.O_CLOEXEC | os.O_DIRECTORY | os.O_NOFOLLOW)
    current = root
    try:
        for component in ("example", "local", "Projects", "sigRelay"):
            next_fd = _open_control_dir(current, component)
            if current != root:
                os.close(current)
            current = next_fd
        git_fd = _open_control_dir(current, ".git")
        try:
            _absent_control(current, ".git-alt")
            _absent_control(git_fd, "commondir")
            _absent_control(git_fd, "shallow")
            if any(name.startswith("sharedindex.") for name in os.listdir(git_fd)):
                fail("canonical Git control closure")
            head = _read_control_fd(git_fd, "HEAD", 4096, True)
            config = _read_control_fd(git_fd, "config", 1048576, True)
            index = _read_control_fd(git_fd, "index", 16777216, True)
            packed = _read_control_fd(git_fd, "packed-refs", 16777216, False)
            control_records.extend(("HEAD=" + sha384(head), "CONFIG=" + sha384(config), "INDEX=" + sha384(index), "PACKED_REFS=" + ("ABSENT" if packed is None else sha384(packed))))
            lowered_config = b"".join(config.lower().split())
            forbidden_config = (b"[include]", b"[includeif", b"[alias", b"[filter", b"[credential", b"worktreeconfig", b"fsmonitor", b"hookspath", b"attributesfile", b"excludesfile", b"diff.external", b"replaceobjects")
            if head != ("ref: refs/heads/" + BRANCH + "\n").encode("ascii") or any(token in lowered_config for token in forbidden_config):
                fail("canonical Git control closure")
            _parse_index_control(index)
            objects_fd = _open_control_dir(git_fd, "objects")
            refs_fd = _open_control_dir(git_fd, "refs")
            info_fd = _open_control_dir(git_fd, "info")
            try:
                info_objects_fd = _open_control_dir(objects_fd, "info")
                try:
                    _absent_control(info_objects_fd, "alternates")
                finally:
                    os.close(info_objects_fd)
                _absent_control(refs_fd, "replace")
                _absent_control(info_fd, "grafts")
                for refname in ("heads/" + BRANCH, "remotes/" + UPSTREAM):
                    parts = refname.split("/")
                    parent_fd = refs_fd
                    opened = []
                    try:
                        for part in parts[:-1]:
                            parent_fd = _open_control_dir(parent_fd, part)
                            opened.append(parent_fd)
                        value = _read_control_fd(parent_fd, parts[-1], 4096, False)
                        if value is None:
                            if packed is None:
                                fail("canonical Git control closure")
                            full_ref = ("refs/" + refname).encode("ascii")
                            matches = [record for record in packed.splitlines() if record.endswith(b" " + full_ref)]
                            if len(matches) != 1:
                                fail("canonical Git control closure")
                            value = matches[0].split(b" ", 1)[0] + b"\n"
                        if value is not None and (len(value) != 41 or value[-1:] != b"\n"):
                            fail("canonical Git control closure")
                        control_records.append("REF|" + refname + "=" + sha384(value))
                    finally:
                        for opened_fd in reversed(opened):
                            os.close(opened_fd)
                fixed_oids = (SOURCE_CONTRACT_COMMIT, SOURCE_CONTRACT_PARENT, SOURCE_CONTRACT_TREE, PARSER_BLOB_OID, POLICY_BLOB_OID, OLD_CHECKER_BLOB_OID, PARENT_SCHEMA_BLOB, PARENT_README_BLOB)
                for oid in fixed_oids:
                    prefix_fd = _open_control_dir(objects_fd, oid[:2])
                    try:
                        _read_control_fd(prefix_fd, oid[2:], 16777216, True)
                    finally:
                        os.close(prefix_fd)
            finally:
                os.close(info_fd)
                os.close(refs_fd)
                os.close(objects_fd)
        finally:
            os.close(git_fd)
    finally:
        if current != root:
            os.close(current)
        os.close(root)
    _CONTROL_APPROVED = True
    return ("\n".join(sorted(control_records)) + "\n").encode("ascii")

def run_git_once(suffix, stdin, test_environment=None):
    environment = GIT_ENV if test_environment is None else test_environment
    if environment.get("GIT_OPTIONAL_LOCKS") != "0" or set(environment) != set(GIT_ENV):
        fail("read-only Git child closure")
    if test_environment is not None:
        return b""
    if not _CONTROL_APPROVED:
        fail("read-only Git child closure")
    if suffix not in GIT_SUFFIXES:
        fail("read-only Git child closure")
    completed = subprocess.run(GIT_PREFIX + suffix, input=stdin, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=GIT_ENV, check=False)
    if suffix == ("check-ignore", "-z", "--stdin") and completed.returncode == 1 and completed.stdout == b"" and completed.stderr == b"":
        return b""
    if completed.returncode != 0 or completed.stderr != b"":
        fail("read-only Git child closure")
    if suffix == ("cat-file", "--batch"):
        header, remainder = completed.stdout.split(b"\n", 1)
        fields = header.split()
        if stdin is None or len(fields) != 3 or fields[0] != stdin.rstrip(b"\n") or fields[1] != b"blob":
            fail("read-only Git child closure")
        size = int(fields[2])
        if len(remainder) != size + 1 or remainder[-1:] != b"\n":
            fail("read-only Git child closure")
        return remainder[:-1]
    return completed.stdout

def parse_git_records(data):
    result = {}
    for record in data.split(b"\x00"):
        if record == b"":
            continue
        meta, path = record.split(b"\t", 1)
        fields = meta.split()
        if len(fields) == 4 and fields[0] in (b"H", b"S", b"h", b"s"):
            flag, mode, oid, stage = fields
            if flag != b"H" or stage != b"0":
                fail("index flag closure")
        elif len(fields) == 3:
            mode, kind, oid = fields
            if kind != b"blob":
                fail("tree inventory closure")
        else:
            fail("Git record grammar")
        text = path.decode("utf-8")
        if text in result:
            fail("Git record grammar")
        result[text] = (mode.decode("ascii"), oid.decode("ascii"))
    return result

def status_gate(data, head, state, index):
    records = data.split(b"\x00")
    if records[-1:] != [b""]:
        fail("staged status closure")
    records = records[:-1]
    if state not in ("FULLY_STAGED_CANDIDATE", "CLEAN_IMMEDIATE_CHILD"):
        fail("staged status closure")
    try:
        head_bytes = head.encode("ascii")
        index_oids = {path.encode("utf-8"): index[path][1].encode("ascii") for path in ALLOWED}
    except (UnicodeEncodeError, KeyError):
        fail("staged status closure")
    ahead = b"+0 -0" if state == "FULLY_STAGED_CANDIDATE" else b"+1 -0"
    headers = (b"# branch.oid " + head_bytes, b"# branch.head " + BRANCH.encode("ascii"), b"# branch.upstream " + UPSTREAM.encode("ascii"), b"# branch.ab " + ahead)
    if tuple(records[:4]) != headers:
        fail("staged status closure")
    changes = {}
    for record in records[4:]:
        fields = record.split(b" ", 8)
        if len(fields) != 9 or fields[0] != b"1":
            fail("staged status closure")
        path_bytes = fields[8]
        if path_bytes in changes:
            fail("staged status closure")
        changes[path_bytes] = tuple(fields[1:8])
    if state == "FULLY_STAGED_CANDIDATE":
        expected = {
            RUNNER.encode("utf-8"): (b"A.", b"N...", b"000000", b"100644", b"100644", b"0" * 40, index_oids[RUNNER.encode("utf-8")]),
            CHECKER.encode("utf-8"): (b"A.", b"N...", b"000000", b"100644", b"100644", b"0" * 40, index_oids[CHECKER.encode("utf-8")]),
            SCHEMA.encode("utf-8"): (b"M.", b"N...", b"100644", b"100644", b"100644", PARENT_SCHEMA_BLOB.encode("ascii"), index_oids[SCHEMA.encode("utf-8")]),
            README.encode("utf-8"): (b"M.", b"N...", b"100644", b"100644", b"100644", PARENT_README_BLOB.encode("ascii"), index_oids[README.encode("utf-8")]),
        }
        if changes != expected:
            fail("staged status closure")
    elif changes:
        fail("staged status closure")

def physical_walk():
    result = {}
    directories = {}
    checked_paths = []
    root_info = os.lstat(REPO)
    if not stat.S_ISDIR(root_info.st_mode):
        fail("physical inventory closure")
    for root, dirs, files in os.walk(REPO, topdown=True, followlinks=False):
        approved_dirs = []
        for name in sorted(dirs):
            if root == REPO and name == ".git":
                continue
            info = os.lstat(os.path.join(root, name))
            if not stat.S_ISDIR(info.st_mode):
                fail("physical inventory closure")
            approved_dirs.append(name)
            relative_dir = os.path.relpath(os.path.join(root, name), REPO)
            directories[relative_dir] = (stat.S_IMODE(info.st_mode), info.st_dev, info.st_ino, info.st_mtime_ns, info.st_ctime_ns)
            checked_paths.append(relative_dir)
        dirs[:] = approved_dirs
        for name in sorted(files):
            path = os.path.join(root, name)
            relative = os.path.relpath(path, REPO)
            before = os.lstat(path)
            if not stat.S_ISREG(before.st_mode) or before.st_nlink != 1:
                fail("physical inventory closure")
            with open(path, "rb") as handle:
                data = handle.read()
            after = os.lstat(path)
            before_values = (before.st_mode, before.st_nlink, before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns)
            after_values = (after.st_mode, after.st_nlink, after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns, after.st_ctime_ns)
            if before_values != after_values:
                fail("physical inventory closure")
            result[relative] = (stat.S_IMODE(before.st_mode), before.st_nlink, before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns, git_blob_oid(data), sha384(data))
            checked_paths.append(relative)
    return result, directories, tuple(sorted(checked_paths))

def index_gate(index, head_inventory, parent, state):
    if set(index) != set(parent) | {RUNNER, CHECKER} or {path for path in index if parent.get(path) != index[path]} != set(ALLOWED):
        fail("exact four-path delta")
    for path in index:
        if path in ALLOWED:
            if index[path][0] != "100644":
                fail("exact path mode closure")
        elif index[path] != parent[path]:
            fail("frozen repository authority")
    expected_head = parent if state == "FULLY_STAGED_CANDIDATE" else index
    if head_inventory != expected_head:
        fail("tree inventory closure")

def worktree_gate(index, physical):
    if set(physical) != set(index):
        fail("physical inventory closure")
    for path in index:
        values = physical[path]
        if values[1] != 1:
            fail("physical mode closure")
        if path in ALLOWED:
            if values[0] != 420 or index[path][0] != "100644":
                fail("physical mode closure")
        else:
            if index[path][0] not in ("100644", "100755"):
                fail("physical mode closure")
            physical_executable = values[0] & 64 != 0
            git_executable = index[path][0] == "100755"
            if physical_executable != git_executable:
                fail("physical mode closure")
        if values[7] != index[path][1]:
            fail("worktree/index byte closure")

def directory_gate(index, directories):
    expected = set(FROZEN_ALLOWED_PARENT_DIRECTORIES)
    for path in index:
        parts = path.split("/")[:-1]
        for count in range(1, len(parts) + 1):
            expected.add("/".join(parts[:count]))
    if set(directories) != expected:
        fail("directory inventory closure")

def config_gate(data):
    items = data.split(b"\x00")
    if items[-1:] != [b""] or len(items) % 2 != 1:
        fail("repository config closure")
    records = []
    for index in range(0, len(items) - 1, 2):
        origin = items[index]
        key_value = items[index + 1]
        if b"\n" not in key_value:
            fail("repository config closure")
        key, value = key_value.split(b"\n", 1)
        records.append((origin, key.lower(), value))
    expected_overrides = ((b"core.fsmonitor", b"false"), (b"core.hookspath", b"/dev/null"), (b"diff.external", b""), (b"filter.lfs.process", b""), (b"filter.lfs.smudge", b""), (b"filter.lfs.clean", b""), (b"credential.helper", b""))
    observed_overrides = tuple((key, value) for origin, key, value in records if origin == b"command line:")
    if observed_overrides != expected_overrides or any(origin.startswith(b"command line") and origin != b"command line:" for origin, key, value in records):
        fail("repository config closure")
    forbidden = (b"alias.", b"core.fsmonitor", b"core.hookspath", b"core.attributesfile", b"core.excludesfile", b"extensions.worktreeconfig", b"filter.", b"diff.external", b"credential.helper")
    for origin, key, value in records:
        if origin != b"command line:" and any(token in key for token in forbidden):
            fail("repository config closure")

def lifecycle_gate(head, branch_head, upstream_head, divergence, parents, head_tree):
    if branch_head != head or upstream_head != SOURCE_CONTRACT_COMMIT:
        fail("repository lifecycle")
    if head == SOURCE_CONTRACT_COMMIT:
        state = "FULLY_STAGED_CANDIDATE"
        if divergence != "0\t0" or parents != (SOURCE_CONTRACT_COMMIT, SOURCE_CONTRACT_PARENT):
            fail("repository lifecycle")
    else:
        state = "CLEAN_IMMEDIATE_CHILD"
        if divergence != "0\t1" or parents != (head, SOURCE_CONTRACT_COMMIT):
            fail("repository lifecycle")
    if head == SOURCE_CONTRACT_COMMIT and head_tree != SOURCE_CONTRACT_TREE:
        fail("repository lifecycle")
    return state

def frozen_authority_gate(parent, index):
    required = {PARSER: PARSER_BLOB_OID, POLICY: POLICY_BLOB_OID, OLD_CHECKER: OLD_CHECKER_BLOB_OID, SCHEMA: PARENT_SCHEMA_BLOB, README: PARENT_README_BLOB}
    for path, oid in required.items():
        if parent.get(path) != ("100644", oid):
            fail("frozen authority closure")
        if path not in ALLOWED and index.get(path) != parent[path]:
            fail("frozen authority closure")

def approve_bytes(path, mode, size, raw, blob):
    absolute = os.path.join(REPO, path)
    info = os.lstat(absolute)
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or stat.S_IMODE(info.st_mode) != mode:
        fail("physical file authority")
    with open(absolute, "rb") as handle:
        data = handle.read(size + 1)
    if len(data) != size or sha384(data) != raw or git_blob_oid(data) != blob:
        fail("file byte authority")
    return data

def parser_text_gate(data):
    if len(data) != 49323 or sha384(data) != PARSER_RAW_SHA384 or git_blob_oid(data) != PARSER_BLOB_OID:
        fail("parser hash closure")

def _runner_requirement_gate(data, validator):
    matched = 0
    for name, target, old, new, routed, message in MUTATIONS:
        if target == "runner" and routed == validator:
            matched += 1
            if data.count(old) != 1 or data.count(new) != 0:
                fail(message)
    if matched == 0:
        fail("mutation manifest closure")

def runner_interpreter_gate(data):
    _runner_requirement_gate(data, "runner_interpreter_gate")
    required = (b'sys.implementation.name != "cpython"', b'sys.version_info[:3] != (3, 9, 6)', b'sys.executable != PYTHON_PATH', b'sys.implementation.cache_tag != "cpython-39"', b'sys.flags.isolated != 1 or sys.flags.no_site != 1 or sys.flags.optimize != 0', b'sys.dont_write_bytecode is not True', b'sys.argv != [RUNNER_PATH]')
    if any(data.count(token) != 1 for token in required): fail("runner invocation flags")

def runner_text_gate(data):
    _runner_requirement_gate(data, "runner_text_gate")
    if b"\r" in data or b"\t" in data or not data.endswith(b"\n") or data.endswith(b"\n\n"): fail("runner text closure")
    if data.count(('SOURCE_CONTRACT_COMMIT = "' + SOURCE_CONTRACT_COMMIT + '"').encode("ascii")) != 1: fail("source contract authority")
    if sha384(data) != RUNNER_RAW_SHA384 or git_blob_oid(data) != RUNNER_BLOB_OID or sha384(canonicalize_runner(data)) != RUNNER_CANONICAL_SHA384: fail("runner hash closure")

def runner_ast_gate(tree):
    imports = tuple(node.names[0].name for node in tree.body if type(node) is ast.Import)
    classes = tuple(node.name for node in tree.body if type(node) is ast.ClassDef)
    functions = tuple(node.name for node in tree.body if type(node) is ast.FunctionDef)
    if imports != EXPECTED_IMPORTS or classes != EXPECTED_CLASSES or functions != EXPECTED_FUNCTIONS: fail("runner AST closure")
    class_functions = tuple((node.name, tuple(item.name for item in node.body if type(item) is ast.FunctionDef)) for node in tree.body if type(node) is ast.ClassDef)
    if class_functions != EXPECTED_CLASS_FUNCTIONS: fail("runner AST closure")
    if any(type(node) in (ast.AsyncFunctionDef, ast.Await, ast.Lambda, ast.While, ast.YieldFrom) for node in ast.walk(tree)): fail("finite control-flow closure")
    for function in (node for node in tree.body if type(node) is ast.FunctionDef):
        if any(type(item) is ast.Call and type(item.func) is ast.Name and item.func.id == function.name for item in ast.walk(function)): fail("finite control-flow closure")
    calls = [node for node in ast.walk(tree) if type(node) is ast.Call]
    if len([node for node in calls if type(node.func) is ast.Name and node.func.id == "compile"]) != 1 or len([node for node in calls if type(node.func) is ast.Name and node.func.id == "exec"]) != 1: fail("single candidate execution site")

def runner_capability_gate(data, tree):
    _runner_requirement_gate(data, "runner_capability_gate")
    imported = {node.names[0].name for node in tree.body if type(node) is ast.Import}
    if "importlib" in imported or b"import stage3_diagnostic_trace_parser" in data: fail("forbidden loader capability")
    if imported & set(FORBIDDEN_MODULES): fail("forbidden runtime capability")
    for node in ast.walk(tree):
        if type(node) is ast.Name and node.id in FORBIDDEN_AST_NAMES and node.id != "exec": fail("forbidden persistence capability" if node.id == "open" else "forbidden runtime capability")
        if type(node) is ast.Attribute and node.attr in ("environ", "getenv", "putenv"): fail("forbidden environment capability")
        if type(node) is ast.Attribute and node.attr in ("system", "popen", "fork", "spawn", "start", "alarm"): fail("forbidden runtime capability")
    if b"sys.path.append(" in data: fail("forbidden module capability")
    for node in ast.walk(tree):
        if type(node) is ast.Subscript and type(node.value) is ast.Attribute and type(node.value.value) is ast.Name and node.value.value.id == "sys" and node.value.attr == "modules" and type(node.ctx) is ast.Store:
            fail("forbidden module capability")
    if b"callback" in data: fail("forbidden callback capability")

def runner_loader_gate(data, tree):
    _runner_requirement_gate(data, "runner_loader_gate")
    required=(b"os.fstat",b"os.read(fd, expected_size - total)",b"os.read(fd, 1)",b"compile(parser_bytes,",b"exec(code, namespace, namespace)")
    if data.count(b"parser_bytes = _open_parser()") != 1 or data.count(b"os.lseek(") != 0 or any(data.count(x)==0 for x in required): fail("single-buffer loader")

def runner_hash_gate(data):
    _runner_requirement_gate(data, "runner_hash_gate")
    required=(b'_git_blob_oid(parser_bytes) != PARSER_BLOB_OID',b'hashlib.sha384(parser_bytes).hexdigest() != PARSER_RAW_SHA384',b'_canonical_parser_hash(parser_bytes) != PARSER_CANONICAL_SHA384',b'_canonical_runner_hash(runner_bytes) != RUNNER_CANONICAL_SHA384')
    if any(data.count(x)!=1 for x in required): fail("runner hash closure")

def runner_namespace_gate(data, tree):
    _runner_requirement_gate(data, "runner_namespace_gate")
    required=(b'"__build_class__": builtins.__build_class__',b'"bytes": bytes',b'"len": len',b'"type": type',b'"RuntimeError": RuntimeError',b"exec(code, namespace, namespace)")
    if any(data.count(x)!=1 for x in required): fail("restricted builtins closure")

def runner_class_gate(data, tree):
    _runner_requirement_gate(data, "runner_class_gate")
    required=(b"def _new_pair(cls, functions):",b"candidate = cls()",b"candidate_value = functions[4](candidate, payload)")
    if any(data.count(x)!=1 for x in required) or b"getattr(candidate" in data: fail("fixed candidate API dispatch")

def runner_result_gate(data, tree):
    _runner_requirement_gate(data, "runner_result_gate")
    required=(b"type(value) is not tuple",b"repeated_candidate is not candidate_result",b"_erasure_gate(reference, candidate, reference_result, candidate_result, ordinal)",b"_post_state_gate(namespace, namespace_keys")
    if any(data.count(x)==0 for x in required): fail("exact result identity")

def runner_oracle_gate(data, policy):
    _runner_requirement_gate(data, "runner_oracle_gate")
    events=tuple(policy["events"]); phases=tuple(policy["construction_phases"]+policy["comparator_phases"])
    if events != EVENTS or len(phases)!=148 or len(set(phases))!=148: fail("independent oracle source")
    if b"candidate._EXPECTED" in data or b"candidate._FAILURE_IDS" in data: fail("independent oracle source")
    required=(b"ORACLE_CASES = 130916",ORACLE_SHA384.encode("ascii"),b'yield (6, "K/B/A", 1183,',b'yield (7, "L/N/ALL", 1567,',b"len(operations) != 10")
    if any(data.count(x)!=1 for x in required): fail("oracle count and digest")

def runner_terminal_gate(data, tree):
    _runner_requirement_gate(data, "runner_terminal_gate")
    if data.count(b"SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V1|PASS|")!=1 or data.count(b"SIGRELAY_M8_023_PARSER_RUNTIME_QUAL_V1|FAIL|")!=1 or data.count(b"os._exit(")!=4: fail("closed terminal protocol")

def checker_capability_gate(data, tree):
    calls = [node for node in ast.walk(tree) if type(node) is ast.Call]
    subprocess_calls = [node for node in calls if type(node.func) is ast.Attribute and type(node.func.value) is ast.Name and node.func.value.id == "subprocess" and node.func.attr == "run"]
    candidate_calls = [node for node in calls if type(node.func) is ast.Name and node.func.id in ("compile", "exec", "eval")]
    if len(subprocess_calls) != 1:
        fail("single Git subprocess site")
    if candidate_calls:
        fail("checker candidate execution capability")
    prefix = next((node for node in tree.body if type(node) is ast.Assign and len(node.targets) == 1 and type(node.targets[0]) is ast.Name and node.targets[0].id == "GIT_PREFIX"), None)
    if prefix is None or type(prefix.value) is not ast.Tuple or data.count(b"subprocess." + b"run(GIT_PREFIX + suffix, input=stdin") != 1 or b"list(GIT_" + b"PREFIX)" in data or b"list(" + b"suffix)" in data:
        fail("immutable Git argv closure")

def render_schema(parent, runner_blob, runner_raw, runner_canonical, checker_canonical, schema_raw):
    document = json.loads(parent.decode("ascii"))
    if document["source_stage"] != "STAGE_3_DIAGNOSTIC_TRACE_PARSER_SOURCE_STATIC_ONLY_NO_EXECUTION":
        fail("schema truth closure")
    runtime = {"contract_parent_commit": SOURCE_CONTRACT_COMMIT, "parser_source_commit": "87bc82fbeab54cba672fc558a659c78f7c557700", "parser_source_closure_commit": "a5a22bc5f3614c4e392e867bad7b8f0cc4058e12", "state": "EXACT_PARSER_RUNTIME_VECTOR_CONFORMANCE_PASS_OBSERVED", "authorized_paths": list(ALLOWED), "parser_blob_oid": PARSER_BLOB_OID, "parser_raw_sha384": PARSER_RAW_SHA384, "parser_canonical_sha384": PARSER_CANONICAL_SHA384, "runtime_qualifier_blob_oid": runner_blob, "runtime_qualifier_raw_sha384": runner_raw, "runtime_qualifier_canonical_sha384": runner_canonical, "static_checker_canonical_sha384": checker_canonical, "interpreter_invocation_path": PYTHON, "interpreter_resolved_path": PYTHON, "interpreter_raw_sha384": "e223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b", "interpreter_version": "3.9.6", "interpreter_cache_tag": "cpython-39", "oracle_expansion_sha384": ORACLE_SHA384, "runtime_vector_cases": ORACLE_CASES, "candidate_parser_bytecode_compiled_in_memory": True, "candidate_parser_executed_ephemerally": True, "candidate_parser_imported": False, "candidate_parser_registered_in_sys_modules": False, "bytecode_or_cache_file_written": False, "runtime_vector_conformance_pass_observed": True, "runtime_pass_is_witnessed_gate_result_without_machine_attested_receipt": True, "runtime_qualifier_present": True, "retained_exact_parser_execution_entrypoint_present": True, "mechanical_rerun_prevention_present": False, "qualification_invocation_count_claim": "NONE_NO_MECHANICAL_ONE_SHOT", "qualification_failure_rerun_authorized": False, "live_diagnostic_parser_present": False, "pipe_reader_or_adapter_present": False, "supervisor_present": False, "runner_child_process_launch_capability": False, "generator_executions_delta": 0, "attempt_slots_delta": 0, "supervisor_owned_cargo_process_starts_delta": 0, "retained_successor_bytes_delta": 0, "historical_generator_executions": 2, "historical_successful_candidate_constructions": 1, "historical_successful_candidate_constructions_classification": "IMMUTABLE_HISTORICAL_SUBSTRING_HEURISTIC_NOT_STRUCTURAL_PROOF", "third_execution_authorized": False, "successor_claim": False, "acceptance_claim": False, "ordinary_runtime_acceptance": False}
    locked = ["live_diagnostic_parser", "pipe_reader_or_adapter", "supervisor", "child_process_launch", "cargo_or_generator_invocation", "slot", "marker", "reservation", "retry_after_qualification_failure", "candidate_or_raw_output_retention", "successor", "acceptance", "ordinary_runtime_acceptance", "runtime_release"]
    rendered = {}
    for key, value in document.items():
        rendered[key] = "STAGE_3_DIAGNOSTIC_TRACE_PARSER_RUNTIME_VECTOR_QUALIFIED" if key == "source_stage" else value
        if key == "stage_3_diagnostic_trace_parser_source":
            rendered["stage_3_diagnostic_trace_parser_runtime_qualification"] = runtime
        if key == "locked_during_stage_3_diagnostic_trace_parser_source":
            rendered["locked_during_stage_3_diagnostic_trace_parser_runtime_qualification"] = locked
    keys = tuple(rendered)
    if keys.index("stage_3_diagnostic_trace_parser_runtime_qualification") != keys.index("stage_3_diagnostic_trace_parser_source") + 1 or keys.index("locked_during_stage_3_diagnostic_trace_parser_runtime_qualification") != keys.index("locked_during_stage_3_diagnostic_trace_parser_source") + 1:
        fail("schema truth closure")
    return (json.dumps(rendered, ensure_ascii=True, indent=2, separators=(",", ": ")) + "\n").encode("ascii")

def schema_gate(parent, candidate):
    expected = render_schema(parent, RUNNER_BLOB_OID, RUNNER_RAW_SHA384, RUNNER_CANONICAL_SHA384, CHECKER_CANONICAL_SHA384, SCHEMA_RAW_SHA384)
    if candidate != expected or sha384(candidate) != SCHEMA_RAW_SHA384:
        fail("schema truth closure")

def render_readme(parent):
    section = "\n## Stage 3 diagnostic trace-parser runtime qualification\n\nThe exact parser blob " + PARSER_BLOB_OID + "\nwas compiled to in-memory bytecode and executed ephemerally, without import,\nsys.modules registration, bytecode/cache write, child process, pipe, Cargo,\ngenerator, slot, marker, reservation, or retained candidate output. The direct\nrunner used the pinned CPython 3.9.6 binary with SHA-384\ne223dfa4fbb8cf6c9ddf32da1b30c76ebff0f871b7a859a4d47ec5ca48e67ea1e9c56882c4ecb317bfc306d812e4022b.\n\nOne witnessed gate PASS covered 130916 exact cases under oracle expansion\nSHA-384 " + ORACLE_SHA384 + ". Runtime qualifier blob: " + RUNNER_BLOB_OID + ". Runtime\nqualifier raw SHA-384: " + RUNNER_RAW_SHA384 + ". Runtime qualifier canonical SHA-384:\n" + RUNNER_CANONICAL_SHA384 + ". Static checker canonical SHA-384:\n" + CHECKER_CANONICAL_SHA384 + ". Full schema raw SHA-384: " + SCHEMA_RAW_SHA384 + ".\n\nThe retained exact-parser qualification entrypoint remains present and no\nmechanical one-shot claim is made; rerun after qualification failure remains\nunauthorized governance. This is exact parser-vector conformance only, not a\nlive parser, adapter, supervisor, process/generator success, successor,\nacceptance, ordinary-runtime acceptance, or release claim. Historical 2/2/2\ncounters and heuristic construction value 1 remain unchanged; retained\nsuccessor bytes remain zero.\n"
    return parent + section.encode("ascii")

def readme_gate(parent, candidate):
    expected = render_readme(parent)
    if candidate != expected or sha384(candidate) != README_RAW_SHA384:
        fail("README truth closure")

def reconstruct_oracle(policy, runner_tree):
    phases = tuple(policy["construction_phases"] + policy["comparator_phases"])
    events = tuple(policy["events"])
    if events != EVENTS or len(phases) != 148 or len(set(phases)) != 148:
        fail("independent oracle source")
    names = {node.targets[0].id: node.value for node in runner_tree.body if type(node) is ast.Assign and len(node.targets) == 1 and type(node.targets[0]) is ast.Name}
    required = {"ORACLE_CASES": ORACLE_CASES, "ORACLE_SHA384": ORACLE_SHA384, "ORACLE_EXPANDED_BYTES": ORACLE_EXPANDED_BYTES, "ORACLE_INPUT_BYTES": ORACLE_INPUT_BYTES, "ORACLE_OPERATION_RECORDS": ORACLE_OPERATION_RECORDS, "ORACLE_SETUP_RECORDS": ORACLE_SETUP_RECORDS, "ORACLE_MAX_CASE_INPUT": ORACLE_MAX_CASE_INPUT, "ORACLE_MAX_OPERATION_RECORDS": ORACLE_MAX_OPERATION_RECORDS}
    for name, expected in required.items():
        if name not in names or ast.literal_eval(names[name]) != expected:
            fail("oracle count and digest")
    def line(kind, identifier):
        return PREFIX + kind.encode("ascii") + b"|" + identifier.encode("ascii") + b"\n"
    tokens = [("EVENT", item) for item in policy["dfa"]["pre_construction_events"]]
    for item in policy["construction_phases"]:
        tokens.extend((("BEGIN", item), ("OK", item)))
    tokens.extend(("EVENT", item) for item in policy["dfa"]["post_construction_events"])
    for item in policy["comparator_phases"]:
        tokens.extend((("BEGIN", item), ("OK", item)))
    tokens.extend(("EVENT", item) for item in policy["dfa"]["post_comparator_events"])
    success_lines = tuple(line(*token) for token in tokens)
    success_trace = b"".join(success_lines)
    failure_prefixes = []
    failure_lines = []
    failure_traces = []
    for phase in phases:
        ok_index = tokens.index(("OK", phase))
        prefix = b"".join(success_lines[:ok_index])
        fail_line = line("FAIL", phase)
        failure_prefixes.append(prefix)
        failure_lines.append(fail_line)
        failure_traces.append(prefix + fail_line)
    failure_prefixes = tuple(failure_prefixes)
    failure_lines = tuple(failure_lines)
    failure_traces = tuple(failure_traces)
    traces = (success_trace,) + failure_traces
    def eof_operations(order):
        if order == "OS":
            return ((0x05, None), (0x06, None), (0x07, None))
        return ((0x06, None), (0x05, None), (0x07, None))
    def make_case(category, case_id, expected=0, phase=None, setups=(), operations=(), mask=1055):
        return (category, case_id, mask, expected, phase, tuple(setups), tuple(operations))
    def stderr_chunks(chunks):
        return tuple((0x02, chunk) for chunk in chunks)
    def category_1():
        mixed_sizes = (1, 2, 7, 31, 3, 64, 5, 127, 11)
        for trace_index, trace in enumerate(traces):
            trace_lines = trace.splitlines(keepends=True)
            if trace_index == 0:
                trace_tokens = tokens
            else:
                phase = phases[trace_index - 1]
                ok_index = tokens.index(("OK", phase))
                trace_tokens = tokens[:ok_index] + [("FAIL", phase)]
            field_chunks = []
            for kind, identifier in trace_tokens:
                field_chunks.extend((PREFIX, kind.encode("ascii"), b"|", identifier.encode("ascii"), b"\n"))
            mixed_chunks = []
            offset = 0
            size_index = 0
            while offset < len(trace):
                size = mixed_sizes[size_index % len(mixed_sizes)]
                mixed_chunks.append(trace[offset:offset + size])
                offset += size
                size_index += 1
            schedules = (("W", (trace,)), ("L", tuple(trace_lines)), ("F", tuple(field_chunks)), ("B", tuple(bytes((value,)) for value in trace)), ("M", tuple(mixed_chunks)))
            for schedule, chunks in schedules:
                for order in ("OS", "SO"):
                    yield make_case(1, "C/{:03d}/{}/{}".format(trace_index, schedule, order), 1 if trace_index == 0 else 2, None if trace_index == 0 else trace_index - 1, operations=stderr_chunks(chunks) + eof_operations(order))
    def category_2():
        offset = 0
        for line_index, protocol_line in enumerate(success_lines):
            prefix = success_trace[:offset]
            suffix = success_trace[offset + len(protocol_line):]
            offset += len(protocol_line)
            for cut in range(1, len(protocol_line)):
                chunks = tuple(chunk for chunk in (prefix, protocol_line[:cut], protocol_line[cut:], suffix) if chunk)
                for order in ("OS", "SO"):
                    yield make_case(2, "S/S/{:03d}/{:03d}/{}".format(line_index, cut, order), 1, operations=stderr_chunks(chunks) + eof_operations(order))
        for line_index, pair in enumerate(zip(failure_prefixes, failure_lines)):
            prefix, fail_line = pair
            for cut in range(1, len(fail_line)):
                for order in ("OS", "SO"):
                    yield make_case(2, "S/F/{:03d}/{:03d}/{}".format(line_index, cut, order), 2, line_index, operations=stderr_chunks((prefix, fail_line[:cut], fail_line[cut:])) + eof_operations(order))
    def stable_positions():
        for a in range(6):
            for b in range(a + 1, 7):
                for c in range(b + 1, 8):
                    for d in range(c + 1, 9):
                        for e in range(d + 1, 10):
                            yield (a, b, c, d, e)
    def category_3():
        stdout_chunks = (b"ordinary\x00-A\n", b"SI\xff-B\n", PREFIX[:-1] + b"X\r-C\n", b"tail\x00\xff\r-D\n")
        for trace_index, trace in enumerate(traces):
            length = len(trace)
            stderr_four = (trace[:length // 4], trace[length // 4:length // 2], trace[length // 2:3 * length // 4], trace[3 * length // 4:])
            for merge_index, positions in enumerate(stable_positions()):
                selected = set(positions)
                stderr_index = 0
                stdout_index = 0
                operations = []
                for position in range(10):
                    if position in selected:
                        operations.append((0x02, stderr_four[stderr_index]) if stderr_index < 4 else (0x06, None))
                        stderr_index += 1
                    else:
                        operations.append((0x01, stdout_chunks[stdout_index]) if stdout_index < 4 else (0x05, None))
                        stdout_index += 1
                operations.append((0x07, None))
                yield make_case(3, "I/M/{:03d}/{:03d}".format(trace_index, merge_index), 1 if trace_index == 0 else 2, None if trace_index == 0 else trace_index - 1, operations=operations)
            for order in ("OS", "SO"):
                operations = []
                for protocol_line in trace.splitlines(keepends=True):
                    cut = len(protocol_line) // 2
                    operations.extend(((0x02, protocol_line[:cut]), (0x01, b"interleave\x00\xff\r\n"), (0x02, protocol_line[cut:])))
                operations.extend(eof_operations(order))
                yield make_case(3, "I/W/{:03d}/{}".format(trace_index, order), 1 if trace_index == 0 else 2, None if trace_index == 0 else trace_index - 1, operations=operations)
    def encode_tokens(items):
        return b"".join(line(*item) for item in items)
    def dfa_mutations():
        for token_index, token in enumerate(tokens):
            yield "DEL", token_index, 0, encode_tokens(tokens[:token_index] + tokens[token_index + 1:])
            yield "DUP", token_index, 0, encode_tokens(tokens[:token_index] + [token, token] + tokens[token_index + 1:])
            yield "REN", token_index, 0, encode_tokens(tokens[:token_index] + [(token[0], token[1] + "_X")] + tokens[token_index + 1:])
            yield "REP", token_index, 0, encode_tokens(tokens[:token_index] + [("EVENT", "UNKNOWN")] + tokens[token_index + 1:])
            yield "INS", token_index, 0, encode_tokens(tokens[:token_index] + [("EVENT", "UNKNOWN")] + tokens[token_index:])
        for token_index in range(301):
            changed = list(tokens)
            changed[token_index:token_index + 2] = reversed(changed[token_index:token_index + 2])
            yield "SWAP", token_index, 0, encode_tokens(changed)
        for token_index, token in enumerate(tokens):
            variant = 0
            for kind in KINDS:
                if kind != token[0]:
                    yield "KIND", token_index, variant, encode_tokens(tokens[:token_index] + [(kind, token[1])] + tokens[token_index + 1:])
                    variant += 1
        identifiers = events + phases
        for token_index, token in enumerate(tokens):
            identifier_index = identifiers.index(token[1])
            replacement = identifiers[(identifier_index + 1) % len(identifiers)]
            yield "ID", token_index, 0, encode_tokens(tokens[:token_index] + [(token[0], replacement)] + tokens[token_index + 1:])
        for length in range(302):
            yield "EOF", length, 0, encode_tokens(tokens[:length])
        terminal = (("EVENT", "TEST_ENTERED"), None, ("BEGIN", "B_CENSUS_INPUTS"), ("OK", "B_CENSUS_INPUTS"))
        for phase_index, phase in enumerate(phases):
            ok_index = tokens.index(("OK", phase))
            base = tokens[:ok_index] + [("FAIL", phase)]
            for variant, appended in enumerate(terminal):
                value = ("FAIL", phase) if appended is None else appended
                yield "POSTF", phase_index, variant, encode_tokens(base + [value])
        for variant, appended in enumerate(terminal):
            value = ("FAIL", "B_CENSUS_INPUTS") if appended is None else appended
            yield "POSTS", 0, variant, encode_tokens(tokens + [value])
    def category_4():
        mutations = tuple(dfa_mutations())
        for order in ("OS", "SO"):
            for class_name, index, variant, payload in mutations:
                yield make_case(4, "D/{}/{}/{:03d}/{:02d}".format(order, class_name, index, variant), operations=((0x02, payload),) + eof_operations(order))
    def grammar_payloads():
        return (PREFIX + b"EVENT|TEST_ENTERED\r\n", PREFIX + b"EV\x00ENT|TEST_ENTERED\n", PREFIX + b"EVENT|TEST\x00_ENTERED\n", PREFIX + b"|TEST_ENTERED\n", PREFIX + b"EVENT|\n", PREFIX + b"EVENT|TEST_ENTERED|EXTRA\n", PREFIX + b"EVENT|TEST_ENTERED_X\n", PREFIX + b"event|TEST_ENTERED\n", PREFIX + b"EVENT|test_entered\n", PREFIX + b"EV\xffENT|TEST_ENTERED\n", PREFIX + b"EVENT|TEST\xffENTERED\n", PREFIX + b"EVENT|TEST-ENTERED\n", PREFIX + b"EVENT|TEST ENTERED\n", PREFIX + b"UNKNOWN|TEST_ENTERED\n", PREFIX + b"EVENT|UNKNOWN\n", PREFIX + b"EVENT|" + b"A" * 97 + b"\n", PREFIX + b"EVENT|" + b"A" * 98 + b"\n")
    def category_5():
        binary = (b"\x00\xff\rBINARY" * ((1048575 + 8) // 9))[:1048575] + b"\n"
        for order in ("OS", "SO"):
            for index, payload in enumerate(grammar_payloads()):
                yield make_case(5, "F/{}/G/{:02d}".format(order, index), operations=((0x02, payload),) + eof_operations(order))
            for length in range(1, 24):
                yield make_case(5, "F/{}/EP/{:02d}".format(order, length), operations=((0x02, PREFIX[:length]),) + eof_operations(order))
            suffix = b"EVENT|TEST_ENTERED\n"
            for length in range(19):
                yield make_case(5, "F/{}/EL/{:02d}".format(order, length), operations=((0x02, PREFIX + suffix[:length]),) + eof_operations(order))
            for length in range(1, 24):
                yield make_case(5, "F/{}/OP/{:02d}".format(order, length), 1, operations=((0x01, PREFIX[:length]), (0x02, success_trace)) + eof_operations(order))
            yield make_case(5, "F/{}/OC/00".format(order), operations=((0x01, PREFIX), (0x02, success_trace)) + eof_operations(order))
            for stream, tag in (("E", 0x02), ("O", 0x01)):
                for position in range(24):
                    payload = b"M" + PREFIX[:position] + PREFIX + b"\x00\xff\r\n"
                    yield make_case(5, "F/{}/M/{}/{:02d}".format(order, stream, position), 1, operations=((tag, payload), (0x02, success_trace)) + eof_operations(order))
            for stream, tag in (("E", 0x02), ("O", 0x01)):
                for content, payload in (("A", b"X" * 1048575 + b"\n"), ("X", binary)):
                    chunks = tuple(payload[offset:offset + 4096] for offset in range(0, len(payload), 4096))
                    yield make_case(5, "F/{}/B/{}/{}".format(order, stream, content), 1, operations=tuple((tag, chunk) for chunk in chunks) + ((0x02, success_trace),) + eof_operations(order))
        for position in range(24):
            for alternative in range(256):
                if alternative == PREFIX[position]:
                    continue
                payload = PREFIX[:position] + bytes((alternative,)) + b"ordinary\n"
                for stream, tag in (("E", 0x02), ("O", 0x01)):
                    for order in ("OS", "SO"):
                        yield make_case(5, "F/V/{:02d}/{:03d}/{}/{}".format(position, alternative, stream, order), 1, operations=((tag, payload), (0x02, success_trace)) + eof_operations(order))
    def category_6():
        for total in (127, 128, 129):
            payload = PREFIX + b"EVENT|" + b"A" * (total - len(PREFIX) - 7) + b"\n"
            yield make_case(6, "K/P/{}".format(total), operations=((0x02, payload),) + eof_operations("OS"))
        yield make_case(6, "K/L/A", 1, setups=((0x20, 0, 301), (0x21, 1, 301)), operations=((0x02, success_lines[301]),) + eof_operations("OS"), mask=1183)
        yield make_case(6, "K/L/O", setups=((0x20, 0, 301), (0x21, 1, 302)), operations=((0x02, success_lines[301]),) + eof_operations("OS"), mask=1119)
        yield make_case(6, "K/B/A", setups=((0x20, 0, 0), (0x22, 2, 38656 - len(success_lines[0]))), operations=((0x02, success_lines[0]),) + eof_operations("OS"), mask=1183)
        yield make_case(6, "K/B/O", setups=((0x20, 0, 0), (0x22, 2, 38657 - len(success_lines[0]))), operations=((0x02, success_lines[0]),) + eof_operations("OS"), mask=1119)
    def prepare(state):
        if state == "I":
            return []
        if state == "P":
            return [(0x02, PREFIX[:3])]
        if state == "S":
            return [(0x02, success_trace)]
        return [(0x02, failure_traces[0])]
    def category_7():
        for stream, typed_tag in (("O", 0x03), ("E", 0x04)):
            for type_tag in range(1, 8):
                for timing in ("I", "P", "S"):
                    yield make_case(7, "L/T/{}/{}/{}".format(stream, type_tag, timing), operations=prepare(timing) + [(typed_tag, type_tag)] + list(eof_operations("OS")))
        for stream, feed_tag in (("O", 0x01), ("E", 0x02)):
            for state in ("I", "P", "S", "F"):
                yield make_case(7, "L/Z/{}/{}".format(stream, state), 1 if state == "S" else 2 if state == "F" else 0, 0 if state == "F" else None, operations=prepare(state) + [(feed_tag, b"")] + list(eof_operations("OS")))
        for stream, bytes_tag, typed_tag, end_tag, other_end in (("O", 0x01, 0x03, 0x05, 0x06), ("E", 0x02, 0x04, 0x06, 0x05)):
            values = ((bytes_tag, b"x"), (bytes_tag, b""), (typed_tag, 1))
            for value_index, operation in enumerate(values):
                yield make_case(7, "L/AE/{}/{}".format(stream, value_index), operations=((end_tag, None), operation, (other_end, None), (0x07, None)))
        for stream, end_tag, other_end in (("O", 0x05, 0x06), ("E", 0x06, 0x05)):
            yield make_case(7, "L/RE/{}".format(stream), operations=((end_tag, None), (end_tag, None), (other_end, None), (0x07, None)))
        for state in ("I", "S", "F"):
            for subset in ("N", "O", "E"):
                extra = [] if subset == "N" else [(0x05, None)] if subset == "O" else [(0x06, None)]
                yield make_case(7, "L/PF/{}/{}".format(state, subset), operations=prepare(state) + extra + [(0x07, None)])
        post_operations = ((0x01, b"x"), (0x01, b""), (0x03, 1), (0x02, b"x"), (0x02, b""), (0x04, 1), (0x05, None), (0x06, None))
        for result in ("C", "F", "P"):
            base = prepare("S") + list(eof_operations("OS")) if result == "C" else prepare("F") + list(eof_operations("OS")) if result == "F" else list(eof_operations("OS"))
            for operation_index, operation in enumerate(post_operations):
                yield make_case(7, "L/PA/{}/{}".format(result, operation_index), 1 if result == "C" else 2 if result == "F" else 0, 0 if result == "F" else None, operations=base + [operation], mask=1087)
        for result in ("C", "F", "P"):
            base = prepare("S") + list(eof_operations("OS")) if result == "C" else prepare("F") + list(eof_operations("OS")) if result == "F" else list(eof_operations("OS"))
            yield make_case(7, "L/R/{}".format(result), 1 if result == "C" else 2 if result == "F" else 0, 0 if result == "F" else None, operations=base)
        yield make_case(7, "L/C/POS", operations=((0x08, None),), mask=1280)
        yield make_case(7, "L/C/KW", operations=((0x09, None),), mask=1280)
        yield make_case(7, "L/N/ALL", 1, operations=((0x0A, None), (0x01, b"x\n"), (0x02, success_trace), (0x05, None), (0x06, None), (0x07, None)), mask=1567)
    def cases():
        for generator in (category_1, category_2, category_3, category_4, category_5, category_6, category_7):
            for item in generator():
                yield item
    digest = hashlib.sha384()
    magic = b"SIGRELAY_M8_023_RUNTIME_ORACLE_V1\x00"
    digest.update(magic)
    encoded_bytes = len(magic)
    input_bytes = 0
    operation_records = 0
    setup_records = 0
    api_calls = 0
    implicit_finalizes = 0
    max_input = 0
    max_operations = 0
    category_counts = [0] * 7
    ordinal = 0
    def emit(value):
        nonlocal encoded_bytes
        digest.update(value)
        encoded_bytes += len(value)
    for ordinal, item in enumerate(cases(), 1):
        category, case_id, mask, expected, phase, setups, operations = item
        category_counts[category - 1] += 1
        emit(ordinal.to_bytes(4, "big"))
        emit(bytes((category,)))
        case_id_bytes = case_id.encode("ascii")
        emit(len(case_id_bytes).to_bytes(2, "big"))
        emit(case_id_bytes)
        emit(mask.to_bytes(4, "big"))
        emit(bytes((expected,)))
        emit((0xFFFF if phase is None else phase).to_bytes(2, "big"))
        emit(len(setups).to_bytes(2, "big"))
        for tag, slot, value in setups:
            emit(bytes((tag, slot)))
            emit(value.to_bytes(4, "big"))
        emit(len(operations).to_bytes(4, "big"))
        case_input = 0
        for tag, payload in operations:
            emit(bytes((tag,)))
            if tag in (0x01, 0x02):
                emit(len(payload).to_bytes(4, "big"))
                emit(payload)
                case_input += len(payload)
            elif tag in (0x03, 0x04):
                emit(bytes((payload,)))
        input_bytes += case_input
        operation_records += len(operations)
        setup_records += len(setups)
        api_calls += sum(tag != 0x0A for tag, unused in operations)
        if mask & 0x0008:
            implicit_finalizes += 1
            api_calls += 1
        max_input = max(max_input, case_input)
        max_operations = max(max_operations, len(operations))
    trailer = b"\x00END" + ordinal.to_bytes(4, "big")
    digest.update(trailer)
    encoded_bytes += len(trailer)
    observed = (ordinal, digest.hexdigest(), encoded_bytes, input_bytes, operation_records, setup_records, api_calls, implicit_finalizes, max_input, max_operations, tuple(category_counts))
    expected = (ORACLE_CASES, ORACLE_SHA384, ORACLE_EXPANDED_BYTES, ORACLE_INPUT_BYTES, ORACLE_OPERATION_RECORDS, ORACLE_SETUP_RECORDS, 4581379, 130914, ORACLE_MAX_CASE_INPUT, ORACLE_MAX_OPERATION_RECORDS, CATEGORY_COUNTS)
    if observed != expected:
        fail("oracle count and digest")
    return observed

def hash_closure_gate(runner, checker, schema, readme):
    if git_blob_oid(runner) != RUNNER_BLOB_OID or sha384(runner) != RUNNER_RAW_SHA384 or sha384(canonicalize_runner(runner)) != RUNNER_CANONICAL_SHA384:
        fail("runner hash closure")
    if sha384(canonicalize_checker(checker)) != CHECKER_CANONICAL_SHA384 or sha384(schema) != SCHEMA_RAW_SHA384 or sha384(readme) != README_RAW_SHA384:
        fail("acyclic hash closure")

def repository_snapshot(head, index, physical, directories, config, control, raw_status, raw_index, raw_ignored, raw_untracked, raw_check_ignore, state):
    records = ["STATE=" + state, "HEAD=" + head]
    for path in sorted(index):
        records.append("I|" + path + "|" + index[path][0] + "|" + index[path][1])
    for path in sorted(physical):
        records.append("P|" + path + "|" + "|".join(str(item) for item in physical[path]))
    for path in sorted(directories):
        records.append("D|" + path + "|" + "|".join(str(item) for item in directories[path]))
    records.extend(("RAW_STATUS=" + sha384(raw_status), "RAW_INDEX=" + sha384(raw_index), "RAW_IGNORED=" + sha384(raw_ignored), "RAW_UNTRACKED=" + sha384(raw_untracked), "RAW_CHECK_IGNORE=" + sha384(raw_check_ignore), "CONFIG=" + sha384(config), "GIT_CONTROL=" + sha384(control)))
    result = ("\n".join(records) + "\n").encode("ascii")
    snapshot_gate(result)
    return result

def snapshot_gate(data):
    required = (b"STATE=", b"HEAD=", b"RAW_STATUS=", b"RAW_INDEX=", b"RAW_IGNORED=", b"RAW_UNTRACKED=", b"RAW_CHECK_IGNORE=", b"CONFIG=", b"GIT_CONTROL=")
    if any(data.count(item) != 1 for item in required) or not data.endswith(b"\n"):
        fail("repository snapshot closure")

def cache_snapshot():
    paths = (os.path.join(REPO, SUITE, "scripts/__pycache__"), os.path.join(REPO, SUITE, "__pycache__"))
    if any(os.path.lexists(path) for path in paths):
        fail("cache absence closure")
    return b"CACHE=ABSENT\n"

def mutate(data, old, new, count):
    retained = new.count(old)
    if data.count(old) != count or data.count(new) != 0 or count != 1:
        fail("mutation occurrence census")
    changed = data.replace(old, new, 1)
    if changed == data or changed.count(old) != retained or changed.count(new) != 1:
        fail("mutation occurrence census")
    return changed

def mutation_gate(runner, checker, policy, parent_schema, schema, parent_readme, readme):
    if len(MUTATIONS) != 82 or len({row[0] for row in MUTATIONS}) != 82:
        fail("mutation manifest closure")
    status_index = {RUNNER: ("100644", "1" * 40), CHECKER: ("100644", "2" * 40), SCHEMA: ("100644", "3" * 40), README: ("100644", "4" * 40)}
    staged_status = b"# branch.oid " + SOURCE_CONTRACT_COMMIT.encode("ascii") + b"\x00# branch.head " + BRANCH.encode("ascii") + b"\x00# branch.upstream " + UPSTREAM.encode("ascii") + b"\x00# branch.ab +0 -0\x00"
    for path, xy, head_mode, head_oid in ((RUNNER, b"A.", b"000000", b"0" * 40), (CHECKER, b"A.", b"000000", b"0" * 40), (SCHEMA, b"M.", b"100644", PARENT_SCHEMA_BLOB.encode("ascii")), (README, b"M.", b"100644", PARENT_README_BLOB.encode("ascii"))):
        staged_status += b"1 " + xy + b" N... " + head_mode + b" 100644 100644 " + head_oid + b" " + status_index[path][1].encode("ascii") + b" " + path.encode("utf-8") + b"\x00"
    clean_status = b"# branch.oid " + SOURCE_CONTRACT_COMMIT.encode("ascii") + b"\x00# branch.head " + BRANCH.encode("ascii") + b"\x00# branch.upstream " + UPSTREAM.encode("ascii") + b"\x00# branch.ab +1 -0\x00"
    status_gate(staged_status, SOURCE_CONTRACT_COMMIT, "FULLY_STAGED_CANDIDATE", status_index)
    status_gate(clean_status, SOURCE_CONTRACT_COMMIT, "CLEAN_IMMEDIATE_CHILD", status_index)
    for name, target, old, new, validator, message in MUTATIONS:
        if type(name) is not str or type(target) is not str or type(old) is not bytes or type(new) is not bytes or old == new or type(validator) is not str or type(message) is not str:
            fail("mutation manifest closure")
        observed = None
        try:
            if target == "runner":
                changed = mutate(runner, old, new, 1)
                tree = ast.parse(changed.decode("ascii"), filename="<mutated-runner>", mode="exec")
                if validator == "runner_interpreter_gate":
                    runner_interpreter_gate(changed)
                elif validator == "runner_text_gate":
                    runner_text_gate(changed)
                elif validator == "runner_capability_gate":
                    runner_capability_gate(changed, tree)
                elif validator == "runner_loader_gate":
                    runner_loader_gate(changed, tree)
                elif validator == "runner_hash_gate":
                    runner_hash_gate(changed)
                elif validator == "runner_namespace_gate":
                    runner_namespace_gate(changed, tree)
                elif validator == "runner_class_gate":
                    runner_class_gate(changed, tree)
                elif validator == "runner_result_gate":
                    runner_result_gate(changed, tree)
                elif validator == "runner_oracle_gate":
                    runner_oracle_gate(changed, policy)
                elif validator == "runner_terminal_gate":
                    runner_terminal_gate(changed, tree)
                else:
                    fail("mutation manifest closure")
            elif target == "checker":
                if validator != "checker_capability_gate":
                    fail("mutation manifest closure")
                changed = mutate(checker, old, new, 1)
                checker_capability_gate(changed, ast.parse(changed.decode("ascii"), filename="<mutated-checker>", mode="exec"))
            elif target == "lifecycle":
                if validator != "lifecycle_gate":
                    fail("mutation manifest closure")
                changed = mutate(old, old, new, 1).decode("ascii")
                lifecycle_gate(SOURCE_CONTRACT_COMMIT, SOURCE_CONTRACT_COMMIT, SOURCE_CONTRACT_COMMIT, "0\t0", (SOURCE_CONTRACT_COMMIT, changed), SOURCE_CONTRACT_TREE)
            elif target == "index":
                if validator != "index_gate":
                    fail("mutation manifest closure")
                parent = {SCHEMA: ("100644", PARENT_SCHEMA_BLOB), README: ("100644", PARENT_README_BLOB), PARSER: ("100644", PARSER_BLOB_OID)}
                index = dict(parent)
                index[RUNNER] = ("100644", "1" * 40)
                index[CHECKER] = ("100644", "2" * 40)
                index[SCHEMA] = ("100644", "3" * 40)
                index[README] = ("100644", "4" * 40)
                if name == "change_delta_path":
                    changed_path = mutate(README.encode("ascii"), old, new, 1).decode("ascii")
                    index[changed_path] = index.pop(README)
                else:
                    changed_mode = mutate(b"100644", old, new, 1).decode("ascii")
                    index[RUNNER] = (changed_mode, index[RUNNER][1])
                index_gate(index, parent, parent, "FULLY_STAGED_CANDIDATE")
            elif target == "index_record":
                if validator != "parse_git_records":
                    fail("mutation manifest closure")
                fixture = b"H 100644 " + b"1" * 40 + b" 0\tpath\x00"
                parse_git_records(mutate(fixture, old, new, 1))
            elif target == "config":
                if validator != "config_gate":
                    fail("mutation manifest closure")
                fixture = b"file:.git/config\x00core.repositoryformatversion\n0\x00command line:\x00core.fsmonitor\nfalse\x00command line:\x00core.hookspath\n/dev/null\x00command line:\x00diff.external\n\x00command line:\x00filter.lfs.process\n\x00command line:\x00filter.lfs.smudge\n\x00command line:\x00filter.lfs.clean\n\x00command line:\x00credential.helper\n\x00"
                config_gate(mutate(fixture, old, new, 1))
            elif target == "git_env":
                if validator != "run_git_once":
                    fail("mutation manifest closure")
                serialized = b'"GIT_OPTIONAL_LOCKS": "0"'
                changed = mutate(serialized, old, new, 1)
                environment = dict(GIT_ENV)
                environment["GIT_OPTIONAL_LOCKS"] = "1" if b'"1"' in changed else "0"
                run_git_once(GIT_SUFFIXES[0], None, environment)
            elif target == "control":
                if validator != "git_control_gate":
                    fail("mutation manifest closure")
                fixture = b".git\nobjects\nrefs/heads/\nTREE\n"
                git_control_gate(mutate(fixture, old, new, 1))
            elif target == "status":
                if validator != "status_gate":
                    fail("mutation manifest closure")
                status_gate(mutate(staged_status, old, new, 1), SOURCE_CONTRACT_COMMIT, "FULLY_STAGED_CANDIDATE", status_index)
            elif target in ("candidate_physical", "frozen_physical"):
                if validator != "worktree_gate":
                    fail("mutation manifest closure")
                if target == "candidate_physical":
                    mode = int(mutate(b"420", old, new, 1).decode("ascii"))
                    path = RUNNER
                    git_mode = "100644"
                else:
                    mode = int(mutate(b"493", old, new, 1).decode("ascii"))
                    path = PARSER
                    git_mode = "100755"
                index_fixture = {path: (git_mode, "1" * 40)}
                physical_fixture = {path: (mode, 1, 1, 1, 1, 1, 1, "1" * 40, "2" * 96)}
                worktree_gate(index_fixture, physical_fixture)
            elif target == "snapshot":
                if validator != "snapshot_gate":
                    fail("mutation manifest closure")
                fixture = repository_snapshot("1" * 40, {}, {}, {}, b"c", b"g", b"s", b"i", b"", b"", b"", "FULLY_STAGED_CANDIDATE")
                snapshot_gate(mutate(fixture, old, new, 1))
            elif target == "directory":
                if validator != "directory_gate":
                    fail("mutation manifest closure")
                changed = mutate(b"expected", old, new, 1).decode("ascii")
                directory_fixture = {path: (493, 1, 1, 1, 1) for path in FROZEN_ALLOWED_PARENT_DIRECTORIES}
                directory_fixture["expected"] = (493, 1, 1, 1, 1)
                directory_fixture[changed] = (493, 2, 2, 2, 2)
                directory_gate({"expected/file": ("100644", "1" * 40)}, directory_fixture)
            elif target == "parent":
                if validator != "frozen_authority_gate":
                    fail("mutation manifest closure")
                parent = {PARSER: ("100644", PARSER_BLOB_OID), POLICY: ("100644", POLICY_BLOB_OID), OLD_CHECKER: ("100644", OLD_CHECKER_BLOB_OID), SCHEMA: ("100644", PARENT_SCHEMA_BLOB), README: ("100644", PARENT_README_BLOB)}
                changed_oid = mutate(PARSER_BLOB_OID.encode("ascii"), old, new, 1).decode("ascii")
                parent[PARSER] = ("100644", changed_oid)
                frozen_authority_gate(parent, dict(parent))
            elif target == "schema":
                if validator != "schema_gate":
                    fail("mutation manifest closure")
                schema_gate(parent_schema, mutate(schema, old, new, 1))
            elif target == "readme":
                if validator != "readme_gate":
                    fail("mutation manifest closure")
                readme_gate(parent_readme, mutate(readme, old, new, 1))
            else:
                fail("mutation manifest closure")
        except CheckFailure as error:
            observed = error.message
        except (SyntaxError, UnicodeDecodeError, ValueError, TypeError, KeyError, IndexError, OSError):
            observed = None
        if observed != message:
            fail("mutation manifest closure")

def main():
    if sys.argv != [os.path.join(REPO, CHECKER)] or sys.executable != PYTHON or sys.version_info[:3] != (3, 9, 6) or sys.flags.isolated != 1 or sys.flags.no_site != 1 or sys.flags.dont_write_bytecode != 1 or sys.flags.optimize != 0:
        fail("runner invocation flags")
    control = git_control_gate()
    status = run_git_once(GIT_SUFFIXES[0], None)
    head = run_git_once(GIT_SUFFIXES[1], None).decode("ascii").strip()
    head_tree = run_git_once(GIT_SUFFIXES[2], None).decode("ascii").strip()
    branch_head = run_git_once(GIT_SUFFIXES[3], None).decode("ascii").strip()
    upstream_head = run_git_once(GIT_SUFFIXES[4], None).decode("ascii").strip()
    divergence = run_git_once(GIT_SUFFIXES[5], None).decode("ascii").strip()
    parents = tuple(run_git_once(GIT_SUFFIXES[6], None).decode("ascii").strip().split())
    raw_index = run_git_once(GIT_SUFFIXES[7], None)
    index = parse_git_records(raw_index)
    head_inventory = parse_git_records(run_git_once(GIT_SUFFIXES[8], None))
    parent = parse_git_records(run_git_once(GIT_SUFFIXES[9], None))
    config = run_git_once(GIT_SUFFIXES[12], None)
    state = lifecycle_gate(head, branch_head, upstream_head, divergence, parents, head_tree)
    index_gate(index, head_inventory, parent, state)
    status_gate(status, head, state, index)
    config_gate(config)
    frozen_authority_gate(parent, index)
    physical, directories, checked_paths = physical_walk()
    worktree_gate(index, physical)
    directory_gate(index, directories)
    path_input = b"\x00".join(path.encode("utf-8") for path in checked_paths) + b"\x00"
    check_ignore = run_git_once(GIT_SUFFIXES[13], path_input)
    untracked = run_git_once(GIT_SUFFIXES[14], None)
    ignored = run_git_once(GIT_SUFFIXES[15], None)
    if check_ignore != b"" or untracked != b"" or ignored != b"":
        fail("staged status closure")
    parser = approve_bytes(PARSER, 420, 49323, PARSER_RAW_SHA384, PARSER_BLOB_OID)
    runner_path = os.path.join(REPO, RUNNER)
    checker_path = os.path.join(REPO, CHECKER)
    schema_path = os.path.join(REPO, SCHEMA)
    readme_path = os.path.join(REPO, README)
    with open(runner_path, "rb") as handle:
        runner = handle.read()
    with open(checker_path, "rb") as handle:
        checker = handle.read()
    with open(schema_path, "rb") as handle:
        schema = handle.read()
    with open(readme_path, "rb") as handle:
        readme = handle.read()
    parser_text_gate(parser)
    runner_interpreter_gate(runner)
    runner_text_gate(runner)
    runner_tree = ast.parse(runner.decode("ascii"), filename="<runner>", mode="exec")
    runner_ast_gate(runner_tree)
    runner_capability_gate(runner, runner_tree)
    runner_loader_gate(runner, runner_tree)
    runner_hash_gate(runner)
    runner_namespace_gate(runner, runner_tree)
    runner_class_gate(runner, runner_tree)
    runner_result_gate(runner, runner_tree)
    policy_bytes = run_git_once(GIT_SUFFIXES[11], (POLICY_BLOB_OID + "\n").encode("ascii"))
    policy = json.loads(policy_bytes.decode("ascii"))
    runner_oracle_gate(runner, policy)
    runner_terminal_gate(runner, runner_tree)
    checker_tree = ast.parse(checker.decode("ascii"), filename="<checker>", mode="exec")
    checker_capability_gate(checker, checker_tree)
    parent_schema = run_git_once(GIT_SUFFIXES[11], (PARENT_SCHEMA_BLOB + "\n").encode("ascii"))
    parent_readme = run_git_once(GIT_SUFFIXES[11], (PARENT_README_BLOB + "\n").encode("ascii"))
    schema_gate(parent_schema, schema)
    readme_gate(parent_readme, readme)
    reconstruct_oracle(policy, runner_tree)
    hash_closure_gate(runner, checker, schema, readme)
    mutation_gate(runner, checker, policy, parent_schema, schema, parent_readme, readme)
    snapshot = repository_snapshot(head, index, physical, directories, config, control, status, raw_index, ignored, untracked, check_ignore, state) + cache_snapshot()
    line = PASS_PREFIX + state + ")|SNAPSHOT=" + sha384(snapshot) + "\n"
    sys.stdout.write(line)

try:
    main()
except CheckFailure as error:
    sys.stderr.write("stage-3 diagnostic trace-parser runtime qualification: FAIL: " + error.message + "\n")
    raise SystemExit(1)
```

The checker manifest contains exactly 82 unique mutations: 56 runner-source,
5 checker-source, and 21 repository/schema/README/status/snapshot/directory
mutations. For every runner row, the
post-substitution runner contains the exact old bytes once and the replacement
bytes zero times. The named production gate then observes the replacement once
and returns that row's exact closed message. The literal checker, rather than
the earlier prose tables, owns these anchors and messages.

The pristine checker source contains zero contiguous `list(GIT_PREFIX)` or
`list(suffix)` byte sequences. Both the `make_git_argv_mutable` replacement and
the `checker_capability_gate` byte searches split those spellings across explicit
bytes concatenations. Runtime concatenation reconstructs the exact forbidden
tokens in the mutated checker, while the immutable original subprocess anchor
remains present exactly once; the mutated AST is rejected with exact message
`immutable Git argv closure`.

The `change_schema_counter` row anchors the complete unique sequence from
`runner_child_process_launch_capability` through
`historical_generator_executions: 2` and changes only that final value to `3`.
The `change_readme_nonclaim` row anchors exact `only, not a\nlive parser` and
replaces it with exact `only, a\nlive parser`; the replacement is absent before
mutation. Both rows retain their original production validators and closed
messages.

Integration found and handled four conflict classes in the precursor
appendices: stale checker function/signature authority, stale runner-mutation
anchors, non-unique no-follow/dir-FD anchors, and stale decimal mask/source-size
prose. Final-review repair then handled all 11 reported groups: unique
self-markers, exact ancestry, staged/status/index/worktree/control snapshots,
checker pure-helper authority, shared typed identities, ordered schema rendering,
fixed config overrides, expanded mutation attacks, module/FD closure, literal
failure bytes, and snapshot/prose consistency. Findings handled: 11 groups.
The targeted follow-up handled all 4 additional groups: remaining raw-marker
uniqueness, executable mutation-fixture/census correctness, exact directory
inventory, and the literal failure-side command/verification closure. Pending:
0. Rejected: 0. Those prior review requirements are complete. The later
mutation-anchor correction's independent final re-review is also complete at
final `SHIP` with 0 pending and 0 rejected.

## Schema, lock, README, and acyclic hashes

The schema renderer requires the actual parent `source_stage` value
`STAGE_3_DIAGNOSTIC_TRACE_PARSER_SOURCE_STATIC_ONLY_NO_EXECUTION`, preserves the
parent top-level key order, changes that value in place, inserts the ordered
`stage_3_diagnostic_trace_parser_runtime_qualification` object immediately
after `stage_3_diagnostic_trace_parser_source`, and inserts the exact published
lock array immediately after the historical parser-source lock. It uses
two-space JSON indentation, `ensure_ascii=True`, separators `(',', ': ')`, and
one final LF. `authorized_paths` is the exact four-path implementation list.
`contract_parent_commit` is the post-substitution value of
`@@SOURCE_CONTRACT_COMMIT@@`. The runtime, checker,
oracle, interpreter, booleans, counters, classifications, and nonclaims are
exactly those in the final architecture contract and this document.

The object key order is literal, not inferred:

```text
contract_parent_commit
parser_source_commit
parser_source_closure_commit
state
authorized_paths
parser_blob_oid
parser_raw_sha384
parser_canonical_sha384
runtime_qualifier_blob_oid
runtime_qualifier_raw_sha384
runtime_qualifier_canonical_sha384
static_checker_canonical_sha384
interpreter_invocation_path
interpreter_resolved_path
interpreter_raw_sha384
interpreter_version
interpreter_cache_tag
oracle_expansion_sha384
runtime_vector_cases
candidate_parser_bytecode_compiled_in_memory
candidate_parser_executed_ephemerally
candidate_parser_imported
candidate_parser_registered_in_sys_modules
bytecode_or_cache_file_written
runtime_vector_conformance_pass_observed
runtime_pass_is_witnessed_gate_result_without_machine_attested_receipt
runtime_qualifier_present
retained_exact_parser_execution_entrypoint_present
mechanical_rerun_prevention_present
qualification_invocation_count_claim
qualification_failure_rerun_authorized
live_diagnostic_parser_present
pipe_reader_or_adapter_present
supervisor_present
runner_child_process_launch_capability
generator_executions_delta
attempt_slots_delta
supervisor_owned_cargo_process_starts_delta
retained_successor_bytes_delta
historical_generator_executions
historical_successful_candidate_constructions
historical_successful_candidate_constructions_classification
third_execution_authorized
successor_claim
acceptance_claim
ordinary_runtime_acceptance
```

The lock key is exactly
`locked_during_stage_3_diagnostic_trace_parser_runtime_qualification`; its 14
string values and order are exactly the architecture code block. Schema
renderer validation requires this 46-key object order, the lock insertion
position/value, and the single `source_stage` replacement before hashing.

The README renderer is parent README blob `a6b5113263d0df1b83cf451d49bffe065b80bb41`
bytes plus one LF plus the exact architecture-published section, with the six
named placeholders replaced once, ending in one LF. No wrapping or wording
change is permitted.

Symbolic and fixed-width source slots are:

```text
runner:  SOURCE_CONTRACT_COMMIT   symbolic token expands to the eventual 40-hex OID
runner:  RUNNER_SIZE_TEXT         literal 00063424; no later width change
runner:  RUNNER_CANONICAL_SHA384  96 zeroes for canonical hash, then 96-hex digest
checker: SOURCE_CONTRACT_COMMIT   symbolic token expands to the same eventual OID
checker: SOURCE_CONTRACT_TREE     fixed-width 40-hex implementation-parent tree slot
checker: RUNNER_BLOB_OID          fixed-width 40-hex derived runner blob slot
checker: RUNNER_RAW_SHA384        fixed-width 96-hex derived runner raw slot
checker: RUNNER_CANONICAL_SHA384  fixed-width 96-hex derived runner canonical slot
checker: CHECKER_CANONICAL_SHA384 fixed-width 96-hex self-canonical slot
checker: SCHEMA_RAW_SHA384        fixed-width 96-hex schema slot
checker: README_RAW_SHA384        fixed-width 96-hex README slot
```

Only checker self-canonical, schema-raw, and README-raw slots are zeroed by
checker canonicalization. Every other checker slot is filled with its exact
authority and remains visible to that hash. The oracle digest is never zeroed.
The runner and checker construct the byte-search form of their own assignment
marker by explicit concatenation, so each complete self-assignment marker occurs
exactly once: at the assignment itself. This is a byte census requirement, not
merely an AST-assignment count.
Construction order is: substitute source contract commit; render the
`63424`-byte runner with its zero self-slot; compute runner canonical;
insert it; compute runner raw and Git blob; render checker with its three zero
canonicalization slots, source-contract tree, and runner identities; require
the resulting checker size `93531`; compute checker canonical; insert checker
canonical into checker/schema/README; render schema and compute raw; insert
schema raw into checker/README; render README and compute raw; insert README raw
into checker; recompute all canonical/raw/blob values and require fixed point.
The checker raw/blob are intentionally not self-embedded.

## Repository and cache snapshots

Static preflight has two disjoint states. `FULLY_STAGED_CANDIDATE` requires branch
`task/m8-023-implement-native-v2-application-suite-runtime`, upstream
`origin/task/m8-023-implement-native-v2-application-suite-runtime`, divergence
`0/0`, HEAD equal to the post-substitution source-contract commit, and exact
`rev-list --parents` tuple `(SOURCE_CONTRACT_COMMIT,
8971c85cba5469688f0fec6177f89ecb94d0a370)`. Status contains exactly four
NUL-terminated branch headers. `FULLY_STAGED_CANDIDATE` then contains exactly
four ordinary porcelain-v2 `1` rows: `A.` runner/checker additions with
`N...`, `000000/100644/100644`, zero parent OIDs, and exact index OIDs, plus
`M.` schema/README modifications with `N...`, exact `100644` modes, frozen
parent OIDs, and exact index OIDs. Paths remain raw bytes; duplicates, extras,
tabs, malformed fields, decode failures, or any other row fail closed.
`CLEAN_IMMEDIATE_CHILD` has exact `+1 -0` headers and zero rows. Both states
have zero unstaged, untracked, or ignored entries; separate untracked/ignored
inventories and `check-ignore -z --stdin` output are also empty. Index and HEAD
inventories prove the exact four-path delta. Every
candidate worktree path is regular, single-link, exact physical `0644`, index
`100644`, and has a staged-blob match. Every frozen parent path preserves its
exact parent Git mode/blob, is regular and single-link, and has physical
executable-bit parity with Git `100755` versus `100644`; creator-specific host
permission bits such as `0600`/`0644` and `0700`/`0755` remain admissible. Every
walked directory is a real directory rather than a symlink or special entry.
The directory inventory is exactly the directories implied by tracked paths
plus the exact ten-entry `FROZEN_ALLOWED_PARENT_DIRECTORIES`; any additional untracked, ignored,
special, or symlink directory fails. Parser/policy/historical checker and every
other path equal the frozen parent objects. Both exact cache directories are
absent.
`CLEAN_IMMEDIATE_CHILD` requires a clean worktree/index, HEAD with
exactly one parent equal to the source-contract commit, the exact committed
four-path delta, and divergence `0/1` before push. Merge ancestry, `0/0`, any
ahead count other than one, or an already-pushed implementation fails.

Snapshot bytes are the canonical sorted ASCII records of HEAD, index entries,
worktree path/mode/link-count/device/inode/size/mtime-ns/ctime-ns/blob
OID/SHA-384, exact expected directory path/mode/device/inode/mtime-ns/ctime-ns
records (including empty-directory closure), raw
status/index/ignored/untracked/check-ignore hashes, exact Git
config bytes hash, pre-Git root-FD control-file hashes, and cache absence,
joined with LF and one final LF. The checker SHA-384-hashes the bytes and prints
`|SNAPSHOT=<96-lowercase-hex>` after its state. The manager captures the exact
preflight line in one in-memory variable, validates its closed grammar, invokes
the runner directly, captures and validates the postflight line in a second
in-memory variable, requires byte equality, then unsets both. Neither is placed
in a file, environment, stdin, marker, receipt, or candidate namespace. Capture,
grammar, or equality failure is qualification failure.

The manager command after final source `SHIP` is exactly:

```text
/Library/Developer/CommandLineTools/Library/Frameworks/Python3.framework/Versions/3.9/bin/python3.9 -I -S -B $SIGRELAY_REPO_ROOT/tools/m8_022_application_suite_requalification_v5/scripts/check_stage3_diagnostic_trace_parser_runtime_qualification.py
```

It must emit exactly
`stage-3 diagnostic trace-parser runtime qualification: PASS (FULLY_STAGED_CANDIDATE)|SNAPSHOT=<96-lowercase-hex>\n`.
The runtime command and terminal are exactly those in the final architecture
contract, with runner/oracle fields matched to staged authority. Post-runtime,
the identical snapshot and cache records must compare byte-for-byte, then the
same static command/pass repeats. Only then commit the four staged paths. Clean
immediate-child output replaces the state with
`PASS (CLEAN_IMMEDIATE_CHILD)`, includes its independently derived snapshot,
and is accepted only with divergence `0/1`. Push only after that clean pass.

## Failure side-worktree workflow

The failure workflow used a separate worktree and left the failed primary
worktree and index untouched. The reviewed commands ran as fixed direct argument
arrays in an empty environment. The original command inventory, remote and
configuration fingerprints are held in private development history.

The runner checked the primary Git configuration twice, both as file bytes and
as bounded semantic records. It required the same regular single-link file,
mode and digest, exact command-line overrides, the sole approved remote and
fetch mapping, and no redirection or external Git configuration. It rechecked
the complete preflight before querying the remote or mutating the side worktree.
Remote verification and push passed the same approved remote explicitly.

The primary `ls-files --stage` output is capped at 1024 bytes and must contain
exactly the four implementation paths, stage `0`, mode `100644`, and their exact
reviewed runner/checker/schema/README blob OIDs. It is the sole staged-entry input
to both independent local `STAGED_TREE_OID` reconstructions and is never written
back to the primary. The primary parent `ls-tree` output is capped at 16 MiB;
independent parsing and local Git-tree hashing must reproduce
`<SOURCE_CONTRACT_TREE_OID>`. The two `cat-file` commands receive only the exact
sorted eight OIDs for source-contract commit, source-contract root tree,
source-contract task blob, source-contract board blob, and the four staged blobs
via in-memory NUL-free LF-delimited stdin. `--batch-check` output is capped at
4096 bytes and `--batch` output at 16 MiB. Their complete output supplies every
required parent object, task/board blob, and tree-reconstruction input and is
independently parsed twice.

The local `show-ref` command must exit `1` with empty stdout/stderr; the first
explicit-URL `ls-remote` must exit `2` with empty stdout/stderr. Every successful
command must exit `0` with empty stderr; `worktree add`, `switch`, `commit`, and
`push` are quiet specifically to satisfy this terminal policy. Every stdout is
captured in manager memory and compared before the next command. `mktemp` is
capped at 256 bytes and must emit one absolute path matching the literal template
plus LF. Config, hash, checker, primary staged-entry, parent-tree, and cat-file
outputs have the exact caps and parsers above. Side-worktree `worktree add`,
`switch`, `add`, `diff --cached --check`, `commit`, and `push` stdout must be
empty. The failure-doc `ls-files --stage` and staged-name outputs are each capped
at 1024 bytes and must name exactly the three lexicographically ordered paths
with mode `100644`, stage `0`, and the rendered blob OIDs. Unstaged, untracked,
ignored, and status outputs must be empty. `rev-list` is capped at 128 bytes and
must be exactly
`<FAILURE_COMMIT_OID> <SOURCE_CONTRACT_COMMIT_OID>`, `diff-tree` must name exactly
the same three paths within 1024 bytes, and the final `ls-remote` is capped at
256 bytes. All other stdout not explicitly assigned nonempty bytes above must be
empty. The push uses an empty expected
remote value in `--force-with-lease`; therefore a branch created after the absence
check makes the push fail rather than overwrite it. The final remote row must be
exactly `<FAILURE_COMMIT_OID> TAB refs/heads/<failure-branch> LF`.
Any mismatch stops without retry. Side-worktree cleanup is manager-owned,
recoverable, occurs only after the pushed failure record is verified, and is
explicitly outside this bounded record-and-push command inventory.

The failure record changes exactly the architecture-listed three docs, is
reviewed, committed, and pushed from that side worktree. No conditional PASS
implementation byte is copied or committed.

### Literal three-document failure renderer

There is no writer discretion. Inputs are the source-contract-commit task and
board bytes plus the closed substitutions below. Each template is strict ASCII,
LF-only, and ends in one LF. Replace every named token exactly once, reject an
unknown token or a replacement outside its grammar, and then assert that no
`@@` remains. The new handoff path is exactly
`project/handoffs/m8-023-v5-stage3-diagnostic-trace-parser-runtime-qualification-failure-2026-08-06.md`.

`@@TERMINAL_CLASS@@` is exactly one of `FAIL_TERMINAL`, `ABNORMAL_EXIT`,
`SIGNAL`, `MALFORMED_TERMINAL`, `PASS_NONZERO`, or `FAIL_ZERO`.
`@@EXIT_STATUS@@` is `NONE` or an unsigned decimal integer without leading
zeroes except `0`. `@@STAGED_TREE_OID@@`, `@@RUNNER_BLOB_OID@@`, and
`@@SOURCE_CONTRACT_COMMIT@@` are 40 lowercase hex. Every `@@...SHA384@@` and
snapshot value is 96 lowercase hex. `@@FAIL_TERMINAL@@` is the exact bounded
runner FAIL line without its final LF when `TERMINAL_CLASS=FAIL_TERMINAL`, and
is `NONE` otherwise. `@@POSTFLIGHT_STATIC@@` is either the exact static PASS
line without its final LF or `NOT_RUN_AFTER_RUNTIME_FAILURE`. No other value is
admissible.

The complete new-handoff byte template is:

```text
# M8-023 v5 Stage 3 diagnostic trace-parser runtime-qualification failure

Date: 2026-08-06

Status: NOT_QUALIFIED; terminal checkpoint failure; rerun unauthorized

## Frozen authority

- source-contract commit: `@@SOURCE_CONTRACT_COMMIT@@`
- failed staged-tree OID: `@@STAGED_TREE_OID@@`
- parser blob OID: `cb85a1373d0606e93330bf4c71cfc4b797c66df5`
- parser raw SHA-384: `fc0cbd7d0e739cd57cebcb89c0743469f84311f3010d3ad004ee091e318e4206c6158754490bee123625d3be816a5b59`
- parser canonical SHA-384: `a835381fd7eb0f97c0fce4b0ad0e31d79d56f0322652a42e54fe1f30216add15c98fae22efcb63eba1703b21f2b1db7f`
- runner blob OID: `@@RUNNER_BLOB_OID@@`
- runner raw SHA-384: `@@RUNNER_RAW_SHA384@@`
- runner canonical SHA-384: `@@RUNNER_CANONICAL_SHA384@@`
- checker canonical SHA-384: `@@CHECKER_CANONICAL_SHA384@@`
- oracle expansion SHA-384: `95747ae190ce5a477d5ff6aa52690e432beb1256c1250e06ec120d62b2554e6e7638ac28e06cabea31d25ea947404c68`
- oracle cases: `130916`

## Bounded result

- terminal class: `@@TERMINAL_CLASS@@`
- numeric exit status: `@@EXIT_STATUS@@`
- bounded FAIL terminal: `@@FAIL_TERMINAL@@`
- preflight static result: `stage-3 diagnostic trace-parser runtime qualification: PASS (FULLY_STAGED_CANDIDATE)|SNAPSHOT=@@PREFLIGHT_SNAPSHOT@@`
- postflight static result: `@@POSTFLIGHT_STATIC@@`

The exact staged candidate is `NOT_QUALIFIED`. This terminal failure authorizes
no repair, retry, resume, parser/runtime qualification, successor, acceptance,
ordinary-runtime acceptance, release, or disposition of the failed primary
worktree/index. No exception text, candidate value or bytes, raw child output,
mutable diagnostic output, or conditional PASS implementation byte is retained
here. Historical attempt slots, supervisor-owned Cargo starts, and generator
executions remain `2/2/2`; the historical successful-construction value remains
the immutable substring heuristic `1`; retained successor bytes remain zero.
```

The source-contract-commit task bytes are extended by exactly this suffix (the
leading LF is part of the suffix):

```text

## 2026-08-06 runtime-qualification terminal failure

- The exact staged candidate tree `@@STAGED_TREE_OID@@` reached the static
  `FULLY_STAGED_CANDIDATE` PASS and then ended as `@@TERMINAL_CLASS@@` with exit
  status `@@EXIT_STATUS@@`; the bounded failure record is
  `project/handoffs/m8-023-v5-stage3-diagnostic-trace-parser-runtime-qualification-failure-2026-08-06.md`.
- Parser runtime qualification is `NOT_QUALIFIED`. This checkpoint authorizes
  no repair, retry, resume, successor, acceptance, ordinary-runtime acceptance,
  release, or mutation/disposition of the failed primary worktree/index.
- Historical `2/2/2`, heuristic construction value `1`, and zero retained
  successor bytes remain unchanged. Findings pending: none. Findings rejected:
  none; the terminal result is recorded without interpreting candidate output.
```

The source-contract-commit board bytes replace this exact one-line row once:

```text
| M8-023 | Implement native v2 application-suite runtime | in-progress | 3 | task/m8-023-implement-native-v2-application-suite-runtime | project owner and the development manager | 2026-08-06 | exact-source mutation-anchor correction from parent 8971c85cba5469688f0fec6177f89ecb94d0a370 is accepted final SHIP with both reviews complete and 0 pending/rejected; rerender the exact four paths from the landed correction next; no parser execution; live slot/Cargo/generator authority remains the later owner gate |
```

with exactly:

```text
| M8-023 | Implement native v2 application-suite runtime | in-progress | 3 | task/m8-023-implement-native-v2-application-suite-runtime | project owner and the development manager | 2026-08-06 | parser runtime qualification is NOT_QUALIFIED at terminal class @@TERMINAL_CLASS@@ for staged tree @@STAGED_TREE_OID@@; repair/retry/resume is unauthorized under this checkpoint; failed primary worktree/index remains untouched; historical 2/2/2, heuristic construction 1, and retained bytes 0 remain unchanged |
```

The renderer requires the task suffix to be absent before append, both board
rows to have old/new occurrence census `1/0` before replacement and `0/1`
after, and the three resulting paths to be exactly the failure allowlist. It
computes and records their byte lengths and SHA-384 values in the independent
review notes; those derived values are not additional template fields.

The failed staged-tree OID is reconstructed without `git write-tree`,
`hash-object -w`, or any object-writing command. Read the fixed staged entries
with `git ls-files --stage -z`; validate modes/paths/blob IDs; merge them into
the frozen parent tree inventory; recursively render each Git tree entry as
`<mode> SP <basename> NUL <20 raw oid bytes>`, spelling file mode `100644` and
tree mode `40000`. Sort with Git `base_name_compare`: unsigned basename bytes,
treating a tree name as if suffixed by `/` when one name is a prefix. Compute
each tree OID locally as SHA-1 of
`b"tree " + decimal_length + b"\0" + entries`; propagate child tree OIDs to
root. Record the resulting 40-hex root only. Independently reconstruct the same
OID twice from separately parsed fixed command output before writing the
failure record.

The failure record contains only the exact bounded terminal line or one of
`ABNORMAL_EXIT`, `SIGNAL`, `MALFORMED_TERMINAL`, `PASS_NONZERO`, `FAIL_ZERO`,
the numeric exit status when available, reconstructed staged-tree OID, fixed
parser/runner/checker/oracle identities, static preflight result, available
unchanged snapshot facts, and exact `NOT_QUALIFIED`/no-rerun/nonclaim wording.
It contains no exception text, candidate bytes/value, raw child output, mutable
diagnostic output, repair, retry, or disposition of the failed primary tree.

## Review and stop

### Final independent mutation-anchor correction review closure

- Oracle/source review: final `SHIP`; 2 final findings handled, 0 pending, 0
  rejected.
- Loader/repository review: final `SHIP`; every prior finding plus 2 final
  findings handled, 0 pending, 0 rejected.
- Critic review after the exact config/output closure: final `SHIP`; all finding
  groups handled, 0 pending, 0 rejected.
- Physical-mode/directory loader/repository re-review: final `SHIP`; all
  correction findings handled, 0 pending, 0 rejected.
- Physical-mode/directory critic re-review: final `SHIP`; all correction
  findings handled, 0 pending, 0 rejected.
- Ancestry-authority loader/repository review: final `SHIP`; all findings
  handled, 0 pending, 0 rejected.
- Static-status-parser loader/repository review: final `SHIP`; all findings
  handled, 0 pending, 0 rejected.
- Static-status-parser critic review: final `SHIP`; all findings handled, 0
  pending, 0 rejected.
- Immutable-Git-argv loader/repository review: final `SHIP`; all findings
  handled, 0 pending, 0 rejected.
- Immutable-Git-argv critic review: final `SHIP`; all findings handled, 0
  pending, 0 rejected.
- Mutation-anchor loader/repository review: final `SHIP`; all findings handled,
  0 pending, 0 rejected.
- Mutation-anchor critic review: final `SHIP`; all findings handled, 0 pending,
  0 rejected.
- Frozen runner metrics: 63410 symbolic bytes, 63424 post-substitution bytes,
  1579 lines, 11183 AST nodes.
- Corrected checker metrics: 93517 symbolic bytes, 93531 post-substitution bytes,
  1269 lines, 15466 AST nodes, 82 unique mutation rows.
- Corrected document metrics: handoff `212065` bytes / `003680` lines; task `199970`
  bytes / `003043` lines; board `003427` bytes / `000027` lines.
- Closure validation was static text/AST/anchor/diff/mode work only. No parser,
  runner, checker, project tool, Cargo, Rust, test, generator, comparator,
  supervisor, marker, reservation, or qualification case was executed.

The independent physical-mode/directory, ancestry-authority,
static-status-parser, immutable-Git-argv, and mutation-anchor correction reviews
are complete at final `SHIP`; all findings are handled with 0 pending and 0
rejected. Correction read/hash/render authority remained pure and never compiled,
imported, invoked, or executed parser/runner source or ran any project checker,
Cargo, Rust, test, generator, comparator, or supervisor.

After this correction is landed, the next internal bounded action is to rerender
the exact four implementation paths from that correction commit. Runtime
execution remains forbidden until the exact four-path candidate is fully staged,
the static preflight passes, and independent implementation review is final
`SHIP`. Failure is terminal under this contract. PASS does not authorize a live
pipe, supervisor, slot, Cargo/generator launch, successor, acceptance, ordinary
runtime, or release claim.
