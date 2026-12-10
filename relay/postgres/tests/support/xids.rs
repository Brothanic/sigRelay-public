//! META042 C5b engine tests (catalog design 3.4, 3.5; accepted 2.4 step 7, 2.5): every block at its position with
//! its design `c_b`, the reservation and `cov_xid_b := B`, the segment-start permit cap, the tail budget, pg_xact
//! after step 7, a consumer past the reservation (fixed alarm, failure-derived positions, R1a refusal at startup).
use super::custody::{DAY, H};
use super::*;
use sigrelay_relay_postgres::custody::Config;
use sigrelay_relay_postgres::maintenance::BlockTiming;

const SEG: u64 = 1 << 20;
const DELTA: u64 = 1 << 13;
const RESERVE: u64 = 1 << 13;

/// The last attempt's positioned blocks (from its block 0).
fn last_attempt(h: &H) -> Vec<BlockTiming> {
    let all = h.m.block_timings();
    let from = all.iter().rposition(|t| t.index == 0).unwrap();
    all[from..].to_vec()
}

fn next_xid(h: &H) -> u64 {
    let n: i64 =
        h.c.sql("postgres")
            .query_one(
                "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
                &[],
            )
            .unwrap()
            .get(0);
    n as u64
}

/// A test-only unsupported XID consumer (superuser, between ticks): burn until `N ≥ target`.
fn consume_to(h: &H, target: u64) {
    h.c.sql("postgres")
        .batch_execute(&format!(
            "DO $$ BEGIN WHILE pg_snapshot_xmax(pg_current_snapshot())::text::int8 < {target} LOOP \
             PERFORM pg_current_xact_id(); COMMIT; END LOOP; END $$"
        ))
        .unwrap();
}

/// The durable authoritative record's `(missed, missed_seq, att_end)` (the newer generation of the pair).
fn durable_record(h: &H) -> (i64, i64, u64) {
    let row = h
        .c
        .sql("postgres")
        .query_one(
            "SELECT missed, missed_seq, att_end FROM (SELECT * FROM relay_maint.round_a UNION ALL \
             SELECT * FROM relay_maint.round_b) r ORDER BY gen DESC LIMIT 1",
            &[],
        )
        .unwrap();
    (row.get(0), row.get(1), row.get::<_, i64>(2) as u64)
}

#[test]
fn every_block_runs_at_its_position_with_its_design_xid_count() {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let used = h.m.gate().stats().used;
    h.submit(&mut s, 0, 1).unwrap();
    assert_eq!(
        h.m.gate().stats().used,
        used + 1,
        "an admission takes one permit of the gap"
    );
    drop(s);
    h.tick().unwrap();
    let blocks = last_attempt(&h);
    let b = blocks[0].target - 64;
    assert_eq!(b % SEG, 0, "B is a segment boundary");
    for (i, t) in blocks.iter().enumerate() {
        let i = i as u64;
        assert_eq!(t.index, i);
        assert_eq!(
            t.target,
            b + (i / 127) * SEG + 64 + (i % 127) * DELTA,
            "t_i of block {i}"
        );
        assert!(
            [0, 1, 3, 4, 5].contains(&t.c_b),
            "design c_b (3.3), block {i}: {}",
            t.c_b
        );
    }
    // Design 3.3: the mutable rebuilds and at least one move (5), the map and record pairs (3), the expiry or the
    // old slots (4), the final transaction (1), the free freezes and the quiesce (0).
    let count = |c: u64| blocks.iter().filter(|t| t.c_b == c).count();
    assert!(
        count(5) > sigrelay_relay_postgres::REWRITE.len()
            && count(3) == 2
            && count(1) == 1
            && count(0) >= 2
    );
    // The segment start: pre-burn outside the gate with the gap's remaining permits capped at the production
    // `R − 128 − A` = 7,808 (CLOCK-D4; META042 audit V3-6: not the former R − 128). Nothing is admitted meanwhile.
    assert_eq!(blocks[0].headroom, Some(RESERVE - 128 - 256));
    assert_eq!(RESERVE - 128 - 256, 7_808);
    assert!(
        blocks[0].preburned > 0
            && blocks[1..]
                .iter()
                .all(|t| t.preburned == 0 && t.headroom.is_none())
    );
    // The reservation and the final transaction: att_end = B + 2²⁰ (one segment), cov_xid_b := B.
    assert_eq!(h.m.xid_record(), Some((b + SEG, b)));
    let stats = h.m.pool_stats();
    assert_eq!(stats.xid_failures, 0);
    // B2-opus-02: the budget production published at each release (`Pos::release`), against the design: an
    // in-segment gap is t_{i+1} − (t_i + c_i) − 16 (N at the release is t_i + c_i by check 5).
    for pair in blocks.windows(2) {
        let (t, next) = (&pair[0], &pair[1]);
        assert_eq!(
            t.budget,
            Some(next.target - (t.target + t.c_b) - 16),
            "in-segment gap after block {}",
            t.index
        );
    }
    // The tail after the attempt's last block: (att_end − R) − (t_last + c_last) − 16 (`end_plan`).
    let last = blocks.last().unwrap();
    assert_eq!(
        h.m.gate().stats().budget,
        Some(b + SEG - RESERVE - (last.target + last.c_b) - 16)
    );
    // Step 7 held: pg_xact keeps only segments from s(B) on.
    let files: Vec<String> =
        h.c.sql("postgres")
            .query("SELECT f FROM pg_ls_dir('pg_xact') f", &[])
            .unwrap()
            .iter()
            .map(|r| r.get(0))
            .collect();
    assert!(!files.is_empty());
    for f in files {
        let seg = u64::from_str_radix(&f, 16).unwrap();
        assert!(seg >= (b / SEG) % 4096, "pg_xact {f} below s(B)");
    }
    // The next round starts at the next segment, whatever the traffic was.
    h.tick().unwrap();
    assert_eq!(last_attempt(&h)[0].target, b + SEG + 64);
}

