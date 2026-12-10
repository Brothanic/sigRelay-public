//! META042 C8 part 2: the twin-crash matrix (catalog design 5.3, the last of "each case asserts"; 6.2 row C8,
//! "twin-crash cases in Long"), on C7b's twin pair and oracle API (oracle README, "C7b API").
//!
//! Each case runs a fresh twin pair ([`twin_pair::Pair`]): two clones of the verified template run identical
//! maintenance on one shared test host; B receives the traffic and the canaries; WAL attribution is on from round 1.
//! Both twins are killed at the same named point (`-m immediate` from the crash hook, A then B, during the same
//! operation), both pre-restart WAL copies are captured and bound to PostgreSQL's own recovery end, both engines
//! restart through `cluster.py restart` (R0, R3/R4) and new maintenance processes recover (R1a–R5). A chain adds
//! further crashes **during** that recovery ([`CrashOp::Recovery`]: the point is armed before the post-crash startup
//! runs). Every case then asserts:
//!
//! - on **each twin**, the matrix assertions of the single-cluster Full cases: serving closed at every point of the
//!   completing recovery; the marker resumed exactly (the first mutable point that recovery passes is the successor of
//!   the interrupted phase); exactly one final commit by recovery, none lost and none repeated; the marker clear; pair
//!   authority (one round table, one map table, the newest map with no RETIRING slot); a clean layout; `missed`
//!   unchanged (no deadline passes in these rounds); devices, directions and entitlements unchanged, and replay
//!   unchanged except rows already expired at the recovered relay time (the rounds' sweep); relay time not behind
//!   the time returned before the crash. Reservation cases also bound the recovery distance (`xid::DISTANCE_MAX`). The twins' interrupted and recovered durable states are equal, and their recovery
//!   positions identical ([`Pair::crash_chain`]);
//! - **the twin oracle** on the recovered pair, with the crash claim of every generation (`crash_gate`): logical
//!   equality or crash zero-fill only, where every zero-filled page needs an applicable full-page image after REDO
//!   inside the range of the block or freeze that wrote it (`crash_pages`, else it is a difference); raw L on both
//!   twins; the physical canary probe on B and the absence scan on A. For points inside a block, the interrupted block
//!   is bound at the crash hook and must own decoded WAL in both captures (`interrupted_block`);
//! - the next round succeeds on both twins with identical positions; for the cases whose crash touches messages,
//!   slots or the record ([`DEADLINE_SAMPLE`]), sample with the same claim at the round-0 abort and expiry
//!   deadlines, or after recovery when the simulated crash crossed them. Each due absence group and the live
//!   positive control reach the physical probe.
//!
//! The single-cluster forms of every point (crash and no-restart) stay in Full (`relay-*-full-{crash,failure}`); this
//! binary adds the twin oracle to them. Long tier, three items over this one binary, selected by module
//! (`postgres-twin-crash-blocks` runs `blocks::`, `-records` runs `records::`, `-head` runs `head::`, the C8TWIN-D2
//! regressions): every case starts two engines and runs real rounds. With C8TWIN-D2 every case also checks that the
//! completing recovery's item 0 canonicalized each RETIRING slot and then the FIFO head once.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
#[path = "support/scanner.rs"]
#[allow(dead_code, reason = "a part of the shared scanner is used here")]
mod scanner;
#[allow(
    dead_code,
    reason = "the shared cluster support serves several test binaries"
)]
mod support;
#[path = "support/twin.rs"]
mod twin;
#[path = "support/twin_pair.rs"]
mod twin_pair;
use sigrelay_relay_conformance::suite;
use sigrelay_relay_interface::{boundary, object, storage};
use sigrelay_relay_postgres::crash::{self, Act};
use sigrelay_relay_postgres::maintenance::Maintenance;
use sigrelay_relay_postgres::round::clock::R_RES_MS;
use sigrelay_relay_postgres::round::xid::{DISTANCE_MAX, MARGIN};
use sigrelay_relay_postgres::{Device, Direction};
use sigrelay_wire::{
    codec::{Core, Kind},
    SelectedWireProfile,
};
use std::cell::RefCell;
use std::rc::Rc;
use twin::J;
use twin_pair::{expect, CrashOp, Pair, LOAD, W};

/// Random LOAD admissions in B before each tick.
const LOAD_PER_ROUND: usize = 6;

/// The durable record and pair state of one twin, by SQL (the single-cluster cases' `Durable`): generation, seq,
/// missed, marker (table, phase), non-empty round and map tables, RETIRING slots of the newest map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Durable {
    gen: i64,
    seq: i64,
    missed: i64,
    marker: (i16, i16),
    round_tables: i64,
    map_tables: i64,
    retiring: i64,
    /// C8D2-ASTRA-10: the clock high-water mark (wall, relay time) and the anomaly count of the record.
    hw_w: i64,
    hw_t: i64,
    anomalies: i64,
}

fn durable(sql: &mut postgres::Client) -> Durable {
    let r = sql
        .query_one(
            "WITH r AS (SELECT gen, seq, missed, mrb_table, mrb_phase, hw_w_ms, hw_t_ms, clock_anomalies \
             FROM relay_maint.round_a UNION ALL SELECT gen, seq, missed, mrb_table, mrb_phase, hw_w_ms, hw_t_ms, \
             clock_anomalies FROM relay_maint.round_b), \
             top AS (SELECT * FROM r ORDER BY gen DESC LIMIT 1), \
             m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) \
             SELECT top.gen, top.seq, top.missed, top.mrb_table, top.mrb_phase, \
             (SELECT count(*) FILTER (WHERE n > 0) FROM (SELECT count(*) n FROM relay_maint.round_a UNION ALL SELECT count(*) FROM relay_maint.round_b) x), \
             (SELECT count(*) FILTER (WHERE n > 0) FROM (SELECT count(*) n FROM relay_maint.map_a UNION ALL SELECT count(*) FROM relay_maint.map_b) y), \
             (SELECT count(*) FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 2), \
             top.hw_w_ms, top.hw_t_ms, top.clock_anomalies FROM top",
            &[],
        )
        .unwrap();
    Durable {
        gen: r.get(0),
        seq: r.get(1),
        missed: r.get(2),
        marker: (r.get(3), r.get(4)),
        round_tables: r.get(5),
        map_tables: r.get(6),
        retiring: r.get(7),
        hw_w: r.get(8),
        hw_t: r.get(9),
        anomalies: r.get(10),
    }
}

/// The latest durable reservation end and PostgreSQL's next XID.
fn reservation(sql: &mut postgres::Client) -> (i64, i64) {
    let row = sql
        .query_one(
            "SELECT att_end, pg_snapshot_xmax(pg_current_snapshot())::text::int8 FROM \
             (SELECT gen, att_end FROM relay_maint.round_a UNION ALL SELECT gen, att_end FROM relay_maint.round_b) r \
             ORDER BY gen DESC LIMIT 1",
            &[],
        )
        .unwrap();
    (row.get(0), row.get(1))
}

/// The mutable contents a round never changes: an order-independent digest of each mutable table's rows, except
/// `replay` and `bootstrap_releases`, whose ended rows every round's sweep deletes (`SWEEP_REPLAY`,
/// `SWEEP_BOOTSTRAPS`); see [`replay_rows`] and [`release_rows`].
fn mutable_digest(sql: &mut postgres::Client) -> Vec<String> {
    sigrelay_relay_postgres::REWRITE
        .iter()
        .filter(|t| !matches!(**t, "replay" | "bootstrap_releases"))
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

/// The FIFO head of the newest map: (slot, FIFO number).
fn free_head(sql: &mut postgres::Client) -> (i32, i64) {
    let r = sql
        .query_one(
            "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) SELECT id, fifo FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 0 \
             ORDER BY fifo LIMIT 1",
            &[],
        )
        .unwrap();
    (r.get(0), r.get(1))
}

/// Slot `s`'s heap bytes.
fn heap_bytes(sql: &mut postgres::Client, s: i32) -> i64 {
    sql.query_one(
        &format!("SELECT pg_relation_size('relay.custody_s{s}')"),
        &[],
    )
    .unwrap()
    .get(0)
}

/// Slot `s`'s primary-key index relfilenumber (Tr's REINDEX gives it a new one; never printed).
fn index_file(sql: &mut postgres::Client, s: i32) -> i64 {
    sql.query_one(
        &format!("SELECT relfilenode::int8 FROM pg_class WHERE oid = 'relay.custody_s{s}_pkey'::regclass"),
        &[],
    )
    .unwrap()
    .get(0)
}

/// PostgreSQL's next XID.
fn next_xid(sql: &mut postgres::Client) -> i64 {
    sql.query_one(
        "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
        &[],
    )
    .unwrap()
    .get(0)
}

/// The newest map's RETIRING slot, if any.
fn retiring_slot(sql: &mut postgres::Client) -> Option<i32> {
    sql.query_opt(
        "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
         g AS (SELECT max(gen) g FROM m) SELECT id FROM m, g WHERE m.gen = g.g AND kind = 1 AND state = 2 \
         ORDER BY id LIMIT 1",
        &[],
    )
    .unwrap()
    .map(|r| r.get(0))
}

/// C8D2-ASTRA-06: the durable marker a crash at mutable point `point` leaves: `(table + 1, phase)` after phases 1-4,
/// none after phase 5; `None` for any other point.
fn marker_at(point: &str) -> Option<(i16, i16)> {
    let rest = point.strip_prefix("mutable.")?;
    let (table, phase) = rest.split_once(".phase")?;
    let t = sigrelay_relay_postgres::REWRITE
        .iter()
        .position(|n| *n == table)?;
    let k: i16 = phase.parse().ok()?;
    Some(if k == 5 {
        (0, 0)
    } else {
        (i16::try_from(t).ok()? + 1, k)
    })
}

/// Slot `s` in the newest map: FREE, and its FIFO number.
fn free_fifo(sql: &mut postgres::Client, s: i32) -> (bool, i64) {
    let r = sql
        .query_one(
            "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
             g AS (SELECT max(gen) g FROM m) SELECT state = 0, fifo FROM m, g WHERE m.gen = g.g AND kind = 1 \
             AND id = $1",
            &[&s],
        )
        .unwrap();
    (r.get(0), r.get(1))
}

/// C8TWIN-D2: item 0's canonicalizations in a startup's points, those before item 1's first rebuild
/// (`mutable.devices.phase1`; a marker resume starts at phase 2 or later).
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

/// The replay rows (as text) with their expiry.
fn replay_rows(sql: &mut postgres::Client) -> std::collections::BTreeMap<String, i64> {
    sql.query("SELECT x::text, expires FROM relay.replay x", &[])
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect()
}

/// The release rows (as text) of one table with their end (`i64::MAX` for none).
fn release_rows(
    sql: &mut postgres::Client,
    table: &str,
) -> std::collections::BTreeMap<String, i64> {
    let query = format!("SELECT x::text, retain_through FROM {table} x");
    sql.query(&query, &[])
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get::<_, Option<i64>>(1).unwrap_or(i64::MAX)))
        .collect()
}

