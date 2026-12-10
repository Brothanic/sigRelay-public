//! FETCH without the admission key: its wake binding, its two observed cuts and its place in the drain.
use super::custody::{fetch, hook, DAY, H};
use super::*;
use sigrelay_relay_edge::http::{Events, Wake};
use sigrelay_relay_postgres::custody::{Config, Stage};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

/// How many serving sessions wait on a lock now.
fn lock_waiters(sql: &mut postgres::Client) -> i64 {
    sql.query_one(
        "SELECT count(*) FROM pg_stat_activity WHERE usename='relay_serving' AND wait_event_type='Lock'",
        &[],
    )
    .unwrap()
    .get(0)
}

/// A fresh reader's first FETCH (its wake source is not bound yet) runs while a SUBMIT holds the admission key with
/// its rows inserted. It returns an empty page before the SUBMIT may go on, and the commit then wakes the reader.
#[test]
fn a_first_fetch_passes_a_paused_submit_and_its_commit_wakes_the_reader() {
    let h = H::new(Config::default(), 1, DAY);
    let mut reader = h.serving();
    let mut wake = reader.events().unwrap();
    let (inserted, ready) = mpsc::channel();
    let (tell, told) = mpsc::channel();
    let told = Mutex::new(told);
    let probe = Mutex::new(h.c.sql("postgres"));
    let expired = Arc::new(Mutex::new(None));
    let reason = expired.clone();
    let mut writer = h.serving();
    writer.set_admission_hook(hook(move |stage| {
        if !matches!(stage, Stage::Inserted { .. }) {
            return false;
        }
        inserted.send(()).unwrap();
        // Two bounded waits, so a slow host is not reported as a FETCH that waits for this SUBMIT: the reader starts
        // its FETCH, then it has its page. An expired wait aborts the SUBMIT and says which one it was.
        let told = told.lock().unwrap();
        let bound = Duration::from_secs(10);
        let why = if told.recv_timeout(bound).is_err() {
            "the reader did not start its FETCH"
        } else if told.recv_timeout(bound).is_ok() {
            return false;
        } else if lock_waiters(&mut probe.lock().unwrap()) > 0 {
            "FETCH waits on a lock while the SUBMIT is paused"
        } else {
            "FETCH waits on no lock, but the reader did not release the SUBMIT"
        };
        *reason.lock().unwrap() = Some(why);
        true
    }));
    let tx = h.tx.clone();
    let writer = std::thread::spawn(move || tx.submit(&mut writer, 0, 0));
    let first = ready.recv_timeout(Duration::from_secs(10)).map(|()| {
        // The outcome is in `expired` if the hook is gone.
        let _ = tell.send(());
        fetch(&mut reader, 0, 0, 64)
    });
    let early = wake.wait(Duration::ZERO).unwrap();
    let released = tell.send(());
    let submitted = writer.join().unwrap();
    let first = first.expect("the SUBMIT did not reach its insertion");
    assert_eq!(*expired.lock().unwrap(), None, "the SUBMIT's pause expired");
    released.unwrap();
    assert_eq!(submitted, Ok(1));
    let (page, more) = first.unwrap();
    assert!(
        page.is_empty() && !more,
        "uncommitted admission was visible"
    );
    assert!(early == Wake::Timeout, "nothing had committed yet");
    assert!(
        wake.wait(Duration::from_secs(3)).unwrap() == Wake::Event,
        "the commit wakes the bound reader"
    );
    let (page, more) = fetch(&mut reader, 0, 0, 64).unwrap();
    assert_eq!(page.iter().map(|(seq, _)| *seq).collect::<Vec<_>>(), [1]);
    assert!(!more);
}

/// The store reads relay time as one day plus each of `readings` in turn; the last one repeats. Returns the number of
/// readings taken.
fn script(store: &mut Store, readings: &'static [u64]) -> Arc<AtomicU64> {
    let taken = Arc::new(AtomicU64::new(0));
    let samples = taken.clone();
    store.set_test_clock(Arc::new(move || {
        let i = usize::try_from(samples.fetch_add(1, Ordering::SeqCst)).unwrap();
        DAY as u64 + readings[i.min(readings.len() - 1)]
    }));
    taken
}

