//! META042 C5b: the production binding of the twin catalog oracle (catalog design 5.2, 5.4, 6.3) for the extended
//! `postgres-residual`. Two clones of one bootstrapped template run identical maintenance; between ticks this module
//! checkpoints both, clones their `global` and `base` trees and hands a manifest to `tests/oracle/binding.py`, which
//! runs C7a's comparison, raw L and the physical probe and refuses on any failure. Manifests carry paths, OIDs, slot
//! states, marker hex and counts only; results are labels, paths and counts.
//!
//! META042 C7b adds the reusable oracle API (C8's twin-crash matrix uses it; README "C7b API"):
//! - [`Run::sample_with`]: a sample with extra manifest fields: `expect` (a defect run's stated check), `crash` (from
//!   the run's crash claim, injected automatically) and `plants`; [`Run::sample`] stays the must-pass form;
//! - [`post_block_capture`] and [`Run::post_block`]: the post-block snapshot mode (design 5.2 item 3);
//! - [`arm_crash`], [`arm_marks`], [`Run::capture`] and [`Run::record_crash`]: a twin killed at a named point with
//!   `-m immediate`, its
//!   retained pre-restart WAL decoded for full-page-image provenance, and the crash claim for later samples.
#![allow(
    dead_code,
    reason = "each test binary uses a different part of the shared twin support"
)]
use super::support::Cluster;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

const BINDING: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle/binding.py");

/// A minimal JSON writer (the test crate has no serde): objects, arrays, strings, integers and booleans.
#[derive(Clone)]
pub enum J {
    S(String),
    N(i128),
    B(bool),
    Null,
    A(Vec<J>),
    O(Vec<(String, J)>),
}

