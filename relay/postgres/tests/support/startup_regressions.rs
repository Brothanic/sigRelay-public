//! Same-postmaster startup regressions for the custody index and replay expiry.
use super::super::custody::{fetch, id, DAY, H, T0, W};
use super::super::*;
use sigrelay_relay_postgres::crash::{self, Act};
use sigrelay_relay_postgres::custody::{Config, Stage};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[test]
fn a_submit_held_across_startup_is_fetchable_after_its_retry() {
    let mut h = H::new(Config::default(), 1, DAY);
    let gate = h.m.gate().clone();
    let mut serving = h.serving();
    let env = wire::envelope_with(1, 0, T0 + 50_000, &[]);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let submit = |s: &mut Store| {
        s.execute(Input::Submit(Admission {
            account: id(3, 0),
            device: id(4, 0),
            generation: 2,
            enrollment: [0; 16],
            route: id(1, 0),
            envelope: &env,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, id(1, 0)),
        }))
    };
    let (inserted, ready) = mpsc::channel();
    let (release, commit) = mpsc::channel();
    let commit = std::sync::Mutex::new(commit);
    serving.set_admission_hook(Some(Arc::new(move |stage| {
        if matches!(stage, Stage::Inserted { .. }) {
            inserted.send(()).unwrap();
            commit
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(20))
                .unwrap();
        }
        false
    })));
    let passed_r1a = Arc::new(AtomicBool::new(false));
    let (startup, first, early) = std::thread::scope(|scope| {
        let admission = scope.spawn(|| submit(&mut serving));
        ready.recv_timeout(Duration::from_secs(10)).unwrap();
        // Model the loss report from a different session. This uses the real gate and the same running postmaster.
        gate.session_lost(None);
        assert!(!gate.is_open());
        let milestone = passed_r1a.clone();
        let startup = scope.spawn(|| {
            crash::set_hook(Some(Box::new(move |point| {
                if point == "startup.after_r1a" {
                    milestone.store(true, Ordering::SeqCst);
                }
                Act::Go
            })));
            let result = h.startup();
            crash::set_hook(None);
            result
        });
        // Before the fix this request is R1b's first hold, after loading bounds. With the fix it is R0's drain,
        // before R1a. Both paths are held by this Submit until we let its transaction commit.
        let deadline = Instant::now() + Duration::from_secs(10);
        while !gate.writer_waiting() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        let waiting = gate.writer_waiting();
        let early = passed_r1a.load(Ordering::SeqCst);
        release.send(()).unwrap();
        let first = admission.join().unwrap();
        let started = startup.join().unwrap();
        assert!(
            waiting,
            "startup requested the gate with the Submit still in flight"
        );
        (started, first, early)
    });
    startup.unwrap();
    // D4-opus-01 (V2-RELAY-022): the Submit committed before startup took the gate, so it answers its committed
    // result; a refusal here would claim no state change for an admitted message.
    let first = first.unwrap();
    assert_eq!(first[0][24..26], 0x9201u16.to_be_bytes());
    assert_eq!(u64::from_be_bytes(first[0][28..36].try_into().unwrap()), 1);
    serving.set_admission_hook(None);
    let mut s = h.serving();
    // A fresh admission would hit this hook and roll back. Only the live replay path may acknowledge success.
    s.set_admission_hook(Some(Arc::new(|_| true)));
    let ack = submit(&mut s).unwrap();
    assert_eq!(ack[0][24..26], 0x9201u16.to_be_bytes());
    let seq = u64::from_be_bytes(ack[0][28..36].try_into().unwrap());
    assert_eq!(seq, 1, "the retry acknowledged the committed original");
    let (page, more) = fetch(&mut s, 0, 0, 64).unwrap();
    assert_eq!(page.len(), 1, "the acknowledged Submit must be fetchable");
    assert!(!more);
    assert!(
        page[0].0 == seq && page[0].1 == env,
        "fetch returned the original Submit"
    );
    assert!(
        !early,
        "startup reached R1a while the Submit still held its guard"
    );
}

#[test]
fn startup_does_not_restore_expired_replay_after_phase_two() {
    replay_expiry("mutable.replay.phase2", 2);
}

#[test]
fn startup_does_not_restore_expired_replay_after_phase_three() {
    replay_expiry("mutable.replay.phase3", 3);
}