/// The device's cursor on the queue and the version of its row, which every write to the row changes.
fn entitlement(f: &F) -> (i64, i64, String) {
    let row = f
        .cluster
        .sql(&f.db)
        .query_one(
            "SELECT cursor_seq,cursor_ordinal,xmin::text FROM relay.entitlements WHERE device=$1 AND queue=$2",
            &[&&P_DEVICE[..], &&QUEUE[..]],
        )
        .unwrap();
    (row.get(0), row.get(1), row.get(2))
}

/// The first message expires between the two readings and the head does not move: the page is selected again at the
/// second reading and has all other messages. Nothing durable changes, a subscription stays live, and a later FETCH
/// from the same position gets the messages that are left by then.
#[test]
fn an_expiry_between_the_readings_selects_the_page_again_and_changes_nothing() {
    for op in [Operation::Fetch, Operation::Subscribe] {
        let f = F::new(Arc::new(support::Cluster::initialized()), 0);
        let mut sender = f.port();
        for (id, at) in [(1, 100), (2, 110), (3, 120)] {
            f.clock(at);
            suite::submit(&mut sender, id);
        }
        let before = entitlement(&f);
        let mut p = f.port();
        // The first message is alive at the first reading and expired at the second. A second attempt would do the
        // same to the second message and would lose it.
        let taken = script(&mut p.store, &[100, 101, 110, 111]);
        let request = suite::fetch(op, QUEUE, 0, 64);
        let request = Request::decode(MESSAGES, &request).unwrap();
        let (answer, stream) = if op == Operation::Fetch {
            (p.exchange(request).unwrap(), None)
        } else {
            let stream = p.subscribe(request).unwrap();
            (p.next_page(stream).unwrap().unwrap(), Some(stream))
        };
        assert_eq!(&answer.as_bytes()[88..92], &[0x92, 0x00, 0, 5], "OK");
        let page = signed_bootstrap::reader::page(answer.as_bytes(), op);
        assert!(!page.more());
        let got: Vec<_> = page
            .positions()
            .map(Result::unwrap)
            .map(|pos| (pos.seq, pos.ordinal))
            .collect();
        assert_eq!(got, [(2, Some(2)), (3, Some(3))]);
        assert_eq!(taken.load(Ordering::SeqCst), 2, "one attempt");
        assert_eq!(entitlement(&f), before, "the cursor row was not written");
        if let Some(stream) = stream {
            let idle = p.next_page(stream).unwrap();
            assert!(idle.is_none(), "the subscription is still live");
            p.reconnect().unwrap();
        }

        script(&mut p.store, &[111]);
        let later = first_answer(&mut p, Operation::Fetch).unwrap();
        assert_messages(&later, Operation::Fetch, &[3]);
        assert_eq!(entitlement(&f), before, "the cursor row was not written");
    }
}

/// Only the lookahead message, which is not on the page, expires between the two readings: FETCH selects again at the
/// second reading, and the page does not promise more.
#[test]
fn a_lookahead_that_expires_between_the_readings_promises_no_more() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut sender = f.port();
    // The later message expires first.
    for (id, at) in [(1, 120), (2, 110)] {
        f.clock(at);
        suite::submit(&mut sender, id);
    }
    let mut p = f.port();
    let request = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let mut fetched = |readings| {
        let taken = script(&mut p.store, readings);
        let raw = suite::exchange(&mut p, &request);
        let page = signed_bootstrap::reader::page(&raw, Operation::Fetch);
        let got: Vec<_> = page.positions().map(|pos| pos.unwrap().seq).collect();
        (got, page.more(), taken.load(Ordering::SeqCst))
    };
    assert_eq!(fetched(&[110]), (vec![1], true, 2), "both are alive");
    assert_eq!(
        fetched(&[110, 111]),
        (vec![1], false, 2),
        "the second selection no longer sees the lookahead"
    );
}

