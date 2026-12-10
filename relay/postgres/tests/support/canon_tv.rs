//! TV-FREEZE (audit4 E5-opus-01, followup MAINT-LOAD-EXPIRY-REJECTED): Tv's VACUUM meets a slot page that another
//! process has pinned. PostgreSQL's checkpointer and background writer pin each dirty buffer for the whole of its
//! write. A VACUUM that cannot take a page's cleanup lock at once may skip pruning it (`lazy_scan_noprune`): the page
//! keeps its dead tuple, the heap cannot truncate to zero pages, and the block fails closed.
//!
//! The first case holds such a pin deterministically. Two foreign sessions, started at Tv's hook (after Tr's
//! foreign-snapshot check, so their snapshots post-date Td and every Td tuple stays DEAD), rescan the slot's heap
//! (sequential scans: after Tr the key is empty) and are stopped (SIGSTOP) mid-scan. Each then holds at least one
//! slot page pinned, and no XID. They are released (SIGCONT for every stopped one first, then a protocol cancel
//! request: no SQL) once VACUUM has waited during its heap scan for `PIN_WAIT` or has left the heap scan, so before
//! VACUUM needs its truncation lock (their ACCESS SHARE would refuse it), and at the latest after `HOLD` by a backstop
//! armed before the first stop. A stopped scanner can also hold a buffer-manager lock, so the watcher observes VACUUM
//! only through functions that read no relation, prepared before the stop. Whatever happens, the test's cleanup
//! guard (dropped before its cluster, also when an assertion fails) resumes every stopped scanner, terminates both
//! backends and verifies they are gone.
//!
//! The second case is E5-opus-02: a failed expiry Tv keeps its stage label.
use super::custody::{DAY, H, T0, W};
use super::*;
use sigrelay_relay_postgres::custody::{set_tv_hook, Config};
use std::{
    path::PathBuf,
    sync::{mpsc, Mutex, MutexGuard},
    thread,
    time::{Duration, Instant},
};

/// One 4 KiB row per heap page: after Td each page keeps more than 819 bytes free, so no scan prunes it on access.
const ROWS: i64 = 1_100;
/// Foreign scanners stopped mid-scan. One stopped between two rescans pins nothing (about a microsecond per
/// millisecond scan); with two, that case is negligible.
const HOLDERS: usize = 2;
/// The end of the window admitted at `T0`: the tick at this instant expires it (design 3.3 N4).
const END: u64 = (((T0 as i64 + DAY) / W + 1) * W) as u64;
/// The longest the holders stay stopped (below Tv's 30 s `statement_timeout`).
const HOLD: Duration = Duration::from_secs(10);
/// TVF-02: how long VACUUM must keep waiting in its heap scan (phase 1) before the wait counts as one for a stopped
/// holder's page. Only a stopped holder blocks it that long; a background buffer write takes milliseconds. Today's
/// non-aggressive Tv never waits in its heap scan (`ConditionalLockBufferForCleanup`).
const PIN_WAIT: Duration = Duration::from_secs(1);
/// The VACUUM of one relation from functions only (no relation page is read): its phase number
/// (`PROGRESS_VACUUM_PHASE`: 0 initializing, 1 scanning heap, 2 and later after the heap scan) and its wait event.
const PROGRESS: &str = "SELECT p.param1, a.wait_event FROM pg_stat_get_progress_info('VACUUM') p, \
                        pg_stat_get_activity(p.pid) a WHERE p.relid = $1";

/// A superuser endpoint that threads can carry.
#[derive(Clone)]
struct Endpoint {
    socket: PathBuf,
    port: u16,
    role: String,
}

impl Endpoint {
    fn of(c: &support::Cluster) -> Self {
        Self {
            socket: c.socket.clone(),
            port: c.port,
            role: c.role.clone(),
        }
    }
    fn try_sql(&self) -> Result<postgres::Client, postgres::Error> {
        postgres::Config::new()
            .host_path(&self.socket)
            .port(self.port)
            .user(&self.role)
            .dbname("postgres")
            .connect(postgres::NoTls)
    }
    fn sql(&self) -> postgres::Client {
        self.try_sql().unwrap()
    }
}

/// `kill -<sig> <pid>` (process creation is serialized, `support::listener::serial`).
fn signal(sig: &str, pid: i32) -> Result<(), String> {
    let _serial = support::listener::serial();
    match std::process::Command::new("kill")
        .arg(format!("-{sig}"))
        .arg(pid.to_string())
        .status()
    {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("kill -{sig} {pid}: {s}")),
        Err(e) => Err(format!("kill -{sig} {pid}: {e}")),
    }
}

