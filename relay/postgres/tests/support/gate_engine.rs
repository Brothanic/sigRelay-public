//! META042 C3 engine tests: serving gate, permits, drain escalation, crash
//! detection and the extended backend helper (catalog design r3 3.4-3.6).
use super::*;
use sigrelay_relay_postgres::blocks::{backend_offence, BackendPolicy, Offence};
use sigrelay_relay_postgres::gate::Gate;
use sigrelay_relay_postgres::maintenance::{OperatorState, TestHost};
use std::time::{Duration, Instant};

fn read() -> Input<'static> {
    Input::Fetch(Read {
        principal: Principal {
            account: P_ACCOUNT,
            device: P_DEVICE,
            generation: 2,
            enrollment: [0; 16],
        },
        queue: QUEUE,
        after: 0,
        limit: 64,
    })
}
/// The stored cursor again: it takes one permit and the exclusive admission key, and changes nothing.
pub(super) fn cursor() -> Input<'static> {
    Input::Cursor {
        principal: Principal {
            account: P_ACCOUNT,
            device: P_DEVICE,
            generation: 2,
            enrollment: [0; 16],
        },
        queue: QUEUE,
        seq: 0,
        ordinal: 0,
    }
}
/// The pid of the one serving backend that waits for the admission key inside its transaction, without
/// an XID (bounded wait).
pub(super) fn admission_waiter(sql: &mut postgres::Client) -> i32 {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let pids: Vec<i32> = sql
            .query(
                "SELECT pid FROM pg_stat_activity WHERE usename='relay_serving' AND wait_event_type='Lock' AND wait_event='advisory' AND xact_start IS NOT NULL AND backend_xid IS NULL",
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
            "store did not block in its transaction"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}
/// Watch for maintenance's hold request while `stuck` keeps the gate, starting at `before` (no request
/// yet). Returns the last moment at which no request was seen, so the request came at most 1 s later.
/// From there to the end of `stuck` there is only the drain, not the tick's other work.
pub(super) fn hold_requested<T>(
    gate: &Gate,
    mut before: Instant,
    stuck: &std::thread::JoinHandle<T>,
) -> Instant {
    let deadline = before + Duration::from_secs(30);
    loop {
        let now = Instant::now();
        if gate.writer_waiting() {
            // A wider gap would count as waiting in the drain.
            assert!(
                before.elapsed() < Duration::from_secs(1),
                "the hold request was seen too late to time the drain"
            );
            return before;
        }
        assert!(
            !stuck.is_finished(),
            "the operation ended before a hold request was seen"
        );
        assert!(now < deadline, "the tick requested no hold");
        before = now;
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn helper_lists_backend_types_and_strict_check_refuses_foreign_activity() {
    // C4a r7: the verified bootstrapped template (this test does not observe initialize).
    let c = support::Cluster::initialized();
    let _m = c.store("postgres", support::fixed());
    let mut maintenance = postgres::Config::new()
        .host_path(&c.socket)
        .port(c.port)
        .user("relay_maintenance")
        .dbname("postgres")
        .connect(postgres::NoTls)
        .unwrap();
    let statement = maintenance
        .prepare("SELECT * FROM public.relay_backend_horizons()")
        .unwrap();
    let names: Vec<_> = statement.columns().iter().map(|c| c.name()).collect();
    assert_eq!(
        names,
        [
            "pid",
            "role",
            "backend_type",
            "state",
            "in_xact",
            "backend_xid",
            "backend_xmin",
            "backend_start"
        ],
        "no query text or other activity field"
    );
    let types: Vec<String> = maintenance
        .query(
            "SELECT backend_type FROM public.relay_backend_horizons()",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    // C4a asserts autovacuum = off and max_logical_replication_workers = 0: PostgreSQL 18.6 then starts no
    // autovacuum or logical-replication process at all, so the cluster-wide rows the helper would list are absent
    // and the strict check has no worker to refuse (worker classification is covered by the unit tests).
    assert!(!types
        .iter()
        .any(|t| t.starts_with("autovacuum") || t.starts_with("logical replication")));
    assert!(types.iter().any(|t| t == "client backend"));
    assert_ne!(
        backend_offence(&mut maintenance, BackendPolicy::Strict).unwrap(),
        Some(Offence::Worker)
    );
    assert_eq!(
        backend_offence(&mut maintenance, BackendPolicy::Relay).unwrap(),
        None
    );
    let mut serving = c.serving_sql("postgres");
    serving
        .batch_execute("BEGIN; SELECT pg_current_xact_id()")
        .unwrap();
    assert_eq!(
        backend_offence(&mut maintenance, BackendPolicy::Relay).unwrap(),
        Some(Offence::RelayBusy)
    );
    serving.batch_execute("ROLLBACK").unwrap();
    assert_eq!(
        backend_offence(&mut maintenance, BackendPolicy::Relay).unwrap(),
        None
    );
    // Other clients of the database are visible to the strict check.
    let _setup = c.sql("postgres");
    let foreign: bool = maintenance
        .query_one(
            "SELECT count(*) > 0 FROM public.relay_backend_horizons() WHERE backend_type='client backend' AND role IS DISTINCT FROM 'relay_serving' AND role IS DISTINCT FROM 'relay_maintenance'",
            &[],
        )
        .unwrap()
        .get(0);
    assert!(
        foreign,
        "a bootstrap-role session is listed as a foreign client"
    );
}

#[test]
fn permits_per_operation_and_ungated_sessions_refused() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let gate = f.maintenance.gate().clone();
    assert!(gate.is_open() && f.maintenance.healthy());
    let used = || gate.stats().used;
    let mut store = f.store();
    let start = used();
    store.execute(read()).unwrap();
    assert_eq!(used(), start, "reads take no permit");
    let mut p = f.port();
    suite::submit(&mut p, 1);
    assert_eq!(
        used(),
        start + 1,
        "one admission transaction (C4b: no leaf preparation)"
    );
    f.control().generation_changed([99; 32], 3).unwrap_err();
    assert_eq!(used(), start + 2, "a control write takes one permit");
    // A session connected outside the gate can neither attach nor serve.
    let mut plain = f.cluster.serving(&f.db, support::fixed());
    assert!(matches!(
        f.maintenance.attach(&mut plain),
        Err(Error::Rejected)
    ));
    assert!(matches!(plain.execute(read()), Err(Error::Disconnected)));
    assert_eq!(gate.stats().readers, 0);
}

#[test]
fn reads_are_served_when_a_sweep_charged_the_reserve() {
    // META042 audit V3-3: serving spent its share of the gap and the tick's sweep charged the maintenance reserve.
    // FETCH and HighWater take no XID (`take(0)`, design 3.4), so they are served at once instead of waiting `B_wait`
    // for a block and refusing with `Disconnected`.
    use sigrelay_relay_postgres::gate::MAINTENANCE_RESERVE;
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let gate = f.maintenance.gate().clone();
    let mut store = f.store();
    // Labelled shortcut: the tail gap shrunk to exactly the reserve, so serving's share is spent.
    gate.set_budget(gate.stats().used + MAINTENANCE_RESERVE);
    assert!(gate.charge(1), "the sweep's permit comes from the reserve");
    let (used, refusals) = (gate.stats().used, gate.stats().permit_refusals);
    let t = Instant::now();
    store.execute(read()).unwrap();
    store
        .execute(Input::HighWater {
            principal: Principal {
                account: P_ACCOUNT,
                device: P_DEVICE,
                generation: 2,
                enrollment: [0; 16],
            },
            queue: QUEUE,
        })
        .unwrap();
    assert!(t.elapsed() < Duration::from_secs(2), "no wait for a block");
    let s = gate.stats();
    assert_eq!((s.used, s.permit_refusals), (used, refusals));
}

#[test]
fn serving_waits_for_a_block_then_refuses_after_b_wait() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let gate = f.maintenance.gate().clone();
    let mut store = f.store();
    let mut hold = gate.request().unwrap();
    assert!(hold.drain(Duration::from_secs(1)));
    let t = Instant::now();
    assert!(matches!(store.execute(read()), Err(Error::Disconnected)));
    let waited = t.elapsed();
    assert!(waited >= Duration::from_millis(4900) && waited < Duration::from_secs(8));
    // Connecting is gated too.
    assert!(f
        .cluster
        .attached(&f.maintenance, &f.db, support::fixed())
        .is_err());
    hold.finish(None);
    store.execute(read()).unwrap();
}

#[test]
fn drain_cancels_a_stuck_serving_statement_and_the_tick_proceeds() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let mut lock = c.sql(&f.db);
    lock.batch_execute("BEGIN; SELECT pg_advisory_xact_lock(684614)")
        .unwrap();
    let mut store = f.store();
    let gate = f.maintenance.gate().clone();
    let used = gate.stats().used;
    // FETCH no longer takes this key; CURSOR does, as its transaction's first statement.
    let child = std::thread::spawn(move || {
        let result = store.execute(cursor()).map(|_| ());
        (store, result, Instant::now())
    });
    let mut sql = c.sql(&f.db);
    admission_waiter(&mut sql);
    // C4a r7 (Strict policy): no idle superuser session may remain while a block runs.
    drop(sql);
    let s = gate.stats();
    assert_eq!((s.readers, s.outstanding, s.used), (1, 1, used + 1));
    // Release the test's lock only after the stuck cursor was cancelled, so the
    // sweep (which takes the same advisory lock) can then proceed.
    let (watched, started) = (gate.clone(), Instant::now());
    let releaser = std::thread::spawn(move || {
        let requested = hold_requested(&watched, started, &child);
        let ended = child.join().unwrap();
        lock.batch_execute("COMMIT").unwrap();
        (requested, ended)
    });
    let mut owner = f.store_unchecked();
    // The blocked cursor holds the gate: B_drain, then pg_cancel_backend frees it.
    let tick = Arc::get_mut(&mut f.maintenance).unwrap().tick(&mut owner);
    let (requested, (mut store, result, ended)) = releaser.join().unwrap();
    assert_eq!(
        result,
        Err(Error::Disconnected),
        "cancelled statement fails"
    );
    assert!(
        ended.duration_since(requested) >= Duration::from_secs(2),
        "B_drain lies between the hold request and the cancel"
    );
    tick.unwrap();
    assert!(gate.is_open(), "a cancellation is not a detected crash");
    let s = gate.stats();
    assert_eq!((s.readers, s.outstanding), (0, 0), "share and permit back");
    // A terminated session could not serve again: the drain only cancelled it.
    store.execute(cursor()).unwrap();
    store.execute(read()).unwrap();
    f.store().execute(read()).unwrap();
}

#[test]
fn drain_terminates_then_abandons_and_the_next_tick_recovers() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    // A stuck in-process holder whose backend sits idle in a transaction.
    let stuck = gate.read().unwrap();
    let mut backend = c.serving_sql(&f.db);
    backend
        .batch_execute("BEGIN; SELECT count(*) FROM relay.devices")
        .unwrap();
    let mut owner = f.store_unchecked();
    let maintenance = Arc::get_mut(&mut f.maintenance).unwrap();
    let release = std::thread::spawn(move || {
        // Cancellation cannot end an idle transaction; termination does (~3 s).
        let deadline = Instant::now() + Duration::from_secs(20);
        while backend.is_valid(Duration::from_secs(1)).is_ok() {
            assert!(Instant::now() < deadline, "backend was not terminated");
            std::thread::sleep(Duration::from_millis(50));
        }
        // Hold past the last 1 s drain window, so the first block is abandoned.
        std::thread::sleep(Duration::from_secs(2));
        drop(stuck);
    });
    assert!(
        maintenance.tick(&mut owner).is_err(),
        "first block abandoned"
    );
    release.join().unwrap();
    assert!(gate.is_open(), "a termination by the drain is not a crash");
    assert!(!maintenance.healthy());
    maintenance.tick(&mut owner).unwrap();
    assert!(maintenance.healthy());
}