#[test]
fn a_consumer_past_the_reservation_fails_the_attempt_and_startup_refuses_it() {
    let mut h = H::new(Config::default(), 1, DAY);
    let (att_end, _) = h.m.xid_record().unwrap();
    // An unsupported consumer passes the reservation: N ≥ att_end − 64 at the next attempt start.
    consume_to(&h, att_end - 10);
    assert!(h.tick().is_err(), "the fixed alarm: a failed attempt");
    let n0 = att_end - 10;
    let failure_b = ((n0 + 2 * RESERVE) / SEG + 1) * SEG;
    let blocks = last_attempt(&h);
    assert_eq!(
        blocks[0].target,
        failure_b + 64,
        "failure-derived positions"
    );
    assert_eq!(h.m.xid_record().unwrap().0, failure_b + SEG);
    // The next attempt is ordinary again, from the durable att_end.
    h.tick().unwrap();
    assert_eq!(last_attempt(&h)[0].target, failure_b + SEG + 64);
    assert_eq!(h.m.pool_stats().xid_failures, 1);
    // R1a (3.6): a database whose N passed att_end − 64 is refused at startup.
    let (att_end, _) = h.m.xid_record().unwrap();
    consume_to(&h, att_end - 64);
    assert!(next_xid(&h) >= att_end - 64);
    h.m = Maintenance::with_config(Config {
        round_ms: 0,
        ..Config::default()
    });
    assert!(h.startup().is_err(), "R1a refuses N ≥ att_end − 64");
}

#[test]
fn a_failed_segment_start_drain_fails_the_attempt_before_any_later_burn() {
    // META042 audit V3-1 (M5): block 0's pre-burn reaches S − R, then its drain is abandoned (an in-process reader
    // outlives the last drain window). `under` never ran, so the segment is unreserved: the attempt fails there and
    // no later block burns past the durable `att_end = S` (before the fix block 1 burned its 12,288-XID cap to about
    // S + 4,096, and R1a then refused the next startup).
    use sigrelay_relay_postgres::crash::{set_hook, Act};
    use std::time::{Duration, Instant};

    let mut h = H::new(Config::default(), 1, DAY);
    let (end, _) = h.m.xid_record().unwrap();
    let failures = h.m.pool_stats().xid_failures;
    let gate = h.m.gate().clone();
    let mut backend = h.c.serving_sql("postgres");
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    let (opened, acked) = std::sync::mpsc::sync_channel(1);
    set_hook(Some(Box::new(move |point| {
        if point == "segment.after_preburn" {
            send.send(gate.read().unwrap()).unwrap();
            // FIXC-SOL-01: the drain starts only once the idle transaction is open, so its stuck sample selects it.
            acked
                .recv_timeout(Duration::from_secs(30))
                .expect("the idle transaction opened");
        }
        Act::Go
    })));
    let release = std::thread::spawn(move || {
        let guard = receive.recv_timeout(Duration::from_secs(30)).unwrap();
        // As in the drain fixture: an idle transaction survives the cancel; the termination starts the last window.
        backend
            .batch_execute("BEGIN; SELECT count(*) FROM relay.devices")
            .unwrap();
        opened.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(20);
        while backend.is_valid(Duration::from_secs(1)).is_ok() {
            assert!(Instant::now() < deadline, "backend was not terminated");
            std::thread::sleep(Duration::from_millis(50));
        }
        // Hold past the last 1 s drain window, so block 0 is abandoned.
        std::thread::sleep(Duration::from_secs(2));
        drop(guard);
    });
    let result = h.tick();
    set_hook(None);
    release.join().unwrap();
    assert!(result.is_err(), "the abandoned drain fails the attempt");
    let blocks = last_attempt(&h);
    assert_eq!(
        blocks.len(),
        1,
        "no later block of the attempt ran or burned"
    );
    assert_eq!((blocks[0].index, blocks[0].burned), (0, 0));
    assert_eq!(h.m.pool_stats().xid_failures, failures + 1);
    assert_eq!(h.m.xid_record().unwrap().0, end);
    assert_eq!(durable_record(&h).2, end, "no reservation was committed");
    assert!(
        next_xid(&h) < end - 64,
        "the durable reservation still covers N"
    );
    // GR-ASTRA-02: the release sample followed a drain that never held the gate (no count restart), so the tail comes
    // from a rebase at a clean boundary: the tick's sweep charge, already in N, is not counted again.
    let stats = h.m.gate().stats();
    assert_eq!(
        (stats.budget, stats.used),
        (Some(0), 0),
        "an empty tail with nothing counted twice"
    );
    // R1a after a clean restart: the record still covers N, so a new process starts.
    h.owner = None;
    assert!(
        support::cluster_py_serial(&["stop", h.c.folder.to_str().unwrap()])
            .status
            .success()
    );
    h.c.control("restart");
    h.m = Maintenance::with_config(Config {
        round_ms: 0,
        ..Config::default()
    });
    h.startup().unwrap();
}

