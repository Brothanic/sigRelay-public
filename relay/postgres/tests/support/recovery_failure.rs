//! C8 no-restart matrix: same Maintenance and Store recover through startup.
//! Twin crash assertions remain dependent on C7b's crash oracle API.
use super::*;

fn failure_case(point: &'static str) {
    report_failures_early();
    let host = sigrelay_relay_postgres::maintenance::TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 2, DAY, host.clone());
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    h.submit(&mut s, 1, 2).unwrap();
    drop(s);
    let prepared_elapsed = 3_600_001;
    host.advance(prepared_elapsed);
    host.step_wall(host.wall() + 1_234);
    h.tick().unwrap();
    let before = durable(&h);
    assert!(before.missed > 0, "fixture has an existing miss");
    let digest = mutable_digest(&h);
    let server: String =
        h.c.sql("postgres")
            .query_one("SELECT pg_postmaster_start_time()::text", &[])
            .unwrap()
            .get(0);
    let returned = h.m.relay_time().unwrap();
    assert_eq!(
        returned,
        T0 as i64 + prepared_elapsed + 1_234,
        "forward wall step was adopted"
    );
    host.advance(W);
    let fired = arm_failure_at(&h, point);
    let failed = h.tick();
    crash::set_hook(None);
    assert!(fired(), "unreached failure point {point}");
    assert!(failed.is_err(), "failure was swallowed at {point}");
    let interrupted = durable(&h);
    assert_eq!(
        interrupted.seq,
        before.seq + i64::from(point == "final.after_commit")
    );
    assert_eq!(interrupted.missed, before.missed);
    host.advance(3_600_001);
    let watch = watch_closed(h.m.gate().clone());
    let recovered = h.startup();
    crash::set_hook(None);
    assert_recovered(&h, recovered);
    assert!(
        !watch.open_after.get(),
        "serving opened before R5 at {point}"
    );
    assert!(h.m.healthy());
    assert!(h.m.relay_time().unwrap() >= returned);
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
    let after = durable(&h);
    assert_eq!(after.seq, interrupted.seq + 1);
    assert_eq!(
        after.missed,
        before.missed + 1,
        "recovery deadline counted once"
    );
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
    let now: String =
        h.c.sql("postgres")
            .query_one("SELECT pg_postmaster_start_time()::text", &[])
            .unwrap()
            .get(0);
    assert!(server == now, "engine restarted");
    let mut s = h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
    assert_eq!(fetch(&mut s, 1, 0, 64).unwrap().0.len(), 1);
}

