//! META042 C4b capacity engine tests (catalog design 3.10 round 4; acceptance META042-R4-S2), with a small labelled
//! `S_max` of 8 MiB (4 MiB for the boundary cases). Every re-anchor checks `Φ(s) ≤ ctr(s) + S_fix` in production
//! code (a violation is the fixed alarm, counted in `capacity_alarms`); each case asserts that no alarm was raised,
//! that a re-anchor never lowers `ctr` and keeps it at or above the live rows' charges (CAPMOVE-D2), and that
//! `Φ ≤ S_max` at the end.
//!
//! The wire admits five envelope sizes (1,760, 2,528, 5,600, 9,696 and 17,888 bytes), so "tiny" is the smallest wire
//! envelope (1,760 bytes) and "about 4 KiB" the 4,096-byte bucket (5,600 bytes); the half-page edge (`c = 3,980`)
//! is not a wire part size and is covered by `capacity::tests`.
use super::custody::{DAY, H, T0};
use super::*;
use sigrelay_relay_postgres::capacity::Limits;
use sigrelay_relay_postgres::custody::{Config, Stage};
use sigrelay_relay_postgres::maintenance::Inject;
use std::sync::{atomic::AtomicUsize, Barrier, Mutex};

const MIB: u64 = 1024 * 1024;

fn limited(s_max: u64, s_fix: u64) -> Config {
    Config {
        limits: Limits { s_max, s_fix },
        ..Config::default()
    }
}

/// A tick re-anchors every charged slot: no model violation, `ctr := max(ctr, Φ)` (never lowered), `ctr` at or
/// above the live rows' charges, `Φ ≤ S_max`.
fn anchor(h: &mut H, s_max: u64) {
    let slot = slot(h);
    let before = h.m.slot_counter(slot).unwrap().0;
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().capacity_alarms, 0, "model violation");
    let (ctr, blocked) = h.m.slot_counter(slot).unwrap();
    assert!(!blocked);
    assert!(ctr >= before, "re-anchor lowered ctr {before} → {ctr}");
    assert!(
        ctr >= h.live_charge(slot),
        "ctr below the live rows' charges"
    );
    let phi = h.phi(slot);
    assert!(phi <= s_max, "Φ {phi} > S_max");
}

fn slot(h: &H) -> u32 {
    h.m.active_slot(DAY, T0 as i64).unwrap()
}

#[test]
fn capacity_many_tiny_messages() {
    let s_max = 8 * MIB;
    let mut h = H::with_period(limited(s_max, MIB), 4, DAY);
    let mut s = h.serving();
    let (mut ok, mut refused) = (0, 0);
    for i in 0..10_000u32 {
        match h.submit(&mut s, (i % 4) as u16, 0) {
            Ok(_) => ok += 1,
            Err(Error::Disconnected) => refused += 1,
            Err(e) => panic!("{e:?}"),
        }
        if i % 1_000 == 999 {
            anchor(&mut h, s_max);
        }
    }
    assert!(ok > 1_000 && refused > 0, "ok {ok} refused {refused}");
    anchor(&mut h, s_max);
}

#[test]
fn capacity_four_kib_messages_from_one_and_eight_connections() {
    let s_max = 8 * MIB;
    let mut h = H::with_period(limited(s_max, MIB), 8, DAY);
    let mut s = h.serving();
    for i in 0..600u32 {
        let _ = h.submit(&mut s, 0, 2);
        if i % 150 == 149 {
            anchor(&mut h, s_max);
        }
    }
    drop(s);
    // Eight connections at once (no block runs while they hold the read guard); re-anchored after they finish.
    let tx = h.tx.clone();
    let stores: Vec<Store> = (0..8).map(|_| h.serving()).collect();
    let refused = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for (q, mut store) in stores.into_iter().enumerate() {
            let (tx, refused) = (tx.clone(), &refused);
            scope.spawn(move || {
                for _ in 0..150 {
                    if tx.submit(&mut store, q as u16, 2).is_err() {
                        refused.fetch_add(1, Ordering::SeqCst);
                    }
                }
            });
        }
    });
    assert!(
        refused.load(Ordering::SeqCst) > 0,
        "the boundary was reached"
    );
    anchor(&mut h, s_max);
}