#[test]
fn a_failed_preburn_leaves_no_permits_from_a_stale_gap_start() {
    // META042 audit V3-2: the pre-burn commits up to S − R and then fails, so the block has no release sample. The
    // attempt's tail is computed from a fresh N (errata r4 §3.4, a failed exit's tail from the observed N), not from
    // the attempt-start N₀: an empty tail grants nothing (before the fix 909,228 permits were restored).
    use sigrelay_relay_postgres::crash::{set_hook, Act};

    let mut h = H::new(Config::default(), 1, DAY);
    let end = h.m.xid_record().unwrap().0;
    set_hook(Some(Box::new(|point| match point {
        "segment.after_preburn" => Act::Fail,
        _ => Act::Go,
    })));
    let result = h.tick();
    set_hook(None);
    assert!(result.is_err());
    let n = next_xid(&h);
    assert_eq!(n, end - RESERVE, "the pre-burn already consumed the gap");
    let stats = h.m.gate().stats();
    assert!(stats.open, "the same server is still running");
    assert_eq!(
        stats.budget.unwrap().saturating_sub(stats.used),
        0,
        "an empty tail has no remaining permits"
    );
}

#[test]
fn a_failed_segment_start_recovers_at_the_next_ordinary_tick() {
    // B2-D1 (B2-opus-01): V3-2's failed segment start leaves an empty tail, so the next ordinary tick's sweep cannot
    // charge its permit. That unstarted sweep runs once inside the tick's attempt instead, in the first in-segment gap
    // after block 0's release, so this one recovery tick finalizes the round and reserves exactly one new segment.
    // Before the fix the tick failed at the sweep (`tick_checks`), and only a second tick finalized, a segment later.
    use sigrelay_relay_postgres::crash::{set_hook, Act};
    use std::cell::RefCell;
    use std::rc::Rc;

    let mut h = H::new(Config::default(), 1, DAY);
    let end = h.m.xid_record().unwrap().0;
    set_hook(Some(Box::new(|point| match point {
        "segment.after_preburn" => Act::Fail,
        _ => Act::Go,
    })));
    let result = h.tick();
    set_hook(None);
    assert!(result.is_err());
    let stats = h.m.gate().stats();
    assert_eq!(
        stats.budget.unwrap().saturating_sub(stats.used),
        0,
        "an empty tail"
    );
    assert_eq!(h.m.xid_record().unwrap().0, end, "nothing was reserved");
    let rounds = h.m.pool_stats().rounds;
    let points = Rc::new(RefCell::new(Vec::new()));
    let seen = points.clone();
    set_hook(Some(Box::new(move |point| {
        seen.borrow_mut().push(point);
        Act::Go
    })));
    let recovered = h.tick();
    set_hook(None);
    recovered.unwrap();
    assert_eq!(h.m.failed_step(), None);
    assert_eq!(h.m.pool_stats().rounds, rounds + 1, "the round finalized");
    assert_eq!(
        h.m.xid_record().unwrap().0,
        end + SEG,
        "exactly one new segment"
    );
    // Order: block 0 reserved and burned first; the sweep committed once, after it.
    let points = points.borrow();
    let at = |p: &str| points.iter().position(|q| *q == p).unwrap();
    assert_eq!(
        points
            .iter()
            .filter(|p| **p == "sweep.after_commit")
            .count(),
        1
    );
    assert!(at("reserve.after_commit") < at("sweep.after_commit"));
    assert!(at("burn.after") < at("sweep.before_commit"));
    let blocks = last_attempt(&h);
    assert_eq!(blocks[0].index, 0);
    assert!(blocks.len() > 1, "the attempt went on past block 0");
}

#[test]
fn a_standalone_miss_after_a_passed_reservation_keeps_the_alarm() {
    // META042 audit V3-5 (M6): between rounds an unsupported consumer passes the reservation; the miss write's own
    // one-block attempt runs at the failure-derived replacement B (reserved first), commits the miss once, and
    // still fails with the fixed alarm (errata r4 §3.4: a failure-derived replacement B keeps the failed status).
    use sigrelay_relay_postgres::round::clock::expiry_deadline;

    let mut h = H::with_period(Config::default(), 1, DAY);
    let end = h.m.xid_record().unwrap().0;
    let prior = h.m.record_view().unwrap();
    let rounds = h.m.pool_stats().rounds;
    let failures = h.m.pool_stats().xid_failures;
    h.set_clock(expiry_deadline(prior.exp_cov_t).unwrap() as u64 + 1);
    consume_to(&h, end - 64);
    let result = h.tick();
    let blocks = last_attempt(&h);
    assert_eq!(blocks.len(), 1, "the miss has its own one-block attempt");
    let replacement = end + SEG;
    assert_eq!(blocks[0].target, replacement + 64, "failure-derived B");
    let current = h.m.record_view().unwrap();
    assert_eq!(
        (current.missed, current.missed_seq),
        (prior.missed + 1, prior.seq)
    );
    assert_eq!(
        durable_record(&h),
        (current.missed, current.missed_seq, replacement + SEG),
        "the miss and the replacement reservation are durable"
    );
    assert_eq!(h.m.pool_stats().rounds, rounds, "no round ran");
    assert_eq!(
        result,
        Err(Error::Rejected),
        "failure-derived positions keep the alarm"
    );
    assert_eq!(h.m.failed_step(), Some("xid:reservation_passed"));
    assert_eq!(h.m.pool_stats().xid_failures, failures + 1);
    assert!(!h.m.healthy(), "serving is not renewed");
    // Once-only: the next tick writes no second miss and is healthy again.
    h.tick().unwrap();
    assert_eq!(h.m.record_view().unwrap().missed, current.missed);
    assert!(h.m.healthy());
}