macro_rules! cases {
    ($($name:ident => $point:literal),* $(,)?) => {
        $(#[test] fn $name() { failure_case($point); })*
    };
}

cases! {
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
    move_after_t1 => "move.after_T1",
    canon_before_td => "canon.before_Td",
    canon_after_td => "canon.after_Td",
    canon_in_tr => "canon.in_Tr",
    canon_after_tr => "canon.after_Tr",
    canon_after_tv => "canon.after_Tv",
    canon_tv_before_its_truncation_record => "tv.before_truncation",
    canon_tv_after_its_truncation_record => "tv.after_truncation",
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
    // C8-ASTRA-05: each boundary of a move's own old slot, armed after its T1, with the slot identity checked.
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

#[test]
fn a_passing_backend_check_resets_the_worker_refusal_counter() {
    report_failures_early();
    use sigrelay_relay_postgres::maintenance::OperatorState;
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    // Two refusals, a passing check, then two more: neither pair may latch.
    let log = worker_seam(|n| n <= 2 || (4..=5).contains(&n));
    let _ = h.tick();
    let _ = h.tick();
    clear_seams();
    let log = log.borrow();
    let checks: Vec<_> = log
        .iter()
        .copied()
        .filter(|p| p.starts_with("check:"))
        .collect();
    assert!(checks.starts_with(&["check:worker", "check:worker", "check:pass", "check:worker"]));
    assert_ne!(h.m.operator_state(), Some(OperatorState::Worker));
    h.startup().unwrap();
    assert!(h.m.healthy());
}

fn r2_completion_failure(pair: &'static str, completion: &'static str) {
    report_failures_early();
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    let first = Rc::new(Cell::new(false));
    let f = first.clone();
    crash::set_hook(Some(Box::new(move |p| {
        if p == pair && !f.get() {
            f.set(true);
            Act::Fail
        } else {
            Act::Go
        }
    })));
    assert!(h.tick().is_err());
    crash::set_hook(None);
    assert!(first.get());
    let second = Rc::new(Cell::new(false));
    let f = second.clone();
    crash::set_hook(Some(Box::new(move |p| {
        if p == completion && !f.get() {
            f.set(true);
            Act::Fail
        } else {
            Act::Go
        }
    })));
    let result = h.startup();
    crash::set_hook(None);
    assert!(second.get(), "R2 completion not reached");
    assert!(result.is_err());
    assert!(!h.m.gate().is_open());
    h.startup().unwrap();
    assert!(h.m.healthy());
    let after = durable(&h);
    assert_eq!((after.round_tables, after.map_tables), (1, 1));
}

#[test]
fn r2_record_completion_fails_without_restart() {
    r2_completion_failure("roundpair.after_Q2", "r2.after_stale_record_q3");
}

#[test]
fn r2_map_completion_fails_without_restart() {
    r2_completion_failure("mappair.after_Q2", "r2.after_stale_map_q3");
}

fn startup_failure(point: &'static str) {
    report_failures_early();
    let mut h = H::new(Config::default(), 1, DAY);
    h.m.advance_elapsed(3_600_001);
    h.tick().unwrap();
    let before = durable(&h);
    assert!(before.missed > 0);
    let returned = h.m.relay_time().unwrap();
    h.m.advance_elapsed(3_600_001);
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
    assert!(fired.get(), "startup point not reached: {point}");
    assert!(result.is_err());
    assert!(!h.m.gate().is_open());
    if !point.starts_with("sweep.") {
        for _ in 0..2 {
            assert!(h.tick().is_err(), "tick bypassed a failed R1b");
        }
    }
    h.startup().unwrap();
    assert!(h.m.healthy());
    assert!(h.m.relay_time().unwrap() >= returned);
    assert_eq!(durable(&h).missed, before.missed + 1, "miss counted once");
}

macro_rules! startup_cases {
    ($($name:ident => $point:literal),* $(,)?) => {
        $(#[test] fn $name() { startup_failure($point); })*
    };
}
startup_cases! {
    startup_after_r1a => "startup.after_r1a",
    startup_after_miss => "r1b.after_miss",
    startup_baseline_before_commit => "r1b.baseline_before_commit",
    startup_after_baseline => "r1b.after_baseline",
    startup_sweep_before_commit => "sweep.before_commit",
    startup_sweep_after_commit => "sweep.after_commit",
}

#[test]
fn a_second_failure_in_the_catalog_epilogue_closes_serving_until_cleanup() {
    report_failures_early();
    let mut h = H::new(Config::default(), 1, DAY);
    let connect = superuser(&h.c);
    let observer = BurnObserver {
        done: Arc::new(AtomicBool::new(false)),
        handle: Rc::new(std::cell::RefCell::new(None)),
    };
    let handle = observer.handle.clone();
    let done = observer.done.clone();
    let mut fired = false;
    crash::set_hook(Some(Box::new(move |p| {
        if p == "block.before_catalog_vacuum" && !fired {
            fired = true;
            let mut sql = connect();
            // This foreign fixture alone holds the lock; production session settings stay unchanged.
            sql.batch_execute(
                "BEGIN; SET LOCAL idle_in_transaction_session_timeout=0; \
                SET LOCAL transaction_timeout=0; LOCK TABLE pg_class IN ACCESS EXCLUSIVE MODE",
            )
            .unwrap();
            let done = done.clone();
            let (ready, receive) = std::sync::mpsc::channel();
            *handle.borrow_mut() = Some(std::thread::spawn(move || {
                ready.send(()).unwrap();
                let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
                let mut last = String::new();
                let mut cancelled = 0;
                while !done.load(Ordering::SeqCst) && std::time::Instant::now() < until {
                    sql.batch_execute("SELECT pg_stat_clear_snapshot()")
                        .unwrap();
                    if cancelled < 2 {
                        if let Some(row) = sql.query_opt("SELECT pid, query_start::text FROM pg_stat_activity \
                            WHERE usename='relay_maintenance' AND state='active' AND query LIKE 'VACUUM%pg_class%'",
                            &[]).unwrap() {
                            let started: String = row.get(1);
                            if started != last {
                                let pid: i32 = row.get(0);
                                let sent: bool = sql.query_one("SELECT pg_cancel_backend($1)", &[&pid]).unwrap().get(0);
                                if sent { cancelled += 1; last = started; }
                            }
                        }
                    }
                    std::thread::yield_now();
                }
                (cancelled == 2, cancelled, 0, 0)
            }));
            receive
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
            Act::Fail
        } else {
            Act::Go
        }
    })));
    h.set_clock(T0 + W as u64);
    let failed = h.tick();
    observer.done.store(true, Ordering::SeqCst);
    crash::set_hook(None);
    let thread = observer
        .handle
        .borrow_mut()
        .take()
        .expect("epilogue observer armed");
    let (twice, _, _, _) = thread.join().unwrap();
    assert!(twice, "both catalog VACUUM statements were cancelled");
    assert!(failed.is_err());
    assert!(h.m.pool_stats().dirty_epilogues > 0);
    assert!(!h.m.healthy());
    assert!(h.try_serving().is_err());
    h.startup().unwrap();
    assert!(h.m.healthy());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
}

pub(super) struct AgeReset;

impl AgeReset {
    pub(super) fn lower(limit: u64) -> Self {
        use sigrelay_relay_postgres::round::xid;
        assert!(limit < xid::A_STOP, "fixture lowers the threshold");
        xid::set_test_age_stop(Some(limit));
        Self
    }
}

impl Drop for AgeReset {
    fn drop(&mut self) {
        sigrelay_relay_postgres::round::xid::set_test_age_stop(None);
        crash::set_hook(None);
    }
}

pub(super) fn age_limit(h: &H, end: u64, margin: u64) -> u64 {
    use sigrelay_relay_postgres::round::xid::SEG;
    let oldest: i64 = h.c.sql("postgres").query_one(
        "SELECT least((SELECT min(relfrozenxid::text::int8) FROM pg_class \
         WHERE relfrozenxid::text::int8 > 2), (SELECT min(datfrozenxid::text::int8) FROM pg_database))",
        &[]).unwrap().get(0);
    end + SEG - u64::try_from(oldest).unwrap() + margin
}

fn near_age_stop(margin: u64) {
    report_failures_early();
    use sigrelay_relay_postgres::maintenance::OperatorState;
    let mut h = H::new(Config::default(), 1, DAY);
    let before = durable(&h);
    let (end, n) = reservation_state(&h);
    let _reset = AgeReset::lower(age_limit(&h, end, margin));
    let thread = std::thread::current().id();
    let seen = Rc::new(Cell::new(false));
    let saw = seen.clone();
    crash::set_hook(Some(Box::new(move |_| {
        assert_eq!(
            std::thread::current().id(),
            thread,
            "maintenance moved threads"
        );
        saw.set(true);
        Act::Go
    })));
    let result = h.tick();
    crash::set_hook(None);
    assert!(
        seen.get(),
        "maintenance ran synchronously on the setter thread"
    );
    if margin == 0 {
        assert!(result.is_err());
        assert_eq!(h.m.operator_state(), Some(OperatorState::XidAge));
        // B3-opus-05: the refusing planning step keeps its fixed label (before: only the generic "attempt").
        assert_eq!(h.m.failed_step(), Some("attempt:begin_plan"));
        assert_eq!(durable(&h).seq, before.seq);
        let (unchanged_end, after_sweep) = reservation_state(&h);
        assert_eq!(unchanged_end, end);
        assert!(
            after_sweep - n <= 1,
            "only the unpositioned sweep may use an XID"
        );
        assert!(h.try_serving().is_err());
    } else {
        result.unwrap();
        assert_eq!(durable(&h).seq, before.seq + 1);
        assert_eq!(h.m.operator_state(), None);
    }
    drop(_reset);
    h.startup().unwrap();
    assert!(h.m.healthy());
}

#[test]
fn lowered_age_stop_refuses_the_exact_boundary_without_burning() {
    near_age_stop(0);
}

#[test]
fn lowered_age_stop_allows_one_xid_of_margin() {
    near_age_stop(1);
}

pub(super) fn assert_age_refusal(h: &mut H, before: Durable, end: u64, n: u64) {
    use sigrelay_relay_postgres::maintenance::OperatorState;
    let watch = watch_closed(h.m.gate().clone());
    let timings_before = h.m.block_timings().len();
    let result = h.startup();
    crash::set_hook(None);
    assert!(result.is_err(), "near-age recovery must refuse");
    assert_eq!(h.m.operator_state(), Some(OperatorState::XidAge));
    assert!(!watch.open_after.get());
    assert!(!h.m.gate().is_open());
    assert!(!h.m.healthy());
    assert!(h.try_serving().is_err());
    assert_eq!(h.m.block_timings().len(), timings_before);
    let after = durable(h);
    assert_eq!(
        (after.gen, after.seq, after.missed),
        (before.gen, before.seq, before.missed)
    );
    let (recovered_end, recovered_n) = reservation_state(h);
    assert_eq!(
        recovered_end, end,
        "refusal must keep the durable reservation"
    );
    assert!(
        recovered_n < end && recovered_n - n <= 3,
        "only unpositioned startup writes may consume XIDs"
    );
}

#[test]
fn lowered_age_stop_refuses_recovery_after_a_reservation_failure() {
    report_failures_early();
    use sigrelay_relay_postgres::round::xid::{RESERVE, SEG};
    let host = sigrelay_relay_postgres::maintenance::TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 1, DAY, host);
    let before = durable(&h);
    let (end, _) = reservation_state(&h);
    let _reset = AgeReset::lower(age_limit(&h, end, 1));
    let instance = server_instance(&h);
    let watch = arm_failure("reserve.after_commit");
    let failed = h.tick();
    crash::set_hook(None);
    assert!(
        watch.get() && failed.is_err(),
        "admitted attempt failed after reserving"
    );
    let (reserved, n) = reservation_state(&h);
    assert_eq!(reserved, end + SEG);
    assert_eq!(n, end - RESERVE + 1, "the in-gate burn never ran");
    assert_age_refusal(&mut h, before, reserved, n);
    assert_eq!(server_instance(&h), instance, "engine restarted");
}

fn arm_failure(point: &'static str) -> Rc<Cell<bool>> {
    let fired = Rc::new(Cell::new(false));
    let seen = fired.clone();
    crash::set_hook(Some(Box::new(move |p| {
        if p == point && !seen.replace(true) {
            Act::Fail
        } else {
            Act::Go
        }
    })));
    fired
}

type TruncationObserver = Rc<std::cell::RefCell<Option<std::thread::JoinHandle<Truncation>>>>;

/// Arm one no-restart failure at `requested`; the returned check says whether it fired.
/// - A crash point fails there (its first pass).
/// - `tv.before_truncation` / `tv.after_truncation` (C8-ASTRA-03, C8-OPUS-02) cancel Tv's running VACUUM at that
///   boundary (`StatsHold`), so the statement fails with the file intact or truncated and the heap statistics
///   unwritten. The observer drops its holds before the block's epilogue VACUUM (the first
///   `block.before_catalog_vacuum` after Tv). After the tick the slot stays RETIRING (3.7); the tick's data freeze
///   (C5B-D2) may rewrite the in-place values, as designed.
/// - `move:<point>` (C8-ASTRA-05) arms either after the move's T1 commits, and checks the old slot identity.
fn arm_failure_at(h: &H, requested: &'static str) -> Box<dyn FnOnce() -> bool> {
    let (point, after_move) = match requested.strip_prefix("move:") {
        Some(p) => (p, true),
        None => (requested, false),
    };
    let tv = point == "tv.before_truncation" || point == "tv.after_truncation";
    let connect = Rc::new(superuser(&h.c));
    let observer: TruncationObserver = Rc::default();
    let arm_tv = {
        let (connect, observer) = (connect.clone(), observer.clone());
        move || {
            let (connect, observer) = (connect.clone(), observer.clone());
            sigrelay_relay_postgres::custody::set_tv_hook(Some(Box::new(move || {
                let mut hold = StatsHold::take(connect(), connect());
                *observer.borrow_mut() = Some(std::thread::spawn(move || {
                    let pid = if point == "tv.before_truncation" {
                        hold.await_truncating()
                    } else {
                        hold.await_truncated()
                    };
                    let sent: bool = hold
                        .lock
                        .query_one("SELECT pg_cancel_backend($1)", &[&pid])
                        .unwrap()
                        .get(0);
                    assert!(sent, "Tv's VACUUM was cancelled");
                    hold.await_cancelled(pid);
                    // The cancelled statement never wrote the heap's in-place statistics.
                    if point == "tv.before_truncation" {
                        assert_not_truncated(&mut hold.lock, &hold.at);
                    } else {
                        assert_truncated_and_stale(&mut hold.lock, &hold.at);
                    }
                    hold.release()
                }));
            })));
        }
    };
    if tv && !after_move {
        arm_tv();
    }
    let old: Rc<Cell<Option<i32>>> = Rc::default();
    let fired = Rc::new(Cell::new(false));
    let joined = Rc::new(std::cell::RefCell::new(None));
    {
        let (old, fired, joined, connect) =
            (old.clone(), fired.clone(), joined.clone(), connect.clone());
        crash::set_hook(Some(Box::new(move |p| {
            if after_move && old.get().is_none() && p == "move.after_T1" {
                let slot = connect()
                    .query_one(RETIRING_SLOT, &[])
                    .expect("T1 left its old slot RETIRING");
                old.set(Some(slot.get(0)));
                if tv {
                    arm_tv();
                }
            }
            if tv {
                if p == "block.before_catalog_vacuum" {
                    if let Some(t) = observer.borrow_mut().take() {
                        *joined.borrow_mut() = Some(t.join().expect("truncation observer"));
                    }
                }
                return Act::Go;
            }
            if p == point && !fired.get() && (!after_move || old.get().is_some()) {
                if let Some(s) = old.get() {
                    let mut sql = connect();
                    if point == "canon.after_Tm" {
                        let freed: i32 = sql.query_one(LAST_FREED, &[]).unwrap().get(0);
                        assert_eq!(freed, s, "Tm freed the move's old slot");
                    } else {
                        let at: Option<i32> =
                            sql.query_opt(RETIRING_SLOT, &[]).unwrap().map(|r| r.get(0));
                        assert_eq!(at, Some(s), "{point} is the move's old slot's");
                    }
                }
                fired.set(true);
                return Act::Fail;
            }
            Act::Go
        })));
    }
    Box::new(move || {
        if !tv {
            return fired.get();
        }
        let Some(at) = joined.borrow_mut().take() else {
            return false;
        };
        if let Some(s) = old.get() {
            assert_eq!(at.slot, s, "Tv ran on the move's old slot");
        }
        let mut sql = connect();
        if point == "tv.after_truncation" {
            assert_truncated(&mut sql, &at);
        }
        let retiring = sql
            .query_opt(RETIRING_SLOT, &[])
            .unwrap()
            .map(|r| r.get::<_, i32>(0));
        assert_eq!(
            retiring,
            Some(at.slot),
            "the failed Tv left its slot RETIRING"
        );
        true
    })
}

fn server_instance(h: &H) -> String {
    h.c.sql("postgres")
        .query_one("SELECT pg_postmaster_start_time()::text", &[])
        .unwrap()
        .get(0)
}

#[test]
fn tick_miss_after_commit() {
    report_failures_early();
    let host = sigrelay_relay_postgres::maintenance::TestHost::new(10_000, T0 as i64);
    let mut h = H::with_host(Config::default(), 1, DAY, host.clone());
    let before = durable(&h);
    let instance = server_instance(&h);
    host.advance(3_600_001);
    let fired = arm_failure("miss.after_commit");
    let failed = h.tick();
    crash::set_hook(None);
    assert!(
        fired.get() && failed.is_err(),
        "tick failed at the miss commit"
    );
    let interrupted = durable(&h);
    assert_eq!(
        (interrupted.seq, interrupted.missed),
        (before.seq, before.missed + 1)
    );
    h.startup().unwrap();
    let after = durable(&h);
    assert_eq!(
        (after.seq, after.missed),
        (before.seq + 1, before.missed + 1)
    );
    assert!(h.m.healthy());
    assert_eq!(server_instance(&h), instance, "engine restarted");
}

#[allow(clippy::type_complexity, reason = "owned test observer result")]
struct BurnObserver {
    done: Arc<AtomicBool>,
    handle: Rc<std::cell::RefCell<Option<std::thread::JoinHandle<(bool, i64, i64, i64)>>>>,
}
impl Drop for BurnObserver {
    fn drop(&mut self) {
        self.done.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.borrow_mut().take() {
            let _ = handle.join();
        }
    }
}

fn cancel_inside_burn(kind: u8) {
    report_failures_early();
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    let observer = BurnObserver {
        done: Arc::new(AtomicBool::new(false)),
        handle: Rc::new(std::cell::RefCell::new(None)),
    };
    let handle = observer.handle.clone();
    let done = observer.done.clone();
    let connect = superuser(&h.c);
    let point = match kind {
        0 => "segment.before_preburn",
        2 => "mutable.devices.phase5",
        _ => "reserve.after_commit",
    };
    let mut armed = false;
    crash::set_hook(Some(Box::new(move |p| {
        if p == point && !armed {
            armed = true;
            let mut sql = connect();
            let done = done.clone();
            let (ready, receive) = std::sync::mpsc::channel();
            *handle.borrow_mut() = Some(std::thread::spawn(move || {
                let row = sql.query_one("SELECT att_end, pg_snapshot_xmax(pg_current_snapshot())::text::int8 FROM \
                    (SELECT gen, att_end FROM relay_maint.round_a UNION ALL SELECT gen, att_end FROM relay_maint.round_b) r \
                    ORDER BY gen DESC LIMIT 1", &[]).unwrap();
                let end: i64 = row.get(0);
                let initial: i64 = row.get(1);
                let target = match kind {
                    0 => end - 8192,
                    2 => end - (1 << 20) + 64 + 8192,
                    _ => end - (1 << 20) + 64,
                };
                ready.send(()).unwrap();
                let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
                let mut cancelled = false;
                while !done.load(Ordering::SeqCst) && std::time::Instant::now() < until {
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
                            let pid: i32 = row.get(0);
                            cancelled = sql
                                .query_one("SELECT pg_cancel_backend($1)", &[&pid])
                                .unwrap()
                                .get(0);
                            break;
                        }
                    }
                    std::thread::yield_now();
                }
                while !done.load(Ordering::SeqCst) && std::time::Instant::now() < until {
                    std::thread::yield_now();
                }
                let n: i64 = sql
                    .query_one(
                        "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
                        &[],
                    )
                    .unwrap()
                    .get(0);
                (cancelled, initial, n, target)
            }));
            receive
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap();
        }
        Act::Go
    })));
    let failed = h.tick();
    observer.done.store(true, Ordering::SeqCst);
    crash::set_hook(None);
    let thread = observer
        .handle
        .borrow_mut()
        .take()
        .expect("burn observer armed");
    let (cancelled, initial, n, target) = thread.join().unwrap();
    assert!(
        cancelled && initial < n && n < target,
        "cancellation must interrupt a partial burn"
    );
    assert!(failed.is_err());
    assert!(!h.m.healthy());
    assert!(h.try_serving().is_err());
    let (end, _) = reservation_state(&h);
    let from = h.m.block_timings().len();
    h.startup().unwrap();
    assert!(h.m.healthy());
    assert_recovery_positions(&h, end, from);
}

