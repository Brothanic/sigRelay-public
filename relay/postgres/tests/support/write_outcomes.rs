//! D4-opus-01 (V2-RELAY-022, V2-RECV-032): a write that committed answers its committed result, even when the serving
//! permit ends between its in-transaction check and the reply; a write refused because the relay could not process
//! it changes nothing. The labelled test host ends the permit (`E` passes the round deadline) at an exact point.
use super::custody::{id, DAY, H, T0};
use super::*;
use sigrelay_relay_postgres::capacity::Limits;
use sigrelay_relay_postgres::custody::{Config, Stage};
use sigrelay_relay_postgres::maintenance::TestHost;
use sigrelay_relay_postgres::round::clock::PERMIT_MS;
use std::time::{Duration, Instant};

fn principal() -> Principal {
    Principal {
        account: id(3, 0),
        device: id(4, 0),
        generation: 2,
        enrollment: [0; 16],
    }
}
fn positions(h: &H) -> (i64, i64, i64) {
    let row =
        h.c.sql("postgres")
            .query_one(
                "SELECT d.seq, e.cursor_seq, e.cursor_ordinal FROM relay.directions d \
             JOIN relay.entitlements e USING(queue) WHERE d.route=$1",
                &[&&id(1, 0)[..]],
            )
            .unwrap();
    (row.get(0), row.get(1), row.get(2))
}
fn replays(h: &H) -> i64 {
    h.c.sql("postgres")
        .query_one("SELECT count(*) FROM relay.replay", &[])
        .unwrap()
        .get(0)
}

#[test]
fn a_submit_committed_as_the_permit_ends_answers_admitted() {
    let host = TestHost::new(10_000, T0 as i64);
    let h = H::with_host(Config::default(), 1, DAY, host.clone());
    let mut s = h.serving();
    // After the in-transaction permit check and the part inserts, before the replay row and COMMIT: the permit ends.
    let end = host.clone();
    s.set_admission_hook(Some(Arc::new(move |stage| {
        if matches!(stage, Stage::Inserted { .. }) {
            end.advance(PERMIT_MS + 60_000);
        }
        false
    })));
    let result = h.submit(&mut s, 0, 0);
    assert!(!h.m.healthy(), "the permit ended inside the admission");
    assert_eq!(result, Ok(1), "the committed admission answers ADMITTED");
    assert_eq!(positions(&h).0, 1);
    assert_eq!(replays(&h), 1);
    // Now the relay cannot process: refused before processing, nothing changes (the edge answers TRY_LATER).
    s.set_admission_hook(None);
    assert_eq!(h.submit(&mut s, 0, 0), Err(Error::Disconnected));
    assert_eq!((positions(&h).0, replays(&h)), (1, 1));
}

#[test]
fn a_cursor_committed_as_the_permit_ends_answers_ok() {
    let host = TestHost::new(10_000, T0 as i64);
    let h = H::with_host(Config::default(), 1, DAY, host.clone());
    let mut s = h.serving();
    assert_eq!(h.submit(&mut s, 0, 0), Ok(1));
    // Hold the entitlement row so the CURSOR's UPDATE waits after its permit check, end the permit, then let it commit.
    let mut sql = h.c.sql("postgres");
    let mut lock = sql.transaction().unwrap();
    lock.query(
        "SELECT 1 FROM relay.entitlements WHERE device=$1 FOR UPDATE",
        &[&&id(4, 0)[..]],
    )
    .unwrap();
    let cursor = std::thread::spawn(move || {
        s.execute(Input::Cursor {
            principal: principal(),
            queue: id(2, 0),
            seq: 1,
            ordinal: 1,
        })
    });
    let mut probe = h.c.sql("postgres");
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let waiting: i64 = probe
            .query_one(
                "SELECT count(*) FROM pg_stat_activity \
                 WHERE usename='relay_serving' AND wait_event_type='Lock'",
                &[],
            )
            .unwrap()
            .get(0);
        if waiting == 1 {
            break;
        }
        assert!(Instant::now() < deadline, "CURSOR never waited");
        std::thread::sleep(Duration::from_millis(5));
    }
    host.advance(PERMIT_MS + 60_000);
    assert!(!h.m.healthy());
    lock.commit().unwrap();
    assert_eq!(
        cursor.join().unwrap(),
        Ok(Vec::new()),
        "the committed CURSOR answers OK"
    );
    assert_eq!(positions(&h), (1, 1, 1));
}