/// The mutable release table, and its holding table.
const RELEASES_TABLE: &str = "relay.bootstrap_releases";
const RELEASES_HELD: &str = "relay_maint.h_bootstrap_releases";

/// Each file of the two release tables, and which of a release's canaries (item, key0, key1) a filled one holds.
const MUTABLE_FILES: [(&str, [bool; 3]); 3] = [
    (RELEASES_TABLE, [true, true, true]),
    ("relay.bootstrap_releases_pkey", [false, true, false]),
    ("relay.bootstrap_releases_reverse_key", [false, false, true]),
];
const HELD_FILES: [(&str, [bool; 3]); 1] = [(RELEASES_HELD, [true, true, true])];

/// What [`seed_releases`] put on twin B: `[live, ended]`, as stored and as canaries (item, key0, key1 of each).
struct Seeded {
    rows: [String; 2],
    markers: Vec<Vec<u8>>,
    /// The ended release's last live millisecond.
    end: i64,
}

impl Seeded {
    /// Twin `i`'s files hold exactly what they must: filled ones each canary of their own, the others none.
    fn check_files(
        &self,
        i: usize,
        c: &support::Cluster,
        cut: &str,
        files: &[(&str, [bool; 3])],
        filled: bool,
    ) {
        let mut sql = c.sql("postgres");
        for (relation, held) in files {
            let path: String = sql
                .query_one(
                    "SELECT pg_relation_filepath($1::text::regclass)",
                    &[relation],
                )
                .unwrap()
                .get(0);
            let bytes = std::fs::read(c.folder.join("data").join(path)).unwrap();
            let found: Vec<bool> = self
                .markers
                .iter()
                .map(|m| memchr::memmem::find(&bytes, m).is_some())
                .collect();
            println!("c8_twin_release_file cut={cut} twin={i} file={relation} found={found:?}");
            let expected: Vec<bool> = held.repeat(2).iter().map(|h| *h && filled).collect();
            assert!(found == expected, "twin {i} at {cut}: {relation}: canaries");
        }
    }

    /// Twin `i` after the crash at `cut` and the engine's own redo: the durable marker's phase decides which of the two
    /// tables has the rows (B only), by SQL and in their files. PostgreSQL's recovery ends with a checkpoint, so the
    /// files are current. The log may still hold records from before the restart, so its hits are only recorded.
    fn check_cut(&self, i: usize, c: &support::Cluster, cut: &str) {
        let mut sql = c.sql("postgres");
        let marker = durable(&mut sql).marker;
        let (mutable, held) = match marker {
            (0, 0) | (5, 1) => (true, false),
            (5, 2) | (5, 4) => (true, true),
            (5, 3) => (false, true),
            other => panic!("twin {i} at {cut}: marker {other:?}"),
        };
        assert!(
            marker_at(cut).is_none_or(|expected| marker == expected),
            "twin {i} at {cut}: the marker"
        );
        let mut both = self.rows.to_vec();
        both.sort();
        for (table, filled) in [(RELEASES_TABLE, mutable), (RELEASES_HELD, held)] {
            let rows: Vec<String> = release_rows(&mut sql, table).into_keys().collect();
            let expected: &[String] = if i == 1 && filled { &both } else { &[] };
            println!(
                "c8_twin_release_rows cut={cut} twin={i} marker={marker:?} table={table} rows={}",
                rows.len()
            );
            assert!(rows == expected, "twin {i} at {cut}: {table}: rows");
        }
        drop(sql);
        self.check_files(i, c, cut, &MUTABLE_FILES, i == 1 && mutable);
        self.check_files(i, c, cut, &HELD_FILES, i == 1 && held);
        let log = scanner::scan_wal(&c.folder, &self.markers);
        println!("c8_twin_release_log cut={cut} twin={i} after_redo={log:?}");
    }

    /// Both live clusters at the ended release's deadline (its end, plus one millisecond, plus `R_res`): no byte of it in
    /// any file, the log and the server log included. The crash captures' copies lie outside the clusters. Controls:
    /// a catalog name, found in both, and the live release, found in B only.
    /// The scan cannot name a short piece of a canary in the log, so every segment up to `logs` (each twin's, when the
    /// recovery had emptied the tables of the ended release for good) must be gone as well.
    fn check_residue(&self, p: &Pair, logs: &[Option<String>; 2]) {
        assert_eq!(
            p.run.generations[0].cut, self.end,
            "the first crash's cut is the ended release's last millisecond"
        );
        assert_eq!(
            p.now as i64,
            self.end + 1 + R_RES_MS,
            "the recovery ran at the deadline"
        );
        let mut tokens = self.markers.clone();
        tokens.push(b"bootstrap_releases_reverse_key".to_vec());
        for (i, c) in [&p.a, &p.b].into_iter().enumerate() {
            let hits = scanner::scan(&c.folder, &tokens);
            let log = scanner::scan_wal(&c.folder, &self.markers);
            println!(
                "c8_twin_release_residue twin={i} end={} now={} all={hits:?} log={log:?}",
                self.end, p.now
            );
            assert!(hits[6] > 0, "twin {i}: the scan's own control");
            let last = logs[i].as_ref().expect("I7 phase 5 was observed");
            assert!(
                scanner::log_is_newer(&c.folder, last),
                "twin {i}: a log segment from before the ended release was gone remains"
            );
            assert!(
                hits[..3].iter().all(|n| (*n > 0) == (i == 1)),
                "twin {i}: the live release's bytes"
            );
            assert_eq!(
                hits[3..6],
                [0, 0, 0],
                "twin {i}: bytes of the ended release remain at its deadline"
            );
        }
    }
}

/// Twin `i`'s releases after a recovery at relay time `t`: no row added or altered, gone exactly if ended by `t`, none
/// left in holding. With `seeded` (`[live, ended]`, on B only), no pass of phase 4 restored the ended row.
fn check_releases(
    i: usize,
    sql: &mut postgres::Client,
    before: &std::collections::BTreeMap<String, i64>,
    t: i64,
    recovery: &Recovery,
    seeded: Option<&[String; 2]>,
) {
    let kept = release_rows(sql, RELEASES_TABLE);
    assert!(
        kept.keys().all(|row| before.contains_key(row)),
        "twin {i}: a release row was added or changed"
    );
    assert!(
        before
            .iter()
            .all(|(row, e)| kept.contains_key(row) == (*e >= t)),
        "twin {i}: a live release row was lost or an ended one kept"
    );
    assert!(
        release_rows(sql, RELEASES_HELD).is_empty(),
        "twin {i}: a release row stayed in holding"
    );
    let Some([live, ended]) = seeded else {
        return;
    };
    assert!(
        !kept.contains_key(ended),
        "twin {i}: the ended release remains"
    );
    let expected: &[String] = if i == 0 {
        &[]
    } else {
        std::slice::from_ref(live)
    };
    assert!(
        !recovery.restored.is_empty(),
        "twin {i}: I7 phase 4 not observed"
    );
    assert!(
        recovery.restored.iter().all(|rows| rows == expected),
        "twin {i}: phase 4 restored an ended release or lost the live one"
    );
}

/// What one twin's completing recovery showed: the durable state it started from (after the last crash and the
/// engine's own redo), every point it passed, and whether serving was open at any of them.
#[derive(Default)]
struct Recovery {
    interrupted: Option<Durable>,
    reservation: Option<(i64, i64)>,
    /// The FIFO head (slot, FIFO number) the completing recovery starts from, and its heap bytes.
    head: Option<(i32, i64)>,
    head_heap: Option<i64>,
    /// The newest map's RETIRING slot, if any, and its index's relfilenumber.
    retiring_id: Option<i32>,
    retiring_index: Option<i64>,
    points: Vec<&'static str>,
    open: bool,
    /// [`RELEASES`]: the mutable release rows at each pass of I7 phase 4, right after its commit.
    restored: Vec<Vec<String>>,
    /// [`RELEASES`]: the log segment written at the last pass of I7 phase 5, the end of that table's rebuild. Both of
    /// its files are new then, so no later record holds bytes of the ended release.
    log: Option<String>,
}

type Watch = Rc<RefCell<[Recovery; 2]>>;

/// Observe both twins' completing recovery ([`Pair::recovery_watch`]); with `releases`, also what phase 4 of I7
/// restored.
fn watch(p: &mut Pair, releases: bool) -> Watch {
    let out: Watch = Rc::default();
    let ends = [twin::Endpoint::of(&p.a), twin::Endpoint::of(&p.b)];
    let o = out.clone();
    p.recovery_watch = Some(Box::new(move |twin: &'static str, m: &Maintenance| {
        let i = usize::from(twin == "b");
        let mut sql = ends[i].sql();
        {
            let head = free_head(&mut sql);
            let head_heap = heap_bytes(&mut sql, head.0);
            let mut w = o.borrow_mut();
            w[i] = Recovery {
                interrupted: Some(durable(&mut sql)),
                reservation: Some(reservation(&mut sql)),
                head: Some(head),
                head_heap: Some(head_heap),
                retiring_id: retiring_slot(&mut sql),
                retiring_index: retiring_slot(&mut sql).map(|s| index_file(&mut sql, s)),
                ..Recovery::default()
            };
        }
        drop(sql);
        let gate = m.gate().clone();
        let o = o.clone();
        let end = ends[i].clone();
        let hook: crash::Hook = Box::new(move |point| {
            if releases && point == "mutable.bootstrap_releases.phase4" {
                let rows = release_rows(&mut end.sql(), RELEASES_TABLE);
                o.borrow_mut()[i].restored.push(rows.into_keys().collect());
            }
            if releases && point == "mutable.bootstrap_releases.phase5" {
                let log = scanner::log_now(&mut end.sql());
                o.borrow_mut()[i].log = Some(log);
            }
            let mut w = o.borrow_mut();
            w[i].points.push(point);
            if gate.is_open() {
                w[i].open = true;
            }
            Act::Go
        });
        hook
    }));
    out
}

