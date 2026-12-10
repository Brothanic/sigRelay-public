//! Concurrent production-path fetches with stale bounds left by real aborted admissions.
use crate::{diagnostics, fixture::*, percentile, physical, support, timing};
use sigrelay_relay_interface::{storage::*, Error};
use sigrelay_relay_postgres::{
    crash::{self, Act},
    custody::Stage,
    maintenance::{Maintenance, RelayTime, TestHost},
    observations::{self, Event},
    round::xid,
    Store,
};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Condvar, Mutex,
};
use std::time::{Duration, Instant};

fn route(q: u8) -> [u8; 32] {
    let mut id = [1; 32];
    id[0] = q;
    id
}
fn queue(q: u8) -> [u8; 32] {
    let mut id = [2; 32];
    id[0] = q;
    id
}
fn send(s: &mut Store, q: u8, id: u32, now: u64) -> Result<Vec<Vec<u8>>, Error> {
    // Not about rate limits: an unmetered ledger (sigrelay_relay_conformance::limits).
    let limits = sigrelay_relay_conformance::limits::unmetered();
    s.execute(Input::Submit(Admission {
        account: ACCOUNT,
        device: read(queue(q)).principal.device,
        generation: 2,
        enrollment: [0; 16],
        route: route(q),
        envelope: &envelope(id, now),
        quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, route(q)),
    }))
}
fn admitted(phase: &str, reply: Result<Vec<Vec<u8>>, Error>) {
    let reply = diagnostics::relay(phase, reply);
    if reply.first().and_then(|frame| frame.get(24..26)) != Some(&0x9201u16.to_be_bytes()) {
        eprintln!("C9 refusal phase={phase} block_index=none error=admission_not_accepted");
        panic!("admission must be accepted");
    }
}

fn horizon(c: &support::Cluster, m: &Maintenance) -> (u64, u64) {
    use sigrelay_relay_postgres::round::horizon;
    let mut sql = c.sql("postgres");
    let rows = diagnostics::sql("xid_horizon", sql.query(
        "SELECT relfrozenxid::text::int8 FROM pg_class WHERE relkind IN ('r','t','m') UNION ALL SELECT datfrozenxid::text::int8 FROM pg_database", &[],
    ));
    let n: i64 = diagnostics::sql(
        "xid_horizon",
        sql.query_one(
            "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
            &[],
        ),
    )
    .get(0);
    let oldest = rows
        .iter()
        .map(|r| {
            horizon::project(r.get::<_, i64>(0) as u64, n as u64)
                .expect("XID horizon projection failed")
        })
        .min()
        .expect("engine reported no XID horizons");
    let (end, cov) = m.xid_record().unwrap();
    let age = end.saturating_sub(oldest);
    let span = end.saturating_sub(cov);
    println!(
        "C9 horizon age_margin_xids={} span_margin_xids={}",
        i128::from(xid::A_STOP) - i128::from(age),
        i128::from(xid::SPAN_MAX) - i128::from(span)
    );
    assert!(
        age < xid::A_STOP && span <= xid::SPAN_MAX,
        "age/span limits"
    );
    (oldest, cov)
}

fn tick(c: &support::Cluster, m: &mut Maintenance, owner: &mut Store, phase: &str) {
    let attempts = m.pool_stats().attempts;
    let before = Wal::read(c);
    observations::start(512);
    let result = m.tick(owner);
    diagnostics::binding(phase, m, result);
    if m.pool_stats().attempts > attempts {
        assert_eq!(
            m.pool_stats().attempts,
            attempts + 1,
            "{phase}: one attempt per tick"
        );
        Wal::read(c).report_since(before, phase, attempts + 1);
    }
}