fn replay_expiry(interrupted: &'static str, phase: i16) {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    // Bring the two replay expiries close to the test clock while leaving both rows live at the interrupted cut.
    let cutoff = 2 * W;
    assert_eq!(
        h.c.sql("postgres")
            .execute("UPDATE relay.replay SET expires = $1 + seq - 2", &[&cutoff])
            .unwrap(),
        2
    );

    interrupt_replay(&mut h, interrupted);
    let before = replay_record(&h);
    assert_eq!(
        (before.get::<_, i16>(0), before.get::<_, i16>(1)),
        (4, phase)
    );

    // Advance past the first expiry while the second row is still live. A window boundary is crossed so the
    // expired row must be gone for the new durable coverage claim to hold.
    h.set_clock(cutoff as u64);
    let visible = i64::from(phase == 2);
    let counts = |h: &H| replay_counts(&mut h.c.sql("postgres"), cutoff);

    assert_eq!(counts(&h), (visible, visible, 2));
    let connect = super::superuser(&h.c);
    let restored = std::rc::Rc::new(std::cell::Cell::new(None));
    let observed = restored.clone();
    crash::set_hook(Some(Box::new(move |point| {
        if point == "mutable.replay.phase4" && observed.get().is_none() {
            observed.set(Some(replay_counts(&mut connect(), cutoff)));
        }
        Act::Go
    })));
    let started = h.startup();
    crash::set_hook(None);
    started.unwrap();
    assert!(h.m.healthy());
    assert_eq!(replay_record(&h).get::<_, i64>(2), cutoff);
    assert_eq!(
        counts(&h),
        (0, 1, 0),
        "startup restored an expired replay row"
    );
    assert_eq!(
        restored.get(),
        Some((0, 1, 2)),
        "phase 4 must never restore the expired row"
    );
}

fn interrupt_replay(h: &mut H, interrupted: &'static str) {
    // Fail immediately after the phase commit, then refuse each retry after alignment and before any phase SQL.
    // This leaves the real durable marker and holding rows without restarting the postmaster.
    let fired = std::rc::Rc::new(std::cell::Cell::new(false));
    let seen = fired.clone();
    crash::set_hook(Some(Box::new(move |point| {
        if point == interrupted {
            seen.set(true);
            Act::Fail
        } else if point == "burn.after" && seen.get() {
            Act::Fail
        } else {
            Act::Go
        }
    })));
    let tick = h.tick();
    crash::set_hook(None);
    assert!(tick.is_err() && fired.get());
}

fn replay_record(h: &H) -> postgres::Row {
    h.c.sql("postgres")
        .query_one(
            "SELECT mrb_table, mrb_phase, exp_cov_t FROM \
         (SELECT * FROM relay_maint.round_a UNION ALL SELECT * FROM relay_maint.round_b) r \
         ORDER BY gen DESC LIMIT 1",
            &[],
        )
        .unwrap()
}

#[test]
fn startup_rejects_replay_copy_count_mismatch_before_committing_phase_four() {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    let replay_ids = |h: &H| {
        h.c.sql("postgres")
            .query("SELECT seq, ordinal FROM relay.replay ORDER BY seq", &[])
            .unwrap()
            .iter()
            .map(|row| (row.get::<_, i64>(0), row.get::<_, i64>(1)))
            .collect::<Vec<_>>()
    };
    let expected = replay_ids(&h);
    assert_eq!(expected, [(1, 1), (2, 2)]);
    interrupt_replay(&mut h, "mutable.replay.phase3");

    let seen = std::rc::Rc::new(std::cell::Cell::new(false));
    let observed = seen.clone();
    crash::set_hook(Some(Box::new(move |point| {
        if point == "fault.replay_recovery_counts" {
            observed.set(true);
            Act::Fail
        } else {
            Act::Go
        }
    })));
    let failed = h.startup();
    crash::set_hook(None);
    assert!(seen.get(), "recovery reached the count check");
    assert!(failed.is_err());
    assert!(!h.m.healthy());

    let row = replay_record(&h);
    assert_eq!((row.get::<_, i16>(0), row.get::<_, i16>(1)), (4, 3));
    assert_eq!(
        replay_counts(&mut h.c.sql("postgres"), T0 as i64),
        (0, 0, 2)
    );
    h.startup().unwrap();
    assert!(h.m.healthy());
    let row = replay_record(&h);
    assert_eq!((row.get::<_, i16>(0), row.get::<_, i16>(1)), (0, 0));
    assert_eq!(
        replay_counts(&mut h.c.sql("postgres"), T0 as i64),
        (0, 2, 0)
    );
    assert_eq!(replay_ids(&h), expected);
}