/// A pair after startup with the round-0 canaries, attribution on, run to round `pre`.
fn pair(name: &str, pre: u64) -> Pair {
    pair_at(name, pre, 0)
}

/// [`pair`], with relay time starting `age` ms later than usual.
fn pair_at(name: &str, pre: u64, age: i64) -> Pair {
    let mut p = Pair::new(name);
    p.now += age as u64;
    p.host.step_wall(p.now as i64);
    p.startup();
    p.inject(0);
    p.attribution(true);
    p.rounds_to(pre, LOAD_PER_ROUND);
    p.admit_load(LOAD_PER_ROUND);
    p
}

const CRASH_OK: [&str; 6] = [
    "comparison",
    "raw_l_a",
    "raw_l_b",
    "physical_a",
    "physical_b",
    "crash_gate",
];

/// Every check passes, with the crash claim; for a point inside a block, its interrupted block owns decoded WAL in
/// both captures.
fn crash_expect(in_block: bool) -> J {
    let mut e = expect(&[], &CRASH_OK, &[]);
    if in_block {
        if let J::O(fields) = &mut e {
            fields.push(("interrupted_block".to_owned(), J::B(true)));
        }
    }
    e
}

/// The binding's result of the run's latest sample labelled `label` (for the report's per-page counts).
fn result_path(p: &Pair, label: &str) -> std::path::PathBuf {
    let mut dirs: Vec<_> = std::fs::read_dir(&p.run.root)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|d| {
            d.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(&format!("-{label}")))
        })
        .collect();
    dirs.sort();
    dirs.pop().unwrap().join("result.json")
}

// A case's flags.

/// The last step's point fires inside a block (`crash::active_block` set): require `interrupted_block`.
const BLOCK: u16 = 1;
/// Reservation crashes (design 5.3 round 3): the last crash left the durable reservation unburned, and the recovery
/// distance stays at most `2^20 + R + 64` (`xid::DISTANCE_MAX`), on both twins, with the same reservation.
const BOUND: u16 = 2;
/// Run on to the round-0 abort and expiry deadlines and sample there too (cases whose crash touches messages, slots or
/// the record: the reservation, move, last canonicalization step, final record, replay and chain cases).
const DEADLINE_SAMPLE: u16 = 4;
/// C8TWIN-D2, a second crash inside the startup head canonicalization before its Tm committed: the completing
/// recovery starts from the same FIFO head as before the first crash.
const SAME_HEAD: u16 = 8;
/// The same after Tm committed: the head moved to the FIFO tail, and the completing recovery canonicalizes the next.
const NEXT_HEAD: u16 = 16;
/// C8D2-ASTRA-06 (`move_in_t1`): after T1's redo only B's FIFO head holds the aborted copy (A's T1 copied nothing).
const B_DIRTY_HEAD: u16 = 32;
/// C8D2-ASTRA-03: the second crash interrupts the re-entry of the same RETIRING slot the first crash left, on both
/// twins.
const SAME_RETIRING: u16 = 64;
/// C8D2-ASTRA-04 (design 5.3): a miss deadline passes during the crash (relay time advances past `D` before the
/// completing recovery), so recovery counts `missed + 1` exactly once.
const MISS: u16 = 128;
/// C8D2-ASTRA-04 (a catch-up's second segment): relay time advances a day before the crashed round, so its catch-up
/// needs more than one XID segment.
const SUSPEND: u16 = 256;
/// C8D2-ASTRA-10 (design 5.3): before the crash the pair has an existing miss and a forward wall-clock step already
/// adopted by a round (C8 part 1's `prepared` state), and the clock high-water mark survives recovery.
const PRIOR: u16 = 512;
/// MR-SOL-07: twin B also holds two releases at the crash, one without an end and one whose last live millisecond is
/// the crashed round's cut. With [`MISS`] the completing recovery then runs after its end and at its `R_res` deadline.
const RELEASES: u16 = 1024;
/// C8D2-ASTRA-08: a mid-burn crash; after redo each twin's NextXID is still below the burn's target (the burn did not
/// finish before the engine stopped).
const BURN: u16 = 2048;
/// C8TWIN-D2 r2: the cut lies inside an uncommitted catalog-writing transaction (Tr's REINDEX). Each twin makes every
/// WAL record inserted so far durable before the immediate stop (`Pair::quiesce`), so the crash state does not depend on
/// how far each WAL writer had flushed (the `canon.in_Tr` step only; C8T-ASTRA-14): otherwise redo can replay part of
/// the aborted REINDEX in one twin only, and the
/// later cleanup leaves a different catalog-index page layout and an index FSM fork there (r2-twin: B only).
const QUIESCE: u16 = 4096;
/// E1-opus-03 (with `PRIOR`): the prior forward wall step is 10 s, above the drift tolerance after an hour (τ = 2 s +
/// 3.6 s), so the adopting round counts a clock anomaly; the crash then carries a durable count above zero, and
/// recovery must neither drop nor reset it (the A4-astra-02 / FIX-E class). Without it the 1,234 ms step stays inside
/// τ and every twin case enters its crash with no anomaly.
const ANOMALY: u16 = 8192;

/// An I7 row lives at least 31 days from its release ([`RELEASES`]): relay time starts this much later.
const RELEASE_AGE: i64 = 32 * twin_pair::DAY;

/// A release row's key as its heap and index tuples hold it: the end of the queue, seven bytes of padding (the queue
/// is stored with a one-byte header and the sequence is 8-byte aligned) and the sequence. I4 and I10 rows, which also
/// hold the queue, do not have this layout.
fn release_key(queue: &[u8], seq: i64) -> Vec<u8> {
    let mut key = queue[20..].to_vec();
    key.extend([0; 7]);
    key.extend(seq.to_le_bytes());
    key
}

/// Give twin B one release (both mirrors and their A.2), bound to its own relationship with random identities. The
/// signature bytes are random, as the relay does not check them, and carry the canary. Returns the stored row.
fn seed_release(p: &mut Pair, group: &'static str, seqs: [i64; 2], end: Option<i64>) -> String {
    let released_at = twin_pair::T0;
    let id = || -> [u8; 32] { scanner::random(32).try_into().unwrap() };
    let (accounts, queues, contexts) = ([id(), id()], [id(), id()], [id(), id()]);
    let direction = |i: usize| Direction {
        route: id(),
        queue: queues[i],
        sender: accounts[1 - i],
        recipient: accounts[i],
        retention_ms: twin_pair::LOAD_MS as u64,
        context: contexts[i],
        item: [6; 48],
        key_id: [7; 32],
        indices: [0; 2],
        direction: [0x8300, 0x8301][i],
    };
    let device = |i: usize| Device {
        device: id(),
        account: accounts[i],
        generation: 2,
        enrolled_after: 0,
    };
    p.sb.provision_pair((&direction(0), &device(0)), (&direction(1), &device(1)))
        .unwrap_or_else(|_| panic!("release provisioning failed"));
    // A.2 of P1's BOOTSTRAP, published on the forward direction's context.
    let mut b = SelectedWireProfile::TUPLE.to_vec();
    b.extend(contexts[0]);
    b.extend(0x8201u16.to_be_bytes());
    b.extend(0x9000u16.to_be_bytes());
    for n in [0, 0, released_at] {
        b.extend(n.to_be_bytes());
    }
    b.extend(1u16.to_be_bytes());
    b.extend(1u64.to_be_bytes());
    b.extend(id());
    b.extend(scanner::random(1_216 + 3 * 48));
    for _ in 0..3 {
        b.extend(1u16.to_be_bytes());
    }
    b.extend(id());
    let core = Core::decode(Kind::ReleaseItemCore, &b, boundary())
        .unwrap_or_else(|_| panic!("release core"));
    let mut framed = vec![0; b.len() + 28];
    let framed_len = core
        .encode_digest_into(&mut framed)
        .unwrap_or_else(|_| panic!("release digest frame"));
    assert_eq!(framed_len, framed.len());
    let digest = storage::final_digest(&framed);
    let canary = scanner::random(24);
    b.extend(1u16.to_be_bytes());
    b.extend(scanner::random(64));
    b.extend(2u16.to_be_bytes());
    b.extend(&canary);
    b.extend(scanner::random(3_309 - 24));
    b.extend([1; 48]); // `sealed` writes the digest
    let item = object(Kind::ReleaseItem, &b).unwrap_or_else(|_| panic!("release item"));
    let item = suite::sealed(item);
    let marker = |i: usize| {
        let mut b = SelectedWireProfile::TUPLE.to_vec();
        b.extend(contexts[i]);
        b.extend(seqs[i].to_be_bytes());
        b.extend(0x9010u16.to_be_bytes());
        b.extend(0x8201u16.to_be_bytes());
        b.extend(digest);
        b.extend(0u64.to_be_bytes());
        b.extend(released_at.to_be_bytes());
        object(Kind::ReleaseMarker, &b).unwrap_or_else(|_| panic!("release marker"))
    };
    let mut sql = p.b.sql("postgres");
    let mut tx = sql.transaction().unwrap();
    tx.query_one("SELECT pg_advisory_xact_lock(684614)", &[])
        .unwrap();
    for i in [0, 1] {
        // A sender's later envelope at the head, and its reader's cursor there: ordinals 1 and 2.
        let (queue, head, ordinal) = (&queues[i][..], seqs[i] + 1, 1 + i as i64);
        for statement in [
            "UPDATE relay.directions SET seq=$2,ordinal=$3 WHERE queue=$1",
            "UPDATE relay.entitlements SET cursor_seq=$2,cursor_ordinal=$3 WHERE queue=$1",
        ] {
            let n = tx.execute(statement, &[&queue, &head, &ordinal]).unwrap();
            assert_eq!(n, 1);
        }
    }
    let row: String = tx
        .query_one(
            "INSERT INTO relay.bootstrap_releases AS x VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING x::text",
            &[
                &&queues[0][..],
                &seqs[0],
                &marker(0),
                &&queues[1][..],
                &seqs[1],
                &marker(1),
                &item,
                &(released_at as i64),
                &end,
            ],
        )
        .unwrap()
        .get(0);
    tx.commit().unwrap();
    drop(sql);
    p.b_transaction();
    // Live canaries must stay in B's relation files; ended ones must be gone `R_res` after the end. The key canaries
    // are in the heap and in one index each.
    for (what, marker) in [
        ("item", canary),
        ("key0", release_key(&queues[0], seqs[0])),
        ("key1", release_key(&queues[1], seqs[1])),
    ] {
        p.run.canaries.push(twin::Canary {
            label: format!("release-{group}-{what}"),
            group,
            marker,
            kind: if end.is_some() { "expiry" } else { "admission" },
            at: end.map_or(released_at as i64, |e| e + 1),
            residual: R_RES_MS,
        });
    }
    row
}