/// C5b regression (found independently by the twin run; fixed on main by CANON-128): a slot above
/// `min_parallel_table_scan_size` (8 MB) is moved and its old slot canonicalized. A parallel index build in Tr's
/// REINDEX wrote shared sort files that the maintenance role's `temp_file_limit = 0` refused (SQLSTATE 53400); this
/// covers the move path beside CANON-128's expiry case.
#[test]
fn a_slot_above_the_parallel_scan_size_is_moved_and_canonicalized() {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    for _ in 0..640 {
        h.submit(&mut s, 0, 4).unwrap();
    }
    drop(s);
    let slot = h.m.active_slot(DAY, super::custody::T0 as i64).unwrap();
    let size: i64 =
        h.c.sql("postgres")
            .query_one(
                &format!("SELECT pg_relation_size('relay.custody_s{slot}')"),
                &[],
            )
            .unwrap()
            .get(0);
    assert!(
        size > 8 << 20,
        "the slot passed min_parallel_table_scan_size ({size} bytes)"
    );
    let moves = h.m.pool_stats().moves;
    h.set_clock(super::custody::T0 + super::custody::W as u64);
    h.tick().unwrap();
    assert!(h.m.pool_stats().moves > moves, "the window moved");
    assert_eq!(h.m.pool_stats().xid_failures, 0);
    let old: i64 =
        h.c.sql("postgres")
            .query_one(
                &format!("SELECT pg_relation_size('relay.custody_s{slot}')"),
                &[],
            )
            .unwrap()
            .get(0);
    assert_eq!(old, 0, "the old slot was canonicalized (truncated)");
}

/// A foreign, ungated XID consumer (a superuser session) that commits one XID and disconnects, from inside a hook.
fn foreign_xid(c: &support::Cluster) -> Box<dyn FnOnce()> {
    let (socket, port, role) = (c.socket.clone(), c.port, c.role.clone());
    Box::new(move || {
        let mut sql = postgres::Config::new()
            .host_path(&socket)
            .port(port)
            .user(&role)
            .dbname("postgres")
            .connect(postgres::NoTls)
            .unwrap();
        sql.batch_execute("SELECT pg_current_xact_id()").unwrap();
    })
}

#[test]
fn a_foreign_xid_inside_a_block_is_refused_by_the_forced_xid_check() {
    // C5A-SOL-R2-05: an XID taken by an ungated session after a block's burn reached `t_i` makes the block's first
    // forced XID `t_i + 1`: check 4 refuses before any statement commits, the attempt fails (the fixed alarm), and
    // the next attempt runs normally at the next segment.
    let mut h = H::new(Config::default(), 1, DAY);
    let v0 = h.m.record_view().unwrap();
    let rounds = h.m.pool_stats().rounds;
    sigrelay_relay_postgres::maintenance::set_burn_hook(Some(foreign_xid(&h.c)));
    assert!(h.tick().is_err(), "the forced-XID check refused the block");
    let s = h.m.pool_stats();
    assert_eq!((s.xid_failures, s.rounds), (1, rounds));
    let v1 = h.m.record_view().unwrap();
    assert_eq!(
        (v1.seq, v1.marker),
        (v0.seq, (0, 0)),
        "nothing of the block committed"
    );
    // The refused block is the attempt's first; no later block of that attempt ran.
    assert_eq!(last_attempt(&h).len(), 1);
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().rounds, rounds + 1);
    assert_eq!(h.m.pool_stats().xid_failures, 1);
}

#[test]
fn a_foreign_xid_between_tvs_samples_is_refused_by_the_exact_lock_xid_check() {
    // C5A-SOL-R2-05: Tv must take exactly its one truncation-lock XID; a foreign XID between its two `N` samples makes
    // the delta 2, the canonicalization fails before Tm (the old slot stays RETIRING), the block's end-of-block check
    // still balances (both XIDs are counted), and the next attempt completes it.
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(super::custody::T0 + super::custody::W as u64);
    let canonicalized = h.m.pool_stats().canonicalized;
    sigrelay_relay_postgres::custody::set_tv_hook(Some(foreign_xid(&h.c)));
    assert!(h.tick().is_err(), "Tv's exact one-XID check refused");
    assert_eq!(h.m.pool_stats().xid_failures, 0, "positions stay aligned");
    let retiring: i64 = h
        .c
        .sql("postgres")
        .query_one(
            "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) SELECT count(*) FROM m, g WHERE m.gen=g.g AND kind=1 AND state=2",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(retiring, 1, "the moved-from slot stays RETIRING");
    let failed = h.m.pool_stats().canonicalized;
    h.tick().unwrap();
    assert!(h.m.pool_stats().canonicalized > failed && failed >= canonicalized);
}

#[test]
fn a_tv_without_its_lock_xid_fails_the_attempts_xid_plan() {
    // B3-opus-03 (design 3.7): a Tv that does not attempt truncation (failsafe, or a nonempty last page) takes no
    // truncation-lock XID. Its block fails the exact FREE post-check, and its XID count differs from the design `c_b`,
    // which check 5 flags: the fixed alarm, and no further positioned block of the attempt. Before the fix check 5
    // compared N with the XIDs Tv counted (none), so neither happened. The labelled one-shot fault skips Tv's VACUUM,
    // which has exactly that XID effect: PostgreSQL assigns the lock XID before it even tries the conditional lock, so
    // a foreign lock holder cannot produce this case.
    use super::custody::{T0, W};
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    drop(s);
    h.set_clock((((T0 as i64 + DAY) / W + 1) * W) as u64);
    let before = h.m.pool_stats();
    // The tick's first Tv is the expiry's (item 2; nothing is in flight).
    sigrelay_relay_postgres::custody::skip_next_tv_vacuum();
    let ticked = h.tick();
    assert!(ticked.is_err(), "the expiry failed its post-check");
    let after = h.m.pool_stats();
    assert_eq!(after.expired, before.expired);
    assert_eq!(
        after.xid_failures,
        before.xid_failures + 1,
        "check 5 flagged it"
    );
    assert_eq!(
        last_attempt(&h).last().unwrap().c_b,
        2,
        "the Tv block (Td and Tr, no lock XID) was the attempt's last positioned block"
    );
    // The next attempt re-enters from Td and expires the slot.
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().expired, before.expired + 1);
}

