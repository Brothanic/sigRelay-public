//! Full-pool physical qualification on production maintenance with numeric observations only.
use crate::{diagnostics, fixture::*, percentile, support, timing};
use sigrelay_relay_postgres::{
    capacity::{part_charge, Limits, S_FIX, S_MAX},
    maintenance::{Maintenance, TestHost},
    observations::{self, Event},
    round::xid::PREBURN_PERMITS,
    Store,
};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

const PAGE: u64 = 8_192;

fn owner(c: &support::Cluster) -> Store {
    diagnostics::relay(
        "physical_maintenance_connect",
        Store::connect(&c.socket, c.port, "postgres", "relay_maintenance"),
    )
}

fn startup(c: &support::Cluster, host: Arc<TestHost>) -> Maintenance {
    let mut m = Maintenance::default();
    m.set_test_host(host);
    observations::start(32768);
    let result = m.startup(&mut owner(c));
    diagnostics::binding("physical_empty_startup", &m, result);
    m
}

pub fn check(phase: &str, events: &[Event]) {
    let mut pauses = Vec::new();
    let (mut gaps, mut caps) = (0, 0);
    for event in events {
        match *event {
            Event::Pause(us) => pauses.push(u128::from(us)),
            Event::Gap(Some(budget), used) | Event::Tail(budget, used) => {
                println!(
                    "C9 gap budget={budget} used={used} headroom={}",
                    budget.saturating_sub(used)
                );
                gaps += 1;
                assert!(used <= budget, "{phase}: C3 gap budget exceeded");
            }
            Event::Cap(before, used, after) => {
                caps += 1;
                let cap = PREBURN_PERMITS;
                assert_eq!(after, before.map_or(used + cap, |b| b.min(used + cap)));
                assert_eq!(cap, 7808, "post-CLOCK cap R - 128 - A");
                println!(
                    "C9 cap remaining={} serving_share={}",
                    after.saturating_sub(used),
                    after.saturating_sub(used + 64)
                );
            }
            _ => {}
        }
    }
    assert!(
        gaps > 0 && caps > 0 && !pauses.is_empty(),
        "{phase}: missing gap, cap or pause samples"
    );
    let count = pauses.len();
    let p99 = percentile(&mut pauses, 99);
    let limit = timing::pause_limit_us();
    println!("C9 phase={phase} pause_samples={count} pause_p99_us={p99} limit_us={limit}");
    assert!(
        p99 <= limit,
        "binding complete gate pause p99 exceeds B_wait - 1 s"
    );
}

/// CAP-MOVE diagnostics (numeric only): [heap main, heap FSM, heap VM, pkey main, pkey FSM] bytes of every slot.
fn forks(c: &support::Cluster) -> BTreeMap<u32, [i64; 5]> {
    let query = "SELECT substr(h.relname,10)::int4,pg_relation_size(h.oid,'main'),pg_relation_size(h.oid,'fsm'),pg_relation_size(h.oid,'vm'),pg_relation_size(i.oid,'main'),pg_relation_size(i.oid,'fsm') FROM pg_class h JOIN pg_namespace n ON n.oid=h.relnamespace JOIN pg_class i ON i.relnamespace=n.oid AND i.relname=h.relname||'_pkey' WHERE n.nspname='relay' AND h.relname ~ '^custody_s[0-9]+$'";
    diagnostics::sql("physical_forks", c.sql("postgres").query(query, &[]))
        .iter()
        .map(|r| {
            let f = |i| r.get::<_, i64>(i);
            (r.get::<_, i32>(0) as u32, [f(1), f(2), f(3), f(4), f(5)])
        })
        .collect()
}

fn rows(c: &support::Cluster, slot: u32) -> i64 {
    let query = format!("SELECT count(*) FROM relay.custody_s{slot}");
    diagnostics::sql("physical_read", c.sql("postgres").query_one(&query, &[])).get(0)
}

fn print_forks(label: &str, slot: u32, f: &[i64; 5]) {
    println!(
        "CAPMOVE {label} slot={slot} heap_main={} heap_fsm={} heap_vm={} pkey_main={} pkey_fsm={} phi={}",
        f[0],
        f[1],
        f[2],
        f[3],
        f[4],
        f.iter().sum::<i64>()
    );
}