/// [`RELEASES`] on B: the live row and the one that ends with the crashed round's cut. Before the crash every canary is
/// in B's log, in its mutable heap and in its own index, and in no release file of A or of holding (positive control).
fn seed_releases(p: &mut Pair) -> Seeded {
    assert_eq!(
        p.mb.relay_time().unwrap(),
        p.now as i64,
        "the crashed round's cut is the next window"
    );
    let end = p.now as i64 + twin_pair::W as i64;
    let live = seed_release(p, "live", [0x0102_0301, 0x0102_0302], None);
    let ended = seed_release(p, "expired", [0x0102_0303, 0x0102_0304], Some(end));
    let markers: Vec<Vec<u8>> = p
        .run
        .canaries
        .iter()
        .filter(|c| c.label.starts_with("release-"))
        .map(|c| c.marker.clone())
        .collect();
    assert_eq!(markers.len(), 6);
    let log = scanner::scan_wal(&p.b.folder, &markers);
    assert!(log.iter().all(|n| *n > 0), "seeded: B's log");
    p.b.sql("postgres").batch_execute("CHECKPOINT").unwrap();
    let seeded = Seeded {
        rows: [live, ended],
        markers,
        end,
    };
    for (i, c) in [&p.a, &p.b].into_iter().enumerate() {
        seeded.check_files(i, c, "seeded", &MUTABLE_FILES, i == 1);
        seeded.check_files(i, c, "seeded", &HELD_FILES, false);
    }
    seeded
}

/// How a case's crashes run: the rounds before the crashed operation, the steps of [`Pair::crash_chain`], and its
/// flags.
struct Case {
    name: &'static str,
    pre: u64,
    steps: &'static [(&'static str, CrashOp)],
    flags: u16,
}

/// Per twin, after the first crash's redo: the RETIRING slot and its index file, if any, and NextXID.
type AfterFirst = [Option<(Option<(i32, i64)>, i64)>; 2];

/// One twin-crash case (module docs).
fn run(case: &Case) {
    run_with(case, |_| Box::new(|| ()));
}

/// [`run`] with `setup` on the pair just before the crash (after its rounds); the callback it returns runs right after
/// the crash chain (before the assertions).
fn run_with(case: &Case, setup: impl FnOnce(&mut Pair) -> Box<dyn FnOnce()>) {
    let with_releases = case.flags & RELEASES != 0;
    let mut p = pair_at(case.name, case.pre, i64::from(with_releases) * RELEASE_AGE);
    // C8T-ASTRA-14: only the resolved canon.in_Tr cut is quiesced; an earlier step of a chain keeps its ordinary stop.
    p.quiesce_point = (case.flags & QUIESCE != 0).then_some("canon.in_Tr");
    if case.flags & PRIOR != 0 {
        // An hour passes without a round (the deadline is missed) and the wall clock steps forward; the next round
        // counts the miss and adopts the step.
        p.now += 3_600_001;
        p.host.advance(3_600_001);
        let step = if case.flags & ANOMALY != 0 {
            10_000
        } else {
            1_234
        };
        p.host.step_wall(p.host.wall() + step);
        assert!(
            p.tick(),
            "the round after the missed deadline and the clock step"
        );
        p.admit_load(LOAD_PER_ROUND);
    }
    if case.flags & SUSPEND != 0 {
        p.now += twin_pair::DAY as u64;
        p.host.advance(twin_pair::DAY);
    }
    let seeded = with_releases.then(|| Rc::new(seed_releases(&mut p)));
    let after_crash = setup(&mut p);
    let (first, last) = (case.steps[0].0, case.steps[case.steps.len() - 1].0);
    let before = [
        durable(&mut p.a.sql("postgres")),
        durable(&mut p.b.sql("postgres")),
    ];
    assert_eq!(before[0], before[1], "the twins diverged before the crash");
    if case.flags & PRIOR != 0 {
        assert!(before[0].missed > 0, "the fixture has an existing miss");
    }
    if case.flags & ANOMALY != 0 {
        assert!(
            before[0].anomalies > 0,
            "the crash carries a counted clock anomaly"
        );
    }
    let digest = [
        mutable_digest(&mut p.a.sql("postgres")),
        mutable_digest(&mut p.b.sql("postgres")),
    ];
    let replay = [
        replay_rows(&mut p.a.sql("postgres")),
        replay_rows(&mut p.b.sql("postgres")),
    ];
    let releases = [&p.a, &p.b].map(|c| release_rows(&mut c.sql("postgres"), RELEASES_TABLE));
    let returned = [p.ma.relay_time().unwrap(), p.mb.relay_time().unwrap()];
    let heads = [
        free_head(&mut p.a.sql("postgres")),
        free_head(&mut p.b.sql("postgres")),
    ];
    assert_eq!(
        heads[0], heads[1],
        "the twins' FIFO heads differ before the crash"
    );
    let w = watch(&mut p, seeded.is_some());
    if case.flags & MISS != 0 {
        p.recovery_advance = 3_600_001;
    }
    // After the first crash's redo: the RETIRING slot and its index file (C8D2-ASTRA-03), and NextXID (-08).
    let after_first: Rc<RefCell<AfterFirst>> = Rc::default();
    {
        let seen = after_first.clone();
        let (releases, steps) = (seeded.clone(), case.steps);
        p.step_watch = Some(Box::new(
            move |k: usize, a: &support::Cluster, b: &support::Cluster| {
                if let Some(releases) = &releases {
                    for (i, c) in [a, b].into_iter().enumerate() {
                        releases.check_cut(i, c, steps[k].0);
                    }
                }
                if k == 0 {
                    let mut w = seen.borrow_mut();
                    for (i, c) in [a, b].into_iter().enumerate() {
                        let mut sql = c.sql("postgres");
                        let retiring =
                            retiring_slot(&mut sql).map(|s| (s, index_file(&mut sql, s)));
                        w[i] = Some((retiring, next_xid(&mut sql)));
                    }
                }
            },
        ));
    }
    p.burn_cuts.clear();
    p.crash_chain(case.steps);
    p.step_watch = None;
    after_crash();
    p.recovery_watch = None;
    assert_eq!(p.run.generations.len(), case.steps.len());
    let recovery = w.borrow();
    let mut after = Vec::new();
    for (i, (c, m)) in [(&p.a, &p.ma), (&p.b, &p.mb)].into_iter().enumerate() {
        let r = &recovery[i];
        let interrupted = r.interrupted.expect("the recovery watch ran");
        assert!(!r.open, "serving opened during recovery (twin {i})");
        assert!(m.healthy(), "twin {i} not healthy after recovery");
        assert!(
            m.layout_report().is_some_and(|l| l.clean()),
            "twin {i}: layout not clean after recovery"
        );
        assert!(
            m.relay_time().unwrap() >= returned[i],
            "relay time went back"
        );
        assert_eq!(
            interrupted.seq,
            before[i].seq + i64::from(first == "final.after_commit"),
            "twin {i}: the interrupted record"
        );
        if interrupted.marker.0 > 0 {
            let table = sigrelay_relay_postgres::REWRITE[(interrupted.marker.0 - 1) as usize];
            let expected = format!("mutable.{table}.phase{}", interrupted.marker.1 + 1);
            assert_eq!(
                r.points.iter().find(|q| q.starts_with("mutable.")).copied(),
                Some(expected.as_str()),
                "twin {i}: the marker did not resume exactly"
            );
        }
        // C8TWIN-D2: the completing recovery's item 0 canonicalized every RETIRING slot and then the FIFO head once,
        // whatever its sizes.
        assert_eq!(
            item0_canonicalizations(&r.points),
            usize::try_from(interrupted.retiring).unwrap() + 1,
            "twin {i}: item 0's canonicalizations"
        );
        let head = r.head.expect("the recovery watch ran");
        if case.flags & SAME_HEAD != 0 {
            assert_eq!(head, heads[i], "twin {i}: the same head before Tm");
        }
        if case.flags & NEXT_HEAD != 0 {
            assert_ne!(head.0, heads[i].0, "twin {i}: the next head after Tm");
        }
        if let Some(expected) = marker_at(last) {
            assert_eq!(
                interrupted.marker, expected,
                "twin {i}: the durable marker at the named cut"
            );
        }
        if case.flags & B_DIRTY_HEAD != 0 {
            let bytes = r.head_heap.expect("the recovery watch ran");
            if i == 0 {
                assert_eq!(bytes, 0, "twin A: its T1 copied nothing into the head");
            } else {
                assert!(bytes > 0, "twin B: its aborted T1 copy extended the head");
            }
        }
        let redone = after_first.borrow()[i].expect("the step watch ran");
        if case.flags & SAME_RETIRING != 0 {
            // C8D2-ASTRA-03: the same RETIRING slot, and its index rebuilt since the first crash: the second crash
            // came after that slot's own Tr (fixed labels; no identifiers printed).
            let (slot, index) = redone.0.expect("the first crash left a RETIRING slot");
            assert!(
                r.retiring_id == Some(slot),
                "twin {i}: the second crash is inside the same slot's re-entry"
            );
            assert!(
                r.retiring_index != Some(index),
                "twin {i}: that slot's index was rebuilt by the second crash's Tr"
            );
        }
        if case.flags & BURN != 0 {
            let [_, _, target] = p.burn_cuts[i];
            assert!(
                redone.1 < target,
                "twin {i}: the burn had not reached its target at the crash"
            );
        }
        let mut sql = c.sql("postgres");
        let now = durable(&mut sql);
        assert_eq!(
            now.seq,
            interrupted.seq + 1,
            "twin {i}: one final commit by recovery"
        );
        // C8D2-ASTRA-09: a suspension's deadline is counted by the crashed operation itself, before the cut.
        let before_cut = before[i].missed + i64::from(case.flags & SUSPEND != 0);
        assert_eq!(
            interrupted.missed, before_cut,
            "twin {i}: missed at the interruption"
        );
        let missed = before_cut + i64::from(case.flags & MISS != 0);
        assert_eq!(now.missed, missed, "twin {i}: the deadline counted once");
        assert_eq!(
            (now.marker, now.round_tables, now.map_tables, now.retiring),
            ((0, 0), 1, 1, 0),
            "twin {i}: marker, pair authority or RETIRING after recovery"
        );
        assert!(
            mutable_digest(&mut sql) == digest[i],
            "twin {i}: mutable contents changed"
        );
        // Replay: no row added or altered; a row is gone only if it had expired by the recovered relay time (the
        // rounds' sweep), never a live one (the marker resume's replay copy keeps every row live at its cut).
        let (rows, t) = (replay_rows(&mut sql), m.relay_time().unwrap());
        assert!(
            rows.iter().all(|(row, e)| replay[i].get(row) == Some(e)),
            "twin {i}: a replay row was added or changed"
        );
        assert!(
            replay[i]
                .iter()
                .all(|(row, e)| rows.contains_key(row) || *e < t),
            "twin {i}: a live replay row was lost"
        );
        // Releases likewise (one lifetime for both mirrors).
        let seeded_rows = seeded.as_ref().map(|s| &s.rows);
        check_releases(i, &mut sql, &releases[i], t, r, seeded_rows);
        // C8D2-ASTRA-10: the clock high-water mark never goes back and recovery adds no anomaly.
        assert!(
            now.hw_t >= before[i].hw_t && now.hw_w >= before[i].hw_w,
            "twin {i}: the clock high-water mark went back"
        );
        assert_eq!(
            now.anomalies, before[i].anomalies,
            "twin {i}: a clock anomaly in recovery"
        );
        after.push((interrupted, now, r.reservation));
    }
    assert_eq!(
        after[0].0, after[1].0,
        "the twins' interrupted states differ"
    );
    assert_eq!(
        recovery[0].head, recovery[1].head,
        "the twins' interrupted heads differ"
    );
    assert_eq!(
        recovery[0].retiring_id, recovery[1].retiring_id,
        "the twins' interrupted RETIRING slots differ"
    );
    if case.flags & BOUND != 0 {
        let ends: Vec<_> = after.iter().map(|(_, _, r)| r.unwrap()).collect();
        for (i, (end, next)) in ends.iter().copied().enumerate() {
            // C8D2-ASTRA-11: recovery's first target is att_end + MARGIN; its distance from NextXID is the bound.
            let first = end.checked_add(i64::try_from(MARGIN).unwrap()).unwrap();
            assert!(
                next < end - i64::try_from(MARGIN).unwrap(),
                "twin {i}: the reservation did not survive the crash"
            );
            assert!(
                first.checked_sub(next).unwrap() <= i64::try_from(DISTANCE_MAX).unwrap(),
                "twin {i}: unbounded recovery distance {}",
                end - next
            );
        }
        assert_eq!(ends[0].0, ends[1].0, "the twins' reservations differ");
    }
    assert_eq!(after[0].1, after[1].1, "the twins' recovered states differ");
    let logs = [0, 1].map(|i: usize| recovery[i].log.clone());
    drop(recovery);
    let due = p.run.due_canaries("expired", p.now as i64);
    let due = due.filter(|c| c.label.starts_with("release-")).count();
    assert!(seeded.is_none() || due == 3, "the ended release is due now");
    if let Some(s) = &seeded {
        s.check_residue(&p, &logs);
    }
    let label = format!("recovered-{}", last.replace('.', "-"));
    p.sample(
        &label,
        Some(crash_expect(case.flags & BLOCK != 0)),
        Vec::new(),
    );
    println!(
        "c8_twin_case name={} generations={} flags={} result={}",
        case.name,
        p.run.generations.len(),
        case.flags,
        result_path(&p, &label).display()
    );
    // The next round succeeds on both twins with identical positions (`Pair::tick`).
    let next = p.round + 1;
    p.rounds_to(next, LOAD_PER_ROUND);
    if case.flags & DEADLINE_SAMPLE != 0 {
        sample_deadlines(&mut p);
    }
}

