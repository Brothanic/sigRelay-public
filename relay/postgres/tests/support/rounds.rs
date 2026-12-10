//! META042 C5a engine tests (catalog design 3.3, 3.6, 3.7, 3.12; 6.3's C5a coverage): frontier moves (T1 and the
//! old slot's canonicalization) without aborted rows, mutable phase-marker rebuilds and their resume with serving
//! closed through phase 3, the record pair and the anchor of every round, the round deadline, and once-only miss
//! accounting. Maintenance runs with the labelled test round period 0 (`custody::H`) unless a case sets its own.
use super::custody::{fetch, hook, DAY, H, T0, W};
use super::*;
use sigrelay_relay_postgres::custody::{Config, Stage};
use sigrelay_relay_postgres::maintenance::{FaultPoint, Inject};
use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

/// Rows of the authoritative map table in `state` (FREE 0, ACTIVE 1, RETIRING 2).
fn map_rows(h: &H, state: i16) -> i64 {
    h.c.sql("postgres")
        .query_one(
            "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) SELECT count(*) FROM m, g WHERE m.gen=g.g AND kind=1 AND state=$1",
            &[&state],
        )
        .unwrap()
        .get(0)
}

/// Heap and key bytes of slot `s`.
fn sizes(h: &H, s: u32) -> (i64, i64) {
    let r = h
        .c
        .sql("postgres")
        .query_one(
            &format!("SELECT pg_relation_size('relay.custody_s{s}'), pg_relation_size('relay.custody_s{s}_pkey')"),
            &[],
        )
        .unwrap();
    (r.get(0), r.get(1))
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

/// The largest number of RETIRING slots any one (class, window) has on the authoritative map.
fn retiring_per_key(h: &H) -> i64 {
    h.c.sql("postgres")
        .query_one(
            "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) SELECT coalesce(max(n),0) FROM (SELECT count(*) n FROM m, g \
             WHERE m.gen=g.g AND kind=1 AND state=2 GROUP BY cls, win) x",
            &[],
        )
        .unwrap()
        .get(0)
}

/// The durable record's `missed` (authoritative table).
fn durable_missed(h: &H) -> i64 {
    h.c.sql("postgres")
        .query_one(
            "SELECT missed FROM (SELECT gen, missed FROM relay_maint.round_a UNION ALL SELECT gen, missed FROM relay_maint.round_b) x ORDER BY gen DESC LIMIT 1",
            &[],
        )
        .unwrap()
        .get(0)
}

fn count(h: &H, table: &str) -> i64 {
    h.c.sql("postgres")
        .query_one(&format!("SELECT count(*) FROM {table}"), &[])
        .unwrap()
        .get(0)
}

#[test]
fn a_frontier_move_copies_only_live_rows_and_canonicalizes_the_old_slot() {
    // Design 3.3 item 3 and 3.12 (META040-DEAD-COPY closure path): an aborted admission leaves a dead copy in its
    // frontier slot; the next round moves the window whether or not anything committed, copying visible rows only,
    // and canonicalizes the old slot in the same block; with the round's WAL retirement no byte of the aborted
    // ciphertext remains in any relation or WAL file. The committed message stays readable from the new slot.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let live = scanner::random(32);
    let dead = scanner::random(32);
    h.tx.submit_with(&mut s, 0, 0, &live).unwrap();
    s.set_admission_hook(hook(|st| matches!(st, Stage::Inserted { .. })));
    assert!(h.tx.submit_with(&mut s, 0, 0, &dead).is_err());
    s.set_admission_hook(None);
    let old = h.m.active_slot(DAY, T0 as i64).unwrap();
    h.update("CHECKPOINT");
    let hits = scanner::scan(&h.c.folder, &[live.clone(), dead.clone()]);
    assert!(hits[0] > 0 && hits[1] > 0, "positive controls: {hits:?}");
    let before = h.m.pool_stats();
    // Still the same window (open), now on the frontier [c, n].
    h.set_clock(T0 + W as u64);
    h.tick().unwrap();
    let after = h.m.pool_stats();
    assert!(after.moves > before.moves, "frontier move unexercised");
    let new = h.m.active_slot(DAY, T0 as i64).unwrap();
    assert_ne!(new, old, "the window moved to the FREE head");
    assert_eq!(sizes(&h, old), (0, 8_192), "old slot canonical");
    assert_eq!(map_rows(&h, 2), 0, "no slot left RETIRING");
    assert_eq!(count(&h, &format!("relay.custody_s{new}")), 1);
    // The moved slot's counter started at its measured allocation; the window is now off the frontier, so the
    // round's data-slot freeze added its VM/FSM forks afterwards (no admission can be charged to it any more).
    let (ctr, blocked) = h.m.slot_counter(new).unwrap();
    assert!(!blocked && ctr > 0 && ctr <= h.phi(new), "{ctr}");
    let (page, more) = fetch(&mut s, 0, 0, 64).unwrap();
    assert!(!more);
    assert_eq!(page.len(), 1);
    assert!(page[0].1.windows(32).any(|w| w == live.as_slice()));
    drop(s);
    h.update("CHECKPOINT");
    let hits = scanner::scan(&h.c.folder, &[live, dead]);
    assert!(hits[0] > 0, "live canary is the positive control");
    assert_eq!(
        hits[1], 0,
        "the aborted admission's bytes survived the move"
    );
}

#[test]
fn a_move_failing_after_t1_leaves_the_old_slot_retiring_for_the_next_attempt() {
    // Design 3.7: the old slot of a move whose canonicalization did not run is RETIRING in the durable map and is
    // canonicalized from Td as item 0 of the next attempt; nothing is lost.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 2).unwrap();
    h.set_clock(T0 + W as u64);
    h.m.inject(Some(Inject::AfterMove));
    assert!(h.tick().is_err());
    assert_eq!(map_rows(&h, 2), 1, "the old slot is RETIRING");
    let canonicalized = h.m.pool_stats().canonicalized;
    h.tick().unwrap();
    assert_eq!(map_rows(&h, 2), 0);
    assert!(h.m.pool_stats().canonicalized > canonicalized);
    let (page, _) = fetch(&mut s, 0, 0, 64).unwrap();
    assert_eq!(page.len(), 1);
}

#[test]
fn a_mutable_rebuild_resumes_from_its_durable_marker_with_serving_closed_through_phase_3() {
    // Design 3.6 and errata r4: each phase commits its marker with its effect; a failure that leaves the marker at
    // phases 1-3 keeps serving closed (retried immediately, then by the next tick); a new process resumes from the
    // next phase at startup; the contents are unchanged.
    let mut h = H::new(Config::default(), 2, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    h.submit(&mut s, 1, 3).unwrap();
    let digest = mutable_digest(&h);
    // Stop before phase 2 of devices: the marker stays at (1, 1) and serving is closed.
    h.m.inject(Some(Inject::BeforePhase { table: 0, phase: 2 }));
    assert!(h.tick().is_err());
    assert_eq!(h.m.record_view().unwrap().marker, (1, 1));
    assert!(!h.m.healthy());
    h.m.inject(None);
    h.tick().unwrap();
    assert_eq!(h.m.record_view().unwrap().marker, (0, 0));
    assert!(h.m.healthy());
    assert_eq!(mutable_digest(&h), digest);
    // Stop before phase 4 of directions: M is empty, H holds the rows, the immediate retries fail too.
    h.m.inject(Some(Inject::BeforePhase { table: 1, phase: 4 }));
    assert!(h.tick().is_err());
    assert_eq!(h.m.record_view().unwrap().marker, (2, 3));
    assert_eq!(count(&h, "relay.directions"), 0);
    assert_eq!(count(&h, "relay_maint.h_directions"), 2);
    assert!(!h.m.healthy());
    assert!(fetch(&mut s, 0, 0, 64).is_err(), "serving stays closed");
    drop(s);
    // A new process: R1a reads the marker, the startup round resumes at phase 4 before anything else.
    h.m = Maintenance::with_config(Config {
        round_ms: 0,
        ..Config::default()
    });
    h.startup().unwrap();
    assert_eq!(h.m.record_view().unwrap().marker, (0, 0));
    assert_eq!(count(&h, "relay_maint.h_directions"), 0);
    assert_eq!(mutable_digest(&h), digest);
    let mut s = h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
    assert_eq!(fetch(&mut s, 1, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn every_round_rebuilds_both_pairs_and_its_final_transaction_advances_the_anchor() {
    // Design 3.3 items 4, 9, 10 and 3.6: the map pair and the record pair are rebuilt every round (Q1-Q3, one
    // table left at the new generation), the final transaction advances `seq`, the anchor's cut and `exp_cov_t`,
    // and every mutable, holding and pair table is left at the exact after-TRUNCATE in-place values.
    let mut h = H::new(Config::default(), 1, DAY);
    let v0 = h.m.record_view().unwrap();
    let s0 = h.m.pool_stats();
    let n = T0 + W as u64 + 7;
    h.set_clock(n);
    h.tick().unwrap();
    let v1 = h.m.record_view().unwrap();
    let s1 = h.m.pool_stats();
    assert_eq!(v1.gen, v0.gen + 1);
    assert_eq!(v1.seq, v0.seq + 1);
    assert_eq!(v1.cov_t, n as i64);
    assert_eq!(v1.exp_cov_t, (n as i64 / W) * W);
    assert_eq!(s1.rounds, s0.rounds + 1);
    assert_eq!(s1.record_rebuilds, s0.record_rebuilds + 1);
    assert!(s1.map_rebuilds > s0.map_rebuilds);
    assert_eq!(
        s1.mutable_rebuilds,
        s0.mutable_rebuilds + sigrelay_relay_postgres::REWRITE.len() as u64
    );
    let mut sql = h.c.sql("postgres");
    let r = sql
        .query_one(
            "SELECT (SELECT count(*) FROM relay_maint.round_a), (SELECT count(*) FROM relay_maint.round_b), \
             (SELECT coalesce(max(gen),0) FROM relay_maint.round_a) + (SELECT coalesce(max(gen),0) FROM relay_maint.round_b), \
             (SELECT seq FROM (SELECT seq FROM relay_maint.round_a UNION ALL SELECT seq FROM relay_maint.round_b) x)",
            &[],
        )
        .unwrap();
    let rows: (i64, i64) = (r.get(0), r.get(1));
    assert!(rows == (1, 0) || rows == (0, 1), "{rows:?}");
    assert_eq!(r.get::<_, i64>(2), v1.gen);
    assert_eq!(r.get::<_, i64>(3), v1.seq);
    let off: i64 = sql
        .query_one(
            "SELECT count(*) FROM pg_class c WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace) \
             AND NOT (c.relname ~ '^custody_s') AND (c.relpages, c.reltuples, c.relallvisible, c.relallfrozen) <> (0, -1, 0, 0)",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(
        off, 0,
        "a mutable, holding or pair relation off its after-TRUNCATE values"
    );
}

#[test]
fn a_late_round_counts_its_miss_once() {
    // Accepted 2.1 rules 1 and 2: a passed D is written once before the next round step; the final transaction's
    // atomic evaluation does not count it again; the next anchor is on time.
    let mut h = H::new(Config::default(), 1, DAY);
    let v0 = h.m.record_view().unwrap();
    let misses = h.m.pool_stats().misses;
    h.m.advance_elapsed(3_600_001);
    h.tick().unwrap();
    let v1 = h.m.record_view().unwrap();
    assert_eq!(v1.missed, v0.missed + 1);
    assert_eq!(v1.missed_seq, v0.seq);
    assert_eq!(v1.seq, v0.seq + 1);
    assert_eq!(h.m.pool_stats().misses, misses + 1);
    h.tick().unwrap();
    assert_eq!(h.m.record_view().unwrap().missed, v1.missed);
}

#[test]
fn the_round_deadline_ends_serving_and_no_tick_between_rounds_extends_it() {
    // Accepted 2.1 (replacing `serving_deadline` and the FULL timers): serving is permitted only until the anchor's
    // cut plus the permit horizon; a tick that runs no round does not extend it; the next round does.
    let mut h = H::new(Config::default(), 1, DAY);
    h.m = Maintenance::with_config(Config {
        round_ms: 60_000,
        permit_ms: 60_000,
        ..Config::default()
    });
    // The anchor's cut lies between `before` and `after`; the only timing assumption is a startup well under 59 s.
    let before = Instant::now();
    h.startup().unwrap();
    let after = Instant::now();
    assert!(
        after - before < Duration::from_secs(45),
        "startup too slow for this case"
    );
    assert!(h.m.healthy());
    let attempts = h.m.pool_stats().attempts;
    std::thread::sleep(Duration::from_secs(1));
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().attempts, attempts, "no round due yet");
    assert!(h.m.healthy());
    let mut s = h.serving();
    std::thread::sleep(
        (after + Duration::from_millis(60_500)).saturating_duration_since(Instant::now()),
    );
    assert!(
        !h.m.healthy(),
        "the permit outlived the anchor plus the horizon"
    );
    assert!(fetch(&mut s, 0, 0, 64).is_err());
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().attempts, attempts + 1);
    assert!(h.m.healthy());
}

#[test]
fn a_failing_mutable_block_clears_the_permit_before_release_so_a_queued_caller_runs_no_sql() {
    // C5A-SOL-01: from a healthy permit, phase 3 of replay commits (M empty, H holds the rows) and the block fails
    // before phase 4. A serving caller queued behind that exclusive hold must find the permit gone when the hold is
    // released, so it runs no SQL against the empty M; the next round completes from the marker. Maintenance is held
    // right after the release until the caller is done, so no later revoke can mask a permit left valid.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    let digest = mutable_digest(&h);
    let replay = count(&h, "relay.replay");
    assert!(replay > 0);
    assert!(h.m.healthy());
    let (reached, at_fault) = mpsc::channel::<()>();
    let reached = Mutex::new(reached);
    let queued = Arc::new(AtomicBool::new(false));
    let finished = Arc::new(AtomicBool::new(false));
    let (waiting, done) = (queued.clone(), finished.clone());
    h.m.inject(Some(Inject::BeforePhase { table: 3, phase: 4 }));
    h.m.on_fault(Some(Arc::new(move |at: FaultPoint| match at {
        // Inside the exclusive hold: let the caller start and queue on the gate behind it.
        FaultPoint::InsideHold => {
            reached.lock().unwrap().send(()).unwrap();
            while !waiting.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        // The gate is released and maintenance waits here: the caller runs before any later revoke could.
        FaultPoint::AfterRelease => {
            let until = Instant::now() + Duration::from_secs(20);
            while !done.load(Ordering::SeqCst) && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    })));
    let tx = h.tx.clone();
    let caller = std::thread::spawn(move || {
        at_fault.recv().unwrap();
        queued.store(true, Ordering::SeqCst);
        let r = tx.submit(&mut s, 0, 0);
        finished.store(true, Ordering::SeqCst);
        (r, s)
    });
    assert!(h.tick().is_err());
    let (r, mut s) = caller.join().unwrap();
    assert_eq!(
        r,
        Err(Error::Disconnected),
        "the queued caller ran with the marker at phase 3"
    );
    assert_eq!(h.m.record_view().unwrap().marker, (4, 3));
    assert_eq!(count(&h, "relay.replay"), 0, "no write reached the empty M");
    assert_eq!(count(&h, "relay_maint.h_replay"), replay);
    assert!(!h.m.healthy());
    h.m.inject(None);
    h.tick().unwrap();
    assert_eq!(mutable_digest(&h), digest);
    h.submit(&mut s, 0, 0).unwrap();
}

#[test]
fn a_key_with_an_unfinished_retiring_slot_is_not_moved_again_and_restart_resumes() {
    // C5A-SOL-02: a move fails after T1 (A RETIRING(k), B ACTIVE(k)); on the next attempt the item-0 completion of A
    // fails too. The key must not be moved again (no second RETIRING(k)), the attempt fails, and a new process
    // validates the map and finishes the work.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 2).unwrap();
    h.set_clock(T0 + W as u64);
    h.m.inject(Some(Inject::AfterMove));
    assert!(h.tick().is_err());
    assert_eq!(map_rows(&h, 2), 1);
    h.m.inject(Some(Inject::FailCanonicalize));
    h.set_clock(T0 + 2 * W as u64);
    let rounds = h.m.pool_stats().rounds;
    assert!(h.tick().is_err());
    assert_eq!(
        retiring_per_key(&h),
        1,
        "a second RETIRING slot for one key"
    );
    assert_eq!(
        h.m.pool_stats().rounds,
        rounds,
        "the anchor did not advance"
    );
    drop(s);
    h.m = Maintenance::with_config(Config {
        round_ms: 0,
        ..Config::default()
    });
    h.startup().unwrap();
    assert_eq!(map_rows(&h, 2), 0);
    let mut s = h.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn a_deadline_crossed_between_two_blocks_is_written_before_the_next_block() {
    // C5A-SOL-03: the miss check runs between the individual bounded operations until `E_verify`. Time passes the
    // anchor deadline during the first frontier move; the miss is durable before the second move would begin (the
    // attempt is stopped right there), and it is counted once.
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    let v0 = h.m.record_view().unwrap();
    let moves = h.m.pool_stats().moves;
    h.m.inject(Some(Inject::CrossBeforeMove { index: 1 }));
    assert!(h.tick().is_err(), "stopped before the second move");
    assert_eq!(h.m.pool_stats().moves, moves + 1, "exactly one move ran");
    let v1 = h.m.record_view().unwrap();
    assert_eq!(
        (v1.missed, v1.missed_seq, v1.seq),
        (v0.missed + 1, v0.seq, v0.seq)
    );
    assert_eq!(durable_missed(&h), v1.missed);
    h.tick().unwrap();
    let v2 = h.m.record_view().unwrap();
    assert_eq!(v2.missed, v1.missed, "counted once");
    assert_eq!(v2.seq, v0.seq + 1);
}

#[test]
fn a_window_boundary_between_the_sweep_and_the_cut_keeps_exp_cov_t_below_every_kept_replay_row() {
    // FM-01 (TLA+ pilot; FIXB-OPUS-06), decision FM-D1. The tick's sweep deletes replay rows expired at its own reading
    // `now`; the attempt's cut `n` is read later, and item 1 copies replay without a cutoff. With a window boundary kW
    // between them a row with `now ≤ expires < kW` stays, yet `⌊n/W⌋·W = kW` would claim it removed. `exp_cov_t` is
    // taken from the sweep's reading instead: (k − 1)·W, below every row the round kept. The shape of the re-pinned
    // TLC witness `strict_cur3` (private manager evidence): t_sweep ≤ replay_end < kW ≤ n, no crash.
    use sigrelay_relay_postgres::crash::{set_hook, Act};
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    let k = (T0 as i64 / W + 2) * W;
    h.update(&format!("UPDATE relay.replay SET expires = {}", k - 20));
    // The sweep reads k − 50 ms; relay time then passes the boundary before the cut (k + 10 ms).
    h.set_clock((k - 50) as u64);
    let clock = h.clock.clone();
    set_hook(Some(Box::new(move |point| {
        if point == "sweep.after_commit" {
            clock.store((k + 10) as u64, Ordering::SeqCst);
        }
        Act::Go
    })));
    let ticked = h.tick();
    set_hook(None);
    ticked.unwrap();
    let view = h.m.record_view().unwrap();
    assert_eq!(view.cov_t, k + 10, "the cut is past the boundary");
    let kept: Option<i64> =
        h.c.sql("postgres")
            .query_one("SELECT min(expires) FROM relay.replay", &[])
            .unwrap()
            .get(0);
    assert_eq!(kept, Some(k - 20), "the round kept the row");
    assert!(
        view.exp_cov_t <= k - 20,
        "exp_cov_t {} claims a kept row ({}) removed",
        view.exp_cov_t,
        k - 20
    );
    assert_eq!(view.exp_cov_t, k - W, "from the sweep's reading");
}

#[path = "move_recovery.rs"]
mod move_recovery;
