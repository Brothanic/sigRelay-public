#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
#[path = "support/cadence.rs"]
mod cadence;
#[path = "support/metadata.rs"]
mod metadata;
#[path = "support/pending.rs"]
mod pending;
#[path = "support/scanner.rs"]
mod scanner;
mod support;
#[path = "support/twin.rs"]
mod twin;
use sigrelay_relay_conformance::{reference::*, suite};
use sigrelay_relay_interface::{storage::*, *};
use sigrelay_relay_postgres::{
    maintenance::{Maintenance, RelayTime, TestHost},
    Device, Direction, Store,
};
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
/// META042 C4b: a second direction in the labelled test retention class (design 3.3: tests inject a short menu,
/// labelled), so expiry canonicalizations happen under the continued load (design 6.3 coverage).
const ROUTE_T: [u8; 32] = [61; 32];
const QUEUE_T: [u8; 32] = [62; 32];
const DEVICE_T: [u8; 32] = [63; 32];
/// The labelled test class: 2 s, the residual's injected item lifetime.
const TEST_CLASS_MS: i64 = 2000;
/// A maintenance call that must succeed. On failure the panic names the error kind (its variant), the first failing
/// step (a fixed label), the pool counters and the record view; no payload, identifier or SQL text (C5a r2).
fn maintained(
    m: &mut Maintenance,
    store: &mut sigrelay_relay_postgres::Store,
    what: &str,
    call: impl FnOnce(&mut Maintenance, &mut sigrelay_relay_postgres::Store) -> Result<(), Error>,
) {
    if let Err(e) = call(m, store) {
        panic!(
            "residual {what} failed: {e:?}, step {:?}, stats {:?}, record {:?}",
            m.failed_step(),
            m.pool_stats(),
            m.record_view()
        );
    }
}
fn admission(store: &mut sigrelay_relay_postgres::Store, id: u8, token: &[u8]) {
    try_admission(store, ROUTE, id, token, 1_000_000)
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
}
fn try_admission(
    store: &mut sigrelay_relay_postgres::Store,
    route: [u8; 32],
    id: u8,
    token: &[u8],
    deadline: u64,
) -> Result<(), Error> {
    let raw = suite::envelope(id);
    let mut b = raw[16..240].to_vec();
    b[148..180].copy_from_slice(&scanner::random(32));
    b[212..220].copy_from_slice(&deadline.to_be_bytes());
    b[222..224].copy_from_slice(&0x8704u16.to_be_bytes());
    b.extend(scanner::random(1120));
    b.extend(16476u32.to_be_bytes());
    let mut cipher = scanner::random(16476);
    for offset in (0..16000).step_by(128) {
        cipher[offset..offset + token.len()].copy_from_slice(token);
    }
    b.extend(cipher);
    b.extend([1; 48]); // placeholder; `sealed` writes the digest
    let raw = suite::sealed(
        object(sigrelay_wire::codec::Kind::MessageEnvelope, &b)
            .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)")),
    );
    // Not about rate limits: an unmetered ledger (sigrelay_relay_conformance::limits).
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let device = [
        (ROUTE, QUEUE, DEVICE),
        (ROUTE_T, QUEUE_T, DEVICE_T),
        LIVE,
        EXPIRE,
        LOAD,
    ]
    .into_iter()
    .find_map(|(known, _, device)| (route == known).then_some(device))
    .ok_or(Error::Rejected)?;
    let result = store.execute(Input::Submit(Admission {
        account: ACCOUNT,
        device,
        generation: 2,
        enrollment: [0; 16],
        route,
        envelope: &raw,
        quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, route),
    }))?;
    // The capacity refusal is SubmitResultCore TRY_LATER inside OK (D4-opus-01): counted as the retryable refusal.
    if result[0][24..26] == 0x9203u16.to_be_bytes() {
        return Err(Error::Disconnected);
    }
    if result[0][24..26] != 0x9201u16.to_be_bytes() {
        return Err(Error::Rejected);
    }
    Ok(())
}
/// META042 CLOCK (decision CLOCK-D3 T2(b)): a maintenance-role session whose `initialize` reads the test host; relay
/// time is the production high-water clock (no labelled test relay clock anywhere in this binary).
fn host_store(c: &support::Cluster, host: &Arc<TestHost>) -> Store {
    let mut s = Store::connect(&c.socket, c.port, "postgres", "relay_maintenance")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    s.set_test_host(host.clone());
    s
}
/// A serving session attached to `m`, reading `m`'s relay time.
fn attached(c: &support::Cluster, m: &Maintenance) -> Result<Store, Error> {
    m.connect(&c.socket, c.port, "postgres", "relay_serving")
}
type Setup = (
    Arc<support::Cluster>,
    Arc<TestHost>,
    sigrelay_relay_postgres::Store,
    Maintenance,
    cadence::Cadence,
    Vec<Vec<u8>>,
    Vec<u8>,
    usize,
);
fn setup() -> Setup {
    let c = Arc::new(support::Cluster::new());
    // META042 CLOCK: a running test host. `E` and `W` follow real time, so the engine timers (round period, permit)
    // stay real; relay time starts at the wall reading 100 and moves by wall steps, adopted at the next durable
    // change (the former injected clock started at 100 and was set directly).
    let host = TestHost::running(1_000, 100);
    let mut store = host_store(&c, &host);
    store.use_fixed_fixture_enrollment();
    store
        .initialize()
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    // C4b: the product menu plus the labelled test class; provisioning checks the attached menu.
    let mut menu = sigrelay_relay_postgres::pool::MENU.to_vec();
    menu.push(TEST_CLASS_MS);
    // C5a: a labelled short round period (30 s) and permit (10 min), so the ~16-minute run sees rounds under load,
    // across the restart and in the quiet phase (design 6.3); the product values are 30 and 45 min.
    let mut m = Maintenance::with_config(sigrelay_relay_postgres::custody::Config {
        menu,
        round_ms: 30_000,
        permit_ms: 600_000,
        ..Default::default()
    });
    m.set_test_host(host.clone());
    maintained(&mut m, &mut store, "startup", |m, s| m.startup(s));
    let direction = |route, queue| Direction {
        route,
        queue,
        sender: ACCOUNT,
        recipient: ACCOUNT,
        retention_ms: TEST_CLASS_MS as u64,
        context: [5; 32],
        item: [6; 48],
        key_id: [7; 32],
        indices: [0; 2],
        direction: 0x8300,
    };
    let device = |device| Device {
        device,
        account: ACCOUNT,
        generation: 2,
        enrolled_after: 0,
    };
    store
        .provision_all(&[
            (&direction(ROUTE, QUEUE), &device(DEVICE)),
            (&direction(ROUTE_T, QUEUE_T), &device(DEVICE_T)),
        ])
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let cadence = cadence::Cadence::new(&m);
    let toast = scanner::random(32);
    let deleted = scanner::random(32);
    let superseded = scanner::random(32);
    let endrow = scanner::random(32);
    let live = scanner::random(32);
    let mut serving = attached(&c, &m).unwrap_or_else(|_| panic!("serving attach failed"));
    admission(&mut serving, 1, &toast);
    drop(serving);
    let mut sql = c.sql("postgres");
    // Actual relay replay schema, with neighboring live rows on the same page.
    sql.execute(
        "INSERT INTO relay.replay VALUES($1,$2,1,1,100000,2100)",
        &[&&ROUTE[..], &deleted],
    )
    .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    sql.execute(
        "UPDATE relay.directions SET context=$1,key_id=$2",
        &[&superseded, &endrow],
    )
    .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    sql.batch_execute("UPDATE relay.directions SET retention=86400000 WHERE route <> decode(repeat('3d',32),'hex')")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    // Restore currency for live continued admissions; these replacements end now.
    sql.batch_execute("CHECKPOINT")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let counter_bytes = scanner::random(8);
    let old_counter = i64::from_le_bytes(
        counter_bytes
            .try_into()
            .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)")),
    ) & i64::MAX;
    let cursor_bytes = scanner::random(8);
    let old_cursor = i64::from_le_bytes(
        cursor_bytes
            .try_into()
            .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)")),
    ) & i64::MAX;
    sql.execute("UPDATE relay.directions SET seq=$1", &[&old_counter])
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    sql.execute(
        "UPDATE relay.entitlements SET cursor_seq=$1",
        &[&old_cursor],
    )
    .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    // Removal must erase I2/I10 without changing the independent I6 lifetimes.
    let removed_device: [u8; 32] = scanner::random(32)
        .try_into()
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    store
        .enroll(
            QUEUE,
            &sigrelay_relay_postgres::Device {
                device: removed_device,
                account: ACCOUNT,
                generation: 2,
                enrolled_after: old_counter.try_into().unwrap(),
            },
        )
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    sql.batch_execute("CHECKPOINT")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let mut tokens = vec![
        toast,
        deleted,
        superseded,
        endrow,
        old_counter.to_le_bytes().to_vec(),
        old_cursor.to_le_bytes().to_vec(),
        removed_device.to_vec(),
    ];
    let before = scanner::scan(&c.folder, &tokens);
    assert!(
        before.iter().all(|n| *n > 0),
        "positive scanner coverage missing"
    );
    store
        .device_removed(removed_device)
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let remains: bool = sql.query_one("SELECT EXISTS(SELECT 1 FROM relay.devices WHERE device=$1) OR EXISTS(SELECT 1 FROM relay.entitlements WHERE device=$1)", &[&&removed_device[..]])
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)" )).get(0);
    assert!(!remains, "removed device metadata remains logically live");
    tokens.push(scanner::random(32)); // final canary: in-flight crash WAL
    (c, host, store, m, cadence, tokens, live, before.len())
}
fn spill(
    c: &support::Cluster,
    store: &mut sigrelay_relay_postgres::Store,
    m: &Maintenance,
    tokens: &[Vec<u8>],
    live: &[u8],
    start: Instant,
) -> i64 {
    let mut sql = c.sql("postgres");
    // Force actual sort spill using retained real-schema envelope rows.
    for id in 2..=200 {
        admission(store, id, &live);
    }
    // C4b: they sit in the 1-day window's slot of relay time 100; the first canary's admission (test class) is in
    // its own slot. The sort covers both, as it covered the whole custody table before.
    let slot = |r| {
        m.active_slot(r, 100)
            .unwrap_or_else(|| panic!("residual operation failed (details suppressed)"))
    };
    let (live_slot, canary_slot) = (slot(86_400_000), slot(TEST_CLASS_MS));
    let mut spill = c.sql("postgres");
    spill.batch_execute(&format!("BEGIN; DECLARE spilled SCROLL CURSOR FOR SELECT chunk,encode(chunk,'hex') AS expanded FROM (SELECT chunk FROM relay.custody_s{live_slot} UNION ALL SELECT chunk FROM relay.custody_s{canary_slot}) u ORDER BY expanded; FETCH 1 FROM spilled")).unwrap_or_else(|_|panic!("residual operation failed (details suppressed)"));
    let temp: i64 = sql
        .query_one("SELECT count(*) FROM pg_ls_tmpdir()", &[])
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"))
        .get(0);
    assert!(temp > 0, "temp spill not exercised");
    let temp_files = sql
        .query("SELECT name FROM pg_ls_tmpdir()", &[])
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let patterns = scanner::patterns(&tokens[0]);
    assert!(
        temp_files.iter().any(|r| {
            let name: String = r.get(0);
            let bytes = std::fs::read(c.folder.join("data/base/pgsql_tmp").join(name))
                .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
            patterns
                .iter()
                .any(|p| memchr::memmem::find(&bytes, p).is_some())
        }),
        "spill canary not detected"
    );
    println!(
        "u6_event spill_positive elapsed_ms={} spill_files={}",
        start.elapsed().as_millis(),
        temp
    );

    spill
        .batch_execute("COMMIT")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    drop(spill);
    temp
}
#[test]
#[ignore = "mandatory Long V2-META-043 real-time residual gate"]
fn real_schema_residual_with_load_crash_spill_and_shutdown_statistics() {
    let (c, host, mut store, mut m, mut cadence, tokens, live, positive) = setup();
    let mut sql = c.sql("postgres");
    let start = Instant::now();
    println!(
        "u6_event t_end_conservative elapsed_ms=0 positive_canaries={}",
        positive
    );
    sql.execute(
        "UPDATE relay.directions SET context=$1,key_id=$2",
        &[&&[5u8; 32][..], &&[7u8; 32][..]],
    )
    .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    sql.batch_execute(
        "UPDATE relay.directions SET seq=1; UPDATE relay.entitlements SET cursor_seq=0",
    )
    .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let temp = spill(&c, &mut store, &m, &tokens, &live, start);
    // Load begins before deletion and is still active when PostgreSQL stops.
    let precrash = Load::start(&c, &m, &live);
    std::thread::sleep(Duration::from_secs(1));
    // Shortened item lifetimes, engine timers unchanged: a 10-minute wall step (META042 CLOCK: relay time adopts it at
    // the next durable change, this tick's final transaction, so the deletion runs at the next round).
    host.step_wall(host.wall() + 600_000);
    // Deadline drop and replay deletion occur on the normal production tick.
    // C4a r7 (Strict policy): no other role's session may be idle in the database during a maintenance block, so
    // the superuser inspection session is closed across the tick and reopened after it.
    drop(sql);
    maintained(&mut m, &mut store, "tick", |m, s| m.tick(s));
    let mut sql = c.sql("postgres");
    println!(
        "u6_event deletion_and_supersession elapsed_ms={}",
        start.elapsed().as_millis()
    );
    // All setup and unrelated cleanup precede the bounded in-flight transaction.
    drop(store);
    let mut pending = c.sql("postgres");
    let pending_started = Instant::now();
    pending
        .batch_execute("BEGIN")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    pending
        .execute(
            "INSERT INTO relay.replay VALUES($1,$2,1,1,1,1)",
            &[&&ROUTE[..], &tokens[tokens.len() - 1]],
        )
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let pending_id = pending::id(&mut pending);
    // Force WAL to disk without CHECKPOINT; crash recovery must replay it.
    sql.batch_execute("SELECT pg_switch_wal()")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let canary_wal = metadata::position(&mut sql);
    // Only the pending WAL canary is asserted here; final absence scans cover all tokens.
    assert!(
        pending::scan(
            &mut pending,
            &pending_id,
            &c.folder,
            std::slice::from_ref(&tokens[tokens.len() - 1]),
        )[0] > 0,
        "in-flight WAL positive missing"
    );
    drop(sql);
    pending::assert_same(&mut pending, &pending_id);
    let last_probe = Instant::now();
    assert!(!precrash.child.is_finished(), "load stopped before crash");
    c.control("stop");
    assert!(
        last_probe.elapsed() < Duration::from_secs(30),
        "qualified idle transaction lifetime exceeded"
    );
    let pending_ms = pending_started.elapsed().as_millis();
    assert!(
        pending_ms < 60_000,
        "qualified transaction lifetime exceeded"
    );
    println!(
        "u6_event pending_transaction elapsed_ms={} qualified_limit_ms=60000 margin_ms={}",
        pending_ms,
        60_000i128 - pending_ms as i128
    );
    let crash_writes = precrash.stop();
    assert!(crash_writes > 10, "pre-crash load unexercised");
    drop(pending);
    println!(
        "u6_event crash_load writes={} active_at_stop=true transaction_open=true",
        crash_writes
    );

    c.control("restart");
    println!(
        "u6_event crash_restart elapsed_ms={}",
        start.elapsed().as_millis()
    );
    let mut store = host_store(&c, &host);
    // Recovery must detect orphans before re-opening the serving permit.
    maintained(&mut m, &mut store, "startup", |m, s| m.startup(s));
    cadence.check(&m);
    let expiries_at_restart = cadence.expiries;
    let moves_at_restart = cadence.moves;
    let mut rounds_at_quiet = None;
    let continued = Load::start(&c, &m, &live);
    let mut last_tick = Instant::now();
    let mut quiet = false;
    let mut load = Some(continued);
    let mut writes = 0;
    // Preserve original t_end (960 s): rounds under the continued load, then in the quiet phase (design 6.3).
    while start.elapsed() < Duration::from_secs(960) {
        if start.elapsed() >= Duration::from_secs(600) && !quiet {
            assert!(
                !load
                    .as_ref()
                    .unwrap_or_else(|| panic!("load missing"))
                    .child
                    .is_finished(),
                "continued load stopped before quiet phase"
            );
            writes = load.take().unwrap_or_else(|| panic!("load missing")).stop();
            quiet = true;
            assert!(
                cadence.expiries > expiries_at_restart,
                "expiry canonicalization under continued load unexercised"
            );
            assert!(
                cadence.moves > moves_at_restart,
                "frontier move under continued load unexercised"
            );
            rounds_at_quiet = Some(cadence.rounds);
            println!(
                "u6_event quiet elapsed_ms={} load_writes={}",
                start.elapsed().as_millis(),
                writes
            );
        }
        if last_tick.elapsed() >= Duration::from_secs(60) {
            // C4b: relay time moves 10 minutes per tick, so the continued load's test-class windows end and are
            // canonicalized, and its frontier windows are moved, while the load runs (6.3). META042 CLOCK: a labelled
            // wall step, adopted by this tick's final transaction (one round later than the former injected clock).
            host.step_wall(host.wall() + 600_000);
            maintained(&mut m, &mut store, "tick", |m, s| m.tick(s));
            cadence.check(&m);
            last_tick = Instant::now();
            println!(
                "u6_event maintenance elapsed_ms={}",
                start.elapsed().as_millis()
            );
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    assert!(cadence.rebuilds > 0, "round rebuild cycle unexercised");
    assert!(
        cadence.rounds > rounds_at_quiet.unwrap_or(u64::MAX),
        "final transaction in the quiet phase unexercised"
    );
    assert!(
        cadence.layout_checks > 0,
        "per-round raw L check unexercised"
    );
    assert!(writes > 100, "continued load not exercised");
    maintained(&mut m, &mut store, "tick", |m, s| m.tick(s));
    finish(&c, store, &tokens, canary_wal, start, temp, writes);
}
fn finish(
    c: &support::Cluster,
    mut store: sigrelay_relay_postgres::Store,
    tokens: &[Vec<u8>],
    canary_wal: i64,
    start: Instant,
    temp: i64,
    writes: i64,
) {
    store
        .assert_schema()
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    let mut sql = c.sql("postgres");
    sql.batch_execute("ANALYZE; CHECKPOINT")
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    store
        .assert_schema()
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    // V2-META-042: all WAL that could hold these transactions' commit metadata
    // is gone by this scan (< R_res); track_commit_timestamp is asserted off.
    let oldest_wal = metadata::oldest(&mut sql);
    assert!(oldest_wal > canary_wal, "canary transaction WAL remains");
    println!(
        "u6_event transaction_metadata wal_retired=true elapsed_ms={}",
        start.elapsed().as_millis()
    );
    let live_rows = support::custody_rows(&mut sql, "part=0");
    assert!(live_rows >= 199);
    let compressed = support::custody_rows(&mut sql, "pg_column_compression(chunk) IS NOT NULL");
    assert!(compressed == 0, "unsupported compression");
    println!(
        "u6_event scan_start elapsed_ms={}",
        start.elapsed().as_millis()
    );
    let hits = scanner::scan(&c.folder, &tokens);
    println!(
        "u6_event scan_end elapsed_ms={} total_hits={}",
        start.elapsed().as_millis(),
        hits.iter().sum::<usize>()
    );
    assert!(hits.iter().all(|n| *n == 0), "residual canary remains");
    drop(sql);
    drop(store);
    // Clean stop writes pg_stat/pgstat.stat, which must also be scanned.
    let status = std::process::Command::new("python3")
        .args([concat!(env!("CARGO_MANIFEST_DIR"), "/cluster.py"), "stop"])
        .arg(&c.folder)
        .status()
        .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
    assert!(status.success());
    assert!(
        c.folder.join("data/pg_stat/pgstat.stat").is_file(),
        "shutdown statistics missing"
    );
    println!(
        "u6_event scan_start elapsed_ms={}",
        start.elapsed().as_millis()
    );
    let hits = scanner::scan(&c.folder, &tokens);
    println!(
        "u6_event scan_end elapsed_ms={} total_hits={}",
        start.elapsed().as_millis(),
        hits.iter().sum::<usize>()
    );
    assert!(hits.iter().all(|n| *n == 0), "shutdown residual remains");
    assert!(
        start.elapsed() < Duration::from_secs(3600),
        "original residual allowance exceeded"
    );
    c.control("restart"); // Drop owns final stop and refused receipt.
    println!("residual: elapsed_s={} positive={} final=0 spill_files={} load_writes={} live_rows={} crash_after_delete=true rebuild_crash_excluded=true",start.elapsed().as_secs(),tokens.len(),temp,writes,live_rows);
}

struct Load {
    active: Arc<AtomicBool>,
    child: std::thread::JoinHandle<i64>,
}
impl Load {
    fn start(c: &Arc<support::Cluster>, m: &Maintenance, live: &[u8]) -> Self {
        let active = Arc::new(AtomicBool::new(true));
        let flag = active.clone();
        let mut submitter = attached(c, m)
            .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
        // C5a r2: the churn on the mutable table goes through the serving gate (a gated cursor update on its own
        // attached store). The former ungated raw `relay_serving` UPDATE assigned XIDs inside exclusive blocks, so a
        // canonicalization's Tv saw a foreign XID and correctly refused (its exact one-lock-XID check), and it could
        // write the mutable table between two rebuild phases, which no supported session can.
        let mut cursor = attached(c, m)
            .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"));
        let live = live.to_vec();
        let now = m.relay_time_reader();
        let child = std::thread::spawn(move || {
            let principal = Principal {
                account: ACCOUNT,
                device: DEVICE,
                generation: 2,
                enrollment: [0; 16],
            };
            let (mut n, mut writes) = (0i64, 0i64);
            while flag.load(Ordering::SeqCst) {
                // A retryable refusal while a block holds the gate (or serving is closed) is expected: retry.
                if cursor
                    .execute(Input::Cursor {
                        principal,
                        queue: QUEUE,
                        seq: 0,
                        ordinal: 0,
                    })
                    .is_ok()
                {
                    writes += 1;
                }
                // C4b: every other admission is in the labelled test class, whose windows end under the load.
                let route = if n % 80 == 0 { ROUTE } else { ROUTE_T };
                // META042 CLOCK: the send deadline from relay time as serving reads it (0, refused, while unreadable).
                let deadline = now.read().map(|t| t as u64 + 600_000).unwrap_or(0);
                if n % 40 == 0 && try_admission(&mut submitter, route, 250, &live, deadline).is_ok()
                {
                    writes += 1;
                }
                n += 1;
                std::thread::sleep(Duration::from_millis(25));
            }
            writes
        });
        Self { active, child }
    }
    fn stop(self) -> i64 {
        self.active.store(false, Ordering::SeqCst);
        self.child
            .join()
            .unwrap_or_else(|_| panic!("residual operation failed (details suppressed)"))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// META042 C5b: the production twin obligation (catalog design 5.2, 5.4, 6.3), activated with XID alignment.

const TWIN_W: u64 = 600_000;
/// The labelled 20-minute test class (P0's class 0): its windows end under the run's traffic.
const TWIN_CLASS_MS: i64 = 1_200_000;
const TWIN_T0: u64 = 1_000 * TWIN_W;
const TWIN_ROUNDS: u64 = 24;
/// Rounds after which B receives canaries; the injected failure round; the control round.
const TWIN_EVENTS: [u64; 5] = [0, 2, 6, 10, 14];
const TWIN_FAIL: u64 = 5;
const TWIN_CONTROL: u64 = 7;
/// META042 C7b: rounds whose first move block is followed by a post-block snapshot of both twins.
const TWIN_POST_EVERY: u64 = 4;
const LIVE: ([u8; 32], [u8; 32], [u8; 32]) = ([71; 32], [72; 32], [73; 32]);
const EXPIRE: ([u8; 32], [u8; 32], [u8; 32]) = ([74; 32], [75; 32], [76; 32]);
const LOAD: ([u8; 32], [u8; 32], [u8; 32]) = ([77; 32], [78; 32], [79; 32]);
const EXTRA: [u8; 32] = [80; 32];

/// META042 C7b: the post-block snapshots of one twin-run round (every `TWIN_POST_EVERY`th): both twins copy pg_class
/// right after the round's first move block, under the next block's exclusive hold, and the pair is judged.
struct PostBlocks {
    dir: Option<std::path::PathBuf>,
    taken: std::cell::RefCell<Vec<Option<twin::PostBlock>>>,
}

impl PostBlocks {
    fn arm(k: u64, run: &twin::Run) -> PostBlocks {
        PostBlocks {
            dir: k
                .is_multiple_of(TWIN_POST_EVERY)
                .then(|| run.root.join(format!("post-block-{k}"))),
            taken: std::cell::RefCell::new(Vec::new()),
        }
    }
    /// Run one twin's tick with the snapshot hook armed (if this is a snapshot round).
    fn tick<R>(&self, c: &support::Cluster, side: &str, tick: impl FnOnce() -> R) -> R {
        let slot = self
            .dir
            .as_ref()
            .map(|d| twin::arm_post_block(twin::Endpoint::of(c), d.join(side), "move.after_T1"));
        let r = tick();
        sigrelay_relay_postgres::crash::set_hook(None);
        if let Some(slot) = slot {
            self.taken.borrow_mut().push(slot.borrow_mut().take());
        }
        r
    }
    /// Judge the pair (both must have been taken, or neither: a round without a move block). Returns 1 if judged.
    fn judge(self, k: u64, run: &mut twin::Run) -> u64 {
        let mut taken = self.taken.into_inner();
        if taken.is_empty() {
            return 0;
        }
        match (taken.remove(0), taken.remove(0)) {
            (Some(x), Some(y)) => {
                assert!(
                    run.post_block(&format!("post-block-{k}"), &x, &y, None),
                    "post-block snapshot refused at round {k}"
                );
                1
            }
            (None, None) => {
                println!("u6_event twin_post_block round={k} no_move_block");
                0
            }
            _ => panic!("post-block snapshot taken in one twin only (round {k})"),
        }
    }
}

/// META042 CLOCK: a serving session attached to a twin's maintenance, on its production relay time.
fn twin_attach(c: &support::Cluster, m: &Maintenance) -> Result<Store, Error> {
    m.connect(&c.socket, c.port, "postgres", "relay_serving")
}

/// The positions a twin's blocks ran at: (index, target, c_b) per block, in order (P0's `trace_equal`).
fn twin_trace(m: &Maintenance) -> Vec<(u64, u64, u64)> {
    m.block_timings()
        .iter()
        .map(|t| (t.index, t.target, t.c_b))
        .collect()
}

/// B's continuous load: multi-part admissions, fetches and cursor writes through gated stores; a fresh attached store
/// arrives every round (reconnects, new prepared statements).
struct TwinLoad {
    active: Arc<AtomicBool>,
    child: std::thread::JoinHandle<(u64, u64, u64)>,
}

impl TwinLoad {
    fn start(
        first: sigrelay_relay_postgres::Store,
        fresh: std::sync::mpsc::Receiver<sigrelay_relay_postgres::Store>,
        clock: RelayTime,
    ) -> Self {
        let active = Arc::new(AtomicBool::new(true));
        let flag = active.clone();
        let child = std::thread::spawn(move || {
            let mut store = first;
            let (mut ok, mut refused, mut other) = (0u64, 0u64, 0u64);
            let mut n = 0u64;
            let mut last = 0u64;
            let principal = Principal {
                account: ACCOUNT,
                device: LOAD.2,
                generation: 2,
                enrollment: [0; 16],
            };
            let mut count = |r: Result<(), Error>| match r {
                Ok(()) => ok += 1,
                Err(Error::Disconnected) => refused += 1,
                Err(_) => other += 1,
            };
            while flag.load(Ordering::SeqCst) {
                if let Ok(s) = fresh.try_recv() {
                    store = s;
                }
                let deadline = clock.read().map(|t| t as u64 + 600_000).unwrap_or(0);
                count(try_admission(
                    &mut store,
                    LOAD.0,
                    (n % 200 + 1) as u8,
                    &scanner::random(16),
                    deadline,
                ));
                if n % 3 == 0 {
                    let read = store.execute(Input::Fetch(Read {
                        principal,
                        queue: LOAD.1,
                        after: 0,
                        limit: 16,
                    }));
                    if let Ok(out) = &read {
                        if let Some(entry) = out
                            .get(out.len().saturating_sub(2))
                            .filter(|_| out.len() > 1)
                        {
                            last = u64::from_be_bytes(entry[24..32].try_into().unwrap_or([0; 8]));
                        }
                    }
                    count(read.map(|_| ()));
                }
                if n % 5 == 0 {
                    count(
                        store
                            .execute(Input::Cursor {
                                principal,
                                queue: LOAD.1,
                                seq: last,
                                ordinal: 0,
                            })
                            .map(|_| ()),
                    );
                }
                n += 1;
                std::thread::sleep(Duration::from_millis(40));
            }
            drop(count);
            (ok, refused, other)
        });
        TwinLoad { active, child }
    }
    fn stop(self) -> (u64, u64, u64) {
        self.active.store(false, Ordering::SeqCst);
        self.child
            .join()
            .unwrap_or_else(|_| panic!("twin load panicked"))
    }
}

/// An aborted admission's row (a dead tuple with the canary) in the ACTIVE slot of `retention` at `t`: a superuser
/// transaction between ticks that inserts and rolls back (B only; one XID in B's gap).
fn twin_abort(c: &support::Cluster, slot: u32, marker: &[u8]) {
    let mut sql = c.sql("postgres");
    let mut chunk = scanner::random(64);
    chunk.extend_from_slice(marker);
    chunk.extend(scanner::random(64));
    sql.batch_execute("BEGIN").unwrap();
    sql.execute(
        &format!("INSERT INTO relay.custody_s{slot} VALUES (9000000, 0, 0, 0, 0, 1, $1::bytea, $2::bytea)"),
        &[&&LOAD.1[..], &chunk],
    )
    .unwrap();
    sql.batch_execute("ROLLBACK").unwrap();
}

/// B's canaries after round `k` at relay time `now`: a live admission (30-day class, the positive control), an
/// expiry admission (the 20-minute class) and an aborted admission's dead row in the 1-day class's current slot.
fn twin_inject(k: u64, now: u64, b: &support::Cluster, mb: &Maintenance, run: &mut twin::Run) {
    let t = now as i64;
    let mut serving = twin_attach(b, mb).unwrap_or_else(|_| panic!("twin canary attach failed"));
    for (group, kind, route, retention) in [
        ("live", "admission", LIVE.0, 30 * 86_400_000i64),
        ("expired", "expiry", EXPIRE.0, TWIN_CLASS_MS),
    ] {
        let marker = scanner::random(24);
        try_admission(
            &mut serving,
            route,
            201 + (k % 50) as u8,
            &marker,
            now + 600_000,
        )
        .unwrap_or_else(|_| panic!("twin canary admission failed"));
        // Expiry is the end of the admission's window; every deadline is the event plus R_res.
        let at = if kind == "expiry" {
            ((t + retention) / TWIN_W as i64 + 1) * TWIN_W as i64
        } else {
            t
        };
        run.canaries.push(twin::Canary {
            label: format!("{group}-{k}"),
            group,
            marker,
            kind,
            at,
            residual: sigrelay_relay_postgres::round::clock::R_RES_MS,
        });
    }
    drop(serving);
    let slot = mb
        .active_slot(86_400_000, t)
        .unwrap_or_else(|| panic!("no ACTIVE slot for the abort canary"));
    let marker = scanner::random(24);
    twin_abort(b, slot, &marker);
    run.canaries.push(twin::Canary {
        label: format!("aborted-{k}"),
        group: "aborted",
        marker,
        kind: "abort",
        at: t,
        residual: sigrelay_relay_postgres::round::clock::R_RES_MS,
    });
}

#[test]
#[ignore = "mandatory Long META042 twin catalog oracle (design 5.2, 5.4; activated by C5b)"]
fn twin_catalog_oracle_at_production_cadence() {
    use sigrelay_relay_postgres::maintenance::Inject;
    let start = Instant::now();
    // One bootstrap cloned into twins: two copy-on-write clones of the verified template (design 5.2).
    let a = support::Cluster::initialized();
    let b = support::Cluster::initialized();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let root = std::path::PathBuf::from(
        std::env::var("SIGRELAY_TWIN_OUT")
            .unwrap_or_else(|_| concat!(env!("CARGO_TARGET_TMPDIR"), "/meta042-twin").to_owned()),
    )
    .join(stamp.to_string());
    let mut run = twin::Run::new(root.clone());
    run.bootstrap_facts(&a);
    // META042 CLOCK (decision CLOCK-D3 T2(b)): both twins read one test host that advances only on request; relay
    // time moves one window per round by `E` (time passing), so both twins' relay time equals the model `clock`
    // exactly at every cut. The 31-day retire-all step is a suspend: `E` and `W` advance together.
    let clock = Arc::new(AtomicU64::new(TWIN_T0));
    let host = TestHost::new(1_000, TWIN_T0 as i64);
    let mut menu = sigrelay_relay_postgres::pool::MENU.to_vec();
    menu.push(TWIN_CLASS_MS);
    // Production cadence with injected short lifetimes: every tick is a round (labelled period 0), relay time moves one
    // window per round, the product permit horizon; identical configuration in both twins.
    let config = || sigrelay_relay_postgres::custody::Config {
        menu: menu.clone(),
        round_ms: 0,
        ..Default::default()
    };
    let (mut ma, mut mb) = (
        Maintenance::with_config(config()),
        Maintenance::with_config(config()),
    );
    let connect = |c: &support::Cluster| {
        Store::connect(&c.socket, c.port, "postgres", "relay_maintenance")
            .unwrap_or_else(|_| panic!("twin connect failed"))
    };
    let (mut sa, mut sb) = (connect(&a), connect(&b));
    ma.set_test_host(host.clone());
    mb.set_test_host(host.clone());
    ma.startup(&mut sa)
        .unwrap_or_else(|_| panic!("twin A startup failed"));
    mb.startup(&mut sb)
        .unwrap_or_else(|_| panic!("twin B startup failed"));
    assert_eq!(
        twin_trace(&ma),
        twin_trace(&mb),
        "startup positions diverged"
    );
    let direction = |(route, queue, _): ([u8; 32], [u8; 32], [u8; 32]), retention: i64| Direction {
        route,
        queue,
        sender: ACCOUNT,
        recipient: ACCOUNT,
        retention_ms: retention as u64,
        context: [5; 32],
        item: [6; 48],
        key_id: [7; 32],
        indices: [0; 2],
        direction: 0x8300,
    };
    let device = |device| Device {
        device,
        account: ACCOUNT,
        generation: 2,
        enrolled_after: 0,
    };
    // Relay data in B only (A receives no traffic at all).
    sb.use_fixed_fixture_enrollment();
    sb.provision_all(&[
        (&direction(LIVE, 30 * 86_400_000), &device(LIVE.2)),
        (&direction(EXPIRE, TWIN_CLASS_MS), &device(EXPIRE.2)),
        (&direction(LOAD, 86_400_000), &device(LOAD.2)),
    ])
    .unwrap_or_else(|_| panic!("twin provisioning failed"));
    sb.enroll(LOAD.1, &device(EXTRA))
        .unwrap_or_else(|_| panic!("twin enrolment failed"));
    let (fresh, inbox) = std::sync::mpsc::channel();
    let first = twin_attach(&b, &mb).unwrap_or_else(|_| panic!("twin serving attach failed"));
    let load = TwinLoad::start(first, inbox, mb.relay_time_reader());
    let relay = |m: &Maintenance| {
        m.relay_time()
            .unwrap_or_else(|_| panic!("relay time unreadable"))
    };
    assert_eq!((relay(&ma), relay(&mb)), (TWIN_T0 as i64, TWIN_T0 as i64));
    twin_inject(0, TWIN_T0, &b, &mb, &mut run);
    let mut moves = 0u64;
    let mut expiries = 0u64;
    let mut post_blocks = 0u64;
    for k in 1..=TWIN_ROUNDS {
        let now = clock.fetch_add(TWIN_W, Ordering::SeqCst) + TWIN_W;
        host.advance(TWIN_W as i64);
        if k == TWIN_FAIL {
            // An identical injected failure in both twins (a permitted determinant): a move fails after its T1.
            ma.inject(Some(Inject::AfterMove));
            mb.inject(Some(Inject::AfterMove));
        }
        // META042 C7b: the post-block snapshot mode, bound in the twin run (design 5.2 item 3).
        let post = PostBlocks::arm(k, &run);
        let ra = post.tick(&a, "a", || ma.tick(&mut sa));
        let rb = post.tick(&b, "b", || mb.tick(&mut sb));
        if ra.is_ok() != rb.is_ok() {
            // Diagnostics only: the first block whose (index, target, c_b) differs, and both twins' counters.
            let (ta, tb) = (ma.block_timings(), mb.block_timings());
            let first = ta
                .iter()
                .zip(tb.iter())
                .position(|(x, y)| (x.index, x.target, x.c_b) != (y.index, y.target, y.c_b));
            println!(
                "u6_event twin_divergence_trace first={first:?} a={:?} b={:?}",
                first.and_then(|i| ta.get(i)),
                first.and_then(|i| tb.get(i))
            );
            println!(
                "u6_event twin_divergence round={k} a={ra:?} b={rb:?} stats_a={:?} stats_b={:?} gate_b={:?} last_a={:?} last_b={:?}",
                ma.pool_stats(),
                mb.pool_stats(),
                mb.gate().stats(),
                ma.block_timings().last(),
                mb.block_timings().last()
            );
        }
        assert_eq!(
            ra.is_ok(),
            rb.is_ok(),
            "the twins' rounds diverged at round {k}"
        );
        assert_eq!(ra.is_ok(), k != TWIN_FAIL, "round {k} outcome");
        assert_eq!(
            twin_trace(&ma),
            twin_trace(&mb),
            "positions diverged at round {k}"
        );
        assert_eq!(ma.pool_stats().xid_failures, 0);
        assert_eq!(
            (relay(&ma), relay(&mb)),
            (now as i64, now as i64),
            "relay time left the model at round {k}"
        );
        post_blocks += post.judge(k, &mut run);
        moves = mb.pool_stats().moves;
        expiries = mb.pool_stats().expired;
        if mb.healthy() {
            if let Ok(s) = twin_attach(&b, &mb) {
                let _ = fresh.send(s);
            }
        }
        if k == TWIN_CONTROL {
            sb.device_removed(EXTRA)
                .unwrap_or_else(|_| panic!("twin control failed"));
        }
        if TWIN_EVENTS.contains(&k) {
            twin_inject(k, now, &b, &mb, &mut run);
        }
        let label = if k == TWIN_FAIL {
            format!("failed-round-{k}")
        } else {
            format!("round-{k}")
        };
        // C7b (SOL-09, ASTRA-04): B's nextXid may lead A's by the permits used in the current gap, read with B's
        // checkpoint while serving is drained, plus the harness transactions outside the gate this round (the abort
        // canary; the control).
        let harness = u64::from(TWIN_EVENTS.contains(&k)) + u64::from(k == TWIN_CONTROL);
        let gate = mb.gate().clone();
        run.sample(
            &label,
            now as i64,
            &a,
            &b,
            &move |checkpoint: &mut dyn FnMut()| twin::observed_gap(&gate, harness, checkpoint),
            false,
        );
    }
    let (ok, refused, other) = load.stop();
    println!(
        "u6_event twin_load ok={ok} refused={refused} other={other} moves={moves} expiries={expiries}"
    );
    assert!(ok > 500, "B's load was not exercised");
    assert!(
        moves > 0 && expiries > 0,
        "moves and expiries under load unexercised"
    );
    assert!(post_blocks > 0, "no post-block snapshot was taken");
    // Retire-all: every window ends; full equality with only pd_lsn/pd_checksum masked, no field masks, nextXid equal.
    let now =
        clock.fetch_add(31 * 86_400_000 + TWIN_W, Ordering::SeqCst) + 31 * 86_400_000 + TWIN_W;
    host.advance((31 * 86_400_000 + TWIN_W) as i64);
    let (ra, rb) = (ma.tick(&mut sa), mb.tick(&mut sb));
    assert!(ra.is_ok() && rb.is_ok(), "retire-all rounds failed");
    assert_eq!((relay(&ma), relay(&mb)), (now as i64, now as i64));
    assert_eq!(
        twin_trace(&ma),
        twin_trace(&mb),
        "retire-all positions diverged"
    );
    run.sample(
        "retire-all",
        now as i64,
        &a,
        &b,
        &|checkpoint: &mut dyn FnMut()| {
            checkpoint();
            None
        },
        true,
    );
    run.finish();
    println!(
        "twin: elapsed_s={} rounds={} samples={} post_blocks={post_blocks} canaries={} positioned_a={} positioned_b={} out={}",
        start.elapsed().as_secs(),
        TWIN_ROUNDS,
        run.samples.len(),
        run.canaries.len(),
        ma.pool_stats().positioned,
        mb.pool_stats().positioned,
        root.display()
    );
}