#[test]
fn a_deadline_crossed_during_a_failed_mutable_block_is_written_before_its_retry() {
    // C5A-SOL-R2-03: the immediate marker retries are separate blocks; the miss check runs before each, so a deadline
    // crossed during the failed block is durable (its miss block takes the next position) before the retry runs.
    let mut h = H::new(Config::default(), 1, DAY);
    let v0 = h.m.record_view().unwrap();
    h.m.inject(Some(
        sigrelay_relay_postgres::maintenance::Inject::BeforePhase { table: 0, phase: 3 },
    ));
    h.m.cross_before_marker_retry();
    assert!(h.tick().is_err());
    let v1 = h.m.record_view().unwrap();
    assert_eq!(
        (v1.missed, v1.missed_seq),
        (v0.missed + 1, v0.seq),
        "the miss was written once"
    );
    // Positions: the failed mutable block (phases 1-2 committed: c_b 2), then the miss write (c_b 1), then the retry.
    let blocks = last_attempt(&h);
    let failed = blocks.iter().position(|t| t.c_b == 2).unwrap();
    assert_eq!(
        blocks[failed + 1].c_b,
        1,
        "the miss block precedes the first retry"
    );
    h.m.inject(None);
    h.tick().unwrap();
    assert_eq!(h.m.record_view().unwrap().missed, v1.missed, "counted once");
}

#[test]
fn the_burn_procedure_is_inventoried_byte_exactly() {
    // C5B-D3 condition 3: the inventory pins the burn procedure's source, kind, SECURITY INVOKER, no SET clause, its
    // owner and its ACL (EXECUTE for relay_maintenance only). Each change below is refused; each undo is accepted.
    let c = support::Cluster::initialized();
    let mut sql = c.sql("postgres");
    sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).unwrap();
    let src: String = sql
        .query_one("SELECT prosrc FROM pg_proc WHERE proname='relay_burn'", &[])
        .unwrap()
        .get(0);
    let p = "PROCEDURE relay.relay_burn(bigint, bigint)";
    let replace = |body: &str| {
        format!("CREATE OR REPLACE PROCEDURE relay.relay_burn(target bigint, cap bigint) LANGUAGE plpgsql AS $f${body}$f$")
    };
    for (change, undo) in [
        (
            format!("GRANT EXECUTE ON {p} TO relay_serving"),
            format!("REVOKE EXECUTE ON {p} FROM relay_serving"),
        ),
        (
            format!("GRANT EXECUTE ON {p} TO PUBLIC"),
            format!("REVOKE EXECUTE ON {p} FROM PUBLIC"),
        ),
        (
            format!("ALTER {p} SECURITY DEFINER"),
            format!("ALTER {p} SECURITY INVOKER"),
        ),
        (
            format!("ALTER {p} SET search_path = pg_catalog"),
            format!("ALTER {p} RESET ALL"),
        ),
        (
            replace(&src.replacen("i := i + 1;", "i := i + 2;", 1)),
            replace(&src),
        ),
        (
            format!("ALTER {p} OWNER TO {}", c.role),
            format!("ALTER {p} OWNER TO relay_maintenance"),
        ),
    ] {
        sql.batch_execute(&change).unwrap();
        assert!(
            sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).is_err(),
            "refused: {change}"
        );
        sql.batch_execute(&undo).unwrap();
        sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).unwrap();
    }
}

/// One gated cursor write on queue 0 (one permit of the current gap; the supported serving path).
fn cursor_write(s: &mut Store) -> Result<(), Error> {
    s.execute(Input::Cursor {
        principal: Principal {
            account: super::custody::id(3, 0),
            device: super::custody::id(4, 0),
            generation: 2,
            enrollment: [0; 16],
        },
        queue: super::custody::id(2, 0),
        seq: 0,
        ordinal: 0,
    })
    .map(|_| ())
}

#[test]
fn an_exhausted_tail_gap_leaves_the_sweep_and_the_reservation_their_permits() {
    // C5B-SOL-01: serving exhausts its share of the tail gap through the supported permit path; the next write is
    // refused; the next tick's sweep (from the maintenance reserve) and the next attempt's segment reservation (no
    // gap permit) still run, the round completes and write service resumes in the new gap.
    use sigrelay_relay_postgres::gate::MAINTENANCE_RESERVE;
    let mut h = H::new(Config::default(), 1, DAY);
    let gate = h.m.gate().clone();
    let mut s = h.serving();
    // Labelled shortcut: the tail gap (about 532k permits) shrunk to three serving permits plus the reserve.
    gate.set_budget(gate.stats().used + 3 + MAINTENANCE_RESERVE);
    for _ in 0..3 {
        cursor_write(&mut s).unwrap();
    }
    let refusals = gate.stats().permit_refusals;
    assert_eq!(
        cursor_write(&mut s),
        Err(Error::Disconnected),
        "serving's share is spent"
    );
    assert_eq!(gate.stats().permit_refusals, refusals + 1);
    let (att_end, _) = h.m.xid_record().unwrap();
    let rounds = h.m.pool_stats().rounds;
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().rounds, rounds + 1, "the round completed");
    assert_eq!(
        h.m.xid_record().unwrap().0,
        att_end + SEG,
        "the segment reservation committed"
    );
    cursor_write(&mut s).unwrap();
}