#[test]
fn capacity_repeated_aborts_then_tiny_messages() {
    let s_max = 8 * MIB;
    let mut h = H::with_period(limited(s_max, MIB), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    // A1-sol-05: count the admissions that really aborted after their inserts (design 3.10's repeated aborts), not
    // calls: each of the 800 must reach `Stage::Inserted` and roll back (800 × 8,344 bytes stays below this
    // fixture's bound of 7,020,544, so none is refused earlier).
    let aborted = Arc::new(AtomicUsize::new(0));
    let count = aborted.clone();
    s.set_admission_hook(Some(Arc::new(move |st| {
        let inserted = matches!(st, Stage::Inserted { .. });
        if inserted {
            count.fetch_add(1, Ordering::SeqCst);
        }
        inserted
    })));
    for attempt in 1..=800 {
        let before = aborted.load(Ordering::SeqCst);
        assert!(h.submit(&mut s, 0, 2).is_err(), "an aborted admission");
        assert_eq!(
            aborted.load(Ordering::SeqCst),
            before + 1,
            "attempt {attempt} rolled back after its inserts"
        );
        if attempt % 100 == 0 {
            anchor(&mut h, s_max);
        }
    }
    assert_eq!(aborted.load(Ordering::SeqCst), 800);
    s.set_admission_hook(None);
    let mut ok = 0;
    while h.submit(&mut s, 0, 0).is_ok() {
        ok += 1;
        if ok % 500 == 0 {
            anchor(&mut h, s_max);
        }
        assert!(ok < 100_000);
    }
    anchor(&mut h, s_max);
    // The committed messages are all served; no aborted part is visible.
    let (all, _) = super::custody::drain(&mut s, 0, 0, 64);
    assert_eq!(all.len(), ok + 1);
}

#[test]
fn capacity_three_part_and_mixed_sizes_with_aborts_from_four_connections() {
    let s_max = 8 * MIB;
    let mut h = H::with_period(limited(s_max, MIB), 4, DAY);
    let tx = h.tx.clone();
    let stores: Vec<Store> = (0..4).map(|_| h.serving()).collect();
    std::thread::scope(|scope| {
        for (q, mut store) in stores.into_iter().enumerate() {
            let tx = tx.clone();
            scope.spawn(move || {
                // Deterministic per-connection sizes; every fifth attempt aborts after its inserts (20%).
                let mut x = 0x9e37_79b9u32.wrapping_mul(q as u32 + 1);
                let n = Arc::new(AtomicUsize::new(0));
                let k = n.clone();
                store.set_admission_hook(Some(Arc::new(move |st| {
                    matches!(st, Stage::Inserted { .. })
                        && k.fetch_add(1, Ordering::SeqCst) % 5 == 4
                })));
                for _ in 0..250 {
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    let _ = tx.submit(&mut store, q as u16, (x % 5) as usize);
                }
            });
        }
    });
    anchor(&mut h, s_max);
    let mut s = h.serving();
    while h.submit(&mut s, 0, 4).is_ok() {}
    anchor(&mut h, s_max);
}

/// Fill the slot with tiny and maximum envelopes until the remaining capacity takes exactly `k` maximum envelopes
/// (20,844 bytes each, errata r4 §3.10): `[k · 20,844, (k + 1) · 20,844)`.
fn fill_to(h: &H, s: &mut Store, bound: u64, k: u64) {
    const BIG: u64 = 20_844;
    loop {
        let (ctr, _) = h.m.slot_counter(slot(h)).unwrap();
        let left = bound - ctr;
        if left < (k + 1) * BIG {
            assert!(left >= k * BIG);
            return;
        }
        let bucket = if left - BIG >= (k + 1) * BIG { 4 } else { 0 };
        h.submit(s, 0, bucket).unwrap();
    }
}

#[test]
fn capacity_boundary_admits_exactly_k_simultaneous_attempts() {
    let (s_max, s_fix) = (4 * MIB, MIB);
    let h = H::with_period(limited(s_max, s_fix), 10, DAY);
    let mut s = h.serving();
    fill_to(&h, &mut s, Limits { s_max, s_fix }.bound().unwrap(), 3);
    // Ten connections for ten queues mapped to one slot, released together: exactly three reach SQL.
    let reached = Arc::new(AtomicUsize::new(0));
    let barrier = Barrier::new(10);
    let stores: Vec<Store> = (0..10).map(|_| h.serving()).collect();
    let admitted = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for (q, mut store) in stores.into_iter().enumerate() {
            let (tx, barrier, reached, admitted) =
                (h.tx.clone(), &barrier, reached.clone(), &admitted);
            scope.spawn(move || {
                store.set_admission_hook(Some(Arc::new(move |st| {
                    if matches!(st, Stage::Charged { .. }) {
                        reached.fetch_add(1, Ordering::SeqCst);
                    }
                    false
                })));
                barrier.wait();
                match tx.submit(&mut store, q as u16, 4) {
                    Ok(_) => {
                        admitted.fetch_add(1, Ordering::SeqCst);
                    }
                    Err(e) => assert_eq!(e, Error::Disconnected),
                }
            });
        }
    });
    assert_eq!(reached.load(Ordering::SeqCst), 3);
    assert_eq!(admitted.load(Ordering::SeqCst), 3);
}

#[test]
fn capacity_refusal_mutates_nothing() {
    let (s_max, s_fix) = (4 * MIB, MIB);
    let h = H::with_period(limited(s_max, s_fix), 1, DAY);
    let mut s = h.serving();
    while h.submit(&mut s, 0, 4).is_ok() {}
    let slot = slot(&h);
    let files = |sql: &mut postgres::Client| -> Vec<Vec<u8>> {
        sql.batch_execute("CHECKPOINT").unwrap();
        let mut out = Vec::new();
        for rel in [
            format!("relay.custody_s{slot}"),
            format!("relay.custody_s{slot}_pkey"),
        ] {
            for fork in ["", "_fsm", "_vm"] {
                let path: String = sql
                    .query_one("SELECT pg_relation_filepath($1::text::regclass)", &[&rel])
                    .unwrap()
                    .get(0);
                out.push(
                    std::fs::read(h.c.folder.join("data").join(format!("{path}{fork}")))
                        .unwrap_or_default(),
                );
            }
        }
        out
    };
    let next_xid = |sql: &mut postgres::Client| -> i64 {
        sql.query_one(
            "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
            &[],
        )
        .unwrap()
        .get(0)
    };
    let xids = Arc::new(Mutex::new(Vec::new()));
    let seen = xids.clone();
    s.set_admission_hook(Some(Arc::new(move |st| {
        if let Stage::Refused { xid } = st {
            seen.lock().unwrap().push(xid);
        }
        false
    })));
    let mut sql = h.c.sql("postgres");
    let before = (files(&mut sql), next_xid(&mut sql));
    for _ in 0..100 {
        assert_eq!(h.submit(&mut s, 0, 4), Err(Error::Disconnected));
    }
    let after = (files(&mut sql), next_xid(&mut sql));
    assert_eq!(before.1, after.1, "NextXID unchanged across 100 refusals");
    assert!(before.0 == after.0, "the slot's files are byte-identical");
    let xids = xids.lock().unwrap();
    assert!(
        xids.len() == 100 && xids.iter().all(|x| !x),
        "no refused transaction had an XID"
    );
}

