//! META042 C3 round 2 regressions (independent reviewer C3-SOL-01..03). Each fails on 224897a.
use super::*;
use sigrelay_relay_postgres::blocks::{signal_incarnation, terminate_stuck, terminate_stuck_with};
use std::time::{Duration, Instant};

fn read() -> Input<'static> {
    Input::Fetch(Read {
        principal: Principal {
            account: P_ACCOUNT,
            device: P_DEVICE,
            generation: 2,
            enrollment: [0; 16],
        },
        queue: QUEUE,
        after: 0,
        limit: 64,
    })
}
/// The only serving backend's pid and last state change, seen by a superuser.
fn serving_backend(sql: &mut postgres::Client) -> (i32, String) {
    let row = sql
        .query_one(
            "SELECT pid, state_change::text FROM pg_stat_activity WHERE usename='relay_serving'",
            &[],
        )
        .unwrap();
    (row.get(0), row.get(1))
}
fn wait_gone(sql: &mut postgres::Client, pid: i32) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while sql
        .query_one(
            "SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE pid=$1)",
            &[&pid],
        )
        .unwrap()
        .get::<_, bool>(0)
    {
        assert!(Instant::now() < deadline, "backend did not exit");
        std::thread::sleep(Duration::from_millis(20));
    }
}
fn reopen(f: &mut F) {
    let mut owner = f.store_unchecked();
    Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .startup(&mut owner)
        .unwrap();
}

/// C3-SOL-01: public schema validation waits for a held block and refuses while
/// closed; attached initialization is refused before any SQL.
#[test]
fn public_schema_check_and_attached_initialize_send_no_sql_past_the_gate() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let gate = f.maintenance.gate().clone();
    let mut sql = f.cluster.sql(&f.db);
    let mut store = f.store();
    let (_, before) = serving_backend(&mut sql);
    let mut hold = gate.request().unwrap();
    assert!(hold.drain(Duration::from_secs(1)));
    let t = Instant::now();
    assert!(matches!(store.assert_schema(), Err(Error::Disconnected)));
    assert!(t.elapsed() >= Duration::from_millis(4900), "waited B_wait");
    assert!(matches!(store.initialize(), Err(Error::Rejected)));
    assert_eq!(
        serving_backend(&mut sql).1,
        before,
        "no SQL during the block"
    );
    hold.finish(None);
    store.assert_schema().unwrap();
    let (_, after) = serving_backend(&mut sql);
    assert_ne!(after, before, "the guarded check does run once released");
    assert!(matches!(store.initialize(), Err(Error::Rejected)));
    assert_eq!(
        serving_backend(&mut sql).1,
        after,
        "attached initialize sends nothing"
    );
    gate.close();
    assert!(matches!(store.assert_schema(), Err(Error::Disconnected)));
    assert_eq!(serving_backend(&mut sql).1, after, "no SQL while closed");
}

/// C3-SOL-02: attach is the first observer of a stopped server; the gate closes
/// at once, and a later successful tick does not reopen it.
#[test]
fn attach_as_first_observer_of_a_stopped_server_closes_the_gate() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let mut store = f.store();
    c.control("stop");
    assert!(gate.is_open(), "nothing observed the stop yet");
    assert!(f.maintenance.attach(&mut store).is_err());
    assert!(!gate.is_open() && !f.maintenance.healthy());
    c.control("restart");
    let mut owner = f.store_unchecked();
    let m = Arc::get_mut(&mut f.maintenance).unwrap();
    // C6: the tick fails closed on the new server instance (design 3.6) and never reopens serving.
    assert!(m.tick(&mut owner).is_err());
    assert!(m.reconcile_required());
    assert!(!gate.is_open(), "a tick never reopens serving");
    m.startup(&mut owner).unwrap();
    assert!(gate.is_open());
    f.store().execute(read()).unwrap();
}