impl J {
    pub fn s(v: impl Into<String>) -> J {
        J::S(v.into())
    }
    pub fn o(fields: Vec<(&str, J)>) -> J {
        J::O(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
    }
    pub fn render(&self) -> String {
        match self {
            J::S(s) => {
                let mut out = String::from("\"");
                for ch in s.chars() {
                    match ch {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                        c => out.push(c),
                    }
                }
                out.push('"');
                out
            }
            J::N(n) => n.to_string(),
            J::B(b) => b.to_string(),
            J::Null => "null".into(),
            J::A(v) => format!(
                "[{}]",
                v.iter().map(J::render).collect::<Vec<_>>().join(",")
            ),
            J::O(v) => format!(
                "{{{}}}",
                v.iter()
                    .map(|(k, v)| format!("{}:{}", J::s(k.clone()).render(), v.render()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}

/// ASTRA-09: the top-level member `key` of the JSON object `text`, if it is a boolean. Nested objects, arrays and
/// strings are skipped, so a nested `"pass": true` never counts.
fn json_top_bool(text: &str, key: &str) -> Option<bool> {
    let b = text.as_bytes();
    let (mut depth, mut i) = (0usize, 0usize);
    let string_end = |mut j: usize| -> Option<usize> {
        while j < b.len() {
            match b.get(j)? {
                b'\\' => j += 2,
                b'"' => return Some(j),
                _ => j += 1,
            }
        }
        None
    };
    while i < b.len() {
        match *b.get(i)? {
            b'{' | b'[' => depth += 1,
            b'}' | b']' => depth = depth.checked_sub(1)?,
            b'"' => {
                let close = string_end(i + 1)?;
                // A member name is a depth-1 string followed by `:` (a string value equal to `key` is not one).
                let value = text
                    .get(close + 1..)?
                    .trim_start()
                    .strip_prefix(':')
                    .map(str::trim_start);
                if let (1, Some(rest)) = (depth, value) {
                    if text.get(i + 1..close)? == key {
                        return if rest.starts_with("true") {
                            Some(true)
                        } else if rest.starts_with("false") {
                            Some(false)
                        } else {
                            None
                        };
                    }
                }
                i = close;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// One canary of the twin run (B only): its marker and deadline kind.
#[derive(Clone)]
pub struct Canary {
    pub label: String,
    pub group: &'static str,
    pub marker: Vec<u8>,
    /// The deadline event: kind ("admission", "abort", "expiry"), event time and residual bound (relay ms).
    pub kind: &'static str,
    pub at: i64,
    pub residual: i64,
}

impl Canary {
    pub fn deadline(&self) -> i64 {
        self.at + self.residual
    }
}

/// What a twin's catalogs say about its relation files, read through a superuser session between ticks.
pub struct Catalog {
    pub inventory: BTreeMap<String, (String, Option<u32>)>,
    /// C7b: catalog relation paths -> page type (`heap` or `btree`), the crash classifier's qualified kinds.
    pub page_types: BTreeMap<String, &'static str>,
    /// C7b: relation path -> relation name (system and relay names only; for readable results).
    pub names: BTreeMap<String, String>,
    pub states: BTreeMap<u32, &'static str>,
    pub slot_heaps: BTreeMap<u32, u32>,
    pub catalog_oids: Vec<u32>,
    pub system_oids: Vec<u32>,
    pub pg_class: String,
    pub min_later: i64,
    pub lsn: i64,
}

fn slot_number(name: &str) -> Option<(u32, bool)> {
    let rest = name.strip_prefix("custody_s")?;
    let (digits, key) = match rest.strip_suffix("_pkey") {
        Some(d) => (d, true),
        None => (rest, false),
    };
    let ok = !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'));
    ok.then(|| (digits.parse().unwrap(), key))
}

/// C7b: what a hook needs to reach a twin's engine and data directory (a crash hook must own its captures).
#[derive(Clone)]
pub struct Endpoint {
    pub socket: PathBuf,
    pub port: u16,
    pub role: String,
    pub folder: PathBuf,
}

impl Endpoint {
    pub fn of(c: &Cluster) -> Endpoint {
        Endpoint {
            socket: c.socket.clone(),
            port: c.port,
            role: c.role.clone(),
            folder: c.folder.clone(),
        }
    }
    /// A short-lived superuser session.
    pub fn sql(&self) -> postgres::Client {
        postgres::Config::new()
            .host_path(&self.socket)
            .port(self.port)
            .user(&self.role)
            .dbname("postgres")
            .connect(postgres::NoTls)
            .unwrap()
    }
}

pub fn catalog(c: &Cluster) -> Catalog {
    catalog_at(&Endpoint::of(c))
}

pub fn catalog_at(e: &Endpoint) -> Catalog {
    let mut sql = e.sql();
    let mut inventory = BTreeMap::new();
    let mut page_types = BTreeMap::new();
    let mut names = BTreeMap::new();
    let mut slot_heaps = BTreeMap::new();
    let mut catalog_oids = Vec::new();
    let mut system_oids = Vec::new();
    for r in sql
        .query(
            "SELECT pg_relation_filepath(c.oid), n.nspname::text, c.relname::text, c.relkind::text, c.oid::int8, \
             c.relam::int8 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace",
            &[],
        )
        .unwrap()
    {
        let (path, nsp, name, kind, oid): (Option<String>, String, String, String, i64) =
            (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4));
        let oid = u32::try_from(oid).unwrap();
        let am: i64 = r.get(5);
        let page_type = match (kind.as_str(), am) {
            ("r" | "t" | "m", 2) => Some("heap"),
            ("i", 403) => Some("btree"),
            _ => None,
        };
        if oid < 16384 {
            system_oids.push(oid);
        }
        let entry = match nsp.as_str() {
            "pg_catalog" | "pg_toast" | "information_schema" => {
                catalog_oids.push(oid);
                ("catalog".to_owned(), None)
            }
            "relay" if slot_number(&name).is_some() => {
                let (slot, key) = slot_number(&name).unwrap();
                if !key && kind == "r" {
                    slot_heaps.insert(slot, oid);
                }
                ("slot".to_owned(), Some(slot))
            }
            "relay" | "relay_maint" => ("relay".to_owned(), None),
            other => panic!("unexpected namespace {other} in the twin inventory"),
        };
        if let Some(path) = path {
            if let (Some(t), "catalog") = (page_type, entry.0.as_str()) {
                page_types.insert(path.clone(), t);
            }
            names.insert(path.clone(), name.clone());
            inventory.insert(path, entry);
        }
    }
    // The authoritative map (the generation that is higher, design 3.6).
    let rows = sql
        .query(
            "SELECT gen, id, state FROM relay_maint.map_a WHERE kind = 1 UNION ALL \
             SELECT gen, id, state FROM relay_maint.map_b WHERE kind = 1",
            &[],
        )
        .unwrap();
    let top = rows.iter().map(|r| r.get::<_, i64>(0)).max().unwrap();
    let mut states = BTreeMap::new();
    for r in rows.iter().filter(|r| r.get::<_, i64>(0) == top) {
        let state = match r.get::<_, i16>(2) {
            0 => "FREE",
            1 => "ACTIVE",
            2 => "RETIRING",
            other => panic!("unexpected slot state {other}"),
        };
        states.insert(u32::try_from(r.get::<_, i32>(1)).unwrap(), state);
    }
    let pg_class: String = sql
        .query_one("SELECT pg_relation_filepath('pg_catalog.pg_class')", &[])
        .unwrap()
        .get(0);
    let min: i32 = sql
        .query_one(
            "SELECT min(pg_column_size(c.*)) FROM pg_class c WHERE c.relnamespace IN \
             ('relay'::regnamespace, 'relay_maint'::regnamespace) \
             AND NOT (c.relkind = 'r' AND c.relname ~ '^custody_s(0|[1-9][0-9]*)$')",
            &[],
        )
        .unwrap()
        .get(0);
    let lsn: i64 = sql
        .query_one("SELECT (pg_current_wal_lsn() - '0/0'::pg_lsn)::int8", &[])
        .unwrap()
        .get(0);
    Catalog {
        inventory,
        page_types,
        names,
        states,
        slot_heaps,
        catalog_oids,
        system_oids,
        pg_class,
        min_later: (i64::from(min) + 7) & !7,
        lsn,
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let kind = e.file_type().unwrap();
        let dest = to.join(e.file_name());
        if kind.is_dir() {
            copy_tree(&e.path(), &dest);
        } else if kind.is_file() {
            // A file the engine unlinks while it is copied (a finished temporary relcache file) is not a relation.
            match std::fs::copy(e.path(), &dest) {
                Ok(_) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => panic!("snapshot copy failed: {err}"),
            }
        } else {
            panic!("unexpected file type in the data directory");
        }
    }
}

/// Checkpoint the twin (no block runs between ticks) and clone its `global` and `base` trees into `dest`.
pub fn snapshot(c: &Cluster, dest: &Path) {
    checkpoint(c);
    copy_snapshot(c, dest);
}

/// A CHECKPOINT of the twin.
pub fn checkpoint(c: &Cluster) {
    c.sql("postgres").batch_execute("CHECKPOINT").unwrap();
}

/// Clone the twin's `global` and `base` trees into `dest` (after [`checkpoint`]).
pub fn copy_snapshot(c: &Cluster, dest: &Path) {
    let data = c.folder.join("data");
    copy_tree(&data.join("global"), &dest.join("global"));
    copy_tree(&data.join("base"), &dest.join("base"));
}

/// Run the binding; a refusal panics with its label and the result path (labels, paths and counts only).
pub fn binding(mode: &str, manifest: &Path, out: &Path) {
    let status = Command::new("python3")
        .arg("-I")
        .arg(BINDING)
        .arg(mode)
        .arg(manifest)
        .status()
        .unwrap();
    let result = std::fs::read_to_string(out).unwrap_or_default();
    println!(
        "u6_event twin_{mode} manifest={} ok={} result={}",
        manifest.display(),
        status.success(),
        result.replace('\n', " ")
    );
    assert!(status.success(), "twin oracle binding refused ({mode})");
}

fn inventory_json(c: &Catalog) -> J {
    J::O(
        c.inventory
            .iter()
            .map(|(p, (k, s))| {
                (
                    p.clone(),
                    J::A(vec![
                        J::s(k.clone()),
                        s.map_or(J::Null, |s| J::N(i128::from(s))),
                    ]),
                )
            })
            .collect(),
    )
}

fn page_types_json(c: &Catalog) -> J {
    J::O(
        c.page_types
            .iter()
            .map(|(p, t)| (p.clone(), J::s(*t)))
            .collect(),
    )
}

fn names_json(c: &Catalog) -> J {
    J::O(
        c.names
            .iter()
            .map(|(p, n)| (p.clone(), J::s(n.clone())))
            .collect(),
    )
}

/// A post-block pg_class copy of one twin ([`post_block_capture`]).
pub struct PostBlock {
    pub dir: PathBuf,
    pub cat: Catalog,
    /// What the snapshot follows (a label such as the crash point that closed the block).
    pub after: String,
}

/// C7b post-block snapshot, one twin: a CHECKPOINT, then a copy of every pg_class segment (main fork) and the catalog
/// view, into `dest`. Called between ticks, or from a crash hook under the next block's exclusive hold (after the
/// previous block's catalog VACUUM and before the next backend check: the short superuser session ends first).
pub fn post_block_capture(e: &Endpoint, dest: &Path, after: &str) -> PostBlock {
    // The copy comes before the catalog view's own pg_class query (see `Run::sample_with`).
    let mut sql = e.sql();
    sql.batch_execute("CHECKPOINT").unwrap();
    drop(sql);
    let data = e.folder.join("data");
    let pg_class: String = e
        .sql()
        .query_one("SELECT pg_relation_filepath('pg_catalog.pg_class')", &[])
        .unwrap()
        .get(0);
    let mut segment = 0;
    loop {
        let rel = if segment == 0 {
            pg_class.clone()
        } else {
            format!("{pg_class}.{segment}")
        };
        let from = data.join(&rel);
        if !from.is_file() {
            break;
        }
        let to = dest.join("files").join(&rel);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(from, to).unwrap();
        segment += 1;
    }
    assert!(segment > 0, "pg_class missing");
    let cat = catalog_at(e);
    PostBlock {
        dir: dest.to_path_buf(),
        cat,
        after: after.to_owned(),
    }
}

/// A crash armed by [`arm_crash`]: whether it fired, and the flushed WAL position observed just before the stop.
#[derive(Clone, Default)]
pub struct Armed {
    pub fired: Rc<Cell<bool>>,
    pub min_end: Rc<Cell<i64>>,
    /// ASTRA-03: the block maintenance had active when the point fired (`crash::active_block`).
    pub active: Rc<Cell<Option<(u64, Option<u64>)>>>,
}

/// C7b post-block snapshot mode in a running round: on this thread's maintenance, after the first pass of `after`
/// (a crash point inside the chosen block), the next `burn.after` (the next positioned block, under its exclusive
/// hold, after the chosen block's catalog VACUUM and tripwire) takes [`post_block_capture`] once. Clear the hook with
/// `crash::set_hook(None)` after the tick; the returned cell then holds the snapshot, if the block ran.
pub fn arm_post_block(
    e: Endpoint,
    dest: PathBuf,
    after: &'static str,
) -> Rc<std::cell::RefCell<Option<PostBlock>>> {
    use sigrelay_relay_postgres::crash::{self, Act};
    let out = Rc::new(std::cell::RefCell::new(None));
    let slot = out.clone();
    let mut seen = false;
    crash::set_hook(Some(Box::new(move |p| {
        if p == after {
            seen = true;
        } else if seen && p == "burn.after" && slot.borrow().is_none() {
            let snap = post_block_capture(&e, &dest, after);
            *slot.borrow_mut() = Some(snap);
        }
        Act::Go
    })));
    out
}

/// C7b crash API: on this thread's maintenance, at the first pass of `point`, record the flushed WAL position and
/// stop `c`'s engine with `-m immediate` (the next statement fails; the tick returns an error). `observe` runs at
/// every point first (C8 may record a trace). Clear with `crash::set_hook(None)`.
pub fn arm_crash(c: &Cluster, point: &'static str, observe: Box<dyn FnMut(&'static str)>) -> Armed {
    arm_crash_nth(c, point, 1, false, observe)
}

/// C8: [`arm_crash`] at the `nth` pass of `point` (1-based). With `quiesce` the hook first makes every WAL record
/// inserted so far durable (a non-transactional `pg_logical_emit_message` with `flush`: no XID, no catalog write), so
/// a cut inside an uncommitted catalog-writing transaction (Tr's REINDEX) leaves the same durable WAL on both twins
/// instead of whatever the WAL writer happened to flush (C8TWIN-D2 r2: `move_canon_in_tr` failed 2 of 3 identical runs
/// on a flush-dependent aborted-REINDEX remnant in B only).
pub fn arm_crash_nth(
    c: &Cluster,
    point: &'static str,
    nth: u32,
    quiesce: bool,
    mut observe: Box<dyn FnMut(&'static str)>,
) -> Armed {
    use sigrelay_relay_postgres::crash::{self, Act};
    let armed = Armed::default();
    let hook = armed.clone();
    let mut passes = 0u32;
    let folder = c.folder.to_str().unwrap().to_owned();
    let (socket, port, role) = (c.socket.clone(), c.port, c.role.clone());
    crash::set_hook(Some(Box::new(move |p| {
        observe(p);
        if p == point {
            passes = passes.saturating_add(1);
        }
        if p == point && passes == nth && !hook.fired.get() {
            hook.fired.set(true);
            hook.active.set(crash::active_block());
            let mut sql = postgres::Config::new()
                .host_path(&socket)
                .port(port)
                .user(&role)
                .dbname("postgres")
                .connect(postgres::NoTls)
                .unwrap();
            if quiesce {
                sql.query_one(
                    "SELECT pg_logical_emit_message(false, 'c8.quiesce', '', true)::text",
                    &[],
                )
                .unwrap();
            }
            let end: i64 = sql
                .query_one(
                    "SELECT (pg_current_wal_flush_lsn() - '0/0'::pg_lsn)::int8",
                    &[],
                )
                .unwrap()
                .get(0);
            drop(sql);
            hook.min_end.set(end);
            let o = super::support::cluster_py_serial(&["stop", &folder, "immediate"]);
            assert!(o.status.success(), "immediate stop failed");
        }
        Act::Go
    })));
    armed
}

/// C8 (C8D2-ASTRA-04): a crash inside the next Tv on this thread, before (`after == false`) or after its truncation
/// record. At Tv's hook (`custody::set_tv_hook`, just before its VACUUM) a foreign session holds the slot Tv vacuums
/// (the RETIRING slot if one exists, else the FIFO head) ACCESS SHARE, so VACUUM's conditional truncation lock retries
/// (`VacuumTruncate`). Before: the engine stops while it retries (file still has pages). After: the hold moves to
/// pg_class SHARE and the slot is released, so VACUUM truncates (XLOG_SMGR_TRUNCATE flushed, file 0 bytes) and waits
/// to write its statistics; the engine stops there. Relation locks only (no XID, no row lock; C8-OPUS-02). The
/// helper returns the flushed WAL position read just before the stop, or a fixed failure label; `fired` and
/// `active` are set at the hook. Clear with `custody::set_tv_hook(None)`, then join.
pub fn arm_tv_crash(
    c: &Cluster,
    after: bool,
) -> (Armed, std::thread::JoinHandle<Result<i64, &'static str>>) {
    let armed = Armed::default();
    let e = Endpoint::of(c);
    let (tx, rx) = std::sync::mpsc::channel::<(postgres::Client, i64, String)>();
    let hook_e = e.clone();
    let (fired, active) = (armed.fired.clone(), armed.active.clone());
    sigrelay_relay_postgres::custody::set_tv_hook(Some(Box::new(move || {
        active.set(sigrelay_relay_postgres::crash::active_block());
        let mut slot = hook_e.sql();
        let id: i32 = slot
            .query_one(
                "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
                 g AS (SELECT max(gen) g FROM m) SELECT id FROM m, g WHERE m.gen = g.g AND kind = 1 \
                 AND state IN (0, 2) ORDER BY state DESC, fifo LIMIT 1",
                &[],
            )
            .unwrap()
            .get(0);
        let row = slot
            .query_one(
                "SELECT oid::int8, pg_relation_filepath(oid) FROM pg_class WHERE oid = $1::text::regclass",
                &[&format!("relay.custody_s{id}")],
            )
            .unwrap();
        slot.batch_execute(&format!(
            "BEGIN; SET LOCAL idle_in_transaction_session_timeout=0; SET LOCAL transaction_timeout=0; \
             LOCK TABLE relay.custody_s{id} IN ACCESS SHARE MODE"
        ))
        .unwrap();
        fired.set(true);
        tx.send((slot, row.get(0), row.get(1))).unwrap();
    })));
    let helper = std::thread::spawn(move || -> Result<i64, &'static str> {
        let (mut slot, relid, path) = rx.recv().map_err(|_| "Tv not reached")?;
        let mut watch = e.sql();
        let file = |sql: &mut postgres::Client| -> i64 {
            sql.query_one(
                "SELECT coalesce((pg_stat_file($1, true)).size, -1)",
                &[&path],
            )
            .unwrap()
            .get(0)
        };
        let wait = |sql: &mut postgres::Client,
                    phase: &str,
                    cond: &str|
         -> Result<(), &'static str> {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
            loop {
                sql.batch_execute("SELECT pg_stat_clear_snapshot()")
                    .unwrap();
                let found = sql
                    .query_opt(
                        &format!(
                            "SELECT 1 FROM pg_stat_activity a JOIN pg_stat_progress_vacuum p ON p.pid = a.pid \
                             WHERE a.usename = 'relay_maintenance' AND p.relid = $1::int8::oid AND p.phase = $2 {cond}"
                        ),
                        &[&relid, &phase],
                    )
                    .unwrap();
                if found.is_some() {
                    return Ok(());
                }
                if std::time::Instant::now() > until {
                    return Err("Tv's VACUUM did not reach the held boundary");
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        };
        wait(
            &mut watch,
            "truncating heap",
            "AND a.wait_event = 'VacuumTruncate'",
        )?;
        if file(&mut watch) <= 0 {
            return Err("the slot file was truncated before the hold");
        }
        let _lock = if after {
            let mut lock = e.sql();
            lock.batch_execute(
                "BEGIN; SET LOCAL idle_in_transaction_session_timeout=0; SET LOCAL transaction_timeout=0; \
                 LOCK TABLE pg_class IN SHARE MODE",
            )
            .unwrap();
            let pid: i32 = lock
                .query_one("SELECT pg_backend_pid()", &[])
                .unwrap()
                .get(0);
            slot.batch_execute("ROLLBACK").unwrap();
            wait(
                &mut watch,
                "performing final cleanup",
                &format!(
                    "AND a.wait_event_type = 'Lock' AND {pid} = ANY (pg_blocking_pids(a.pid))"
                ),
            )?;
            if file(&mut watch) != 0 {
                return Err("the slot file is not truncated at the statistics write");
            }
            Some(lock)
        } else {
            None
        };
        let end: i64 = watch
            .query_one(
                "SELECT (pg_current_wal_flush_lsn() - '0/0'::pg_lsn)::int8",
                &[],
            )
            .unwrap()
            .get(0);
        drop(watch);
        let o =
            super::support::cluster_py_serial(&["stop", e.folder.to_str().unwrap(), "immediate"]);
        if !o.status.success() {
            return Err("immediate stop failed");
        }
        Ok(end)
    });
    (armed, helper)
}

/// The helper of [`arm_burn_crash`]: the WAL lower bound and `[initial, observed, target]` NextXID, or a fixed label.
pub type BurnHelper = std::thread::JoinHandle<Result<(i64, [i64; 3]), &'static str>>;

/// SIGSTOP (C8D2-ASTRA-08: freeze the burning backend before the engine stop).
#[cfg(target_os = "macos")]
const SIGSTOP: i32 = 17;
#[cfg(not(target_os = "macos"))]
const SIGSTOP: i32 = 19;

/// Signal one identified backend of this fixture's private cluster (C8 `recovery_process.rs` pattern).
fn signal_fixture_process(pid: i32, signal: i32) -> bool {
    assert!(
        pid > 1,
        "only an identified fixture process may be signalled"
    );
    unsafe extern "C" {
        #[link_name = "kill"]
        fn posix_signal(pid: i32, signal: i32) -> i32;
    }
    // SAFETY: POSIX kill takes two C ints and no pointers. The caller identified the maintenance backend of this
    // fixture's private cluster from pg_stat_activity. Direct delivery: the burn window is short. Test binary only.
    unsafe { posix_signal(pid, signal) == 0 }
}

/// C8 (C8D2-ASTRA-04/-08/-12, design 5.3 "each burn, at a segment start and mid-segment"): a crash in the middle of
/// a burn, at a NextXID strictly inside it. At the first pass of `start` (a crash point on this thread) the hook
/// reads the durable reservation end and the burn's target and hands them over; the helper then connects its observer
/// (no foreign session may exist at a block's backend check, so not before the attempt) and confirms, and only then
/// does the hook return and maintenance enter the burn. Once the maintenance backend's `CALL relay.relay_burn` shows a
/// NextXID strictly between where the burn started and its target, the helper reads the WAL lower bound, freezes that
/// exact backend (SIGSTOP, so the burn cannot finish), issues no further SQL, and stops the engine `-m immediate`
/// (the postmaster kills the frozen child). A burn runs between blocks (an alignment cut), never inside a versioning
/// block, so no interrupted block is recorded. `burn` names the burn: `preburn` (the segment-start pre-burn, after
/// `segment.before_preburn`), `gate` (the in-gate burn to the segment's first position, after `reserve.after_commit`),
/// `segment` (the next positioned block's burn, after `start`). The helper returns the WAL lower bound and
/// `[initial, observed, target]` (the caller checks after redo that NextXID stayed below `target`), or a fixed failure
/// label.
pub fn arm_burn_crash(c: &Cluster, start: &'static str, burn: &'static str) -> (Armed, BurnHelper) {
    use sigrelay_relay_postgres::crash::{self, Act};
    let armed = Armed::default();
    let e = Endpoint::of(c);
    let (tx, rx) = std::sync::mpsc::channel::<(i64, i64)>();
    let hook_e = e.clone();
    let fired = armed.fired.clone();
    let mut tx = Some(tx);
    let (ready_tx, ready_rx) = std::sync::mpsc::channel::<()>();
    let helper = std::thread::spawn(move || -> Result<(i64, [i64; 3]), &'static str> {
        let (initial, target) = rx.recv().map_err(|_| "burn start point not reached")?;
        // The observer connects inside the attempt, after its blocks' backend checks so far, and before the burn is
        // released (the hook waits for this confirmation); the engine stops before the next block's check.
        let mut watch = e.sql();
        let _ = ready_tx.send(());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let (pid, observed) = loop {
            let row = watch
                .query_opt(
                    "SELECT pid, pg_snapshot_xmax(pg_current_snapshot())::text::int8 FROM pg_stat_activity \
                     WHERE usename = 'relay_maintenance' AND state = 'active' AND query LIKE 'CALL relay.relay_burn(%'",
                    &[],
                )
                .unwrap();
            if let Some(row) = row {
                let n: i64 = row.get(1);
                if initial < n && n < target {
                    break (row.get::<_, i32>(0), n);
                }
            }
            if std::time::Instant::now() > until {
                return Err("did not observe a partial burn");
            }
            std::thread::yield_now();
        };
        let end: i64 = watch
            .query_one(
                "SELECT (pg_current_wal_flush_lsn() - '0/0'::pg_lsn)::int8",
                &[],
            )
            .unwrap()
            .get(0);
        if !signal_fixture_process(pid, SIGSTOP) {
            return Err("the burning backend could not be frozen");
        }
        drop(watch);
        let o =
            super::support::cluster_py_serial(&["stop", e.folder.to_str().unwrap(), "immediate"]);
        if !o.status.success() {
            return Err("immediate stop failed");
        }
        Ok((end, [initial, observed, target]))
    });
    crash::set_hook(Some(Box::new(move |p| {
        if p == start && !fired.get() {
            fired.set(true);
            let row = hook_e
                .sql()
                .query_one(
                    "SELECT att_end, pg_snapshot_xmax(pg_current_snapshot())::text::int8 FROM \
                     (SELECT gen, att_end FROM relay_maint.round_a UNION ALL \
                     SELECT gen, att_end FROM relay_maint.round_b) r ORDER BY gen DESC LIMIT 1",
                    &[],
                )
                .unwrap();
            let (end, initial): (i64, i64) = (row.get(0), row.get(1));
            let target = match burn {
                "preburn" => end - 8192,
                "gate" => end - (1 << 20) + 64,
                _ => {
                    let first = end - (1 << 20) + 64;
                    first + ((initial - first).div_euclid(8192) + 1) * 8192
                }
            };
            if let Some(tx) = tx.take() {
                tx.send((initial, target)).unwrap();
                ready_rx
                    .recv_timeout(std::time::Duration::from_secs(60))
                    .expect("the burn observer connected");
            }
        }
        Act::Go
    })));
    (armed, helper)
}

/// C8 (C8D2-ASTRA-04, design 3.5 "a second failure inside the epilogue"): at the first `block.before_catalog_vacuum`
/// on this thread a foreign session takes pg_class ACCESS EXCLUSIVE and the block fails there (`Act::Fail`), so the
/// failure epilogue's catalog VACUUM waits; the helper cancels that first VACUUM, waits until the epilogue's second
/// VACUUM waits too, and stops the engine `-m immediate` (C8-OPUS-04's hold, in process). The helper returns the
/// flushed WAL position read just before the stop, or a fixed failure label.
pub fn arm_epilogue_crash(
    c: &Cluster,
) -> (Armed, std::thread::JoinHandle<Result<i64, &'static str>>) {
    use sigrelay_relay_postgres::crash::{self, Act};
    let armed = Armed::default();
    let e = Endpoint::of(c);
    let (tx, rx) = std::sync::mpsc::channel::<postgres::Client>();
    let hook_e = e.clone();
    let (fired, active) = (armed.fired.clone(), armed.active.clone());
    let mut tx = Some(tx);
    crash::set_hook(Some(Box::new(move |p| {
        if p == "block.before_catalog_vacuum" && !fired.get() {
            fired.set(true);
            active.set(crash::active_block());
            let mut hold = hook_e.sql();
            hold.batch_execute(
                "BEGIN; SET LOCAL idle_in_transaction_session_timeout=0; SET LOCAL transaction_timeout=0; \
                 LOCK TABLE pg_class IN ACCESS EXCLUSIVE MODE",
            )
            .unwrap();
            if let Some(tx) = tx.take() {
                tx.send(hold).unwrap();
            }
            return Act::Fail;
        }
        Act::Go
    })));
    let helper = std::thread::spawn(move || -> Result<i64, &'static str> {
        let mut hold = rx
            .recv()
            .map_err(|_| "the per-block VACUUM point was not reached")?;
        let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let mut first: Option<String> = None;
        loop {
            hold.batch_execute("SELECT pg_stat_clear_snapshot()")
                .unwrap();
            let row = hold
                .query_opt(
                    "SELECT pid, query_start::text FROM pg_stat_activity WHERE usename = 'relay_maintenance' \
                     AND state = 'active' AND query LIKE 'VACUUM%pg_class%' AND wait_event_type = 'Lock' \
                     AND pg_backend_pid() = ANY (pg_blocking_pids(pid))",
                    &[],
                )
                .unwrap();
            if let Some(row) = row {
                let started: String = row.get(1);
                match &first {
                    None => {
                        let pid: i32 = row.get(0);
                        let sent: bool = hold
                            .query_one("SELECT pg_cancel_backend($1)", &[&pid])
                            .unwrap()
                            .get(0);
                        if !sent {
                            return Err("the epilogue's first VACUUM was not cancelled");
                        }
                        first = Some(started);
                    }
                    Some(earlier) if *earlier != started => break,
                    Some(_) => {}
                }
            }
            if std::time::Instant::now() > until {
                return Err("the epilogue's second catalog VACUUM did not wait");
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let end: i64 = hold
            .query_one(
                "SELECT (pg_current_wal_flush_lsn() - '0/0'::pg_lsn)::int8",
                &[],
            )
            .unwrap()
            .get(0);
        let o =
            super::support::cluster_py_serial(&["stop", e.folder.to_str().unwrap(), "immediate"]);
        drop(hold);
        if !o.status.success() {
            return Err("immediate stop failed");
        }
        Ok(end)
    });
    (armed, helper)
}

/// C8 (C8D2-ASTRA-04, the in-flight admission of design 5.3/3.12): stop twin `c`'s engine now, between maintenance
/// operations, after reading its flushed WAL position (the crash of `CrashOp::Between`).
pub fn crash_now(c: &Cluster) -> Armed {
    let armed = Armed::default();
    let end: i64 = Endpoint::of(c)
        .sql()
        .query_one(
            "SELECT (pg_current_wal_flush_lsn() - '0/0'::pg_lsn)::int8",
            &[],
        )
        .unwrap()
        .get(0);
    armed.min_end.set(end);
    let o = super::support::cluster_py_serial(&["stop", c.folder.to_str().unwrap(), "immediate"]);
    assert!(o.status.success(), "immediate stop failed");
    armed.fired.set(true);
    armed
}

/// C7b (ASTRA-04): B's nextXid allowance observed together with its checkpoint: serving drained under the exclusive
/// gate, the checkpoint, the permits used in the current gap, release. Plus `harness`: B's transactions outside the
/// gate since the tick.
pub fn observed_gap(
    gate: &std::sync::Arc<sigrelay_relay_postgres::gate::Gate>,
    harness: u64,
    checkpoint: &mut dyn FnMut(),
) -> Option<u64> {
    let hold = gate
        .request()
        .ok()
        .and_then(|mut h| h.drain(std::time::Duration::from_secs(30)).then_some(h));
    checkpoint();
    let used = gate.stats().used;
    let drained = hold.is_some();
    drop(hold);
    assert!(drained, "serving did not drain for the sample's checkpoint");
    Some(used + harness)
}

/// One WAL attribution mark as recorded by [`arm_marks`]: kind, attempt, position and the WAL insert LSN.
#[derive(Clone, Debug)]
pub struct MarkRec {
    pub kind: &'static str,
    pub attempt: u64,
    pub target: Option<u64>,
    pub lsn: i64,
}

/// C7b crash API (SOL-03): record the WAL insert position at every attribution mark maintenance passes on this thread
/// (each block's start and end, keyed by attempt and position, and the data freezes), for twin `e`. Each mark takes
/// a short superuser session; a block's start mark follows its backend check, and the session has ended before the
/// next block's check completes (that check waits for it). Clear with `crash::set_mark_hook(None)`.
pub fn arm_marks(
    e: Endpoint,
    stopped: Option<Rc<Cell<bool>>>,
) -> Rc<std::cell::RefCell<Vec<MarkRec>>> {
    let out = Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = out.clone();
    sigrelay_relay_postgres::crash::set_mark_hook(Some(Box::new(move |m| {
        // After the crash hook stopped the engine nothing more is written: the mark is not recorded, so the interrupted
        // block's start stays its last mark (its own range runs to the end of the WAL). A failure on a live engine is
        // a lost mark and fails the run (ASTRA-03).
        let after_stop = || stopped.as_ref().is_some_and(|s| s.get());
        let lsn = postgres::Config::new()
            .host_path(&e.socket)
            .port(e.port)
            .user(&e.role)
            .dbname("postgres")
            .connect(postgres::NoTls)
            .and_then(|mut sql| {
                sql.query_one(
                    "SELECT (pg_current_wal_insert_lsn() - '0/0'::pg_lsn)::int8",
                    &[],
                )
            });
        let lsn: i64 = match lsn {
            Ok(row) => row.get(0),
            Err(_) if after_stop() => return,
            Err(_) => panic!("attribution mark lost on a live engine ({})", m.kind),
        };
        log.borrow_mut().push(MarkRec {
            kind: m.kind,
            attempt: m.attempt,
            target: m.target,
            lsn,
        });
    })));
    out
}

fn marks_json(marks: &[MarkRec]) -> J {
    J::A(
        marks
            .iter()
            .map(|m| {
                J::A(vec![
                    J::s(m.kind),
                    J::N(i128::from(m.attempt)),
                    m.target.map_or(J::Null, |t| J::N(i128::from(t))),
                    J::N(i128::from(m.lsn)),
                ])
            })
            .collect(),
    )
}

/// One crash generation of a pair (SOL-04): the named point, the cut (relay time when the crashed operation began),
/// both capture records, both endpoints and both twins' attribution marks since the previous generation.
pub struct Generation {
    pub point: String,
    pub cut: i64,
    pub captures: [PathBuf; 2],
    pub endpoints: [String; 2],
    pub marks: [Vec<MarkRec>; 2],
}

fn oids(v: &[u32]) -> J {
    J::A(v.iter().map(|o| J::N(i128::from(*o))).collect())
}

fn canaries(groups: &[(&str, Vec<&Canary>)]) -> J {
    J::O(
        groups
            .iter()
            .map(|(g, list)| {
                (
                    (*g).to_owned(),
                    J::O(
                        list.iter()
                            .map(|c| (c.label.clone(), J::s(hex(&c.marker))))
                            .collect(),
                    ),
                )
            })
            .collect(),
    )
}

/// The run's working state: output root, bootstrap facts, sampled times and the canaries.
pub struct Run {
    /// A marker never written anywhere: the excluded-byte and absence scans always have a control.
    control: Vec<u8>,
    /// C7b (SOL-04): this run's identity, bound into every capture and checked at every crash sample.
    pub pair: String,
    /// C7b: every crash generation of this pair, in order; every later sample carries all of them.
    pub generations: Vec<Generation>,
    pub root: PathBuf,
    pub facts: PathBuf,
    pub samples: Vec<(i64, bool, String)>,
    pub canaries: Vec<Canary>,
    pub last_lsn: i64,
    n: u32,
}

impl Run {
    pub fn new(root: PathBuf) -> Run {
        std::fs::create_dir_all(&root).unwrap();
        Run {
            control: super::scanner::random(24),
            pair: hex(&super::scanner::random(16)),
            generations: Vec::new(),
            facts: root.join("facts.json"),
            root,
            samples: Vec::new(),
            canaries: Vec::new(),
            last_lsn: 0,
            n: 0,
        }
    }

    /// The exact absence group sent to the physical probe at this relay time.
    pub fn due_canaries(&self, group: &'static str, now: i64) -> impl Iterator<Item = &Canary> {
        self.canaries
            .iter()
            .filter(move |c| c.group == group && c.deadline() <= now)
    }

    fn next(&mut self, label: &str) -> PathBuf {
        self.n += 1;
        let dir = self.root.join(format!("{:03}-{label}", self.n));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Raw L on twin A's bootstrap state, before any maintenance: the immutable facts every later check binds to.
    pub fn bootstrap_facts(&mut self, a: &Cluster) {
        let dir = self.next("bootstrap");
        let cat = catalog(a);
        snapshot(a, &dir.join("a"));
        let manifest = J::o(vec![
            ("label", J::s("bootstrap")),
            ("a", J::s(dir.join("a").display().to_string())),
            ("pg_class", J::s(cat.pg_class.clone())),
            ("l", self.l(&cat)),
            ("out", J::s(dir.join("result.json").display().to_string())),
            ("facts_out", J::s(self.facts.display().to_string())),
        ]);
        let path = dir.join("manifest.json");
        std::fs::write(&path, manifest.render()).unwrap();
        binding("facts", &path, &dir.join("result.json"));
        std::fs::remove_dir_all(dir.join("a")).unwrap();
        self.last_lsn = cat.lsn;
    }

    fn l(&self, cat: &Catalog) -> J {
        J::o(vec![
            (
                "slot_oids",
                oids(&cat.slot_heaps.values().copied().collect::<Vec<_>>()),
            ),
            ("system_oids", oids(&cat.system_oids)),
            ("min_later", J::N(i128::from(cat.min_later))),
        ])
    }

    /// One sample at relay time `now` (after a round's final transaction): the twin comparison with the live masks
    /// (or none at retire-all), raw L on both, the physical probe with every canary whose deadline has passed, and
    /// the absence of every canary from A. `gap` bounds how far B's nextXid may lead A's: it is handed B's checkpoint
    /// to run (ASTRA-04), and returns the bound observed together with it (`None`: exact equality).
    pub fn sample(
        &mut self,
        label: &str,
        now: i64,
        a: &Cluster,
        b: &Cluster,
        gap: &dyn Fn(&mut dyn FnMut()) -> Option<u64>,
        retire_all: bool,
    ) {
        let ok = self.sample_with(label, now, a, b, gap, retire_all, Vec::new());
        assert!(ok, "twin oracle sample refused: {label}");
    }

    /// C7b: one sample with extra manifest fields (`expect`, `crash`, `plants`). Without `expect` the binding succeeds
    /// only on a passing sample; with it, only when the stated checks failed as stated. Returns the binding's success.
    #[allow(
        clippy::too_many_arguments,
        reason = "the sample's fixed inputs plus the C7b extras"
    )]
    pub fn sample_with(
        &mut self,
        label: &str,
        now: i64,
        a: &Cluster,
        b: &Cluster,
        gap: &dyn Fn(&mut dyn FnMut()) -> Option<u64>,
        retire_all: bool,
        extra: Vec<(&str, J)>,
    ) -> bool {
        let dir = self.next(label);
        // C7b (defect 7 finding): copy first, then read the catalog view. The view's own pg_class query is an
        // identical reader on both twins; before the copy it would prune and set hint bits in A too and hide a
        // B-only reader difference. No block runs between ticks, so the view still describes the copied state.
        snapshot(a, &dir.join("a"));
        // ASTRA-04: `gap` runs B's checkpoint itself, so it can take the checkpoint and its permit reading together
        // (with serving drained); the copy follows (it does not change the checkpoint's nextXid).
        let gap = gap(&mut || checkpoint(b));
        copy_snapshot(b, &dir.join("b"));
        let (ca, cb) = (catalog(a), catalog(b));
        assert_eq!(ca.states, cb.states, "the twins' slot maps diverged");
        assert_eq!(ca.pg_class, cb.pg_class, "the twins' pg_class files differ");
        let live_heaps: Vec<u32> = cb
            .states
            .iter()
            .filter(|(_, s)| **s != "FREE")
            .filter_map(|(slot, _)| cb.slot_heaps.get(slot).copied())
            .collect();
        let expired = self.due_canaries("expired", now).collect();
        let aborted = self.due_canaries("aborted", now).collect();
        let live: Vec<&Canary> = self.canaries.iter().filter(|c| c.group == "live").collect();
        let control = Canary {
            label: "control".into(),
            group: "all",
            marker: self.control.clone(),
            kind: "admission",
            at: 0,
            residual: 0,
        };
        let mut all: Vec<&Canary> = self.canaries.iter().collect();
        all.push(&control);
        let out = dir.join("result.json");
        let mut fields = vec![
            ("label", J::s(label)),
            ("a", J::s(dir.join("a").display().to_string())),
            ("b", J::s(dir.join("b").display().to_string())),
            ("inventory_a", inventory_json(&ca)),
            ("inventory_b", inventory_json(&cb)),
            (
                "states",
                J::O(
                    cb.states
                        .iter()
                        .map(|(s, v)| (s.to_string(), J::s(*v)))
                        .collect(),
                ),
            ),
            ("pg_class", J::s(cb.pg_class.clone())),
            ("live_heap_oids", oids(&live_heaps)),
            ("retire_all", J::B(retire_all)),
            ("gap", gap.map_or(J::Null, |g| J::N(i128::from(g)))),
            ("catalog_oids", oids(&ca.catalog_oids)),
            (
                "canaries",
                canaries(&[
                    ("expired", expired),
                    ("aborted", aborted),
                    ("live", live),
                    ("all", all),
                ]),
            ),
            ("l", self.l(&cb)),
            ("facts", J::s(self.facts.display().to_string())),
            ("lsn_since", J::N(i128::from(self.last_lsn))),
            ("work", J::s(self.root.display().to_string())),
            ("out", J::s(out.display().to_string())),
            ("page_types", page_types_json(&cb)),
            ("names", names_json(&cb)),
            // C7b (SOL-04): the pair, its endpoints and its crash generations; a crashed pair's claim is injected.
            ("pair", J::s(self.pair.clone())),
            (
                "endpoints",
                J::A(vec![
                    J::s(a.folder.display().to_string()),
                    J::s(b.folder.display().to_string()),
                ]),
            ),
            ("crash_generation", J::N(self.generations.len() as i128)),
        ];
        if !self.generations.is_empty() && !extra.iter().any(|(k, _)| *k == "crash") {
            fields.push(("crash", self.claim()));
        }
        fields.extend(extra);
        let manifest = J::o(fields);
        let path = dir.join("manifest.json");
        std::fs::write(&path, manifest.render()).unwrap();
        let status = Command::new("python3")
            .arg("-I")
            .arg(BINDING)
            .arg("sample")
            .arg(&path)
            .status()
            .unwrap();
        let result = std::fs::read_to_string(&out).unwrap_or_default();
        println!(
            "u6_event twin_sample label={label} now={now} ok={} result={}",
            status.success(),
            result.replace('\n', " ")
        );
        // SOL-05: the deadline ledger records the sample's own verdict (`pass`), never the binding's exit status, which
        // is also success for a defect run whose stated refusal happened.
        let passed = status.success() && json_top_bool(&result, "pass") == Some(true);
        self.samples.push((now, passed, label.to_owned()));
        // The snapshots are disposable once judged; the manifest and the result stay as evidence. C8: with
        // SIGRELAY_TWIN_KEEP_FAILED set, a sample whose binding refused (it did not behave as stated) keeps them for
        // diagnosis.
        if status.success() || std::env::var_os("SIGRELAY_TWIN_KEEP_FAILED").is_none() {
            std::fs::remove_dir_all(dir.join("a")).unwrap();
            std::fs::remove_dir_all(dir.join("b")).unwrap();
        }
        self.last_lsn = cb.lsn;
        status.success()
    }

    /// C7b ASTRA-01: after `cluster.py restart`, bind the capture `capture` (of twin `twin` on `c`) to PostgreSQL's
    /// own recovery: the binding's `recovery` mode requires the restarted twin's first new record at the capture's
    /// decoded end with `xl_prev` = its last record, and writes the `recovery.json` the evidence requires beside it.
    pub fn verify_recovery(&mut self, capture: &Path, c: &Cluster, twin: &str) {
        let dir = capture.parent().unwrap();
        let out = dir.join("recovery.json");
        let manifest = J::o(vec![
            ("capture", J::s(capture.display().to_string())),
            ("endpoint", J::s(c.folder.display().to_string())),
            ("work", J::s(self.root.display().to_string())),
            ("out", J::s(out.display().to_string())),
        ]);
        let path = dir.join("recovery-manifest.json");
        std::fs::write(&path, manifest.render()).unwrap();
        let status = Command::new("python3")
            .arg("-I")
            .arg(BINDING)
            .arg("recovery")
            .arg(&path)
            .status()
            .unwrap();
        let result = std::fs::read_to_string(&out).unwrap_or_default();
        println!(
            "u6_event twin_recovery twin={twin} ok={} result={}",
            status.success(),
            result.replace('\n', " ")
        );
        assert!(status.success(), "recovery binding refused ({twin})");
    }

    /// C7b (SOL-04): the crash claim of every generation so far.
    pub fn claim(&self) -> J {
        J::o(vec![
            ("pair", J::s(self.pair.clone())),
            (
                "generations",
                J::A(
                    self.generations
                        .iter()
                        .enumerate()
                        .map(|(i, g)| {
                            J::o(vec![
                                ("generation", J::N(i as i128 + 1)),
                                ("point", J::s(g.point.clone())),
                                ("cut", J::N(i128::from(g.cut))),
                                (
                                    "captures",
                                    J::A(
                                        g.captures
                                            .iter()
                                            .map(|p| J::s(p.display().to_string()))
                                            .collect(),
                                    ),
                                ),
                                (
                                    "endpoints",
                                    J::A(g.endpoints.iter().map(|e| J::s(e.clone())).collect()),
                                ),
                                ("marks_a", marks_json(&g.marks[0])),
                                ("marks_b", marks_json(&g.marks[1])),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }

    /// C7b (SOL-04): register a crash generation after both captures succeeded.
    pub fn record_crash(&mut self, g: Generation) {
        self.generations.push(g);
    }

    /// C7b post-block snapshot mode (design 5.2 item 3): judge the pg_class copies both twins took right after the same
    /// block ([`post_block_capture`]): raw L on each against the bootstrap facts and the pg_class comparison with
    /// the live masks. `expect` states a defect's failing checks; without it everything must pass.
    pub fn post_block(
        &mut self,
        label: &str,
        a: &PostBlock,
        b: &PostBlock,
        expect: Option<J>,
    ) -> bool {
        let dir = self.next(label);
        let live_heaps: Vec<u32> = b
            .cat
            .states
            .iter()
            .filter(|(_, s)| **s != "FREE")
            .filter_map(|(slot, _)| b.cat.slot_heaps.get(slot).copied())
            .collect();
        let out = dir.join("result.json");
        let mut fields = vec![
            ("label", J::s(label)),
            ("block", J::s(a.after.clone())),
            ("a", J::s(a.dir.join("files").display().to_string())),
            ("b", J::s(b.dir.join("files").display().to_string())),
            ("inventory_a", inventory_json(&a.cat)),
            ("inventory_b", inventory_json(&b.cat)),
            (
                "states",
                J::O(
                    b.cat
                        .states
                        .iter()
                        .map(|(s, v)| (s.to_string(), J::s(*v)))
                        .collect(),
                ),
            ),
            ("pg_class", J::s(b.cat.pg_class.clone())),
            ("live_heap_oids", oids(&live_heaps)),
            ("l", self.l(&b.cat)),
            ("facts", J::s(self.facts.display().to_string())),
            ("out", J::s(out.display().to_string())),
        ];
        if let Some(e) = expect {
            fields.push(("expect", e));
        }
        let path = dir.join("manifest.json");
        std::fs::write(&path, J::o(fields).render()).unwrap();
        let status = Command::new("python3")
            .arg("-I")
            .arg(BINDING)
            .arg("post")
            .arg(&path)
            .status()
            .unwrap();
        let result = std::fs::read_to_string(&out).unwrap_or_default();
        println!(
            "u6_event twin_post_block label={label} ok={} result={}",
            status.success(),
            result.replace('\n', " ")
        );
        for side in [a, b] {
            let _ = std::fs::remove_dir_all(side.dir.join("files"));
        }
        status.success()
    }

    /// C7b crash API: decode the retained pre-restart WAL of a twin stopped by [`arm_crash`] (the engine must be
    /// stopped: before `cluster.py restart`). Copies `global/pg_control` and `pg_wal`, runs the binding's `capture`
    /// (pg_controldata state "in production", REDO to the end of the valid WAL, at least the flushed position the hook
    /// observed, the verified extent) bound to this pair, the twin's endpoint, the point, the generation and the cut;
    /// returns the capture record's path for a [`Generation`]. Panics if the capture is refused.
    #[allow(
        clippy::too_many_arguments,
        reason = "the capture and its full binding (pair, endpoint, point, generation, cut)"
    )]
    pub fn capture(
        &mut self,
        label: &str,
        c: &Cluster,
        twin: &str,
        armed: &Armed,
        point: &str,
        generation: usize,
        cut: i64,
        marks: &[MarkRec],
    ) -> PathBuf {
        assert!(armed.fired.get(), "capture without a crash");
        let dir = self.next(&format!("{label}-capture-{twin}"));
        let data = c.folder.join("data");
        let copy = dir.join("copy");
        std::fs::create_dir_all(copy.join("global")).unwrap();
        std::fs::copy(
            data.join("global/pg_control"),
            copy.join("global/pg_control"),
        )
        .unwrap();
        std::fs::create_dir_all(copy.join("pg_wal")).unwrap();
        for e in std::fs::read_dir(data.join("pg_wal")).unwrap() {
            let e = e.unwrap();
            if e.file_type().unwrap().is_file() {
                std::fs::copy(e.path(), copy.join("pg_wal").join(e.file_name())).unwrap();
            }
        }
        let out = dir.join("capture.json");
        let manifest = J::o(vec![
            ("twin", J::s(twin)),
            ("copy", J::s(copy.display().to_string())),
            ("min_end", J::N(i128::from(armed.min_end.get()))),
            ("pair", J::s(self.pair.clone())),
            ("endpoint", J::s(c.folder.display().to_string())),
            ("point", J::s(point)),
            ("generation", J::N(generation as i128)),
            ("cut", J::N(i128::from(cut))),
            // ASTRA-03: the marks are bound into the capture.
            ("marks", marks_json(marks)),
            // ASTRA-03: the block active at the named crash point, bound by the crash hook itself.
            (
                "interrupted",
                armed.active.get().map_or(J::Null, |(attempt, target)| {
                    J::A(vec![
                        J::N(i128::from(attempt)),
                        target.map_or(J::Null, |t| J::N(i128::from(t))),
                    ])
                }),
            ),
            ("work", J::s(self.root.display().to_string())),
            ("out", J::s(out.display().to_string())),
        ]);
        let path = dir.join("manifest.json");
        std::fs::write(&path, manifest.render()).unwrap();
        let status = Command::new("python3")
            .arg("-I")
            .arg(BINDING)
            .arg("capture")
            .arg(&path)
            .status()
            .unwrap();
        // The copy is disposable once decoded; the capture record (metadata only) stays as evidence.
        std::fs::remove_dir_all(&copy).unwrap();
        println!(
            "u6_event twin_capture label={label} twin={twin} ok={} out={}",
            status.success(),
            out.display()
        );
        assert!(status.success(), "WAL capture refused ({twin})");
        out
    }

    /// Replay every deadline event through C7a's `Deadlines` (sampled exactly at event + R_res, none pending).
    pub fn finish(&mut self) {
        let dir = self.next("finish");
        let events = J::A(
            self.canaries
                .iter()
                .map(|c| {
                    J::o(vec![
                        ("name", J::s(c.label.clone())),
                        ("kind", J::s(c.kind)),
                        ("at", J::N(i128::from(c.at))),
                        ("residual", J::N(i128::from(c.residual))),
                    ])
                })
                .collect(),
        );
        let samples = J::A(
            self.samples
                .iter()
                .map(|(at, ok, label)| {
                    J::o(vec![
                        ("at", J::N(i128::from(*at))),
                        ("pass", J::B(*ok)),
                        ("label", J::s(label.clone())),
                    ])
                })
                .collect(),
        );
        let out = dir.join("result.json");
        let manifest = J::o(vec![
            ("events", events),
            ("samples", samples),
            ("out", J::s(out.display().to_string())),
        ]);
        let path = dir.join("manifest.json");
        std::fs::write(&path, manifest.render()).unwrap();
        binding("finish", &path, &out);
    }
}