#[test]
fn capacity_reanchor_after_a_crash_equals_the_measured_allocation() {
    let (s_max, s_fix) = (8 * MIB, MIB);
    let mut h = H::with_period(limited(s_max, s_fix), 2, DAY);
    let mut s = h.serving();
    for i in 0..100 {
        h.submit(&mut s, 0, [0, 2, 4][i % 3]).unwrap();
    }
    s.set_admission_hook(Some(Arc::new(|st| matches!(st, Stage::Inserted { .. }))));
    for _ in 0..20 {
        assert!(h.submit(&mut s, 0, 4).is_err());
    }
    // One admission in flight at the crash: paused after its inserts.
    let (go, wait) = std::sync::mpsc::channel::<()>();
    let (paused, at) = std::sync::mpsc::channel::<()>();
    let mut inflight = h.serving();
    let (wait, paused) = (Mutex::new(wait), Mutex::new(paused));
    inflight.set_admission_hook(Some(Arc::new(move |st| {
        if matches!(st, Stage::Inserted { .. }) {
            let _ = paused.lock().unwrap().send(());
            let _ = wait.lock().unwrap().recv();
        }
        false
    })));
    let tx = h.tx.clone();
    let child = std::thread::spawn(move || {
        let _ = tx.submit(&mut inflight, 1, 4);
    });
    at.recv_timeout(std::time::Duration::from_secs(60))
        .expect("the in-flight admission reached its inserts");
    drop(s);
    let old = slot(&h);
    h.owner = None;
    h.c.control("stop");
    go.send(()).unwrap();
    child.join().unwrap();
    h.c.control("restart");
    // After recovery: the allocation with every dead (aborted or in-flight) tuple, and the live rows' charges.
    let (phi_old, live) = (h.phi(old), h.live_charge(old));
    h.m = Maintenance::with_config(limited(s_max, s_fix));
    // A1-sol-04: R5 moves the slot and builds the destination's counter from its own measurement, which could hide a
    // wrong recovered counter. Observe the recovered slot's counter first: a startup whose R5 fails at its first T1
    // (rolled back, the slot unmoved) keeps the counter `custody::load` seeded, exactly max(Φ, Σ live charges).
    {
        use sigrelay_relay_postgres::crash::{self, Act};
        crash::set_hook(Some(Box::new(|p| {
            if p == "move.in_T1" {
                Act::Fail
            } else {
                Act::Go
            }
        })));
        let refused = h.startup();
        crash::set_hook(None);
        assert!(refused.is_err(), "R5's first move failed");
        assert_eq!(
            h.m.slot_counter(old).map(|c| c.0),
            Some(phi_old.max(live)),
            "the recovered counter, before any move"
        );
        assert_eq!(h.m.active_slot(DAY, T0 as i64), Some(old), "not moved");
    }
    // The failed attempt went on after its moves (its data freeze adds the slot's fork pages): the next startup
    // seeds from the allocation measured now.
    let (phi_old, live) = (h.phi(old), h.live_charge(old));
    h.m = Maintenance::with_config(limited(s_max, s_fix));
    h.startup().unwrap();
    let slot = slot(&h);
    // CAPMOVE-D2: startup anchors at max(Φ, Σ live charges); a startup move carries it (or the new slot's larger
    // allocation at T1). The item-6 freeze's fork pages stay inside the model.
    let (ctr, phi) = (h.m.slot_counter(slot).unwrap().0, h.phi(slot));
    let start = phi_old.max(live);
    assert!(
        ctr >= start && ctr <= start.max(phi),
        "startup ctr = max(Φ, Σ live charges)"
    );
    assert!(phi <= ctr + s_fix);
    assert!(h.phi(slot) <= s_max);
}

#[test]
fn capacity_startup_fails_closed_on_live_charges_above_the_bound() {
    // CAPMOVE-D2 (legacy states): rows whose charges exceed the admission bound (seeded here; admitted under an
    // earlier rule in a real store) make a copy of the slot not provably within S_max. Startup raises the fixed
    // alarm and latches the operator state, and serving never opens.
    use sigrelay_relay_postgres::maintenance::OperatorState;
    let (s_max, s_fix) = (4 * MIB, MIB);
    let bound = Limits { s_max, s_fix }.bound().unwrap();
    let mut h = H::with_period(limited(s_max, s_fix), 1, DAY);
    let slot = slot(&h);
    // 1-byte parts: 369 bytes of charge each, about 180 bytes of allocation.
    let rows = bound / 369 + 1;
    let fill = format!("INSERT INTO relay.custody_s{slot}(seq,ordinal,admitted,expires,part,nparts,queue,chunk) SELECT n,n,$1,$2,0,1,$3::bytea,$4::bytea FROM generate_series(1::int8,$5::int8) n");
    h.owner = None;
    h.c.sql("postgres")
        .execute(
            &fill,
            &[
                &(T0 as i64),
                &(T0 as i64 + DAY),
                &&super::custody::id(2, 0)[..],
                &vec![0x5au8; 1],
                &(rows as i64),
            ],
        )
        .unwrap();
    assert!(h.live_charge(slot) > bound);
    assert!(
        h.phi(slot) < bound,
        "the allocation alone is within the bound"
    );
    h.m = Maintenance::with_config(limited(s_max, s_fix));
    assert_eq!(h.startup(), Err(Error::Rejected));
    assert_eq!(h.m.operator_state(), Some(OperatorState::Capacity));
    assert_eq!(OperatorState::Capacity.status(), "operator:capacity");
    assert_eq!(h.m.pool_stats().capacity_alarms, 1);
    assert!(!h.m.healthy());
    assert!(!h.m.gate().is_open(), "serving stays closed");
    assert!(h.tick().is_err(), "no block runs in the operator state");
    // One row fewer than the excess: the same store starts.
    h.update(&format!(
        "DELETE FROM relay.custody_s{slot} WHERE seq = {rows}"
    ));
    assert!(h.live_charge(slot) <= bound);
    h.m = Maintenance::with_config(limited(s_max, s_fix));
    h.startup().unwrap();
    assert!(h.m.operator_state().is_none());
}