/// C3-SOL-02: retirement is the first observer, through its own query and
/// through the observer session's query.
#[test]
fn retirement_as_first_observer_closes_the_gate() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let mut sql = c.sql(&f.db);
    // Observer lost while the server runs: the retired store's query succeeds,
    // the observer's poll is the first to see a lost connection.
    let mut observer = f.store_unchecked();
    let observer_pid: i32 = sql
        .query_one(
            "SELECT pid FROM pg_stat_activity WHERE usename='relay_maintenance' ORDER BY backend_start DESC LIMIT 1",
            &[],
        )
        .unwrap()
        .get(0);
    let retired = f.store();
    sql.execute("SELECT pg_terminate_backend($1)", &[&observer_pid])
        .unwrap();
    wait_gone(&mut sql, observer_pid);
    assert!(gate.is_open());
    assert!(retired.close_confirmed(&mut observer).is_err());
    assert!(
        !gate.is_open(),
        "the observer's lost connection closes the gate"
    );
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so this superuser inspection session is closed first (Strict refuses it by design, catalog design 3.5).
    drop(sql);
    reopen(&mut f);
    assert!(gate.is_open());
    // Server stopped: the retired store's own query is the first observer.
    let retired = f.store();
    let mut observer = f.store_unchecked();
    c.control("stop");
    assert!(gate.is_open());
    assert!(retired.close_confirmed(&mut observer).is_err());
    assert!(
        !gate.is_open(),
        "retirement's lost connection closes the gate"
    );
    c.control("restart");
}

/// C3-SOL-02: connecting while the server is down, and losing the new
/// connection during connect's own SQL, both close the gate.
#[test]
fn connect_failures_from_lost_connections_close_the_gate() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    // A running server that refuses (unknown database) is not a lost connection.
    assert!(c
        .attached(&f.maintenance, "missing", support::fixed())
        .is_err());
    assert!(gate.is_open(), "an ordinary refusal keeps serving open");
    // Loss during connect's SQL: terminate the new serving backend once it exists.
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let killer = {
        let (mut sql, stop) = (c.sql(&f.db), stop.clone());
        std::thread::spawn(move || {
            let mut killed = 0i64;
            while killed == 0 && !stop.load(Ordering::SeqCst) {
                killed = sql
                    .query_one(
                        "SELECT count(*) FILTER (WHERE pg_terminate_backend(pid)) FROM pg_stat_activity WHERE usename='relay_serving'",
                        &[],
                    )
                    .unwrap()
                    .get::<_, i64>(0);
            }
            killed
        })
    };
    let attempt = c.attached(&f.maintenance, &f.db, support::fixed());
    stop.store(true, Ordering::SeqCst);
    assert!(
        killer.join().unwrap() > 0,
        "connect's backend was terminated"
    );
    assert!(matches!(attempt, Err(Error::Disconnected)));
    assert!(!gate.is_open(), "loss during connect's SQL closes the gate");
    reopen(&mut f);
    // Server down: the connection attempt itself observes the loss.
    c.control("stop");
    assert!(gate.is_open());
    assert!(matches!(
        c.attached(&f.maintenance, &f.db, support::fixed()),
        Err(Error::Disconnected)
    ));
    assert!(
        !gate.is_open(),
        "a failed connect to a stopped server closes the gate"
    );
    c.control("restart");
}

/// The exact backend incarnation the drain samples: pid and backend_start (µs).
fn incarnation(sql: &mut postgres::Client, pid: i32) -> (i32, i64) {
    let start: i64 = sql
        .query_one(
            "SELECT (extract(epoch FROM backend_start)*1000000)::int8 FROM pg_stat_activity WHERE pid=$1",
            &[&pid],
        )
        .unwrap()
        .get(0);
    (pid, start)
}
fn maintenance_sql(c: &support::Cluster) -> postgres::Client {
    postgres::Config::new()
        .host_path(&c.socket)
        .port(c.port)
        .user("relay_maintenance")
        .dbname("postgres")
        .connect(postgres::NoTls)
        .unwrap()
}
/// Put an attached Store into an open transaction (its CURSOR waits on the
/// admission advisory lock held by `lock`), as a drain would find it. FETCH
/// takes no admission lock and cannot stand in here.
fn stuck_in_transaction(
    sql: &mut postgres::Client,
    lock: &mut postgres::Client,
    mut store: Store,
    pid: i32,
) -> std::thread::JoinHandle<(Store, bool)> {
    lock.batch_execute("BEGIN; SELECT pg_advisory_xact_lock(684614)")
        .unwrap();
    let child = std::thread::spawn(move || {
        let failed = store.execute(super::gate_engine::cursor()).is_err();
        (store, failed)
    });
    let waiter = super::gate_engine::admission_waiter(sql);
    assert!(waiter == pid, "another session waits for the lock");
    child
}