/// V2-RECV-032 step 6 inside OK (V2-RELAY-022): the fixed retryable capacity refusal (here a blocked slot) is a
/// processed admission outcome, `SubmitResultCore(TRY_LATER)` without positions, never a container status; nothing
/// changes.
#[test]
fn a_capacity_refusal_is_a_submit_result_try_later() {
    // As capacity_engine::capacity_model_violation_alarm_blocks_the_slot: S_fix 0 makes the re-anchor block the slot.
    let config = Config {
        limits: Limits {
            s_max: 8 * 1024 * 1024,
            s_fix: 0,
        },
        ..Config::default()
    };
    let mut h = H::with_period(config, 1, DAY);
    let mut s = h.serving();
    for _ in 0..3 {
        h.submit(&mut s, 0, 0).unwrap();
    }
    assert!(h.tick().is_err(), "the alarm fails the cycle");
    h.tick().unwrap();
    let before = (positions(&h).0, replays(&h));
    let env = super::wire::envelope_with(900, 0, T0 + 50_000, &[]);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let r = s
        .execute(Input::Submit(Admission {
            account: id(3, 0),
            device: id(4, 0),
            generation: 2,
            enrollment: [0; 16],
            route: id(1, 0),
            envelope: &env,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, id(1, 0)),
        }))
        .expect("an admission outcome inside OK");
    assert_eq!(r.len(), 1);
    assert_eq!(r[0][24..26], 0x9203u16.to_be_bytes(), "TRY_LATER");
    assert_eq!(r[0][26..28], 1u16.to_be_bytes(), "no seq");
    assert_eq!((positions(&h).0, replays(&h)), before);
}