#[test]
fn detected_restart_closes_serving_until_startup_succeeds() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let mut store = f.store();
    store.execute(read()).unwrap();
    let gate = f.maintenance.gate().clone();
    c.control("stop");
    c.control("restart");
    // The serving session notices its lost connection: the gate closes at once.
    assert!(store.execute(read()).is_err());
    assert!(!gate.is_open() && !f.maintenance.healthy());
    assert!(matches!(
        f.cluster.attached(&f.maintenance, &f.db, support::fixed()),
        Err(Error::Disconnected)
    ));
    // A tick alone does not reopen it; only startup does. From C6 the tick itself fails closed: the block sees a
    // server instance other than the one startup validated (design 3.6), so no block runs until a new startup.
    let mut owner = f.store_unchecked();
    let maintenance = Arc::get_mut(&mut f.maintenance).unwrap();
    assert!(matches!(
        maintenance.tick(&mut owner),
        Err(Error::Disconnected)
    ));
    assert!(maintenance.reconcile_required());
    assert!(!gate.is_open());
    maintenance.startup(&mut owner).unwrap();
    assert!(gate.is_open());
    let mut fresh = f.store();
    fresh.execute(read()).unwrap();
    // A restart seen first at connect also closes it.
    c.control("stop");
    c.control("restart");
    assert!(f
        .cluster
        .attached(&f.maintenance, &f.db, support::fixed())
        .is_err());
    assert!(!gate.is_open());
}