pub fn run(full: bool) {
    let start = Instant::now();
    let windows = if full { 256 } else { 8 };
    let c = support::Cluster::initialized();
    let host = TestHost::running(0, T0 as i64);
    let mut owner = diagnostics::relay(
        "load_maintenance_connect",
        Store::connect(&c.socket, c.port, "postgres", "relay_maintenance"),
    );
    let before = Wal::read(&c);
    let mut m = Maintenance::default();
    m.set_test_host(host.clone());
    observations::start(512);
    let result = m.startup(&mut owner);
    diagnostics::binding("load_startup", &m, result);
    Wal::read(&c).report_since(before, "load_startup", m.pool_stats().attempts);
    let pool: i64 = diagnostics::sql("load_pool_size", c.sql("postgres").query_one("SELECT count(*) FROM pg_class WHERE relnamespace='relay'::regnamespace AND relkind='r' AND relname ~ '^custody_s[0-9]+$'", &[])).get(0);
    assert_eq!(pool, 8044);
    for q in 1..=13 {
        provision(&mut owner, route(q), queue(q));
    }
    let mut s = diagnostics::relay(
        "warmup_serving_connect",
        m.connect(&c.socket, c.port, "postgres", "relay_serving"),
    );
    let aborted = Arc::new(AtomicU64::new(0));
    let count = aborted.clone();
    s.set_admission_hook(Some(Arc::new(move |stage| {
        let hit = matches!(stage, Stage::Inserted { .. });
        if hit {
            count.fetch_add(1, Ordering::SeqCst);
        }
        hit
    })));
    for w in 0..windows {
        if w > 0 {
            // Product minute ticks and 30-minute rounds, on the labelled suspend-counting host.
            for _ in 0..10 {
                host.advance(60_000);
                tick(&c, &mut m, &mut owner, "warmup_tick");
            }
        }
        let now = diagnostics::relay("warmup_clock", m.relay_time()) as u64;
        for q in 1..=13 {
            let before = aborted.load(Ordering::SeqCst);
            let result = send(&mut s, q, w as u32, now);
            if result != Err(Error::Rejected) || aborted.load(Ordering::SeqCst) != before + 1 {
                eprintln!("C9 refusal phase=warmup_admission block_index=none window_index={w} error={:?} reached_abort_hook={}", result.err(), aborted.load(Ordering::SeqCst) == before + 1);
                panic!("warm-up admission must reach the deliberate abort");
            }
        }
        diagnostics::healthy("warmup", &m);
        if w % 32 == 0 {
            println!("C9 warmup_window={w} rounds={}", m.pool_stats().rounds);
        }
    }
    assert_eq!(aborted.load(Ordering::SeqCst), 13 * windows as u64);
    s.set_admission_hook(None);
    let now = diagnostics::relay("warmup_clock", m.relay_time()) as u64;
    for q in 1..=13 {
        admitted("warmup_live_admission", send(&mut s, q, 1000, now));
    }
    drop(s);
    // Bring the next round due while keeping all serving permits within their product horizon.
    let rounds = m.pool_stats().rounds;
    for _ in 0..30 {
        if m.pool_stats().rounds > rounds {
            break;
        }
        host.advance(60_000);
        tick(&c, &mut m, &mut owner, "warmup_tick");
    }
    assert_eq!(
        m.pool_stats().rounds,
        rounds + 1,
        "round not due within 30 minute ticks"
    );
    // The measured attempt is the following round; intermediate minute ticks retain product cadence.
    for _ in 0..29 {
        host.advance(60_000);
        tick(&c, &mut m, &mut owner, "warmup_tick");
    }
    host.advance(60_000);
    concurrent(&c, &mut m, &mut owner, windows);
    drop(m);
    drop(owner);
    if full {
        startup_timing(&c, host);
    }
    println!(
        "C9 binding={full} pool={pool} windows={windows} wall_ms={}",
        start.elapsed().as_millis()
    );
}

/// One transaction (one XID, like any single foreign writer) of 100,000 smallest wire envelopes on 20,000 queues,
/// spread over `slots`.
fn seed(c: &support::Cluster, slots: &[u32]) {
    let mut client = c.sql("postgres");
    let mut sql = diagnostics::sql("startup_seed_begin", client.transaction());
    for (k, slot) in slots.iter().enumerate() {
        let (n, k) = (slots.len() as i64, k as i64);
        let fill = format!("INSERT INTO relay.custody_s{slot}(seq,ordinal,admitted,expires,part,nparts,queue,chunk) SELECT n,n,$1,$2,0,1,decode(lpad(to_hex(n % 20000),64,'0'),'hex'),$3::bytea FROM generate_series(1::int8,100000::int8) n WHERE n % $4::int8 = $5::int8");
        diagnostics::sql(
            "startup_seed_insert",
            sql.execute(
                &fill,
                &[
                    &(T0 as i64),
                    &(T0 as i64 + 10 * DAY),
                    &vec![0x5au8; 1_760],
                    &n,
                    &k,
                ],
            ),
        );
    }
    diagnostics::sql("startup_seed_commit", sql.commit());
}

