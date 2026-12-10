//! META042 CLOCK engine cases (accepted design 2.1; catalog design 3.3 `T_max`, 3.6 R1b; decisions CLOCK-D1..D3).
//!
//! Every case but the production-host one runs on the labelled [`TestHost`] (CLOCK-D3 T2(b)). Only the host's `E`,
//! `β` and `W` are substituted; the baseline write, the high-water step, the install after durable, and every read of
//! relay time are the production path. No case uses the labelled test relay clock. A template clone's bootstrap
//! record is `(0, zero boot, 100, 100)`, so a harness's first startup takes the cross-boot rule.
use super::custody::{fetch, id, DAY};
use super::*;
use sigrelay_relay_postgres::crash::{self, Act};
use sigrelay_relay_postgres::custody::Config;
use sigrelay_relay_postgres::maintenance::{Inject, OperatorState, TestHost};
use sigrelay_relay_postgres::round::clock::{PERMIT_MS, R_RES_MS};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const T0: i64 = 1_000_000;
const HOUR: i64 = 3_600_000;

fn config() -> Config {
    Config {
        round_ms: 0,
        ..Config::default()
    }
}

fn maintenance_store(c: &support::Cluster) -> Store {
    Store::connect(&c.socket, c.port, "postgres", "relay_maintenance").unwrap()
}

/// The authoritative record's clock fields, read by SQL.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rec {
    seq: i64,
    missed: i64,
    anomalies: i64,
    cov: (i64, Vec<u8>, i64, i64),
    hw: (i64, Vec<u8>, i64, i64),
}

fn record(c: &mut postgres::Client) -> Rec {
    let r = c
        .query_one(
            "WITH r AS (SELECT * FROM relay_maint.round_a UNION ALL SELECT * FROM relay_maint.round_b) \
             SELECT seq, missed, clock_anomalies, cov_e_ms, cov_boot, cov_w_ms, cov_t_ms, hw_e_ms, hw_boot, hw_w_ms, \
             hw_t_ms FROM r ORDER BY gen DESC LIMIT 1",
            &[],
        )
        .unwrap();
    Rec {
        seq: r.get(0),
        missed: r.get(1),
        anomalies: r.get(2),
        cov: (r.get(3), r.get(4), r.get(5), r.get(6)),
        hw: (r.get(7), r.get(8), r.get(9), r.get(10)),
    }
}

/// A short-lived superuser connection usable from inside a crash hook.
fn superuser(c: &support::Cluster) -> impl Fn() -> postgres::Client {
    let (socket, port, role) = (c.socket.clone(), c.port, c.role.clone());
    move || {
        postgres::Config::new()
            .host_path(&socket)
            .port(port)
            .user(&role)
            .dbname("postgres")
            .connect(postgres::NoTls)
            .unwrap()
    }
}

/// A template clone on a test host, one queue of `retention`, maintenance started.
struct F {
    c: support::Cluster,
    host: Arc<TestHost>,
    m: Maintenance,
    owner: Option<Store>,
    nonce: u32,
}

impl F {
    fn new(e: i64, w: i64, retention: i64) -> F {
        let mut f = F {
            c: support::Cluster::initialized(),
            host: TestHost::new(e, w),
            m: Maintenance::with_config(config()),
            owner: None,
            nonce: 1,
        };
        f.startup().unwrap();
        let d = Direction {
            route: id(1, 0),
            queue: id(2, 0),
            sender: id(3, 0),
            recipient: id(3, 0),
            retention_ms: retention as u64,
            context: [5; 32],
            item: [6; 48],
            key_id: [7; 32],
            indices: [0; 2],
            direction: 0x8300,
        };
        let v = Device {
            device: id(4, 0),
            account: id(3, 0),
            generation: 2,
            enrolled_after: 0,
        };
        let owner = f.owner.as_mut().unwrap();
        owner.use_fixed_fixture_enrollment();
        owner.provision(&d, &v).unwrap();
        f
    }
    /// A new maintenance process (its in-memory state is gone; the host and the cluster stay).
    fn new_process(&mut self) {
        self.owner = None;
        self.m = Maintenance::with_config(config());
    }
    fn startup(&mut self) -> Result<(), Error> {
        if self.owner.is_none() {
            self.owner = Some(maintenance_store(&self.c));
        }
        self.m.set_test_host(self.host.clone());
        self.m.startup(self.owner.as_mut().unwrap())
    }
    fn tick(&mut self) -> Result<(), Error> {
        if self.owner.is_none() {
            self.owner = Some(maintenance_store(&self.c));
        }
        self.m.tick(self.owner.as_mut().unwrap())
    }
    /// A serving session on production relay time (no labelled test relay clock).
    fn serving(&self) -> Store {
        self.m
            .connect(&self.c.socket, self.c.port, "postgres", "relay_serving")
            .unwrap()
    }
    /// One admission whose send deadline is 50 s after the current relay time.
    fn submit(&mut self, s: &mut Store) -> Result<(), Error> {
        let t = self.m.relay_time().unwrap() as u64;
        let env = super::wire::envelope_with(self.nonce, 0, t + 50_000, &[]);
        self.nonce += 1;
        let limits = sigrelay_relay_conformance::limits::unmetered();
        let r = s.execute(Input::Submit(Admission {
            account: id(3, 0),
            device: id(4, 0),
            generation: 2,
            enrollment: [0; 16],
            route: id(1, 0),
            envelope: &env,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, id(1, 0)),
        }))?;
        assert_eq!(r[0][24..26], 0x9201u16.to_be_bytes(), "admitted");
        Ok(())
    }
    fn record(&self) -> Rec {
        record(&mut self.c.sql("postgres"))
    }
}