/// One counted message expires between the two readings: HIGH_WATER counts again at the second reading, without it.
#[test]
fn high_water_counts_again_when_a_counted_message_expires_between_the_readings() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut sender = f.port();
    for (id, at) in [(1, 100), (2, 110)] {
        f.clock(at);
        suite::submit(&mut sender, id);
    }
    let mut p = f.port();
    let mut counted = |readings| {
        let taken = script(&mut p.store, readings);
        let high = super::control_regressions::high_water(&mut p);
        (high, taken.load(Ordering::SeqCst))
    };
    assert_eq!(counted(&[100]), ([3, 2, 0, 0, 2], 2), "both are alive");
    assert_eq!(
        counted(&[100, 101]),
        ([3, 2, 0, 0, 1], 2),
        "the second count has only the surviving message"
    );
}

/// The next XID of the whole cluster stays the same across FETCH, SUBSCRIBE and HIGH_WATER, on an empty queue (the
/// first FETCH also binds its wake) and with a message. A SUBMIT, as the control, moves it.
#[test]
fn fetch_subscribe_and_high_water_assign_no_xid() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut sender = f.port();
    let mut p = f.port();
    let mut sql = f.cluster.sql(&f.db);
    let mut next_xid = || -> i64 {
        sql.query_one(
            "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
            &[],
        )
        .unwrap()
        .get(0)
    };
    for messages in 0..2u8 {
        let before = next_xid();
        let objects = 1 + 2 * usize::from(messages);
        let raw = suite::exchange(&mut p, &suite::fetch(Operation::Fetch, QUEUE, 0, 64));
        assert_eq!(&raw[88..90], &[0x92, 0x00], "OK");
        assert_eq!(suite::entries(&raw).len(), objects);
        assert_eq!(next_xid(), before, "FETCH");

        let request = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
        let stream = p
            .subscribe(Request::decode(MESSAGES, &request).unwrap())
            .unwrap();
        let push = p.next_page(stream).unwrap();
        let pushed = push.map(|r| suite::entries(r.as_bytes()).len());
        assert_eq!(pushed, (messages > 0).then_some(objects));
        p.reconnect().unwrap();
        assert_eq!(next_xid(), before, "SUBSCRIBE");

        let high = super::control_regressions::high_water(&mut p);
        let n = u64::from(messages);
        assert_eq!(high, [n + 1, n, 0, 0, n]);
        assert_eq!(next_xid(), before, "HIGH_WATER");

        suite::submit(&mut sender, messages + 1);
        assert!(next_xid() > before, "SUBMIT assigns one");
    }
}

fn read_request(op: Operation) -> Vec<u8> {
    if op == Operation::HighWater {
        suite::request(op, &[&suite::reference(0x9601, QUEUE)])
    } else {
        suite::fetch(op, QUEUE, 0, 64)
    }
}

fn first_answer(port: &mut Port, op: Operation) -> Result<Response, Error> {
    let bytes = read_request(op);
    let request = Request::decode(MESSAGES, &bytes).unwrap();
    if op == Operation::Subscribe {
        let stream = port.subscribe(request)?;
        Ok(port.next_page(stream)?.expect("nonempty push"))
    } else {
        port.exchange(request)
    }
}

fn assert_messages(response: &Response, op: Operation, want: &[u64]) {
    let page = signed_bootstrap::reader::page(response.as_bytes(), op);
    let positions: Vec<_> = page.positions().map(|pos| pos.unwrap().seq).collect();
    assert_eq!(positions.as_slice(), want);
    assert!(!page.more());
}

fn seed_expiring_messages(f: &F) -> Port {
    let mut writer = f.port();
    for (id, at) in [(1, 100), (2, 110), (3, 120)] {
        f.clock(at);
        let seq = u64::from(id);
        super::control_regressions::assert_admitted(&suite::submit(&mut writer, id), seq, seq);
    }
    f.clock(130);
    writer
}

