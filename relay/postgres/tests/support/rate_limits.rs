//! QUOTA-2 (V2-META-012, V2-RECV-032/038, V2-RELAY-022): the established-route limit on PostgreSQL. The admission
//! order is permit, advisory lock, relay time, replay, deadline, currency, route limit, custody charge (F5-gpt-01).
//! A route refusal is inner TRY_LATER from an XID-free transaction; a unit is returned when the admission is refused
//! or rolled back before COMMIT.
use super::custody::{id, DAY, H, T0};
use super::wire::envelope_with;
use super::*;
use sigrelay_relay_conformance::limits::{route_limited, ManualClock};
use sigrelay_relay_interface::rate::{Ledger, RouteQuota};
use sigrelay_relay_postgres::custody::{Config, Stage};
use std::sync::{atomic::AtomicUsize, mpsc};
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(20);

/// One fresh admission on route `q` with send deadline `deadline` under the serving process's `limits`: the raw
/// result.
fn send(
    limits: &Ledger,
    s: &mut Store,
    q: u16,
    nonce: u32,
    deadline: u64,
) -> Result<Vec<Vec<u8>>, Error> {
    let env = envelope_with(nonce, 0, deadline, &[]);
    s.execute(Input::Submit(Admission {
        account: id(3, q),
        device: id(4, q),
        generation: 2,
        enrollment: [0; 16],
        route: id(1, q),
        envelope: &env,
        quota: RouteQuota::new(limits, id(1, q)),
    }))
}
/// The `SubmitResultCore` status of a processed result.
fn code(r: &[Vec<u8>]) -> u16 {
    assert_eq!(r.len(), 1);
    u16::from_be_bytes(r[0][24..26].try_into().unwrap())
}
/// A route refusal: inner TRY_LATER with seq, ordinal and newest marker absent.
fn try_later(r: &[Vec<u8>]) -> bool {
    code(r) == 0x9203 && r[0][26..32] == [0, 1, 0, 1, 0, 1]
}
fn route_limited_fixture(queues: u16) -> (H, ManualClock) {
    let mut h = H::new(Config::default(), queues, DAY);
    let clock = ManualClock::default();
    clock.set(1_000);
    h.tx.limits = route_limited(&clock);
    (h, clock)
}
fn int(h: &H, sql: &str) -> i64 {
    h.c.sql("postgres").query_one(sql, &[]).unwrap().get(0)
}
fn next_xid(h: &H) -> i64 {
    int(
        h,
        "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
    )
}

#[test]
fn route_limit_shared_suite_postgres() {
    let mut f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let clock = ManualClock::default();
    f.limits = route_limited(&clock);
    suite::route_limits(&f, &clock);
}

#[test]
fn a_route_refusal_changes_no_custody_slot_counter_replay_or_position() {
    let (h, _) = route_limited_fixture(2);
    let mut s = h.serving();
    let deadline = T0 + 50_000;
    for n in 0..3 {
        assert_eq!(
            code(&send(&h.tx.limits, &mut s, 0, n, deadline).unwrap()),
            0x9201
        );
    }
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    let state = || {
        (
            h.m.slot_counter(slot).unwrap(),
            int(&h, &format!("SELECT count(*) FROM relay.custody_s{slot}")),
            int(&h, "SELECT count(*) FROM relay.replay"),
            int(
                &h,
                "SELECT (sum(seq) + sum(ordinal))::int8 FROM relay.directions",
            ),
        )
    };
    let reached = Arc::new(AtomicUsize::new(0));
    let seen = reached.clone();
    s.set_admission_hook(Some(Arc::new(move |_| {
        seen.fetch_add(1, Ordering::SeqCst);
        false
    })));
    let (before, xid) = (state(), next_xid(&h));
    for n in 3..13 {
        assert!(try_later(
            &send(&h.tx.limits, &mut s, 0, n, deadline).unwrap()
        ));
    }
    assert_eq!(
        state(),
        before,
        "slot counter, custody, replay and positions unchanged"
    );
    assert_eq!(next_xid(&h), xid, "every refusal committed without an XID");
    assert_eq!(
        reached.load(Ordering::SeqCst),
        0,
        "no refusal reached the custody charge"
    );
    // The other route has its own units.
    assert_eq!(
        code(&send(&h.tx.limits, &mut s, 1, 20, deadline).unwrap()),
        0x9201
    );
}