/// SIGCONT for `pid`. A process that no longer exists is resumed too: a released holder's backend exits once its
/// statement is cancelled and its client closes, so a later resume (the backstop's, the cleanup's) finds it gone.
fn resume_one(pid: i32) -> Result<(), String> {
    match signal("CONT", pid) {
        Err(_) if signal("0", pid).is_err() => Ok(()),
        done => done,
    }
}

/// One foreign scanner: its backend pid, a cancel token, and whether this test stopped it.
struct Holder {
    pid: i32,
    cancel: postgres::CancelToken,
    stopped: bool,
}

/// A foreign session that rescans `slot`'s heap until it is cancelled or terminated. It reports itself first.
fn holder(e: Endpoint, slot: u32, to_hook: mpsc::Sender<Holder>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut sql = e.sql();
        // A sequential scan: after Tr the key is empty, so an index scan would read no heap page.
        sql.batch_execute(
            "SET max_parallel_workers_per_gather = 0; SET enable_indexscan = off; \
             SET enable_indexonlyscan = off; SET enable_bitmapscan = off",
        )
        .unwrap();
        // The lateral reference rescans the slot once per outer row, and the outer rows stream (no tuplestore). The
        // statement ends with the cancel, at the latest with `statement_timeout`.
        let scan = format!(
            "SELECT count(*) FROM (SELECT generate_series(1, 1000000000) AS g OFFSET 0) o, \
             LATERAL (SELECT 1 FROM relay.custody_s{slot} WHERE o.g > 0 OFFSET 0) s"
        );
        let plan: Vec<String> = sql
            .query(&format!("EXPLAIN {scan}"), &[])
            .unwrap()
            .iter()
            .map(|r| r.get(0))
            .collect();
        let seq = format!("Seq Scan on custody_s{slot}");
        assert!(plan.iter().any(|l| l.contains(&seq)), "{plan:?}");
        let pid: i32 = sql
            .query_one("SELECT pg_backend_pid()", &[])
            .unwrap()
            .get(0);
        let cancel = sql.cancel_token();
        to_hook
            .send(Holder {
                pid,
                cancel,
                stopped: false,
            })
            .unwrap();
        let _cancelled = sql.batch_execute(&scan);
    })
}

/// The test's scanners, shared by the hook, the watcher, the backstop and the test's cleanup guard. A holder is
/// registered as soon as it reports, its thread as soon as it is spawned, and `stopped` is set right after each
/// successful SIGSTOP, so a partial setup is visible to every release.
#[derive(Default)]
struct Scanners {
    state: Mutex<ScannerState>,
}

#[derive(Default)]
struct ScannerState {
    holders: Vec<Holder>,
    threads: Vec<thread::JoinHandle<()>>,
    released: Option<&'static str>,
}