#[test]
fn the_startup_baseline_is_written_after_the_miss_and_before_any_burn_then_installed() {
    // Accepted 2.1 and design 3.6 step 2: the startup baseline write is an UPDATE of the authoritative record under
    // the pair locks before any burn; it is installed only after it is durable, and relay time then advances with `E`.
    let mut f = F::new(10_000, T0, DAY);
    // The first startup took the cross-boot rule over the bootstrap record: T₀ = max(W, 100 + max(W − 100, E)) = W.
    let r = f.record();
    assert_eq!(r.hw, (10_000, TestHost::BOOT.to_vec(), T0, T0));
    assert_eq!(f.m.relay_time().unwrap(), T0);
    // A new process in the same boot, ten minutes later.
    f.host.advance(600_000);
    f.new_process();
    let sql = superuser(&f.c);
    let at_point = Rc::new(RefCell::new(None));
    let order = Rc::new(RefCell::new(Vec::new()));
    let (a, o) = (at_point.clone(), order.clone());
    crash::set_hook(Some(Box::new(move |p| {
        o.borrow_mut().push(p);
        if p == "r1b.after_baseline" {
            *a.borrow_mut() = Some(record(&mut sql()));
        }
        Act::Go
    })));
    let started = f.startup();
    crash::set_hook(None);
    started.unwrap();
    let order = order.borrow().clone();
    let at = order
        .iter()
        .position(|p| *p == "r1b.after_baseline")
        .expect("R1b wrote the baseline");
    assert!(
        !order[..at]
            .iter()
            .any(|p| p.starts_with("segment.") || *p == "burn.after"),
        "{order:?}"
    );
    assert!(!order.contains(&"r1b.after_miss"), "no deadline passed");
    assert!(order[at..].contains(&"segment.before_preburn"));
    // Same boot: T₀ = max(W_now, hw_t + (E_now − hw_e)), durable at the point.
    let durable = at_point.borrow().clone().unwrap();
    assert_eq!(
        durable.hw,
        (610_000, TestHost::BOOT.to_vec(), T0 + 600_000, T0 + 600_000)
    );
    assert_eq!(f.m.relay_time().unwrap(), T0 + 600_000);
    // Between baseline changes relay time advances exactly with `E`.
    f.host.advance(1_234);
    assert_eq!(f.m.relay_time().unwrap(), T0 + 601_234);
}

#[test]
fn a_wall_step_is_adopted_only_at_a_durable_change_and_a_backward_step_never_lowers_relay_time() {
    // Accepted 2.1's example: a forward step of `W` is not read until the final transaction commits the candidate;
    // the correction never lowers `T`; a restart in the same boot computes from the durable baseline.
    let mut f = F::new(10_000, T0, DAY);
    f.host.advance(10_000);
    assert_eq!(f.m.relay_time().unwrap(), T0 + 10_000);
    f.host.step_wall(T0 + HOUR + 10_000);
    assert_eq!(
        f.m.relay_time().unwrap(),
        T0 + 10_000,
        "not adopted before a durable change"
    );
    let anomalies = f.record().anomalies;
    f.host.advance(2_000);
    f.tick().unwrap();
    // The final transaction's candidate max(W_c, T_b + E_c − E_b), durable, then installed.
    assert_eq!(f.m.relay_time().unwrap(), T0 + HOUR + 12_000);
    assert_eq!(f.record().hw.3, T0 + HOUR + 12_000);
    assert_eq!(
        f.record().anomalies,
        anomalies + 1,
        "the step is a clock divergence"
    );
    // The wall clock is corrected: relay time keeps its value and advances with `E`.
    f.host.step_wall(T0 + 13_000);
    f.host.advance(1_000);
    assert_eq!(f.m.relay_time().unwrap(), T0 + HOUR + 13_000);
    f.tick().unwrap();
    assert_eq!(f.m.relay_time().unwrap(), T0 + HOUR + 13_000);
    assert_eq!(f.record().hw.3, T0 + HOUR + 13_000, "never lowered");
    // A restart in the same boot after the correction: T₀ = max(W, hw_t + ΔE) stays ahead of `W`.
    f.host.advance(7_000);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.m.relay_time().unwrap(), T0 + HOUR + 20_000);
    assert!(f.m.healthy());
}

#[test]
fn startup_baselines_follow_the_same_boot_and_cross_boot_rules() {
    let mut f = F::new(10_000, T0, DAY);
    // Same boot, 20 minutes later, the wall clock set back 5 minutes: T₀ = hw_t + (E_now − hw_e).
    f.host.advance(1_200_000);
    f.host.step_wall(f.host.wall() - 300_000);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.m.relay_time().unwrap(), T0 + 1_200_000);
    let before = f.record();
    // Another boot: `E` restarts; the wall clock moved three hours past `hw_w`. T₀ = hw_t + max(W − hw_w, E), and
    // the deadline passed during the downtime, so R1b counts the miss.
    let boot = [0x42; 16];
    f.host.reboot(boot, 5_000, before.hw.2 + 3 * HOUR);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.m.relay_time().unwrap(), before.hw.3 + 3 * HOUR);
    let after = f.record();
    assert_eq!(after.hw.1, boot.to_vec());
    assert_eq!(after.missed, before.missed + 1);
    assert_eq!(after.anomalies, before.anomalies);
    // Another boot with the wall clock set back across it (W − hw_w < E): an anomaly, and T₀ = hw_t + E.
    f.host.reboot([0x43; 16], 60_000, after.hw.2 + 1_000);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.m.relay_time().unwrap(), after.hw.3 + 60_000);
    let set_back = f.record();
    assert_eq!(
        set_back.anomalies,
        after.anomalies + 1,
        "written with the R1b baseline"
    );
    assert_eq!(
        set_back.missed,
        after.missed + 1,
        "a cross-boot anomaly counts as missed"
    );
}

#[test]
fn a_suspend_counts_against_the_serving_permit_and_the_deadline() {
    // `E` counts suspend (CLOCK_BOOTTIME / macOS CLOCK_MONOTONIC). The host sleeps: `E` and `W` advance while no
    // process time passes and no tick runs. Before CLOCK the permit was a process `Instant`, which stopped.
    let mut f = F::new(10_000, T0, DAY);
    let mut s = f.serving();
    f.submit(&mut s).unwrap();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
    assert!(f.m.healthy());
    f.host.advance(PERMIT_MS + 60_000);
    assert!(!f.m.healthy(), "the permit ended during the suspend");
    assert!(fetch(&mut s, 0, 0, 64).is_err(), "serving refused at once");
    // The deadline `D` passed during a longer suspend: the next round counts the miss once (same-boot rule on `E`).
    f.host.advance(R_RES_MS);
    let missed = f.record().missed;
    f.tick().unwrap();
    assert_eq!(f.record().missed, missed + 1);
    assert!(f.m.healthy());
    let mut s = f.serving();
    assert!(fetch(&mut s, 0, 0, 64).is_ok());
}

