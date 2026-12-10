# PostgreSQL PROTO adapter

Local development accounts only. No full §14/S0/S1, real-user, deployment or
backup/restore claim. The frozen U4 edge owns TLS LOGIN and session/device/IP
state. The serving process's memory-only rate ledger charges login attempts at
the edge and established-route sends inside `SUBMIT`'s serialized admission;
request limits are not enforced yet ([service policy](../../docs/relay-service-policy.md)).
PostgreSQL holds no rate state. Its typed Admission carries the authenticated device to
PostgreSQL for authorization. Custody and replay omit the device. PostgreSQL receives only
I2/I4/I5/I6/I10 subset fields. No private key,
proof, exporter, request id, session or address enters a parameter or SQL text.

## Run and maintain

Provision `python3 relay/postgres/build.py` with `SIGRELAY_GATE_CACHE` under the
operator's output folder. This builds unmodified PostgreSQL 18.6 from the
SHA256-verified official source, using the A0 `--without-icu --without-readline
--without-zlib` route; never Homebrew or a global service. Cold provisioning is
separate from warm gate timings. The engine key includes the pinned source, build
script digest, non-location configure flags, and host toolchain. Set
`SIGRELAY_PG_ENGINE` to the same trusted, fixed absolute cache root in all
sharing lanes. Provisioning publishes each completed shared engine read-only;
the binaries keep their configured install location. Without the variable, the
keyed engine lives under the gate cache's `postgres/engines`. Build logs,
evidence, build scratch space, templates, and cluster data use the lane cache.

If an existing engine fails validation, quiesce all users of that key before
retiring it. For a shared engine use the workspace lane tool's
`cache-retire postgres KEY`. For a private engine, move the affected
`postgres/engines/KEY` directory aside and rerun provisioning.

Direct fixture launches use an exec-style Python interpreter so the fixture
process remains the launcher's parent. A wrapper that exits before its owning
session must pass that session's live ancestor PID to `cluster.py start PID`.

Tests create private disposable clusters on 127.0.0.1 TCP with all TCP authentication rejected and Unix peer service access;
there is no stored role password verifier. Core dumps are disabled. macOS swap
must use the host's encrypted ephemeral-key swap facility; this test-only host
has the A4 full-disk/snapshot exemption, never a real-user exemption.

A host creates Store, initializes a *fresh* database/namespace once, provisions
static development fixtures, then runs Maintenance.startup before serving.
Open each serving or control connection with Maintenance.connect (it connects and
attaches under the serving gate) and tick on a dedicated maintenance Store at least
every minute even while idle. Errors revoke the
shared permit. The round deadline (META042 C5a, accepted design 2.1) replaces the FULL timers: serving is permitted
only until the anchor's cut (the last successful round's start, on the elapsed clock and in this process) plus
45 minutes; a tick between rounds never extends it, only the next successful round's final transaction does.
Startup checks engine/settings/schema and persistent orphans and runs a round before issuing a permit. Do not drop/reset a database to repair a failed startup.
Maintenance and serving use separate peer-authenticated roles; see grants below.

Serving gate (META042 C3). Every SQL-bearing serving, control and attached admin
call, connect included, runs under an in-process read guard; writes first take XID
permits of the current gap (one per admission, cursor and control transaction,
none for reads). An unchanged CURSOR still takes its permit but skips the row
update. A new gate's first gap is unlimited. Maintenance's XID alignment sets
a bounded startup gap and the budget of each later gap. Each maintenance statement group
(the sweep and every round block) is one exclusive block: new entrants wait
at most 5 s (B_wait) and then get the retryable Disconnected; in-flight guards get
2 s (B_drain), then serving backends with an open transaction are cancelled and,
1 s later, terminated; otherwise the block is abandoned. Under the hold, a fixed
helper sample must show every other relay session idle with no XID or xmin. The
gate starts closed, opens only when startup succeeds, and closes at once when any
relay session observes a lost server connection (operations, schema checks, connect,
attach, retirement and its observer, ticks) or a restart is seen at connect or at a
block; a later tick does not reopen it, only startup does. A Store that observed its
loss is retired: further calls refuse without SQL and without a second report, so a
backend the drain terminated stays an expected loss. Maintenance.attach only
re-checks a Store that Maintenance.connect created; initialize refuses an attached
Store before any SQL.