#[test]
fn a_failed_partial_preburn_rebases_the_tail_so_the_next_sweep_runs() {
    // META042 FIXC-ASTRA-03: block 0 fails after part of its pre-burn committed, so it leaves no release sample and
    // end_plan budgets the tail from a fresh N. The gap's count is rebased on that sample: the writes that completed
    // before it (their XIDs are in that N) are no longer counted twice. Before the fix the count kept them, exceeded
    // the small fresh tail, and refused the next tick's sweep (a failed tick).
    use sigrelay_relay_postgres::crash::{set_hook, Act};
    /// Permits the fresh tail leaves, and the completed writes before the failure (more than that tail).
    const LEFT: u64 = 16;
    const WRITES: u64 = 32;

    let mut h = H::new(Config::default(), 1, DAY);
    let gate = h.m.gate().clone();
    let mut s = h.serving();
    for _ in 0..WRITES {
        cursor_write(&mut s).unwrap();
    }
    drop(s);
    let end = h.m.xid_record().unwrap().0;
    // The tail from `n` is `(end − R) − n − 16` (design 3.4): stop the burn LEFT permits before that end.
    let target = end - RESERVE - 16 - LEFT;
    // The session is opened only inside the hook and closed there: an idle superuser session in the database would
    // make the strict backend check refuse the attempt's cut before block 0 is reached.
    let mut config = postgres::Config::new();
    config
        .host_path(&h.c.socket)
        .port(h.c.port)
        .user(&h.c.role)
        .dbname("postgres");
    set_hook(Some(Box::new(move |point| match point {
        "segment.before_preburn" => {
            // Labelled stand-in for the pre-burn's committed iterations (one XID per committed transaction, as
            // `relay_burn`), on a session of its own; then the block fails before its release sample.
            let mut sql = config.connect(postgres::NoTls).unwrap();
            sql.batch_execute(&format!(
                "DO $$ BEGIN WHILE pg_snapshot_xmax(pg_current_snapshot())::text::int8 < {target} LOOP \
                 PERFORM pg_current_xact_id(); COMMIT; END LOOP; END $$"
            ))
            .unwrap();
            drop(sql);
            Act::Fail
        }
        _ => Act::Go,
    })));
    let result = h.tick();
    set_hook(None);
    assert!(result.is_err(), "the failed block fails the attempt");
    let blocks = last_attempt(&h);
    assert_eq!(blocks.len(), 1, "the attempt failed at its block 0");
    assert_eq!((blocks[0].index, blocks[0].preburned), (0, 0));
    assert_eq!(next_xid(&h), target);
    assert_eq!(h.m.xid_record().unwrap().0, end, "nothing was reserved");
    let stats = h.m.gate().stats();
    assert!(stats.open, "the same server is still running");
    assert_eq!(stats.budget, Some(LEFT), "the tail from the fresh N");
    assert_eq!(
        stats.used, 0,
        "no permit was outstanding at the sample or granted after it"
    );
    // The next tick's sweep takes its permit from that tail's reserve; the round pre-burns the rest and completes.
    let rounds = h.m.pool_stats().rounds;
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().rounds, rounds + 1);
    assert_eq!(h.m.xid_record().unwrap().0, end + SEG);
    assert!(gate.stats().used <= gate.stats().budget.unwrap());
    cursor_write(&mut h.serving()).unwrap();
}