#[test]
fn a_crash_after_the_startup_baseline_write_recovers_from_the_durable_baseline() {
    // The crash point `r1b.after_baseline` (after the commit and the install): a real engine crash there, the
    // supervisor's restart, then a new process computes T₀ from the baseline the crashed startup made durable.
    let mut f = F::new(10_000, T0, DAY);
    let mut s = f.serving();
    f.submit(&mut s).unwrap();
    drop(s);
    f.host.advance(600_000);
    f.new_process();
    let folder = f.c.folder.to_str().unwrap().to_owned();
    let sql = superuser(&f.c);
    let fired = Rc::new(Cell::new(false));
    let durable = Rc::new(RefCell::new(None));
    let (hit, d) = (fired.clone(), durable.clone());
    crash::set_hook(Some(Box::new(move |p| {
        if p == "r1b.after_baseline" && !hit.get() {
            hit.set(true);
            *d.borrow_mut() = Some(record(&mut sql()));
            let o = support::cluster_py_serial(&["stop", &folder, "immediate"]);
            assert!(o.status.success(), "immediate stop failed");
        }
        Act::Go
    })));
    let started = f.startup();
    crash::set_hook(None);
    assert!(fired.get(), "crash point not reached");
    assert!(started.is_err(), "the crashed startup failed");
    assert!(!f.m.gate().is_open());
    let crashed = durable.borrow().clone().unwrap();
    assert_eq!(
        crashed.hw,
        (610_000, TestHost::BOOT.to_vec(), T0 + 600_000, T0 + 600_000)
    );
    f.owner = None;
    f.c.control("restart");
    assert_eq!(f.record().hw, crashed.hw, "the baseline write was durable");
    f.host.advance(5_000);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.m.relay_time().unwrap(), T0 + 605_000);
    assert_eq!(f.record().missed, crashed.missed);
    let mut s = f.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn the_frontier_ends_at_t_max_once_serving_could_no_longer_read() {
    // Catalog design 3.3: frontier `[c, min(n, T_max)]`, `T_max = hw_t + (cov_e + 45 min − hw_e)`.
    let mut f = F::new(10_000, T0, DAY);
    let r = f.record();
    assert_eq!(r.cov, (10_000, TestHost::BOOT.to_vec(), T0, T0));
    assert_eq!(r.hw, (10_000, TestHost::BOOT.to_vec(), T0, T0));
    // Two hours pass in the same process without a tick (the permit lapsed after 45 minutes).
    f.host.advance(2 * HOUR);
    f.tick().unwrap();
    let (c, n, t_max) = f.m.last_frontier().unwrap();
    assert_eq!((c, n), (T0, T0 + 2 * HOUR));
    assert_eq!(t_max, T0 + PERMIT_MS);
    assert!(t_max < n);
    // After a startup write the bound is at least the durable T₀ (CLOCK interpretation; serving stays closed).
    let anchor = f.record();
    f.host.reboot([0x44; 16], 1_000, anchor.hw.2 + 60_000);
    f.new_process();
    f.startup().unwrap();
    let (c, n, t_max) = f.m.last_frontier().unwrap();
    let t0 = anchor.hw.3 + 60_000;
    assert_eq!((c, n), (anchor.cov.3, t0));
    assert_eq!(t_max, t0, "another boot: hw_t = T₀");
}

#[test]
fn a_failed_host_clock_is_the_operator_state() {
    // Decision CLOCK-D2: no reading, no relay time, no permit; maintenance refuses with a fixed operator status
    // until a new startup on a working host clock.
    let mut f = F::new(10_000, T0, DAY);
    assert!(f.m.healthy());
    f.host.fail(true);
    assert!(!f.m.healthy(), "the permit reads E");
    assert!(f.tick().is_err());
    assert_eq!(f.m.operator_state(), Some(OperatorState::HostClock));
    assert_eq!(OperatorState::HostClock.status(), "operator:host_clock");
    f.host.fail(false);
    assert!(
        f.tick().is_err(),
        "the operator state holds until a new startup"
    );
    f.startup().unwrap();
    assert!(f.m.healthy());
    // A startup on a failing host refuses before any SQL.
    f.host.fail(true);
    f.new_process();
    assert!(f.startup().is_err());
    assert_eq!(f.m.operator_state(), Some(OperatorState::HostClock));
}

#[test]
fn a_fresh_database_starts_on_time_on_a_long_running_host() {
    // CLOCK item 5 (C5a interpretation 14): `initialize` writes a real host reading, so the first startup in the same
    // boot is on time. Before CLOCK the record had a zero boot and `cov_w` = relay time, so this startup took the
    // cross-boot rule, `max(W − cov_w, E)` = ten days > R_res, and counted a miss.
    let c = support::Cluster::new();
    let host = TestHost::new(10 * DAY, 1_700_000_000_000);
    let mut store = maintenance_store(&c);
    store.set_test_host(host.clone());
    store.initialize().unwrap();
    let r = record(&mut c.sql("postgres"));
    let stamp = (
        10 * DAY,
        TestHost::BOOT.to_vec(),
        1_700_000_000_000,
        1_700_000_000_000,
    );
    assert_eq!(
        (r.cov.clone(), r.hw.clone(), r.missed),
        (stamp.clone(), stamp, 0)
    );
    host.advance(60_000);
    let mut m = Maintenance::with_config(config());
    m.set_test_host(host.clone());
    m.startup(&mut store).unwrap();
    assert_eq!(record(&mut c.sql("postgres")).missed, 0);
    assert_eq!(m.pool_stats().misses, 0);
    assert_eq!(m.relay_time().unwrap(), 1_700_000_060_000);
}

#[test]
fn the_production_host_clock_bootstraps_starts_and_serves() {
    // No labelled source anywhere: `relay/hostclock` and the system clock, end to end.
    let c = support::Cluster::new();
    let mut store = maintenance_store(&c);
    store.initialize().unwrap();
    let wall = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    };
    let r = record(&mut c.sql("postgres"));
    let boot = sigrelay_relay_hostclock::boot_id().unwrap();
    assert_eq!(r.cov.1, boot.to_vec());
    assert!(r.cov.0 > 0 && r.cov.0 <= sigrelay_relay_hostclock::elapsed_ms().unwrap());
    assert!((wall() - r.cov.2).abs() < 60_000, "cov_w is the wall clock");
    assert_eq!(r.cov, r.hw);
    let mut m = Maintenance::default();
    m.startup(&mut store).unwrap();
    assert!(m.healthy());
    assert_eq!(record(&mut c.sql("postgres")).missed, 0);
    let t1 = m.relay_time().unwrap();
    let t2 = m.relay_time().unwrap();
    assert!(r.cov.3 <= t1 && t1 <= t2 && t2 <= wall() + 60_000);
}

