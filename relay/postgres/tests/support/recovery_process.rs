//! C8 process crash fixture: the controller owns the cluster and kills the relay child
//! only after pg_ctl -m immediate completes. No destructor from the child can recover it.
//! Twin crash assertions depend on the C7b oracle API.
use super::failure::{age_limit, assert_age_refusal, AgeReset};
use super::*;
use sigrelay_relay_postgres::maintenance::TestHost;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

struct RelayChild(Child);
impl Drop for RelayChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "subprocess entry, invoked only by C8's controller"]
fn relay_child() {
    let socket = std::env::var("C8_SOCKET").unwrap();
    let port = std::env::var("C8_PORT").unwrap().parse().unwrap();
    let requested = std::env::var("C8_POINT").unwrap();
    // C8-ASTRA-05 `move:<point>`: the point of the move's own old-slot canonicalization, after its T1 commits.
    // C8-ASTRA-04 `probe:<point>`: pause at every pass for the controller, which crashes the child at the first
    // pass that meets its condition and releases the others.
    let (requested, probe) = match requested.strip_prefix("probe:") {
        Some(p) => (p.to_owned(), true),
        None => (requested, false),
    };
    let (point, after_move) = match requested.strip_prefix("move:") {
        Some(p) => (p.to_owned(), true),
        None => (requested, false),
    };
    let ready = std::env::var("C8_READY").unwrap();
    let sampled = point == "mid_preburn" || point == "mid_gate_burn" || point == "mid_segment_burn";
    let target = match point.as_str() {
        "mid_preburn" => "segment.before_preburn",
        "mid_gate_burn" => "reserve.after_commit",
        "mid_segment_burn" => "mutable.devices.phase5",
        "epilogue.second_vacuum" => "block.before_catalog_vacuum",
        _ => point.as_str(),
    }
    .to_owned();
    let mut store = Store::connect(
        std::path::Path::new(&socket),
        port,
        "postgres",
        "relay_maintenance",
    )
    .unwrap();
    store.set_test_clock(Arc::new(|| T0 + 2 * W as u64));
    let classes: i64 = std::env::var("C8_CLASSES").unwrap().parse().unwrap();
    let mut cfg = config();
    if classes > 0 {
        cfg.menu = (1..=classes).map(|k| k * W).collect();
    }
    let mut maintenance = Maintenance::with_config(cfg);
    let occurrence: u64 = std::env::var("C8_OCCURRENCE").unwrap().parse().unwrap();
    let mut visits = 0;
    let e = std::env::var("C8_E").unwrap().parse().unwrap();
    let w = std::env::var("C8_W").unwrap().parse().unwrap();
    let host = TestHost::new(e, w);
    maintenance.set_test_host(host.clone());
    let age: u64 = std::env::var("C8_AGE_LIMIT").unwrap().parse().unwrap();
    let _age = (age != 0).then(|| AgeReset::lower(age));
    let tick_miss = point == "miss.after_commit";
    if tick_miss {
        maintenance.startup(&mut store).unwrap();
        std::fs::write(format!("{ready}.prepared"), b"prepared").unwrap();
        await_release(&ready);
        host.advance(3_600_001);
    }
    // tv.before: stop before Tv's VACUUM statement. tv.before_truncation / tv.after_truncation: VACUUM starts once
    // the controller holds the slot (`StatsHold`). In move context the hook is armed when the move's T1 commits.
    let tv = point.starts_with("tv.");
    let held_vacuum = point == "tv.before_truncation" || point == "tv.after_truncation";
    let tv_hook = {
        let ready = ready.clone();
        move || -> Box<dyn FnOnce()> {
            let ready = ready.clone();
            Box::new(move || {
                std::fs::write(&ready, b"ready").unwrap();
                if held_vacuum {
                    await_release(&ready);
                    return;
                }
                std::thread::sleep(Duration::from_secs(CHILD_HOLD_S));
                panic!("controller did not stop the Tv child");
            })
        }
    };
    // C8TWIN-D2: a fresh startup's item 0 canonicalizes the FIFO head first (a FREE slot; the prepared state has no
    // RETIRING slot), so outside move context the hook is armed once that canonicalization's Tm has passed: the next
    // Tv is a RETIRING slot's, as before.
    let mut head_done = after_move;
    let moved_marker = format!("{ready}.moved");
    let mut moved = !after_move;
    let admission = point == "admission";
    // The epilogue case fails just before the per-block VACUUM once the controller holds pg_class.
    let epilogue = point == "epilogue.second_vacuum";
    let admission_ready = ready.clone();
    // Fixture diagnostics for the controller: the last point passed, target visits and elapsed time (fixed labels).
    let progress = format!("{ready}.progress");
    let started = Instant::now();
    crash::set_hook(Some(Box::new(move |p| {
        if !moved && p == "move.after_T1" {
            // The controller records the old slot (the one RETIRING now) before the canonicalization continues.
            std::fs::write(&moved_marker, b"moved").unwrap();
            await_file(&format!("{moved_marker}.release"));
            moved = true;
            if tv {
                sigrelay_relay_postgres::custody::set_tv_hook(Some(tv_hook()));
            }
        }
        if !head_done && p == "canon.after_Tm" {
            head_done = true;
            if tv {
                sigrelay_relay_postgres::custody::set_tv_hook(Some(tv_hook()));
            }
        }
        if p == target && moved {
            visits += 1;
        }
        if probe && p == target {
            std::fs::write(&ready, b"ready").unwrap();
            await_release(&ready);
            let _ = std::fs::remove_file(format!("{ready}.release"));
            return Act::Go;
        }
        let _ = std::fs::write(
            &progress,
            format!(
                "{p} visits={visits} elapsed_ms={}",
                started.elapsed().as_millis()
            ),
        );
        if p == target && visits == occurrence {
            std::fs::write(&ready, b"ready").unwrap();
            if sampled || epilogue {
                await_release(&ready);
                return if epilogue { Act::Fail } else { Act::Go };
            }
            // Bounded even if the controller fails. It normally kills us within milliseconds.
            std::thread::sleep(Duration::from_secs(CHILD_HOLD_S));
            panic!("controller did not kill the relay child");
        }
        Act::Go
    })));
    let ran = if tick_miss {
        maintenance.tick(&mut store)
    } else {
        maintenance.startup(&mut store)
    };
    if held_vacuum || epilogue {
        // The engine stops under this child's held statement, which then fails: stay alive for the SIGKILL.
        std::thread::sleep(Duration::from_secs(CHILD_HOLD_S));
        panic!("controller did not kill the relay child");
    }
    if let Err(e) = ran {
        panic!(
            "relay child failed at {:?}: {e:?}",
            maintenance.failed_step()
        );
    }
    if admission {
        crash::set_hook(None);
        let mut serving = maintenance
            .connect(
                std::path::Path::new(&socket),
                port,
                "postgres",
                "relay_serving",
            )
            .unwrap();
        serving.set_admission_hook(Some(Arc::new(move |stage| {
            if matches!(
                stage,
                sigrelay_relay_postgres::custody::Stage::Inserted { .. }
            ) {
                std::fs::write(&admission_ready, b"ready").unwrap();
                std::thread::sleep(Duration::from_secs(30));
                panic!("controller did not stop the admission child");
            }
            false
        })));
        let env = super::super::wire::envelope_with(
            999,
            0,
            maintenance.relay_time().unwrap() as u64 + 50_000,
            ABORT_CANARY,
        );
        let limits = sigrelay_relay_conformance::limits::unmetered();
        let route = super::super::custody::id(1, 0);
        let _ = serving.execute(Input::Submit(Admission {
            account: super::super::custody::id(3, 0),
            device: super::super::custody::id(4, 0),
            generation: 2,
            enrollment: [0; 16],
            route,
            envelope: &env,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, route),
        }));
    }
    panic!("requested crash point was not reached");
}

