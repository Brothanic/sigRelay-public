//! META042 C7b: a reusable twin pair (catalog design 5.2) for the oracle's sensitivity self-tests
//! (`tests/oracle_defects.rs`) and C8's twin-crash matrix (README "C7b API").
//!
//! One verified bootstrapped template is cloned into twins A and B. Both run identical maintenance builds through the
//! real adapter with one shared test host (relay time moves one window per round), the production cadence
//! configuration of the C5b twin run, and identical injected defects ([`sigrelay_relay_postgres::defect`]). Only B
//! receives traffic: provisioning, admissions (three-part envelopes), aborted admissions and canaries, all between
//! ticks. Samples go through [`twin::Run`] and `tests/oracle/binding.py`. [`Pair::crash_both`] kills both twins at one
//! named point with `-m immediate`, keeps their pre-restart WAL captures, restarts them through `cluster.py restart`
//! and starts new maintenance processes; it returns the crash claim for later samples.
#![allow(
    dead_code,
    reason = "each test binary uses a different part of the shared twin support"
)]
use super::scanner;
use super::support::Cluster;
use super::twin::{self, Canary, J};
use sigrelay_relay_conformance::{reference::*, suite};
use sigrelay_relay_interface::{storage::*, *};
use sigrelay_relay_postgres::{
    crash,
    custody::Config,
    maintenance::{Maintenance, TestHost},
    Device, Direction, Store,
};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

/// The window, the labelled 20-minute test class and the start time of the C5b twin run.
pub const W: u64 = 600_000;
pub const CLASS_MS: i64 = 1_200_000;
pub const T0: u64 = 1_000 * W;
pub const DAY: i64 = 86_400_000;
/// B's directions: (route, queue, device) and retention. LIVE is the positive control, EXPIRE the expiry canaries'
/// class, LOAD the traffic and abort canaries' class; ABORT_ONLY receives nothing but one aborted admission.
pub const LIVE: ([u8; 32], [u8; 32], [u8; 32]) = ([71; 32], [72; 32], [73; 32]);
pub const EXPIRE: ([u8; 32], [u8; 32], [u8; 32]) = ([74; 32], [75; 32], [76; 32]);
pub const LOAD: ([u8; 32], [u8; 32], [u8; 32]) = ([77; 32], [78; 32], [79; 32]);
pub const ABORT_ONLY: ([u8; 32], [u8; 32], [u8; 32]) = ([81; 32], [82; 32], [83; 32]);
pub const LIVE_MS: i64 = 30 * DAY;
pub const LOAD_MS: i64 = DAY;
pub const ABORT_ONLY_MS: i64 = 3 * DAY;

/// The production-cadence configuration of the C5b twin run: every tick is a round, the product menu plus the test
/// class.
pub fn config() -> Config {
    let mut menu = sigrelay_relay_postgres::pool::MENU.to_vec();
    menu.push(CLASS_MS);
    Config {
        menu,
        round_ms: 0,
        ..Default::default()
    }
}

/// The positions a twin's blocks ran at: (index, target, c_b) per block, in order.
pub fn trace(m: &Maintenance) -> Vec<(u64, u64, u64)> {
    m.block_timings()
        .iter()
        .map(|t| (t.index, t.target, t.c_b))
        .collect()
}

/// A defect run's stated check for the binding: every `fail` check must fail, every `ok` check pass, and every
/// `differences` pattern (a regular expression over `name|path|block`) must match a difference.
pub fn expect(fail: &[&str], ok: &[&str], differences: &[&str]) -> J {
    let list = |v: &[&str]| J::A(v.iter().map(|s| J::s(*s)).collect());
    J::o(vec![
        ("fail", list(fail)),
        ("ok", list(ok)),
        ("differences", list(differences)),
    ])
}