/// Sample each deadline once. A crash spanning a deadline is checked at the first post-recovery round.
fn sample_deadlines(p: &mut Pair) {
    let required = [("aborted", "aborted-0"), ("expired", "expired-0")].map(|(group, label)| {
        let canary = p
            .run
            .canaries
            .iter()
            .find(|c| c.label == label)
            .unwrap_or_else(|| panic!("missing round-0 canary {label}"));
        (group, label, u64::try_from(canary.deadline()).unwrap())
    });
    let times: std::collections::BTreeSet<_> = required
        .iter()
        .map(|&(_, _, deadline)| deadline.max(p.now))
        .collect();
    for time in times {
        let windows = (time - p.now) / W;
        p.rounds_to(p.round + windows, LOAD_PER_ROUND);
        assert_eq!(p.now, time, "canary deadline must be on a round boundary");
        for (group, label, deadline) in required {
            if deadline <= time {
                assert!(
                    p.run
                        .due_canaries(group, time as i64)
                        .any(|c| c.label == label),
                    "physical probe at round {} is missing due {group} canary {label}",
                    p.round
                );
            }
        }
        p.sample(
            &format!("deadline-round-{}", p.round),
            Some(crash_expect(false)),
            Vec::new(),
        );
    }
}

macro_rules! cases {
    ($($name:ident: $pre:expr, $flags:expr, [$(($point:literal, $op:ident)),+ $(,)?];)*) => {
        $(
            #[test]
            #[ignore = "Long META042 C8 twin-crash case (design 5.3)"]
            fn $name() {
                run(&Case {
                    name: stringify!($name),
                    pre: $pre,
                    steps: &[$(($point, CrashOp::$op)),+],
                    flags: $flags,
                });
            }
        )*
    };
}

// Positions (probe of the pair's rounds, in the report): every round passes every round point; the reservation
// points and `burn.after` lie outside a block, every other round point inside one. `BLOCK` (the interrupted block
// owns decoded WAL) holds only after the block's first durable write: not at `canon.before_Td`, `final.before_commit`
// or `r1b.baseline_before_commit` (the hook binds the block, its start mark lies at the decoded end), and
// `r2.after_stale_record_q3` passes outside any block. In rounds 1 and 2 the first canonicalization is a move's old
// slot (after its T1); from round 3 the first is an expiry canonicalization. So `pre: 0` puts the crash in round 1,
// `pre: 2` in round 3. C7b's `oracle_defects` already has `move.after_T1` and the stale-map chain
// (`mappair.after_Q2`, then `r2.after_stale_map_q3`).

/// Long `postgres-twin-crash-blocks`: crashes inside a block's contents (moves, both canonicalization contexts,
/// mutable phases, the failure epilogue, and the second crashes inside those re-entries).
mod blocks {
    use super::*;
    cases! {
        // The failure epilogue: just before the per-block catalog VACUUM.
        block_before_catalog_vacuum: 2, BLOCK, [("block.before_catalog_vacuum", Tick)];
        // The failure epilogue's second catalog VACUUM (design 3.5; `twin::arm_epilogue_crash`): the block fails just
        // before its VACUUM, the epilogue's first VACUUM is cancelled, the crash comes while the second waits.
        epilogue_second_vacuum: 2, DEADLINE_SAMPLE, [("epilogue.second_vacuum", Tick)];
        // Move (round 1): in T1, at its result commit; then each canonicalization point of its old slot.
        // META042-C8-TWIN-T1 regression (C8TWIN-D2): only B's T1 copied rows, so only B's FIFO head holds aborted
        // tuples after redo; before D2 recovery canonicalized it in B alone ("recovery positions diverged"). Not
        // `BLOCK`: on the empty twin T1 need not write WAL before the crash.
        move_in_t1: 0, B_DIRTY_HEAD | DEADLINE_SAMPLE, [("move.in_T1", Tick)];
        move_commit_result: 0, BLOCK | DEADLINE_SAMPLE, [("move.commit_result", Tick)];
        move_canon_before_td: 0, BLOCK, [("canon.before_Td", Tick)];
        move_canon_after_td: 0, BLOCK, [("canon.after_Td", Tick)];
        move_canon_in_tr: 0, BLOCK | QUIESCE, [("canon.in_Tr", Tick)];
        move_canon_after_tr: 0, BLOCK, [("canon.after_Tr", Tick)];
        move_canon_after_tv: 0, BLOCK, [("canon.after_Tv", Tick)];
        move_canon_after_postcheck: 0, BLOCK, [("canon.after_postcheck", Tick)];
        // Mid-Tv of the old slot, before and after its truncation record (design 5.3; `twin::arm_tv_crash`).
        move_canon_tv_before_truncation: 0, BLOCK, [("tv.before_truncation", Tick)];
        move_canon_tv_after_truncation: 0, BLOCK | DEADLINE_SAMPLE, [("tv.after_truncation", Tick)];
        move_canon_after_tm: 0, BLOCK | DEADLINE_SAMPLE, [("canon.after_Tm", Tick)];
        // Expiry canonicalization (round 3), every point.
        canon_before_td: 2, 0, [("canon.before_Td", Tick)];
        canon_after_td: 2, BLOCK, [("canon.after_Td", Tick)];
        canon_in_tr: 2, BLOCK | QUIESCE, [("canon.in_Tr", Tick)];
        canon_after_tr: 2, BLOCK, [("canon.after_Tr", Tick)];
        canon_after_tv: 2, BLOCK, [("canon.after_Tv", Tick)];
        canon_after_postcheck: 2, BLOCK, [("canon.after_postcheck", Tick)];
        canon_after_tm: 2, BLOCK | DEADLINE_SAMPLE, [("canon.after_Tm", Tick)];
        // A second crash during recovery, inside the marker completion and the canonicalization re-entry of the same
        // slot (R2's stale-record completion is in `records`).
        second_crash_in_marker_completion: 2, BLOCK | PRIOR | MISS | DEADLINE_SAMPLE, [
            ("mutable.directions.phase3", Tick),
            ("mutable.directions.phase4", Recovery),
        ];
        // C8D2-ASTRA-03: inside a committed move's old-slot cleanup (round 1: the old slot is RETIRING durably), so the
        // recovery re-enters that slot first in item 0 and the second crash interrupts that same occupancy.
        second_crash_in_canonicalization_reentry: 0, BLOCK | SAME_RETIRING | DEADLINE_SAMPLE, [
            ("canon.after_Td", Tick),
            ("canon.after_Tr", Recovery),
        ];
    }
}