/// Commit a new message after the authority snapshot and before the second clock sample of each expiring cut.
fn script_appends(
    reader: &mut Store,
    writer: Port,
    readings: &'static [u64; 6],
    appends: usize,
) -> Arc<AtomicU64> {
    let writer = Mutex::new(writer);
    let taken = Arc::new(AtomicU64::new(0));
    let samples = taken.clone();
    reader.set_test_clock(Arc::new(move || {
        let sample = usize::try_from(samples.fetch_add(1, Ordering::SeqCst)).unwrap();
        if sample % 2 == 1 && sample / 2 < appends {
            let id = u8::try_from(4 + sample / 2).unwrap();
            let seq = u64::from(id);
            let raw = suite::submit(&mut *writer.lock().unwrap(), id);
            super::control_regressions::assert_admitted(&raw, seq, seq);
        }
        DAY as u64 + readings[sample.min(readings.len() - 1)]
    }));
    taken
}

#[test]
fn expiry_of_the_first_deferred_entry_still_reselects_when_more_stays_true() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut writer = f.port();
    // At DAY + 110, sequence 1 fits and sequence 2 is the first deferred
    // entry. At DAY + 111, sequence 3 can prove more instead.
    for (id, at) in [(1, 120), (2, 110), (3, 120)] {
        f.clock(at);
        suite::submit(&mut writer, id);
    }
    f.clock(130);
    let mut reader = f.port();
    let readings = &[110, 111, 111, 111, 111, 111];
    let taken = script_appends(&mut reader.store, writer, readings, 1);
    let request = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let raw = suite::exchange(&mut reader, &request);
    let page = signed_bootstrap::reader::page(&raw, Operation::Fetch);
    let got: Vec<_> = page.positions().map(|pos| pos.unwrap().seq).collect();
    assert_eq!((got, page.more()), (vec![1], true));
    assert_eq!(taken.load(Ordering::SeqCst), 4, "two attempts");
}

#[test]
fn stable_head_reselects_at_the_second_sample() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    seed_expiring_messages(&f);
    for op in [Operation::Fetch, Operation::Subscribe, Operation::HighWater] {
        let mut reader = f.port();
        let taken = script(&mut reader.store, &[100, 101, 110, 111]);
        if op == Operation::HighWater {
            assert_eq!(
                super::control_regressions::high_water(&mut reader),
                [4, 3, 0, 0, 2]
            );
        } else {
            assert_messages(&first_answer(&mut reader, op).unwrap(), op, &[2, 3]);
        }
        assert_eq!(taken.load(Ordering::SeqCst), 2);
    }
}

/// One SUBMIT commits inside an expiring cut: the second cut also has its message.
#[test]
fn one_head_move_during_expiry_uses_the_second_cut() {
    for op in [Operation::Fetch, Operation::Subscribe, Operation::HighWater] {
        let f = F::new(Arc::new(support::Cluster::initialized()), 0);
        let writer = seed_expiring_messages(&f);
        let mut reader = f.port();
        let readings = &[100, 101, 110, 110, 110, 110];
        let taken = script_appends(&mut reader.store, writer, readings, 1);
        if op == Operation::HighWater {
            assert_eq!(
                super::control_regressions::high_water(&mut reader),
                [5, 4, 0, 0, 3]
            );
        } else {
            assert_messages(&first_answer(&mut reader, op).unwrap(), op, &[2, 3, 4]);
        }
        assert_eq!(taken.load(Ordering::SeqCst), 4, "two attempts");
    }
}

#[test]
fn two_head_moves_during_expiry_use_the_third_cut() {
    for op in [Operation::Fetch, Operation::Subscribe, Operation::HighWater] {
        let f = F::new(Arc::new(support::Cluster::initialized()), 0);
        let writer = seed_expiring_messages(&f);
        let mut reader = f.port();
        let taken = script_appends(
            &mut reader.store,
            writer,
            &[100, 101, 110, 111, 120, 120],
            2,
        );
        if op == Operation::HighWater {
            assert_eq!(
                super::control_regressions::high_water(&mut reader),
                [6, 5, 0, 0, 3]
            );
        } else {
            assert_messages(&first_answer(&mut reader, op).unwrap(), op, &[3, 4, 5]);
        }
        assert_eq!(taken.load(Ordering::SeqCst), 6);
    }
}