fn canonical(c: &support::Cluster, slot: u32) {
    let query = format!("SELECT pg_relation_size(h.oid),pg_relation_size(i.oid),h.relpages,h.reltuples::float8,h.relallvisible,h.relallfrozen,i.relpages,i.reltuples::float8 FROM pg_class h,pg_class i WHERE h.oid='relay.custody_s{slot}'::regclass AND i.oid='relay.custody_s{slot}_pkey'::regclass");
    let row = diagnostics::sql(
        "physical_canonical",
        c.sql("postgres").query_one(&query, &[]),
    );
    assert_eq!(row.get::<_, i64>(0), 0, "FREE heap main bytes");
    assert_eq!(row.get::<_, i64>(1), 8192, "FREE index main bytes");
    assert_eq!(row.get::<_, i32>(2), 0);
    assert_eq!(row.get::<_, f64>(3), 0.0);
    assert_eq!(row.get::<_, i32>(4), 0);
    assert_eq!(row.get::<_, i32>(5), 0);
    assert_eq!(row.get::<_, i32>(6), 1);
    assert_eq!(row.get::<_, f64>(7), 0.0);
    assert!(phi(c, slot) <= S_MAX);
}

/// CAPMOVE-D2 qualified fill: raw rows of one pattern up to the largest charge sum admission allows, `⌊B / charge⌋`
/// parts with `B = S_max − S_fix − R` (1 byte: 360,026; 4 KiB: 15,921). Raw seeding is not a wire-valid workload.
fn fill_rows(c: &support::Cluster, slot: u32, bytes: usize, n: u64) {
    let query = format!("INSERT INTO relay.custody_s{slot}(seq,ordinal,admitted,expires,part,nparts,queue,chunk) SELECT n,n,$1,$2,0,1,$3::bytea,$4::bytea FROM generate_series(1::int8,$5::int8) n");
    diagnostics::sql(
        "physical_fill",
        c.sql("postgres").execute(
            &query,
            &[
                &(T0 as i64),
                &(T0 as i64 + DAY),
                &&QUEUE[..],
                &vec![0x5au8; bytes],
                &(n as i64),
            ],
        ),
    );
}

/// Every non-FREE slot (ACTIVE or RETIRING) of the authoritative map table: a phase's move sources, expiries and
/// canonicalizations.
pub fn non_free(c: &support::Cluster) -> Vec<u32> {
    let query = "WITH m AS (SELECT gen,id,state FROM relay_maint.map_a WHERE kind=1 UNION ALL SELECT gen,id,state FROM relay_maint.map_b WHERE kind=1) SELECT id FROM m WHERE gen=(SELECT max(gen) FROM m) AND state<>0 ORDER BY id";
    diagnostics::sql("physical_non_free", c.sql("postgres").query(query, &[]))
        .iter()
        .map(|r| r.get::<_, i32>(0) as u32)
        .collect()
}

/// Watched slots of a phase: every non-FREE slot and the first `HEADS` FREE heads (the move destinations).
const HEADS: i64 = 64;
fn watched(c: &support::Cluster) -> (Vec<u32>, Vec<u32>) {
    let heads = free_heads(c, HEADS);
    let mut all = non_free(c);
    all.extend(heads.iter().copied());
    (all, heads)
}

/// The FREE heads in FIFO order from the authoritative map table (the next move destinations).
fn free_heads(c: &support::Cluster, n: i64) -> Vec<u32> {
    let query = "WITH m AS (SELECT gen,id,state,fifo FROM relay_maint.map_a WHERE kind=1 UNION ALL SELECT gen,id,state,fifo FROM relay_maint.map_b WHERE kind=1) SELECT id FROM m WHERE gen=(SELECT max(gen) FROM m) AND state=0 ORDER BY fifo LIMIT $1";
    diagnostics::sql("physical_free_heads", c.sql("postgres").query(query, &[&n]))
        .iter()
        .map(|r| r.get::<_, i32>(0) as u32)
        .collect()
}