#[test]
fn concurrent_serving_across_ticks_sees_only_retryable_refusals() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let workers: Vec<_> = (0..4u8)
        .map(|k| {
            let mut p = f.port();
            let mut store = f.store();
            let stop = stop.clone();
            std::thread::spawn(move || {
                let (mut ok, mut refused) = (0u64, 0u64);
                let mut id = 10 + k * 50;
                // C4a r7: each worker stays in its own 50 ids. A `u8` id that wrapped to 0 (more than ~960 reads
                // for the last worker, reached once serving no longer lexes each statement) is a non-canonical
                // envelope, and a wrapped id could collide with another worker's range.
                let last = 10 + k * 50 + 49;
                while !stop.load(Ordering::SeqCst) {
                    match store.execute(read()) {
                        Ok(_) => ok += 1,
                        Err(Error::Disconnected) => refused += 1,
                        Err(_) => panic!("unexpected serving error"),
                    }
                    if ok % 10 == 0 && id <= last {
                        suite::submit(&mut p, id);
                        id += 1;
                    }
                }
                (ok, refused)
            })
        })
        .collect();
    let mut owner = f.store_unchecked();
    let gate = f.maintenance.gate().clone();
    let holds = gate.stats().holds;
    let maintenance = Arc::get_mut(&mut f.maintenance).unwrap();
    let started = Instant::now();
    let mut ticks = 0;
    while started.elapsed() < Duration::from_secs(8) {
        maintenance.tick(&mut owner).unwrap();
        ticks += 1;
    }
    stop.store(true, Ordering::SeqCst);
    let (ok, refused) = workers
        .into_iter()
        .map(|w| w.join().unwrap())
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    assert!(ticks >= 2 && ok > 100, "load and blocks both ran");
    // Only the retryable refusal may occur (a block that outlasts B_wait on a
    // loaded host); pause bounds are C9's qualification, not this test's.
    println!("gate_stress ticks={ticks} ok={ok} refused={refused}");
    assert!(refused < ok, "refusals stay the exception");
    assert!(gate.is_open(), "concurrent serving never closes the gate");
    // C5b: every tick holds the gate (the sweep), though only positioned blocks start a new gap.
    assert!(gate.stats().holds >= holds + ticks, "every tick ran blocks");
    assert_eq!(gate.stats().readers, 0);
}

#[test]
fn strict_blocks_refuse_an_idle_superuser_session_in_the_database() {
    // C4a r7, the Strict activation's harness check (interpretation 19): a bootstrap-superuser session idle in the
    // relay database during a block is another role's client backend, which Strict refuses by design. The engine
    // tests therefore close such sessions before maintenance runs. There is no other database to hold one in: the
    // closed inventory refuses every database but the relay's (and template0, which refuses connections).
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    let mut m = Maintenance::default();
    m.startup(&mut store).unwrap();
    m.tick(&mut store).unwrap();
    let idle = c.sql("postgres");
    assert!(
        m.tick(&mut store).is_err(),
        "an idle superuser session trips Strict"
    );
    drop(idle);
    m.startup(&mut store).unwrap();
    m.tick(&mut store).unwrap();
    let databases: Vec<String> = c
        .sql("postgres")
        .query(
            "SELECT datname::text FROM pg_database WHERE datallowconn ORDER BY 1",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    assert_eq!(databases, ["postgres"]);
}

/// B4-opus-02: what this cluster's postmaster did after the test killed one of its backends.
#[derive(Debug, PartialEq, Eq)]
enum AfterKill {
    /// The postmaster exited: its PID file is gone and its listener refuses (`restart_after_crash = off`).
    Exited,
    /// The same postmaster reinitialized in place and answers a fresh query again, keeping its start time.
    ReinitializedInPlace,
}

/// The postmaster PID from `folder`'s `postmaster.pid`; `None` only when the file is absent. A read error or a
/// malformed first line fails with a fixed message.
fn postmaster_pid(folder: &std::path::Path) -> Option<u32> {
    let text = match std::fs::read_to_string(folder.join("data/postmaster.pid")) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => panic!("postmaster.pid unreadable"),
    };
    let first = text.lines().next().unwrap_or_default();
    Some(first.trim().parse().expect("a well-formed postmaster.pid"))
}