#[test]
fn capacity_model_violation_alarm_blocks_the_slot() {
    // Fixture: S_fix forced to 0. The fork pages (FSM, VM, the key's metapage) are not charged, so the first
    // re-anchor finds Φ > ctr + S_fix: the fixed alarm, and the slot takes no further admissions in its window.
    let mut h = H::with_period(limited(8 * MIB, 0), 1, DAY);
    let mut s = h.serving();
    for _ in 0..3 {
        h.submit(&mut s, 0, 0).unwrap();
    }
    assert!(h.tick().is_err(), "the alarm fails the cycle");
    assert!(h.m.pool_stats().capacity_alarms >= 1);
    // C5a: the alarmed tick still runs the round, which moves the window; the block follows the window.
    assert!(h.m.slot_counter(slot(&h)).unwrap().1, "blocked");
    h.tick().unwrap();
    assert_eq!(h.submit(&mut s, 0, 0), Err(Error::Disconnected));
}

#[test]
fn capacity_alarm_in_a_sweep_block_whose_charge_was_refused_fails_the_tick() {
    // POSTC8-ASTRA-01: the model-violation fixture above, with the gap's permits spent before the tick (as after a
    // failed segment start), so the tick's sweep charge is refused and the sweep is deferred into the attempt (B2-D1).
    // The sweep block's own re-anchor still finds the violation: the alarm must fail the tick, the round must not
    // finalize, and serving stays revoked. Before the fix the refused charge's error masked the block's alarm and the
    // round finalized on the alarmed tick. The successful empty-tail recovery (`xids::a_failed_segment_start_…`) is
    // the control.
    let mut h = H::with_period(limited(8 * MIB, 0), 1, DAY);
    let mut s = h.serving();
    for _ in 0..3 {
        h.submit(&mut s, 0, 0).unwrap();
    }
    drop(s);
    let before = h.m.pool_stats();
    let seq = h.m.record_view().unwrap().seq;
    let gate = h.m.gate().clone();
    gate.set_budget(gate.stats().used);
    assert!(!gate.charge(1), "the gap's permits are spent");
    assert!(h.tick().is_err(), "the alarm fails the cycle");
    let after = h.m.pool_stats();
    assert!(after.capacity_alarms > before.capacity_alarms, "the alarm");
    assert_eq!(after.rounds, before.rounds, "no round finalized");
    assert_eq!(
        h.m.record_view().unwrap().seq,
        seq,
        "the durable sequence is unchanged"
    );
    assert_eq!(h.m.failed_step(), Some("sweep"));
    assert!(!h.m.healthy(), "serving stays revoked");
    assert!(h.m.slot_counter(slot(&h)).unwrap().1, "blocked");
}