#[test]
fn the_route_limit_spans_store_sessions_and_a_fresh_ledger_starts_empty() {
    let (mut h, clock) = route_limited_fixture(1);
    let deadline = T0 + 50_000;
    let (mut a, mut b) = (h.serving(), h.serving());
    for n in 0..2 {
        assert_eq!(
            code(&send(&h.tx.limits, &mut a, 0, n, deadline).unwrap()),
            0x9201
        );
    }
    assert_eq!(
        code(&send(&h.tx.limits, &mut b, 0, 2, deadline).unwrap()),
        0x9201
    );
    assert!(try_later(
        &send(&h.tx.limits, &mut a, 0, 3, deadline).unwrap()
    ));
    assert!(try_later(
        &send(&h.tx.limits, &mut b, 0, 3, deadline).unwrap()
    ));
    // A new SQL session of the same serving process keeps the count (memory only, not per connection).
    drop((a, b));
    let mut c = h.serving();
    assert!(try_later(
        &send(&h.tx.limits, &mut c, 0, 3, deadline).unwrap()
    ));
    clock.set(61_000);
    assert_eq!(
        code(&send(&h.tx.limits, &mut c, 0, 3, deadline).unwrap()),
        0x9201
    );
    // A process restart builds a new ledger (V2-META-010): it starts empty although custody and replay survive.
    let restarted = ManualClock::default();
    h.tx.limits = route_limited(&restarted);
    for n in 4..7 {
        assert_eq!(
            code(&send(&h.tx.limits, &mut c, 0, n, deadline).unwrap()),
            0x9201
        );
    }
    assert!(try_later(
        &send(&h.tx.limits, &mut c, 0, 7, deadline).unwrap()
    ));
}

#[test]
fn an_admission_refused_or_rolled_back_before_commit_returns_its_route_unit() {
    let (h, _) = route_limited_fixture(1);
    let mut s = h.serving();
    let deadline = T0 + 50_000;
    // Five admissions aborted after the custody charge and three after the part inserts: each rolls back
    // (Rejected), and none keeps its route unit.
    let aborts = Arc::new(AtomicUsize::new(0));
    let count = aborts.clone();
    s.set_admission_hook(Some(Arc::new(move |stage| {
        let n = count.fetch_add(1, Ordering::SeqCst);
        match stage {
            Stage::Charged { .. } => n < 5,
            Stage::Inserted { .. } => n < 11,
            Stage::Refused { .. } | Stage::Committing => false,
        }
    })));
    for n in 0..8 {
        assert_eq!(
            send(&h.tx.limits, &mut s, 0, n, deadline),
            Err(Error::Rejected)
        );
    }
    assert_eq!(int(&h, "SELECT count(*) FROM relay.replay"), 0);
    s.set_admission_hook(None);
    for n in 8..11 {
        assert_eq!(
            code(&send(&h.tx.limits, &mut s, 0, n, deadline).unwrap()),
            0x9201
        );
    }
    assert!(try_later(
        &send(&h.tx.limits, &mut s, 0, 11, deadline).unwrap()
    ));
}

#[test]
fn a_custody_refusal_returns_its_route_unit() {
    // A full slot (small labelled S_max): every attempt reaches the custody charge and is refused there. Had the
    // route units been kept, only the first three of ten would have reached it.
    use sigrelay_relay_postgres::capacity::Limits;
    const MIB: u64 = 1024 * 1024;
    let config = Config {
        limits: Limits {
            s_max: 4 * MIB,
            s_fix: MIB,
        },
        ..Config::default()
    };
    let mut h = H::with_period(config, 1, DAY);
    let mut s = h.serving();
    while h.submit(&mut s, 0, 4).is_ok() {}
    let clock = ManualClock::default();
    h.tx.limits = route_limited(&clock);
    let refused = Arc::new(AtomicUsize::new(0));
    let seen = refused.clone();
    s.set_admission_hook(Some(Arc::new(move |stage| {
        if matches!(stage, Stage::Refused { .. }) {
            seen.fetch_add(1, Ordering::SeqCst);
        }
        false
    })));
    // The largest bucket, as filled: a smaller envelope could still fit.
    let deadline = T0 + 50_000;
    for n in 0..10 {
        let env = envelope_with(1_000 + n, 4, deadline, &[]);
        let r = s.execute(Input::Submit(Admission {
            account: id(3, 0),
            device: id(4, 0),
            generation: 2,
            enrollment: [0; 16],
            route: id(1, 0),
            envelope: &env,
            quota: RouteQuota::new(&h.tx.limits, id(1, 0)),
        }));
        assert!(!matches!(&r, Ok(r) if code(r) == 0x9201), "slot is full");
    }
    assert_eq!(refused.load(Ordering::SeqCst), 10);
}