Custody lives in the permanent slot pool (META-042 C4b, catalog design 3.3, 3.10). An admission at relay time
`T` with retention `r` (a value of the retention menu; provisioning rejects any other) targets window
`floor((T + r) / 10 min)` of its class; the window's slot comes from the in-memory map, which maintenance changes
only under the exclusive gate after its commit. A window without a slot is a fixed retryable refusal. An envelope
is stored as 1 to 3 parts of at most 8,000 bytes in that slot, all in the admission transaction. Before any
statement that can assign an XID, lock a row or extend a relation, the attempt reserves its physical charge on the
slot's atomic counter against `S_max - S_fix - R` (128 MiB - 1 MiB - 312 KiB; `R` reserves every fork page, a
move copy's allowance and canonicalization's transient pages, decisions CAPMOVE-D1/D2 and round 3); a refusal rolls
back an XID-less transaction. A charge is never refunded and the counter never falls: it is a charge sum, raised to
the measured allocation after every maintenance block, carried by a move, and started at startup from the larger of
the allocation and the live rows' charges. A slot whose live charges exceed the bound, or a slot or dirty FREE head
whose allocation exceeds `S_max - R`, is the capacity operator state, as is a slot whose canonicalization failed 50
times in a row (each retry can retain a dead sentinel until a VACUUM succeeds). An allocation above counter plus `S_fix` is
the fixed alarm that blocks the slot. A per-queue
in-memory slot index, widened before COMMIT and rebuilt from storage at startup, drives FETCH. Two relay-time
samples bracket the statement snapshot of authorization and the queue head. The maintenance read guard pins
the custody layout, and later admissions only append above that head. Each selection attempt visits candidate
slots once in batches of at most 64 slots, obeying the configured slot lock cap.
The merge stops when it has proved the ordered prefix and its lookahead, or exhausted the candidates. It validates
complete messages and tightens every probed entry. The merged I6/I7 page applies the wire count and byte caps.
The selected messages and releases, including lookahead, are checked against the second clock sample. If any
expired in the interval, FETCH and SUBSCRIBE select again at the second sample and recheck the authorized floor
and head. The second selection is exact at that sample if both are unchanged. Serving writes must advance the
head for any change to the queue's eligible contents. Retention stamps are immutable during serving and the
maintenance read guard prevents deletion. HIGH_WATER uses the earliest counted expiry for the same check, and
its recount also requires unchanged cursor and head pairs. Three unstable attempts end the connection without
a status. All these reads use zero XID permits and can proceed while an admission is uncommitted.
Wire bytes are unchanged. Reads stop at each exact item expiry. Acknowledgement changes only I10 cursors; it does
not delete custody. A round (META042 C5a, catalog design 3.3) is due 30 minutes after the anchor's cut, after a
failed attempt (every tick), at startup, and on an alarmed tick. It runs the fixed work list: in-flight completions
(a mutable-rebuild marker resume, RETIRING slots, a dirty FREE head); the phase-marker rebuild of the mutable tables
devices, directions, entitlements, replay and bootstrap_releases (guarded TRUNCATE of the holding table, copy, guarded TRUNCATE of the
table, copy back, guarded TRUNCATE of the holding table, each phase committing its durable marker; serving stays
closed while the marker is at phases 1-3); expiry canonicalization of every slot whose window has ended (delete
with a sentinel, guarded REINDEX, truncating VACUUM, exact FREE post-check, map update; design 3.7); frontier moves
of every window the anchor's cut through the round's cut could have touched (visible rows only, into the FREE head,
then canonicalization of the old slot); the map pair with the windows due within the next 55 minutes; free
freezes; data-slot freezes outside the gate; a catalog quiesce; WAL retirement, the MultiXact/subtransaction
inventory and a raw heap-row page check; the record pair; and the final record transaction, which evaluates the
miss once at `E_verify` and advances the anchor. Every versioning block ends with a `pg_class` VACUUM, also on its
failure path (a failed epilogue keeps serving closed until a later block runs it), and an online tripwire. A broken
layout invariant is an operator state. The mutable tables are never vacuumed: their in-place statistics stay the
exact after-TRUNCATE values the guarded TRUNCATE requires, so an operator ANALYZE makes the next round refuse.
The sweep expires replay rows and ended BOOTSTRAP releases in one transaction. Each release row holds both
queue markers and the signed item through its inclusive I7 deadline. A NULL deadline keeps the row live.
Every tick switches WAL. Each mutable relation has a 128MiB capacity alarm.
Any error alarms by revoking service; schema/capacity alarms still run the round's cleanup, but the anchor does not
advance. A host must
surface that fixed configuration/fatal status without logging SQL parameters.
A future early custody delete/update must canonicalize the affected slot and repeat
the residual gate; this adapter exposes no such operation.