#[test]
fn a_cancelled_preburn_recovers_without_engine_restart() {
    cancel_inside_burn(0);
}
#[test]
fn a_cancelled_in_gate_burn_recovers_without_engine_restart() {
    cancel_inside_burn(1);
}

#[test]
fn a_cancelled_mid_segment_burn_recovers_without_engine_restart() {
    cancel_inside_burn(2);
}

/// C8-ASTRA-04 on one postmaster (5.3's no-restart form): a failure inside a move's T1 leaves aborted tuples in the
/// FREE head. FIX-A (audit G1, option A) assigns nothing while the head is dirty, so the T1 target is still the dirty
/// FREE head after the tick. A startup then fails inside that head's cleanup (after its Tr: the head's index
/// was rebuilt, so the cleanup that ran was this head's); the next startup restores the pool with both messages.
#[test]
fn a_second_failure_in_a_dirty_free_heads_cleanup_recovers_without_restart() {
    use super::process::{prepared, PREPARED_ELAPSED};
    report_failures_early();
    let host = sigrelay_relay_postgres::maintenance::TestHost::new(10_000, T0 as i64);
    let mut h = prepared(&host);
    // A message admitted now, after the prepared cut, lies on the next round's frontier, so a move copies its row.
    h.set_clock(h.m.relay_time().unwrap().try_into().unwrap());
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    let before = durable(&h);
    let digest = mutable_digest(&h);
    let instance = server_instance(&h);
    host.advance(W);
    // The first move whose T1 copied rows into the FREE head (its file grew by the uncommitted inserts).
    let target: Rc<Cell<Option<i32>>> = Rc::default();
    {
        let (target, connect) = (target.clone(), superuser(&h.c));
        crash::set_hook(Some(Box::new(move |p| {
            if p == "move.in_T1" && target.get().is_none() {
                let mut sql = connect();
                let head: i32 = sql.query_one(FREE_HEAD, &[]).unwrap().get(0);
                if slot_file_bytes(&mut sql, head) > 0 {
                    target.set(Some(head));
                    return Act::Fail;
                }
            }
            Act::Go
        })));
    }
    let failed = h.tick();
    crash::set_hook(None);
    let target = target.get().expect("a row-copying T1 was interrupted");
    assert!(failed.is_err(), "the move failed inside its T1");
    let (head, heap) = free_head(&h);
    // G1 / FIX-A option A: no assignment while the head is dirty, so T1's target stays the FREE head.
    assert_eq!(
        head, target,
        "the dirty FREE head was not assigned in the failed attempt"
    );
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
    let fired = arm_failure("canon.after_Tr");
    let failed = h.startup();
    crash::set_hook(None);
    assert!(
        fired.get() && failed.is_err(),
        "the head's cleanup failed after its Tr"
    );
    assert_eq!(free_head(&h).0, head, "the head is still the dirty head");
    assert_ne!(
        slot_key(&mut h.c.sql("postgres"), head).0 .0,
        key.0,
        "the failure was in this head's cleanup"
    );
    assert_eq!(durable(&h).seq, before.seq);
    host.advance(PREPARED_ELAPSED);
    let watch = watch_closed(h.m.gate().clone());
    let result = h.startup();
    crash::set_hook(None);
    assert_recovered(&h, result);
    assert!(!watch.open_after.get());
    assert!(h.m.healthy());
    assert!(h.m.layout_report().is_some_and(|r| r.clean()));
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
    assert_eq!(server_instance(&h), instance, "engine restarted");
    let mut s = h.serving();
    assert_eq!(
        fetch(&mut s, 0, 0, 64).unwrap().0.len(),
        2,
        "both queue-0 messages survive"
    );
    assert_eq!(fetch(&mut s, 1, 0, 64).unwrap().0.len(), 1);
}