/// C3-SOL-03: the drain's own termination step (sample with incarnation,
/// expect, terminate) of an attached Store stays expected however often that
/// dead Store is used again; a different loss still closes. The first report
/// may come before or after the outcome here; the two orders are forced in
/// `loss_before_outcome_success_stays_open_failure_closes` and
/// `outcome_before_loss_success_stays_open_failure_closes`.
#[test]
fn expected_termination_stays_expected_across_reuse_of_the_dead_store() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let (mut sql, mut lock, mut maint) = (c.sql(&f.db), c.sql(&f.db), maintenance_sql(&c));
    let dead = f.store();
    let (pid, _) = serving_backend(&mut sql);
    let mut live = f.store();
    let child = stuck_in_transaction(&mut sql, &mut lock, dead, pid);
    terminate_stuck(&mut maint, &gate).unwrap();
    let (mut dead, failed) = child.join().unwrap();
    lock.batch_execute("COMMIT").unwrap();
    assert!(failed, "the terminated operation failed");
    wait_gone(&mut sql, pid);
    for _ in 0..3 {
        assert!(dead.execute(read()).is_err());
        assert!(dead.assert_schema().is_err());
        assert!(f.maintenance.attach(&mut dead).is_err());
        assert!(gate.is_open(), "an expected loss never closes the gate");
        live.execute(read()).unwrap();
    }
    assert!(f.maintenance.healthy());
    let (other, _) = serving_backend(&mut sql);
    sql.execute("SELECT pg_terminate_backend($1)", &[&other])
        .unwrap();
    wait_gone(&mut sql, other);
    assert!(live.execute(read()).is_err());
    assert!(!gate.is_open(), "an unexpected loss closes the gate");
}

/// PID reuse with a different backend_start. The live Store is terminated by the
/// drain's step; a second incarnation of the same pid (earlier backend_start,
/// registered later: independent reviewer r3's ordering) shares the pid but not the identity.
/// Deterministic: no OS pid reuse is needed.
///
/// Both orders of the target's first (and only) loss report and the admission of
/// the reusing backend. The target's thread reports before it can be joined, so
/// the late order admits the reusing backend before the signal is sent.
fn pid_reuse_case(old_reports_first: bool) {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let (mut sql, mut lock, mut maint) = (c.sql(&f.db), c.sql(&f.db), maintenance_sql(&c));
    let target = f.store();
    let (pid, _) = serving_backend(&mut sql);
    let (_, start) = incarnation(&mut sql, pid);
    let mut live = f.store();
    // A dead connection whose admission was delayed past the reuse: same pid,
    // older backend_start, newer token.
    let delayed = gate.register((pid, start - 1));
    let child = stuck_in_transaction(&mut sql, &mut lock, target, pid);
    let mut reused = None;
    if old_reports_first {
        terminate_stuck(&mut maint, &gate).unwrap();
    } else {
        terminate_stuck_with(&mut maint, &gate, &mut |client, backend| {
            reused = Some(gate.register((pid, start + 1)));
            signal_incarnation(client, backend)
        })
        .unwrap();
    }
    let (mut target, failed) = child.join().unwrap();
    lock.batch_execute("COMMIT").unwrap();
    assert!(failed);
    wait_gone(&mut sql, pid);
    assert!(gate.is_open(), "the target's own report is expected");
    if old_reports_first {
        assert!(target.execute(read()).is_err());
        assert!(gate.is_open());
    }
    // A later backend reuses the pid (later backend_start) and is admitted.
    let reused = reused.unwrap_or_else(|| gate.register((pid, start + 1)));
    for _ in 0..2 {
        assert!(target.execute(read()).is_err());
        assert!(target.assert_schema().is_err());
        assert!(gate.is_open(), "the terminated incarnation stays expected");
        live.execute(read()).unwrap();
    }
    gate.session_lost(Some(reused));
    assert!(
        !gate.is_open(),
        "the reusing incarnation's loss is not exempt"
    );
    // A startup reopens serving on the validated server instance (B4-opus-01: `delayed` registered on it).
    let instance: i64 = sql
        .query_one(
            "SELECT (extract(epoch FROM pg_postmaster_start_time())*1000000)::int8",
            &[],
        )
        .unwrap()
        .get(0);
    gate.open(instance);
    gate.session_lost(Some(delayed));
    assert!(
        !gate.is_open(),
        "the delayed older incarnation is not exempt"
    );
    gate.deregister(reused);
    gate.deregister(delayed);
}
#[test]
fn expected_termination_survives_pid_reuse_when_old_store_reports_first() {
    pid_reuse_case(true);
}
#[test]
fn expected_termination_survives_pid_reuse_when_old_store_reports_late() {
    pid_reuse_case(false);
}