/// Fixture liveness bounds, not performance assertions (C8, AWS 44162067413). The capacity scale is for item
/// watchdogs only (scripts/lib/capacity.py), so these are sized for a slow 2-vCPU host on their own: a child holds
/// at a point until the controller acts, and the controller waits for a child to reach its point.
/// A fixed 25 s reach bound failed the second-segment catch-up on AWS (2 vCPU) and on a CPU-contended Mac while the
/// child was still progressing (r4-aws-repro-2: past its first reservation after 24.8 s). A child must now pass a
/// new crash point at least every `STALL_S` (the longest pointless stretch is one segment pre-burn of about 2^20
/// XIDs) and reach its point within `REACH_S`; the item watchdog stays the overall limit. No case asserts timing.
const CHILD_HOLD_S: u64 = 120;
const STALL_S: u64 = 120;
const REACH_S: u64 = 600;

fn await_release(ready: &str) {
    await_file(&format!("{ready}.release"));
}

fn await_file(path: &str) {
    let until = Instant::now() + Duration::from_secs(CHILD_HOLD_S);
    while !std::path::Path::new(path).exists() {
        assert!(Instant::now() < until, "controller did not release relay");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn kill_at(h: &mut H, point: &'static str, e: i64, w: i64) {
    kill_n(h, point, e, w, 1, 0);
}

fn kill_n(h: &mut H, point: &'static str, e: i64, w: i64, occurrence: u64, classes: i64) {
    let (mut child, ready) = start_relay(h, point, e, w, occurrence, classes, 0);
    // C8-ASTRA-05: in move context the old slot is the one RETIRING when the move's T1 has committed.
    let (point_only, probe) = match point.strip_prefix("probe:") {
        Some(p) => (p, true),
        None => (point, false),
    };
    let (base, old) = match point_only.strip_prefix("move:") {
        Some(base) => {
            let moved = ready.with_extension("moved");
            wait_for_relay(&mut child, &moved, "move.after_T1");
            let old = retiring_slot(h).expect("the move's T1 left its old slot RETIRING");
            std::fs::write(ready.with_extension("moved.release"), b"release").unwrap();
            (base, Some(old))
        }
        None => (point, None),
    };
    wait_for_relay(&mut child, &ready, point);
    if probe {
        // The first move whose T1 copied rows into the FREE head (its file grew by the uncommitted inserts).
        while free_head(h).1 == 0 {
            std::fs::remove_file(&ready).unwrap();
            std::fs::write(ready.with_extension("release"), b"release").unwrap();
            wait_for_relay(&mut child, &ready, point);
        }
    }
    if let Some(old) = old {
        if base == "canon.after_Tm" {
            assert_eq!(last_freed(h).0, old, "Tm freed the move's old slot");
        } else {
            assert_eq!(
                retiring_slot(h),
                Some(old),
                "{base} is the move's old slot's"
            );
        }
    }
    if base == "admission" {
        h.update("CHECKPOINT");
        assert!(
            super::super::scanner::scan(&h.c.folder, &[ABORT_CANARY.to_vec()])[0] > 0,
            "in-flight admission physical positive control"
        );
    }
    if base.starts_with("mid_") {
        freeze_mid_burn(h, &ready, base, &mut child);
    }
    let release = ready.with_extension("release");
    let mut held = None;
    let mut lock = None;
    let mut truncated = None;
    // A foreign hold kept across the crash; the engine's immediate stop ends its sessions.
    match base {
        "tv.before_truncation" | "tv.after_truncation" => {
            let connect = superuser(&h.c);
            let mut hold = StatsHold::take(connect(), connect());
            if let Some(old) = old {
                assert_eq!(hold.at.slot, old, "Tv runs on the move's old slot");
            }
            std::fs::write(&release, b"release").unwrap();
            if base == "tv.before_truncation" {
                hold.await_truncating();
            } else {
                hold.await_truncated();
            }
            truncated = Some((base, hold.at.clone()));
            held = Some(hold);
        }
        "epilogue.second_vacuum" => lock = Some(hold_second_epilogue(superuser(&h.c)(), &release)),
        _ => {}
    }
    crash_relay(h, child);
    drop((held, lock));
    match truncated {
        // Redo replayed the truncation record; nothing wrote the heap statistics.
        Some(("tv.after_truncation", at)) => {
            assert_truncated_and_stale(&mut h.c.sql("postgres"), &at)
        }
        // The crash came before the truncation record: the pages and the pre-Tv statistics are intact.
        Some((_, at)) => assert_not_truncated(&mut h.c.sql("postgres"), &at),
        None => {}
    }
}

/// C8-OPUS-04, crash inside the failure epilogue's second catalog VACUUM (3.5). The child fails just before the
/// per-block VACUUM; this foreign session holds pg_class, cancels the epilogue's first VACUUM and returns while the
/// second one waits. Recovery then starts with `catalog_dirty` set (maintenance.rs, R0).
fn hold_second_epilogue(mut sql: postgres::Client, release: &std::path::Path) -> postgres::Client {
    sql.batch_execute(
        "BEGIN; SET LOCAL idle_in_transaction_session_timeout=0; SET LOCAL transaction_timeout=0; \
         LOCK TABLE pg_class IN ACCESS EXCLUSIVE MODE",
    )
    .unwrap();
    std::fs::write(release, b"release").unwrap();
    let until = Instant::now() + Duration::from_secs(60);
    let mut first: Option<String> = None;
    loop {
        sql.batch_execute("SELECT pg_stat_clear_snapshot()")
            .unwrap();
        let row = sql
            .query_opt(
                "SELECT pid, query_start::text FROM pg_stat_activity WHERE usename = 'relay_maintenance' \
                 AND state = 'active' AND query LIKE 'VACUUM%pg_class%' AND wait_event_type = 'Lock' \
                 AND pg_backend_pid() = ANY (pg_blocking_pids(pid))",
                &[],
            )
            .unwrap();
        if let Some(row) = row {
            let started: String = row.get(1);
            match &first {
                None => {
                    let pid: i32 = row.get(0);
                    let sent: bool = sql
                        .query_one("SELECT pg_cancel_backend($1)", &[&pid])
                        .unwrap()
                        .get(0);
                    assert!(sent, "the epilogue's first VACUUM was cancelled");
                    first = Some(started);
                }
                Some(earlier) if *earlier != started => return sql,
                Some(_) => {}
            }
        }
        assert!(
            Instant::now() < until,
            "the epilogue's second catalog VACUUM did not wait"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn start_relay(
    h: &H,
    point: &'static str,
    e: i64,
    w: i64,
    occurrence: u64,
    classes: i64,
    age_limit: u64,
) -> (RelayChild, std::path::PathBuf) {
    let ready = h.c.folder.join("c8-ready");
    let log = ready.with_extension("log");
    for file in [
        &ready,
        &ready.with_extension("prepared"),
        &ready.with_extension("release"),
        &ready.with_extension("progress"),
        &ready.with_extension("moved"),
        &ready.with_extension("moved.release"),
        &log,
    ] {
        match std::fs::remove_file(file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => panic!("stale relay fixture marker: {e}"),
        }
    }
    // The child's libtest output goes to its own file, never into this suite's result lines.
    let output = std::fs::File::create(&log).unwrap();
    let serial = support::listener::serial();
    let child = RelayChild(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "recovery::process::relay_child",
                "--nocapture",
            ])
            .env("C8_AGE_LIMIT", age_limit.to_string())
            .env("C8_CLASSES", classes.to_string())
            .env("C8_OCCURRENCE", occurrence.to_string())
            .env("C8_E", e.to_string())
            .env("C8_W", w.to_string())
            .env("C8_SOCKET", &h.c.socket)
            .env("C8_PORT", h.c.port.to_string())
            .env("C8_POINT", point)
            .env("C8_READY", &ready)
            .stdout(output.try_clone().unwrap())
            .stderr(output)
            .spawn()
            .unwrap(),
    );
    drop(serial);
    (child, ready)
}

fn wait_for_relay(child: &mut RelayChild, ready: &std::path::Path, point: &str) {
    let from = Instant::now();
    let until = from + Duration::from_secs(REACH_S);
    let progress = ready.with_extension("progress");
    let (mut last, mut moved) = (String::new(), Instant::now());
    while !ready.exists() {
        let now = std::fs::read_to_string(&progress).unwrap_or_default();
        if now != last {
            (last, moved) = (now, Instant::now());
        }
        let exited = child.0.try_wait().unwrap();
        let stalled = moved.elapsed() >= Duration::from_secs(STALL_S);
        if exited.is_some() || stalled || Instant::now() >= until {
            let why = if exited.is_some() {
                "exited before"
            } else if stalled {
                "stalled before"
            } else {
                "did not reach"
            };
            panic!(
                "relay child {why} {point} after {} ms; {}",
                from.elapsed().as_millis(),
                child_detail(ready)
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    eprintln!(
        "C8 relay child reached {point} after {} ms",
        from.elapsed().as_millis()
    );
}

/// The child's last progress record and the tail of its own output (fixture labels and libtest text only).
fn child_detail(ready: &std::path::Path) -> String {
    let progress =
        std::fs::read_to_string(ready.with_extension("progress")).unwrap_or_else(|_| "none".into());
    let log = std::fs::read_to_string(ready.with_extension("log")).unwrap_or_default();
    let tail: Vec<&str> = log.lines().rev().take(12).collect();
    let tail: Vec<&str> = tail.into_iter().rev().collect();
    format!(
        "child progress: {progress}; child output tail: {}",
        tail.join(" | ")
    )
}

fn crash_relay(h: &H, mut child: RelayChild) {
    let folder = h.c.folder.to_str().unwrap();
    let stopped = support::cluster_py_serial(&["stop", folder, "immediate"]);
    assert!(stopped.status.success());
    child.0.kill().unwrap();
    let status = child.0.wait().unwrap();
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(status.signal(), Some(9), "relay was killed with SIGKILL");
    drop(child);
    h.c.control("restart");
}

#[cfg(target_os = "macos")]
const STOP: i32 = 17;
#[cfg(not(target_os = "macos"))]
const STOP: i32 = 19;

fn signal_fixture_process(pid: i32, signal: i32) -> bool {
    assert!(
        pid > 1,
        "only an identified fixture process may be signalled"
    );
    unsafe extern "C" {
        #[link_name = "kill"]
        fn posix_signal(pid: i32, signal: i32) -> i32;
    }
    // SAFETY: POSIX kill takes two C ints and no pointers. Callers identify a child
    // or backend of this fixture's private cluster. Direct delivery avoids spawning
    // a shell after observing the short in-gate burn window. Test binary only.
    unsafe { posix_signal(pid, signal) == 0 }
}

fn freeze_mid_burn(h: &H, ready: &std::path::Path, point: &str, child: &mut RelayChild) {
    let mut sql = h.c.sql("postgres");
    let row = sql.query_one("SELECT att_end, pg_snapshot_xmax(pg_current_snapshot())::text::int8 FROM \
        (SELECT gen, att_end FROM relay_maint.round_a UNION ALL SELECT gen, att_end FROM relay_maint.round_b) r \
        ORDER BY gen DESC LIMIT 1", &[]).unwrap();
    let end: i64 = row.get(0);
    let initial: i64 = row.get(1);
    let target = match point {
        "mid_preburn" => end - 8192,
        // The positioned block after the one the child paused in: the first position `base + 64 + k·8192` above the
        // observed NextXID (C8TWIN-D2: the startup's head canonicalization is block 0, so it is no longer fixed).
        "mid_segment_burn" => {
            let first = end - (1 << 20) + 64;
            first + ((initial - first).div_euclid(8192) + 1) * 8192
        }
        _ => end - (1 << 20) + 64,
    };
    std::fs::write(ready.with_extension("release"), b"release").unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    let pid = loop {
        let row = sql
            .query_opt(
                "SELECT pid, pg_snapshot_xmax(pg_current_snapshot())::text::int8 \
            FROM pg_stat_activity WHERE usename='relay_maintenance' AND state='active' \
            AND query LIKE 'CALL relay.relay_burn(%'",
                &[],
            )
            .unwrap();
        if let Some(row) = row {
            let n: i64 = row.get(1);
            if initial < n && n < target {
                break row.get::<_, i32>(0);
            }
        }
        assert!(Instant::now() < until, "did not observe a partial burn");
        std::thread::yield_now();
    };
    // The active CALL and strictly interior NextXID above are the measured prefix.
    // Do not issue SQL after stopping a backend: it could hold a shared engine lock.
    assert!(signal_fixture_process(child.0.id() as i32, STOP));
    assert!(signal_fixture_process(pid, 9));
}

/// Elapsed `E` of the prepared matrix state, after its first deadline.
pub(super) const PREPARED_ELAPSED: i64 = 3_600_001;

/// The matrix's prepared state: two admitted messages, an existing miss and a forward wall step already adopted.
pub(super) fn prepared(host: &Arc<TestHost>) -> H {
    let mut h = H::with_host(Config::default(), 2, DAY, host.clone());
    h.set_clock(h.m.relay_time().unwrap().try_into().unwrap());
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    h.submit(&mut s, 1, 2).unwrap();
    drop(s);
    host.advance(PREPARED_ELAPSED);
    host.step_wall(host.wall() + 1_234);
    h.tick().unwrap();
    h
}

fn process_case(point: &'static str) {
    report_failures_early();
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = prepared(&host);
    let prepared_elapsed = PREPARED_ELAPSED;
    let before = durable(&h);
    assert!(before.missed > 0, "fixture has an existing miss");
    let digest = mutable_digest(&h);
    let elapsed = if point == "r1b.after_miss" {
        3_600_001
    } else {
        W
    };
    host.advance(elapsed);
    let returned = h.m.relay_time().unwrap();
    h.owner = None;
    // C8D2-ASTRA-03: a fresh startup's first canonicalization is now the FIFO head's (C8TWIN-D2); the plain canon.*
    // points keep their original target, the second canonicalization (the expiry of an ended window).
    let occurrence = if point.starts_with("canon.") { 2 } else { 1 };
    kill_n(
        &mut h,
        point,
        10_000 + prepared_elapsed + elapsed,
        host.wall(),
        occurrence,
        0,
    );
    let interrupted = durable(&h);
    let interrupted_end = point.starts_with("mid_").then(|| reservation_state(&h).0);
    assert_eq!(
        interrupted.seq,
        before.seq + i64::from(point == "final.after_commit")
    );
    host.advance(3_600_001);
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    let from = h.m.block_timings().len();
    let watch = watch_closed(h.m.gate().clone());
    let recovered = h.startup();
    crash::set_hook(None);
    assert_recovered(&h, recovered);
    if let Some(end) = interrupted_end {
        assert_recovery_positions(&h, end, from);
    }
    assert!(!watch.open_after.get());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    assert!(h.m.relay_time().unwrap() >= returned);
    let after = durable(&h);
    assert_eq!(after.seq, interrupted.seq + 1);
    assert_eq!(after.missed, before.missed + 1, "deadline counted once");
    if interrupted.marker.0 > 0 {
        let table = sigrelay_relay_postgres::REWRITE[(interrupted.marker.0 - 1) as usize];
        let expected = format!("mutable.{table}.phase{}", interrupted.marker.1 + 1);
        assert_eq!(
            mutable_points(&watch).first().copied(),
            Some(expected.as_str())
        );
    }
    assert_eq!(after.marker, (0, 0));
    assert_eq!(
        (after.round_tables, after.map_tables, after.retiring),
        (1, 1, 0)
    );
    assert!(mutable_digest(&h) == digest, "mutable contents changed");
    let mut s = h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
    assert_eq!(fetch(&mut s, 1, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn lowered_age_stop_refuses_recovery_after_a_reservation_crash() {
    report_failures_early();
    use sigrelay_relay_postgres::round::xid::{RESERVE, SEG};
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 1, DAY, host.clone());
    let before = durable(&h);
    let (end, _) = reservation_state(&h);
    let limit = age_limit(&h, end, 1);
    h.owner = None;
    let (mut child, ready) =
        start_relay(&h, "reserve.after_commit", 10_000, host.wall(), 1, 0, limit);
    wait_for_relay(&mut child, &ready, "reserve.after_commit");
    let (reserved, live_n) = reservation_state(&h);
    assert_eq!(reserved, end + SEG);
    assert_eq!(live_n, end - RESERVE + 1, "the in-gate burn never ran");
    crash_relay(&h, child);
    let (durable_end, n) = reservation_state(&h);
    assert_eq!(durable_end, reserved);
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    let _reset = AgeReset::lower(limit);
    assert_age_refusal(&mut h, before, reserved, n);
}

#[test]
fn tick_miss_after_commit() {
    report_failures_early();
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 1, DAY, host.clone());
    h.owner = None;
    let (mut child, ready) = start_relay(&h, "miss.after_commit", 10_000, host.wall(), 1, 0, 0);
    wait_for_relay(
        &mut child,
        &ready.with_extension("prepared"),
        "tick preparation",
    );
    let before = durable(&h);
    std::fs::write(ready.with_extension("release"), b"release").unwrap();
    wait_for_relay(&mut child, &ready, "miss.after_commit");
    crash_relay(&h, child);
    let interrupted = durable(&h);
    assert_eq!(
        (interrupted.seq, interrupted.missed),
        (before.seq, before.missed + 1)
    );
    host.advance(3_600_001);
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    let watch = watch_closed(h.m.gate().clone());
    let recovered = h.startup();
    crash::set_hook(None);
    assert_recovered(&h, recovered);
    assert!(!watch.open_after.get());
    assert!(h.m.healthy());
    let after = durable(&h);
    assert_eq!(
        (after.seq, after.missed),
        (before.seq + 1, before.missed + 1)
    );
}

macro_rules! cases {
    ($($name:ident => $point:literal),* $(,)?) => {
        $(#[test] fn $name() { process_case($point); })*
    };
}

cases! {
    startup_after_r1a => "startup.after_r1a",
    r1b_after_miss => "r1b.after_miss",
    r1b_baseline_before_commit => "r1b.baseline_before_commit",
    r1b_after_baseline => "r1b.after_baseline",
    startup_sweep_before_commit => "sweep.before_commit",
    startup_sweep_after_commit => "sweep.after_commit",
    segment_before_preburn => "segment.before_preburn",
    segment_after_preburn => "segment.after_preburn",
    reserve_after_commit => "reserve.after_commit",
    burn_after => "burn.after",
    block_before_catalog_vacuum => "block.before_catalog_vacuum",
    mutable_devices_phase1 => "mutable.devices.phase1",
    mutable_devices_phase2 => "mutable.devices.phase2",
    mutable_devices_phase3 => "mutable.devices.phase3",
    mutable_devices_phase4 => "mutable.devices.phase4",
    mutable_devices_phase5 => "mutable.devices.phase5",
    mutable_directions_phase1 => "mutable.directions.phase1",
    mutable_directions_phase2 => "mutable.directions.phase2",
    mutable_directions_phase3 => "mutable.directions.phase3",
    mutable_directions_phase4 => "mutable.directions.phase4",
    mutable_directions_phase5 => "mutable.directions.phase5",
    mutable_entitlements_phase1 => "mutable.entitlements.phase1",
    mutable_entitlements_phase2 => "mutable.entitlements.phase2",
    mutable_entitlements_phase3 => "mutable.entitlements.phase3",
    mutable_entitlements_phase4 => "mutable.entitlements.phase4",
    mutable_entitlements_phase5 => "mutable.entitlements.phase5",
    mutable_replay_phase1 => "mutable.replay.phase1",
    mutable_replay_phase2 => "mutable.replay.phase2",
    mutable_replay_phase3 => "mutable.replay.phase3",
    mutable_replay_phase4 => "mutable.replay.phase4",
    mutable_replay_phase5 => "mutable.replay.phase5",
    move_in_t1 => "move.in_T1",
    sigkill_at_move_commit_recovers => "move.after_T1",
    canon_before_td => "canon.before_Td",
    canon_after_td => "canon.after_Td",
    canon_in_tr => "canon.in_Tr",
    canon_after_tr => "canon.after_Tr",
    canon_after_tv => "canon.after_Tv",
    canon_after_postcheck => "canon.after_postcheck",
    canon_after_tm => "canon.after_Tm",
    mappair_after_q1 => "mappair.after_Q1",
    mappair_after_q2 => "mappair.after_Q2",
    mappair_after_q3 => "mappair.after_Q3",
    roundpair_after_q1 => "roundpair.after_Q1",
    roundpair_after_q2 => "roundpair.after_Q2",
    roundpair_after_q3 => "roundpair.after_Q3",
    final_before_commit => "final.before_commit",
    final_after_commit => "final.after_commit",
}

fn reservation_repeated(point: &'static str, crash_engine: bool) {
    report_failures_early();
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 1, DAY, host.clone());
    let before = durable(&h);
    // The deadline passes before the first interruption, so each R1b sees one miss to count.
    host.advance(PREPARED_ELAPSED);
    for i in 1..=5 {
        host.advance(1_000);
        h.owner = None;
        if crash_engine {
            kill_at(
                &mut h,
                point,
                10_000 + PREPARED_ELAPSED + i * 1_000,
                host.wall(),
            );
        } else {
            h.m = Maintenance::with_config(config());
            h.m.set_test_host(host.clone());
            let fired = Rc::new(Cell::new(false));
            let f = fired.clone();
            crash::set_hook(Some(Box::new(move |p| {
                if p == point && !f.get() {
                    f.set(true);
                    Act::Fail
                } else {
                    Act::Go
                }
            })));
            let result = h.startup();
            crash::set_hook(None);
            assert!(fired.get());
            assert!(result.is_err());
        }
        let row =
            h.c.sql("postgres")
                .query_one(
                    "SELECT att_end, pg_snapshot_xmax(pg_current_snapshot())::text::int8 FROM \
             (SELECT gen, att_end FROM relay_maint.round_a UNION ALL \
             SELECT gen, att_end FROM relay_maint.round_b) r ORDER BY gen DESC LIMIT 1",
                    &[],
                )
                .unwrap();
        let end: i64 = row.get(0);
        let n: i64 = row.get(1);
        assert!(n < end - 64, "reservation survived crash {i}");
        assert!(
            end - n <= (1 << 20) + 8192 + 64,
            "unbounded recovery distance at {i}"
        );
        let interrupted = durable(&h);
        assert_eq!(interrupted.seq, before.seq, "no final commit at {i}");
        assert_eq!(
            interrupted.missed,
            before.missed + 1,
            "deadline counted once by interruption {i}"
        );
    }
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    h.owner = None;
    h.startup().unwrap();
    assert!(h.m.healthy());
    assert_eq!(durable(&h).missed, before.missed + 1, "no repeated miss");
}

#[test]
fn five_crashes_before_preburn() {
    reservation_repeated("segment.before_preburn", true);
}
#[test]
fn five_crashes_after_preburn() {
    reservation_repeated("segment.after_preburn", true);
}
#[test]
fn five_crashes_after_reservation() {
    reservation_repeated("reserve.after_commit", true);
}
#[test]
fn five_failures_before_preburn_without_restart() {
    reservation_repeated("segment.before_preburn", false);
}
#[test]
fn five_failures_after_preburn_without_restart() {
    reservation_repeated("segment.after_preburn", false);
}
#[test]
fn five_failures_after_reservation_without_restart() {
    reservation_repeated("reserve.after_commit", false);
}

fn second_segment(crash_engine: bool) {
    report_failures_early();
    let cfg = Config {
        menu: (1..=20).map(|k| k * W).collect(),
        ..config()
    };
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(cfg.clone(), 1, W, host.clone());
    let before = durable(&h);
    let end_before = h.m.xid_record().unwrap().0;
    host.advance(30 * W);
    h.owner = None;
    if crash_engine {
        kill_n(
            &mut h,
            "reserve.after_commit",
            10_000 + 30 * W,
            host.wall(),
            2,
            20,
        );
    } else {
        let visits = Rc::new(Cell::new(0));
        let count = visits.clone();
        crash::set_hook(Some(Box::new(move |p| {
            if p == "reserve.after_commit" {
                count.set(count.get() + 1);
                if count.get() == 2 {
                    return Act::Fail;
                }
            }
            Act::Go
        })));
        let result = h.startup();
        crash::set_hook(None);
        assert!(result.is_err());
        assert!(visits.get() >= 2);
    }
    let end: i64 =
        h.c.sql("postgres")
            .query_one(
                "SELECT att_end FROM (SELECT gen, att_end FROM relay_maint.round_a UNION ALL \
         SELECT gen, att_end FROM relay_maint.round_b) r ORDER BY gen DESC LIMIT 1",
                &[],
            )
            .unwrap()
            .get(0);
    assert!(end as u64 >= end_before + 2 * (1 << 20));
    assert_eq!(durable(&h).seq, before.seq);
    h.owner = None;
    h.m = Maintenance::with_config(cfg);
    h.m.set_test_host(host);
    h.startup().unwrap();
    assert!(h.m.healthy());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    assert_eq!(durable(&h).marker, (0, 0));
}

#[test]
fn a_crash_in_the_second_segment_of_catch_up_recovers() {
    second_segment(true);
}
#[test]
fn a_failure_in_the_second_segment_of_catch_up_recovers_without_restart() {
    second_segment(false);
}

#[test]
fn crash_mid_segment_start_preburn() {
    process_case("mid_preburn");
}
#[test]
fn crash_mid_in_gate_burn() {
    process_case("mid_gate_burn");
}

fn second_crash(first: &'static str, second: &'static str) {
    report_failures_early();
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 1, DAY, host.clone());
    let before = durable(&h);
    h.owner = None;
    host.advance(W);
    kill_at(&mut h, first, 10_000 + W, host.wall());
    host.advance(1_000);
    kill_at(&mut h, second, 11_000 + W, host.wall());
    assert_eq!(durable(&h).seq, before.seq);
    h.owner = None;
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    let watch = watch_closed(h.m.gate().clone());
    let result = h.startup();
    crash::set_hook(None);
    assert_recovered(&h, result);
    assert!(!watch.open_after.get());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    let after = durable(&h);
    assert_eq!(after.seq, before.seq + 1);
    assert_eq!(
        (after.marker, after.round_tables, after.map_tables),
        ((0, 0), 1, 1)
    );
}

#[test]
fn second_crash_after_r2_record_q3() {
    second_crash("roundpair.after_Q2", "r2.after_stale_record_q3");
}
#[test]
fn second_crash_after_r2_map_q3() {
    second_crash("mappair.after_Q2", "r2.after_stale_map_q3");
}
#[test]
fn second_crash_during_marker_completion() {
    second_crash("mutable.directions.phase3", "mutable.directions.phase4");
}

const ABORT_CANARY: &[u8] = b"C8-public-aborted-admission-00001";

fn abort_deadline(crash_engine: bool) {
    report_failures_early();
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 1, DAY, host.clone());
    if crash_engine {
        h.owner = None;
        kill_at(&mut h, "admission", 10_000, host.wall());
    } else {
        let mut s = h.serving();
        s.set_admission_hook(super::super::custody::hook(|stage| {
            matches!(
                stage,
                sigrelay_relay_postgres::custody::Stage::Inserted { .. }
            )
        }));
        assert!(h.tx.submit_with(&mut s, 0, 0, ABORT_CANARY).is_err());
        drop(s);
        h.update("CHECKPOINT");
        assert!(
            super::super::scanner::scan(&h.c.folder, &[ABORT_CANARY.to_vec()])[0] > 0,
            "aborted admission physical positive control"
        );
    }
    host.advance(3_600_001);
    h.owner = None;
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    h.startup().unwrap();
    h.update("CHECKPOINT");
    assert_eq!(
        super::super::scanner::scan(&h.c.folder, &[ABORT_CANARY.to_vec()])[0],
        0,
        "aborted admission remained at its deadline"
    );
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    let mut s = h.serving();
    assert!(fetch(&mut s, 0, 0, 64).unwrap().0.is_empty());
}

#[test]
fn an_in_flight_admission_crash_leaves_no_canary_at_its_deadline() {
    abort_deadline(true);
}
#[test]
fn an_aborted_admission_without_restart_leaves_no_canary_at_its_deadline() {
    abort_deadline(false);
}

#[test]
fn crash_mid_segment_burn() {
    process_case("mid_segment_burn");
}

/// Tv's block before its VACUUM statement is sent (C8-ASTRA-03: not mid-Tv; that is the case below).
#[test]
fn crash_before_tvs_vacuum_statement() {
    process_case("tv.before");
}

/// C8-ASTRA-03: mid-Tv before the truncation record. VACUUM has cleaned the heap and retries its truncation lock
/// against the slot hold; the file still has its pages and pg_class is unwritten, before and after the crash.
#[test]
fn crash_inside_tv_before_its_truncation_record() {
    process_case("tv.before_truncation");
}

/// C8-OPUS-02: mid-Tv after the truncation record, with the slot file truncated and its statistics stale (`StatsHold`).
#[test]
fn crash_inside_tv_after_its_truncation_record() {
    process_case("tv.after_truncation");
}

/// C8-OPUS-04: the second failure inside the epilogue, as an engine crash.
#[test]
fn crash_inside_the_second_epilogue_vacuum() {
    process_case("epilogue.second_vacuum");
}

/// C8-OPUS-04: a second crash inside R2's re-entry of an in-flight canonicalization (3.7: the whole sequence from Td
/// at a new position). Both crashes hit the same RETIRING slot; a third startup completes it.
fn second_crash_in_canonicalization(first: &'static str, second: &'static str) {
    report_failures_early();
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = prepared(&host);
    let before = durable(&h);
    let digest = mutable_digest(&h);
    host.advance(W);
    h.owner = None;
    // C8TWIN-D2: a fresh startup's first canonicalization is the FIFO head's (FREE, not RETIRING); the first crash
    // goes into the second, the expiry canonicalization of a RETIRING slot (a Tv point arms after the head's Tm).
    let occurrence = if first.starts_with("canon.") { 2 } else { 1 };
    kill_n(
        &mut h,
        first,
        10_000 + PREPARED_ELAPSED + W,
        host.wall(),
        occurrence,
        0,
    );
    let slot = retiring_slot(&h).expect("the first crash is inside a canonicalization");
    host.advance(1_000);
    kill_at(&mut h, second, 11_000 + PREPARED_ELAPSED + W, host.wall());
    assert_eq!(
        retiring_slot(&h),
        Some(slot),
        "the second crash is inside the same slot's re-entry"
    );
    assert_eq!(durable(&h).seq, before.seq);
    host.advance(PREPARED_ELAPSED);
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    let watch = watch_closed(h.m.gate().clone());
    let result = h.startup();
    crash::set_hook(None);
    assert_recovered(&h, result);
    assert!(!watch.open_after.get());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    let after = durable(&h);
    assert_eq!(after.seq, before.seq + 1);
    assert_eq!(after.missed, before.missed + 1, "deadline counted once");
    assert_eq!(
        (
            after.marker,
            after.round_tables,
            after.map_tables,
            after.retiring
        ),
        ((0, 0), 1, 1, 0)
    );
    assert!(mutable_digest(&h) == digest, "mutable contents changed");
    let mut s = h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
    assert_eq!(fetch(&mut s, 1, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn second_crash_in_canonicalization_reentry_after_td() {
    second_crash_in_canonicalization("canon.after_Td", "canon.after_Tr");
}

#[test]
fn second_crash_in_canonicalization_reentry_after_truncation() {
    second_crash_in_canonicalization("tv.after_truncation", "canon.after_Tv");
}

/// C8-ASTRA-05: every canonicalization boundary of a move's own old slot, armed after that move's T1 commits; the
/// controller checks the slot identity at the boundary (`kill_n`).
macro_rules! move_cases {
    ($($name:ident => $point:literal),* $(,)?) => {
        $(#[test] fn $name() { process_case($point); })*
    };
}

move_cases! {
    move_canon_before_td => "move:canon.before_Td",
    move_canon_after_td => "move:canon.after_Td",
    move_canon_in_tr => "move:canon.in_Tr",
    move_canon_after_tr => "move:canon.after_Tr",
    move_tv_before_its_truncation_record => "move:tv.before_truncation",
    move_tv_after_its_truncation_record => "move:tv.after_truncation",
    move_canon_after_tv => "move:canon.after_Tv",
    move_canon_after_postcheck => "move:canon.after_postcheck",
    move_canon_after_tm => "move:canon.after_Tm",
}

/// C8-ASTRA-04: a crash inside a move's T1 leaves aborted tuples in the FREE head; a second crash inside that head's
/// R2 cleanup (after its Tr: the head's index was rebuilt, so the cleanup that ran was this head's), then a third
/// startup restores the pool with both messages.
#[test]
fn second_crash_in_a_dirty_free_heads_cleanup() {
    report_failures_early();
    let host = TestHost::new(10_000, T0 as i64);
    let mut h = prepared(&host);
    // A message admitted now, after the prepared cut, lies on the next round's frontier, so a move copies its row.
    h.set_clock(h.m.relay_time().unwrap().try_into().unwrap());
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    let before = durable(&h);
    let digest = mutable_digest(&h);
    host.advance(W);
    h.owner = None;
    kill_at(
        &mut h,
        "probe:move.in_T1",
        10_000 + PREPARED_ELAPSED + W,
        host.wall(),
    );
    let (head, heap) = free_head(&h);
    let index = index_file_bytes(&mut h.c.sql("postgres"), head);
    // Dirty as startup decides it (`canon::reentry`): heap or index not canonical (0 / 8192 bytes).
    assert!(
        heap > 0 || index != 8192,
        "T1's aborted tuples left the FREE head dirty: heap {heap}, index {index}"
    );
    assert_eq!(
        retiring_slot(&h),
        None,
        "an aborted T1 leaves no RETIRING slot"
    );
    let key = slot_key(&mut h.c.sql("postgres"), head).0;
    host.advance(1_000);
    kill_at(
        &mut h,
        "canon.after_Tr",
        11_000 + PREPARED_ELAPSED + W,
        host.wall(),
    );
    assert_eq!(free_head(&h).0, head, "the head is still the dirty head");
    assert_ne!(
        slot_key(&mut h.c.sql("postgres"), head).0 .0,
        key.0,
        "the second crash was in this head's cleanup"
    );
    assert_eq!(durable(&h).seq, before.seq);
    host.advance(PREPARED_ELAPSED);
    h.m = Maintenance::with_config(config());
    h.m.set_test_host(host);
    let watch = watch_closed(h.m.gate().clone());
    let result = h.startup();
    crash::set_hook(None);
    assert_recovered(&h, result);
    assert!(!watch.open_after.get());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    // The rerun move may take the cleaned head as its new slot; whichever slot heads FREE now is canonical.
    assert_eq!(free_head(&h).1, 0, "the FREE head is canonical again");
    let after = durable(&h);
    assert_eq!(after.seq, before.seq + 1);
    assert_eq!(after.missed, before.missed + 1, "deadline counted once");
    assert_eq!(
        (
            after.marker,
            after.round_tables,
            after.map_tables,
            after.retiring
        ),
        ((0, 0), 1, 1, 0)
    );
    assert!(mutable_digest(&h) == digest, "mutable contents changed");
    let mut s = h.serving();
    assert_eq!(
        fetch(&mut s, 0, 0, 64).unwrap().0.len(),
        2,
        "both queue-0 messages survive"
    );
    assert_eq!(fetch(&mut s, 1, 0, 64).unwrap().0.len(), 1);
}