/// C8-ASTRA-R3-01 through the real `cluster.py restart` entry: cluster A's metadata keeps A's folder but names live
/// cluster B's socket and port. The supervisor must not certify A from B's server. It starts A, finds that the
/// endpoint serves another data directory, and refuses before any check: fixed label and receipt, no success
/// receipt, A's engine stopped by the common shutdown, B untouched. The closure probe uses the metadata endpoint,
/// which is B's and still listening, so the outward label truthfully adds `shutdown failed`.
#[test]
fn restart_refuses_metadata_that_names_another_live_cluster() {
    report_failures_early();
    let a = support::Cluster::new();
    let b = support::Cluster::new();
    let folder = a.folder.to_str().unwrap().to_owned();
    assert!(support::cluster_py_serial(&["stop", &folder, "fast"])
        .status
        .success());
    let metadata = a.folder.join("cluster.json");
    let own = std::fs::read_to_string(&metadata).unwrap();
    let theirs = format!(
        r#"{{"folder": {:?}, "socket": {:?}, "port": {}, "role": {:?}}}"#,
        folder,
        b.socket.to_str().unwrap(),
        b.port,
        a.role
    );
    std::fs::write(&metadata, theirs).unwrap();
    let restarted = support::cluster_py_serial(&["restart", &folder]);
    // A's own metadata back before any assertion, so cleanup stops and probes A.
    std::fs::write(&metadata, &own).unwrap();
    assert!(
        !restarted.status.success(),
        "restart certified A from B's server"
    );
    assert_eq!(
        std::fs::read_to_string(a.folder.join("recovery-refusal.json")).unwrap(),
        r#"{"refused": "cluster identity mismatch"}"#
    );
    assert!(
        !a.folder.join("recovery-r3-r4.json").exists(),
        "no success receipt for A"
    );
    assert!(
        !a.folder.join("data/postmaster.pid").exists(),
        "the common shutdown stopped A's engine"
    );
    let served: String = b
        .sql("postgres")
        .query_one("SHOW data_directory", &[])
        .unwrap()
        .get(0);
    assert_eq!(
        std::path::Path::new(&served).canonicalize().unwrap(),
        b.folder.join("data").canonicalize().unwrap(),
        "B is untouched and still serving"
    );
}