#[test]
fn a_rebased_tail_starts_after_the_writes_admitted_before_it() {
    // META042 GR-ASTRA-01: block 0 fails after a partial pre-burn that leaves 16 permits of tail, while two admissions
    // hold permits of the old gap and have not assigned their XIDs: the first parked by the labelled admission hook
    // after its permit and before its first write, the second behind it on the admission lock. The new tail must
    // start after both. Before the fix end_plan sampled N at once: both XIDs followed the sample, and the 16-permit
    // tail began with both permits counted (writes admitted under the old budget held the new tail's reserve).
    use sigrelay_relay_postgres::crash::{set_hook, Act};
    use sigrelay_relay_postgres::custody::Stage;
    use std::time::{Duration, Instant};
    const LEFT: u64 = 16;
    const WAIT: Duration = Duration::from_secs(30);

    let mut h = H::new(Config::default(), 1, DAY);
    let gate = h.m.gate().clone();
    let end = h.m.xid_record().unwrap().0;
    let target = end - RESERVE - 16 - LEFT;
    let mut config = postgres::Config::new();
    config
        .host_path(&h.c.socket)
        .port(h.c.port)
        .user(&h.c.role)
        .dbname("postgres");
    let mut stores = Some([h.serving(), h.serving()]);
    let tx = h.tx.clone();
    let (done, results) = std::sync::mpsc::channel();
    let replay = Arc::new(std::sync::atomic::AtomicI64::new(-1));
    let replay_before = replay.clone();
    let g = gate.clone();
    set_hook(Some(Box::new(move |point| match point {
        "segment.before_preburn" => {
            // The pre-burn's committed iterations (labelled stand-in, as above), on a session of its own.
            let mut sql = config.connect(postgres::NoTls).unwrap();
            sql.batch_execute(&format!(
                "DO $$ BEGIN WHILE pg_snapshot_xmax(pg_current_snapshot())::text::int8 < {target} LOOP \
                 PERFORM pg_current_xact_id(); COMMIT; END LOOP; END $$"
            ))
            .unwrap();
            // The durable admissions so far, on the same short session (none may stay open across the tick).
            let rows: i64 = sql
                .query_one("SELECT count(*) FROM relay.replay", &[])
                .unwrap()
                .get(0);
            replay_before.store(rows, std::sync::atomic::Ordering::SeqCst);
            drop(sql);
            let (old, used) = (g.stats().budget, g.stats().used);
            for mut store in stores.take().unwrap() {
                let (gate, tx, done) = (g.clone(), tx.clone(), done.clone());
                std::thread::spawn(move || {
                    store.set_admission_hook(Some(Arc::new(move |st| {
                        if matches!(st, Stage::Charged { .. }) {
                            // After its permit and before its first write, until the gap changes.
                            let t = Instant::now();
                            while gate.stats().budget == old && t.elapsed() < WAIT {
                                std::thread::sleep(Duration::from_millis(1));
                            }
                        }
                        false
                    })));
                    done.send(tx.submit(&mut store, 0, 0)).unwrap();
                });
            }
            // Both permits are granted; the second admission waits on the admission lock.
            let t = Instant::now();
            while g.stats().used < used + 2 {
                assert!(t.elapsed() < WAIT, "both admissions took their permits");
                std::thread::sleep(Duration::from_millis(1));
            }
            Act::Fail
        }
        _ => Act::Go,
    })));
    let result = h.tick();
    set_hook(None);
    let responses: Vec<Result<i64, Error>> = (0..2)
        .map(|_| results.recv_timeout(WAIT).unwrap())
        .collect();
    assert!(result.is_err(), "the failed block fails the attempt");
    // The admissions' XIDs, from N itself: an admission that commits after serving was revoked still assigned its XID
    // but reports `Disconnected` (`Storage::execute`), so its result does not tell.
    let consumed = next_xid(&h) - target;
    let stats = gate.stats();
    assert_eq!(
        stats.budget,
        Some(LEFT - consumed),
        "the tail counts from an N that holds every admitted write"
    );
    assert_eq!(
        stats.used, 0,
        "no write admitted under the old budget holds a permit of the new tail"
    );
    // GR-ASTRA-03: both admissions committed, shown by what they wrote, not by their client responses. An admission can
    // commit, drop its guard and be descheduled; once maintenance revokes serving after the failed tick it reports
    // `Disconnected` (`Storage::execute` checks the permit after the call).
    assert_eq!(consumed, 2, "both admitted writes assigned one XID each");
    let rows: i64 =
        h.c.sql("postgres")
            .query_one("SELECT count(*) FROM relay.replay", &[])
            .unwrap()
            .get(0);
    assert_eq!(
        rows,
        replay.load(std::sync::atomic::Ordering::SeqCst) + 2,
        "both admissions are durable"
    );
    assert!(
        responses
            .iter()
            .all(|r| matches!(r, Ok(_) | Err(Error::Disconnected))),
        "an admission failed otherwise: {responses:?}"
    );
    let blocks = last_attempt(&h);
    assert_eq!((blocks.len(), blocks[0].index), (1, 0));
    // The next tick's sweep takes its permit from that tail; the round pre-burns the rest and completes.
    let rounds = h.m.pool_stats().rounds;
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().rounds, rounds + 1);
    assert_eq!(h.m.xid_record().unwrap().0, end + SEG);
}

#[test]
fn an_attempt_without_a_positioned_block_rebases_its_tail() {
    // GR-ASTRA-02: an attempt that ends before any positioned block has no release sample. Its tail comes from a fresh
    // N at a clean boundary, not from the attempt-start N₀ with the gap's count kept (which counted the tick's sweep
    // charge, already in N, a second time). The labelled C7b defect 1 (every block unpositioned) is only the means to
    // run such an attempt.
    use sigrelay_relay_postgres::defect::{self, Defect};
    let mut h = H::new(Config::default(), 1, DAY);
    let gate = h.m.gate().clone();
    defect::set(&[Defect::NoAlign]);
    let _ = h.tick();
    defect::set(&[]);
    let (att_end, _) = h.m.xid_record().unwrap();
    let stats = gate.stats();
    assert_eq!(
        stats.used, 0,
        "the sweep's charge is in the sampled N and not counted again"
    );
    assert_eq!(
        stats.budget,
        Some(
            (att_end - RESERVE)
                .saturating_sub(next_xid(&h))
                .saturating_sub(16)
        ),
        "the tail from the N at the end of the attempt"
    );
}