/// Long `postgres-twin-crash-records`: the reservation and burn, the sweep, both pairs, the final record, a fresh
/// startup, and the second crash in R2's stale-record completion.
mod records {
    use super::*;
    cases! {
        // XID reservation (round 3): before and after the segment-start pre-burn, right after the reservation commits
        // (before the in-gate burn), and after the burn reaches t_i.
        reservation_before_preburn: 2, 0, [("segment.before_preburn", Tick)];
        reservation_after_preburn: 2, 0, [("segment.after_preburn", Tick)];
        reservation_after_commit: 2, BOUND | DEADLINE_SAMPLE, [("reserve.after_commit", Tick)];
        burn_after: 2, 0, [("burn.after", Tick)];
        // Mid-burn (design 5.3, C8D2-ASTRA-04; `twin::arm_burn_crash`): each twin stops at its own NextXID strictly
        // inside the burn, so equal recovery positions show they depend on the crash point, not on how far it got.
        mid_preburn: 2, BURN, [("burn.mid_preburn", Tick)];
        mid_gate_burn: 2, BURN | BOUND | DEADLINE_SAMPLE, [("burn.mid_gate", Tick)];
        mid_segment_burn: 2, BURN | BOUND, [("burn.mid_segment", Tick)];
        // A catch-up's second segment (design 5.3, P0's f3-seg) has no twin case: the twin template's pool holds about
        // seven ACTIVE windows per class, so no attempt reaches a second XID segment (127 positions); C8 part 1's
        // `a_crash_in_the_second_segment_of_catch_up_recovers` (Full) covers it. Manager disposition requested.
        // The same reservation crash five times in a row: the first in a round, the next four in the recoveries.
        five_crashes_after_reservation: 2, BOUND | DEADLINE_SAMPLE, [
            ("reserve.after_commit", Tick),
            ("reserve.after_commit", Recovery),
            ("reserve.after_commit", Recovery),
            ("reserve.after_commit", Recovery),
            ("reserve.after_commit", Recovery),
        ];
        // The tick's sweep, before its commit.
        sweep_before_commit: 2, BLOCK, [("sweep.before_commit", Tick)];
        // Both pairs.
        mappair_after_q1: 2, BLOCK | PRIOR | MISS, [("mappair.after_Q1", Tick)];
        mappair_after_q3: 2, BLOCK | PRIOR | MISS, [("mappair.after_Q3", Tick)];
        roundpair_after_q1: 2, BLOCK | PRIOR | MISS, [("roundpair.after_Q1", Tick)];
        roundpair_after_q3: 2, BLOCK | PRIOR | MISS, [("roundpair.after_Q3", Tick)];
        // The final record transaction.
        final_before_commit: 2, DEADLINE_SAMPLE, [("final.before_commit", Tick)];
        final_after_commit: 2, BLOCK | DEADLINE_SAMPLE, [("final.after_commit", Tick)];
        // A fresh process's startup on running engines (after round 2): R1a, R1b's baseline, the initial sweep.
        startup_after_r1a: 2, DEADLINE_SAMPLE, [("startup.after_r1a", Startup)];
        // R1b's miss write (C8D2-ASTRA-10): after a day's suspension the fresh startup's R1b counts the deadline,
        // then the crash.
        startup_after_miss: 2, SUSPEND, [("r1b.after_miss", Startup)];
        startup_baseline_before_commit: 2, 0, [("r1b.baseline_before_commit", Startup)];
        startup_after_baseline: 2, 0, [("r1b.after_baseline", Startup)];
        startup_sweep_after_commit: 2, BLOCK, [("sweep.after_commit", Startup)];
        // A second crash during recovery in R2's stale-record completion (Q3); the marker completion and
        // canonicalization re-entry chains are in `blocks`.
        // C8D2-ASTRA-10: the stale map pair's Q3 likewise, with the prior miss, the adopted clock step and a deadline
        // passing during the crash (C7b's oracle_defects chain has none of these); E1-opus-03: here the step is a
        // counted anomaly, which recovery keeps.
        second_crash_at_stale_map_q3: 2, PRIOR | ANOMALY | MISS | DEADLINE_SAMPLE, [
            ("mappair.after_Q2", Tick),
            ("r2.after_stale_map_q3", Recovery),
        ];
        second_crash_at_stale_record_q3: 2, PRIOR | MISS | DEADLINE_SAMPLE, [
            ("roundpair.after_Q2", Tick),
            ("r2.after_stale_record_q3", Recovery),
        ];
    }

    /// An admission in flight on B at the crash (design 5.3 "an admission in flight", 3.12; the abort canary must be
    /// gone at its deadline): B's admission has inserted its rows (a checkpointed physical positive control) and waits
    /// uncommitted inside its transaction; both engines stop between operations (`CrashOp::Between`), and a deadline
    /// passes during the crash, so the recovered sample's physical probe requires the canary gone from every file.
    #[test]
    #[ignore = "Long META042 C8 twin-crash case (design 5.3)"]
    fn inflight_admission_leaves_no_canary_at_its_deadline() {
        run_with(
            &Case {
                name: "inflight_admission",
                pre: 2,
                steps: &[("admission.in_flight", CrashOp::Between)],
                flags: MISS,
            },
            |p| {
                use std::sync::{mpsc, Arc, Mutex};
                use std::time::Duration;
                let marker = scanner::random(24);
                let (inserted, at_insert) = mpsc::channel::<()>();
                let (release, released) = mpsc::channel::<()>();
                let (inserted, released) = (Mutex::new(inserted), Mutex::new(released));
                let mut s = p.serving();
                s.set_admission_hook(Some(Arc::new(
                    move |stage: sigrelay_relay_postgres::custody::Stage| {
                        if matches!(
                            stage,
                            sigrelay_relay_postgres::custody::Stage::Inserted { .. }
                        ) {
                            let _ = inserted.lock().unwrap().send(());
                            let _ = released
                                .lock()
                                .unwrap()
                                .recv_timeout(Duration::from_secs(120));
                        }
                        false
                    },
                )));
                let (token, deadline) = (marker.clone(), p.now + twin_pair::W);
                let admission = std::thread::spawn(move || {
                    twin_pair::admission(&mut s, LOAD.0, 199, &token, deadline).is_err()
                });
                at_insert
                    .recv_timeout(Duration::from_secs(60))
                    .expect("B's admission reached its inserted stage");
                p.b_transaction();
                p.b.sql("postgres").batch_execute("CHECKPOINT").unwrap();
                assert!(
                    scanner::scan(&p.b.folder, std::slice::from_ref(&marker))[0] > 0,
                    "in-flight admission physical positive control"
                );
                p.run.canaries.push(twin::Canary {
                    label: "in-flight".to_owned(),
                    group: "aborted",
                    marker,
                    kind: "abort",
                    at: p.now as i64,
                    residual: sigrelay_relay_postgres::round::clock::R_RES_MS,
                });
                Box::new(move || {
                    let _ = release.send(());
                    assert!(
                        admission.join().unwrap(),
                        "the in-flight admission failed with its engine"
                    );
                })
            },
        );
    }

    /// TWIN-BINDING-RECYCLE (private manager evidence, diagnosis): the recovery binding when the capture's
    /// last record was aborted at a WAL segment boundary. Recovery writes its overwrite record and end-of-recovery
    /// checkpoint in the next segment, and that checkpoint retires the aborted record's own segment (`wal_keep_size`
    /// 0, `wal_recycle` off), so the binding must not reread it. Separately authored crash and fault fixtures.
    mod recycle {
        use super::super::{support, twin};
        use std::path::{Path, PathBuf};
        use std::process::Command;

        /// The long page header (`SizeOfXLogLongPHD`) and the page flag recovery sets on its overwrite page.
        const LONG_HEADER: i64 = 40;
        const OVERWRITE_PAGE: u16 = 0x0008;
        const PAGE: usize = 8192;

        fn lsn(sql: &mut postgres::Client, query: &str) -> i64 {
            sql.query_one(query, &[]).unwrap().get(0)
        }

        /// A non-transactional logical message of `size` bytes (one WAL record); its end LSN.
        fn emit(sql: &mut postgres::Client, size: i64, flush: bool) -> i64 {
            let size = i32::try_from(size).unwrap();
            sql.query_one(
                "SELECT (pg_logical_emit_message(false, 'twin-binding-recycle', repeat('x', $1), $2) \
                 - '0/0'::pg_lsn)::int8",
                &[&size, &flush],
            )
            .unwrap()
            .get(0)
        }

        fn segment_name(timeline: i64, segno: i64, segment: i64) -> String {
            let per_id = 0x1_0000_0000_i64 / segment;
            format!("{timeline:08X}{:08X}{:08X}", segno / per_id, segno % per_id)
        }