/// Every crash point a startup passes, in order.
fn points() -> Rc<RefCell<Vec<&'static str>>> {
    let order = Rc::new(RefCell::new(Vec::new()));
    let o = order.clone();
    crash::set_hook(Some(Box::new(move |p| {
        o.borrow_mut().push(p);
        Act::Go
    })));
    order
}

#[test]
fn a_latched_operator_state_blocks_the_startup_baseline_write() {
    // C6 round 2 (C6-SOL-02): once an operator state is latched nothing else runs, the R1b baseline write included;
    // (C6-SOL-01) the startup stays latched until R1b succeeded. The labelled seam latches the state right after
    // R1b's miss step, the only point before the baseline block.
    let mut f = F::new(10_000, T0, DAY);
    let before = f.record();
    f.host.advance(600_000);
    f.new_process();
    f.m.inject(Some(Inject::LatchBeforeBaseline));
    let order = points();
    let failed = f.startup();
    assert!(failed.is_err(), "the startup stopped at the latch");
    assert_eq!(f.m.operator_state(), Some(OperatorState::Worker));
    assert!(
        f.m.reconcile_required(),
        "the partial startup stays latched"
    );
    assert!(f.m.relay_time().is_err(), "no baseline installed");
    assert_eq!(f.record().hw, before.hw, "the baseline was not written");
    assert!(!f.m.healthy() && !f.m.gate().is_open());
    for _ in 0..2 {
        assert!(f.tick().is_err());
    }
    let seen = order.borrow().clone();
    assert!(
        !seen
            .iter()
            .any(|p| *p == "r1b.after_baseline" || p.starts_with("segment.") || *p == "burn.after"),
        "{seen:?}"
    );
    // A fresh startup (the seam fired once) writes and installs the baseline.
    order.borrow_mut().clear();
    let r = f.startup();
    crash::set_hook(None);
    r.unwrap();
    assert!(order.borrow().contains(&"r1b.after_baseline"));
    assert_eq!(f.record().hw.3, T0 + 600_000);
    assert_eq!(f.m.relay_time().unwrap(), T0 + 600_000);
    assert_eq!(f.m.operator_state(), None);
}

#[test]
fn a_refused_baseline_block_keeps_every_tick_refused_until_a_fresh_startup_writes_it() {
    // C6-SOL-01 for the baseline write: its block is refused on a live connection (C6's backend-check seam reports a
    // worker at that block's check; no miss is due, so it is the startup's first block). Startup fails; every tick
    // stays refused without running a block; a fresh startup writes the baseline before any burn.
    use sigrelay_relay_postgres::blocks::{set_backend_hook, Offence};
    let mut f = F::new(10_000, T0, DAY);
    let before = f.record();
    f.host.advance(600_000);
    f.new_process();
    let checks = Rc::new(Cell::new(0u32));
    let n = checks.clone();
    set_backend_hook(Some(Box::new(move || {
        n.set(n.get() + 1);
        (n.get() == 1).then_some(Offence::Worker)
    })));
    let order = points();
    let failed = f.startup();
    assert!(failed.is_err(), "the baseline block was refused");
    assert_eq!(checks.get(), 1, "nothing ran after the refused block");
    assert!(f.m.reconcile_required());
    assert_eq!(f.m.operator_state(), None, "one refusal is no latch");
    assert_eq!(f.record().hw, before.hw);
    assert!(f.m.relay_time().is_err());
    for _ in 0..2 {
        assert!(f.tick().is_err());
        assert_eq!(f.m.failed_step(), Some("reconcile_required"));
    }
    assert_eq!(checks.get(), 1, "a refused tick ran a block");
    assert_eq!(*order.borrow(), vec!["startup.after_r1a"]);
    order.borrow_mut().clear();
    let r = f.startup();
    set_backend_hook(None);
    crash::set_hook(None);
    r.unwrap();
    let seen = order.borrow().clone();
    let at = seen
        .iter()
        .position(|p| *p == "r1b.after_baseline")
        .unwrap();
    assert!(
        !seen[..at]
            .iter()
            .any(|p| p.starts_with("segment.") || *p == "burn.after"),
        "{seen:?}"
    );
    assert_eq!(f.m.relay_time().unwrap(), T0 + 600_000);
}

/// Counts every block's backend check (C6's seam, passing each) and returns the count.
fn count_blocks() -> Rc<Cell<u32>> {
    let checks = Rc::new(Cell::new(0u32));
    let n = checks.clone();
    sigrelay_relay_postgres::blocks::set_backend_hook(Some(Box::new(move || {
        n.set(n.get() + 1);
        None
    })));
    checks
}

#[test]
fn a_transient_host_clock_failure_on_a_serving_read_stops_serving_and_maintenance_until_startup() {
    // CLOCK-SOL-01: one serving permit check meets a failing host clock and the host recovers at once. Before the
    // fix the next serving request ran SQL on the old permit and the next tick swept, burned and committed. Now the
    // failure latches: serving and maintenance stay stopped (no block, no crash point) until a full startup.
    let mut f = F::new(10_000, T0, DAY);
    let mut s = f.serving();
    f.submit(&mut s).unwrap();
    assert!(fetch(&mut s, 0, 0, 64).is_ok());
    f.host.fail(true);
    assert!(fetch(&mut s, 0, 0, 64).is_err(), "the failing read");
    f.host.fail(false);
    assert!(
        fetch(&mut s, 0, 0, 64).is_err(),
        "serving resumed without a startup"
    );
    assert!(f
        .m
        .connect(&f.c.socket, f.c.port, "postgres", "relay_serving")
        .is_err());
    assert!(!f.m.healthy());
    assert!(f.m.relay_time().is_err());
    let checks = count_blocks();
    let order = points();
    for _ in 0..2 {
        assert!(f.tick().is_err());
        assert_eq!(f.m.operator_state(), Some(OperatorState::HostClock));
        assert_eq!(f.m.failed_step(), Some("operator:host_clock"));
    }
    assert_eq!(checks.get(), 0, "a stopped tick ran a block");
    assert!(order.borrow().is_empty(), "{:?}", order.borrow());
    sigrelay_relay_postgres::blocks::set_backend_hook(None);
    crash::set_hook(None);
    // Only a full successful startup reopens serving.
    f.startup().unwrap();
    assert!(f.m.healthy());
    let mut s = f.serving();
    assert_eq!(fetch(&mut s, 0, 0, 64).unwrap().0.len(), 1);
}