/// F5-gpt-01: relay time is read under the admission lock. Store A holds the lock at its custody charge while
/// store B, with send deadline D read at D - 1, waits for the lock; relay time passes `at` before A releases it.
/// Returns B's result code and whether A was admitted.
fn decided_after_the_lock_wait(at: u64) -> (u16, u16) {
    let h = H::new(Config::default(), 2, DAY);
    let d = T0 + 50_000;
    h.set_clock(d - 1);
    let (mut a, mut b) = (h.serving(), h.serving());
    let (holding, held) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let released = std::sync::Mutex::new(released);
    a.set_admission_hook(Some(Arc::new(move |stage| {
        if matches!(stage, Stage::Charged { .. }) {
            holding.send(()).unwrap();
            released.lock().unwrap().recv_timeout(WAIT).unwrap();
        }
        false
    })));
    let limits = h.tx.limits.clone();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| code(&send(&limits, &mut a, 0, 1, d + 100_000).unwrap()));
        held.recv_timeout(WAIT).unwrap();
        let second = scope.spawn(|| code(&send(&limits, &mut b, 1, 2, d).unwrap()));
        // B is queued on the advisory lock that A holds.
        let start = Instant::now();
        let mut sql = h.c.sql("postgres");
        while sql
            .query_one(
                "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted",
                &[],
            )
            .unwrap()
            .get::<_, i64>(0)
            == 0
        {
            assert!(
                start.elapsed() < WAIT,
                "B never waited on the admission lock"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
        drop(sql);
        h.set_clock(at);
        release.send(()).unwrap();
        let (a, b) = (first.join().unwrap(), second.join().unwrap());
        let seq: i64 =
            h.c.sql("postgres")
                .query_one(
                    "SELECT seq FROM relay.directions WHERE route = $1",
                    &[&&id(1, 1)[..]],
                )
                .unwrap()
                .get(0);
        assert_eq!(
            seq,
            i64::from(b == 0x9201),
            "B holds a position only if admitted"
        );
        (b, a)
    })
}

#[test]
fn the_send_deadline_is_judged_at_relay_time_read_under_the_admission_lock() {
    // Relay time passed the deadline while B waited: inner REJECTED (V2-RECV-038), although B read D - 1 first.
    assert_eq!(decided_after_the_lock_wait(T0 + 50_001), (0x9204, 0x9201));
    // Control: at exactly D the same wait admits B.
    assert_eq!(decided_after_the_lock_wait(T0 + 50_000), (0x9201, 0x9201));
}

/// Q2-ASTRA-01: units left on route 0 after one admission whose hook unwinds at the first stage `at` accepts.
fn units_after_an_unwind(at: fn(&Stage) -> bool) -> usize {
    let (h, _) = route_limited_fixture(1);
    let mut s = h.serving();
    s.set_admission_hook(Some(Arc::new(move |stage| {
        if at(&stage) {
            panic!("labelled unwind at {stage:?}");
        }
        false
    })));
    let limits = h.tx.limits.clone();
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        send(&limits, &mut s, 0, 1, T0 + 50_000)
    }));
    assert!(unwound.is_err(), "the hook unwound");
    (0..4)
        .take_while(|_| {
            RouteQuota::new(&limits, id(1, 0))
                .reserve()
                .map(|d| d.keep())
                .is_ok()
        })
        .count()
}

#[test]
fn the_route_unit_is_final_once_commit_is_invoked_and_an_earlier_unwind_returns_it() {
    // Once COMMIT is invoked the unit stays, also if the driver call unwinds (the outcome is then unknown).
    assert_eq!(
        units_after_an_unwind(|s| matches!(s, Stage::Committing)),
        2,
        "one of three units kept"
    );
    // An unwind earlier in the admission (after the part inserts) rolls it back and returns the unit, once.
    assert_eq!(
        units_after_an_unwind(|s| matches!(s, Stage::Inserted { .. })),
        3,
        "the unit returned"
    );
}
