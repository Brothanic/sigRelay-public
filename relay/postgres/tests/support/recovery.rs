//! META042 C6 engine cases (catalog design 3.6, 3.8; 6.2's C6 obligation): P0's six crash points (`p0/p0.py`
//! `crash-<point>`), each a real engine crash (`pg_ctl stop -m immediate` from a labelled crash hook while maintenance is
//! inside the block) plus the relay process ending, then the supervisor's `cluster.py restart` (R0, R3/R4) and a new
//! maintenance process's startup (R1a, R1b, R2 completions, R5). A second crash during recovery re-enters from R0. The
//! lost-session and new-server cases fail closed until a new startup (ambiguous outcomes). R1b's miss write runs
//! before any burn.
//!
//! Each crash case asserts: the cluster's recovery removed only empty-class remnants and found zero afterwards; pair
//! authority holds with the anchor unchanged until R5; `missed` unchanged (no deadline passed); the marker resumed
//! exactly; L holds (R1a binding); serving was closed from the crash until R5 succeeded, including at every
//! recovery point, and never saw a mutable table other than its content before the crash (except replay rows that
//! had expired by the recovery attempt's cut: a marker resume's phase 4 copies only rows with `expires ≥ n`, M3-D2,
//! and serving never reads an expired row); every admitted message is
//! still readable; the next round succeeds. The twin oracle on crashed twins is C7b/C8's (Long).
#[path = "release_recovery.rs"]
mod releases;
#[path = "startup_regressions.rs"]
mod startup_regressions;

use super::custody::{fetch, id, DAY, H, T0, W};
use super::*;
use sigrelay_relay_postgres::crash::{self, Act};
use sigrelay_relay_postgres::custody::Config;
use sigrelay_relay_postgres::gate::Gate;
use std::cell::Cell;
use std::rc::Rc;

/// The durable record and pair state, read by SQL: (gen, seq, missed, marker table, marker phase, round rows a+b
/// non-empty tables, map non-empty tables).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Durable {
    gen: i64,
    seq: i64,
    missed: i64,
    marker: (i16, i16),
    round_tables: i64,
    map_tables: i64,
    retiring: i64,
}

fn durable(h: &H) -> Durable {
    let r = h
        .c
        .sql("postgres")
        .query_one(
            "WITH r AS (SELECT gen, seq, missed, mrb_table, mrb_phase FROM relay_maint.round_a UNION ALL \
             SELECT gen, seq, missed, mrb_table, mrb_phase FROM relay_maint.round_b), \
             top AS (SELECT * FROM r ORDER BY gen DESC LIMIT 1), \
             m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) \
             SELECT top.gen, top.seq, top.missed, top.mrb_table, top.mrb_phase, \
             (SELECT count(*) FILTER (WHERE n > 0) FROM (SELECT count(*) n FROM relay_maint.round_a UNION ALL SELECT count(*) FROM relay_maint.round_b) x), \
             (SELECT count(*) FILTER (WHERE n > 0) FROM (SELECT count(*) n FROM relay_maint.map_a UNION ALL SELECT count(*) FROM relay_maint.map_b) y), \
             (SELECT count(*) FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 2) FROM top",
            &[],
        )
        .unwrap();
    Durable {
        gen: r.get(0),
        seq: r.get(1),
        missed: r.get(2),
        marker: (r.get(3), r.get(4)),
        round_tables: r.get(5),
        map_tables: r.get(6),
        retiring: r.get(7),
    }
}

/// The latest durable reservation and PostgreSQL's observed next XID.
fn reservation_state(h: &H) -> (u64, u64) {
    let row = h.c.sql("postgres").query_one(
        "SELECT att_end, pg_snapshot_xmax(pg_current_snapshot())::text::int8 FROM \
         (SELECT gen, att_end FROM relay_maint.round_a UNION ALL SELECT gen, att_end FROM relay_maint.round_b) r \
         ORDER BY gen DESC LIMIT 1",
        &[],
    ).unwrap();
    let read = |i| u64::try_from(row.get::<_, i64>(i)).unwrap();
    (read(0usize), read(1usize))
}

/// Design 5.3: the first block recovery ran (its timings from index `from` on) starts at the durable reservation,
/// however far the interrupted burn got.
fn assert_recovery_positions(h: &H, end: u64, from: usize) {
    use sigrelay_relay_postgres::round::xid::MARGIN;
    let timings = h.m.block_timings();
    let first = timings[from..]
        .iter()
        .find(|t| t.index == 0)
        .expect("recovery ran a positioned block");
    assert_eq!(
        first.target,
        end + MARGIN,
        "recovery starts from the durable reservation"
    );
}

/// C8-OPUS-02, mid-Tv after its truncation record. In PostgreSQL 18.6 `heap_vacuum_rel` writes the index statistics,
/// then `lazy_truncate_heap` takes the slot's ACCESS EXCLUSIVE lock conditionally (retried every 50 ms for 5 s) and
/// runs `RelationTruncate` (XLOG_SMGR_TRUNCATE inserted and flushed, then `smgrtruncate`, in one critical section),
/// and only then `vac_update_relstats` opens pg_class ROW EXCLUSIVE to write the heap row in place (vacuumlazy.c,
/// storage.c, vacuum.c). Foreign test-only superuser sessions hold the slot ACCESS SHARE until the truncation retries,
/// take pg_class SHARE and release the slot: Tv then truncates and waits with its statistics unwritten. Only
/// relation locks are used: no XID, row lock or catalog version (`xmax` on a slot row would break L, 3.1).
struct StatsHold {
    lock: postgres::Client,
    slot: Option<postgres::Client>,
    at: Truncation,
}

/// The held slot: its relation, file and heap statistics from before Tv's VACUUM.
#[derive(Clone)]
struct Truncation {
    slot: i32,
    relid: i64,
    path: String,
    stats: String,
}

const HOLD: &str =
    "BEGIN; SET LOCAL idle_in_transaction_session_timeout=0; SET LOCAL transaction_timeout=0";

