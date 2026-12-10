# META042 oracle support (C7a library, C5b production binding)

Run synthetic tests with `python3 -m unittest discover -s relay/postgres/tests/oracle`.
Full includes these tests as `postgres-oracle-selftests`. From C5b the registered
`postgres-residual` carries the production twin obligation (see "Production binding"
below). No code here starts an engine or touches a device; the engines belong to the
Rust twin run.

The governing design is META042 round 4 §5.2, acceptance and errata, including
META042-R4-S1. PostgreSQL 18.6 little-endian LP64 / 8192-byte blocks are explicit
qualifications. `abi.c` statically verifies fixed offsets against pinned server
headers. `parse_init` additionally requires the qualified build's
`sizeof(RelationData)` and `ATTRIBUTE_FIXED_PART_SIZE`; it never guesses them.
Changing architecture, engine version or layout requires fresh qualification.
Reference sources: `storage/bufpage.h`, `storage/itemid.h`,
`access/htup_details.h`, `catalog/pg_class.h`, `catalog/pg_control.h`,
`utils/cache/relcache.c` (write_relcache_init_file, write_item),
`utils/cache/relmapper.c` and `access/xlogrecord.h` in PostgreSQL 18.6.

`compare` accepts complete retained snapshot maps. Its inventory includes
mapped catalogs and catalogs in template databases; unknown relation files
fail closed. Catalog/FREE fork names and segment counts are binding. Relmapper
files compare byte-for-byte after validation. Control compares the six selected
checkpoint counters, retaining the nextXid epoch; only an explicit current-gap
budget permits B's nextXid advance at a deadline. Retire-all uses no live masks
or nextXid gap. Relcache-init catalog-derived items are keyed by catalog OID,
not unspecified hash iteration order; excluded RelationData bytes require
canary scans. Index tuple bytes are compared conservatively without additional
pointer exclusions. The binding must record relcache rewrite rounds.

Raw L is independent of twin equality. Supply immutable bootstrap facts and
the minimum aligned later-insertable tuple size. Missing slot rows, changed
CTIDs/slot xmin, any set xmax (including XMAX_INVALID hints), non-self tuple
CTIDs, foreign/dead/HOT items, prune hints, and excess residual space fail.
`lcheck.py` records all five header fields and full 32-bit LP words in a SHA-384
layout digest, plus slot locations/xmin, minimum later tuple and max residual.
Unused LPs and initdb redirects to system rows (including their pruned HEAP_ONLY
targets) are allowed at bootstrap and bound by those immutable facts thereafter.
Residual space is `pd_upper - pd_lower`, without a new-LP discount. Null-bearing
pg_class rows are maskable only when bitmap attributes 1–31 are all non-null;
only variable attributes after the fixed prefix may be null. Post-block snapshots must be captured consistently by the binding;
reading a live file is not a consistency mechanism. Physical probes include
all relation files, even ACTIVE/mutable files outside catalog equality; absent
live positive controls and I/O errors fail.

Crash zero-fill is reported separately from logical equality. Only both-crashed
runs with a complete decoded pre-restart WAL capture can classify differences.
`compare(crash=CrashState(...))` stores the sole immutable crash value in its
result; `verdict` derives its WAL gate from that value and accepts no separate
crash flags. `CrashState.redo_lsn` is the pair of checkpoint REDO LSNs `(A, B)`;
both bounds and complete captures are required. `page_types` maps base relation
paths to qualified `heap`/`btree` kinds. Classification is refused for every
other type, unknown kinds, and all non-main forks (including FSM and VM).
The zero side needs an applicable image at or above its own REDO bound with a nonzero omitted hole for that
relation/fork/block and an attributable image LSN. Shape alone is insufficient.
`decode_image` retains raw image flags and hole metadata, including compressed
image headers; ordinary pg_waldump text alone omits necessary metadata and must
not be used to invent it. Later compaction may move free bytes beyond the
original hole. Assembled WAL-record decoding and CRC32C validation are implemented in
`wal.py`; WAL page/continuation framing and retained pre-restart WAL capture
belong to the integration binding; no production provenance is claimed.
Every crash run fails without complete WAL evidence even if snapshots compare
equal. `verdict` also requires separate raw-L and physical-probe success for
both twins. LSN age remains diagnostic only (no pass/fail threshold).

## Production binding (META042 C5b)

C5b activates the production twin obligation: `binding.py` is driven by the Rust twin run
`twin_catalog_oracle_at_production_cadence` in `tests/residual.rs` (registered with `postgres-residual`, Long,
5400 s). Two clones of one bootstrapped template run identical maintenance at production cadence with an injected
relay clock and one identical injected failure; only B serves traffic (gated admissions incl. multi-part, fetches,
cursor writes, a control, per-round reconnects, and superuser-aborted admissions between ticks). Between ticks the run
checkpoints both twins, clones `global` and `base`, and the binding judges each sample:

- `facts`: raw L on A before any maintenance; the facts every later raw L binds to;
- `sample` (after every round, failed rounds included, and at retire-all): `oracle.compare` with the live masks
  (none at retire-all), the gap bound from B's gate budget, `init_abi` compiled against the pinned server headers
  after `abi.c` compiles, raw L on both twins, `harness.probe` on B with every canary whose deadline has passed and
  the live positive controls, the absence of every canary from A, and the LSN diagnostic; any failure raises;
- `finish`: the canary events replayed through `Deadlines` (every deadline sampled exactly at event + R_res by a
  passing sample, none pending).

Two decoder corrections found by the binding on real files: `HEAP_XMIN_FROZEN` (0x0300) is a live tuple, not an
aborted one (`pages.py`); the init file's index tuple carries a `HeapTupleData` whose `t_data` (bytes 16-23) is a
process pointer, now excluded (`files.py`; `abi.c` asserts the offsets and `HEAPTUPLESIZE` = 24, and paired
tests show pointer-only differences pass while the adjacent header and payload bytes are compared). The slice is
also canary-scanned, but an eight-byte slice cannot hold a whole canary, so that scan is not sensitivity evidence. The callback skeleton
`TwinHarness.production_bindings()` still raises: the production path is the binding above. No crash case runs in
this binding; C7b/C8 add the twin-crash cases and the sensitivity defects.

## Review mutation regression check

`python3 relay/postgres/tests/oracle/mutation_check.py --output /owned/logs --scratch /owned/build`
runs the ordinary synthetic suite first, then twenty-two one-change mutants in
isolated copies. Output paths must be lane-owned; output is one-shot. An absent
or non-unique patch target, syntax/import failure, or timeout is not counted as
a kill. Per-mutant logs and results.json are retained. No engine, network,
SDK or device work occurs. M3's review says thirteen surviving mutations but
lists eleven grouped rows; this reproduces thirteen concrete variants by
splitting lower/special boundary checks and duplicate/descending WAL IDs.
Round 3 retains those thirteen variants and adds the both-crashed gate plus
eight should-pin variants, for twenty-two total. The exact original twenty-five
scratch mutation edits were not retained; this is our own regression list.
The header-boundary fixtures also normalize only the masked header view at a
mock seam to test the explicit precondition independently of the second,
nonfree-header-difference refusal. Production masks are never widened.

## C5b lifecycle and sampler requirements

The binding must raise on any failed comparison/probe sample. The scheduler
ignores sampler return values, including False; a false return is not refusal.
Propagate sample/finish exceptions and call `Deadlines.finish()` at run end.

A one-twin crash must fail the run explicitly, before invoking the oracle.
`CrashState` represents the planned both-twins-crashed case, not independent
crash flags for A and B. `both_crashed=False` cannot distinguish a healthy run
from a one-twin crash. Neither strict byte equality nor verdict's WAL gate
replaces the binding's explicit one-twin lifecycle refusal.

## C7b: sensitivity self-tests, post-block snapshots, crash provenance (META042 C7b)