/// Time and assert a new startup.
fn timed_startup(c: &support::Cluster, host: Arc<TestHost>, label: &str) -> u128 {
    let mut m = Maintenance::default();
    m.set_test_host(host);
    let mut owner = diagnostics::relay(
        label,
        Store::connect(&c.socket, c.port, "postgres", "relay_maintenance"),
    );
    observations::start(512);
    let from = Instant::now();
    let result = m.startup(&mut owner);
    let ms = from.elapsed().as_millis();
    println!(
        "C9 startup_full case={label} ok={} startup_ms={ms} pool_stats={:?}",
        result.is_ok(),
        m.pool_stats()
    );
    diagnostics::binding(label, &m, result);
    ms
}

/// CAPMOVE round 3 (AUDIT-STARTUP-GROUPBY): startup cost at the design pool of 8,044 slots.
/// - On the C9 end state (realistic slot count): main's grouped rebuild statement and the plain-scan statements of the
///   fix, timed over its non-FREE slots and over all 8,044, in 64-slot statements on the maintenance role, after
///   seeding the qualified scale. The restart before seeding can return slots to FREE, so use its resulting map.
///   Both restarts must succeed.
/// - On a fresh 8,044-slot cluster: the first startup, then `seed` into its non-FREE slots, then a timed new startup
///   (asserted), the pattern of the physical phase.
fn startup_timing(c: &support::Cluster, host: Arc<TestHost>) {
    timed_startup(c, host.clone(), "c9_end_state_unseeded");
    let used = physical::non_free(c);
    assert!(!used.is_empty());
    seed(c, &used);
    let mut maint = diagnostics::sql(
        "startup_scan_connect",
        postgres::Config::new()
            .host_path(&c.socket)
            .port(c.port)
            .user("relay_maintenance")
            .dbname("postgres")
            .connect(postgres::NoTls),
    );
    let all: Vec<u32> = (0..8_044).collect();
    for (set, slots) in [("non_free", &used), ("pool", &all)] {
        for (label, text) in [
            (
                "main_grouped",
                "SELECT {i}::int4,queue,min(seq),max(seq) FROM relay.custody_s{i} GROUP BY queue",
            ),
            (
                "plain_scan",
                "SELECT {i}::int4,queue,seq,octet_length(chunk) FROM relay.custody_s{i}",
            ),
        ] {
            let from = Instant::now();
            let (mut rows, mut most) = (0usize, 0usize);
            for batch in slots.chunks(64) {
                let q: Vec<String> = batch
                    .iter()
                    .map(|i| text.replace("{i}", &i.to_string()))
                    .collect();
                let n = diagnostics::sql("startup_scan", maint.query(&q.join(" UNION ALL "), &[]))
                    .len();
                rows += n;
                most = most.max(n);
            }
            let ms = from.elapsed().as_millis();
            println!("C9 startup_scan set={set} slots={} statement={label} rows={rows} max_rows_per_statement={most} ms={ms}", slots.len());
        }
    }
    drop(maint);
    timed_startup(c, host, "c9_end_state_seeded");
    // A fresh design pool: the asserted startup timing.
    let fresh = support::Cluster::initialized();
    let host = TestHost::running(0, T0 as i64);
    timed_startup(&fresh, host.clone(), "fresh_pool_empty");
    let used = physical::non_free(&fresh);
    seed(&fresh, &used);
    let ms = timed_startup(&fresh, host, "fresh_pool_seeded");
    println!(
        "C9 startup_fresh non_free_slots={} seeded_rows=100000 queues=20000 startup_ms={ms}",
        used.len()
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrafficPhase {
    Waiting,
    Serving,
    Preburn,
    Finished,
}

struct Traffic {
    phase: Mutex<TrafficPhase>,
    changed: Condvar,
}

impl Traffic {
    fn set(&self, phase: TrafficPhase) {
        *self.phase.lock().unwrap() = phase;
        self.changed.notify_all();
    }

    fn phase(&self) -> TrafficPhase {
        *self.phase.lock().unwrap()
    }

    fn wait_for_start(&self) -> TrafficPhase {
        *self
            .changed
            .wait_while(self.phase.lock().unwrap(), |p| *p == TrafficPhase::Waiting)
            .unwrap()
    }

    fn pace(&self) -> TrafficPhase {
        let (phase, _) = self
            .changed
            .wait_timeout_while(self.phase.lock().unwrap(), Duration::from_millis(10), |p| {
                *p != TrafficPhase::Finished
            })
            .unwrap();
        *phase
    }
}

/// Release all serving threads on a normal tick return or an unwind.
struct StopTraffic<'a>(&'a Traffic);

impl Drop for StopTraffic<'_> {
    fn drop(&mut self) {
        self.0.set(TrafficPhase::Finished);
    }
}