impl StatsHold {
    /// Before Tv's VACUUM: hold the RETIRING slot that it is about to vacuum against truncation.
    fn take(mut slot: postgres::Client, lock: postgres::Client) -> Self {
        let id: i32 = slot
            .query_one(RETIRING_SLOT, &[])
            .expect("Tv runs on the one RETIRING slot")
            .get(0);
        let row = slot
            .query_one(
                "SELECT oid::int8, pg_relation_filepath(oid) FROM pg_class WHERE oid = $1::text::regclass",
                &[&format!("relay.custody_s{id}")],
            )
            .unwrap();
        let relid = row.get(0);
        let at = Truncation {
            slot: id,
            relid,
            path: row.get(1),
            stats: heap_stats(&mut slot, relid),
        };
        slot.batch_execute(&format!(
            "{HOLD}; LOCK TABLE relay.custody_s{id} IN ACCESS SHARE MODE"
        ))
        .unwrap();
        StatsHold {
            lock,
            slot: Some(slot),
            at,
        }
    }

    /// Bounded: move the hold from the truncation to the statistics write, check the boundary and return the
    /// waiting backend.
    fn await_truncated(&mut self) -> i32 {
        self.await_truncating();
        self.lock
            .batch_execute(&format!("{HOLD}; LOCK TABLE pg_class IN SHARE MODE"))
            .unwrap();
        let mut slot = self.slot.take().expect("slot held");
        slot.batch_execute("ROLLBACK").unwrap();
        let pid = self.await_vacuum(
            "performing final cleanup",
            "AND a.wait_event_type = 'Lock' AND pg_backend_pid() = ANY (pg_blocking_pids(a.pid))",
        );
        assert_truncated_and_stale(&mut self.lock, &self.at);
        pid
    }

    /// C8-ASTRA-03, mid-Tv before its truncation record: bounded, wait until this slot's VACUUM has cleaned the heap
    /// and retries the truncation lock against the slot hold; the file still has its pages and pg_class is unwritten.
    /// The retry gives up after 5 s (vacuumlazy.c), so callers act at once; a VACUUM that gave up would write the
    /// heap statistics, which `assert_not_truncated` detects.
    fn await_truncating(&mut self) -> i32 {
        let pid = self.await_vacuum("truncating heap", "AND a.wait_event = 'VacuumTruncate'");
        assert_not_truncated(&mut self.lock, &self.at);
        pid
    }

    /// Bounded: after a cancel, wait until backend `pid` has left this slot's VACUUM (its transaction aborted).
    fn await_cancelled(&mut self, pid: i32) {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            self.lock
                .batch_execute("SELECT pg_stat_clear_snapshot()")
                .unwrap();
            let gone: bool = self
                .lock
                .query_one(
                    "SELECT NOT EXISTS (SELECT 1 FROM pg_stat_progress_vacuum WHERE pid = $1 AND relid = $2::int8::oid)",
                    &[&pid, &self.at.relid],
                )
                .unwrap()
                .get(0);
            if gone {
                return;
            }
            assert!(
                std::time::Instant::now() < until,
                "the cancelled VACUUM kept running"
            );
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    /// End both foreign holds.
    fn release(mut self) -> Truncation {
        self.lock.batch_execute("ROLLBACK").unwrap();
        if let Some(mut slot) = self.slot.take() {
            slot.batch_execute("ROLLBACK").unwrap();
        }
        self.at
    }

    fn await_vacuum(&mut self, phase: &str, wait: &str) -> i32 {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            self.lock
                .batch_execute("SELECT pg_stat_clear_snapshot()")
                .unwrap();
            let row = self
                .lock
                .query_opt(
                    &format!(
                        "SELECT a.pid FROM pg_stat_activity a JOIN pg_stat_progress_vacuum p ON p.pid = a.pid \
                         WHERE a.usename = 'relay_maintenance' AND p.relid = $1::int8::oid AND p.phase = $2 {wait}"
                    ),
                    &[&self.at.relid, &phase],
                )
                .unwrap();
            if let Some(row) = row {
                return row.get(0);
            }
            assert!(
                std::time::Instant::now() < until,
                "Tv's VACUUM did not reach {phase}"
            );
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

/// The held slot's file holds no page.
fn assert_truncated(sql: &mut postgres::Client, hold: &Truncation) {
    let size: i64 = sql
        .query_one(
            "SELECT coalesce((pg_stat_file($1, true)).size, -1)",
            &[&hold.path],
        )
        .unwrap()
        .get(0);
    assert_eq!(size, 0, "the slot file was truncated");
}

/// The held slot's file still has its pages and its heap pg_class row the values from before Tv's VACUUM.
fn assert_not_truncated(sql: &mut postgres::Client, hold: &Truncation) {
    let size: i64 = sql
        .query_one(
            "SELECT coalesce((pg_stat_file($1, true)).size, -1)",
            &[&hold.path],
        )
        .unwrap()
        .get(0);
    assert!(size > 0, "the slot file is not yet truncated");
    assert_eq!(
        heap_stats(sql, hold.relid),
        hold.stats,
        "the heap statistics are still the pre-Tv values"
    );
}

/// The FREE head of the authoritative map (lowest FIFO number) and its heap file size in bytes.
fn free_head(h: &H) -> (i32, i64) {
    let mut sql = h.c.sql("postgres");
    let id: i32 = sql.query_one(FREE_HEAD, &[]).unwrap().get(0);
    (id, slot_file_bytes(&mut sql, id))
}

/// A slot index's file size, taking no relation lock (as `slot_file_bytes`).
fn index_file_bytes(sql: &mut postgres::Client, slot: i32) -> i64 {
    sql.query_one(
        "SELECT coalesce((pg_stat_file(pg_relation_filepath($1::text::regclass), true)).size, -1)",
        &[&format!("relay.custody_s{slot}_pkey")],
    )
    .unwrap()
    .get(0)
}

/// A slot's heap file size, taking no relation lock: a move's T1 holds the FREE head ACCESS EXCLUSIVE, and a
/// lock-taking probe would wait for it while that paused transaction ran into its idle timeout. The file grows as
/// soon as an uncommitted insert extends the relation.
fn slot_file_bytes(sql: &mut postgres::Client, slot: i32) -> i64 {
    sql.query_one(
        "SELECT coalesce((pg_stat_file(pg_relation_filepath($1::text::regclass), true)).size, -1)",
        &[&format!("relay.custody_s{slot}")],
    )
    .unwrap()
    .get(0)
}

const FREE_HEAD: &str = "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
     g AS (SELECT max(gen) g FROM m) SELECT id FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 0 \
     ORDER BY fifo LIMIT 1";

/// The in-place fields `vac_update_relstats` writes on the slot's heap pg_class row.
fn heap_stats(sql: &mut postgres::Client, relid: i64) -> String {
    sql.query_one(
        "SELECT format('%s %s %s %s %s', relpages, reltuples, relallvisible, relallfrozen, relfrozenxid) \
         FROM pg_class WHERE oid = $1::int8::oid",
        &[&relid],
    )
    .unwrap()
    .get(0)
}

/// The slot file holds no page while its heap pg_class row still has the values from before Tv's VACUUM.
fn assert_truncated_and_stale(sql: &mut postgres::Client, hold: &Truncation) {
    assert_truncated(sql, hold);
    assert_eq!(
        heap_stats(sql, hold.relid),
        hold.stats,
        "the heap statistics are still the pre-Tv values"
    );
}

/// C8 (AWS 44162067413): libtest prints a failure only in its end summary, which an item watchdog can cut off. A C8
/// case's panic is also written at once to the process's stderr, outside libtest's capture (fixed fixture text).
fn report_failures_early() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let thread = std::thread::current();
            let name = thread.name().unwrap_or("");
            if name.starts_with("recovery::process::") || name.starts_with("recovery::failure::") {
                use std::io::Write;
                let message = info
                    .payload()
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| info.payload().downcast_ref::<&str>().copied())
                    .unwrap_or("non-string panic");
                let place = info
                    .location()
                    .map(|l| format!("{}:{}", l.file(), l.line()))
                    .unwrap_or_default();
                let _ = writeln!(
                    std::io::stderr().lock(),
                    "C8 FAILURE {name}: {message} ({place})"
                );
            }
            previous(info);
        }));
    });
}