/// A plain session at `socket` and `port` with a bounded socket connect.
fn session_at(socket: &std::path::Path, port: u16, role: &str) -> Option<postgres::Client> {
    postgres::Config::new()
        .host_path(socket)
        .port(port)
        .user(role)
        .dbname("postgres")
        .connect_timeout(Duration::from_secs(2))
        .connect(postgres::NoTls)
        .ok()
}

const START_TIME: &str = "SELECT pg_postmaster_start_time()::text";

/// SIGKILL the backend of a connection this test opened on its own cluster (checked to be a child of the cluster's
/// postmaster) and classify what the postmaster did. The observation runs in a child process (`Observer`) that opens
/// its witness session before the kill and is killed at the deadline, so nothing after the deadline can count and no
/// probe outlives it (SH-ASTRA-03). Failures carry fixed messages, never process IDs or instance times. Also returns
/// `pg_postmaster_start_time()` from before the kill.
fn kill_own_backend(c: &support::Cluster) -> (AfterKill, String) {
    use std::process::Command;
    let before = postmaster_pid(&c.folder).expect("the cluster runs");
    let mut victim = session_at(&c.socket, c.port, "relay_serving").expect("victim");
    let row = victim
        .query_one(
            "SELECT pg_backend_pid(), pg_postmaster_start_time()::text",
            &[],
        )
        .ok()
        .expect("the victim reads its backend");
    let (pid, started): (i32, String) = (row.get(0), row.get(1));
    let mut observer = Observer::start(&[
        ("MODE", "crash".to_owned()),
        ("SOCKET", c.socket.display().to_string()),
        ("PORT", c.port.to_string()),
        ("ROLE", c.role.clone()),
        ("FOLDER", c.folder.display().to_string()),
        ("POSTMASTER", before.to_string()),
        ("STARTED", started.clone()),
    ]);
    let ready = observer.next(Instant::now() + Duration::from_secs(30));
    assert!(
        ready == Next::Token("ready".to_owned()),
        "the observer's witness connected"
    );
    {
        let _serial = support::listener::serial();
        let parent = Command::new("ps")
            .args(["-o", "ppid=", "-p", &pid.to_string()])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|text| text.trim().parse::<u32>().ok());
        assert!(
            parent == Some(before),
            "the victim is a backend of this test's cluster"
        );
        let killed = Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .output()
            .ok();
        assert!(
            killed.is_some_and(|o| o.status.success()),
            "the victim was signalled"
        );
    }
    drop(victim);
    let verdict = observer.next(Instant::now() + Duration::from_secs(30));
    observer.stop();
    match verdict {
        Next::Token(token) if token == "exited" => (AfterKill::Exited, started),
        Next::Token(token) if token == "in-place" => (AfterKill::ReinitializedInPlace, started),
        Next::Expired => panic!("the crash observation exceeded its deadline"),
        _ => panic!("the crash observation failed"),
    }
}

/// The marker before each of the observer child's result tokens.
const TOKEN: &str = "crash-observer: ";

/// One result line of the observer child, or how waiting for one ended.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    /// A token the child printed, received while the deadline had not passed.
    Token(String),
    /// The deadline passed first.
    Expired,
    /// The child closed its output (it exited) without a token: a failure, never a timeout (SH-ASTRA-08).
    Ended,
}