fn replay_counts(c: &mut postgres::Client, cutoff: i64) -> (i64, i64, i64) {
    let row = c
        .query_one(
            "SELECT (SELECT count(*) FROM relay.replay WHERE expires < $1), \
         (SELECT count(*) FROM relay.replay WHERE expires >= $1), \
         (SELECT count(*) FROM relay_maint.h_replay)",
            &[&cutoff],
        )
        .unwrap();
    (row.get(0), row.get(1), row.get(2))
}

/// FIXB-DRAIN-TESTS: a Submit paused at its inserts (its caller holds the read guard, its backend is idle in a
/// transaction) until `release` sends or 60 s pass.
fn paused_submit(serving: &mut Store) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (inserted, ready) = mpsc::channel();
    let (release, wait) = mpsc::channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    serving.set_admission_hook(Some(Arc::new(move |stage| {
        if matches!(stage, Stage::Inserted { .. }) {
            inserted.send(()).unwrap();
            let _ = wait.lock().unwrap().recv_timeout(Duration::from_secs(60));
        }
        false
    })));
    (ready, release)
}

/// The admission the drain tests pause, and its envelope.
fn drain_submit(s: &mut Store, env: &[u8]) -> Result<Vec<Vec<u8>>, Error> {
    let limits = sigrelay_relay_conformance::limits::unmetered();
    s.execute(Input::Submit(Admission {
        account: id(3, 0),
        device: id(4, 0),
        generation: 2,
        enrollment: [0; 16],
        route: id(1, 0),
        envelope: env,
        quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, id(1, 0)),
    }))
}

/// After a drain case: a new attempt of the same Submit is admitted once and FETCH returns it once (the terminated
/// original never committed).
fn retried_once(h: &H, env: &[u8]) {
    let mut s = h.serving();
    let ack = drain_submit(&mut s, env).unwrap();
    assert_eq!(ack[0][24..26], 0x9201u16.to_be_bytes());
    let (page, more) = fetch(&mut s, 0, 0, 64).unwrap();
    assert!(page.len() == 1 && !more && page[0].1 == env, "one message");
}

#[test]
fn a_submit_held_past_the_drain_escalation_fails_startup_closed_before_r1a() {
    // FIXB-DRAIN-TESTS (FIXB-OPUS-03): R0's drain waits B_drain, cancels, terminates the Submit's backend and gives up
    // while the caller still holds its read guard. Startup fails closed before R1a (`Disconnected`, the gate closed,
    // reconcile required, no operator state: retryable). Once the caller lets go a new startup succeeds.
    let mut h = H::new(Config::default(), 1, DAY);
    let gate = h.m.gate().clone();
    let mut serving = h.serving();
    let env = wire::envelope_with(1, 0, T0 + 50_000, &[]);
    let (ready, release) = paused_submit(&mut serving);
    let passed_r1a = Arc::new(AtomicBool::new(false));
    let (started, first) = std::thread::scope(|scope| {
        let admission = scope.spawn(|| drain_submit(&mut serving, &env));
        ready.recv_timeout(Duration::from_secs(10)).unwrap();
        let milestone = passed_r1a.clone();
        crash::set_hook(Some(Box::new(move |point| {
            if point == "startup.after_r1a" {
                milestone.store(true, Ordering::SeqCst);
            }
            Act::Go
        })));
        let started = h.startup();
        crash::set_hook(None);
        release.send(()).unwrap();
        (started, admission.join().unwrap())
    });
    assert!(matches!(started, Err(Error::Disconnected)), "{started:?}");
    assert!(!gate.is_open(), "the gate stays closed");
    assert!(h.m.reconcile_required());
    assert!(h.m.operator_state().is_none(), "retryable");
    assert!(!passed_r1a.load(Ordering::SeqCst), "R1a did not run");
    assert!(first.is_err(), "the terminated Submit did not commit");
    serving.set_admission_hook(None);
    drop(serving);
    h.startup().unwrap();
    retried_once(&h, &env);
}