`tests/oracle_defects.rs` (Long, `postgres-oracle-defects`) runs the design's injected defects 1–8 and 10–15 against
the production mechanism, each on a fresh twin pair, and requires the oracle to refuse **at the stated check**
(design 5.2 table). A sample manifest may carry `expect` (`fail`/`ok` check names, `differences` patterns over
`name|path|detail`): the binding then succeeds only when every named check failed as stated, so a missed defect fails
the test. Check names: `comparison`, `raw_l_a`, `raw_l_b`, `physical_a`, `physical_b`, `crash_gate`. Defect
switches live in `src/defect.rs` (`test-hooks` builds only; production has a constant `false`); defects that are
traffic or harness actions (2's storage change, 3, 4, 6, 10, 13–15) need none.

Post-block snapshot mode (design 5.2 item 3) is bound in the production twin run: every fourth round both twins copy
pg_class right after the round's first move block, under the next block's exclusive hold (`burn.after`, after the
move block's catalog VACUUM and tripwire, before the next backend check). `binding.py post` runs raw L on both copies
and the pg_class comparison with the live masks.

Crash provenance: `wal_capture.c` is a read-only frontend over the pinned PG18 XLogReader (the pg_waldump/recovery
reader), compiled by `crashcap.build_capture` against the gate cache's pinned headers, `xlogreader.c` and
libpgcommon/libpgport. On a stopped twin's retained copy it requires `pg_controldata` state `in production` (a crash;
a clean shutdown or a running cluster is refused), starts at the checkpoint REDO record exactly, reads to the end of
valid WAL as recovery does, and must reach the flushed position observed just before the stop. Where the decoded
WAL ends is PostgreSQL's decision, not the harness's (round 4): the copy must be byte-equal to the stopped source's
`pg_wal`; the pinned `pg_waldump` over the copy must decode the same records and the same last record; and after
`cluster.py restart`, `binding.py recovery` (helper mode `--continuation`) requires the restarted twin's first new
record at exactly the decoded end with `xl_prev` = the last record (xlog.c 6059-6060), and that record must be
recovery's own end-of-recovery checkpoint (a shutdown checkpoint whose REDO is itself), so it was written by the
recovery, not replayed by it. When PostgreSQL's reader aborted the last record for a piece never flushed (the WAL
writer flushes whole pages; `missing_contrecord`, at or after the observed flush position), recovery's
`XLOG_OVERWRITE_CONTRECORD` of exactly that record at the missing page must come first. It writes the `recovery.json`
that evidence requires beside each capture. It emits image
metadata (record LSN, relation, fork, block, apply flag, hole offset/length, bimg_info) and the first LSN of each
positioned block (from C5b's forced XIDs). A crash claim without both complete captures refuses (`crash_gate`) and
classifies nothing (defect 14). The LSN diagnostic (design 5.2 item 7) now covers every catalog relation of B:
pages older than the previous sample with relation, fork and age; it never decides a verdict.

### C7b API (C8 reuses it; keep stable; round 4)

Rust (`tests/support/`, include with `#[path]` like `tests/oracle_defects.rs`):
- `twin_pair::Pair`: `new(name)`, `startup()`, `inject(k)`, `abort(retention, label)`, `admit(route, n, marker)`,
  `tick()` (outcomes and positions must agree), `tick_tolerant()`, `rounds_to(k, load)`, `rounds_any(k, load)`
  (returns the refused rounds and their fixed step labels), `sample(label, expect, extra)`, `retire_all(expect)`,
  `both(sql)`, `b_transaction()` (count a B transaction outside the serving gate), `reconnect()`,
  `restart_processes()` (startups through the mark hook; resets the harness XID count), `attribution(on)`.
- **`Pair::crash_chain(&[(point, CrashOp)])`**: a chain of crashes, the steps after the first `CrashOp::Recovery`
  (each arms its point before the post-crash startup runs); each step captures, binds recovery and records its
  generation; after the last step the recovery must complete.
- **`Pair::crash_both(point)`** and **`Pair::crash_both_with(point, CrashOp::{Tick, TickInPlace, Startup})`**: both
  twins crash at `point` during that operation (`-m immediate` from the crash hook, A then B); both pre-restart
  captures are bound to the pair, the endpoints, the point, the generation and the cut; both engines restart
  through `cluster.py restart` and new maintenance processes start (R1a-R5). Each crash adds a generation to the
  run's crash claim, which **every later sample of the pair carries automatically, retire-all included**. Enable
  `attribution(true)` before the rounds a crash's REDO may reach back to: maintenance's attribution marks
  (`crash::set_mark_hook`; block start/end keyed by attempt and position, data freezes) partition each capture, and
  an interrupted block owns its own range. The interrupted block is bound **at the crash hook itself**
  (`crash::active_block()`, set at `block.start` and cleared at `block.end`); it counts for `interrupted_block` only
  when its start lies before the decoded end.
- `twin::Run::{sample_with, post_block, capture, verify_recovery, record_crash, claim}`, `twin::{arm_crash, arm_marks,
  post_block_capture, arm_post_block, Endpoint, Armed, PostBlock, Generation, MarkRec, catalog_at}`. The sample
  ledger records the binding's own top-level boolean `pass` (a nested `pass` never counts), never its exit status. A sample's `gap` is evaluated after B's
  checkpoint and copy.

Python (`tests/oracle/`): `crashcap.{capture, recovery, evidence, ranges, interrupted_block, planted,
CrashRefused}`; `binding.py capture|recovery|sample|post`. Sample manifests carry `pair`, `endpoints` and `crash_generation`; a crashed pair's sample
without its claim, a claim of a pair that never crashed, or a claim bound to another pair, endpoint, point,
generation or cut refuses (`crash_gate`). Expectations: `fail`/`ok` (a check that did not apply never satisfies
either), `differences`, `physical_hits` (the exact probe hits), `plants`, `interrupted_block`. Requested `plants`
and `plants_init` bind on their outcome. The capture refuses a control-file CRC warning, a running source, a missing
interior segment, any I/O error, a copy that differs from the stopped source, or disagreement with `pg_waldump`;
evidence refuses a capture without its matching recovery binding. Planted cases are judged on their exact relation/fork/block, each after a clean unplanted control:
defect 13 (an occupied byte, zero on the side with an applicable image), defect 15 (free-space zero fill without any
image), R4-S1 (the control classifies; a non-applicable or zero-hole image refuses).

`gates/tiers.toml` key `trigger_workspace = false` (C7b SOL-07): a Long obligation then triggers only on its `paths`
and the defining machinery; its `workspace` still names the Cargo directory.