/// C8: [`Pair::recovery_watch`]: called with the twin and its new maintenance; returns the hook for that startup.
pub type RecoveryWatch = Box<dyn FnMut(&'static str, &Maintenance) -> crash::Hook>;
/// C8: [`Pair::step_watch`]: called with a crash step's index and both twins after their restart.
pub type StepWatch = Box<dyn FnMut(usize, &Cluster, &Cluster)>;

pub struct Pair {
    pub a: Cluster,
    pub b: Cluster,
    pub ma: Maintenance,
    pub mb: Maintenance,
    pub sa: Store,
    pub sb: Store,
    pub host: Arc<TestHost>,
    /// Relay time of the model (both twins' relay time equals it at every cut).
    pub now: u64,
    /// Rounds run so far (0 = after startup).
    pub round: u64,
    pub run: twin::Run,
    n: u8,
    /// Record WAL attribution marks (crash pairs; see [`Pair::attribution`]).
    attribution: bool,
    /// Each twin's attribution marks since the previous crash generation.
    pending: [Vec<twin::MarkRec>; 2],
    /// B's transactions outside the serving gate since the last tick (SOL-09).
    b_xids: u64,
    /// C8 (twin-crash matrix): an observer of the completing recovery of [`Pair::crash_chain`], the post-crash startup
    /// after its last step. Called with the twin ("a" or "b") and its new maintenance before that startup; the hook it
    /// returns runs at every crash point of the startup and is cleared after it. Unset: no hook, as before.
    pub recovery_watch: Option<RecoveryWatch>,
    /// C8 (C8D2-ASTRA-03): called after each crash step of [`Pair::crash_chain`] once both engines restarted and
    /// redid their WAL (before the next step's recovery), with the step's index and both twins. Unset: nothing.
    pub step_watch: Option<StepWatch>,
    /// C8 (C8D2-ASTRA-04): relay time the shared host advances after the last crash, before the completing recovery
    /// (a miss deadline passing during the crash). 0: none.
    pub recovery_advance: u64,
    /// C8 (C8D2-ASTRA-08): each mid-burn crash's `[initial, observed, target]` NextXID, per twin in crash order.
    pub burn_cuts: Vec<[i64; 3]>,
    /// C8: quiesce the crash at this named point only (`twin::arm_crash_nth`'s `quiesce`): every WAL record inserted
    /// before that cut is made durable on both twins before the immediate stop. Other steps of a chain keep the
    /// ordinary immediate stop (C8T-ASTRA-14).
    pub quiesce_point: Option<&'static str>,
}

fn connect(c: &Cluster) -> Store {
    Store::connect(&c.socket, c.port, "postgres", "relay_maintenance")
        .unwrap_or_else(|_| panic!("twin connect failed"))
}

impl Pair {
    /// Two clones of the verified template and the raw L bootstrap facts (twin A, before any maintenance). Nothing
    /// runs yet: callers may change both twins' settings or the active defects before [`Pair::startup`].
    pub fn new(name: &str) -> Pair {
        let a = Cluster::initialized();
        let b = Cluster::initialized();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let root =
            std::path::PathBuf::from(std::env::var("SIGRELAY_TWIN_OUT").unwrap_or_else(|_| {
                concat!(env!("CARGO_TARGET_TMPDIR"), "/meta042-twin").to_owned()
            }))
            .join(format!("{name}-{stamp}"));
        let mut run = twin::Run::new(root);
        run.bootstrap_facts(&a);
        let host = TestHost::new(1_000, T0 as i64);
        let (ma, mb) = (Self::maintenance(&host), Self::maintenance(&host));
        let (sa, sb) = (connect(&a), connect(&b));
        Pair {
            a,
            b,
            ma,
            mb,
            sa,
            sb,
            host,
            now: T0,
            round: 0,
            run,
            n: 0,
            attribution: false,
            pending: [Vec::new(), Vec::new()],
            b_xids: 0,
            recovery_watch: None,
            step_watch: None,
            recovery_advance: 0,
            burn_cuts: Vec::new(),
            quiesce_point: None,
        }
    }

    fn maintenance(host: &Arc<TestHost>) -> Maintenance {
        let mut m = Maintenance::with_config(config());
        m.set_test_host(host.clone());
        m
    }

    /// New maintenance sessions to both engines (after an engine restart, before any startup).
    pub fn reconnect(&mut self) {
        self.sa = connect(&self.a);
        self.sb = connect(&self.b);
    }

    /// New maintenance processes on both twins (R0–R5 of a fresh process, engines unchanged); both must start.
    pub fn restart_processes(&mut self) {
        self.ma = Self::maintenance(&self.host);
        self.mb = Self::maintenance(&self.host);
        self.reconnect();
        // ASTRA-03: through the mark hook (the startup's blocks are attributed when attribution is on).
        let ra = self.on_twin("a", None, |m, s| m.startup(s));
        let rb = self.on_twin("b", None, |m, s| m.startup(s));
        assert!(
            ra.is_ok() && rb.is_ok(),
            "twin startup failed: {ra:?} {rb:?}"
        );
        // ASTRA-04: the new processes' startup opened a fresh gap.
        self.b_xids = 0;
    }

    /// A superuser statement on both twins (identical injected actions between ticks).
    pub fn both(&self, statement: &str) {
        for c in [&self.a, &self.b] {
            c.sql("postgres").batch_execute(statement).unwrap();
        }
    }

    /// Startup on both (R0–R5 of a fresh process), then B's directions and devices (A receives no traffic).
    pub fn startup(&mut self) {
        let ra = self.on_twin("a", None, |m, s| m.startup(s));
        let rb = self.on_twin("b", None, |m, s| m.startup(s));
        assert!(
            ra.is_ok() && rb.is_ok(),
            "twin startup failed: {ra:?} {rb:?}"
        );
        assert_eq!(
            trace(&self.ma),
            trace(&self.mb),
            "startup positions diverged"
        );
        let direction =
            |(route, queue, _): ([u8; 32], [u8; 32], [u8; 32]), retention: i64| Direction {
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
        self.sb.use_fixed_fixture_enrollment();
        self.sb
            .provision_all(&[
                (&direction(LIVE, LIVE_MS), &device(LIVE.2)),
                (&direction(EXPIRE, CLASS_MS), &device(EXPIRE.2)),
                (&direction(LOAD, LOAD_MS), &device(LOAD.2)),
                (&direction(ABORT_ONLY, ABORT_ONLY_MS), &device(ABORT_ONLY.2)),
            ])
            .unwrap_or_else(|_| panic!("twin provisioning failed"));
    }

    /// A gated serving session on B, on B's production relay time.
    pub fn serving(&self) -> Store {
        self.mb
            .connect(&self.b.socket, self.b.port, "postgres", "relay_serving")
            .unwrap_or_else(|_| panic!("twin serving attach failed"))
    }

    /// `count` admissions on `route` in B (each a three-part envelope carrying `marker`, or random bytes); returns
    /// how many were accepted.
    pub fn admit(&mut self, route: [u8; 32], count: usize, marker: Option<&[u8]>) -> usize {
        let mut s = self.serving();
        let mut ok = 0;
        for _ in 0..count {
            self.n = self.n.wrapping_add(1);
            let token = marker.map_or_else(|| scanner::random(16), <[u8]>::to_vec);
            if admission(&mut s, route, 1 + self.n % 200, &token, self.now + W).is_ok() {
                ok += 1;
            }
        }
        ok
    }

    /// Require the entire LOAD batch before the upcoming tick or crash.
    pub fn admit_load(&mut self, count: usize) {
        let accepted = self.admit(LOAD.0, count, None);
        assert_eq!(
            accepted,
            count,
            "LOAD before round {}: accepted {accepted}/{count}",
            self.round + 1
        );
    }

    /// B's canaries at round `k` (the C5b set): a live admission (30-day class, positive control), an expiry
    /// admission (the 20-minute class) and an aborted admission's dead row in the 1-day class's ACTIVE slot.
    pub fn inject(&mut self, k: u64) {
        let t = self.now as i64;
        for (group, kind, route, retention) in [
            ("live", "admission", LIVE.0, LIVE_MS),
            ("expired", "expiry", EXPIRE.0, CLASS_MS),
        ] {
            let marker = scanner::random(24);
            assert_eq!(
                self.admit(route, 1, Some(&marker)),
                1,
                "twin canary admission failed"
            );
            let at = if kind == "expiry" {
                ((t + retention) / W as i64 + 1) * W as i64
            } else {
                t
            };
            self.run.canaries.push(Canary {
                label: format!("{group}-{k}"),
                group,
                marker,
                kind,
                at,
                residual: sigrelay_relay_postgres::round::clock::R_RES_MS,
            });
        }
        self.abort(LOAD_MS, &format!("aborted-{k}"));
    }

    /// An aborted admission's row (a dead tuple carrying a new canary) in B's ACTIVE slot of `retention` now.
    pub fn abort(&mut self, retention: i64, label: &str) {
        let t = self.now as i64;
        let slot = self
            .mb
            .active_slot(retention, t)
            .unwrap_or_else(|| panic!("no ACTIVE slot for the abort canary"));
        let marker = scanner::random(24);
        let mut chunk = scanner::random(64);
        chunk.extend_from_slice(&marker);
        chunk.extend(scanner::random(64));
        let mut sql = self.b.sql("postgres");
        sql.batch_execute("BEGIN").unwrap();
        sql.execute(
            &format!("INSERT INTO relay.custody_s{slot} VALUES (9000000, 0, 0, 0, 0, 1, $1::bytea, $2::bytea)"),
            &[&&LOAD.1[..], &chunk],
        )
        .unwrap();
        sql.batch_execute("ROLLBACK").unwrap();
        self.b_xids += 1;
        self.run.canaries.push(Canary {
            label: label.to_owned(),
            group: "aborted",
            marker,
            kind: "abort",
            at: t,
            residual: sigrelay_relay_postgres::round::clock::R_RES_MS,
        });
    }

    /// Advance relay time one window (`E` and `W` together on the shared host).
    pub fn advance(&mut self) {
        self.now += W;
        self.host.advance(W as i64);
        self.round += 1;
    }

    /// Run `op` on twin `twin` ("a" or "b"); with attribution on, the WAL attribution marks it passes are recorded
    /// (SOL-03) into that twin's pending marks of the next crash generation. `stopped` is the armed crash's flag: a
    /// mark that cannot be taken after the crash hook stopped the engine is expected; on a live engine it fails.
    fn on_twin<R>(
        &mut self,
        twin: &str,
        stopped: Option<Rc<Cell<bool>>>,
        op: impl FnOnce(&mut Maintenance, &mut Store) -> R,
    ) -> R {
        let i = usize::from(twin == "b");
        let e = twin::Endpoint::of(if i == 0 { &self.a } else { &self.b });
        let log = self.attribution.then(|| twin::arm_marks(e, stopped));
        let r = if i == 0 {
            op(&mut self.ma, &mut self.sa)
        } else {
            op(&mut self.mb, &mut self.sb)
        };
        if let Some(log) = log {
            sigrelay_relay_postgres::crash::set_mark_hook(None);
            self.pending[i].extend(log.borrow_mut().drain(..));
        }
        r
    }

    /// C7b/C8: record WAL attribution marks in every later operation (enable before the rounds a crash's REDO may
    /// reach back to; crash cases enable it at the start).
    pub fn attribution(&mut self, on: bool) {
        self.attribution = on;
    }

    /// One round on both twins; outcomes must agree and positions must stay identical. Returns whether it succeeded.
    pub fn tick(&mut self) -> bool {
        self.advance();
        let ra = self.on_twin("a", None, |m, s| m.tick(s));
        let rb = self.on_twin("b", None, |m, s| m.tick(s));
        self.b_xids = 0;
        assert_eq!(
            ra.is_ok(),
            rb.is_ok(),
            "the twins' rounds diverged at round {}: {ra:?} {rb:?} steps {:?} {:?}",
            self.round,
            self.ma.failed_step(),
            self.mb.failed_step()
        );
        let (ta, tb) = (trace(&self.ma), trace(&self.mb));
        if ta != tb {
            let first = ta.iter().zip(tb.iter()).position(|(x, y)| x != y);
            panic!(
                "positions diverged at round {}: first {:?} a={:?} b={:?} ok={}/{} steps {:?}/{:?}",
                self.round,
                first,
                first.and_then(|i| ta.get(i)),
                first.and_then(|i| tb.get(i)),
                ra.is_ok(),
                rb.is_ok(),
                self.ma.failed_step(),
                self.mb.failed_step()
            );
        }
        ra.is_ok()
    }

    /// One round on both twins whose outcomes may differ (a defect that breaks determinism). Returns both outcomes.
    pub fn tick_tolerant(&mut self) -> (bool, bool) {
        self.advance();
        let ra = self.on_twin("a", None, |m, s| m.tick(s));
        let rb = self.on_twin("b", None, |m, s| m.tick(s));
        self.b_xids = 0;
        println!(
            "u6_event twin_pair_round round={} a={} b={} steps={:?}/{:?}",
            self.round,
            ra.is_ok(),
            rb.is_ok(),
            self.ma.failed_step(),
            self.mb.failed_step()
        );
        (ra.is_ok(), rb.is_ok())
    }

    /// Rounds until (and including) round `k` under an injected defect: both twins' outcomes and positions must agree,
    /// but a round may fail closed (the production mechanism refusing the defect's state is not the oracle's verdict).
    /// Each failed round's first failing step (a fixed label) is printed and returned.
    pub fn rounds_any(&mut self, k: u64, load: usize) -> Vec<(u64, Option<&'static str>)> {
        let mut failed = Vec::new();
        while self.round < k {
            self.admit(LOAD.0, load, None);
            if !self.tick() {
                println!(
                    "u6_event twin_pair_failed_round round={} step={:?}",
                    self.round,
                    self.ma.failed_step()
                );
                failed.push((self.round, self.ma.failed_step()));
            }
        }
        failed
    }

    /// Rounds until (and including) round `k`, each required to succeed, with `load` random admissions into the
    /// LOAD class before each tick.
    pub fn rounds_to(&mut self, k: u64, load: usize) {
        while self.round < k {
            self.admit_load(load);
            let r = self.round + 1;
            assert!(self.tick(), "round {r} failed: {:?}", self.ma.failed_step());
        }
    }

    /// A sample now (after this round's final transaction). Without `expect` it must pass; with it, the stated checks
    /// must fail as stated. Further manifest fields (`plants`, `plants_init`) go in `extra`; a crashed pair's claim is
    /// added by the run. B's nextXid may lead A's by the permits used in the current gap (read after B's checkpoint)
    /// plus B's harness transactions outside the gate since the tick (SOL-09).
    pub fn sample(&mut self, label: &str, expect: Option<J>, mut extra: Vec<(&str, J)>) {
        if let Some(e) = expect {
            extra.push(("expect", e));
        }
        let (gate, harness) = (self.mb.gate().clone(), self.b_xids);
        let gap =
            move |checkpoint: &mut dyn FnMut()| twin::observed_gap(&gate, harness, checkpoint);
        let ok = self
            .run
            .sample_with(label, self.now as i64, &self.a, &self.b, &gap, false, extra);
        assert!(
            ok,
            "twin sample {label}: the oracle did not behave as stated"
        );
    }

    /// Count one transaction B ran outside the serving gate (a harness action such as an aborted admission).
    pub fn b_transaction(&mut self) {
        self.b_xids += 1;
    }

    /// Retire-all: every window ends (a 31-day suspend), one round on both, then the full-equality sample (exact
    /// nextXid; a crashed pair's claim included).
    pub fn retire_all(&mut self, expect: Option<J>) {
        let step = 31 * DAY as u64 + W;
        self.now += step;
        self.host.advance(step as i64);
        self.round += 1;
        let ra = self.on_twin("a", None, |m, s| m.tick(s));
        let rb = self.on_twin("b", None, |m, s| m.tick(s));
        assert!(ra.is_ok() && rb.is_ok(), "retire-all rounds failed");
        let mut extra = Vec::new();
        if let Some(e) = expect {
            extra.push(("expect", e));
        }
        let ok = self.run.sample_with(
            "retire-all",
            self.now as i64,
            &self.a,
            &self.b,
            &|checkpoint: &mut dyn FnMut()| {
                checkpoint();
                None
            },
            true,
            extra,
        );
        assert!(
            ok,
            "twin retire-all sample: the oracle did not behave as stated"
        );
    }

    /// C8: the completing recovery's startup on twin `twin`, under [`Pair::recovery_watch`] when it is set.
    fn recover_one(&mut self, twin: &'static str) -> Result<(), Error> {
        let mut watch = self.recovery_watch.take();
        if let Some(w) = watch.as_mut() {
            let hook = w(twin, if twin == "a" { &self.ma } else { &self.mb });
            crash::set_hook(Some(hook));
        }
        let r = self.on_twin(twin, None, |m, s| m.startup(s));
        crash::set_hook(None);
        self.recovery_watch = watch;
        r
    }

    /// C7b/C8: crash both twins at `point` during the next round ([`CrashOp::Tick`]).
    pub fn crash_both(&mut self, point: &'static str) {
        self.crash_both_with(point, CrashOp::Tick);
    }

    /// C7b/C8: one crash at `point` during `op`, then a recovery that must complete ([`Pair::crash_chain`]).
    pub fn crash_both_with(&mut self, point: &'static str, op: CrashOp) {
        self.crash_chain(&[(point, op)]);
    }

    /// C7b/C8 (SOL-04, ASTRA-02): a chain of crashes of both twins. The first step crashes at its point during its
    /// operation ([`CrashOp::Tick`], [`CrashOp::TickInPlace`] or [`CrashOp::Startup`]); every later step must be
    /// [`CrashOp::Recovery`]: after `cluster.py restart` (R0, R3/R4), new maintenance processes start with that step's
    /// point **armed before the recovery runs**, so the recovery itself is interrupted (design 5.3: second crash
    /// during R2). Each crash keeps both pre-restart WAL captures, bound to this pair, the endpoints, the point, its
    /// generation, the cut and the attribution marks, and adds a generation to the run's crash claim before the next
    /// step. After the last step the recovery must complete on both twins; every later sample carries every
    /// generation.
    pub fn crash_chain(&mut self, steps: &[(&'static str, CrashOp)]) {
        assert!(!steps.is_empty(), "an empty crash chain");
        for (k, (point, op)) in steps.iter().copied().enumerate() {
            assert_eq!(
                k > 0,
                op == CrashOp::Recovery,
                "only the steps after the first are recoveries"
            );
            if op == CrashOp::Tick {
                self.advance();
            }
            let generation = self.run.generations.len() + 1;
            let cut = self.now as i64;
            let label = format!("crash{generation}-{point}");
            let mut captures = Vec::new();
            let mut logs = Vec::new();
            for twin in ["a", "b"] {
                // C8 (C8D2-ASTRA-04): `tv.before_truncation` / `tv.after_truncation` hold the next Tv (they are not
                // crash points).
                // `burn.mid_preburn` / `burn.mid_gate` / `burn.mid_segment` stop the engine inside a burn
                // (C8D2-ASTRA-04).
                let held_tv = point.strip_prefix("tv.").map(|at| at == "after_truncation");
                let mid_burn = match point {
                    "burn.mid_preburn" => Some(("segment.before_preburn", "preburn")),
                    "burn.mid_gate" => Some(("reserve.after_commit", "gate")),
                    "burn.mid_segment" => Some(("mutable.devices.phase5", "segment")),
                    _ => None,
                };
                let c = if twin == "a" { &self.a } else { &self.b };
                let (armed, helper) = match (held_tv, mid_burn) {
                    (Some(after), _) => {
                        let (armed, helper) = twin::arm_tv_crash(c, after);
                        (armed, Some(Helper::Plain(helper)))
                    }
                    (None, Some((start, burn))) => {
                        let (armed, helper) = twin::arm_burn_crash(c, start, burn);
                        (armed, Some(Helper::Burn(helper)))
                    }
                    // C8 (C8D2-ASTRA-04): `CrashOp::Between` stops the engine now; `epilogue.second_vacuum` holds the
                    // failure epilogue's second catalog VACUUM; `point#n` arms the nth pass of `point`.
                    (None, None) if op == CrashOp::Between => (twin::crash_now(c), None),
                    (None, None) if point == "epilogue.second_vacuum" => {
                        let (armed, helper) = twin::arm_epilogue_crash(c);
                        (armed, Some(Helper::Plain(helper)))
                    }
                    (None, None) => {
                        let (base, nth) = point
                            .split_once('#')
                            .map_or((point, 1), |(base, nth)| (base, nth.parse().unwrap()));
                        (
                            twin::arm_crash_nth(
                                c,
                                base,
                                nth,
                                self.quiesce_point == Some(base),
                                Box::new(|_| ()),
                            ),
                            None,
                        )
                    }
                };
                let host = self.host.clone();
                let r = self.on_twin(twin, Some(armed.fired.clone()), |m, s| match op {
                    CrashOp::Tick | CrashOp::TickInPlace => m.tick(s),
                    CrashOp::Between => Err(Error::Rejected),
                    CrashOp::Startup | CrashOp::Recovery => {
                        *m = Self::maintenance(&host);
                        m.startup(s)
                    }
                });
                crash::set_hook(None);
                if let Some(helper) = helper {
                    sigrelay_relay_postgres::custody::set_tv_hook(None);
                    crash::set_hook(None);
                    let end = match helper {
                        Helper::Plain(h) => h.join().expect("the crash helper panicked"),
                        Helper::Burn(h) => {
                            h.join()
                                .expect("the crash helper panicked")
                                .map(|(end, cut)| {
                                    self.burn_cuts.push(cut);
                                    end
                                })
                        }
                    };
                    match end {
                        Ok(end) => armed.min_end.set(end),
                        Err(why) => panic!("held crash at {point} ({twin}): {why}"),
                    }
                }
                assert!(
                    armed.fired.get(),
                    "crash point {point} not reached ({twin})"
                );
                assert!(r.is_err(), "the crashed operation succeeded ({twin})");
                logs.push(trace(if twin == "a" { &self.ma } else { &self.mb }));
                let marks = std::mem::take(&mut self.pending[usize::from(twin == "b")]);
                let c = if twin == "a" { &self.a } else { &self.b };
                captures.push(
                    self.run
                        .capture(&label, c, twin, &armed, point, generation, cut, &marks),
                );
                self.pending[usize::from(twin == "b")] = marks;
            }
            assert_eq!(logs[0], logs[1], "positions diverged before the crash");
            let marks = [
                std::mem::take(&mut self.pending[0]),
                std::mem::take(&mut self.pending[1]),
            ];
            self.run.record_crash(twin::Generation {
                point: point.to_owned(),
                cut,
                captures: [captures[0].clone(), captures[1].clone()],
                endpoints: [
                    self.a.folder.display().to_string(),
                    self.b.folder.display().to_string(),
                ],
                marks,
            });
            for c in [&self.a, &self.b] {
                c.control("restart");
            }
            // ASTRA-01: each capture's end is PostgreSQL's recovery end (checked on the restarted twin).
            self.run.verify_recovery(&captures[0], &self.a, "a");
            self.run.verify_recovery(&captures[1], &self.b, "b");
            self.reconnect();
            if let Some(w) = self.step_watch.as_mut() {
                w(k, &self.a, &self.b);
            }
        }
        if self.recovery_advance > 0 {
            self.now += self.recovery_advance;
            self.host.advance(self.recovery_advance as i64);
        }
        self.ma = Self::maintenance(&self.host);
        self.mb = Self::maintenance(&self.host);
        self.reconnect();
        let ra = self.recover_one("a");
        let rb = self.recover_one("b");
        assert!(ra.is_ok() && rb.is_ok(), "recovery failed: {ra:?} {rb:?}");
        assert_eq!(
            trace(&self.ma),
            trace(&self.mb),
            "recovery positions diverged"
        );
        // ASTRA-04: the recovery opened a fresh gap; harness transactions from before the crash are not in it.
        self.b_xids = 0;
    }
}

/// C8: the helper thread of a held crash (`twin::arm_tv_crash`, `arm_epilogue_crash`, `arm_burn_crash`).
enum Helper {
    Plain(std::thread::JoinHandle<Result<i64, &'static str>>),
    Burn(twin::BurnHelper),
}

/// What a crash interrupts (C8: startup and repeated-crash cases).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrashOp {
    /// The next round: relay time advances one window, then a tick.
    Tick,
    /// A tick at the current relay time (a retried attempt).
    TickInPlace,
    /// A fresh maintenance process's startup (R0–R5) on running engines.
    Startup,
    /// The recovery after the previous step's crash (chain steps after the first): the engines were restarted, and
    /// a new maintenance process's startup runs with this step's point armed (ASTRA-02).
    Recovery,
    /// C8 (C8D2-ASTRA-04): no maintenance operation; both engines stop now, between operations (an admission in flight
    /// on B, for example).
    Between,
}

/// One admission through a gated store: a three-part envelope (the residual run's shape) whose cipher carries
/// `token` repeatedly.
pub fn admission(
    store: &mut Store,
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
            .unwrap_or_else(|_| panic!("twin admission encoding failed")),
    );
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let device = [LIVE, EXPIRE, LOAD]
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
    if result[0][24..26] != 0x9201u16.to_be_bytes() {
        return Err(Error::Rejected);
    }
    Ok(())
}