/// The crash observation's child process: this test binary running only `crash_observer_child`, with its arguments in
/// `SIGRELAY_CRASH_OBSERVER_*` variables. Its result lines arrive through a reader thread; `stop` and drop kill and
/// reap it, so it never outlives the test step that started it.
struct Observer {
    child: Option<std::process::Child>,
    tokens: std::sync::mpsc::Receiver<String>,
    reader: Option<std::thread::JoinHandle<()>>,
}
impl Observer {
    fn start(arguments: &[(&str, String)]) -> Self {
        Self::start_with(arguments, &|| {}, None)
    }
    /// `start` with two test seams (SH-ASTRA-10): `before_reader` runs once the child is in the guard and before the
    /// reader thread is created, and `reader_stack` sets that thread's stack size (an impossible size makes its creation
    /// fail).
    fn start_with(
        arguments: &[(&str, String)],
        before_reader: &dyn Fn(),
        reader_stack: Option<usize>,
    ) -> Self {
        use std::io::BufRead;
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["gate_engine::crash_observer_child", "--exact", "--ignored"])
            .args(["--nocapture", "--test-threads", "1"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped());
        for (name, value) in arguments {
            command.env(format!("SIGRELAY_CRASH_OBSERVER_{name}"), value);
        }
        let (send, tokens) = std::sync::mpsc::channel();
        let child = {
            let _serial = support::listener::serial();
            command.spawn().unwrap()
        };
        // SH-ASTRA-10: the guard owns the child before anything else can fail, so unwinding from here on (a reader
        // thread that cannot start included) kills and reaps it in `Drop`.
        let mut observer = Self {
            child: Some(child),
            tokens,
            reader: None,
        };
        before_reader();
        let stdout = observer
            .child
            .as_mut()
            .and_then(|child| child.stdout.take())
            .expect("the observer's output");
        let mut builder = std::thread::Builder::new();
        if let Some(size) = reader_stack {
            builder = builder.stack_size(size);
        }
        let reader = builder.spawn(move || {
            for line in std::io::BufReader::new(stdout)
                .lines()
                .map_while(Result::ok)
            {
                // libtest may print its own `test ... ` prefix on the same line as the first token.
                if let Some((_, token)) = line.split_once(TOKEN) {
                    if send.send(token.to_owned()).is_err() {
                        break;
                    }
                }
            }
        });
        observer.reader = Some(reader.expect("the observer's reader thread starts"));
        observer
    }
    /// Whether the child's output has ended within `limit`, so that every token it printed is already queued.
    fn output_complete(&self, limit: Duration) -> bool {
        let until = Instant::now() + limit;
        while !self
            .reader
            .as_ref()
            .is_some_and(|reader| reader.is_finished())
        {
            if Instant::now() >= until {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    }
    /// The next token before `deadline`. A token counts only if the clock, read after it arrived, is still before
    /// the deadline (SH-ASTRA-03).
    fn next(&mut self, deadline: Instant) -> Next {
        use std::sync::mpsc::RecvTimeoutError;
        let left = deadline.saturating_duration_since(Instant::now());
        match self.tokens.recv_timeout(left) {
            Ok(token) if Instant::now() < deadline => Next::Token(token),
            Ok(_) | Err(RecvTimeoutError::Timeout) => Next::Expired,
            Err(RecvTimeoutError::Disconnected) => Next::Ended,
        }
    }
    /// Kill the child (no process outlives SIGKILL), reap it and its reader; its exit status.
    fn stop(mut self) -> std::process::ExitStatus {
        let mut child = self.child.take().unwrap();
        let _ = child.kill();
        let status = child.wait().unwrap();
        if let Some(reader) = self.reader.take() {
            reader.join().unwrap();
        }
        status
    }
}
impl Drop for Observer {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// The crash observer's child process (SH-ASTRA-03). It does work only when `Observer::start` launched it, with its
/// variables set; a normal or `--include-ignored` run returns at once. It prints `crash-observer:` tokens:
/// - `crash`: open a witness session, print `ready`, wait for the witness's involuntary loss (the postmaster ends the
///   other backends only once it has handled the victim's exit), then print `exited` (PID file gone, listener
///   refusing) or `in-place` (a fresh query on the same postmaster with the same start time);
/// - `connect`: open a session, then print `connected` or `refused`;
/// - `verdict`: print the valid verdict `VERDICT` and exit (no server).
#[test]
#[ignore = "the crash observation's child process"]
fn crash_observer_child() {
    let Ok(mode) = std::env::var("SIGRELAY_CRASH_OBSERVER_MODE") else {
        return;
    };
    let var = |name: &str| {
        std::env::var(format!("SIGRELAY_CRASH_OBSERVER_{name}")).expect("an observer variable")
    };
    if mode == "verdict" {
        return say(&var("VERDICT"));
    }
    let socket = std::path::PathBuf::from(var("SOCKET"));
    let port: u16 = var("PORT").parse().expect("the observer port");
    let role = var("ROLE");
    match mode.as_str() {
        "crash" => {
            let folder = std::path::PathBuf::from(var("FOLDER"));
            let postmaster: u32 = var("POSTMASTER").parse().expect("the postmaster PID");
            observe_crash(&socket, port, &role, &folder, postmaster, &var("STARTED"));
        }
        "connect" => {
            let session = session_at(&socket, port, &role);
            say(if session.is_some() {
                "connected"
            } else {
                "refused"
            });
        }
        _ => panic!("an unknown observer mode"),
    }
}

/// Print one observer token on its own line.
fn say(token: &str) {
    println!("{TOKEN}{token}");
}

/// The `crash` mode of `crash_observer_child`. It has no deadline of its own: the parent kills it.
fn observe_crash(
    socket: &std::path::Path,
    port: u16,
    role: &str,
    folder: &std::path::Path,
    postmaster: u32,
    started: &str,
) {
    let mut witness = session_at(socket, port, "relay_serving").expect("witness");
    assert!(
        witness.is_valid(Duration::from_secs(2)).is_ok(),
        "the witness is alive"
    );
    say("ready");
    while !(witness.is_valid(Duration::from_secs(2)).is_err() && witness.is_closed()) {
        std::thread::sleep(Duration::from_millis(20));
    }
    loop {
        match postmaster_pid(folder) {
            None => {
                let listener = (std::net::Ipv4Addr::LOCALHOST, port).into();
                let probe = std::net::TcpStream::connect_timeout(&listener, Duration::from_secs(1));
                let refused =
                    probe.is_err_and(|e| e.kind() == std::io::ErrorKind::ConnectionRefused);
                assert!(refused, "the listener refuses");
                return say("exited");
            }
            Some(now) => {
                assert!(now == postmaster, "the PID file names another postmaster");
                if let Some(mut sql) = session_at(socket, port, role) {
                    let restarted: Option<String> =
                        sql.query_one(START_TIME, &[]).ok().map(|row| row.get(0));
                    assert!(
                        restarted.as_deref() == Some(started),
                        "the same server instance answers a fresh query"
                    );
                    return say("in-place");
                }
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// SH-ASTRA-03/-08/-09 fixture: a Unix socket in a private, owner-only directory under /tmp. For each connection it
/// reads at most one handshake frame (bounded size, reads with a timeout that observe the stop flag), never answers,
/// and records that the frame arrived and, later, that the peer closed its end. Teardown shuts every held connection
/// down, waits a bounded time for the server thread and removes the directory; a server failure fails `close`.
struct Stall {
    dir: std::path::PathBuf,
    stop: Arc<AtomicBool>,
    received: Arc<AtomicBool>,
    peer_closed: Arc<AtomicBool>,
    held: Arc<std::sync::Mutex<Vec<std::os::unix::net::UnixStream>>>,
    server: Option<std::thread::JoinHandle<()>>,
}
const STALL_PORT: u16 = 5432;
impl Stall {
    fn start() -> Self {
        use std::os::unix::fs::DirBuilderExt;
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::path::PathBuf::from(format!(
            "/tmp/srpg-stall-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let listener = std::os::unix::net::UnixListener::bind(Self::socket_in(&dir)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let received = Arc::new(AtomicBool::new(false));
        let peer_closed = Arc::new(AtomicBool::new(false));
        let held = Arc::new(std::sync::Mutex::new(Vec::new()));
        let (flag, frame, closed, streams) = (
            stop.clone(),
            received.clone(),
            peer_closed.clone(),
            held.clone(),
        );
        let server = std::thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                let Ok((stream, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_millis(100)))
                    .unwrap();
                streams.lock().unwrap().push(stream.try_clone().unwrap());
                if first_frame(&stream, &flag) {
                    frame.store(true, Ordering::SeqCst);
                    if drained(&stream, &flag) {
                        closed.store(true, Ordering::SeqCst);
                    }
                }
            }
        });
        Self {
            dir,
            stop,
            received,
            peer_closed,
            held,
            server: Some(server),
        }
    }
    fn socket_in(dir: &std::path::Path) -> std::path::PathBuf {
        dir.join(format!(".s.PGSQL.{STALL_PORT}"))
    }
    /// A handshake frame arrived and was left unanswered (the stall point).
    fn received(&self) -> bool {
        self.received.load(Ordering::SeqCst)
    }
    /// The peer of that connection closed its end while the fixture still held its own open.
    fn peer_closed(&self) -> bool {
        self.peer_closed.load(Ordering::SeqCst)
    }
    /// Stop the server: shut every held connection down (which also interrupts a pending read), wait at most 5 s for
    /// the server thread, and remove the directory. False if the server thread failed or did not stop in time.
    fn close(mut self) -> bool {
        self.shut_down()
    }
    fn shut_down(&mut self) -> bool {
        self.stop.store(true, Ordering::SeqCst);
        if let Ok(held) = self.held.lock() {
            for stream in held.iter() {
                let _ = stream.shutdown(std::net::Shutdown::Both);
            }
        }
        let stopped = match self.server.take() {
            None => true,
            Some(server) => {
                let until = Instant::now() + Duration::from_secs(5);
                while !server.is_finished() && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(10));
                }
                server.is_finished() && server.join().is_ok()
            }
        };
        let _ = std::fs::remove_dir_all(&self.dir);
        stopped
    }
}
impl Drop for Stall {
    fn drop(&mut self) {
        self.shut_down();
    }
}

/// Read one handshake frame (a length of 8 to 10,000 bytes, then its body). False on end of file, a read error, an
/// out-of-range length or the stop flag.
fn first_frame(stream: &std::os::unix::net::UnixStream, stop: &AtomicBool) -> bool {
    let mut length = [0; 4];
    if !read_full(stream, &mut length, stop) {
        return false;
    }
    let length = u32::from_be_bytes(length);
    if !(8..=10_000).contains(&length) {
        return false;
    }
    let mut body = vec![0; usize::try_from(length).unwrap() - 4];
    read_full(stream, &mut body, stop)
}

/// Fill `buf` from `stream`; reads time out, so the stop flag is observed. False on end of file, an error or stop.
fn read_full(
    mut stream: &std::os::unix::net::UnixStream,
    buf: &mut [u8],
    stop: &AtomicBool,
) -> bool {
    use std::io::{ErrorKind, Read};
    let mut got = 0;
    while got < buf.len() {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        match stream.read(&mut buf[got..]) {
            Ok(0) => return false,
            Ok(n) => got += n,
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return false,
        }
    }
    true
}

/// Discard whatever the peer sends until it closes its end (true) or the stop flag is set (false).
fn drained(mut stream: &std::os::unix::net::UnixStream, stop: &AtomicBool) -> bool {
    use std::io::{ErrorKind, Read};
    let mut sink = [0; 512];
    while !stop.load(Ordering::SeqCst) {
        match stream.read(&mut sink) {
            Ok(0) => return true,
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(_) => return true,
        }
    }
    false
}

#[test]
fn a_verdict_sent_after_the_deadline_does_not_count() {
    // SH-ASTRA-03: the deadline has passed before the observer starts. It then sends a valid verdict and exits, and the
    // verdict is already queued when the parent receives with that deadline. Only the clock check after receipt can
    // reject it: without that check this test fails (the round-5 red run).
    let deadline = Instant::now();
    let mut observer = Observer::start(&[
        ("MODE", "verdict".to_owned()),
        ("VERDICT", "in-place".to_owned()),
    ]);
    assert!(
        observer.output_complete(Duration::from_secs(30)),
        "the observer sent its verdict and exited"
    );
    let verdict = observer.next(deadline);
    assert!(
        verdict == Next::Expired,
        "a verdict after the deadline does not count"
    );
    let rest = observer.next(Instant::now() + Duration::from_secs(1));
    assert!(
        rest == Next::Ended,
        "the verdict was the observer's only token"
    );
    observer.stop();
}

#[test]
fn a_failed_reader_start_kills_the_waiting_observer() {
    // SH-ASTRA-10: the observer is in its guard before its reader thread is created. With the observer waiting at the
    // fixture's stall point and the reader's creation forced to fail (an impossible stack size), the unwinding kills
    // and reaps it, and the fixture sees its end close.
    let stall = Stall::start();
    let arguments = [
        ("MODE", "connect".to_owned()),
        ("SOCKET", stall.dir.display().to_string()),
        ("PORT", STALL_PORT.to_string()),
        ("ROLE", "relay_serving".to_owned()),
    ];
    let waiting = || {
        let until = Instant::now() + Duration::from_secs(30);
        while !stall.received() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let started = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Observer::start_with(&arguments, &waiting, Some(1 << 50))
    }));
    assert!(
        stall.received(),
        "the observer was waiting at the stall point"
    );
    assert!(started.is_err(), "the reader thread did not start");
    let closing = Instant::now() + Duration::from_secs(5);
    while !stall.peer_closed() {
        assert!(Instant::now() < closing, "the guard killed the observer");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(stall.close(), "the fixture stops within its bound");
}

#[test]
fn a_stalled_server_cannot_hold_the_crash_observer() {
    use std::io::Write;
    use std::os::unix::process::ExitStatusExt;
    // SH-ASTRA-03/-08/-09: the observer's connection reaches the fixture's stall point (a handshake frame received and
    // never answered). At the deadline the observer is killed while the fixture still holds the peer open, and the
    // fixture then sees the observer's end close. A half-sent frame cannot hang the fixture's teardown.
    let stall = Stall::start();
    let mut observer = Observer::start(&[
        ("MODE", "connect".to_owned()),
        ("SOCKET", stall.dir.display().to_string()),
        ("PORT", STALL_PORT.to_string()),
        ("ROLE", "relay_serving".to_owned()),
    ]);
    let reached = Instant::now() + Duration::from_secs(30);
    while !stall.received() {
        assert!(
            Instant::now() < reached,
            "the observer reached the stall point"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let begun = Instant::now();
    let verdict = observer.next(begun + Duration::from_secs(1));
    assert!(verdict == Next::Expired, "the stalled observation expires");
    let status = observer.stop();
    assert!(
        begun.elapsed() < Duration::from_secs(3),
        "the observer stops at the deadline"
    );
    assert!(status.signal() == Some(9), "the observer was killed");
    let closing = Instant::now() + Duration::from_secs(5);
    while !stall.peer_closed() {
        assert!(Instant::now() < closing, "the killed observer's end closed");
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut partial =
        std::os::unix::net::UnixStream::connect(Stall::socket_in(&stall.dir)).unwrap();
    partial.write_all(&[0, 0]).unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert!(stall.close(), "the fixture stops within its bound");
    drop(partial);
}

/// Set `restart_after_crash` through `ALTER SYSTEM` and a reload, wait until a fresh session sees the effective value,
/// then until no bootstrap-superuser session is left (the Strict policy refuses one during a block).
fn set_crash_restart(c: &support::Cluster, on: bool) {
    let statement = if on {
        "ALTER SYSTEM SET restart_after_crash = on"
    } else {
        "ALTER SYSTEM RESET restart_after_crash"
    };
    let mut sql = c.sql("postgres");
    sql.batch_execute(statement).unwrap();
    sql.query_one("SELECT pg_reload_conf()", &[]).unwrap();
    drop(sql);
    let want = if on { "on" } else { "off" };
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let got: String = c
            .sql("postgres")
            .query_one("SHOW restart_after_crash", &[])
            .unwrap()
            .get(0);
        if got == want {
            break;
        }
        assert!(Instant::now() < deadline, "the reload took effect");
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut serving = c.serving_sql("postgres");
    while serving
        .query_one(
            "SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE usename = $1)",
            &[&c.role],
        )
        .unwrap()
        .get::<_, bool>(0)
    {
        assert!(Instant::now() < deadline, "superuser sessions ended");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn backend_crash_stops_the_postmaster_and_serving_waits_for_a_new_startup() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let mut store = f.store();
    store.execute(read()).unwrap();
    let mut owner = f.store_unchecked();
    // B4-opus-02: one killed backend stops the cluster. Before the fix the postmaster reinitialized in place with
    // the same pg_postmaster_start_time(), which the relay's instance check cannot see, and no supervisor ran.
    let (after, before) = kill_own_backend(&c);
    assert_eq!(after, AfterKill::Exited, "restart_after_crash is off");
    // The relay's next use detects the crash: serving closes, a new session is refused, and maintenance requires
    // a full startup.
    assert!(store.execute(read()).is_err());
    assert!(!gate.is_open());
    assert!(matches!(
        f.cluster.attached(&f.maintenance, &f.db, support::fixed()),
        Err(Error::Disconnected)
    ));
    let maintenance = Arc::get_mut(&mut f.maintenance).unwrap();
    assert!(maintenance.tick(&mut owner).is_err());
    assert!(maintenance.reconcile_required() && !gate.is_open());
    drop(owner);
    // The supervisor's restart (R0, then R3/R4) starts a new server instance; a full startup reopens serving.
    c.control("restart");
    let mut owner = c.store("postgres", support::fixed());
    maintenance.startup(&mut owner).unwrap();
    assert!(gate.is_open());
    let now: String = c
        .serving_sql("postgres")
        .query_one("SELECT pg_postmaster_start_time()::text", &[])
        .unwrap()
        .get(0);
    assert!(now != before, "a new server instance");
    f.store().execute(read()).unwrap();
}

#[test]
fn restart_after_crash_on_is_refused_at_startup() {
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    set_crash_restart(&c, true);
    // The reload reaches the retained store's session at a command boundary.
    let deadline = Instant::now() + Duration::from_secs(10);
    while store.assert_session_settings().is_ok() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut m = Maintenance::default();
    assert!(
        matches!(m.startup(&mut store), Err(Error::Rejected)),
        "B4-opus-02: startup refuses restart_after_crash = on"
    );
    assert_eq!(m.operator_state(), Some(OperatorState::Inventory));
    assert!(!m.gate().is_open() && !m.healthy());
    assert!(matches!(
        Store::connect(&c.socket, c.port, "postgres", "relay_serving"),
        Err(Error::Rejected)
    ));
    drop(store);
    // What the setting allows (the behaviour before the fix): the same postmaster reinitializes in place and keeps
    // its start time, so the relay's server-instance check cannot tell the crash apart.
    assert_eq!(kill_own_backend(&c).0, AfterKill::ReinitializedInPlace);
}

#[test]
fn a_reload_turning_crash_restart_on_stops_serving_at_the_next_tick() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let mut store = f.store();
    store.execute(read()).unwrap();
    let mut owner = f.store_unchecked();
    set_crash_restart(&c, true);
    // SH-ASTRA-01: the effective value is on (checked by set_crash_restart), so a new session is refused, while the
    // retained ones keep their connections. The next tick re-checks it and stops serving with the fixed R1 state.
    assert!(matches!(
        Store::connect(&c.socket, c.port, "postgres", "relay_serving"),
        Err(Error::Rejected)
    ));
    let maintenance = Arc::get_mut(&mut f.maintenance).unwrap();
    assert!(
        maintenance.tick(&mut owner).is_err(),
        "the tick refuses restart_after_crash = on"
    );
    assert_eq!(maintenance.operator_state(), Some(OperatorState::Inventory));
    assert!(!maintenance.healthy());
    assert!(
        matches!(store.execute(read()), Err(Error::Disconnected)),
        "the retained Store stops serving"
    );
    assert!(maintenance.tick(&mut owner).is_err(), "until a startup");
}

#[test]
fn a_failed_crash_restart_read_at_a_tick_fails_the_tick_without_an_operator_state() {
    // E1-opus-02: only an effective value other than `off` is the configuration fault that latches the R1 inventory
    // state. A failed read on a live connection (a cancel, a timeout; here the labelled one-shot fault) fails the tick
    // like the orphan check before it, and the next tick reads again and serves. Before the fix it latched Inventory.
    use sigrelay_relay_postgres::maintenance::Inject;
    let mut h = super::custody::H::new(
        sigrelay_relay_postgres::custody::Config::default(),
        1,
        super::custody::DAY,
    );
    h.m.inject(Some(Inject::FailRestartRead));
    assert!(h.tick().is_err(), "the read failed");
    assert_eq!(h.m.failed_step(), Some("crash_restart"));
    assert_eq!(h.m.operator_state(), None, "no operator state");
    assert!(!h.m.healthy(), "the failed tick revoked the permit");
    h.tick().unwrap();
    assert!(h.m.healthy(), "the next tick serves again");
}

#[test]
fn a_cold_start_with_crash_restart_on_reports_the_inventory_state() {
    let c = support::Cluster::initialized();
    set_crash_restart(&c, true);
    let mut m = Maintenance::default();
    let db = "postgres";
    // SH-ASTRA-02: the operator's initial connection keeps the reason as the fixed R1 inventory state.
    let refused = m.connect_maintenance(&c.socket, c.port, db);
    assert!(matches!(refused, Err(Error::Rejected)));
    assert_eq!(
        m.operator_state(),
        Some(OperatorState::Inventory),
        "operator:r1_inventory at a cold start"
    );
    assert!(!m.gate().is_open() && !m.healthy());
    // Clients are refused without a reason, and serving stays closed.
    assert!(matches!(
        Store::connect(&c.socket, c.port, "postgres", "relay_serving"),
        Err(Error::Rejected)
    ));
    assert!(m
        .connect(&c.socket, c.port, "postgres", "relay_serving")
        .is_err());
    assert!(!m.gate().is_open());
    // With the setting corrected, the same path connects and a startup clears the state and opens serving.
    set_crash_restart(&c, false);
    let mut store = m.connect_maintenance(&c.socket, c.port, db).unwrap();
    store.set_test_clock(support::fixed());
    m.startup(&mut store).unwrap();
    assert_eq!(m.operator_state(), None);
    assert!(m.gate().is_open());
}

#[test]
fn a_refused_maintenance_reconnect_keeps_the_first_operator_state() {
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    // A first diagnosis: a startup on a failing host clock latches HostClock before any SQL.
    let host = TestHost::new(10_000, 1_000_000);
    host.fail(true);
    let mut m = Maintenance::default();
    m.set_test_host(host);
    assert!(m.startup(&mut store).is_err());
    assert_eq!(m.operator_state(), Some(OperatorState::HostClock));
    drop(store);
    set_crash_restart(&c, true);
    // SH-ASTRA-06: the refused reconnect does not replace that diagnosis; serving stays closed.
    let refused = m.connect_maintenance(&c.socket, c.port, "postgres");
    assert!(matches!(refused, Err(Error::Rejected)));
    assert_eq!(
        m.operator_state(),
        Some(OperatorState::HostClock),
        "the first latch is kept"
    );
    assert!(!m.gate().is_open() && !m.healthy());
}

#[test]
fn sessions_of_the_recovered_instance_do_not_close_serving_again() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let gate = f.maintenance.gate().clone();
    let mut first = f.store();
    let mut stale = f.store();
    let retired = f.store();
    stale.execute(read()).unwrap();
    // A restart; the first session to notice closes serving, and a full startup reopens it on the new instance.
    c.control("stop");
    c.control("restart");
    assert!(first.execute(read()).is_err());
    assert!(!gate.is_open());
    let mut owner = c.store(&f.db, support::fixed());
    let maintenance = Arc::get_mut(&mut f.maintenance).unwrap();
    maintenance.startup(&mut owner).unwrap();
    assert!(gate.is_open());
    // B4-opus-01: sessions still held from before the restart fail on their next use or retirement, and report the
    // crash this startup recovered from. Serving stays open; each dead session is retired and replaced.
    assert!(stale.execute(read()).is_err());
    assert!(gate.is_open() && maintenance.healthy(), "a stale loss");
    assert!(
        matches!(stale.execute(read()), Err(Error::Disconnected)),
        "retired without SQL"
    );
    assert!(retired.close_confirmed(&mut owner).is_err());
    assert!(gate.is_open() && maintenance.healthy(), "stale retirement");
    maintenance.tick(&mut owner).unwrap();
    let mut replacement = c.attached(maintenance, &f.db, support::fixed()).unwrap();
    replacement.execute(read()).unwrap();
    // Controls: a lost connection on the current instance still closes serving, through use and through retirement,
    // also after an in-process startup on the same instance.
    let other = c.attached(maintenance, &f.db, support::fixed()).unwrap();
    let mut sql = c.sql(&f.db);
    let ended: i64 = sql
        .query_one(
            "SELECT count(*) FILTER (WHERE pg_terminate_backend(pid, 5000)) FROM pg_stat_activity \
             WHERE usename = 'relay_serving'",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(ended, 2);
    drop(sql);
    assert!(replacement.execute(read()).is_err());
    assert!(!gate.is_open(), "a current-instance loss closes");
    maintenance.startup(&mut owner).unwrap();
    assert!(gate.is_open());
    assert!(other.close_confirmed(&mut owner).is_err());
    assert!(!gate.is_open(), "a current-instance retirement closes");
}