#[test]
fn a_drain_that_terminates_a_backend_waits_for_its_exit_before_r1a() {
    // FIXB-DRAIN-TESTS (FIXB-OPUS-03): the drain terminates the stuck Submit's backend, and its caller lets go of the
    // read guard as soon as that backend is gone, within the last escalation window. The hold drains, R0 waits until
    // the signalled incarnation has left (`DRAIN_PRESENT`, the array-bound exit check, runs here), and startup goes on
    // through R1a and succeeds. POSTC8-ASTRA-02: the labelled exit-sample seam reports the first sample as present
    // (as for a backend still exiting); R1a must follow only a later, real absent sample, so removing the wait fails.
    use std::cell::RefCell;
    use std::rc::Rc;
    let mut h = H::new(Config::default(), 1, DAY);
    let mut serving = h.serving();
    let env = wire::envelope_with(1, 0, T0 + 50_000, &[]);
    let (ready, release) = paused_submit(&mut serving);
    let connect = super::superuser(&h.c);
    let passed_r1a = Arc::new(AtomicBool::new(false));
    let events: Rc<RefCell<Vec<&'static str>>> = Rc::default();
    let (started, first, gone) = std::thread::scope(|scope| {
        let admission = scope.spawn(|| drain_submit(&mut serving, &env));
        ready.recv_timeout(Duration::from_secs(10)).unwrap();
        // The watcher releases the caller once its backend has been terminated (it was idle in a transaction).
        let mut watch = connect();
        let watcher = scope.spawn(move || {
            let busy = |c: &mut postgres::Client| -> i64 {
                c.query_one(
                    "SELECT count(*) FROM pg_stat_activity WHERE usename = 'relay_serving' AND xact_start IS NOT NULL",
                    &[],
                )
                .unwrap()
                .get(0)
            };
            assert_eq!(busy(&mut watch), 1, "the paused Submit's transaction");
            let deadline = Instant::now() + Duration::from_secs(30);
            let mut gone = false;
            while Instant::now() < deadline {
                if busy(&mut watch) == 0 {
                    gone = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            drop(watch);
            release.send(()).unwrap();
            gone
        });
        let milestone = passed_r1a.clone();
        let order = events.clone();
        crash::set_hook(Some(Box::new(move |point| {
            if point == "startup.after_r1a" {
                milestone.store(true, Ordering::SeqCst);
                order.borrow_mut().push("r1a");
            }
            Act::Go
        })));
        let samples = events.clone();
        sigrelay_relay_postgres::blocks::set_presence_hook(Some(Box::new(move |present| {
            let mut log = samples.borrow_mut();
            if log.is_empty() {
                log.push("forced present");
                return true;
            }
            log.push(if present { "present" } else { "absent" });
            present
        })));
        let started = h.startup();
        sigrelay_relay_postgres::blocks::set_presence_hook(None);
        crash::set_hook(None);
        let gone = watcher.join().unwrap();
        (started, admission.join().unwrap(), gone)
    });
    assert!(gone, "the drain terminated the backend");
    started.unwrap();
    assert!(passed_r1a.load(Ordering::SeqCst));
    let events = events.borrow();
    let at = |e: &str| events.iter().position(|x| *x == e);
    assert_eq!(
        at("forced present"),
        Some(0),
        "the exit check ran: {events:?}"
    );
    let absent = at("absent").expect("a later real sample found the backend gone");
    assert!(
        at("r1a").is_some_and(|r| r > absent),
        "R1a only after an absent sample: {events:?}"
    );
    assert!(first.is_err(), "the terminated Submit did not commit");
    serving.set_admission_hook(None);
    drop(serving);
    assert!(h.m.healthy());
    retried_once(&h, &env);
}

#[test]
fn a_broken_backend_check_helper_at_the_startup_drain_latches_the_inventory_state() {
    // FIXB-DRAIN-CLASSIFY (FIXB-OPUS-05): R0's drain is startup's first SQL, before R1a. Its statement error on a live
    // connection (the backend-check helper, part of the R1 inventory, is missing) is the R1 inventory state, as R1a
    // would report it, not a retryable failure without a reason. Restored, a new startup clears it.
    use sigrelay_relay_postgres::maintenance::OperatorState;
    let mut h = H::new(Config::default(), 1, DAY);
    h.update("ALTER FUNCTION public.relay_backend_horizons() RENAME TO relay_backend_horizons_off");
    let started = h.startup();
    assert!(matches!(started, Err(Error::Rejected)), "{started:?}");
    assert_eq!(h.m.operator_state(), Some(OperatorState::Inventory));
    assert!(!h.m.gate().is_open());
    h.update("ALTER FUNCTION public.relay_backend_horizons_off() RENAME TO relay_backend_horizons");
    h.startup().unwrap();
    assert!(h.m.operator_state().is_none());
    assert!(h.m.healthy());
}