#[test]
fn three_head_moves_during_expiry_close_without_a_status() {
    for op in [Operation::Fetch, Operation::Subscribe, Operation::HighWater] {
        let f = F::new(Arc::new(support::Cluster::initialized()), 0);
        let writer = seed_expiring_messages(&f);
        let mut reader = f.port();
        let taken = script_appends(
            &mut reader.store,
            writer,
            &[100, 101, 110, 111, 120, 121],
            3,
        );
        assert!(matches!(first_answer(&mut reader, op), Err(NO_ANSWER)));
        assert_eq!(taken.load(Ordering::SeqCst), 6);
        assert!(matches!(
            first_answer(&mut reader, Operation::Fetch),
            Err(Error::Disconnected)
        ));

        let mut fresh = f.port();
        script(&mut fresh.store, &[121]);
        assert_eq!(
            super::control_regressions::high_water(&mut fresh),
            [7, 6, 0, 0, 3]
        );
        let page = first_answer(&mut fresh, Operation::Fetch).unwrap();
        assert_messages(&page, Operation::Fetch, &[4, 5, 6]);
    }
}

/// A subscription has delivered a push. Then, in each of three cuts, a message expires and a SUBMIT commits between the
/// two readings: the stream ends without a status. The cursor row is not written, and a new subscription from the
/// delivered position gets the messages that are left.
#[test]
fn three_conflicting_cuts_end_a_live_subscription_without_a_status() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut writer = f.port();
    for (id, at) in [(1, 100), (2, 110), (3, 120), (4, 130)] {
        f.clock(at);
        suite::submit(&mut writer, id);
    }
    f.clock(140);
    let before = entitlement(&f);
    let mut p = f.port();
    script(&mut p.store, &[100]);
    let request = suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let stream = p
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    let push = p.next_page(stream).unwrap().unwrap();
    let page = signed_bootstrap::reader::page(push.as_bytes(), Operation::Subscribe);
    let got: Vec<_> = page.positions().map(|pos| pos.unwrap().seq).collect();
    assert_eq!((got, page.more()), (vec![1], true));

    let readings: [u64; 6] = [110, 111, 120, 121, 130, 131];
    let writer = Mutex::new(writer);
    let taken = Arc::new(AtomicU64::new(0));
    let samples = taken.clone();
    p.store.set_test_clock(Arc::new(move || {
        let sample = usize::try_from(samples.fetch_add(1, Ordering::SeqCst)).unwrap();
        if sample < readings.len() && sample % 2 == 1 {
            let id = u8::try_from(5 + sample / 2).unwrap();
            let raw = suite::submit(&mut *writer.lock().unwrap(), id);
            super::control_regressions::assert_admitted(&raw, id.into(), id.into());
        }
        DAY as u64 + readings[sample.min(readings.len() - 1)]
    }));
    assert!(matches!(p.next_page(stream), Err(NO_ANSWER)));
    assert_eq!(taken.load(Ordering::SeqCst), 6, "three attempts");
    assert!(!p.connected, "the session ends with its stream");
    assert_eq!(entitlement(&f), before, "the cursor row was not written");

    let mut fresh = f.port();
    script(&mut fresh.store, &[131]);
    let request = suite::fetch(Operation::Subscribe, QUEUE, 1, 64);
    let stream = fresh
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    let push = fresh.next_page(stream).unwrap().unwrap();
    assert_messages(&push, Operation::Subscribe, &[5, 6, 7]);
}

#[test]
fn high_water_retries_an_expiring_count_if_only_the_cursor_moves() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let writer = Mutex::new(seed_expiring_messages(&f));
    let mut reader = f.port();
    let taken = Arc::new(AtomicU64::new(0));
    let samples = taken.clone();
    reader.store.set_test_clock(Arc::new(move || {
        let sample = samples.fetch_add(1, Ordering::SeqCst);
        if sample == 1 {
            let raw = suite::cursor(&mut *writer.lock().unwrap(), 2, 2);
            assert_eq!(&raw[88..92], &[0x92, 0x00, 0, 0]);
        }
        DAY as u64 + if sample == 0 { 100 } else { 101 }
    }));
    assert_eq!(
        super::control_regressions::high_water(&mut reader),
        [4, 3, 2, 2, 1]
    );
    assert_eq!(taken.load(Ordering::SeqCst), 4);
}