/// review round 3, finding 1 with real admission barriers: connect A pauses before
/// register, A's backend dies unexpectedly, B connects and is live, A then
/// registers and pauses before bind, the drain's step terminates B, and A
/// resumes. Only B's termination is expected; A's death closes the gate. A and B
/// have different pids: matching by pid alone is the PID reuse cases' concern.
#[test]
fn admission_barriers_do_not_move_the_drain_exemption() {
    use sigrelay_relay_postgres::maintenance::Stage;
    use std::sync::mpsc;
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let (mut sql, mut lock, mut maint) = (c.sql(&f.db), c.sql(&f.db), maintenance_sql(&c));
    let (at, reached) = mpsc::channel();
    let (go, wait) = mpsc::channel::<()>();
    let (m, cluster, db) = (f.maintenance.clone(), c.clone(), f.db.clone());
    let a = std::thread::spawn(move || {
        m.connect_staged(
            &cluster.socket,
            cluster.port,
            &db,
            "relay_serving",
            &mut |stage| {
                at.send(stage).unwrap();
                wait.recv().unwrap();
            },
        )
        .map(|_| ())
    });
    assert_eq!(reached.recv().unwrap(), Stage::BeforeRegister);
    let (pid_a, _) = serving_backend(&mut sql);
    sql.execute("SELECT pg_terminate_backend($1)", &[&pid_a])
        .unwrap();
    wait_gone(&mut sql, pid_a);
    let b = f.store();
    let (pid_b, _) = serving_backend(&mut sql);
    go.send(()).unwrap();
    assert_eq!(reached.recv().unwrap(), Stage::BeforeBind);
    let child = stuck_in_transaction(&mut sql, &mut lock, b, pid_b);
    terminate_stuck(&mut maint, &gate).unwrap();
    let (mut b, failed) = child.join().unwrap();
    lock.batch_execute("COMMIT").unwrap();
    assert!(failed);
    assert!(b.execute(read()).is_err());
    assert!(gate.is_open(), "B's termination by the drain is expected");
    go.send(()).unwrap();
    assert!(matches!(a.join().unwrap(), Err(Error::Disconnected)));
    assert!(!gate.is_open(), "A's unexpected death is not exempt");
}

/// review round 4, finding 1 through the real drain step: a dead registration carries
/// the live Store's exact (pid, backend_start), as a reused pid can after a
/// clock rollback. The drain's termination of the live Store is not exempt
/// (fail closed); a later Store with a unique pair is exempt again.
#[test]
fn clock_rollback_duplicate_pair_fails_closed_then_unique_pair_is_exempt() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let (mut sql, mut lock, mut maint) = (c.sql(&f.db), c.sql(&f.db), maintenance_sql(&c));
    let target = f.store();
    let (pid, _) = serving_backend(&mut sql);
    let duplicate = gate.register(incarnation(&mut sql, pid));
    let child = stuck_in_transaction(&mut sql, &mut lock, target, pid);
    terminate_stuck(&mut maint, &gate).unwrap();
    let (target, failed) = child.join().unwrap();
    lock.batch_execute("COMMIT").unwrap();
    assert!(failed);
    wait_gone(&mut sql, pid);
    assert!(
        !gate.is_open(),
        "an ambiguous pair is never exempt: the gate closes"
    );
    gate.deregister(duplicate);
    drop(target);
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so the superuser inspection and lock sessions are closed first (Strict refuses it by design, catalog design 3.5).
    drop((sql, lock));
    let mut owner = f.store_unchecked();
    let mut f = f;
    Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .startup(&mut owner)
        .unwrap();
    let (mut sql, mut lock) = (c.sql(&f.db), c.sql(&f.db));
    let gate = f.maintenance.gate().clone();
    let next = f.store();
    let (pid, _) = serving_backend(&mut sql);
    let child = stuck_in_transaction(&mut sql, &mut lock, next, pid);
    terminate_stuck(&mut maint, &gate).unwrap();
    let (mut next, failed) = child.join().unwrap();
    lock.batch_execute("COMMIT").unwrap();
    assert!(failed);
    assert!(next.execute(read()).is_err());
    assert!(gate.is_open(), "a later unique pair is exempt again");
}