#[derive(Default)]
struct ReaderSamples {
    fetches: Vec<u128>,
    preburn: Vec<u128>,
    hold_waits: Vec<u128>,
    admissions: u32,
}

fn serve(
    mut store: Store,
    q: u8,
    clock: RelayTime,
    traffic: &Traffic,
    windows: usize,
) -> ReaderSamples {
    let mut samples = ReaderSamples::default();
    let mut first = None;
    let (mut max_candidates, mut max_probed) = (0, 0);
    let mut phase = traffic.wait_for_start();
    while phase != TrafficPhase::Finished {
        let fetch_phase = if phase == TrafficPhase::Preburn {
            "preburn_fetch"
        } else {
            "concurrent_fetch"
        };
        // A fetch has one count event, optionally preceded by its gate wait.
        // Admission observations are outside this buffer.
        observations::start(2);
        let from = Instant::now();
        let page = diagnostics::relay(fetch_phase, store.execute(Input::Fetch(read(queue(q)))));
        let elapsed = from.elapsed().as_micros();
        let (events, lost) = observations::finish();
        assert_eq!(lost, 0, "concurrent_fetch: observation overflow");
        let (candidates, probed) = match events.as_slice() {
            [Event::Fetch(candidates, probed)] => (*candidates, *probed),
            [Event::ReadHoldWait(us), Event::Fetch(candidates, probed)] => {
                samples.hold_waits.push(u128::from(*us));
                (*candidates, *probed)
            }
            _ => panic!("expected exactly one fetch observation and at most one wait"),
        };
        first.get_or_insert((candidates, probed));
        max_candidates = max_candidates.max(candidates);
        max_probed = max_probed.max(probed);
        assert!(probed <= 256);
        if page.len() <= 1 {
            eprintln!("C9 refusal phase={fetch_phase} block_index=none error=empty_fetch");
            panic!("fixture fetch must return live data");
        }
        let completed_in = traffic.phase();
        if phase == TrafficPhase::Preburn && completed_in == TrafficPhase::Preburn {
            samples.preburn.push(elapsed);
        }
        let admit = samples.fetches.len() % 4 == 0;
        samples.fetches.push(elapsed);
        if admit && completed_in != TrafficPhase::Finished {
            let now = diagnostics::relay("concurrent_clock", clock.read()) as u64;
            admitted(
                "concurrent_admission",
                send(&mut store, q, 2000 + samples.admissions, now),
            );
            samples.admissions += 1;
        }
        phase = traffic.pace();
    }

    let (first_candidates, first_probed) =
        first.expect("serving reader must fetch during the tick");
    assert_eq!(
        (first_candidates, first_probed),
        (windows as u64, windows as u64),
        "first real fetch candidates and probes"
    );
    println!(
        "C9 reader first_candidates={first_candidates} first_probed={first_probed} max_candidates={max_candidates} max_probed={max_probed}"
    );
    samples
}