All columns receive target 0. Every relay relation (slots, mutable, holding and pair tables) is PLAIN at CREATE
with no TOAST and fixed padded reloptions; nothing is partitioned (META-042 design 3.9, final inventory from
C4b). Serving's slot privileges are stored at each slot's CREATE through default privileges that bootstrap
revokes again. Assertions run at startup, attach and each cycle. No expression indexes, extended statistics,
relay values in DDL/defaults/comments, NOTIFY payloads, archive/replica/slots,
prepared transactions, commit timestamps or external tablespaces.

Subscriptions use the existing U4 edge Events integration and authoritative
FETCH after every wake. Store.events() supplies a latched per-connection wake
source. FETCH authorizes before binding it in memory to a queue and takes a fresh
selection snapshot after binding. FETCH reuses the binding for the same queue and device.
Admission wakes follow fresh commits to that queue. Disconnected subscriptions are
pruned; no durable queue notification history is kept. Uniform maintenance
ticks and bounded periodic liveness recover missed signals.
No engine NOTIFY carries identifiers or envelopes. The native TLS conformance fixture uses this production wake bridge; it is
not a client protocol polling interval.

## Template-free bootstrap and operator recovery

Setup drops both `template0` and `template1`; the supported database set is exactly
`postgres`. This is a specialised, disposable single-database prototype. Removing
templates cannot readily be reversed to a pristine `template0` in a populated
cluster. Cloning `postgres` would also clone relay data and catalogs.

The recovery route is a fresh `initdb` followed by a controlled logical restore or
migration of `postgres`, then the same template drop. This route is not automated
or qualified here. In-place `pg_upgrade` is unavailable because it connects to
`template1` in both clusters. Upgrades require a new-version `initdb`, logical
restore, then template deletion; restores that need templates run before deletion.
Never recreate templates from the live relay database to bypass an inventory alarm.

Bootstrap grants maintenance `pg_signal_backend` and `pg_stat_file(text)`, retains
`pg_maintain`/`pg_checkpoint` and existing file/WAL grants, and sets
`temp_file_limit=0`. The bootstrap-superuser-owned backend-horizon helper exposes
only the fixed role/pid/state/transaction-presence/XID projection, clears its
statistics snapshot, revokes PUBLIC, and rejects unavailable state. It grants no
query-text visibility. Maintenance is a real peer login, never session authorization.