/// The data files behind `Φ` of each slot (heap main, FSM, VM; key main, FSM), resolved before a phase.
fn files(c: &support::Cluster, slots: &[u32]) -> Vec<(u32, Vec<PathBuf>)> {
    let data = c.folder.join("data");
    let mut sql = c.sql("postgres");
    slots
        .iter()
        .map(|s| {
            let row = diagnostics::sql("physical_fork_paths", sql
                .query_one(&format!("SELECT pg_relation_filepath('relay.custody_s{s}'),pg_relation_filepath('relay.custody_s{s}_pkey')"), &[]));
            let (heap, key): (String, String) = (row.get(0), row.get(1));
            let paths = [
                heap.clone(),
                format!("{heap}_fsm"),
                format!("{heap}_vm"),
                key.clone(),
                format!("{key}_fsm"),
            ]
            .iter()
            .map(|p| data.join(p))
            .collect();
            (*s, paths)
        })
        .collect()
}

/// A peak sampler that never touches PostgreSQL (no snapshot, no lock: Tr's foreign-snapshot precondition and the
/// pauses stay undisturbed). It sums the watched slots' file sizes in a sweep about every millisecond and keeps each
/// slot's maximum: a **sampled** peak over the watched slots, which can miss a peak shorter than a sweep; the
/// all-times bound is the derived §3.10 argument, not this measurement. A missing fork counts 0; any other stat
/// error fails the phase. Tr's new metapage is a new file the sampler cannot name in advance; callers add its page.
struct Sampler {
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<(BTreeMap<u32, u64>, u64, u64)>>,
}