/// A lost server connection before COMMIT is an outage (the engine rolls the transaction back): `Disconnected`, which
/// the edge answers TRY_LATER, not the refusal `Rejected`.
#[test]
fn a_lost_server_connection_is_an_outage_not_a_refusal() {
    let h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let mut sql = h.c.sql("postgres");
    sql.execute(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename='relay_serving'",
        &[],
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let left: i64 = sql
            .query_one(
                "SELECT count(*) FROM pg_stat_activity WHERE usename='relay_serving'",
                &[],
            )
            .unwrap()
            .get(0);
        if left == 0 {
            break;
        }
        assert!(Instant::now() < deadline, "backend did not exit");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(h.submit(&mut s, 0, 0), Err(Error::Disconnected));
    assert_eq!((positions(&h).0, replays(&h)), (0, 0));
}

/// The pid of the one serving backend waiting on a lock (bounded wait).
pub(super) fn lock_waiter(sql: &mut postgres::Client) -> i32 {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let pids: Vec<i32> = sql
            .query(
                "SELECT pid FROM pg_stat_activity WHERE usename='relay_serving' AND wait_event_type='Lock'",
                &[],
            )
            .unwrap()
            .iter()
            .map(|r| r.get(0))
            .collect();
        if let [pid] = pids[..] {
            return pid;
        }
        assert!(
            Instant::now() < deadline,
            "no serving backend waited on the lock"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// RWO-SOL-01 (V2-RELAY-022): a live session whose wait for the serving advisory lock is canceled before processing
/// (as `statement_timeout` or the gate drain's cancel would) is an outage, `Disconnected` (TRY_LATER), not a refusal;
/// the session stays usable, nothing changed, and the same session then admits the next send as the first message.
#[test]
fn a_canceled_lock_wait_is_an_outage_and_changes_nothing() {
    let h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let mut holder = h.c.sql("postgres");
    let mut lock = holder.transaction().unwrap();
    lock.query("SELECT pg_advisory_xact_lock(684614)", &[])
        .unwrap();
    let tx = h.tx.clone();
    let sender = std::thread::spawn(move || (tx.submit(&mut s, 0, 0), s));
    let mut sql = h.c.sql("postgres");
    let pid = lock_waiter(&mut sql);
    sql.execute("SELECT pg_cancel_backend($1)", &[&pid])
        .unwrap();
    let (refused, mut s) = sender.join().unwrap();
    lock.commit().unwrap();
    assert_eq!(refused, Err(Error::Disconnected), "TRY_LATER at the edge");
    assert_eq!(storage::refusal(Error::Disconnected), Ok(0x9203));
    assert_eq!((positions(&h).0, replays(&h)), (0, 0));
    assert_eq!(
        h.submit(&mut s, 0, 0),
        Ok(1),
        "the same session serves again"
    );
}

/// Direction seq, replay rows and custody parts of the shared suite's queue (every slot).
fn custody(c: &support::Cluster, db: &str) -> (i64, i64, i64) {
    let mut sql = c.sql(db);
    let seq: i64 = sql
        .query_one(
            "SELECT seq FROM relay.directions WHERE route=$1",
            &[&&ROUTE[..]],
        )
        .unwrap()
        .get(0);
    let replay: i64 = sql
        .query_one("SELECT count(*) FROM relay.replay", &[])
        .unwrap()
        .get(0);
    let tables: Vec<String> = sql
        .query(
            "SELECT relname::text FROM pg_class WHERE relnamespace='relay'::regnamespace \
             AND relkind='r' AND relname ~ '^custody_s[0-9]+$'",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    let mut parts = 0i64;
    for t in tables {
        let q = format!("SELECT count(*) FROM relay.{t} WHERE queue=$1");
        let n: i64 = sql.query_one(&q, &[&&QUEUE[..]]).unwrap().get(0);
        parts += n;
    }
    (seq, replay, parts)
}

/// RWO-SOL-03 (V2-RELAY-022, V2-RECV-032 step 3): a SUBMIT whose COMMIT took effect on the server but whose
/// acknowledgement never reached the relay gets no answer at all (REJECTED and TRY_LATER would both promise no
/// change); once serving reopens, the exact retry returns the original sequence and ordinal and admits nothing again.
/// A real COMMIT through the actual dispatcher; `AckProxy` withholds only its reply.
#[test]
fn a_lost_commit_acknowledgement_gets_no_answer_and_the_retry_returns_the_original() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let proxy = super::ack_proxy::AckProxy::start(&c);
    let clock = f.clock.clone();
    let mut store = f
        .maintenance
        .connect(proxy.dir(), c.port, &f.db, "relay_serving")
        .unwrap();
    store.set_test_clock(Arc::new(move || clock.load(Ordering::SeqCst)));
    let mut p = Port::new(store, P_DEVICE, f.live_generation.clone(), f.limits.clone());
    let submit = suite::request(
        Operation::Submit,
        &[&suite::reference(0x9600, ROUTE), &suite::envelope(1)],
    );
    proxy.arm();
    let answer = p.exchange(Request::decode(MESSAGES, &submit).unwrap());
    assert!(
        proxy.withheld(),
        "the server finished COMMIT and its reply was withheld"
    );
    assert_eq!(
        answer.err(),
        Some(storage::NO_ANSWER),
        "no response container"
    );
    drop(p);
    let committed = custody(&c, &f.db);
    assert_eq!(
        (committed.0, committed.1),
        (1, 1),
        "the admission is durable"
    );
    assert!(committed.2 >= 1, "its custody parts are stored");
    // The lost connection closed serving (a detected loss); a startup reopens it.
    let mut owner = f.store_unchecked();
    Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .startup(&mut owner)
        .unwrap();
    let mut p = f.port();
    let retry = suite::submit(&mut p, 1);
    let result = &suite::entries(&retry)[0][16..];
    assert_eq!(result[8..10], 0x9201u16.to_be_bytes());
    assert_eq!(result[12..20], 1u64.to_be_bytes(), "the original sequence");
    assert_eq!(result[22..30], 1u64.to_be_bytes(), "the original ordinal");
    assert_eq!(custody(&c, &f.db), committed, "no second admission");
}

/// Q2-ASTRA-05 (QUOTA-2 on RWO): the route unit of an admission whose COMMIT took effect but whose acknowledgement was
/// lost stays charged. One ledger serves the whole fixture process, across the lost connection and the reopening,
/// with ceilings of 3 per 60 s and two units already spent. The unacknowledged admission takes the last unit and gets
/// no answer; its exact retry returns the original coordinates, since replay precedes the limit; and a fresh send on
/// the same route before the window ends gets inner TRY_LATER, which it would not if the unit had been returned.
#[test]
fn a_lost_commit_acknowledgement_keeps_its_route_unit() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let rate = sigrelay_relay_conformance::limits::ManualClock::default();
    f.limits = sigrelay_relay_conformance::limits::route_limited(&rate);
    let status = |bytes: &[u8]| -> (u16, u64, u64) {
        let r = &suite::entries(bytes)[0][16..];
        (
            u16::from_be_bytes(r[8..10].try_into().unwrap()),
            u64::from_be_bytes(r[12..20].try_into().unwrap_or([0; 8])),
            u64::from_be_bytes(r[22..30].try_into().unwrap_or([0; 8])),
        )
    };
    let mut p = f.port();
    for id in 2..=3 {
        assert_eq!(status(&suite::submit(&mut p, id)).0, 0x9201, "admitted");
    }
    drop(p);
    let proxy = super::ack_proxy::AckProxy::start(&c);
    let clock = f.clock.clone();
    let mut store = f
        .maintenance
        .connect(proxy.dir(), c.port, &f.db, "relay_serving")
        .unwrap();
    store.set_test_clock(Arc::new(move || clock.load(Ordering::SeqCst)));
    let mut p = Port::new(store, P_DEVICE, f.live_generation.clone(), f.limits.clone());
    let submit = suite::request(
        Operation::Submit,
        &[&suite::reference(0x9600, ROUTE), &suite::envelope(1)],
    );
    proxy.arm();
    let answer = p.exchange(Request::decode(MESSAGES, &submit).unwrap());
    assert!(
        proxy.withheld(),
        "the server finished COMMIT and its reply was withheld"
    );
    assert_eq!(
        answer.err(),
        Some(storage::NO_ANSWER),
        "the unknown outcome: no response container"
    );
    drop(p);
    let committed = custody(&c, &f.db);
    assert_eq!(
        (committed.0, committed.1),
        (3, 3),
        "the admission is durable"
    );
    let mut owner = f.store_unchecked();
    Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .startup(&mut owner)
        .unwrap();
    let mut p = f.port();
    assert_eq!(
        status(&suite::submit(&mut p, 1)),
        (0x9201, 3, 3),
        "the exact retry returns the original coordinates"
    );
    let fresh = &suite::entries(&suite::submit(&mut p, 4))[0][16..];
    assert_eq!(
        (&fresh[8..10], &fresh[10..16]),
        (&0x9203u16.to_be_bytes()[..], &[0, 1, 0, 1, 0, 1][..]),
        "a fresh send before expiry: inner TRY_LATER, so the unit stayed charged"
    );
    assert_eq!(custody(&c, &f.db), committed, "nothing admitted since");
}

/// One SUBMIT of a fresh envelope `n` into queue 0 at relay time `now`, unmapped (RWO-SOL-10): a container refusal is
/// the `Err` itself (the edge answers `storage::refusal` of it), `Ok` is the OK container whose one entry nests the
/// SubmitResultCore status. `Sender::submit` would fold a nested TRY_LATER or REJECTED into the same `Err`s.
fn outer(s: &mut Store, n: u32, now: u64) -> Result<Vec<Vec<u8>>, Error> {
    let env = super::wire::envelope_with(n, 0, now + 50_000, &[]);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    s.execute(Input::Submit(Admission {
        account: id(3, 0),
        device: id(4, 0),
        generation: 2,
        enrollment: [0; 16],
        route: id(1, 0),
        envelope: &env,
        quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, id(1, 0)),
    }))
}
/// A test-only row-security policy on `relay.directions` whose function runs `body` (PL/pgSQL), so the SUBMIT's own
/// direction read under the real `relay_serving` role fails as `body` does.
fn fault_policy(h: &H, body: &str) {
    h.update(&format!(
        "CREATE OR REPLACE FUNCTION relay.rwo_fault() RETURNS boolean LANGUAGE plpgsql \
         AS $f$ BEGIN {body} END $f$;
         GRANT EXECUTE ON FUNCTION relay.rwo_fault() TO relay_serving;
         ALTER TABLE relay.directions ENABLE ROW LEVEL SECURITY;
         DROP POLICY IF EXISTS rwo_fault ON relay.directions;
         CREATE POLICY rwo_fault ON relay.directions USING (relay.rwo_fault());"
    ))
}
fn clear_fault_policy(h: &H) {
    h.update(
        "DROP POLICY rwo_fault ON relay.directions;
         ALTER TABLE relay.directions DISABLE ROW LEVEL SECURITY;
         DROP FUNCTION relay.rwo_fault();",
    );
}
/// The OK container of an admission at `seq` (the nested status and position).
fn assert_admitted(r: Result<Vec<Vec<u8>>, Error>, seq: u64, case: &str) {
    let r = r.unwrap_or_else(|e| panic!("{case}: refused, {e:?}"));
    assert_eq!(r.len(), 1, "{case}");
    assert_eq!(r[0][24..26], 0x9201u16.to_be_bytes(), "{case}: ADMITTED");
    assert_eq!(r[0][28..36], seq.to_be_bytes(), "{case}");
}

/// RWO-SOL-06, -09, -10: a SQLSTATE raised by the SUBMIT's own direction read on a live session, asserted at the exact
/// outer level (`Store::execute`, before any mapping): each storage-unavailable class and condition is the container
/// outage `Err(Disconnected)` (TRY_LATER), the new class 58 and XX codes first; ordinary errors (`P0001`, and `42501`
/// and `42809` raised by PL/pgSQL rather than reported by the file layer) are the container refusal `Err(Rejected)`.
/// Never an OK container with a nested status. Every case is checked before the one assertion, so a regression names
/// each code it breaks. The session stays usable, nothing is stored, and once the policy is gone the same session
/// admits the next send.
#[test]
fn storage_unavailable_sqlstates_on_a_live_session_are_outages() {
    let h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let now = h.clock.load(Ordering::SeqCst);
    let outages = [
        "58P01", "58000", "58P02", "58P03", "XX000", "XX001", "XX002", "58030", "25P04", "57P05",
        "57014", "55P03", "40001", "40P01", "25P03", "57P01", "57P02", "57P03", "08006", "53100",
    ];
    let cases = outages
        .iter()
        .map(|c| (*c, Error::Disconnected))
        .chain(["P0001", "42501", "42809"].map(|c| (c, Error::Rejected)));
    let mut wrong = Vec::new();
    for (n, (code, want)) in (1000..).zip(cases) {
        fault_policy(
            &h,
            &format!("RAISE EXCEPTION 'injected' USING ERRCODE = '{code}';"),
        );
        let got = outer(&mut s, n, now);
        if got != Err(want) {
            wrong.push(format!("SQLSTATE {code}: {got:?}, not Err({want:?})"));
        }
    }
    assert!(wrong.is_empty(), "outer results:\n{}", wrong.join("\n"));
    assert_eq!(storage::refusal(Error::Disconnected), Ok(0x9203));
    assert_eq!(storage::refusal(Error::Rejected), Ok(0x9204));
    clear_fault_policy(&h);
    assert_eq!((positions(&h).0, replays(&h)), (0, 0));
    assert_admitted(outer(&mut s, 2000, now), 1, "the same session serves again");
}

/// A file fault on a relation segment and its undo.
enum FileFault {
    /// Owner without read or write permission: EACCES.
    Unreadable,
    /// A directory in the file's place: EISDIR.
    Directory,
    /// No file: ENOENT.
    Missing,
}
impl FileFault {
    fn apply(&self, path: &std::path::Path) {
        use std::os::unix::fs::PermissionsExt;
        let aside = path.with_extension("rwo");
        match self {
            FileFault::Unreadable => {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap()
            }
            FileFault::Directory => {
                std::fs::rename(path, &aside).unwrap();
                std::fs::create_dir(path).unwrap();
            }
            FileFault::Missing => std::fs::rename(path, &aside).unwrap(),
        }
    }
    /// Undo `apply`; `mode` is the file's permissions before it.
    fn undo(&self, path: &std::path::Path, mode: std::fs::Permissions) {
        let aside = path.with_extension("rwo");
        match self {
            FileFault::Unreadable => std::fs::set_permissions(path, mode).unwrap(),
            FileFault::Directory => {
                std::fs::remove_dir(path).unwrap();
                std::fs::rename(&aside, path).unwrap();
            }
            FileFault::Missing => std::fs::rename(&aside, path).unwrap(),
        }
    }
}

/// The absolute path of a relation's first segment file.
const SEGMENT_PATH: &str =
    "SELECT current_setting('data_directory') || '/' || pg_relation_filepath($1::text::regclass)";

/// RWO-SOL-09: real file failures reported by the server's relation storage (md.c `mdopenfork`), not raised codes:
/// the SUBMIT's direction read opens a fresh test table (through the row-security policy) whose segment file is
/// unreadable (EACCES: 42501, the code PostgreSQL shares with the privilege check), a directory (EISDIR: 42809, shared
/// with the object check) or missing (ENOENT: 58P01). Each is the container outage `Err(Disconnected)` on the live
/// session, by the error's source where the code is shared; nothing is stored, and with the file restored the same
/// session admits. One table per fault, so no case finds its segment already open in the serving backend; the files
/// are restored before any later statement and a checkpoint first leaves them no pending sync request.
#[test]
fn relation_file_faults_on_a_live_session_are_outages() {
    let h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let now = h.clock.load(Ordering::SeqCst);
    let faults = [
        ("EACCES", FileFault::Unreadable),
        ("EISDIR", FileFault::Directory),
        ("ENOENT", FileFault::Missing),
    ];
    let mut paths = Vec::new();
    for i in 0..faults.len() {
        h.update(&format!(
            "CREATE TABLE relay.rwo_file_{i} (x int); \
             GRANT SELECT ON relay.rwo_file_{i} TO relay_serving;"
        ));
        let name = format!("relay.rwo_file_{i}");
        let path: String =
            h.c.sql("postgres")
                .query_one(SEGMENT_PATH, &[&name])
                .unwrap()
                .get(0);
        paths.push(std::path::PathBuf::from(path));
    }
    h.update("CHECKPOINT");
    let mut wrong = Vec::new();
    for (i, (errno, fault)) in faults.iter().enumerate() {
        fault_policy(
            &h,
            &format!("PERFORM 1 FROM relay.rwo_file_{i}; RETURN true;"),
        );
        let mode = std::fs::metadata(&paths[i]).unwrap().permissions();
        fault.apply(&paths[i]);
        let got = outer(&mut s, 1000 + i as u32, now);
        fault.undo(&paths[i], mode);
        if got != Err(Error::Disconnected) {
            wrong.push(format!("{errno}: {got:?}, not Err(Disconnected)"));
        }
    }
    assert!(wrong.is_empty(), "outer results:\n{}", wrong.join("\n"));
    assert_eq!((positions(&h).0, replays(&h)), (0, 0));
    assert_admitted(outer(&mut s, 2000, now), 1, "restored files serve again");
    clear_fault_policy(&h);
    h.update("DROP TABLE relay.rwo_file_0, relay.rwo_file_1, relay.rwo_file_2;");
}