`initialize` (META-042 C4a, construction (a) of the catalog design) creates three
fixed domains, the permanent pool of `P` standalone slot tables `custody_s<i>`
(8,040 plus a last-page fill; `P >= P_min` is asserted at startup), their padded
primary keys, then the mutable, holding (`relay_maint.h_*`) and generation-pair
tables (`round_a/b`, `map_a/b`). It freezes every
slot, truncates every other pool table once, vacuums the catalogs, and records the
`pg_class` heap-row page facts from raw pages through the bootstrap-superuser
helper `relay_heap_row_pages()` (header fields and line pointers only, never tuple
bytes). Bootstrap refuses unless layout invariant L holds; it runs in several
transactions, so a failed bootstrap is never resumed (fresh `initdb`).
Startup's read-only R1a checks pair authority, the record and map, the pool
inventory, and every part of L (binding from C4b); it then validates every FREE slot's exact canonical state,
rebuilds the per-queue index and re-anchors the slot counters before serving opens. A database from a C4a build
fails R1 (its legacy custody is not in the final inventory); the route is a fresh `initialize`. Asserted
settings add `autovacuum=off`, the freeze and failsafe ages, no logical-replication
workers, an unreachable analyze threshold and `max_locks_per_transaction=512`.
Initialization never repairs an existing namespace. R1 rejects unsupported databases, isolation, roles,
helpers, unlogged relations and engine features; checks MultiXact counters after
a checkpoint and active subtransaction state. Closed-schema checks reject hidden
write paths. Persistent deadline execution, serving gates and the replacement
maintenance mechanism await the later chunks. No staging schema is created. The
token test bans FULL and CLUSTER without exception (C5a) and allows only the
bootstrap TRUNCATE and the guarded TRUNCATE/REINDEX literals. The guarantee is at runtime, as an allowlist (C4a round 7): the adapter holds
its connection only in `sql::Db`/`sql::Tx` (private fields), and only reviewed
statement texts execute. A `&str` runs only if it equals an entry of the
compile-time registry (`src/sql/registry.rs`) exactly; a
builder's `sql::Sql` (private constructor: fixed template plus validated parts)
runs by provenance; the exceptions (bootstrap TRUNCATE, bootstrap roles.sql, the
guarded TRUNCATE of the fourteen mutable, holding and pair tables, the guarded REINDEX
of one slot) run only with their markers. Anything else,
including dynamic text, is refused before it is sent. The SQL lexer is a
test-time gate over the registry, the exceptions and the rendered builder
templates: no banned operation, wrapper, procedural code, unreviewed setting
change (only `work_mem`), quoted option, Unicode
escape or backslash string. `standard_conforming_strings`, `backslash_quote`
and `client_encoding` are asserted on every connect. The source token scan is
defense in depth.

## Gates and limits

Fast/Full cover the entire frozen shared suite against independent SQL
connections and U4's separate TLS/native streaming suite against this engine.
The current main base includes U4's relogin-corrected generation-change case.
The full shared suite now runs through the real TLS/native fixture as well as
the SQL seam. The full-suite TLS fixture uses a 100 ms liveness interval to
exercise heartbeat cases promptly; the isolation case retains the production
30-second interval and production queue-scoped event source. Engine timers and
maintenance deadlines are unchanged. The pre-authenticated SQL fixture permanently invalidates an old
session on a generation mismatch and replaces it only through its login hook.
Other unsupported §14 operations and LIVE_STREAM remain rejected by U4.

`postgres-residual` is a **mandatory Long obligation**, selected with
`scripts/check --long --only postgres-residual`. It is bound to version,
configuration, schema, lockfile, scanner and edge/interface changes by tiers.toml.
The real-time run uses injected short application lifetimes, real engine timing,
concurrent load, crash after deletion while admissions/cursor writes are active
and an uncommitted canary-bearing transaction remains open after the latest
checkpoint, retained neighboring rows, TOAST,
superseded/end-of-row fields, actual sort spill and clean shutdown stats.
Canaries remain in memory. Scanner source derives from A0 r4 raw/hex/base64
phases, fragment windows and WAL-page deframing. Schema PLAIN (no TOAST) and WAL
compression off prohibit compressed relay copies; unknown/unreadable paths fail.
The gate also records an upper WAL LSN for canary transactions and requires
all earlier WAL segments (including their commit records) to retire within R_res;
commit timestamp tracking is asserted off. This does not qualify xmin/xmax or
pg_xact status storage under V2-META-042: that engine-level disposition remains
with the manager. From C4b custody issues no DDL (fixed slots, catalog design 3.1); the catalog-timing
residuals of the pool are the twin oracle's (C7, from C5b), not a canary's. C4b adds two coverage checks: at least
one expiry canonicalization completes under the continued load (a labelled 2 s test retention class, relay time
advanced 10 minutes per tick), and the per-round raw layout check runs. C5a replaces the rewrite-cycle assertion
with the pool-maintenance cadence (design 6.3; labelled round period 30 s and permit 10 min): every mutable
table's phase-marker rebuild completes within the round bound, also across the restart; the map and record pairs
are rebuilt every round; at least one frontier move and one expiry canonicalization happen under the continued
load, and at least one final transaction in the quiet phase.
No pass proves media block erasure. Scans are non-atomic and partial-fragment
checks are not exhaustive reconstruction of every possible fragmentation.