/// B's last checkpoint record: an explicit CHECKPOINT always writes a new one; an idle server skips timed ones.
fn checkpoint_lsn(c: &support::Cluster) -> String {
    c.sql("postgres")
        .query_one(
            "SELECT checkpoint_lsn::text FROM pg_control_checkpoint()",
            &[],
        )
        .unwrap()
        .get(0)
}

/// C8-ASTRA-R3-01, round 5: the endpoint switches to live cluster B right after the n-th identity verification
/// (1: at entry; 2: after R4's restart), through `identity_switch.py` around the unchanged `recover_empty`. B's
/// server-side guard fails on the next connection before its statement: fixed refusal and receipt, no success
/// receipt, A stopped by the common shutdown, and no R3 statement ran on B (no new checkpoint record there).
fn endpoint_switch_refuses(switch_after: u32) {
    report_failures_early();
    let a = support::Cluster::new();
    let b = support::Cluster::new();
    let orphan = a.folder.join("data/base/5/999999");
    if switch_after == 2 {
        // An empty uncataloged file, so R3 finds a candidate and R4 runs: stop, remove, restart.
        std::fs::write(&orphan, b"").unwrap();
    }
    let before = checkpoint_lsn(&b);
    let out = {
        let _serial = support::listener::serial();
        std::process::Command::new("python3")
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/support/identity_switch.py"
            ))
            .arg(env!("CARGO_MANIFEST_DIR"))
            .arg(&a.folder)
            .arg(&b.socket)
            .arg(b.port.to_string())
            .arg(switch_after.to_string())
            .stderr(std::process::Stdio::inherit())
            .output()
            .unwrap()
    };
    let lines = String::from_utf8(out.stdout).unwrap();
    assert!(
        lines.contains("C8SWITCH recovery refused: cluster identity mismatch\n"),
        "the switched endpoint was refused: {lines}"
    );
    assert!(
        lines.contains(&format!("C8SWITCH verifications {switch_after}\n")),
        "{lines}"
    );
    assert_eq!(
        std::fs::read_to_string(a.folder.join("recovery-refusal.json")).unwrap(),
        r#"{"refused": "cluster identity mismatch"}"#
    );
    assert!(
        !a.folder.join("recovery-r3-r4.json").exists(),
        "no success receipt for A"
    );
    assert!(
        !a.folder.join("data/postmaster.pid").exists(),
        "the common shutdown stopped A's engine"
    );
    if switch_after == 2 {
        assert!(
            a.folder.join("empty-orphans.json").exists() && !orphan.exists(),
            "R4 ran and restarted A"
        );
    }
    assert_eq!(checkpoint_lsn(&b), before, "no R3 statement ran on B");
}