        /// Crash `c` right after one record that starts in a segment and continues into the next, then make that
        /// continuation absent, as in the incident: the next segment and any later (preallocated) one are removed
        /// from the stopped twin, so only WAL up to the record's first piece remains. (Zero-filling the next segment
        /// instead would make `pg_waldump -p` take its segment size from a zero header.) Returns the armed crash (the
        /// flushed position before the record), the segment size, timeline and segment number.
        fn crash_across_a_segment_boundary(c: &support::Cluster) -> (twin::Armed, i64, i64, i64) {
            let mut sql = c.sql("postgres");
            let segment = lsn(
                &mut sql,
                "SELECT setting::int8 FROM pg_settings WHERE name = 'wal_segment_size'",
            );
            let timeline = lsn(
                &mut sql,
                "SELECT timeline_id::int8 FROM pg_control_checkpoint()",
            );
            // A fresh checkpoint: no later one (timed or by WAL volume) falls inside the positioning below.
            sql.batch_execute("CHECKPOINT").unwrap();
            let insert = "SELECT (pg_current_wal_insert_lsn() - '0/0'::pg_lsn)::int8";
            let before = loop {
                let at = lsn(&mut sql, insert);
                let left = segment - at % segment;
                if (8_192..=32_768).contains(&left) {
                    break at;
                }
                // Page headers add about 0.3 %: at most 1 MiB per filler keeps the margin.
                let size = if left < 8_192 {
                    left + 16_384
                } else {
                    (left - 16_384).min(1 << 20)
                };
                emit(&mut sql, size, false);
            };
            let flushed = lsn(
                &mut sql,
                "SELECT (pg_current_wal_flush_lsn() - '0/0'::pg_lsn)::int8",
            );
            let segno = before / segment;
            let end = emit(&mut sql, segment - before % segment + 65_536, true);
            assert_eq!(
                (end - 1) / segment,
                segno + 1,
                "fixture: the record did not cross the boundary"
            );
            drop(sql);
            let armed = twin::Armed::default();
            armed.min_end.set(flushed.min(before));
            let o = support::cluster_py_serial(&["stop", c.folder.to_str().unwrap(), "immediate"]);
            assert!(o.status.success(), "immediate stop failed");
            armed.fired.set(true);
            let wal = c.folder.join("data/pg_wal");
            let next = segment_name(timeline, segno + 1, segment);
            assert!(
                wal.join(&next).exists(),
                "fixture: the continuation segment was never written"
            );
            remove_segments_from(&wal, &next);
            (armed, segment, timeline, segno)
        }

        /// Remove every WAL segment file in `dir` named `first` or later (same timeline: names sort by number).
        fn remove_segments_from(dir: &Path, first: &str) {
            for e in std::fs::read_dir(dir).unwrap() {
                let name = e.unwrap().file_name().into_string().unwrap();
                if name.len() == 24 && name.as_str() >= first {
                    std::fs::remove_file(dir.join(name)).unwrap();
                }
            }
        }

        /// Integer fields of a JSON record written by the binding.
        fn fields(path: &Path, keys: &[&str]) -> Vec<i64> {
            let o = Command::new("python3")
                .arg("-I")
                .arg("-c")
                .arg("import json,sys; r=json.load(open(sys.argv[1])); print(' '.join(str(int(r[k])) for k in sys.argv[2:]))")
                .arg(path)
                .args(keys)
                .output()
                .unwrap();
            assert!(o.status.success(), "unreadable binding record");
            String::from_utf8(o.stdout)
                .unwrap()
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect()
        }

        /// The continuation arguments: timeline, segment size, decoded end, last record, missing page.
        struct Bound {
            binary: PathBuf,
            args: [i64; 5],
        }

        impl Bound {
            /// The helper's `--continuation` on `dir` with `args` changed by `change`: Ok(stdout) or Err(its last
            /// refusal label).
            fn run(
                &self,
                dir: &Path,
                change: impl FnOnce(&mut [i64; 5]),
            ) -> Result<String, String> {
                let mut args = self.args;
                change(&mut args);
                let o = Command::new(&self.binary)
                    .arg("--continuation")
                    .arg(dir)
                    .args(args.iter().map(i64::to_string))
                    .output()
                    .unwrap();
                let err = String::from_utf8_lossy(&o.stderr).into_owned();
                let label = err
                    .lines()
                    .rev()
                    .find(|l| l.contains("error:"))
                    .unwrap_or("")
                    .to_owned();
                if o.status.success() {
                    Ok(String::from_utf8(o.stdout).unwrap())
                } else {
                    Err(label)
                }
            }
        }

        /// A disposable copy of the restarted twin's pg_wal, changed by `edit`, the helper run with `change`.
        fn on_copy(
            bound: &Bound,
            wal: &Path,
            name: &str,
            edit: impl FnOnce(&Path),
            change: impl FnOnce(&mut [i64; 5]),
        ) -> Result<String, String> {
            let dir = bound.binary.with_file_name(format!("wal-{name}"));
            std::fs::create_dir_all(&dir).unwrap();
            for e in std::fs::read_dir(wal).unwrap() {
                let e = e.unwrap();
                if e.file_type().unwrap().is_file() {
                    std::fs::copy(e.path(), dir.join(e.file_name())).unwrap();
                }
            }
            edit(&dir);
            let result = bound.run(&dir, change);
            println!("u6_event twin_binding_recycle case={name} result={result:?}");
            std::fs::remove_dir_all(&dir).unwrap();
            result
        }

        fn crc32c(data: &[u8], mut crc: u32) -> u32 {
            for &b in data {
                crc ^= u32::from(b);
                for _ in 0..8 {
                    crc = if crc & 1 == 1 {
                        (crc >> 1) ^ 0x82F6_3B78
                    } else {
                        crc >> 1
                    };
                }
            }
            crc
        }

        /// Move the REDO of the checkpoint record at offset `at` of `file` by 8 and reseal its CRC (XLogRecord: total
        /// length 0, info 16, rmgr 17, CRC 20 over the data after the 24-byte header and then the header before it).
        fn shift_checkpoint_redo(file: &Path, at: usize, lsn: i64) {
            let mut bytes = std::fs::read(file).unwrap();
            let len = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
            assert!(
                at % PAGE + len <= PAGE,
                "fixture: the checkpoint record spans a page"
            );
            let record = &bytes[at..at + len];
            assert_eq!(
                (record[16] & 0xF0, record[17], record[24]),
                (0x00, 0, 0xFF),
                "fixture: not a checkpoint"
            );
            let crc = |r: &[u8]| !crc32c(&r[..20], crc32c(&r[24..], !0));
            assert_eq!(
                crc(record),
                u32::from_le_bytes(record[20..24].try_into().unwrap()),
                "fixture: CRC model"
            );
            assert_eq!(
                i64::from_le_bytes(record[26..34].try_into().unwrap()),
                lsn,
                "fixture: REDO is not its own"
            );
            bytes[at + 26..at + 34].copy_from_slice(&(lsn + 8).to_le_bytes());
            let sealed = crc(&bytes[at..at + len]);
            bytes[at + 20..at + 24].copy_from_slice(&sealed.to_le_bytes());
            std::fs::write(file, bytes).unwrap();
        }

        /// The incident's geometry, deterministically (`second_crash_at_stale_record_q3`, STORE L5 g3 and
        /// LISTENER-PROBE-RESET): the binding succeeds with the aborted record's segment already retired and binds
        /// at the missing page; wrong links, overwrite target, page and checkpoint and a genuinely missing or
        /// unreadable segment still refuse, a missing one with its name and errno.
        #[test]
        #[ignore = "Long TWIN-BINDING-RECYCLE recovery binding at a segment boundary"]
        fn binding_survives_the_retired_segment_of_an_aborted_boundary_record() {
            let c = support::Cluster::initialized();
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let root = PathBuf::from(std::env::var("SIGRELAY_TWIN_OUT").unwrap_or_else(|_| {
                concat!(env!("CARGO_TARGET_TMPDIR"), "/meta042-twin").to_owned()
            }))
            .join(format!("binding-recycle-{stamp}"));
            let mut run = twin::Run::new(root.clone());
            let (armed, segment, timeline, segno) = crash_across_a_segment_boundary(&c);
            let capture = run.capture(
                "recycle",
                &c,
                "a",
                &armed,
                "twin-binding.boundary",
                1,
                0,
                &[],
            );
            let f = fields(&capture, &["end", "last_record", "missing_contrecord"]);
            let (end, last, missing) = (f[0], f[1], f[2]);
            assert_eq!(
                (end / segment, missing),
                (segno, (segno + 1) * segment),
                "fixture: not the incident's geometry"
            );
            c.control("restart");
            let wal = c.folder.join("data/pg_wal");
            let (old, new) = (
                segment_name(timeline, segno, segment),
                segment_name(timeline, segno + 1, segment),
            );
            if wal.join(&old).exists() {
                twin::checkpoint(&c);
            }
            assert!(
                !wal.join(&old).exists(),
                "fixture: the aborted record's segment was not retired"
            );
            assert!(
                wal.join(&new).exists(),
                "fixture: the overwrite segment is missing"
            );
            run.verify_recovery(&capture, &c, "a");
            let bound_at = fields(
                &capture.with_file_name("recovery.json"),
                &["read_from", "overwrite_contrecord", "first_after_recovery"],
            );
            assert_eq!(
                &bound_at[..2],
                &[missing, missing + LONG_HEADER],
                "bound elsewhere than the missing page"
            );
            let checkpoint = bound_at[2];
            let bound = Bound {
                binary: root.join("wal_capture"),
                args: [timeline, segment, end, last, missing],
            };
            let refused = |r: Result<String, String>, label: &str| match r {
                Err(e) => assert!(e.contains(label), "refused with another label: {e}"),
                Ok(out) => panic!("accepted ({label}): {out}"),
            };
            let none = |_: &Path| {};
            let unchanged = |_: &mut [i64; 5]| {};
            on_copy(&bound, &wal, "control", none, unchanged).expect("the unchanged copy binds");
            refused(
                on_copy(&bound, &wal, "link", none, |a| a[3] += 8),
                "does not link to the capture's last record",
            );
            refused(
                on_copy(&bound, &wal, "target", none, |a| a[2] += 8),
                "recovery overwrote another record",
            );
            let page = |d: &Path| {
                let file = d.join(&new);
                let mut bytes = std::fs::read(&file).unwrap();
                let info = u16::from_le_bytes([bytes[2], bytes[3]]) & !OVERWRITE_PAGE;
                bytes[2..4].copy_from_slice(&info.to_le_bytes());
                std::fs::write(&file, bytes).unwrap();
            };
            refused(
                on_copy(&bound, &wal, "page", page, unchanged),
                "is not recovery's overwrite page",
            );
            let at = usize::try_from(checkpoint % segment).unwrap();
            assert_eq!(
                checkpoint / segment,
                segno + 1,
                "fixture: the checkpoint is in another segment"
            );
            let redo = |d: &Path| shift_checkpoint_redo(&d.join(&new), at, checkpoint);
            refused(
                on_copy(&bound, &wal, "checkpoint", redo, unchanged),
                "is not this recovery's",
            );
            // Genuinely missing: inside the scanned range (a later segment exists) it names the file and errno.
            let later = segment_name(timeline, segno + 2, segment);
            let hole = |d: &Path| {
                std::fs::remove_file(d.join(&new)).unwrap();
                if !d.join(&later).exists() {
                    std::fs::write(
                        d.join(&later),
                        vec![0_u8; usize::try_from(segment).unwrap()],
                    )
                    .unwrap();
                }
            };
            let label = format!("missing inside the retained range or unreadable: phase continuation, segment {new}");
            let r = on_copy(&bound, &wal, "hole", hole, unchanged);
            refused(r.clone(), &label);
            refused(r, "errno 2 (");
            let gone = |d: &Path| remove_segments_from(d, &new);
            // Missing above every scanned segment: refused with the file name and errno (independent review).
            let r = on_copy(&bound, &wal, "gone", gone, unchanged);
            refused(r.clone(), "no valid record at the capture's missing page");
            refused(
                r.clone(),
                &format!("segment {new} missing above the highest scanned"),
            );
            refused(r, "errno 2 (");
            let unreadable = |d: &Path| {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(d.join(&new), std::fs::Permissions::from_mode(0o000))
                    .unwrap();
            };
            let r = on_copy(&bound, &wal, "unreadable", unreadable, unchanged);
            refused(
                r.clone(),
                &format!("capture segment unavailable: phase continuation, segment {new}"),
            );
            refused(r, "errno 13 (");
        }
    }
}