/// A recovery succeeded; on failure name maintenance's first failing step (a fixed label, no data).
fn assert_recovered<E: std::fmt::Debug>(h: &H, result: Result<(), E>) {
    if let Err(e) = result {
        panic!("recovery failed at {:?}: {e:?}", h.m.failed_step());
    }
}

/// An order-independent digest of each mutable table's rows.
fn mutable_digest(h: &H) -> Vec<String> {
    let mut sql = h.c.sql("postgres");
    sigrelay_relay_postgres::REWRITE
        .iter()
        .map(|t| {
            sql.query_one(
                &format!("SELECT coalesce(md5(string_agg(x::text, ',' ORDER BY x::text)), '') FROM relay.{t} x"),
                &[],
            )
            .unwrap()
            .get(0)
        })
        .collect()
}

/// C6-SOL-04 (test-only observations, by SQL): the one RETIRING slot of the authoritative map, if any.
fn retiring_slot(h: &H) -> Option<i32> {
    h.c.sql("postgres")
        .query_opt(RETIRING_SLOT, &[])
        .unwrap()
        .map(|r| r.get(0))
}

const RETIRING_SLOT: &str = "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
     g AS (SELECT max(gen) g FROM m) SELECT id FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 2";

/// The FREE slot with the highest FIFO number (the last one Tm released) and that number.
fn last_freed(h: &H) -> (i32, i64) {
    let r = h.c.sql("postgres").query_one(LAST_FREED, &[]).unwrap();
    (r.get(0), r.get(1))
}

const LAST_FREED: &str = "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
     g AS (SELECT max(gen) g FROM m) SELECT id, fifo FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 0 \
     ORDER BY fifo DESC LIMIT 1";

/// Slot `s`'s key: (relfilenode, relpages, reltuples), and its visible heap rows.
fn slot_key(c: &mut postgres::Client, s: i32) -> ((u32, i32, f32), i64) {
    let k = c
        .query_one(
            &format!("SELECT relfilenode::oid::int8, relpages, reltuples FROM pg_class WHERE oid = 'relay.custody_s{s}_pkey'::regclass"),
            &[],
        )
        .unwrap();
    let rows: i64 = c
        .query_one(&format!("SELECT count(*) FROM relay.custody_s{s}"), &[])
        .unwrap()
        .get(0);
    (
        (
            u32::try_from(k.get::<_, i64>(0)).unwrap(),
            k.get(1),
            k.get(2),
        ),
        rows,
    )
}