#[test]
fn an_endpoint_switch_after_the_entry_check_refuses_before_the_next_connection_runs() {
    endpoint_switch_refuses(1);
}

#[test]
fn an_endpoint_switch_after_the_r4_restart_refuses_before_the_post_removal_check() {
    endpoint_switch_refuses(2);
}

/// C8-ASTRA-R3-01, round 5: `cluster.py restart` through a symlinked folder, the same directory, is accepted; the
/// server reports the alias path, and every guarded connection matches it.
#[test]
fn restart_through_a_symlinked_data_path_to_the_same_directory_is_accepted() {
    report_failures_early();
    let a = support::Cluster::new();
    let folder = a.folder.to_str().unwrap().to_owned();
    assert!(support::cluster_py_serial(&["stop", &folder, "fast"])
        .status
        .success());
    let alias = a.folder.with_extension("alias");
    std::os::unix::fs::symlink(&a.folder, &alias).unwrap();
    let restarted = support::cluster_py_serial(&["restart", alias.to_str().unwrap()]);
    let served: String = a
        .sql("postgres")
        .query_one("SHOW data_directory", &[])
        .unwrap()
        .get(0);
    std::fs::remove_file(&alias).unwrap();
    assert!(
        restarted.status.success(),
        "restart through the alias refused"
    );
    assert!(
        a.folder.join("recovery-r3-r4.json").exists(),
        "success receipt"
    );
    assert!(!a.folder.join("recovery-refusal.json").exists());
    assert_eq!(
        std::path::Path::new(&served),
        alias.join("data"),
        "the server reports the alias path"
    );
}