fn report_serving(readers: Vec<ReaderSamples>) {
    let mut all = Vec::new();
    let mut first = Vec::new();
    let mut during = Vec::new();
    let mut waits = Vec::new();
    let mut admissions = 0;
    for mut samples in readers {
        first.push(samples.fetches[0]);
        all.append(&mut samples.fetches);
        during.append(&mut samples.preburn);
        waits.append(&mut samples.hold_waits);
        admissions += samples.admissions;
    }
    assert!(
        !during.is_empty(),
        "serving completed during segment-start pre-burn"
    );
    assert!(
        !waits.is_empty(),
        "at least one fetch must wait on a maintenance hold"
    );
    let max = *waits.iter().max().unwrap();
    let p99 = percentile(&mut waits, 99);
    let limit = timing::pause_limit_us();
    println!(
        "C9 hold_waited_reads={} hold_wait_max_us={max} hold_wait_p99_us={p99} limit_us={limit}",
        waits.len()
    );
    assert!(
        max <= limit && p99 <= limit,
        "reader hold wait exceeds B_wait - 1 s"
    );
    println!("C9 fetch_samples={} accepted_admissions={admissions} fetch_p50_us={} fetch_p99_us={} first_capped_p50_us={} first_capped_p99_us={} preburn_completed_fetches={} preburn_fetch_p50_us={} preburn_fetch_p99_us={}",
        all.len(), percentile(&mut all,50), percentile(&mut all,99),
        percentile(&mut first,50), percentile(&mut first,99),
        during.len(), percentile(&mut during,50), percentile(&mut during,99));
}

fn concurrent(c: &support::Cluster, m: &mut Maintenance, owner: &mut Store, windows: usize) {
    let stores: Vec<_> = (1..=13)
        .map(|q| {
            (
                q,
                diagnostics::relay(
                    "concurrent_serving_connect",
                    m.connect(&c.socket, c.port, "postgres", "relay_serving"),
                ),
            )
        })
        .collect();
    let traffic = Arc::new(Traffic {
        phase: Mutex::new(TrafficPhase::Waiting),
        changed: Condvar::new(),
    });
    let before = Wal::read(c);
    let (oldest, cov) = horizon(c, m);
    let stats_before = m.pool_stats();
    let clock = m.relay_time_reader();
    let phase = traffic.clone();
    crash::set_hook(Some(Box::new(move |point| {
        match point {
            "segment.before_preburn" => phase.set(TrafficPhase::Preburn),
            "segment.after_preburn" => phase.set(TrafficPhase::Serving),
            _ => {}
        }
        Act::Go
    })));
    observations::start(32768);
    let (events, after, readers) = std::thread::scope(|scope| {
        let stop = StopTraffic(&traffic);
        let mut handles = Vec::new();
        for (q, s) in stores {
            let traffic = &traffic;
            let clock = clock.clone();
            handles.push(scope.spawn(move || serve(s, q, clock, traffic, windows)));
        }
        traffic.set(TrafficPhase::Serving);
        let result = m.tick(owner);
        drop(stop);
        crash::set_hook(None);
        let (result, events) = diagnostics::finish("concurrent_attempt", m, result);
        diagnostics::relay("concurrent_attempt", result);
        let after = Wal::read(c);
        let readers = handles
            .into_iter()
            .map(|h| h.join().expect("concurrent reader failed"))
            .collect();
        (events, after, readers)
    });
    diagnostics::check_blocks("concurrent_attempt", &events);
    diagnostics::healthy("concurrent_attempt", m);
    let gate = m.gate().stats();
    println!(
        "C9 serving gate_refusals={} permit_refusals={}",
        gate.refusals, gate.permit_refusals
    );
    physical::check("concurrent_attempt", &events);
    assert_eq!(
        m.pool_stats().attempts,
        stats_before.attempts + 1,
        "one concurrent attempt"
    );
    after.report_since(before, "concurrent_attempt", m.pool_stats().attempts);
    horizon(c, m);
    let end = m.xid_record().unwrap().0;
    let age = end - oldest;
    let span = end - cov;
    assert!(age < xid::A_STOP && span <= xid::SPAN_MAX);
    println!(
        "C9 planned_end_age_margin_xids={} planned_end_span_margin_xids={}",
        xid::A_STOP - age,
        xid::SPAN_MAX - span
    );
    let blocks = (m.pool_stats().positioned - stats_before.positioned) as usize;
    let timings = m.block_timings();
    let headroom = timings
        .iter()
        .rev()
        .take(blocks)
        .filter_map(|b| b.headroom)
        .min();
    println!("C9 preburn_min_headroom={headroom:?}");
    assert!(
        headroom.is_some_and(|n| n >= 64),
        "concurrent preburn permit headroom"
    );
    report_serving(readers);
}