**Crash during rewrite remains excluded from qualification.** PostgreSQL can
leave persistent unreferenced copies. Every startup and cycle checks relation
files against catalog relfilenodes, including mapped global relations; two
checkpoints separate persistent orphans from pending unlinks. A detected orphan
revokes service. Keep the cluster stopped, preserve sanitized counts only, and
return to the operator/manager for a tested rebuild remedy. Only the verified offline recovery below may remove data-free crash-create files. Before any real user: owner decision and tested remediation with
crash-phase coverage are mandatory. The synthetic orphan test removes only the
file it created, not any PostgreSQL-created file.

## Dependencies

`postgres =0.19.12` (rust-postgres project, MIT/Apache-2.0,
https://github.com/sfackler/rust-postgres) supplies supported typed prepared
parameters and Unix peer connections. Cargo.lock binds its complete graph;
no client SDK reaches core. `postgresql-18.6.tar.bz2` comes from
https://ftp.postgresql.org/pub/source/v18.6/ with pinned SHA256
555610c24d53e4316da5b7d3fc25c279d96856d5e0e23ee308c328c5fa881d9f
and the PostgreSQL licence (source COPYRIGHT); source is unmodified. Binaries
stay in the gate cache and are not shipped. Publication still needs the
repository's third-party-notice gate. Test-only base64/memchr are MIT/Apache-2.0,
respectively encoding checks and byte search. TLS/native/crypto
fixtures reuse the already-reviewed U4 dependencies and generated test identity.

The lockfile retains both syn 2 and 3 for existing zeroize and upstream SQL/WASM
procedural macros. deny.toml has exact-version exceptions for syn 2 and the
existing Windows/WASI ABI generations, expiring 2026-12-08; no broad ban or
licence policy is relaxed. These require manager review with this unit.

U6 suppresses checkpoint progress and ordinary server diagnostic lines
(log_checkpoints=off, log_min_messages=fatal) to meet V2-META-030. These diagnostic
settings are stricter than the synthetic A0 fixture; all residue-relevant
qualified settings stay exact. U6's own residual gate uses this final config.

Client-side log macros, including bound-parameter formatting in tokio-postgres,
are compiled out with log's max_level_off/release_max_level_off features; Store
also drops notices. An active-logger test and a normal-graph reverse-dependency
guard prevent an unnoticed logging-backend addition. log 0.4.35 is already in the
locked upstream graph (rust-lang/log, MIT/Apache-2.0); this adds only feature flags.

## Hardening and host control wake integration

The local cluster bootstrap now creates `relay_maintenance` and `relay_serving`
with an explicit peer map. Maintenance owns the schema and has pg_maintain,
pg_checkpoint, and EXECUTE on pg_switch_wal and pg_ls_dir. Serving can read all five mutable tables,
update direction counters and enrollment cursors, and insert and delete replay records. Its access to
bootstrap_releases is SELECT only. The holding copy and both release indexes are maintained with the other
pool relations. Serving also has SELECT and INSERT on every slot (stored at the slot's CREATE), plus one fixed
maintenance-owned SECURITY DEFINER helper: a Boolean schema check. It accepts no SQL or filesystem paths, fixes
search_path to pg_catalog and revokes PUBLIC execution. A bootstrap-owned Boolean password check and fixed
preload-setting reader avoid granting serving access to private system catalogs.
Connect the host's serving Stores as `relay_serving`, initialization/ticks as
`relay_maintenance`; do not use the bootstrap operator as a serving identity.

Host control hooks: connect a maintenance-role Store through the same Maintenance
as serving connections, then call `Store::generation_changed(device, generation)` or
`Store::device_removed(device)` after host authorization/certificate checks.
Removal deletes the device and all its cursors/entitlements (I2/I10) in one
transaction; custody and replay retain their independent I6 lifetimes. Repeating
removal of an absent device succeeds and wakes again. Generation SQL refuses
backward changes; the same generation is safe to retry. These commit the mutation
under the admission advisory lock, then notify existing
subscriptions. The host owns generation validation and session/login policy; these
hooks are not client enrollment APIs. Errors must be surfaced as fixed status,
without logging arguments. Do not mutate control state with separate SQL followed
by notification: that loses admission ordering. relay/measure attaches a dedicated maintenance-role control Store to the same
Maintenance as serving Stores. Its trusted fixture control pipe selects a verified
public record by index and calls these hooks; replies are fixed applied/refused
status. A `refused` reply can mean uncertain: the control may commit after the
reply timeout, or its wake may fail after commit; it does not prove no mutation.
The host refuses generations at or below its last successfully applied value.
The child has a shared budget of eight commands across expiry and device controls.
The expiry emptiness probe uses the maintenance-role control Store, not a serving
Store; it runs the same FETCH SQL with at least the serving role's read access.
Failed/uncertain controls remain the caller's responsibility to retain and
retry before reopening service. Controls are process-local; there is no new listener.
The local connection cap is 17: twelve fixture transports, separate tick/control
Stores, and three PostgreSQL superuser-reserved slots.

Use a control connection separate from the maintenance tick connection, which runs
the round's blocks. While maintenance is unhealthy (including an expired
permit), a control fails before mutation. The host must retain pending controls
and apply them after maintenance recovery, before reopening service. Existing
attached Stores share the renewed permit and need no re-attach. An error before
commit leaves the transaction unapplied; a commit error can have an uncertain
outcome, and a notification error follows a committed mutation. Treat any hook
error as possibly committed and retry: same-generation updates and removal are
idempotent. A backward generation or unknown-device generation stays refused.

All Stores must share the same in-process Maintenance permit hub;
cross-process control is unsupported here and would need a separately reviewed
value-free listener or bounded polling design.

Every wake is the same value-free Event; identifiers and values never enter its
payload or engine NOTIFY. Authorized FETCH binds queue and device in memory.
Controls route only to the affected device, since waking foreign streams would
emit empty pages and leak timing through the frozen edge. Appends remain
queue-scoped; maintenance remains uniform cadence. TLS tests use a 30-second
heartbeat and a 3-second delivery/refusal bound for appends, generation changes
and removal, with foreign admission/control negative checks.

Startup, attach and every maintenance cycle assert serving lacks TEMPORARY on
the current database and has no role memberships, including non-inherited roles
it could SET ROLE into. Initialization refuses if its TEMP revoke had no effect
(e.g. maintenance is not database owner). The database owner must revoke TEMP
from PUBLIC and relay_serving before service can start; no automatic reset occurs.

The lifecycle restart path checks recovered catalogs before releasing the cluster.
Verified entirely zero orphan files and exact empty PostgreSQL 18.6 B-tree
metapages may be removed only while the cluster is stopped. The whole candidate set is validated first; any unknown nonzero page, symlink,
unexpected path or concurrent change refuses recovery. The metapage recognizer
requires no root, no additional pages, and exact zero padding/unused space.
All other nonzero files still require operator investigation.

### Local role isolation limit

Both relay roles and the bootstrap superuser map to one OS user in this local
adapter. The split guards against serving-code mistakes, not a compromised relay
process: that process can reconnect as maintenance or the bootstrap superuser.
A production host needs a separate OS account for serving, mapped only to
relay_serving and denied bootstrap superuser peer admission. Bootstrap peer access
is retained here for fixture provisioning and pre-release crash-recovery catalog
inspection while the server is running; verified orphan-file removal then runs
with the cluster stopped. Removing bootstrap peer access requires a separate
privileged lifecycle path.

### Next schema revision

`devices.enabled` is retained for existing schema compatibility. Initialization
creates a fresh namespace only; there is no forward schema migration mechanism.
The next versioned revision must migrate existing tables, drop this column, update
positional device inserts and authorization/fixture queries, and verify old-state
loading plus schema assertions and the residual Long gate. Removal already deletes
the device row; the retained flag is not a device-removal API.