#[test]
fn a_host_clock_failure_seen_during_a_tick_stops_it_before_its_next_block() {
    // CLOCK-SOL-01: a concurrent reader (as a serving request would) meets a failing host clock while the tick's
    // first block (the sweep) runs; the host recovers before the block returns. The tick stops at the next
    // `stopped()` check: no second block, no permit renewed, the operator state latched.
    let mut f = F::new(10_000, T0, DAY);
    let reader = f.m.relay_time_reader();
    let host = f.host.clone();
    let checks = Rc::new(Cell::new(0u32));
    let n = checks.clone();
    sigrelay_relay_postgres::blocks::set_backend_hook(Some(Box::new(move || {
        n.set(n.get() + 1);
        if n.get() == 1 {
            host.fail(true);
            assert!(reader.read().is_err());
            host.fail(false);
        }
        None
    })));
    assert!(f.tick().is_err(), "the tick refused success");
    sigrelay_relay_postgres::blocks::set_backend_hook(None);
    assert_eq!(checks.get(), 1, "a block ran after the failure");
    assert_eq!(f.m.operator_state(), Some(OperatorState::HostClock));
    assert!(!f.m.healthy());
    assert!(f.tick().is_err());
    f.startup().unwrap();
    assert!(f.m.healthy());
}

// ---------------------------------------------------------------------------------------------------------------
// CLOCK-SOL-02 (decision CLOCK-D4): the pre-first-burn startup writes are admitted by the observed-N bound
// `N ≤ att_end − 129` (no gap permit); the segment-start pre-burn cap leaves the allowance `A` unused.

const SEG: i64 = 1 << 20;
const R: i64 = 1 << 13;
const A: i64 = sigrelay_relay_postgres::round::xid::R1B_ALLOWANCE as i64;

/// The authoritative record's `att_end`, and the next full XID, by SQL.
fn att_end(c: &support::Cluster) -> i64 {
    c.sql("postgres")
        .query_one(
            "WITH r AS (SELECT * FROM relay_maint.round_a UNION ALL SELECT * FROM relay_maint.round_b) \
             SELECT att_end FROM r ORDER BY gen DESC LIMIT 1",
            &[],
        )
        .unwrap()
        .get(0)
}
fn next_xid(c: &mut postgres::Client) -> i64 {
    c.query_one(
        "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8",
        &[],
    )
    .unwrap()
    .get(0)
}

/// Labelled: advance the next XID to exactly `target` (the adapter's own burn loop on a superuser session).
fn burn_to(c: &support::Cluster, target: i64) {
    let mut sql = c.sql("postgres");
    let n = next_xid(&mut sql);
    assert!(n <= target, "N = {n} already past {target}");
    sigrelay_relay_postgres::maintenance::burn_on(&mut sql, target as u64, 3 * SEG as u64).unwrap();
    assert_eq!(next_xid(&mut sql), target);
}

/// An expired replay row (a fresh key each call), so the next sweep's DELETE really assigns an XID. The INSERT
/// itself costs one XID: call it before a labelled `burn_to`.
fn expired_replay(c: &support::Cluster) {
    static KEY: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
    let mut logical = [0x5eu8; 32];
    logical[0] = KEY.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    c.sql("postgres")
        .execute(
            "INSERT INTO relay.replay VALUES($1, $2, 1, 1, 100000, 2100)",
            &[&&id(1, 0)[..], &&logical[..]],
        )
        .unwrap();
}

/// Stop the engine `-m immediate` at the first pass of `target`; every point passed is logged with the next XID
/// read right there.
fn arm_stop(c: &support::Cluster, target: &'static str) -> Rc<RefCell<Vec<(&'static str, i64)>>> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let folder = c.folder.to_str().unwrap().to_owned();
    let sql = superuser(c);
    let fired = Rc::new(Cell::new(false));
    crash::set_hook(Some(Box::new(move |p| {
        let n = next_xid(&mut sql());
        l.borrow_mut().push((p, n));
        if p == target && !fired.get() {
            fired.set(true);
            let o = support::cluster_py_serial(&["stop", &folder, "immediate"]);
            assert!(o.status.success(), "immediate stop failed");
        }
        Act::Go
    })));
    log
}

/// Log every point passed with the next XID there (no crash).
fn log_points(c: &support::Cluster) -> Rc<RefCell<Vec<(&'static str, i64)>>> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let sql = superuser(c);
    crash::set_hook(Some(Box::new(move |p| {
        let n = next_xid(&mut sql());
        l.borrow_mut().push((p, n));
        Act::Go
    })));
    log
}

