pub mod listener;
use sigrelay_relay_postgres::{maintenance::Maintenance, Clock, Store};
use std::{path::PathBuf, process::Command, sync::Arc};
pub struct Cluster {
    pub folder: PathBuf,
    pub socket: PathBuf,
    pub port: u16,
    pub role: String,
    #[allow(dead_code, reason = "holds the reserved port through fixture teardown")]
    pub port_guard: Arc<listener::PortGuard>,
    /// True for a copy of the verified bootstrapped template: `initialize` has already run.
    #[allow(dead_code, reason = "the residual binary uses only fresh clusters")]
    pub initialized: bool,
}
const CLUSTER_PY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/cluster.py");
/// The build profile keys the template (the adapter's feature set).
#[allow(dead_code, reason = "the residual binary uses only fresh clusters")]
pub const PROFILE: &str = if cfg!(feature = "v2-dev-2-proto") {
    "proto"
} else {
    "default"
};
/// Run cluster.py. Callers hold `listener::serial()`: every process creation in the fixtures is serialized so that
/// no child can inherit another test's listening socket (the listener regressions).
pub fn cluster_py(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg(CLUSTER_PY)
        .args(args)
        .stderr(std::process::Stdio::inherit())
        .output()
        .unwrap()
}
impl Cluster {
    /// A fresh `initdb` cluster with the bootstrap roles and helpers; tests that exercise `initialize` use this.
    pub fn new() -> Self {
        Self::start(&["start-lines"], false)
    }
    /// A private copy-on-write clone of the verified bootstrapped template (META-042 C4A-TEST-TIME): its own data
    /// directory, socket, ephemeral port and cleanup, the same settings and roles, `initialize` already done.
    #[allow(dead_code, reason = "the residual binary uses only fresh clusters")]
    pub fn initialized() -> Self {
        ensure_template();
        Self::start(&["start-template-lines", PROFILE], true)
    }
    fn start(args: &[&str], initialized: bool) -> Self {
        let _serial = listener::serial();
        let (guard, address) = listener::PortGuard::reserve();
        let port = address.port().to_string();
        let mut args = args.to_vec();
        args.push(&port);
        let o = cluster_py(&args);
        assert!(o.status.success(), "cluster start failed");
        let text = String::from_utf8(o.stdout).unwrap();
        let v: Vec<_> = text.lines().collect();
        Self {
            folder: v[0].into(),
            socket: v[1].into(),
            port: v[2].parse().unwrap(),
            role: v[3].into(),
            port_guard: Arc::new(guard),
            initialized,
        }
    }
    /// META042 CLOCK (decision CLOCK-D3 T2(a)): `clock` is the session's labelled test relay clock; a maintenance
    /// started on the session reads relay time from it, as the injected clock did before CLOCK.
    pub fn store(&self, db: &str, clock: Clock) -> Store {
        let mut s = Store::connect(&self.socket, self.port, db, "relay_maintenance").unwrap();
        s.set_test_clock(clock);
        s.use_fixed_fixture_enrollment();
        s
    }
    pub fn serving(&self, db: &str, clock: Clock) -> Store {
        let mut s = Store::connect(&self.socket, self.port, db, "relay_serving").unwrap();
        s.set_test_clock(clock);
        s
    }
    /// A serving session connected and attached under the gate's read guard.
    #[allow(
        dead_code,
        reason = "META042 CLOCK: the residual binary attaches on production relay time"
    )]
    pub fn attached(
        &self,
        m: &Maintenance,
        db: &str,
        clock: Clock,
    ) -> Result<Store, sigrelay_relay_interface::Error> {
        m.connect(&self.socket, self.port, db, "relay_serving")
            .map(|mut s| {
                s.set_test_clock(clock);
                s
            })
    }
    /// A maintenance-role control session attached the same way.
    pub fn attached_control(
        &self,
        m: &Maintenance,
        db: &str,
        clock: Clock,
    ) -> Result<Store, sigrelay_relay_interface::Error> {
        m.connect(&self.socket, self.port, db, "relay_maintenance")
            .map(|mut s| {
                s.set_test_clock(clock);
                s
            })
    }
    #[allow(
        dead_code,
        reason = "C5b: the residual load writes through gated stores only"
    )]
    pub fn serving_sql(&self, db: &str) -> postgres::Client {
        self.try_serving_sql(db).unwrap()
    }
    pub fn try_serving_sql(&self, db: &str) -> Result<postgres::Client, postgres::Error> {
        self.connect_sql_role(db, "relay_serving")
    }
    pub fn sql(&self, db: &str) -> postgres::Client {
        self.connect_sql_role(db, &self.role).unwrap()
    }
    fn connect_sql_role(&self, db: &str, role: &str) -> Result<postgres::Client, postgres::Error> {
        postgres::Config::new()
            .host_path(&self.socket)
            .port(self.port)
            .user(role)
            .dbname(db)
            .connect(postgres::NoTls)
    }
    pub fn control(&self, action: &str) {
        let _serial = listener::serial();
        let mut c = Command::new("python3");
        c.args([concat!(env!("CARGO_MANIFEST_DIR"), "/cluster.py"), action])
            .arg(&self.folder);
        if action == "stop" {
            c.arg("immediate");
        }
        assert!(c.status().unwrap().success(), "cluster control failed");
    }
}
impl Drop for Cluster {
    fn drop(&mut self) {
        let _serial = listener::serial();
        let result = Command::new("python3")
            .args([CLUSTER_PY, "destroy"])
            .arg(&self.folder)
            .arg(self.port.to_string())
            .status();
        if !result.is_ok_and(|status| status.success()) {
            if std::thread::panicking() {
                eprintln!("cluster cleanup failed during test unwind");
            } else {
                panic!("cluster cleanup failed");
            }
        }
    }
}
/// `cluster_py` under the process-creation lock (for callers that do not already hold it).
#[allow(dead_code, reason = "the residual binary uses only fresh clusters")]
pub fn cluster_py_serial(args: &[&str]) -> std::process::Output {
    let _serial = listener::serial();
    cluster_py(args)
}
/// Build the profile's template once per source digest: a fresh cluster, `initialize`, the startup R1 checks
/// without a maintenance cycle (raw L facts must be clean), a clean stop, then an atomic publish with a byte
/// manifest. Serialized in-process and across test processes by an exclusive file lock.
#[allow(dead_code, reason = "the residual binary uses only fresh clusters")]
pub fn ensure_template() {
    static READY: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
    let mut ready = READY.lock().unwrap_or_else(|e| e.into_inner());
    if *ready {
        return;
    }
    let path = String::from_utf8(cluster_py_serial(&["template-lock", PROFILE]).stdout).unwrap();
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.trim())
        .unwrap();
    lock.lock().unwrap();
    let state = cluster_py_serial(&["template-state", PROFILE]);
    assert!(state.status.success(), "partial or corrupt template");
    if String::from_utf8(state.stdout).unwrap().trim() == "absent" {
        let c = Cluster::new();
        let mut store = c.store("postgres", fixed());
        store.initialize().unwrap();
        let report = sigrelay_relay_postgres::maintenance::verify_bootstrap(&mut store).unwrap();
        assert!(report.clean(), "template layout not clean");
        drop(store);
        preburn_template(&c);
        let folder = c.folder.to_str().unwrap().to_owned();
        assert!(cluster_py_serial(&["stop", &folder]).status.success());
        assert!(cluster_py_serial(&["template-publish", PROFILE, &folder])
            .status
            .success());
    }
    // Full byte check of the template once per test process; each clone then checks names, sizes and timestamps.
    assert!(
        cluster_py_serial(&["template-verify", PROFILE])
            .status
            .success(),
        "template differs from its manifest"
    );
    lock.unlock().unwrap();
    *ready = true;
}
/// XIDs a template clone keeps below its first pre-burn target (`att_end − R`) for the test setup before startup.
const TEMPLATE_XID_MARGIN: u64 = 1 << 16;
/// META042 C5b (AWS Full time): the shared template is pre-burned once, through the production pre-burn loop (the
/// fixed `CALL relay.relay_burn` path, `preburn_on`), to `TEMPLATE_XID_MARGIN` below the first attempt's pre-burn
/// target `att_end − R` (design 3.4 step 2). Without it every clone's startup attempt burns about 2²⁰ XIDs itself
/// (about 1.8 s and 46 MB of WAL per test). The bootstrap record (`att_end`, `cov_xid_b`) is unchanged, so a clone's
/// first attempt still runs the whole segment-start protocol (cap, pre-burn of the margin, gate bound, reservation,
/// burn to `t_0`); the real-bootstrap tests keep the full first pre-burn.
fn preburn_template(c: &Cluster) {
    let mut sql = c.sql("postgres");
    let att_end: i64 = sql
        .query_one("SELECT min(att_end) FROM (SELECT att_end FROM relay_maint.round_a UNION ALL SELECT att_end FROM relay_maint.round_b) r", &[])
        .unwrap()
        .get(0);
    let target = u64::try_from(att_end).unwrap() - (1 << 13) - TEMPLATE_XID_MARGIN;
    sigrelay_relay_postgres::maintenance::preburn_on(&mut sql, target, 1 << 21).unwrap();
    let n: i64 = sql
        .query_one(
            "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
            &[],
        )
        .unwrap()
        .get(0);
    assert!(u64::try_from(n).unwrap() >= target, "template pre-burn");
    // The burn leaves only commit records; a checkpoint keeps the clone's restart and WAL small.
    sql.batch_execute("CHECKPOINT").unwrap();
}
/// META042 C4b: the number of messages (part-0 rows) in every slot that holds a file page, for test assertions.
#[allow(dead_code, reason = "not every test binary counts custody")]
pub fn custody_count(sql: &mut postgres::Client) -> i64 {
    custody_rows(sql, "part=0")
}
/// The number of slot rows matching `filter` (a fixed test predicate) over every slot that holds a file page.
#[allow(dead_code, reason = "not every test binary counts custody")]
pub fn custody_rows(sql: &mut postgres::Client, filter: &str) -> i64 {
    let slots: Vec<i32> = sql
        .query("SELECT substring(relname FROM 10)::int4 FROM pg_class WHERE relnamespace='relay'::regnamespace AND relkind='r' AND relname ~ '^custody_s[0-9]+$' AND pg_relation_size(oid) > 0", &[])
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    if slots.is_empty() {
        return 0;
    }
    let union: Vec<String> = slots
        .iter()
        .map(|s| format!("SELECT count(*) AS n FROM relay.custody_s{s} WHERE {filter}"))
        .collect();
    sql.query_one(
        &format!(
            "SELECT coalesce(sum(n),0)::int8 FROM ({}) u",
            union.join(" UNION ALL ")
        ),
        &[],
    )
    .unwrap()
    .get(0)
}
pub fn fixed() -> Clock {
    Arc::new(|| 100)
}

#[test]
fn cluster_drop_during_unwind_removes_data_and_socket() {
    let c = Cluster::new();
    let folder = c.folder.clone();
    let socket = c.socket.clone();
    let port = c.port;
    let guard = c.port_guard.clone();
    assert!(folder.join("data/PG_VERSION").is_file());
    let result = std::panic::catch_unwind(|| {
        let _cluster = c;
        panic!("test unwind");
    });
    assert!(result.is_err());
    assert!(!folder.exists());
    assert!(!socket.exists());
    guard.assert_closed((std::net::Ipv4Addr::LOCALHOST, port).into());
}