/// The first canonicalization sequence of a recovery, with `s`'s key and rows observed at each of its points.
type SlotTrace = Rc<std::cell::RefCell<Vec<(&'static str, (u32, i32, f32), i64)>>>;
fn observe_slot(h: &H, s: i32, trace: SlotTrace) -> Box<dyn FnMut(&'static str)> {
    let connect = superuser(&h.c);
    Box::new(move |p| {
        // Not at `canon.in_Tr`: Tr still holds the slot's ACCESS EXCLUSIVE lock there.
        if p.starts_with("canon.")
            && p != "canon.in_Tr"
            && trace
                .borrow()
                .iter()
                .all(|(q, _, _)| *q != "canon.after_Tm")
        {
            let (key, rows) = slot_key(&mut connect(), s);
            trace.borrow_mut().push((p, key, rows));
        }
    })
}

/// The points a crash hook saw, whether it fired, and whether serving was ever open at a point after the crash.
#[derive(Clone, Default)]
struct Watch {
    fired: Rc<Cell<bool>>,
    open_after: Rc<Cell<bool>>,
    seen: Rc<std::cell::RefCell<Vec<&'static str>>>,
}

/// Arm the crash hook: at the first pass of `target` stop the engine with `-m immediate` (the maintenance session is
/// inside its block there, under the exclusive hold, so no serving operation runs until the tick returns and has
/// closed the gate; the caller checks that).
fn arm(h: &H, target: &'static str) -> Watch {
    let w = Watch::default();
    let folder = h.c.folder.to_str().unwrap().to_owned();
    let hook = w.clone();
    crash::set_hook(Some(Box::new(move |p| {
        hook.seen.borrow_mut().push(p);
        if p == target && !hook.fired.get() {
            hook.fired.set(true);
            let o = support::cluster_py_serial(&["stop", &folder, "immediate"]);
            assert!(o.status.success(), "immediate stop failed");
        }
        Act::Go
    })));
    w
}

/// Observe-only hook: every point checks that serving is closed.
fn watch_closed(gate: Arc<Gate>) -> Watch {
    watch_closed_with(gate, Box::new(|_| ()))
}

/// `watch_closed` that also runs a test-only observer at every point (C6-SOL-04: slot-specific observations).
fn watch_closed_with(gate: Arc<Gate>, mut observe: Box<dyn FnMut(&'static str)>) -> Watch {
    let w = Watch::default();
    w.fired.set(true);
    let hook = w.clone();
    crash::set_hook(Some(Box::new(move |p| {
        hook.seen.borrow_mut().push(p);
        if gate.is_open() {
            hook.open_after.set(true);
        }
        observe(p);
        Act::Go
    })));
    w
}

/// A short-lived superuser connection from inside a hook (Strict policy: no foreign client may stay across a block).
fn superuser(c: &support::Cluster) -> impl Fn() -> postgres::Client {
    let (socket, port, role) = (c.socket.clone(), c.port, c.role.clone());
    move || {
        postgres::Config::new()
            .host_path(&socket)
            .port(port)
            .user(&role)
            .dbname("postgres")
            .connect(postgres::NoTls)
            .unwrap()
    }
}

/// The mutable phase points a watch saw, in order.
fn mutable_points(w: &Watch) -> Vec<&'static str> {
    w.seen
        .borrow()
        .iter()
        .copied()
        .filter(|p| p.starts_with("mutable."))
        .collect()
}

fn config() -> Config {
    Config {
        round_ms: 0,
        ..Config::default()
    }
}

/// After the supervisor restarted the engine (`cluster.py restart`: R0, R3/R4), a new maintenance process starts
/// (R1a … R5) under an observe-only hook that requires serving closed throughout.
fn recover(h: &mut H) -> Watch {
    recover_with(h, Box::new(|_| ()))
}

/// `recover` with a test-only observer at every recovery point.
fn recover_with(h: &mut H, observe: Box<dyn FnMut(&'static str)>) -> Watch {
    h.owner = None;
    let receipt = std::fs::read_to_string(h.c.folder.join("recovery-r3-r4.json")).unwrap();
    assert!(receipt.contains("\"r3_files\""), "{receipt}");
    h.m = Maintenance::with_config(config());
    let w = watch_closed_with(h.m.gate().clone(), observe);
    h.startup().unwrap();
    crash::set_hook(None);
    assert!(!w.open_after.get(), "serving opened before R5 succeeded");
    assert!(h.m.healthy());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    w
}

/// Two queues with a message each, one clean round, then the round at `T0 + 2W` crashes at `point`.
struct Crashed {
    h: H,
    before: Durable,
    digest: Vec<String>,
    after_crash: Durable,
}

fn crash_case(point: &'static str) -> Crashed {
    let mut h = H::new(Config::default(), 2, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    h.submit(&mut s, 1, 2).unwrap();
    h.set_clock(T0 + W as u64);
    h.tick().unwrap();
    let before = durable(&h);
    let digest = mutable_digest(&h);
    h.set_clock(T0 + 2 * W as u64);
    let w = arm(&h, point);
    assert!(h.tick().is_err(), "the crashed round failed");
    crash::set_hook(None);
    assert!(w.fired.get(), "crash point {point} not reached");
    // From the crash on: serving is closed, and this process refuses every tick until a new startup.
    assert!(!h.m.gate().is_open());
    assert!(!h.m.healthy());
    assert!(h.m.reconcile_required());
    assert!(fetch(&mut s, 0, 0, 64).is_err(), "serving after the crash");
    drop(s);
    h.owner = None;
    h.c.control("restart");
    let after_crash = durable(&h);
    // The old process, handed a fresh session without a startup, still refuses (ambiguous in-flight outcome).
    assert!(h.tick().is_err());
    assert_eq!(h.m.failed_step(), Some("reconcile_required"));
    assert!(h.try_serving().is_err());
    // Pair authority and the anchor: unchanged by the crash (no final transaction ran), missed unchanged.
    assert_eq!(
        after_crash.seq, before.seq,
        "anchor advanced by a crashed round"
    );
    assert_eq!(after_crash.missed, before.missed);
    Crashed {
        h,
        before,
        digest,
        after_crash,
    }
}

/// The common post-recovery assertions: one successful round (R5) from the durable anchor, no stale table, no
/// RETIRING slot, no marker, the mutable contents unchanged, every message readable, and a further round succeeds.
fn finish(mut x: Crashed) -> Crashed {
    let now = durable(&x.h);
    assert_eq!(now.seq, x.before.seq + 1, "exactly R5 advanced the anchor");
    assert_eq!(now.missed, x.before.missed, "no miss");
    assert_eq!(now.marker, (0, 0));
    assert_eq!((now.round_tables, now.map_tables, now.retiring), (1, 1, 0));
    assert_eq!(mutable_digest(&x.h), x.digest);
    let mut s = x.h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
    assert_eq!(fetch(&mut s, 1, 0, 64).unwrap().0.len(), 1);
    x.h.submit(&mut s, 0, 1).unwrap();
    drop(s);
    x.h.set_clock(T0 + 3 * W as u64);
    x.h.tick().unwrap();
    let mut s = x.h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 2);
    x
}

#[test]
fn crash_after_a_moves_t1_recovers_the_old_slot_from_td() {
    // P0 `crash-move.after_T1`: the window's data is in the new slot, the old slot is RETIRING durably; R2
    // canonicalizes it from Td as item 0.
    let mut x = crash_case("move.after_T1");
    assert_eq!(x.after_crash.retiring, 1, "the old slot is RETIRING");
    // C6-SOL-04: that slot, by SQL (a frontier window moves whether or not it holds rows, so its row count is only
    // compared, not required to be positive).
    let s = retiring_slot(&x.h).unwrap();
    let (key, rows) = slot_key(&mut x.h.c.sql("postgres"), s);
    let trace = SlotTrace::default();
    let observe = observe_slot(&x.h, s, trace.clone());
    let w = recover_with(&mut x.h, observe);
    // The recovery's first canonicalization is that slot's, from Td, as item 0 (before any mutable rebuild).
    let t = trace.borrow().clone();
    let points: Vec<&str> = t.iter().map(|(p, _, _)| *p).collect();
    assert_eq!(
        points[..3],
        ["canon.before_Td", "canon.after_Td", "canon.after_Tr"]
    );
    assert_eq!((t[0].1, t[0].2), (key, rows), "untouched before Td");
    assert_eq!(t[1].2, 0, "Td emptied this slot");
    assert_ne!(t[2].1 .0, key.0, "Tr rebuilt this slot's key");
    assert_eq!(*points.last().unwrap(), "canon.after_Tm");
    let seen = w.seen.borrow().clone();
    let first_canon = seen.iter().position(|p| p.starts_with("canon.")).unwrap();
    assert!(
        !seen[..first_canon]
            .iter()
            .any(|p| p.starts_with("mutable.")),
        "item 0 precedes item 1"
    );
    assert_eq!(retiring_slot(&x.h), None);
    finish(x);
}

#[test]
fn crash_after_tr_reenters_the_canonicalization_from_td() {
    // P0 `crash-canon.after_Tr`: the slot's index row holds (0, −1); the re-entry precondition accepts it.
    let mut x = crash_case("canon.after_Tr");
    // C6-SOL-04: the interrupted slot (a move's old slot, RETIRING) holds Tr's result: an empty heap after Td and
    // the after-REINDEX key values (0, −1).
    let s = retiring_slot(&x.h).expect("the interrupted slot is RETIRING");
    let (key, rows) = slot_key(&mut x.h.c.sql("postgres"), s);
    assert_eq!((key.1, key.2, rows), (0, -1.0, 0));
    let trace = SlotTrace::default();
    let observe = observe_slot(&x.h, s, trace.clone());
    recover_with(&mut x.h, observe);
    // Re-entry runs the whole sequence from Td on that slot (never resumes after Tr): Td, then a new REINDEX.
    let t = trace.borrow().clone();
    let points: Vec<&str> = t.iter().map(|(p, _, _)| *p).collect();
    assert_eq!(
        points[..3],
        ["canon.before_Td", "canon.after_Td", "canon.after_Tr"]
    );
    assert_eq!(t[0].1, key, "untouched before Td");
    assert_ne!(t[2].1 .0, key.0, "Tr ran again (a new relfilenode)");
    assert_eq!(*points.last().unwrap(), "canon.after_Tm");
    assert_eq!(retiring_slot(&x.h), None);
    finish(x);
}

#[test]
fn crash_after_mutable_phase_3_resumes_at_phase_4_with_serving_closed() {
    // P0 `crash-mutable.directions.phase3`: M is empty, H holds the rows, the durable marker says phase 3; startup
    // resumes at phase 4 before anything else, and serving never sees the empty table.
    let mut x = crash_case("mutable.directions.phase3");
    assert_eq!(x.after_crash.marker, (2, 3));
    assert_eq!(
        x.h.c
            .sql("postgres")
            .query_one("SELECT count(*) FROM relay.directions", &[])
            .unwrap()
            .get::<_, i64>(0),
        0
    );
    let w = recover(&mut x.h);
    // The resume is the first mutable work (phases 4 and 5 of directions), before item 1's full rebuilds.
    assert_eq!(
        mutable_points(&w)[..3],
        [
            "mutable.directions.phase4",
            "mutable.directions.phase5",
            "mutable.devices.phase1"
        ]
    );
    finish(x);
}

#[test]
fn crash_after_map_q2_finishes_the_stale_map_by_q3() {
    // P0 `crash-mappair.after_Q2`: both map tables are non-empty; R2 finishes the stale one with Q3 alone.
    let mut x = crash_case("mappair.after_Q2");
    assert_eq!(x.after_crash.map_tables, 2);
    let w = recover(&mut x.h);
    assert_eq!(x.h.m.pool_stats().stale_completions, 1);
    assert!(w.seen.borrow().contains(&"r2.after_stale_map_q3"));
    finish(x);
}

#[test]
fn crash_after_record_q2_finishes_the_stale_record_by_q3() {
    // P0 `crash-roundpair.after_Q2`: both record tables are non-empty, authority is the newer generation.
    let mut x = crash_case("roundpair.after_Q2");
    assert_eq!(x.after_crash.round_tables, 2);
    assert_eq!(x.after_crash.gen, x.before.gen + 1);
    let w = recover(&mut x.h);
    assert_eq!(x.h.m.pool_stats().stale_completions, 1);
    assert!(w.seen.borrow().contains(&"r2.after_stale_record_q3"));
    finish(x);
}

#[test]
fn crash_after_tm_leaves_a_canonical_free_slot() {
    // P0 `crash-canon.after_Tm`: the slot is FREE and canonical durably; nothing is redone for it.
    let mut x = crash_case("canon.after_Tm");
    // C6-SOL-04: the slot Tm released is the FREE slot with the highest FIFO number; its key is canonical (1, 0).
    let (s, q) = last_freed(&x.h);
    let (key, rows) = slot_key(&mut x.h.c.sql("postgres"), s);
    assert_eq!((key.1, key.2, rows), (1, 0.0, 0));
    assert_eq!(x.after_crash.retiring, 0);
    let w = recover(&mut x.h);
    // Nothing redone for it: item 0 runs exactly one canonicalization, the FIFO head's (C8TWIN-D2: every startup's,
    // whatever its sizes; the released slot is at the FIFO tail, not the head), and the released slot's key file,
    // state and FIFO number are unchanged after R5.
    let seen = w.seen.borrow().clone();
    let first_mutable = seen.iter().position(|p| p.starts_with("mutable.")).unwrap();
    assert_eq!(
        seen[..first_mutable]
            .iter()
            .filter(|p| **p == "canon.before_Td")
            .count(),
        1,
        "{seen:?}"
    );
    assert_eq!(slot_key(&mut x.h.c.sql("postgres"), s), (key, 0));
    let still: i64 = x
        .h
        .c
        .sql("postgres")
        .query_one(
            "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) SELECT count(*) FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 0 \
             AND id = $1 AND fifo = $2",
            &[&s, &q],
        )
        .unwrap()
        .get(0);
    assert_eq!(still, 1, "still FREE with the same FIFO number");
    finish(x);
}

#[test]
fn a_second_crash_during_recovery_re_enters_from_r0() {
    // Design 3.8: every step can be re-entered from R0. First crash after phase 3 of directions; the recovery
    // crashes again right after its phase-4 resume commits; the next recovery resumes at phase 5.
    let mut x = crash_case("mutable.directions.phase3");
    x.h.m = Maintenance::with_config(config());
    let w = arm(&x.h, "mutable.directions.phase4");
    assert!(x.h.startup().is_err(), "the recovery crashed");
    crash::set_hook(None);
    assert!(w.fired.get());
    assert!(
        !x.h.m.gate().is_open(),
        "serving stays closed through the failed recovery"
    );
    assert!(x.h.m.reconcile_required());
    x.h.owner = None;
    x.h.c.control("restart");
    assert_eq!(durable(&x.h).marker, (2, 4));
    assert_eq!(durable(&x.h).seq, x.before.seq);
    let w = recover(&mut x.h);
    assert_eq!(
        mutable_points(&w)[..2],
        ["mutable.directions.phase5", "mutable.devices.phase1"]
    );
    finish(x);
}

#[test]
fn a_second_crash_after_the_stale_map_q3_re_enters_from_r0() {
    // A crash at map Q2, then a second crash in the recovery right after R2's stale-map Q3 committed: the next
    // recovery finds the pair settled and completes.
    let mut x = crash_case("mappair.after_Q2");
    x.h.m = Maintenance::with_config(config());
    let w = arm(&x.h, "r2.after_stale_map_q3");
    assert!(x.h.startup().is_err());
    crash::set_hook(None);
    assert!(w.fired.get());
    assert!(!x.h.m.gate().is_open());
    x.h.owner = None;
    x.h.c.control("restart");
    assert_eq!(durable(&x.h).map_tables, 1);
    recover(&mut x.h);
    assert_eq!(x.h.m.pool_stats().stale_completions, 0);
    finish(x);
}

#[test]
fn a_lost_maintenance_session_refuses_every_tick_until_a_new_startup() {
    // Ambiguous outcomes (C6): the maintenance backend is terminated inside a block (the server keeps running), so
    // that block's commit outcome is unknown to this process; serving closes and no block runs until startup re-reads
    // the durable state.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    h.set_clock(T0 + W as u64);
    let connect = superuser(&h.c);
    let fired = Rc::new(Cell::new(false));
    let f = fired.clone();
    crash::set_hook(Some(Box::new(move |p| {
        if p == "move.after_T1" && !f.get() {
            f.set(true);
            connect()
                .batch_execute(
                    "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = 'relay_maintenance' \
                     AND backend_type = 'client backend'",
                )
                .unwrap();
        }
        Act::Go
    })));
    assert!(h.tick().is_err());
    crash::set_hook(None);
    assert!(fired.get());
    assert!(h.m.reconcile_required());
    assert!(!h.m.gate().is_open());
    h.owner = None;
    assert!(h.tick().is_err());
    assert_eq!(h.m.failed_step(), Some("reconcile_required"));
    assert!(h.try_serving().is_err());
    // The same process recovers by a new startup (R0–R5 re-entry without an engine restart).
    let w = watch_closed(h.m.gate().clone());
    h.startup().unwrap();
    crash::set_hook(None);
    assert!(!w.open_after.get());
    assert!(!h.m.reconcile_required());
    assert_eq!(durable(&h).retiring, 0);
    let mut s = h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn a_new_server_instance_seen_at_a_block_refuses_until_startup() {
    // 3.6: a changed `pg_postmaster_start_time()` seen at a block closes serving and stops maintenance, even when the
    // process is handed a fresh session to the restarted server without a startup.
    let mut h = H::new(Config::default(), 1, DAY);
    h.owner = None;
    h.c.control("stop");
    h.c.control("restart");
    assert!(h.tick().is_err());
    assert!(h.m.reconcile_required());
    assert!(!h.m.gate().is_open());
    assert!(h.tick().is_err());
    assert_eq!(h.m.failed_step(), Some("reconcile_required"));
    h.startup().unwrap();
    assert!(h.m.healthy() && h.m.gate().is_open());
}

#[test]
fn the_startup_miss_write_runs_before_any_burn() {
    // R1b (3.6 step 2): a startup that finds `D` passed writes the miss first, in an unpositioned hold, before the
    // recovery attempt's first pre-burn: at that point N is still below the first pre-burn target `att_end − R`.
    let mut h = H::new(Config::default(), 1, DAY);
    let before = durable(&h);
    h.owner = None;
    h.m = Maintenance::with_config(config());
    // The same boot (one test process): `D` has passed once `E` is past the anchor's `E` plus `R_res`.
    h.m.advance_elapsed(3_600_000 + 1);
    let connect = superuser(&h.c);
    let at_miss = Rc::new(Cell::new(None));
    let order = Rc::new(std::cell::RefCell::new(Vec::new()));
    let (a, o) = (at_miss.clone(), order.clone());
    crash::set_hook(Some(Box::new(move |p| {
        o.borrow_mut().push(p);
        if p == "r1b.after_miss" {
            let r = connect()
                .query_one(
                    "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8, (SELECT att_end FROM \
                     (SELECT gen, att_end FROM relay_maint.round_a UNION ALL SELECT gen, att_end FROM relay_maint.round_b) x \
                     ORDER BY gen DESC LIMIT 1)",
                    &[],
                )
                .unwrap();
            a.set(Some((r.get::<_, i64>(0), r.get::<_, i64>(1))));
        }
        Act::Go
    })));
    let r = h.startup();
    crash::set_hook(None);
    r.unwrap();
    let (n, att_end) = at_miss.get().expect("R1b wrote the miss");
    assert!(n < att_end - 8192, "a burn ran before R1b's miss write");
    let order = order.borrow().clone();
    let miss = order.iter().position(|p| *p == "r1b.after_miss").unwrap();
    assert!(
        !order[..miss]
            .iter()
            .any(|p| p.starts_with("segment.") || *p == "burn.after"),
        "{order:?}"
    );
    assert!(order[miss..].contains(&"segment.before_preburn"));
    // The one miss write is R1b's (its commit point precedes R1b's own point); the attempt writes none.
    let writes: Vec<usize> = (0..order.len())
        .filter(|i| order[*i] == "miss.after_commit")
        .collect();
    assert_eq!(writes, vec![miss - 1], "{order:?}");
    let after = durable(&h);
    assert_eq!(after.missed, before.missed + 1, "counted once");
}

#[test]
fn a_refused_r1b_keeps_every_tick_from_burning_until_a_fresh_startup_writes_the_miss() {
    // C6-SOL-01: R1b's miss write is refused on a live connection (a foreign client backend is in the database, so
    // the Strict backend check refuses its unpositioned block before `record::miss`). Startup fails; no ordinary
    // tick may then plan or burn before a fresh startup has written the miss in R1b.
    let mut h = H::new(Config::default(), 1, DAY);
    let before = durable(&h);
    h.owner = None;
    h.m = Maintenance::with_config(config());
    h.m.advance_elapsed(3_600_000 + 1);
    let order = Rc::new(std::cell::RefCell::new(Vec::new()));
    let o = order.clone();
    crash::set_hook(Some(Box::new(move |p| {
        o.borrow_mut().push(p);
        Act::Go
    })));
    let foreign = h.c.sql("postgres");
    let failed = h.startup();
    drop(foreign);
    assert!(failed.is_err(), "R1b refused");
    assert_eq!(
        durable(&h).missed,
        before.missed,
        "the miss is not written yet"
    );
    assert!(
        h.m.reconcile_required(),
        "the partial startup stays latched"
    );
    for _ in 0..2 {
        assert!(h.tick().is_err());
        assert_eq!(h.m.failed_step(), Some("reconcile_required"));
    }
    let after_ticks = order.borrow().clone();
    assert!(
        !after_ticks
            .iter()
            .any(|p| p.starts_with("segment.") || *p == "burn.after" || *p == "miss.after_commit"),
        "{after_ticks:?}"
    );
    // A fresh startup writes the miss in R1b, before any burn, and counts it once.
    order.borrow_mut().clear();
    let r = h.startup();
    crash::set_hook(None);
    r.unwrap();
    let order = order.borrow().clone();
    let miss = order.iter().position(|p| *p == "r1b.after_miss").unwrap();
    assert!(
        !order[..miss]
            .iter()
            .any(|p| p.starts_with("segment.") || *p == "burn.after"),
        "{order:?}"
    );
    assert_eq!(durable(&h).missed, before.missed + 1);
}

/// C6-SOL-02: drive maintenance with the labelled backend-check seam. `refuse(n)` says whether the `n`-th check
/// (1-based, counted from arming) reports a background worker. Returns the shared event log: `check:worker`,
/// `check:pass` and every crash point, in order.
fn worker_seam(refuse: fn(u32) -> bool) -> Rc<std::cell::RefCell<Vec<&'static str>>> {
    use sigrelay_relay_postgres::blocks::{set_backend_hook, Offence};
    let log = Rc::new(std::cell::RefCell::new(Vec::new()));
    let (a, b) = (log.clone(), log.clone());
    let n = Rc::new(Cell::new(0u32));
    set_backend_hook(Some(Box::new(move || {
        n.set(n.get() + 1);
        if refuse(n.get()) {
            a.borrow_mut().push("check:worker");
            Some(Offence::Worker)
        } else {
            a.borrow_mut().push("check:pass");
            None
        }
    })));
    crash::set_hook(Some(Box::new(move |p| {
        b.borrow_mut().push(p);
        Act::Go
    })));
    log
}

fn clear_seams() {
    sigrelay_relay_postgres::blocks::set_backend_hook(None);
    crash::set_hook(None);
}

/// After the third consecutive worker refusal nothing else runs in that cycle (no backend check, so no block or
/// alignment, and no crash point), the latch holds for the next tick, and only a fresh startup clears it.
fn assert_latched_stop(h: &mut H, log: &Rc<std::cell::RefCell<Vec<&'static str>>>) {
    use sigrelay_relay_postgres::maintenance::OperatorState;
    let events = log.borrow().clone();
    let third = events
        .iter()
        .enumerate()
        .filter(|(_, e)| **e == "check:worker")
        .nth(2)
        .map(|(i, _)| i)
        .expect("three worker refusals");
    assert_eq!(
        events.len(),
        third + 1,
        "work continued after the latch: {events:?}"
    );
    assert_eq!(h.m.operator_state(), Some(OperatorState::Worker));
    assert!(!h.m.healthy(), "the serving permit is gone");
    assert!(h.tick().is_err());
    assert_eq!(h.m.failed_step(), Some("operator:background_worker"));
    assert_eq!(log.borrow().len(), third + 1, "the next tick ran something");
    clear_seams();
    h.owner = None;
    h.startup().unwrap();
    assert_eq!(h.m.operator_state(), None);
    assert!(h.m.healthy());
}

#[test]
fn catalog_readers_are_refused_until_a_failed_vacuum_epilogue_recovers() {
    use sigrelay_relay_postgres::blocks::{set_backend_hook, Offence};
    use sigrelay_relay_postgres::maintenance::Stage;

    let mut h = H::new(Config::default(), 1, DAY);
    // Bound the lock waits in this disposable cluster. A role-level setting
    // would fail the relay's exact role-inventory check.
    let mut setup = h.c.sql("postgres");
    setup
        .batch_execute("ALTER SYSTEM SET lock_timeout = '100ms'")
        .unwrap();
    assert!(setup
        .query_one("SELECT pg_reload_conf()", &[])
        .unwrap()
        .get::<_, bool>(0));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while setup
        .query_one("SHOW lock_timeout", &[])
        .unwrap()
        .get::<_, String>(0)
        != "100ms"
    {
        assert!(
            std::time::Instant::now() < deadline,
            "lock timeout did not reload"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    drop(setup);

    // Open the fixture connection only after the block's backend check, when
    // called by the crash hook. Hold a lock that conflicts with VACUUM and
    // still allows catalog reads, then refuse later blocks until the probe.
    let mut serving = h.serving();
    let locker = Rc::new(std::cell::RefCell::new(None));
    let (lock, check) = (locker.clone(), locker.clone());
    let (socket, port, role) = (h.c.socket.clone(), h.c.port, h.c.role.clone());
    crash::set_hook(Some(Box::new(move |point| {
        if point == "block.before_catalog_vacuum" && lock.borrow().is_none() {
            let mut sql = postgres::Config::new()
                .host_path(&socket)
                .port(port)
                .user(&role)
                .dbname("postgres")
                .connect(postgres::NoTls)
                .unwrap();
            sql.batch_execute("BEGIN; LOCK pg_catalog.pg_class IN SHARE UPDATE EXCLUSIVE MODE")
                .unwrap();
            *lock.borrow_mut() = Some(sql);
        }
        Act::Go
    })));
    set_backend_hook(Some(Box::new(move || {
        check.borrow().is_some().then_some(Offence::ForeignClient)
    })));
    h.set_clock(T0 + W as u64);
    let epilogues = h.m.pool_stats().dirty_epilogues;
    let failed = h.tick();
    clear_seams();
    drop(locker.borrow_mut().take());
    assert!(failed.is_err(), "the round must fail");
    assert_eq!(h.m.pool_stats().dirty_epilogues, epilogues + 1);

    let gate = h.m.gate();
    let before = gate.stats().refusals;
    let mut reached_register = false;
    let connect = h.m.connect_staged(
        &h.c.socket,
        h.c.port,
        "postgres",
        "relay_serving",
        &mut |stage| reached_register |= stage == Stage::BeforeRegister,
    );
    let schema = serving.assert_schema();
    // The attached maintenance Store uses the same gate for admin work.
    let owner = h.owner.as_mut().unwrap();
    let provision = owner.provision_all(&[]);
    let enroll = owner.enroll(
        id(2, 0),
        &Device {
            device: id(4, 1),
            account: id(3, 0),
            generation: 2,
            enrolled_after: 0,
        },
    );
    assert!(!reached_register, "connect reached SQL before refusing");
    assert!(matches!(connect, Err(Error::Disconnected)));
    assert!(matches!(schema, Err(Error::Disconnected)));
    assert!(matches!(provision, Err(Error::Disconnected)));
    assert!(matches!(enroll, Err(Error::Disconnected)));
    assert_eq!(gate.stats().refusals - before, 4);

    h.tick().unwrap();
    serving.assert_schema().unwrap();
    h.try_serving().map(drop).unwrap();
}

#[test]
fn startup_worker_refusals_reach_operator_state_after_three_checks() {
    use sigrelay_relay_postgres::maintenance::OperatorState;

    let mut h = H::new(Config::default(), 1, DAY);
    worker_seam(|_| true);
    for _ in 0..2 {
        assert!(h.startup().is_err());
        assert_eq!(h.m.operator_state(), None);
    }
    clear_seams();
    h.startup().unwrap();

    // A passing backend check reset the previous refusals.
    let log = worker_seam(|_| true);
    for expected in [None, None, Some(OperatorState::Worker)] {
        assert!(h.startup().is_err());
        assert!(!h.m.healthy());
        assert_eq!(h.m.operator_state(), expected);
    }
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|e| **e == "check:worker")
            .count(),
        3
    );

    // A new startup after a latched worker alarm starts a fresh streak.
    assert!(h.startup().is_err());
    assert_eq!(h.m.operator_state(), None);
    clear_seams();
    h.startup().unwrap();
    assert!(h.m.healthy());
}

#[test]
fn a_worker_that_stays_after_the_third_refusal_stops_the_cycle_at_once() {
    // From the third check of a round (its first positioned block) on, a worker stays.
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    let log = worker_seam(|n| n >= 3);
    let r = h.tick();
    assert!(r.is_err());
    assert_latched_stop(&mut h, &log);
}

#[test]
fn a_worker_that_clears_right_after_the_third_refusal_still_stops_the_cycle() {
    // Three consecutive refusals inside the round, then the worker is gone: the next block must not run.
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    let log = worker_seam(|n| (3..=5).contains(&n));
    assert!(h.tick().is_err());
    assert_latched_stop(&mut h, &log);
}

#[test]
fn a_latch_at_the_sweep_stops_the_same_tick_before_its_round() {
    // Refusals 1 and 2 at a tick's sweep and cut; refusal 3 at the next tick's sweep, after which the worker clears:
    // that tick's cut and round must not run.
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    let log = worker_seam(|n| n <= 3);
    assert!(h.tick().is_err());
    assert_eq!(log.borrow().clone(), ["check:worker", "check:worker"]);
    assert!(h.tick().is_err());
    assert_latched_stop(&mut h, &log);
}

#[path = "recovery_failure.rs"]
mod failure;

#[path = "identity_crash.rs"]
mod identity_crash;

#[path = "recovery_process.rs"]
mod process;