fn seen(log: &Rc<RefCell<Vec<(&'static str, i64)>>>, p: &str) -> Option<i64> {
    log.borrow().iter().find(|(q, _)| *q == p).map(|(_, n)| *n)
}

/// the independent reviewer's sequence (CLOCK-SOL-02): the next round's first segment-start block pre-burns to `S − R` and the engine
/// stops at `segment.after_preburn`, before the reservation; the supervisor restarts it. Returns `S`.
fn crash_after_the_preburn(f: &mut F) -> i64 {
    let s = att_end(&f.c);
    let log = arm_stop(&f.c, "segment.after_preburn");
    assert!(f.tick().is_err(), "the round crashed");
    crash::set_hook(None);
    assert!(seen(&log, "segment.after_preburn").is_some());
    f.owner = None;
    f.c.control("restart");
    assert_eq!(att_end(&f.c), s, "no reservation committed");
    let n = next_xid(&mut f.c.sql("postgres"));
    assert!(n <= s - 128 - A, "N = {n}, S = {s}");
    // The zero startup gap of the finding: recreate the pre-burn's N if lost asynchronous commits lowered it.
    if n < s - R {
        burn_to(&f.c, s - R);
    }
    s
}

#[test]
fn a_crash_after_the_preburn_recovers_in_one_startup() {
    // CLOCK-SOL-02: before CLOCK round 2 the startup gap was 0 here and R1b's permit-charged baseline write was
    // refused at every startup. Now R1b's writes and the initial sweep are admitted by `N ≤ S − 129`; R5's first
    // gate sees `N ≤ S − 128` and its reservation commits.
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    f.host.advance(60_000);
    f.new_process();
    let log = log_points(&f.c);
    f.startup().unwrap();
    crash::set_hook(None);
    assert!(f.m.healthy());
    assert_eq!(att_end(&f.c), s + SEG, "R5's reservation committed");
    let base = seen(&log, "r1b.after_baseline").unwrap();
    assert!(base <= s - 128);
    assert_eq!(f.m.relay_time().unwrap(), T0 + 60_000);
}

#[test]
fn a_crash_after_the_preburn_then_a_reboot_recovers_in_one_startup() {
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    let w = f.host.wall();
    f.host.reboot([0x45; 16], 2_000, w + 30_000);
    f.new_process();
    f.startup().unwrap();
    assert!(f.m.healthy());
    assert_eq!(att_end(&f.c), s + SEG);
    assert_eq!(f.record().hw.1, [0x45; 16].to_vec());
}

#[test]
fn a_crash_after_the_preburn_with_a_miss_due_counts_it_once_and_recovers() {
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    let missed = f.record().missed;
    f.host.advance(R_RES_MS + 1);
    f.new_process();
    let log = log_points(&f.c);
    f.startup().unwrap();
    crash::set_hook(None);
    assert_eq!(f.record().missed, missed + 1);
    let miss = seen(&log, "r1b.after_miss").unwrap();
    let base = seen(&log, "r1b.after_baseline").unwrap();
    assert_eq!(base - miss, 1, "one XID per admitted write");
    assert!(base <= s - 128);
    assert_eq!(att_end(&f.c), s + SEG);
}

#[test]
fn repeated_startups_crashing_inside_the_startup_writes_stay_inside_the_allowance() {
    // MEMO-SOL-03: crashes at every pre-first-burn write point (the miss, the baseline, the sweep before and after
    // its commit), each followed by the supervisor's restart; every admitted write costs exactly one XID and `N`
    // stays `≤ S − 128`; the last startup recovers.
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    let missed = f.record().missed;
    f.host.advance(R_RES_MS + 1);
    for point in [
        "r1b.after_miss",
        "r1b.after_baseline",
        "sweep.before_commit",
        "sweep.after_commit",
    ] {
        expired_replay(&f.c);
        f.host.advance(1_000);
        f.new_process();
        let log = arm_stop(&f.c, point);
        assert!(f.startup().is_err(), "crashed at {point}");
        crash::set_hook(None);
        let at =
            seen(&log, point).unwrap_or_else(|| panic!("{point} not reached: {:?}", log.borrow()));
        assert!(at <= s - 128, "{point}: N = {at}");
        f.owner = None;
        f.c.control("restart");
        assert_eq!(att_end(&f.c), s, "{point}: no reservation yet");
    }
    expired_replay(&f.c);
    f.new_process();
    let log = log_points(&f.c);
    f.startup().unwrap();
    crash::set_hook(None);
    assert_eq!(f.record().missed, missed + 1, "counted once");
    let base = seen(&log, "r1b.after_baseline").unwrap();
    let swept = seen(&log, "sweep.after_commit").unwrap();
    assert!(swept <= s - 128);
    assert_eq!(swept - base, 1, "the sweep deleted rows: one XID");
    assert_eq!(att_end(&f.c), s + SEG);
}

#[test]
fn an_exhausted_allowance_is_the_operator_state_and_no_tick_or_startup_bypasses_it() {
    // MEMO-SOL-03 (v), MEMO-SOL-05: `N = S − 130` (labelled burn) with a miss due: the miss (→ S − 129) and the
    // baseline (→ S − 128) are admitted, the initial sweep then is not: R1bAllowance. No ordinary tick runs a block
    // or reaches the reservation, and a new startup on the same N and att_end is refused again (XID room, not a
    // counter).
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    expired_replay(&f.c);
    burn_to(&f.c, s - 130);
    let before = f.record();
    f.host.advance(R_RES_MS + 1);
    f.new_process();
    let log = log_points(&f.c);
    assert!(f.startup().is_err());
    crash::set_hook(None);
    assert_eq!(f.m.operator_state(), Some(OperatorState::R1bAllowance));
    assert_eq!(
        OperatorState::R1bAllowance.status(),
        "operator:r1b_xid_allowance"
    );
    // R1b itself succeeded (both writes), the startup did not.
    let after = f.record();
    assert_eq!(after.missed, before.missed + 1);
    assert_ne!(after.hw, before.hw);
    assert_eq!(seen(&log, "r1b.after_baseline"), Some(s - 128));
    assert!(seen(&log, "sweep.before_commit").is_none());
    assert!(!f.m.healthy() && !f.m.gate().is_open());
    let checks = count_blocks();
    for _ in 0..2 {
        assert!(f.tick().is_err());
    }
    assert_eq!(checks.get(), 0, "a tick ran a block after the latch");
    sigrelay_relay_postgres::blocks::set_backend_hook(None);
    assert_eq!(att_end(&f.c), s, "no reservation");
    assert_eq!(next_xid(&mut f.c.sql("postgres")), s - 128);
    f.new_process();
    assert!(
        f.startup().is_err(),
        "a rerun cannot replenish the allowance"
    );
    assert_eq!(f.m.operator_state(), Some(OperatorState::R1bAllowance));
    assert_eq!(f.record().hw, after.hw, "no baseline written");
}

#[test]
fn the_admission_boundary_admits_down_to_s_minus_129_and_refuses_above() {
    // MEMO-SOL-03 (boundaries): at `N = S − 129` with a miss due the miss is admitted (→ S − 128) and the baseline is
    // refused; at `N = S − 131` all three startup writes (miss, baseline, a sweep that deletes rows) are admitted and
    // the startup completes, R5's gate seeing `N = S − 128`.
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    burn_to(&f.c, s - 129);
    let before = f.record();
    f.host.advance(R_RES_MS + 1);
    f.new_process();
    assert!(f.startup().is_err());
    assert_eq!(f.m.operator_state(), Some(OperatorState::R1bAllowance));
    assert_eq!(
        f.record().missed,
        before.missed + 1,
        "the miss was admitted"
    );
    assert_eq!(f.record().hw, before.hw, "the baseline was refused");
    assert_eq!(next_xid(&mut f.c.sql("postgres")), s - 128);

    let mut g = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut g);
    expired_replay(&g.c);
    burn_to(&g.c, s - 131);
    let missed = g.record().missed;
    g.host.advance(R_RES_MS + 1);
    g.new_process();
    let log = log_points(&g.c);
    g.startup().unwrap();
    crash::set_hook(None);
    assert_eq!(g.record().missed, missed + 1);
    assert_eq!(seen(&log, "sweep.after_commit"), Some(s - 128));
    assert_eq!(att_end(&g.c), s + SEG);
    assert!(g.m.healthy());
}