impl Sampler {
    fn start(files: Vec<(u32, Vec<PathBuf>)>) -> Sampler {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let handle = std::thread::spawn(move || {
            let mut peaks = BTreeMap::new();
            let (mut samples, mut errors) = (0u64, 0u64);
            loop {
                for (slot, paths) in &files {
                    let mut bytes = 0u64;
                    for p in paths {
                        match std::fs::metadata(p) {
                            Ok(m) => bytes += m.len(),
                            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                            Err(_) => errors += 1,
                        }
                    }
                    let peak: &mut u64 = peaks.entry(*slot).or_default();
                    *peak = (*peak).max(bytes);
                }
                samples += 1;
                if flag.load(Ordering::SeqCst) {
                    return (peaks, samples, errors);
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        });
        Sampler {
            stop,
            handle: Some(handle),
        }
    }
    fn finish(mut self, label: &str, bytes: usize) {
        self.stop.store(true, Ordering::SeqCst);
        let (peaks, samples, errors) = self
            .handle
            .take()
            .unwrap()
            .join()
            .expect("physical sampler panicked");
        let peak = peaks.values().copied().max().unwrap_or(0);
        let top: Vec<(u32, u64)> = peaks
            .iter()
            .filter(|(_, b)| **b > PAGE * 3)
            .map(|(s, b)| (*s, *b))
            .collect();
        println!("C9 peak_sampler phase={label} part_bytes={bytes} watched_slots={} samples={samples} stat_errors={errors} sampled_peak_bytes={peak} with_tr_page={} s_max={S_MAX} slots_above_3_pages={top:?}", peaks.len(), peak + PAGE);
        assert!(samples > 10, "the sampler ran during the phase");
        assert_eq!(errors, 0, "stat errors other than a missing fork");
        assert!(
            peak + PAGE <= S_MAX,
            "sampled maintenance peak plus Tr's page within S_max"
        );
    }
}

impl Drop for Sampler {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// SOL-R3-05: every watched FREE head that a phase made non-FREE (its move destinations and assignments) is within
/// `S_max` and its serving model, `Φ ≤ ctr + S_fix`. Returns how many it checked.
fn destinations_within_model(c: &support::Cluster, m: &Maintenance, heads: &[u32]) -> usize {
    let now = non_free(c);
    let mut checked = 0;
    for slot in heads.iter().filter(|s| now.contains(s)) {
        let phi = phi(c, *slot);
        let (ctr, _) = m.slot_counter(*slot).unwrap();
        assert!(phi <= S_MAX, "destination {slot} within S_max");
        assert!(phi <= ctr + S_FIX, "destination {slot} within its model");
        checked += 1;
    }
    checked
}

fn first_seq(c: &support::Cluster, slot: u32) -> i64 {
    let query = format!("SELECT seq FROM relay.custody_s{slot} WHERE ctid='(0,1)'");
    diagnostics::sql("physical_read", c.sql("postgres").query_one(&query, &[])).get(0)
}

/// Qualify both raw part patterns at the largest admissible charge sum (CAPMOVE-D2): the first move from an unfrozen
/// source into a head without a VM fork, a second move of the same window whose T1 scan starts at an injected
/// synchronized-scan hint and wraps, the expiry, and the sampled maintenance peaks of each phase.
pub fn run() {
    let bound = Limits::default().bound().unwrap();
    assert_eq!(bound, 132_849_664);
    for bytes in [1, 4096] {
        let c = support::Cluster::initialized();
        let host = TestHost::running(0, T0 as i64);
        let m = startup(&c, host.clone());
        let slot = m.active_slot(DAY, T0 as i64).unwrap();
        drop(m);
        let charge = part_charge(bytes).unwrap();
        let n = bound / charge;
        fill_rows(&c, slot, bytes, n);
        let live = n * charge;
        assert!(
            live <= bound && bound - live < charge,
            "largest admissible charge sum"
        );
        let measured = phi(&c, slot);
        println!("C9 physical_start part_bytes={bytes} rows={n} charge_sum={live} bound={bound} phi_bytes={measured} s_max={S_MAX}");
        let forks_before = forks(&c);
        assert_eq!(
            forks_before[&slot][2], 0,
            "SOL-04: the source is unfrozen (no VM fork)"
        );
        let source_rows = rows(&c, slot);
        assert_eq!(source_rows as u64, n);
        let (watch, heads) = watched(&c);
        assert!(watch.contains(&slot));
        let moves = 0;
        let sampler = Sampler::start(files(&c, &watch));
        let phase = "physical_first_move";
        let before = Wal::read(&c);
        observations::start(32768);
        let mut m = Maintenance::default();
        m.set_test_host(host.clone());
        let result = m.startup(&mut owner(&c));
        let events = diagnostics::binding(phase, &m, result);
        sampler.finish(phase, bytes);
        Wal::read(&c).report_since(before, phase, m.pool_stats().attempts);

        assert!(
            m.pool_stats().moves - moves <= HEADS as u64,
            "every destination was watched"
        );
        let checked = destinations_within_model(&c, &m, &heads);
        println!("C9 destinations phase=first_move part_bytes={bytes} checked={checked}");
        assert!(
            checked >= 1,
            "the phase assigned or moved into a watched head"
        );
        assert!(
            m.pool_stats().moves > 0,
            "physical move executed during recovery attempt"
        );
        check(phase, &events);
        canonical(&c, slot);
        let moved = m.active_slot(DAY, T0 as i64).unwrap();
        let moved_rows = rows(&c, moved);
        assert_eq!(
            moved_rows, source_rows,
            "first move kept the full {bytes}-byte fill"
        );
        let moved_phi = phi(&c, moved);
        let forks_after = forks(&c);
        println!("CAPMOVE part_bytes={bytes} source={slot} moved={moved} source_rows={source_rows} moved_rows={moved_rows} moved_phi={moved_phi} s_max={S_MAX} excess={} counter={:?} pool_stats={:?}", moved_phi as i64 - S_MAX as i64, m.slot_counter(moved), m.pool_stats());
        for (s, f) in &forks_before {
            if forks_after.get(s) != Some(f) || *s == slot || *s == moved {
                print_forks("before", *s, f);
            }
        }
        for (s, f) in &forks_after {
            if forks_before.get(s) != Some(f) || *s == slot || *s == moved {
                print_forks("after", *s, f);
            }
        }
        assert!(moved_phi <= S_MAX, "move target physical cap");
        let (ctr, blocked) = m.slot_counter(moved).unwrap();
        assert!(!blocked && moved_phi <= ctr + S_FIX);
        // SOL-04: the destination head had no VM fork; item 6 created it after T1.
        assert!(
            heads.contains(&moved),
            "the sampler watched the destination"
        );
        assert_eq!(
            forks_before[&moved][2], 0,
            "SOL-04: the destination head had no VM fork"
        );
        assert_eq!(
            forks_after[&moved][2], PAGE as i64,
            "SOL-04: item 6 created the destination's VM page"
        );
        // CAPMOVE-D2: startup anchored the source at max(Φ, Σ live charges) and the move carried it.
        assert!(ctr >= live.max(measured), "carried counter {ctr}");
        // A second move of the same window (a round later, still open), whose T1 scan starts at a synchronized-scan
        // hint left by an abandoned scan of the moved slot (SOL-02), so the copy wraps.
        // SOL-R2-03: the second source's first visible sequence before the hint.
        let source_first = first_seq(&c, moved);
        let hint = source_rows * 2 / 5;
        diagnostics::sql("physical_sync_scan_hint", c.sql("postgres")
            .batch_execute(&format!("BEGIN; DECLARE hint NO SCROLL CURSOR FOR SELECT * FROM relay.custody_s{moved}; FETCH FORWARD {hint} FROM hint; COMMIT")));
        let (watch, heads) = watched(&c);
        let moves = m.pool_stats().moves;
        let forks_before = forks(&c);
        let sampler = Sampler::start(files(&c, &watch));
        host.advance(sigrelay_relay_postgres::round::clock::ROUND_MS + 60_000);
        let phase = "physical_second_move";
        let before = Wal::read(&c);
        observations::start(32768);
        let result = m.tick(&mut owner(&c));
        let events = diagnostics::binding(phase, &m, result);
        sampler.finish(phase, bytes);
        Wal::read(&c).report_since(before, phase, m.pool_stats().attempts);

        check(phase, &events);
        let second = m.active_slot(DAY, T0 as i64).unwrap();
        assert_ne!(second, moved, "the window moved again");
        assert!(
            heads.contains(&second),
            "the sampler watched the destination"
        );
        canonical(&c, moved);
        let wrapped = first_seq(&c, second);
        assert_ne!(
            wrapped, source_first,
            "the second copy started at the injected hint and wrapped"
        );
        let second_rows = rows(&c, second);
        assert_eq!(
            second_rows, source_rows,
            "wrapped move kept the full {bytes}-byte fill"
        );
        let present: bool = diagnostics::sql(
            "physical_wrap_verify",
            c.sql("postgres").query_one(
                &format!(
                    "SELECT EXISTS(SELECT 1 FROM relay.custody_s{second} WHERE seq={source_first})"
                ),
                &[],
            ),
        )
        .get(0);
        assert!(present, "the source's first sequence is still present");
        assert!(
            m.pool_stats().moves - moves <= HEADS as u64,
            "every destination was watched"
        );
        let checked = destinations_within_model(&c, &m, &heads);
        println!("C9 destinations phase=second_move part_bytes={bytes} checked={checked}");
        assert!(
            checked >= 1,
            "the phase assigned or moved into a watched head"
        );
        let second_phi = phi(&c, second);
        let forks_after = forks(&c);
        let (ctr2, blocked) = m.slot_counter(second).unwrap();
        println!("CAPMOVE second_move part_bytes={bytes} source={moved} moved={second} wrapped=true rows={second_rows} source_key={} moved_key={} moved_phi={second_phi} s_max={S_MAX} counter={ctr2}", forks_before[&moved][3], forks_after[&second][3]);
        print_forks("second_after", second, &forks_after[&second]);
        assert!(second_phi <= S_MAX, "wrapped second move physical cap");
        assert!(!blocked && ctr2 >= ctr && second_phi <= ctr2 + S_FIX);
        let moved = second;
        // Advancing the labelled host's E and W keeps the product baseline and scheduling path intact.
        let (watch, heads) = watched(&c);
        let moves = m.pool_stats().moves;
        let sampler = Sampler::start(files(&c, &watch));
        host.advance(DAY + 1_200_000);
        let phase = "physical_expiry";
        let before = Wal::read(&c);
        observations::start(32768);
        let result = m.tick(&mut owner(&c));
        let events = diagnostics::binding(phase, &m, result);
        sampler.finish(phase, bytes);
        Wal::read(&c).report_since(before, phase, m.pool_stats().attempts);

        assert!(
            m.pool_stats().moves - moves <= HEADS as u64,
            "every destination was watched"
        );
        let checked = destinations_within_model(&c, &m, &heads);
        println!("C9 destinations phase=expiry part_bytes={bytes} checked={checked}");
        assert!(
            checked >= 1,
            "the phase assigned or moved into a watched head"
        );
        canonical(&c, moved);
        assert!(m.pool_stats().expired > 0);
        check(phase, &events);
    }
}