#[test]
fn r4_s2_fourteen_connections_one_slot_three_part_admissions_at_the_boundary() {
    // Acceptance META042-R4-S2: all 14 non-superuser connections of the qualified cluster (max_connections 17, three
    // reserved) serve against one slot with real three-part admissions; a barrier releases them near the refusal
    // boundary; the allocation is sampled while an attempt's inserts are outstanding; some attempts abort and some
    // connections disconnect before the re-anchor.
    let (s_max, s_fix) = (4 * MIB, MIB);
    let mut h = H::with_period(limited(s_max, s_fix), 14, DAY);
    let mut s = h.serving();
    fill_to(&h, &mut s, Limits { s_max, s_fix }.bound().unwrap(), 6);
    drop(s);
    let slot = slot(&h);
    // Exactly 14 serving connections (C4B-SOL-01): the qualified cluster admits 14 non-superuser connections
    // (max_connections 17 minus superuser_reserved_connections 3; both asserted settings). The maintenance session is
    // closed to make room for the fourteenth, and the superuser sampler connects only afterwards: a superuser takes an
    // ordinary slot while one is free, which is what left 13 in round 1. A just-closed backend may still hold its
    // slot briefly, so each connection is retried for a bounded time; any persistent error fails the test.
    h.owner = None;
    let mut stores: Vec<Store> = Vec::new();
    while stores.len() < 14 {
        let mut tries = 0;
        let store = loop {
            match h.try_serving() {
                Ok(s) => break s,
                Err(e) if tries < 200 => {
                    tries += 1;
                    let _ = e;
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(e) => panic!("serving connection {}: {e:?}", stores.len() + 1),
            }
        };
        stores.push(store);
    }
    let n = stores.len();
    assert_eq!(n, 14);
    let mut sampler = h.c.sql("postgres");
    let (limit, serving): (i32, i64) = {
        let r = sampler
            .query_one("SELECT current_setting('max_connections')::int4 - current_setting('superuser_reserved_connections')::int4 - current_setting('reserved_connections')::int4, (SELECT count(*) FROM pg_stat_activity WHERE usename='relay_serving')", &[])
            .unwrap();
        (r.get(0), r.get(1))
    };
    assert_eq!(
        (limit, serving),
        (14, 14),
        "all 14 non-superuser connections serve"
    );
    assert!(
        h.try_serving().is_err(),
        "a fifteenth serving connection is refused"
    );
    println!("r4_s2 serving_connections={n}");
    let barrier = Arc::new(Barrier::new(n));
    let reached = Arc::new(AtomicUsize::new(0));
    let inserted = Arc::new(AtomicUsize::new(0));
    let finished = Arc::new(AtomicUsize::new(0));
    let admitted = Arc::new(AtomicUsize::new(0));
    let (requests, incoming) = std::sync::mpsc::channel::<std::sync::mpsc::Sender<()>>();
    let requests = Arc::new(Mutex::new(requests));
    let mut samples = Vec::new();
    let mut survivors = Vec::new();
    let mut threads = Vec::new();
    for (q, mut store) in stores.into_iter().enumerate() {
        let (tx, barrier, reached, inserted, finished, admitted, requests) = (
            h.tx.clone(),
            barrier.clone(),
            reached.clone(),
            inserted.clone(),
            finished.clone(),
            admitted.clone(),
            requests.clone(),
        );
        threads.push(std::thread::spawn(move || {
            store.set_admission_hook(Some(Arc::new(move |st| match st {
                Stage::Charged { .. } => {
                    reached.fetch_add(1, Ordering::SeqCst);
                    false
                }
                // Inserts done, transaction open: the test samples Φ against the counter, then every second
                // attempt aborts.
                Stage::Inserted { .. } => {
                    let (ack, done) = std::sync::mpsc::channel();
                    requests.lock().unwrap().send(ack).unwrap();
                    done.recv().unwrap();
                    inserted.fetch_add(1, Ordering::SeqCst) % 2 == 0
                }
                Stage::Refused { .. } | Stage::Committing => false,
            })));
            barrier.wait();
            if tx.submit(&mut store, q as u16, 4).is_ok() {
                admitted.fetch_add(1, Ordering::SeqCst);
            }
            finished.fetch_add(1, Ordering::SeqCst);
            // Odd connections disconnect before the re-anchor; even ones stay attached across it.
            (q % 2 == 0).then_some(store)
        }));
    }
    let q = format!("SELECT pg_relation_size('relay.custody_s{slot}','main')+pg_relation_size('relay.custody_s{slot}','fsm')+pg_relation_size('relay.custody_s{slot}','vm')+pg_relation_size('relay.custody_s{slot}_pkey','main')+pg_relation_size('relay.custody_s{slot}_pkey','fsm')");
    while finished.load(Ordering::SeqCst) < n {
        if let Ok(ack) = incoming.recv_timeout(std::time::Duration::from_millis(20)) {
            let phi = sampler.query_one(&q, &[]).unwrap().get::<_, i64>(0) as u64;
            let (ctr, _) = h.m.slot_counter(slot).unwrap();
            samples.push((phi, ctr));
            ack.send(()).unwrap();
        }
    }
    for t in threads {
        survivors.extend(t.join().unwrap());
    }
    drop(sampler);
    assert_eq!(
        reached.load(Ordering::SeqCst),
        6,
        "exactly the remaining capacity reaches SQL"
    );
    assert_eq!(samples.len(), 6);
    for (phi, ctr) in &samples {
        assert!(
            *phi <= ctr + s_fix,
            "Φ {phi} > ctr {ctr} + S_fix while inserts are outstanding"
        );
    }
    assert_eq!(
        admitted.load(Ordering::SeqCst),
        3,
        "three attempts aborted after their inserts"
    );
    assert_eq!(survivors.len(), n.div_ceil(2));
    anchor(&mut h, s_max);
    drop(survivors);
}

/// Raw 1-byte rows in `slot` until its allocation exceeds `above` (or `rows` more were added when `above` is 0).
fn raw_fill(h: &H, slot: u32, above: u64, rows: i64) {
    let fill = format!("INSERT INTO relay.custody_s{slot}(seq,ordinal,admitted,expires,part,nparts,queue,chunk) SELECT n,n,$1,$2,0,1,$3::bytea,$4::bytea FROM generate_series($5::int8,$6::int8) n");
    let mut sql = h.c.sql("postgres");
    let mut next = 1i64;
    loop {
        sql.execute(
            &fill,
            &[
                &(T0 as i64),
                &(T0 as i64 + DAY),
                &&super::custody::id(2, 0)[..],
                &vec![0x5au8; 1],
                &next,
                &(next + rows - 1),
            ],
        )
        .unwrap();
        next += rows;
        if above == 0 || h.phi(slot) > above {
            return;
        }
    }
}

/// The FIFO head of the FREE slots, from the authoritative map table.
fn free_head(h: &H) -> u32 {
    let q = "WITH m AS (SELECT gen,id,state,fifo FROM relay_maint.map_a WHERE kind=1 UNION ALL SELECT gen,id,state,fifo FROM relay_maint.map_b WHERE kind=1) SELECT id FROM m WHERE gen=(SELECT max(gen) FROM m) AND state=0 ORDER BY fifo LIMIT 1";
    h.c.sql("postgres")
        .query_one(q, &[])
        .unwrap()
        .get::<_, i32>(0) as u32
}

/// Startup refuses an allocation above `S_max − R` with the fixed alarm and the capacity operator state.
fn assert_capacity_refusal(h: &mut H, s_max: u64, s_fix: u64) {
    use sigrelay_relay_postgres::maintenance::OperatorState;
    h.m = Maintenance::with_config(limited(s_max, s_fix));
    assert_eq!(h.startup(), Err(Error::Rejected));
    assert_eq!(h.m.operator_state(), Some(OperatorState::Capacity));
    assert_eq!(h.m.pool_stats().capacity_alarms, 1);
    assert!(!h.m.healthy());
    assert!(!h.m.gate().is_open(), "serving stays closed");
    assert!(h.tick().is_err(), "no block runs in the operator state");
}

#[test]
fn capacity_startup_fails_closed_on_an_allocation_above_the_ceiling_without_live_charges() {
    // CAPMOVE round 3 (SOL-R2-01, ASTRA-01): a full slot whose rows a committed DELETE removed (or an interrupted Td)
    // keeps its files: no live charge, but no maintenance reserve left. Startup must refuse before Td and Tr can
    // allocate on top of it. A slot with the reserve free starts (the control).
    let (s_max, s_fix) = (4 * MIB, MIB);
    let ceiling = Limits { s_max, s_fix }.ceiling().unwrap();
    assert_eq!(ceiling, s_max - sigrelay_relay_postgres::capacity::R_M);
    // Control: about half the ceiling, rows deleted; startup and its canonicalization stay within S_max.
    let mut h = H::with_period(limited(s_max, s_fix), 1, DAY);
    let slot = slot(&h);
    h.owner = None;
    raw_fill(&h, slot, 0, 10_000);
    h.update(&format!("DELETE FROM relay.custody_s{slot}"));
    assert!(h.phi(slot) <= ceiling && h.live_charge(slot) == 0);
    h.m = Maintenance::with_config(limited(s_max, s_fix));
    h.startup().unwrap();
    assert!(h.m.operator_state().is_none());
    assert!(h.phi(slot) <= s_max);
    // Above the ceiling, rows deleted: the fixed alarm and the operator state, independent of the live charges.
    let mut h = H::with_period(limited(s_max, s_fix), 1, DAY);
    let slot = self::slot(&h);
    h.owner = None;
    raw_fill(&h, slot, ceiling, 2_000);
    assert!(
        h.phi(slot) <= s_max,
        "the fixture itself stays within S_max"
    );
    h.update(&format!("DELETE FROM relay.custody_s{slot}"));
    assert_eq!(h.live_charge(slot), 0);
    assert!(h.phi(slot) > ceiling);
    assert_capacity_refusal(&mut h, s_max, s_fix);
    // SOL-R3-03: a slot above both thresholds (rows kept: allocation above the ceiling and live charges above the
    // bound) is one offending slot, one alarm.
    let mut h = H::with_period(limited(s_max, s_fix), 1, DAY);
    let slot = self::slot(&h);
    h.owner = None;
    raw_fill(&h, slot, ceiling, 2_000);
    assert!(h.phi(slot) > ceiling);
    assert!(h.live_charge(slot) > Limits { s_max, s_fix }.bound().unwrap());
    assert_capacity_refusal(&mut h, s_max, s_fix);
}

#[test]
fn capacity_startup_fails_closed_on_a_dirty_free_head_above_the_ceiling() {
    // CAPMOVE round 3: a dirty FREE head is canonicalized as work-list item 0, so it needs the reserve as well.
    let (s_max, s_fix) = (4 * MIB, MIB);
    let ceiling = Limits { s_max, s_fix }.ceiling().unwrap();
    let mut h = H::with_period(limited(s_max, s_fix), 1, DAY);
    let head = free_head(&h);
    h.owner = None;
    raw_fill(&h, head, ceiling, 2_000);
    assert!(h.phi(head) > ceiling && h.phi(head) <= s_max);
    assert_capacity_refusal(&mut h, s_max, s_fix);
}

#[test]
fn capacity_startup_scans_thirty_thousand_and_the_wire_maximum_of_queue_groups() {
    // ASTRA-04, AUDIT-STARTUP-GROUPBY: the startup rebuild must start with one smallest wire envelope (3,899 bytes of
    // charge) on each of 30,000 queues, and on the wire maximum of B / 3,899 = 34,072 queues, under the production
    // settings (work_mem 1 MB, temp_file_limit = 0), anchoring the counter at the charges. The grouped rebuild of main
    // spilled its hash aggregate at this cardinality (53400) and startup was refused; it is now a plain scan per slot.
    let bound = Limits::default().bound().unwrap();
    assert_eq!(bound / 3_899, 34_072);
    for queues in [30_000i32, 34_072] {
        let mut h = H::new(Config::default(), 1, DAY);
        let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
        h.owner = None;
        let fill = format!("INSERT INTO relay.custody_s{slot}(seq,ordinal,admitted,expires,part,nparts,queue,chunk) SELECT 1,1,$1,$2,0,1,decode(lpad(to_hex(n),64,'0'),'hex'),$3::bytea FROM generate_series(1,$4) n");
        h.c.sql("postgres")
            .execute(
                &fill,
                &[
                    &(T0 as i64),
                    &(T0 as i64 + DAY),
                    &vec![0x5au8; 1_760],
                    &queues,
                ],
            )
            .unwrap();
        let live = h.live_charge(slot);
        assert_eq!(live, queues as u64 * 3_899);
        assert!(live <= bound);
        h.m = Maintenance::default();
        h.startup().unwrap();
        let moved = h.m.active_slot(DAY, T0 as i64).unwrap();
        let (ctr, _) = h.m.slot_counter(moved).unwrap();
        assert_eq!(h.live_charge(moved), live, "every row is still there");
        assert!(
            ctr >= live,
            "startup counter {ctr} covers {queues} groups' charges"
        );
        assert!(h.phi(moved) <= sigrelay_relay_postgres::capacity::S_MAX);
    }
}

/// CAPMOVE-D3 fixture: a crash hook that fails `point` (all of them, or only the first of each tick while `first`
/// is re-armed by the caller) and counts the failures.
fn fail_at(
    point: &'static str,
    first: Option<std::rc::Rc<std::cell::Cell<bool>>>,
    failed: std::rc::Rc<std::cell::Cell<u32>>,
) -> sigrelay_relay_postgres::crash::Hook {
    use sigrelay_relay_postgres::crash::Act;
    Box::new(move |p| {
        if p != point || first.as_ref().is_some_and(|f| !f.replace(false)) {
            return Act::Go;
        }
        failed.set(failed.get() + 1);
        Act::Fail
    })
}

#[test]
fn capacity_consecutive_failed_canonicalizations_stop_at_the_retry_bound() {
    // CAPMOVE round 4 (ASTRA-R3-01): every re-entered Td can retain a dead sentinel until a Tv succeeds, so a slot
    // whose canonicalization keeps failing after Td is retried at most CANON_RETRIES times; the next attempt raises the
    // fixed capacity alarm and the capacity operator state (no further block). The move's own failed canonicalization
    // is the chain's uncounted first Td (errata A1, B1-opus-03): CANON_RETRIES + 1 Td in all. Every failure here is at
    // `canon.after_Tr`, after Td and Tr ran (CAPMOVE-D3: only such blocks count). A new startup clears the in-memory
    // count, and its `Φ ≤ S_max − R` precondition covers what the retries retained; the slot then completes.
    use sigrelay_relay_postgres::capacity::CANON_RETRIES;
    use sigrelay_relay_postgres::crash;
    use sigrelay_relay_postgres::maintenance::OperatorState;
    use std::cell::Cell;
    use std::rc::Rc;
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 2).unwrap();
    drop(s);
    let old = slot(&h);
    // The first canonicalization of each tick fails after Tr: the move's (tick 1), then item 0's of the old slot (the
    // round's other move canonicalizes later in its tick and succeeds).
    let (first, failed) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(0u32)));
    crash::set_hook(Some(fail_at(
        "canon.after_Tr",
        Some(first.clone()),
        failed.clone(),
    )));
    let tick = |h: &mut H| {
        first.set(true);
        h.tick()
    };
    h.set_clock(T0 + super::custody::W as u64);
    assert!(tick(&mut h).is_err());
    assert_eq!(
        failed.get(),
        1,
        "the move's canonicalization failed after Td"
    );
    assert_eq!(
        h.m.canon_streak(old),
        0,
        "the move's own failure is not counted"
    );
    let alarms = h.m.pool_stats().capacity_alarms;
    for i in 0..CANON_RETRIES {
        assert!(tick(&mut h).is_err(), "failed canonicalization {i}");
        assert!(h.m.operator_state().is_none(), "within the bound after {i}");
        assert_eq!(h.m.canon_streak(old), i + 1, "counted after Td");
    }
    assert!(tick(&mut h).is_err());
    crash::set_hook(None);
    assert_eq!(h.m.operator_state(), Some(OperatorState::Capacity));
    assert_eq!(h.m.pool_stats().capacity_alarms, alarms + 1);
    assert_eq!(
        failed.get(),
        CANON_RETRIES + 1,
        "the chain ran CANON_RETRIES + 1 Td; the next one was refused"
    );
    // The failed cycle revoked the serving permit: admissions are refused.
    assert!(!h.m.healthy());
    // Serving is refused: at attach (the closed gate), or at admission (the revoked permit).
    if let Ok(mut s) = h.try_serving() {
        assert!(
            h.submit(&mut s, 0, 0).is_err(),
            "serving refused in the operator state"
        );
    }
    assert!(h.tick().is_err(), "no block runs in the operator state");
    assert_eq!(h.m.pool_stats().capacity_alarms, alarms + 1, "one alarm");
    // A new process: the count is gone, the slot's allocation is within the ceiling, and it canonicalizes.
    h.m = Maintenance::default();
    h.startup().unwrap();
    assert!(h.m.operator_state().is_none());
    assert!(h.m.healthy());
}