#[test]
fn an_aborted_baseline_update_consumes_its_xid_and_the_next_startup_readmits_on_a_fresh_n() {
    // MEMO-SOL-03 (iii), MEMO-SOL-04: the baseline UPDATE has its XID and then fails before the commit (an
    // in-process failure on a live connection): settled by re-reading (absent), no replay. The next startup
    // observes `N` again and writes.
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    let before = f.record();
    f.host.advance(60_000);
    f.new_process();
    let fired = Rc::new(Cell::new(false));
    let hit = fired.clone();
    crash::set_hook(Some(Box::new(move |p| {
        if p == "r1b.baseline_before_commit" && !hit.get() {
            hit.set(true);
            return Act::Fail;
        }
        Act::Go
    })));
    let n0 = next_xid(&mut f.c.sql("postgres"));
    assert!(f.startup().is_err());
    assert!(fired.get());
    assert!(f.m.reconcile_required());
    assert_eq!(f.record().hw, before.hw, "absent outcome");
    let n1 = next_xid(&mut f.c.sql("postgres"));
    assert_eq!(n1, n0 + 1, "the aborted UPDATE kept its XID");
    let log = log_points(&f.c);
    f.startup().unwrap();
    crash::set_hook(None);
    assert_eq!(seen(&log, "r1b.after_baseline"), Some(n1 + 1));
    assert_eq!(att_end(&f.c), s + SEG);
}

#[test]
fn a_lost_connection_inside_the_baseline_write_fails_startup_without_a_guess() {
    // MEMO-SOL-03 (iii): the maintenance backend is terminated inside the baseline transaction, so the commit fails
    // and the outcome cannot be re-read on that session: startup fails and stays latched; a new process on a new
    // session re-reads the durable record and writes.
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    let before = f.record();
    f.host.advance(60_000);
    f.new_process();
    let sql = superuser(&f.c);
    crash::set_hook(Some(Box::new(move |p| {
        if p == "r1b.baseline_before_commit" {
            sql()
                .batch_execute(
                    "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE usename = 'relay_maintenance'",
                )
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        Act::Go
    })));
    assert!(f.startup().is_err());
    crash::set_hook(None);
    assert!(f.m.reconcile_required());
    assert!(f.tick().is_err());
    assert_eq!(f.record().hw, before.hw);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(att_end(&f.c), s + SEG);
}

#[test]
fn serving_permits_held_before_the_cap_still_leave_the_allowance_after_a_preburn_crash() {
    // MEMO-SOL-02 / MEMO-SOL-03 (i): right before the round's first segment start caps its gap (the segment-start
    // hook, outside the gate), serving admissions take their permits and pause before their first XID (the first at
    // its charge, the others queued on the admission lock). After the pre-burn reached `S − R` they are released,
    // allocate and commit, and then the engine stops before the reservation. `N ≤ S − 128 − A` still holds and the
    // next startup recovers in one call.
    use sigrelay_relay_postgres::custody::{Hook, Stage};
    use std::sync::{mpsc, Arc as A2, Condvar, Mutex};
    const HELD: u32 = 4;
    let mut f = F::new(10_000, T0, DAY);
    let s = att_end(&f.c);
    let gate = A2::new((Mutex::new(false), Condvar::new()));
    let deadline = f.m.relay_time().unwrap() as u64 + 50_000;
    let (charged_tx, charged) = mpsc::channel();
    let (done_tx, done) = mpsc::channel();
    let mut stores = Vec::new();
    for _ in 0..HELD {
        let mut st = f.serving();
        let g = gate.clone();
        let tx = charged_tx.clone();
        let hook: Hook = A2::new(move |stage| {
            if matches!(stage, Stage::Charged { .. }) {
                let _ = tx.send(());
                let (lock, cv) = &*g;
                let mut open = lock.lock().unwrap();
                while !*open {
                    open = cv.wait(open).unwrap();
                }
            }
            false
        });
        st.set_admission_hook(Some(hook));
        stores.push(st);
    }
    let held = Rc::new(RefCell::new(Vec::new()));
    let h = held.clone();
    sigrelay_relay_postgres::maintenance::set_segment_start_hook(
        0,
        Some(Box::new(move || {
            for (k, mut st) in stores.into_iter().enumerate() {
                let tx = done_tx.clone();
                h.borrow_mut().push(std::thread::spawn(move || {
                    let env = super::wire::envelope_with(900 + k as u32, 0, deadline, &[]);
                    let limits = sigrelay_relay_conformance::limits::unmetered();
                    let r = st.execute(Input::Submit(Admission {
                        account: id(3, 0),
                        device: id(4, 0),
                        generation: 2,
                        enrollment: [0; 16],
                        route: id(1, 0),
                        envelope: &env,
                        quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, id(1, 0)),
                    }));
                    tx.send(r.is_ok()).unwrap();
                }));
            }
            // The first admission is at its charge; give the others time to queue with their permits taken.
            charged.recv().unwrap();
            std::thread::sleep(std::time::Duration::from_millis(300));
        })),
    );
    let folder = f.c.folder.to_str().unwrap().to_owned();
    let release = gate.clone();
    let (pre, post) = (Rc::new(Cell::new(0i64)), Rc::new(Cell::new(0i64)));
    let (pr, po) = (pre.clone(), post.clone());
    let sql = superuser(&f.c);
    crash::set_hook(Some(Box::new(move |p| {
        if p == "segment.after_preburn" && po.get() == 0 {
            pr.set(next_xid(&mut sql()));
            let (lock, cv) = &*release;
            *lock.lock().unwrap() = true;
            cv.notify_all();
            for _ in 0..HELD {
                assert!(done.recv().unwrap(), "a held admission failed");
            }
            po.set(next_xid(&mut sql()));
            let o = support::cluster_py_serial(&["stop", &folder, "immediate"]);
            assert!(o.status.success());
        }
        Act::Go
    })));
    assert!(f.tick().is_err());
    crash::set_hook(None);
    sigrelay_relay_postgres::maintenance::set_segment_start_hook(0, None);
    for t in held.borrow_mut().drain(..) {
        t.join().unwrap();
    }
    assert!(pre.get() >= s - R, "the pre-burn reached S − R");
    assert!(
        post.get() >= pre.get() + HELD as i64,
        "the held admissions allocated after the pre-burn"
    );
    f.owner = None;
    f.c.control("restart");
    assert!(next_xid(&mut f.c.sql("postgres")) <= s - 128 - A);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(att_end(&f.c), s + SEG);
}