#[test]
fn high_water_rechecks_generation_even_without_expiry() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let control = Mutex::new(f.control());
    let mut reader = f.port();
    let samples = AtomicU64::new(0);
    reader.store.set_test_clock(Arc::new(move || {
        if samples.fetch_add(1, Ordering::SeqCst) == 1 {
            control
                .lock()
                .unwrap()
                .generation_changed(P_DEVICE, 3)
                .unwrap();
        }
        100
    }));
    let response = first_answer(&mut reader, Operation::HighWater).unwrap();
    assert_eq!(&response.as_bytes()[88..92], &[0x92, 0x04, 0, 0]);
}

/// The drain cancels a FETCH whose custody SELECT waits on a table lock. FETCH holds no permit and no XID, but its one
/// running statement is a transaction that the drain finds. The FETCH answers TRY_LATER at once, the tick proceeds,
/// and the same session serves again.
#[test]
fn the_drain_cancels_a_fetch_stuck_in_its_select_and_the_tick_proceeds() {
    // The product round period: this tick runs only the sweep block.
    let mut h = H::with_period(Config::default(), 1, DAY);
    let mut s = h.serving();
    let slot = Arc::new(AtomicU64::new(0));
    let used_slot = slot.clone();
    s.set_admission_hook(hook(move |stage| {
        if let Stage::Inserted { slot } = stage {
            used_slot.store(u64::from(slot), Ordering::SeqCst);
        }
        false
    }));
    assert_eq!(h.submit(&mut s, 0, 0), Ok(1));
    s.set_admission_hook(None);
    let gate = h.m.gate().clone();
    let used = gate.stats().used;
    let mut lock = h.c.sql("postgres");
    lock.batch_execute(&format!(
        "BEGIN; LOCK TABLE relay.custody_s{} IN ACCESS EXCLUSIVE MODE",
        slot.load(Ordering::SeqCst)
    ))
    .unwrap();
    let child = std::thread::spawn(move || {
        let result = fetch(&mut s, 0, 0, 64).map(|_| ());
        (s, result, Instant::now())
    });
    let mut sql = h.c.sql("postgres");
    let pid = super::write_outcomes::lock_waiter(&mut sql);
    let row = sql
        .query_one(
            "SELECT wait_event='relation', xact_start IS NOT NULL, backend_xid IS NULL FROM pg_stat_activity WHERE pid=$1",
            &[&pid],
        )
        .unwrap();
    let seen: [bool; 3] = [row.get(0), row.get(1), row.get(2)];
    assert_eq!(seen, [true; 3], "stuck in its SELECT without an XID");
    // Strict policy: no idle superuser session may remain while a block runs.
    drop(sql);
    let stats = gate.stats();
    assert_eq!((stats.readers, stats.outstanding), (1, 0));
    assert_eq!(stats.used, used, "FETCH takes no permit");
    let (watched, started) = (gate.clone(), Instant::now());
    let releaser = std::thread::spawn(move || {
        let requested = super::gate_engine::hold_requested(&watched, started, &child);
        let ended = child.join().unwrap();
        lock.batch_execute("COMMIT").unwrap();
        (requested, ended)
    });
    let tick = h.tick();
    let (requested, (mut s, result, ended)) = releaser.join().unwrap();
    assert_eq!(result, Err(Error::Disconnected), "TRY_LATER at the edge");
    assert!(
        ended.duration_since(requested) >= Duration::from_secs(2),
        "B_drain lies between the hold request and the cancel"
    );
    tick.unwrap();
    assert!(gate.is_open(), "a cancellation is not a detected crash");
    assert_eq!(gate.stats().readers, 0, "the share is back");
    // A terminated session could not serve again: the drain only cancelled it.
    let (page, more) = fetch(&mut s, 0, 0, 64).unwrap();
    assert_eq!(page.iter().map(|(seq, _)| *seq).collect::<Vec<_>>(), [1]);
    assert!(!more);
}