#[test]
fn capacity_blocks_refused_before_td_neither_count_nor_end_the_retry_streak() {
    // CAPMOVE-D3 (B1-opus-01, B3-opus-01, independent review refinement): only a canonicalize block that called Td counts toward
    // CANON_RETRIES. A block refused before Td keeps the streak as it is (no count, no reset): the labelled pre-Td
    // fault, a failure at the `canon.before_Td` point (after the plan step, before Td's call), and a failed XID plan
    // (an alignment failure at the attempt's first block refuses every later block of the attempt).
    use sigrelay_relay_postgres::crash;
    use std::cell::Cell;
    use std::rc::Rc;
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 2).unwrap();
    drop(s);
    let old = slot(&h);
    // A move fails right after T1: its old slot stays RETIRING for item 0 of every later attempt.
    h.set_clock(T0 + super::custody::W as u64);
    h.m.inject(Some(Inject::AfterMove));
    assert!(h.tick().is_err());
    let failed = Rc::new(Cell::new(0u32));
    let td_failures = |h: &mut H, ticks: u32| {
        crash::set_hook(Some(fail_at("canon.after_Tr", None, failed.clone())));
        for _ in 0..ticks {
            assert!(h.tick().is_err());
        }
        crash::set_hook(None);
    };
    td_failures(&mut h, 2);
    assert_eq!(h.m.canon_streak(old), 2, "Td-bearing failures count");
    let alarms = h.m.pool_stats().capacity_alarms;
    // The labelled fault fails every canonicalize block before Td.
    h.m.inject(Some(Inject::FailCanonicalize));
    for _ in 0..3 {
        assert!(h.tick().is_err());
    }
    h.m.inject(None);
    assert_eq!(h.m.canon_streak(old), 2, "refused before Td: not counted");
    // A failure at the point just before Td's call.
    let before = Rc::new(Cell::new(0u32));
    crash::set_hook(Some(fail_at("canon.before_Td", None, before.clone())));
    for _ in 0..2 {
        assert!(h.tick().is_err());
    }
    crash::set_hook(None);
    assert!(before.get() >= 2);
    assert_eq!(h.m.canon_streak(old), 2, "failed before Td: not counted");
    // A failed plan: the first positioned block of each attempt (item 0's) fails its alignment, so every later block
    // of the attempt is refused before its statements.
    let (first, plan) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(0u32)));
    crash::set_hook(Some(fail_at(
        "burn.after",
        Some(first.clone()),
        plan.clone(),
    )));
    for _ in 0..2 {
        first.set(true);
        assert!(h.tick().is_err());
    }
    crash::set_hook(None);
    assert_eq!(plan.get(), 2);
    assert_eq!(h.m.canon_streak(old), 2, "a failed plan: not counted");
    // Nothing reset the streak: the next Td-bearing failure continues it.
    td_failures(&mut h, 1);
    assert_eq!(h.m.canon_streak(old), 3, "the streak continued");
    assert_eq!(h.m.pool_stats().capacity_alarms, alarms);
    assert!(h.m.operator_state().is_none());
    // Without a fault the slot completes and its streak ends.
    h.set_clock(T0 + 2 * super::custody::W as u64);
    h.tick().unwrap();
    assert_eq!(h.m.canon_streak(old), 0);
    assert!(h.m.healthy());
}