#[test]
fn exhaustion_right_before_a_later_segment_start_leaves_its_reservation_a_permit() {
    // C5B-SOL-01: a two-segment attempt (a labelled 20-class menu whose ~130 windows all expire at once); serving
    // exhausts the gap right before block 127, the second segment's start, through the supported permit path. The
    // reservation of the second segment takes no gap permit, so the attempt and its round complete.
    use sigrelay_relay_postgres::gate::MAINTENANCE_RESERVE;
    let w = super::custody::W;
    let menu: Vec<i64> = (1..=20).map(|k| k * w).collect();
    let mut h = H::new(
        Config {
            menu: menu.clone(),
            ..Config::default()
        },
        1,
        menu[0],
    );
    let gate = h.m.gate().clone();
    let mut s = h.serving();
    let refused = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = refused.clone();
    sigrelay_relay_postgres::maintenance::set_segment_start_hook(
        127,
        Some(Box::new(move || {
            gate.set_budget(gate.stats().used + 2 + MAINTENANCE_RESERVE);
            cursor_write(&mut s).unwrap();
            cursor_write(&mut s).unwrap();
            flag.store(
                cursor_write(&mut s) == Err(Error::Disconnected),
                std::sync::atomic::Ordering::SeqCst,
            );
        })),
    );
    h.set_clock(super::custody::T0 + 30 * w as u64);
    h.tick().unwrap();
    assert!(
        refused.load(std::sync::atomic::Ordering::SeqCst),
        "the hook ran and serving was refused"
    );
    let blocks = last_attempt(&h);
    assert!(
        blocks.len() > 127,
        "a second segment was entered ({} blocks)",
        blocks.len()
    );
    let b = blocks[0].target - 64;
    assert_eq!(blocks[127].target, b + SEG + 64);
    // B2-opus-02: production's budgets around the segment boundary. Block 126's release opens the gap before the
    // second segment start: (S₁ − R) − (t_126 + c_126) − 16. Block 127 (the segment start) opens an in-segment gap.
    assert!(blocks.len() > 128, "blocks after the second segment start");
    let (b126, b127) = (&blocks[126], &blocks[127]);
    assert_eq!(
        b126.budget,
        Some(b + SEG - RESERVE - (b126.target + b126.c_b) - 16),
        "the gap before the second segment start"
    );
    assert_eq!(
        b127.budget,
        Some(blocks[128].target - (b127.target + b127.c_b) - 16),
        "the first in-segment gap of the second segment"
    );
    assert_eq!(
        h.m.xid_record().unwrap().0,
        b + 2 * SEG,
        "the second segment's reservation committed"
    );
    let mut s = h.serving();
    cursor_write(&mut s).unwrap();
}

/// Binaries from the same pinned build as the test cluster.
fn pg_bin(name: &str) -> std::path::PathBuf {
    let prefix = std::process::Command::new("python3")
        .args([
            "-B",
            concat!(env!("CARGO_MANIFEST_DIR"), "/build.py"),
            "prefix",
        ])
        .output()
        .unwrap();
    assert!(
        prefix.status.success(),
        "could not resolve PostgreSQL engine"
    );
    let path = String::from_utf8(prefix.stdout).unwrap();
    std::path::Path::new(path.trim_end()).join("bin").join(name)
}

fn full_next_xid(sql: &mut postgres::Client) -> u64 {
    let n: i64 = sql
        .query_one(
            "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
            &[],
        )
        .unwrap()
        .get(0);
    n as u64
}

#[test]
fn the_burn_procedure_crosses_an_epoch_and_honours_targets_and_caps() {
    // C5B-SOL-02, on the real `CALL relay.relay_burn` path (`burn_on`/`preburn_on` run the adapter's loops): the next
    // XID is moved to 2³² − 4096 (pg_resetwal on a scratch clone). The procedure counts iterations; the adapter charges
    // the observed XID distance against the cap. Crossing the epoch skips xids 0-2, so reaching 2³² + 64 takes 4,157
    // iterations for an observed distance of 4,160.
    use sigrelay_relay_postgres::maintenance::{burn_on, preburn_on};
    let c = support::Cluster::initialized();
    c.control("stop");
    let epoch = 1u64 << 32;
    let data = c.folder.join("data");
    // The new xid's pg_xact segment (0FFF) must exist, zero-filled (32 pages).
    std::fs::write(data.join("pg_xact/0FFF"), vec![0u8; 32 * 8192]).unwrap();
    let serial = support::listener::serial();
    let status = std::process::Command::new(pg_bin("pg_resetwal"))
        .args([
            "-f",
            "-x",
            &(epoch - 4096).to_string(),
            "-u",
            &(epoch - 65_536).to_string(),
            "-D",
        ])
        .arg(&data)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    drop(serial);
    assert!(status.success(), "pg_resetwal");
    c.control("restart");
    let mut sql = c.sql("postgres");
    let n0 = full_next_xid(&mut sql);
    assert_eq!(n0, epoch - 4096);
    // An already-passed target: refused, nothing burned (in-gate); the pre-burn has nothing to do.
    assert!(burn_on(&mut sql, n0 - 1, 100).is_err());
    assert_eq!(full_next_xid(&mut sql), n0);
    assert_eq!(preburn_on(&mut sql, n0 - 1, 100).unwrap(), 0);
    // Across the epoch to a reachable post-boundary target, with the cap exactly the iteration count.
    let t = epoch + 64;
    assert_eq!(
        burn_on(&mut sql, t, 4_157).unwrap(),
        4_160,
        "observed distance charged"
    );
    assert_eq!(full_next_xid(&mut sql), t, "exact arrival");
    // An insufficient cap: stops short, refused; the burned XIDs stay consumed; then an exact finish.
    assert!(burn_on(&mut sql, t + 1_000, 999).is_err());
    assert_eq!(full_next_xid(&mut sql), t + 999);
    assert_eq!(burn_on(&mut sql, t + 1_000, 1).unwrap(), 1);
    assert_eq!(full_next_xid(&mut sql), t + 1_000);
    // The pre-burn stops at or past its target.
    assert_eq!(preburn_on(&mut sql, t + 3_000, 5_000).unwrap(), 2_000);
    assert_eq!(full_next_xid(&mut sql), t + 3_000);
}