/// Long `postgres-twin-crash-head` (C8TWIN-D2): every startup canonicalizes the FIFO head once, whatever its sizes.
/// A clean restart does, and so does the recovery after a second crash at each step of that canonicalization after a
/// crash inside a move's T1, including inside its Tv before and after the truncation record: before Tm commits the
/// same head again, after Tm the next head. Every case also carries
/// the item-0 count of [`run`].
mod head {
    use super::*;

    #[test]
    #[ignore = "Long META042 C8TWIN-D2 twin case (design 3.7 errata)"]
    fn clean_restart_canonicalizes_the_head() {
        let mut p = pair("head_clean_restart", 2);
        let heads = [
            free_head(&mut p.a.sql("postgres")),
            free_head(&mut p.b.sql("postgres")),
        ];
        assert_eq!(heads[0], heads[1]);
        let seen: Rc<RefCell<Vec<&'static str>>> = Rc::default();
        let log = seen.clone();
        crash::set_hook(Some(Box::new(move |point| {
            log.borrow_mut().push(point);
            Act::Go
        })));
        p.restart_processes();
        crash::set_hook(None);
        assert_eq!(
            twin_pair::trace(&p.ma),
            twin_pair::trace(&p.mb),
            "the twins' startup positions"
        );
        // A's startup, then B's (`restart_processes`), each from its own `startup.after_r1a`.
        let points = seen.borrow();
        let split = points
            .iter()
            .rposition(|q| *q == "startup.after_r1a")
            .unwrap();
        for (i, (part, c)) in [(&points[..split], &p.a), (&points[split..], &p.b)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                item0_canonicalizations(part),
                1,
                "twin {i}: one head canonicalization"
            );
            let (free, fifo) = free_fifo(&mut c.sql("postgres"), heads[i].0);
            assert!(free && fifo > heads[i].1, "twin {i}: released to the tail");
        }
        drop(points);
        p.sample("after-clean-restart", None, Vec::new());
        let next = p.round + 1;
        p.rounds_to(next, LOAD_PER_ROUND);
    }

    cases! {
        t1_then_head_before_td: 0, SAME_HEAD, [("move.in_T1", Tick), ("canon.before_Td", Recovery)];
        t1_then_head_after_td: 0, SAME_HEAD | BLOCK, [("move.in_T1", Tick), ("canon.after_Td", Recovery)];
        t1_then_head_in_tr: 0, SAME_HEAD | BLOCK | QUIESCE, [("move.in_T1", Tick), ("canon.in_Tr", Recovery)];
        t1_then_head_after_tr: 0, SAME_HEAD | BLOCK, [("move.in_T1", Tick), ("canon.after_Tr", Recovery)];
        t1_then_head_after_tv: 0, SAME_HEAD | BLOCK, [("move.in_T1", Tick), ("canon.after_Tv", Recovery)];
        // C8D2-ASTRA-04: inside the head's Tv, before and after its truncation record (`twin::arm_tv_crash`).
        t1_then_head_tv_before_truncation: 0, SAME_HEAD | BLOCK, [
            ("move.in_T1", Tick),
            ("tv.before_truncation", Recovery),
        ];
        t1_then_head_tv_after_truncation: 0, SAME_HEAD | BLOCK, [
            ("move.in_T1", Tick),
            ("tv.after_truncation", Recovery),
        ];
        t1_then_head_after_postcheck: 0, SAME_HEAD | BLOCK, [("move.in_T1", Tick), ("canon.after_postcheck", Recovery)];
        t1_then_head_after_tm: 0, NEXT_HEAD | BLOCK | DEADLINE_SAMPLE, [("move.in_T1", Tick), ("canon.after_Tm", Recovery)];
    }
}

/// Long `postgres-twin-crash-mutable` (C8D2-ASTRA-04, design 5.3 "every phase commit of every mutable table"): all
/// twenty-five table/phase commits, each with a miss deadline passing during the crash (`MISS`). Each case checks the
/// durable marker at its cut, the exact resume point, `missed + 1` once, the replay rule and the twin oracle. The I7
/// cases (MR-SOL-07) run with B's two releases, one of them past its end at the recovery. They leave out `PRIOR`, whose
/// wall step would move relay time away from the pair's model and so from the end they are placed at.
mod mutable {
    use super::*;
    cases! {
        devices_phase1: 2, BLOCK | PRIOR | MISS, [("mutable.devices.phase1", Tick)];
        devices_phase2: 2, BLOCK | PRIOR | MISS, [("mutable.devices.phase2", Tick)];
        devices_phase3: 2, BLOCK | PRIOR | MISS, [("mutable.devices.phase3", Tick)];
        devices_phase4: 2, BLOCK | PRIOR | MISS, [("mutable.devices.phase4", Tick)];
        devices_phase5: 2, BLOCK | PRIOR | MISS, [("mutable.devices.phase5", Tick)];
        directions_phase1: 2, BLOCK | PRIOR | MISS, [("mutable.directions.phase1", Tick)];
        directions_phase2: 2, BLOCK | PRIOR | MISS, [("mutable.directions.phase2", Tick)];
        directions_phase3: 2, BLOCK | PRIOR | MISS, [("mutable.directions.phase3", Tick)];
        directions_phase4: 2, BLOCK | PRIOR | MISS, [("mutable.directions.phase4", Tick)];
        directions_phase5: 2, BLOCK | PRIOR | MISS, [("mutable.directions.phase5", Tick)];
        entitlements_phase1: 2, BLOCK | PRIOR | MISS, [("mutable.entitlements.phase1", Tick)];
        entitlements_phase2: 2, BLOCK | PRIOR | MISS, [("mutable.entitlements.phase2", Tick)];
        entitlements_phase3: 2, BLOCK | PRIOR | MISS, [("mutable.entitlements.phase3", Tick)];
        entitlements_phase4: 2, BLOCK | PRIOR | MISS, [("mutable.entitlements.phase4", Tick)];
        entitlements_phase5: 2, BLOCK | PRIOR | MISS, [("mutable.entitlements.phase5", Tick)];
        replay_phase1: 2, BLOCK | PRIOR | MISS, [("mutable.replay.phase1", Tick)];
        replay_phase2: 2, BLOCK | PRIOR | MISS, [("mutable.replay.phase2", Tick)];
        replay_phase3: 2, BLOCK | PRIOR | MISS, [("mutable.replay.phase3", Tick)];
        replay_phase4: 2, BLOCK | PRIOR | MISS, [("mutable.replay.phase4", Tick)];
        replay_phase5: 2, BLOCK | PRIOR | MISS, [("mutable.replay.phase5", Tick)];
        bootstrap_releases_phase1: 2, BLOCK | RELEASES | MISS, [("mutable.bootstrap_releases.phase1", Tick)];
        bootstrap_releases_phase2: 2, BLOCK | RELEASES | MISS, [("mutable.bootstrap_releases.phase2", Tick)];
        bootstrap_releases_phase3: 2, BLOCK | RELEASES | MISS, [("mutable.bootstrap_releases.phase3", Tick)];
        bootstrap_releases_phase4: 2, BLOCK | RELEASES | MISS, [("mutable.bootstrap_releases.phase4", Tick)];
        bootstrap_releases_phase5: 2, BLOCK | RELEASES | MISS, [("mutable.bootstrap_releases.phase5", Tick)];
        // Holding is authoritative at the first crash, and still is when the recovery itself crashes before phase 4
        // (its first burn) or just after it, with both releases live at that recovery's cut.
        releases_second_crash_before_phase4: 2, RELEASES | MISS, [
            ("mutable.bootstrap_releases.phase3", Tick),
            ("burn.after", Recovery),
        ];
        releases_second_crash_after_phase4: 2, BLOCK | RELEASES | MISS, [
            ("mutable.bootstrap_releases.phase3", Tick),
            ("mutable.bootstrap_releases.phase4", Recovery),
        ];
    }
}