#[test]
fn the_startup_baseline_is_rewritten_at_every_startup_so_a_second_reboot_keeps_its_credit() {
    // MEMO-SOL-01 (P3 rejected): durable hw = (100, β, 1000, 1000). A same-boot restart at E = 200 after the wall
    // was set back to 1000 writes (200, β, 1000, 1100), even though W ≤ T₀. A crash after R1b, then a reboot to
    // E = 1, W = 1001: T₀ = max(1001, 1100 + max(1, 1)) = 1101. Skipping the write would have given 1001.
    let mut f = F::new(100, 1_000, DAY);
    assert_eq!(f.record().hw, (100, TestHost::BOOT.to_vec(), 1_000, 1_000));
    f.host.advance(100);
    f.host.step_wall(1_000);
    f.new_process();
    let log = arm_stop(&f.c, "r1b.after_baseline");
    assert!(f.startup().is_err());
    crash::set_hook(None);
    assert!(seen(&log, "r1b.after_baseline").is_some());
    f.owner = None;
    f.c.control("restart");
    assert_eq!(f.record().hw, (200, TestHost::BOOT.to_vec(), 1_000, 1_100));
    f.host.reboot([0x46; 16], 1, 1_001);
    f.new_process();
    f.startup().unwrap();
    assert_eq!(f.m.relay_time().unwrap(), 1_101);
}

/// The authoritative round row's `xmin` (the XID that wrote its current version) and its `hw`.
fn authoritative_xmin_hw(c: &mut postgres::Client) -> (i64, (i64, Vec<u8>, i64, i64)) {
    let r = c
        .query_one(
            "WITH r AS (SELECT xmin::text::int8 AS x, * FROM relay_maint.round_a UNION ALL \
             SELECT xmin::text::int8, * FROM relay_maint.round_b) \
             SELECT x, hw_e_ms, hw_boot, hw_w_ms, hw_t_ms FROM r ORDER BY gen DESC LIMIT 1",
            &[],
        )
        .unwrap();
    (r.get(0), (r.get(1), r.get(2), r.get(3), r.get(4)))
}

#[test]
fn a_committed_baseline_with_a_lost_acknowledgement_is_confirmed_by_the_reread_and_installed() {
    // CLOCK-SOL-R2-01: the baseline transaction commits but its caller sees an error (labelled seam). The re-read
    // finds the written stamp, so R1b continues: the post-bound passes and the stamp is installed. Exactly one UPDATE
    // transaction ran: `N` advanced by one, and the row's version was written by that one XID (no replay).
    use sigrelay_relay_postgres::maintenance::{baseline_ack_fault_armed, fail_next_baseline_ack};
    let mut f = F::new(10_000, T0, DAY);
    f.host.advance(600_000);
    f.new_process();
    let sql = superuser(&f.c);
    let at = Rc::new(RefCell::new(Vec::new()));
    let a = at.clone();
    crash::set_hook(Some(Box::new(move |p| {
        if p == "startup.after_r1a" || p == "r1b.after_baseline" {
            let mut c = sql();
            let n = next_xid(&mut c);
            a.borrow_mut().push((p, n, authoritative_xmin_hw(&mut c)));
        }
        Act::Go
    })));
    fail_next_baseline_ack(0);
    let r = f.startup();
    crash::set_hook(None);
    r.unwrap();
    assert!(!baseline_ack_fault_armed(), "the seam presented its error");
    let at = at.borrow().clone();
    let (_, n0, _) = at[0].clone();
    let (p1, n1, (xmin, hw)) = at[1].clone();
    assert_eq!(p1, "r1b.after_baseline");
    assert_eq!(n1, n0 + 1, "one XID: one UPDATE transaction, no replay");
    assert_eq!(
        xmin,
        n0 % (1 << 32),
        "the row version is that one transaction's"
    );
    assert_eq!(
        hw,
        (610_000, TestHost::BOOT.to_vec(), T0 + 600_000, T0 + 600_000)
    );
    assert_eq!(f.m.relay_time().unwrap(), T0 + 600_000, "installed");
    assert!(f.m.healthy());
}

#[test]
fn a_committed_baseline_whose_post_bound_fails_is_never_installed() {
    // CLOCK-SOL-R2-01 with the post-bound: at the admission boundary (`N = S − 129`) the baseline commits, the seam
    // adds one more XID on the session and presents an error. The re-read confirms the durable stamp, but the
    // post-observation sees `N = S − 127 > S − 128`: the fixed unsupported-consumer alarm, nothing installed, no
    // allowance state, and the startup stays latched.
    use sigrelay_relay_postgres::maintenance::{baseline_ack_fault_armed, fail_next_baseline_ack};
    let mut f = F::new(10_000, T0, DAY);
    let s = crash_after_the_preburn(&mut f);
    burn_to(&f.c, s - 129);
    let before = f.record();
    f.host.advance(60_000);
    f.new_process();
    let log = log_points(&f.c);
    fail_next_baseline_ack(1);
    assert!(f.startup().is_err());
    crash::set_hook(None);
    assert!(!baseline_ack_fault_armed(), "the seam presented its error");
    assert_eq!(f.m.failed_step(), Some("startup:xid_overshoot"));
    assert_eq!(f.m.operator_state(), None, "an overshoot is not exhaustion");
    assert!(f.m.reconcile_required());
    assert!(f.m.relay_time().is_err(), "nothing installed");
    assert!(seen(&log, "r1b.after_baseline").is_none());
    let (xmin, hw) = authoritative_xmin_hw(&mut f.c.sql("postgres"));
    assert_ne!(hw, before.hw, "the write is durable");
    assert_eq!(xmin, (s - 129) % (1 << 32));
    assert_eq!(next_xid(&mut f.c.sql("postgres")), s - 127);
}

#[path = "relay_clock_fix_e.rs"]
mod fix_e;