#[test]
fn capacity_retry_bound_keeps_an_operator_state_latched_earlier_in_the_attempt() {
    // V-astra-01: a slot at the retry bound whose attempt has already latched LayoutL (item 0's stale map Q3 block
    // trips the online tripwire before the slot's canonicalize block) keeps LayoutL as the operator state, with no
    // capacity alarm. Before the fix the bound check ran before the stopped check and overwrote it with Capacity.
    use sigrelay_relay_postgres::capacity::CANON_RETRIES;
    use sigrelay_relay_postgres::crash;
    use sigrelay_relay_postgres::maintenance::OperatorState;
    use std::cell::Cell;
    use std::rc::Rc;
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 2).unwrap();
    drop(s);
    let old = slot(&h);
    h.set_clock(T0 + super::custody::W as u64);
    h.m.inject(Some(Inject::AfterMove));
    assert!(h.tick().is_err());
    let failed = Rc::new(Cell::new(0u32));
    crash::set_hook(Some(fail_at("canon.after_Tr", None, failed.clone())));
    for i in 0..CANON_RETRIES {
        if i + 1 == CANON_RETRIES {
            // The last counted failure's round leaves a stale map pair (Q2 committed, Q3 failed) for item 0.
            h.m.fail_next_map_q3();
        }
        assert!(h.tick().is_err());
    }
    crash::set_hook(None);
    assert_eq!(h.m.canon_streak(old), CANON_RETRIES);
    assert!(h.m.operator_state().is_none());
    let alarms = h.m.pool_stats().capacity_alarms;
    // Version a FREE slot's heap row (not the head): the next versioning block's tripwire refuses (LayoutL).
    let free: i32 = h
        .c
        .sql("postgres")
        .query_one("WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), g AS (SELECT max(gen) g FROM m) SELECT id FROM m, g WHERE m.gen=g.g AND kind=1 AND state=0 ORDER BY fifo DESC LIMIT 1", &[])
        .unwrap()
        .get(0);
    h.update(&format!("TRUNCATE relay.custody_s{free}"));
    assert!(h.tick().is_err());
    assert_eq!(
        h.m.operator_state(),
        Some(OperatorState::LayoutL),
        "the first latch is kept"
    );
    assert_eq!(
        h.m.pool_stats().capacity_alarms,
        alarms,
        "no capacity alarm after the stop"
    );
}