/// The blocked target's thread: its Store and whether its operation failed.
type Target = std::thread::JoinHandle<(Store, bool)>;
/// C3-FRESH-01 fixture: a real attached Store blocked in an open transaction.
struct Stuck {
    c: Arc<support::Cluster>,
    f: F,
    lock: postgres::Client,
    maint: postgres::Client,
    pid: i32,
    child: Option<Target>,
}
fn stuck() -> Stuck {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let (mut sql, mut lock, maint) = (c.sql(&f.db), c.sql(&f.db), maintenance_sql(&c));
    let target = f.store();
    let (pid, _) = serving_backend(&mut sql);
    let child = Some(stuck_in_transaction(&mut sql, &mut lock, target, pid));
    Stuck {
        c,
        f,
        lock,
        maint,
        pid,
        child,
    }
}
impl Stuck {
    /// Kill the target backend from outside the drain (not our termination).
    fn kill(c: &support::Cluster, pid: i32) {
        let mut sql = c.sql("postgres");
        sql.execute("SELECT pg_terminate_backend($1)", &[&pid])
            .unwrap();
        wait_gone(&mut sql, pid);
    }
    /// Wait until the target Store has observed and reported its loss.
    fn reported(child: &mut Option<Target>) -> Store {
        let (store, failed) = child.take().unwrap().join().unwrap();
        assert!(failed, "the target operation failed");
        store
    }
    fn finish(mut self) -> bool {
        if let Some(child) = self.child.take() {
            let (_store, failed) = child.join().unwrap();
            assert!(failed);
        }
        self.lock.batch_execute("COMMIT").unwrap();
        self.f.maintenance.gate().is_open()
    }
}

/// The target exits on its own between the drain's two samples: the
/// signalling statement then matches no row and sends nothing. Its loss is
/// not the drain's termination and must close the gate.
#[test]
fn target_exiting_between_the_samples_is_not_exempt() {
    let mut s = stuck();
    let gate = s.f.maintenance.gate().clone();
    let (c, pid) = (s.c.clone(), s.pid);
    let mut outcome = None;
    terminate_stuck_with(&mut s.maint, &gate, &mut |client, backend| {
        Stuck::kill(&c, pid);
        let signalled = signal_incarnation(client, backend);
        outcome = Some(matches!(signalled, Ok(true)));
        signalled
    })
    .unwrap();
    assert_eq!(outcome, Some(false), "no row matched, no signal sent");
    assert!(!s.finish(), "the target's own exit closes the gate");
}

fn unsuccessful_outcome_case(outcome: Result<bool, Error>) {
    let is_err = outcome.is_err();
    let mut s = stuck();
    let gate = s.f.maintenance.gate().clone();
    let mut outcome = Some(outcome);
    let result = terminate_stuck_with(&mut s.maint, &gate, &mut |_, _| outcome.take().unwrap());
    assert_eq!(
        result.is_err(),
        is_err,
        "a signalling error is returned to the tick"
    );
    assert!(
        gate.is_open(),
        "an unsuccessful termination alone does not close"
    );
    // The target is still alive; its later genuine loss must close the gate.
    Stuck::kill(&s.c, s.pid);
    assert!(!s.finish(), "the withdrawn mark exempts nothing");
}
#[test]
fn false_termination_outcome_withdraws_the_exemption() {
    unsuccessful_outcome_case(Ok(false));
}
#[test]
fn error_termination_outcome_withdraws_the_exemption() {
    unsuccessful_outcome_case(Err(Error::Rejected));
}

/// Loss reported before the outcome: held while provisional, then decided.
#[test]
fn loss_before_outcome_success_stays_open_failure_closes() {
    for success in [true, false] {
        let mut s = stuck();
        let gate = s.f.maintenance.gate().clone();
        let (c, pid) = (s.c.clone(), s.pid);
        let child = &mut s.child;
        let mut dead = None;
        terminate_stuck_with(&mut s.maint, &gate, &mut |client, backend| {
            let signalled = if success {
                signal_incarnation(client, backend)
            } else {
                Stuck::kill(&c, pid);
                Ok(false)
            };
            // The Store observes and reports its loss before the outcome.
            dead = Some(Stuck::reported(child));
            assert!(gate.is_open(), "the report is held while provisional");
            signalled
        })
        .unwrap();
        assert_eq!(s.finish(), success, "success keeps it open; failure closes");
        let mut dead = dead.unwrap();
        assert!(dead.execute(read()).is_err());
        assert_eq!(gate.is_open(), success, "repeated reports never reopen it");
    }
}

/// Outcome first, then the loss report.
#[test]
fn outcome_before_loss_success_stays_open_failure_closes() {
    for success in [true, false] {
        let mut s = stuck();
        let gate = s.f.maintenance.gate().clone();
        // The outcome is reported while the target is still alive; its exit
        // (the delayed effect of the signal, or an unrelated exit) comes after.
        terminate_stuck_with(&mut s.maint, &gate, &mut |_, _| Ok(success)).unwrap();
        assert!(gate.is_open());
        Stuck::kill(&s.c, s.pid);
        assert_eq!(s.finish(), success, "success keeps it open; failure closes");
    }
}