impl Scanners {
    fn lock(&self) -> MutexGuard<'_, ScannerState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// SIGSTOP each holder in turn; stops at the first failure (the backstop and the cleanup resume the others).
    fn stop(&self) -> Result<(), String> {
        let mut s = self.lock();
        for h in s.holders.iter_mut() {
            signal("STOP", h.pid)?;
            h.stopped = true;
        }
        Ok(())
    }
    /// SIGCONT for every stopped holder, each attempted whatever the others do; the errors are reported after.
    fn resume(s: &ScannerState) -> Vec<String> {
        s.holders
            .iter()
            .filter(|h| h.stopped)
            .filter_map(|h| resume_one(h.pid).err())
            .collect()
    }
    /// The first call resumes every stopped holder, then cancels each holder's statement (a protocol cancel request,
    /// no SQL), and keeps its reason; later calls only resume again. Errors are reported after every attempt.
    fn release(&self, why: &'static str) -> Result<(), String> {
        let mut s = self.lock();
        let mut errors = Self::resume(&s);
        if s.released.is_none() {
            s.released = Some(why);
            for h in &s.holders {
                if let Err(e) = h.cancel.cancel_query(postgres::NoTls) {
                    errors.push(format!("cancel {}: {e}", h.pid));
                }
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
    fn reason(&self) -> Option<&'static str> {
        self.lock().released
    }
}

/// TVF-01: the test's cleanup, declared after the cluster so that it runs first, also while a failed assertion
/// unwinds. It resumes every stopped holder, terminates every holder backend, waits until none is left (at most
/// 10 s), and only then joins the holder threads (a thread whose backend is still there would never return).
struct Cleanup {
    scanners: Arc<Scanners>,
    e: Endpoint,
    done: bool,
}

impl Cleanup {
    fn new(scanners: Arc<Scanners>, e: Endpoint) -> Self {
        Self {
            scanners,
            e,
            done: false,
        }
    }
    fn run(&mut self) -> Result<(), String> {
        self.done = true;
        let (mut errors, pids, threads) = {
            let mut s = self.scanners.lock();
            let errors = Scanners::resume(&s);
            let pids: Vec<i32> = s.holders.iter().map(|h| h.pid).collect();
            (errors, pids, std::mem::take(&mut s.threads))
        };
        if !pids.is_empty() {
            match self.gone(&pids) {
                Ok(()) => {
                    for t in threads {
                        if t.join().is_err() {
                            errors.push("a holder thread panicked".to_owned());
                        }
                    }
                }
                Err(e) => errors.push(e),
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
    /// Terminate `pids` and wait until no backend of them is left.
    fn gone(&self, pids: &[i32]) -> Result<(), String> {
        let mut sql = self
            .e
            .try_sql()
            .map_err(|e| format!("cleanup connect: {e}"))?;
        let pids = pids.to_vec();
        sql.execute(
            "SELECT pg_terminate_backend(pid) FROM unnest($1::int4[]) pid",
            &[&pids],
        )
        .map_err(|e| format!("terminate: {e}"))?;
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let left: i64 = sql
                .query_one(
                    "SELECT count(*) FROM pg_stat_activity WHERE pid = ANY($1)",
                    &[&pids],
                )
                .map_err(|e| format!("count: {e}"))?
                .get(0);
            if left == 0 {
                return Ok(());
            }
            if Instant::now() >= until {
                return Err(format!("{left} holder backends still present"));
            }
            thread::sleep(Duration::from_millis(20));
        }
    }
    /// The checked cleanup at the end of a passing test.
    fn finish(mut self) {
        let done = self.run();
        assert_eq!(done, Ok(()), "holder cleanup");
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        if !self.done {
            if let Err(e) = self.run() {
                eprintln!("tv_freeze cleanup after a failure: {e}");
            }
        }
    }
}

/// What the hook hands the watcher: the hook's own session with the observation prepared, the slot's OID, and the
/// backstop's channel (dropped when the watcher is done).
struct Handoff {
    sql: postgres::Client,
    progress: postgres::Statement,
    oid: u32,
    _backstop: mpsc::Sender<()>,
}

/// Tv's hook for `slot` (it re-arms itself at any other slot's Tv): start the holders, arm the backstop, stop the
/// holders mid-scan and hand the observation to the watcher.
fn hook(
    e: Endpoint,
    slot: u32,
    scanners: Arc<Scanners>,
    to_watcher: mpsc::Sender<Handoff>,
) -> Box<dyn FnOnce()> {
    Box::new(move || {
        let mut sql = e.sql();
        // Between this slot's Tr and its Tv, and only then, its key holds exactly the REINDEX values (0, −1).
        let ours: bool = sql
            .query_one(
                &format!(
                    "SELECT relpages = 0 AND reltuples = -1 FROM pg_class \
                     WHERE oid = 'relay.custody_s{slot}_pkey'::regclass"
                ),
                &[],
            )
            .unwrap()
            .get(0);
        if !ours {
            drop(sql);
            set_tv_hook(Some(hook(e, slot, scanners, to_watcher)));
            return;
        }
        let oid: u32 = sql
            .query_one(
                &format!("SELECT 'relay.custody_s{slot}'::regclass::oid"),
                &[],
            )
            .unwrap()
            .get(0);
        // Prepared and run once before anything is stopped (its plan and catalog lookups are then cached).
        let progress = sql.prepare(PROGRESS).unwrap();
        sql.query_opt(&progress, &[&oid]).unwrap();
        let (tx, rx) = mpsc::channel();
        for _ in 0..HOLDERS {
            let t = holder(e.clone(), slot, tx.clone());
            scanners.lock().threads.push(t);
        }
        drop(tx);
        for _ in 0..HOLDERS {
            let h = rx.recv_timeout(Duration::from_secs(30)).unwrap();
            scanners.lock().holders.push(h);
        }
        let pids: Vec<i32> = scanners.lock().holders.iter().map(|h| h.pid).collect();
        // Mid-scan: each holder has been running its scan for a while (one rescan takes about a millisecond).
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            let running: i64 = sql
                .query_one(
                    "SELECT count(*) FROM pg_stat_activity WHERE pid = ANY($1) AND state = 'active' \
                     AND query LIKE 'SELECT count(*) FROM (SELECT generate_series%' \
                     AND clock_timestamp() - query_start > interval '50 ms'",
                    &[&pids],
                )
                .unwrap()
                .get(0);
            if running == HOLDERS as i64 {
                break;
            }
            assert!(Instant::now() < until, "the holders did not start");
            thread::sleep(Duration::from_millis(5));
        }
        // TVF-01: the backstop exists before the first stop. It releases at `HOLD`, or as soon as the watcher (or,
        // on a failure below, this hook) is gone, whatever any query does.
        let (backstop, done) = mpsc::channel::<()>();
        let late = scanners.clone();
        thread::spawn(move || {
            let why = match done.recv_timeout(HOLD) {
                Err(mpsc::RecvTimeoutError::Timeout) => "deadline",
                _ => "watcher_done",
            };
            if let Err(e) = late.release(why) {
                eprintln!("tv_freeze backstop: {e}");
            }
        });
        scanners.stop().unwrap();
        let handoff = Handoff {
            sql,
            progress,
            oid,
            _backstop: backstop,
        };
        to_watcher.send(handoff).unwrap();
    })
}

/// What the watcher saw of Tv's VACUUM while the holders were stopped.
#[derive(Debug, Default)]
struct Outcome {
    /// Holders stopped mid-scan at Tv's hook.
    stopped: usize,
    /// VACUUM kept waiting during its heap scan (phase 1) for `PIN_WAIT`: wait event `BufferPin` (its cleanup lock),
    /// or `BufferContent` (its exclusive lock behind a stopped holder's share lock, before the pin wait).
    waited: bool,
    /// One of those samples was `BufferPin`.
    saw_buffer_pin: bool,
    /// Why the holders were released: `wait`, `phase` (VACUUM left its heap scan), `ended`, `deadline`.
    released_by: Option<&'static str>,
    /// A failed SIGCONT or cancel at the release (every one was still attempted).
    release_error: Option<String>,
    /// The last VACUUM phase number sampled before the release.
    phase: Option<i64>,
    /// `n_dead_tup` once Tv's VACUUM ended, reported and never asserted. VACUUM sets it to the dead tuples it left (no
    /// snapshot older than Td existed, so cleanup-lock misses), but the maintenance session's own pending Td counts
    /// can be flushed after that (pgstat flushes them at most once a second) and add the slot's whole row count.
    dead_after: i64,
    /// Heap bytes once Tv's VACUUM ended.
    heap_after: i64,
}

/// Release the stopped holders once Tv's VACUUM has waited in its heap scan for `PIN_WAIT` or has left its heap scan;
/// then, once it ended, read what it left. This client is gone before the next block's backend check ends its drain
/// bound. The holders themselves are terminated and verified gone by the test's `Cleanup`.
fn watch(from_hook: mpsc::Receiver<Handoff>, scanners: Arc<Scanners>) -> Outcome {
    let Ok(mut h) = from_hook.recv_timeout(Duration::from_secs(600)) else {
        return Outcome::default();
    };
    let mut out = Outcome {
        stopped: scanners.lock().holders.iter().filter(|h| h.stopped).count(),
        ..Outcome::default()
    };
    let (mut seen, mut waiting_since) = (false, None::<Instant>);
    let until = Instant::now() + HOLD;
    let why = loop {
        match h.sql.query_opt(&h.progress, &[&h.oid]).unwrap() {
            Some(row) => {
                seen = true;
                let (phase, wait): (i64, Option<String>) = (row.get(0), row.get(1));
                out.phase = Some(phase);
                // TVF-02: only the heap scan counts (phase 0 is initialization), and only a lasting wait.
                let pinned =
                    phase == 1 && matches!(wait.as_deref(), Some("BufferPin" | "BufferContent"));
                out.saw_buffer_pin |= pinned && wait.as_deref() == Some("BufferPin");
                if !pinned {
                    waiting_since = None;
                } else if waiting_since.get_or_insert_with(Instant::now).elapsed() >= PIN_WAIT {
                    out.waited = true;
                    break "wait";
                }
                if phase >= 2 {
                    break "phase";
                }
            }
            None if seen => break "ended",
            None => {}
        }
        if Instant::now() >= until {
            break "deadline";
        }
        thread::sleep(Duration::from_millis(2));
    };
    out.release_error = scanners.release(why).err();
    out.released_by = scanners.reason();
    let until = Instant::now() + Duration::from_secs(30);
    while h.sql.query_opt(&h.progress, &[&h.oid]).unwrap().is_some() {
        assert!(Instant::now() < until, "Tv's VACUUM did not end");
        thread::sleep(Duration::from_millis(2));
    }
    let left = h
        .sql
        .query_one(
            "SELECT pg_stat_get_dead_tuples($1::oid), pg_relation_size($1::oid::regclass)",
            &[&h.oid],
        )
        .unwrap();
    out.dead_after = left.get(0);
    out.heap_after = left.get(1);
    out
}

/// Heap and key bytes of slot `s`.
fn slot_sizes(h: &H, s: u32) -> (i64, i64) {
    let r = h
        .c
        .sql("postgres")
        .query_one(
            &format!(
                "SELECT pg_relation_size('relay.custody_s{s}'), pg_relation_size('relay.custody_s{s}_pkey')"
            ),
            &[],
        )
        .unwrap();
    (r.get(0), r.get(1))
}

#[test]
fn tv_waits_for_a_pinned_slot_page_and_truncates_the_expired_slot_to_free() {
    // E5-opus-01. Without FREEZE, VACUUM skips each pinned page with its dead tuple: the slot keeps those pages, Tv's
    // one-XID check or its post-check refuses, and the expiry block fails. With FREEZE it waits for each pin.
    let mut h = H::new(Config::default(), 1, DAY);
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    h.owner = None;
    let fill = format!(
        "INSERT INTO relay.custody_s{slot}(seq,ordinal,admitted,expires,part,nparts,queue,chunk) \
         SELECT n,n,$1,$2,0,1,$3::bytea,$4::bytea FROM generate_series(1::int8,$5::int8) n"
    );
    h.c.sql("postgres")
        .execute(
            &fill,
            &[
                &(T0 as i64),
                &(T0 as i64 + DAY),
                &&super::custody::id(2, 0)[..],
                &vec![0x5au8; 4096],
                &ROWS,
            ],
        )
        .unwrap();
    // As in `custody::expiry_canonicalizes_a_slot_heap_above_the_parallel_build_threshold`: the raw fill bypassed
    // admission, so a new startup anchors the counters; its round moves the window into the FREE head.
    h.m = Maintenance::with_config(Config {
        round_ms: 0,
        ..Config::default()
    });
    h.startup().unwrap();
    let moved = h.m.active_slot(DAY, T0 as i64).unwrap();
    assert_ne!(moved, slot);
    // Declared after `h`, so it runs before the cluster is dropped, also when an assertion below fails.
    let scanners = Arc::new(Scanners::default());
    let cleanup = Cleanup::new(scanners.clone(), Endpoint::of(&h.c));
    let (tx, rx) = mpsc::channel();
    set_tv_hook(Some(hook(Endpoint::of(&h.c), moved, scanners.clone(), tx)));
    let watched = scanners.clone();
    let watcher = thread::spawn(move || watch(rx, watched));
    let before = h.m.pool_stats().expired;
    h.set_clock(END);
    let ticked = h.tick();
    // Drops an unfired hook, and with it the watcher's channel.
    set_tv_hook(None);
    let o = watcher.join().unwrap();
    let step = h.m.failed_step();
    println!(
        "tv_freeze pinned_tv ok={} step={step:?} {o:?}",
        ticked.is_ok()
    );
    assert_eq!(o.stopped, HOLDERS, "the holders were stopped at Tv's hook");
    assert_eq!(o.release_error, None, "the release: {o:?}");
    assert!(
        ticked.is_ok(),
        "the expiry block failed: step {step:?}, {o:?}"
    );
    assert!(o.waited, "Tv did not wait for a pinned page: {o:?}");
    // A page that kept a tuple cannot be truncated: an empty heap means Tv removed every dead tuple.
    assert_eq!(o.heap_after, 0, "Tv left heap pages: {o:?}");
    assert_eq!(h.m.pool_stats().expired, before + 1);
    assert_eq!(slot_sizes(&h, moved), (0, 8_192));
    cleanup.finish();
}

#[test]
fn a_failed_expiry_tv_keeps_its_stage_label() {
    // E5-opus-02: expiry (and item 0) record the fixed label of the failing step, as moves do. A foreign XID between
    // Tv's two `N` samples fails Tv's exact one-XID check (as `xids::a_foreign_xid_between_tvs_samples_...`).
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    let e = Endpoint::of(&h.c);
    set_tv_hook(Some(Box::new(move || {
        e.sql()
            .batch_execute("SELECT pg_current_xact_id()")
            .unwrap();
    })));
    let before = h.m.pool_stats().expired;
    h.set_clock(END);
    assert!(h.tick().is_err(), "Tv's exact one-XID check refused");
    assert_eq!(h.m.failed_step(), Some("canon:tv"));
    assert_eq!(h.m.pool_stats().expired, before);
    assert_eq!(
        h.m.active_slot(DAY, T0 as i64),
        Some(slot),
        "the expired slot keeps its allocation"
    );
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().expired, before + 1);
}