#[test]
fn capacity_a_published_release_ends_the_retry_streak_even_when_its_block_fails() {
    // CAPMOVE round 5 (SOL-R4-01, ASTRA-R4-01): a slot whose streak is one short of the bound is released (Tv and Tm
    // commit, the in-memory map follows), and then its block fails: right after Tm, or in the block's catalog
    // epilogue. The streak ends at the publication, so the slot's next occupancy starts at zero and no capacity stop
    // follows. A failure before Tm (after Td and Tr) still counts.
    use sigrelay_relay_postgres::capacity::CANON_RETRIES;
    use sigrelay_relay_postgres::crash::{self, Act};
    use std::cell::Cell;
    use std::rc::Rc;
    for after in ["canon.after_Tm", "block.before_catalog_vacuum"] {
        let mut h = H::new(Config::default(), 1, DAY);
        let mut s = h.serving();
        h.submit(&mut s, 0, 2).unwrap();
        drop(s);
        let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
        // A move fails right after T1: the old slot stays RETIRING for item 0.
        h.set_clock(T0 + super::custody::W as u64);
        h.m.inject(Some(Inject::AfterMove));
        assert!(h.tick().is_err());
        // CAPMOVE-D3: failures after Td and Tr count (one before Td would not).
        crash::set_hook(Some(fail_at("canon.after_Tr", None, Rc::new(Cell::new(0)))));
        for _ in 0..CANON_RETRIES - 2 {
            assert!(h.tick().is_err());
        }
        crash::set_hook(None);
        assert_eq!(h.m.canon_streak(slot), CANON_RETRIES - 2);
        // Td and Tr run and the block fails before Tm: nothing is published, the failure counts.
        crash::set_hook(Some(Box::new(|p| {
            if p == "canon.after_Tr" {
                Act::Fail
            } else {
                Act::Go
            }
        })));
        let failed = h.tick();
        crash::set_hook(None);
        assert!(failed.is_err());
        assert_eq!(h.m.canon_streak(slot), CANON_RETRIES - 1, "{after}");
        // The release is published, then the block fails once at `after`.
        let (seen, fired) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)));
        let (s2, f2) = (seen.clone(), fired.clone());
        crash::set_hook(Some(Box::new(move |p| {
            if p == "canon.after_Tm" {
                s2.set(true);
            }
            if p == after && s2.get() && !f2.get() {
                f2.set(true);
                return Act::Fail;
            }
            Act::Go
        })));
        let alarms = h.m.pool_stats().capacity_alarms;
        let failed = h.tick();
        crash::set_hook(None);
        assert!(failed.is_err() && seen.get() && fired.get(), "{after}");
        // TV-FREEZE E5-opus-02: the stage is recorded; after a successful sequence it is the caller's epilogue label.
        let stage = if after == "canon.after_Tm" {
            "canon:memory"
        } else {
            "canon:block_epilogue"
        };
        assert_eq!(h.m.failed_step(), Some(stage), "{after}");
        assert_eq!(h.m.canon_streak(slot), 0, "{after}: the streak ended");
        assert!(h.m.operator_state().is_none(), "{after}");
        // The pool recovers without a restart; nothing is refused for capacity.
        h.set_clock(T0 + 2 * super::custody::W as u64);
        h.tick().unwrap();
        assert!(h.m.operator_state().is_none(), "{after}");
        assert_eq!(h.m.pool_stats().capacity_alarms, alarms, "{after}");
        assert!(h.m.healthy(), "{after}");
    }
}
