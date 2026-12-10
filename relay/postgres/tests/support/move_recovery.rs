//! Regression tests for T1 failure and custody map recovery.
use super::*;
use sigrelay_relay_postgres::crash::{self, Act};

fn failed_handover(fault: &'static str) {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let live = scanner::random(32);
    let seq = h.tx.submit_with(&mut s, 0, 0, &live).unwrap();
    let source = h.m.active_slot(DAY, T0 as i64).unwrap();
    let mut queued = h.serving();
    assert!(h.m.healthy());
    let refusals = h.m.gate().stats().refusals;

    // T0 does not advance: both submits select the window being moved. Pause maintenance after release so
    // a later tick-level revocation cannot hide serving that reopened with the stale map.
    let (start, at_fault) = mpsc::channel();
    let (starting, caller_started) = mpsc::channel();
    let (finished, caller_finished) = mpsc::channel();
    let caller = std::thread::spawn({
        let tx = h.tx.clone();
        move || {
            at_fault.recv_timeout(Duration::from_secs(60)).unwrap();
            starting.send(()).unwrap();
            let result = tx.submit(&mut queued, 0, 0);
            finished.send(result).unwrap();
        }
    });
    let result = Arc::new(Mutex::new(None));
    let observed = result.clone();
    let gate = h.m.gate().clone();
    let mut fired = false;
    crash::set_hook(Some(Box::new(move |point| {
        if point == fault && !fired {
            fired = true;
            start.send(()).unwrap();
            caller_started.recv_timeout(Duration::from_secs(5)).unwrap();
            // FIXA-ASTRA-01: fail only once the queued submit is parked in the gate behind this hold (well inside
            // its 5 s B_wait), so the fence, not a scheduling delay, decides what it sees.
            let parked = Instant::now();
            while gate.stats().waiting == 0 {
                assert!(
                    parked.elapsed() < Duration::from_secs(4),
                    "the queued submit never reached the gate"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
            assert!(caller_finished.try_recv().is_err());
            return Act::Fail;
        }
        if point == "move.after_failed_block" && fired && observed.lock().unwrap().is_none() {
            *observed.lock().unwrap() = Some(
                caller_finished
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap(),
            );
        }
        Act::Go
    })));
    let tick = h.tick();
    crash::set_hook(None);
    caller.join().unwrap();
    assert!(tick.is_err());
    let admission = result
        .lock()
        .unwrap()
        .take()
        .expect("move failure did not fire");
    assert_eq!(
        admission,
        Err(Error::Disconnected),
        "queued submit used a stale map"
    );
    assert!(
        h.m.gate().stats().refusals > refusals,
        "submit did not reach the gate"
    );
    assert_eq!(count(&h, &format!("relay.custody_s{source}")), 1);
    assert_eq!(map_rows(&h, 2), 1, "durable T1 must have committed");
    assert!(h.m.reconcile_required());
    let repaired = h.m.pool_stats().canonicalized;
    for _ in 0..2 {
        assert_eq!(h.tick(), Err(Error::Disconnected));
        assert_eq!(h.m.pool_stats().canonicalized, repaired);
    }

    drop(s);
    h.startup().unwrap();
    assert_eq!(map_rows(&h, 2), 0);
    let (page, more) = fetch(&mut h.serving(), 0, 0, 64).unwrap();
    assert!(!more);
    assert_eq!(page.len(), 1);
    assert_eq!(page[0].0, seq as u64);
    assert!(page[0].1.windows(live.len()).any(|w| w == live.as_slice()));
}

#[test]
fn move_handover_allocation_failure_closes_serving_before_release() {
    failed_handover("move.destination_allocation");
}

#[test]
fn move_handover_unknown_commit_closes_serving_before_release() {
    // The server commits normally. The seam returns an error to the caller in place of its commit result.
    failed_handover("move.commit_result");
}

const LIVE_MAP: &str =
    "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
                        g AS (SELECT max(gen) gen FROM m) ";

fn free_head(h: &H) -> (u32, i64) {
    let row = h.c.sql("postgres").query_one(
        &format!("{LIVE_MAP} SELECT id, fifo FROM m JOIN g USING (gen) WHERE kind=1 AND state=0 ORDER BY fifo LIMIT 1"),
        &[],
    ).unwrap();
    (row.get::<_, i32>(0) as u32, row.get(1))
}

#[test]
fn move_rollback_keeps_dirty_head_out_of_due_assignments() {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    let (head, fifo) = free_head(&h);
    assert_eq!(sizes(&h, head), (0, 8_192));
    h.set_clock(T0 + W as u64);
    let failed = Arc::new(AtomicBool::new(false));
    let fired = failed.clone();
    crash::set_hook(Some(Box::new(move |point| {
        if point == "move.in_T1" && !fired.swap(true, Ordering::SeqCst) {
            Act::Fail
        } else {
            Act::Go
        }
    })));
    let tick = h.tick();
    crash::set_hook(None);
    assert!(tick.is_err() && failed.load(Ordering::SeqCst));
    assert!(
        sizes(&h, head).0 > 0,
        "the rolled-back copy extended the head"
    );
    assert_eq!(free_head(&h), (head, fifo), "Q2 consumed the dirty head");
    let assigned = h.m.pool_stats().assigned;
    h.tick().unwrap();
    assert!(
        h.m.pool_stats().assigned > assigned,
        "an assignment was due"
    );
    assert_eq!(sizes(&h, head), (0, 8_192), "retry cleaned the same slot");
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
}

/// The RETIRING slot of the live map generation.
fn retiring_slot(h: &H) -> u32 {
    let row =
        h.c.sql("postgres")
            .query_one(
                &format!("{LIVE_MAP} SELECT id FROM m JOIN g USING (gen) WHERE kind=1 AND state=2"),
                &[],
            )
            .unwrap();
    row.get::<_, i32>(0) as u32
}

/// Shift the window of the live generation's RETIRING row behind maintenance's back (whichever table holds it).
fn shift_retiring_window(h: &H, by: i64) {
    let mut c = h.c.sql("postgres");
    let mut changed = 0;
    for t in ["relay_maint.map_a", "relay_maint.map_b"] {
        changed += c
            .execute(
                &format!(
                    "WITH g AS (SELECT max(gen) g FROM (SELECT gen FROM relay_maint.map_a UNION ALL \
                     SELECT gen FROM relay_maint.map_b) x) \
                     UPDATE {t} SET win = win + $1 FROM g WHERE gen = g.g AND kind=1 AND state=2"
                ),
                &[&by],
            )
            .unwrap();
    }
    assert_eq!(changed, 1);
}

#[test]
fn td_keeps_a_slot_whose_durable_role_differs_from_memory() {
    // V1 G2 (c): Td clears a slot only while its authoritative map row still has the planned role. A RETIRING row
    // whose window changed behind maintenance keeps the slot's rows; once restored, the next attempt finishes it.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 2).unwrap();
    h.set_clock(T0 + W as u64);
    h.m.inject(Some(Inject::AfterMove));
    assert!(h.tick().is_err());
    assert_eq!(map_rows(&h, 2), 1, "the old slot is RETIRING");
    let old = retiring_slot(&h);
    let table = format!("relay.custody_s{old}");
    let rows = count(&h, &table);
    assert!(rows > 0, "the RETIRING slot still holds the moved rows");

    shift_retiring_window(&h, 1);
    assert!(h.tick().is_err());
    assert_eq!(
        count(&h, &table),
        rows,
        "Td cleared a slot whose durable role changed"
    );
    assert_eq!(retiring_slot(&h), old, "Tm freed the slot");

    shift_retiring_window(&h, -1);
    h.tick().unwrap();
    assert_eq!(map_rows(&h, 2), 0);
    assert_eq!(count(&h, &table), 0);
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
}

/// C8TWIN-D2: a fresh maintenance process's startup on the running engine, under an observe-only hook; the points
/// it passed, in order.
fn restart_observed(h: &mut H) -> (Result<(), Error>, Vec<&'static str>) {
    use sigrelay_relay_postgres::maintenance::Maintenance;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    crash::set_hook(Some(Box::new(move |point| {
        log.lock().unwrap().push(point);
        Act::Go
    })));
    h.owner = None;
    h.m = Maintenance::with_config(Config {
        round_ms: 0,
        ..Config::default()
    });
    let result = h.startup();
    crash::set_hook(None);
    let points = seen.lock().unwrap().clone();
    (result, points)
}

/// Item 0's canonicalizations: those a startup ran before item 1's first rebuild (`mutable.devices.phase1`; a marker
/// resume starts at phase 2 or later).
fn item0_canonicalizations(points: &[&str]) -> usize {
    let item1 = points
        .iter()
        .position(|p| *p == "mutable.devices.phase1")
        .unwrap_or(points.len());
    points[..item1]
        .iter()
        .filter(|p| **p == "canon.before_Td")
        .count()
}

/// Slot `s` in the live map: FREE, and its FIFO number.
fn free_fifo(h: &H, s: u32) -> (bool, i64) {
    let row = h.c.sql("postgres").query_one(
        &format!("{LIVE_MAP} SELECT state = 0, fifo FROM m JOIN g USING (gen) WHERE kind=1 AND id={s}"),
        &[],
    ).unwrap();
    (row.get(0), row.get(1))
}

/// The FREE slot after the head (second by FIFO).
fn second_free(h: &H) -> u32 {
    let row = h.c.sql("postgres").query_one(
        &format!("{LIVE_MAP} SELECT id FROM m JOIN g USING (gen) WHERE kind=1 AND state=0 ORDER BY fifo OFFSET 1 LIMIT 1"),
        &[],
    ).unwrap();
    row.get::<_, i32>(0) as u32
}

/// A rolled-back row in slot `s` (an aborted T1 copy's shape: the heap and key files grow, nothing is visible).
fn abort_into(h: &H, s: u32) {
    let mut sql = h.c.sql("postgres");
    sql.batch_execute("BEGIN").unwrap();
    sql.execute(
        &format!(
            "INSERT INTO relay.custody_s{s} VALUES (9000000, 0, 0, 0, 0, 1, $1::bytea, $2::bytea)"
        ),
        &[&&[9u8; 32][..], &vec![7u8; 152]],
    )
    .unwrap();
    sql.batch_execute("ROLLBACK").unwrap();
}

#[test]
fn every_startup_canonicalizes_the_fifo_head_once_whatever_its_sizes() {
    // C8TWIN-D2 (META042-C8-TWIN-T1): the startup chooses the head's canonicalization without reading it. A clean head
    // and a head holding an aborted copy get the same single item-0 canonicalization (no RETIRING slot here), and each
    // ends exactly canonical at the FIFO tail.
    let mut h = H::new(Config::default(), 1, DAY);
    for dirty in [false, true] {
        let (head, fifo) = free_head(&h);
        assert_eq!(sizes(&h, head), (0, 8_192));
        if dirty {
            abort_into(&h, head);
            assert!(sizes(&h, head).0 > 0, "the aborted row extended the head");
        }
        let (result, points) = restart_observed(&mut h);
        result.unwrap();
        assert!(h.m.healthy());
        assert_eq!(
            item0_canonicalizations(&points),
            1,
            "exactly one head canonicalization (dirty: {dirty})"
        );
        assert_eq!(sizes(&h, head), (0, 8_192), "canonical again");
        let (free, again) = free_fifo(&h, head);
        assert!(free && again > fifo, "released to the FIFO tail");
        assert_ne!(free_head(&h).0, head);
    }
}

#[test]
fn a_dirty_free_slot_other_than_the_head_is_inventory_without_a_write() {
    // C8TWIN-D2: only the head is canonicalized whatever its sizes; any other FREE slot must be exactly canonical, or
    // startup closes with the Inventory operator state before the pool is in service, and writes nothing.
    use sigrelay_relay_postgres::maintenance::OperatorState;
    let mut h = H::new(Config::default(), 1, DAY);
    let head = free_head(&h);
    let other = second_free(&h);
    abort_into(&h, other);
    let dirty = sizes(&h, other);
    assert!(dirty.0 > 0);
    let (result, points) = restart_observed(&mut h);
    assert!(result.is_err());
    assert_eq!(h.m.operator_state(), Some(OperatorState::Inventory));
    assert!(
        points.contains(&"startup.after_r1a"),
        "R1a passed: the refusal is R2's FREE validation"
    );
    assert!(
        !points
            .iter()
            .any(|p| p.starts_with("canon.") || p.starts_with("mutable.") || p.starts_with("r1b.")),
        "nothing ran after the refusal: {points:?}"
    );
    assert_eq!(sizes(&h, other), dirty, "no write to the dirty slot");
    assert_eq!(free_head(&h), head, "the head untouched");
}
