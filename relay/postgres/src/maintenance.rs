//! Fail-closed orphan/statistics checks and the maintenance tick; from META042 C4b the pool's blocks with the
//! catalog VACUUM epilogue, tripwire and re-anchor (`rounds`); from C5a the round attempt in the full work-list
//! order (`attempt`) over the durable round record (`record`), under the round deadline (accepted 2.1), which
//! replaces `serving_deadline` and the FULL rewrite timers.
use super::*;
use blocks::BackendPolicy;
use std::time::{Duration, Instant};
mod attempt;
pub(crate) mod host;
mod record;
mod retries;
mod rounds;
mod xids;
#[cfg(feature = "test-hooks")]
pub use attempt::{FaultPoint, Inject, OnFault, RecordView};
#[cfg(feature = "test-hooks")]
pub use host::{RelayTime, TestHost};
#[cfg(feature = "test-hooks")]
pub use record::{baseline_ack_fault_armed, fail_next_baseline_ack};
pub use rounds::PoolStats;
#[cfg(feature = "test-hooks")]
pub use xids::{burn_on, preburn_on, set_burn_hook, set_segment_start_hook, BlockTiming, BurnHook};
pub const CEILING: u64 = 128 * 1024 * 1024;
/// Design 3.5/3.8 (C6, decision C6-D2): consecutive blocks refused for a background-worker offence before the
/// persistent background-worker refusal becomes the operator state. Any block that passes the check resets it.
pub const WORKER_REFUSALS: u32 = 3;

/// The operator states of design 3.8 that the relay process itself detects (the R4 refusal is the supervisor's,
/// `cluster.py restart`). A fixed status: no SQL, parameters, identifiers or paths. Maintenance runs no block and
/// serving stays closed until an operator acts and a new `startup` succeeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorState {
    /// An R1 inventory failure: settings, roles, inventory, closed schema, record or map validation, pair
    /// authority, layout invariant L at startup, a non-head FREE slot that is not canonical, or persistent orphans.
    Inventory,
    /// Layout invariant L broke in service (the online tripwire, or a per-round raw mismatch after one re-read).
    LayoutL,
    /// The XID-span refusal (accepted 2.5).
    XidSpan,
    /// The XID-age refusal (3.5).
    XidAge,
    /// The persistent background-worker refusal (3.5): `WORKER_REFUSALS` consecutive worker refusals.
    Worker,
    /// META042 CLOCK (decision CLOCK-D2): the host cannot provide a suspend-counting `E` and a boot identity (an
    /// unsupported platform, or a failed host clock reading). No round, relay time or serving permit.
    HostClock,
    /// META042 CLOCK (decision CLOCK-D4 P4): the startup XID allowance is exhausted. A pre-first-burn startup write
    /// (R1b's miss or baseline write, the initial startup sweep) is due but the observed `N` is past
    /// `att_end − 129`. A rerun of startup cannot replenish it (XID room, not a counter).
    R1bAllowance,
    /// CAPMOVE-D2 and round 3: at startup a non-FREE slot's live rows carry more charges than the admission bound, or a
    /// non-FREE slot or the FREE head queued for Td (C8TWIN-D2: every startup's) has an allocation above `S_max − R`
    /// (state admitted under an earlier rule, interrupted, or seeded). Maintenance is not provably within `S_max` for
    /// it; it also raises the fixed capacity alarm.
    Capacity,
}
impl OperatorState {
    /// The fixed status label (logs and diagnostics).
    pub fn status(self) -> &'static str {
        match self {
            OperatorState::Inventory => "operator:r1_inventory",
            OperatorState::LayoutL => "operator:layout_l",
            OperatorState::XidSpan => "operator:xid_span",
            OperatorState::XidAge => "operator:xid_age",
            OperatorState::Worker => "operator:background_worker",
            OperatorState::HostClock => "operator:host_clock",
            OperatorState::R1bAllowance => "operator:r1b_xid_allowance",
            OperatorState::Capacity => "operator:capacity",
        }
    }
    pub(crate) fn from_fault(f: crate::round::Fault) -> Self {
        use crate::round::Fault;
        match f {
            Fault::XidSpan => OperatorState::XidSpan,
            Fault::XidAge => OperatorState::XidAge,
            _ => OperatorState::Inventory,
        }
    }
}
/// Catalog design 3.5, active from META042 C4a: `autovacuum = off` and
/// `max_logical_replication_workers = 0` are asserted on every connect, so no
/// autovacuum or logical-replication process can exist, and every block also
/// refuses another role's client backend in the database and any foreign
/// `backend_xid`/`backend_xmin`.
const BLOCK_POLICY: BackendPolicy = BackendPolicy::Strict;
/// Admission stages of `Maintenance::connect_staged` (test barriers only).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    BeforeRegister,
    BeforeBind,
}
#[derive(Clone)]
pub(crate) struct Permit {
    /// The permit's end: `cov_e + permit` in the anchor's boot (accepted 2.1), compared with `E`, which counts
    /// suspend (CLOCK; before CLOCK a process `Instant`, which did not).
    deadline: Arc<std::sync::Mutex<Option<(crate::round::clock::Boot, i64)>>>,
    /// The clocks: `E` for the permit, and relay time for every serving operation.
    pub(crate) clocks: Arc<host::Clocks>,
    pub(crate) wake: events::Hub,
    pub(crate) gate: Arc<gate::Gate>,
    /// The pool in service (C4b), replaced at every startup.
    pub(crate) pool: Arc<custody::Shared>,
}
impl Permit {
    pub(crate) fn healthy(&self) -> bool {
        self.deadline
            .lock()
            .ok()
            .and_then(|v| *v)
            .is_some_and(|(boot, end)| self.clocks.before(boot, end))
    }
}
pub struct Maintenance {
    /// Each mutable table's last phase-marker rebuild completion (`round_completions()`).
    completed: [Option<Instant>; REWRITE.len()],
    healthy: bool,
    permit: Permit,
    layout: Option<pool::Report>,
    config: custody::Config,
    /// The bootstrap facts L is checked against (from the authoritative map at startup).
    facts: Option<Arc<custody::layout::Facts>>,
    /// Design 3.5: a dead catalog version may exist (set at startup and by a failed epilogue). The next block runs
    /// the catalog VACUUM first; serving stays closed until a cycle succeeds without it.
    catalog_dirty: bool,
    /// The map changed since its last rebuild (Tm, or a stale pair found at startup).
    map_dirty: bool,
    /// FIX-A (G1): the FREE head slot left by a failed T1 within this process, by identity. Canonicalized as
    /// work-list item 0; no move or assignment takes the head before that.
    dirty_head: Option<u32>,
    /// C8TWIN-D2 (C8D2-ASTRA-02): this process's startup still owes the FIFO head one canonicalization. Set by every
    /// startup whatever the map holds; the slot is derived from the map when item 0 runs (the head after every
    /// RETIRING slot is released, `custody::canon::head_after_retiring`), never from sizes. Cleared when that block
    /// releases its slot, or when no FREE slot exists after the completions (nothing could hold an aborted copy).
    /// No move or assignment takes the head while it is set.
    startup_head: bool,
    /// An operator state of design 3.8 (until a new startup).
    operator: Option<OperatorState>,
    /// C6-D2: consecutive blocks refused for a background-worker offence.
    worker_refusals: u32,
    /// CAPMOVE rounds 4 and 5: consecutive failed canonicalize blocks per slot occupancy, ended by a published
    /// release (`retries`; in memory, cleared by a new startup, whose `Φ ≤ S_max − R` precondition then covers what
    /// earlier retries retained).
    canon_failures: retries::Streaks,
    /// C6, ambiguous outcomes: the maintenance session was lost, or a block saw a different server instance, so the
    /// in-memory anchor, map, pool and `att_end` may disagree with what committed. No block runs until a new
    /// `startup` re-reads the durable state (R0–R5).
    reconcile: bool,
    /// The server instance (`pg_postmaster_start_time()`) startup validated; every block compares it (3.6).
    server: Option<i64>,
    /// R2 (3.6 step 3): a stale record or map table (a rebuild stopped after Q2) is finished by Q3 as item 0.
    stale_record: bool,
    stale_map: bool,
    stats: PoolStats,
    /// The authoritative round record (C5a), read at startup and followed after every record commit.
    anchor: Option<record::Anchor>,
    /// The last attempt failed (or none ran since startup): the next tick runs one (accepted 2.1 retry policy).
    retry: bool,
    /// The previous tick or adopted wall step, whichever is later.
    last_reading: Option<crate::round::clock::Reading>,
    /// Backward steps awaiting the next final transaction.
    anomalies: i64,
    /// The host clocks and the installed relay-time baseline (CLOCK), shared with the permit.
    clocks: Arc<host::Clocks>,
    /// Labelled test host source (`test-hooks`), substituted at the next startup.
    #[cfg(feature = "test-hooks")]
    test_host: Option<Arc<TestHost>>,
    /// CLOCK-D4 P5b: the next cycle's sweep is the startup's single initial sweep (admitted like R1b's writes).
    startup_sweep: bool,
    /// B2-D1 (B2-opus-01): this cycle's sweep, carried into its round attempt because its gap permit was refused
    /// before any of its SQL ran (`Deferred`).
    deferred: Option<Deferred>,
    /// FM-D1 (FM-01): the relay time of this cycle's successful sweep (its cutoff); the round's `exp_cov_t` is taken
    /// from it, not from the later cut.
    swept_at: Option<i64>,
    /// Test view (`test-hooks`): the last attempt's `(c, n, T_max)`.
    #[cfg(feature = "test-hooks")]
    frontier: Option<(i64, i64, i64)>,
    /// One injected fault (`test-hooks`).
    #[cfg(feature = "test-hooks")]
    inject: Option<attempt::Inject>,
    #[cfg(feature = "test-hooks")]
    on_fault: Option<attempt::OnFault>,
    /// The first failing step of the current cycle, a fixed label (diagnostics; no identifiers or data).
    failed_step: Option<&'static str>,
    /// Labelled test fault (`test-hooks` builds only): fail the next map rebuild at Q3.
    #[cfg(feature = "test-hooks")]
    fail_q3: bool,
    /// C5b: the durable `att_end` (read at startup, followed after every reservation) and the active attempt's XID
    /// plan (`xids`).
    att_end: u64,
    xids: Option<xids::Plan>,
    /// Labelled test view (`test-hooks`): positioned-block timings for C9.
    #[cfg(feature = "test-hooks")]
    timings: Vec<xids::BlockTiming>,
    /// Labelled test fixture (`test-hooks`): cross the deadline before the next marker-retry block (C5A-SOL-R2-03).
    /// META042 C7b defect 8: total worker-refused blocks (test view).
    #[cfg(feature = "test-hooks")]
    worker_refused_blocks: u64,
    #[cfg(feature = "test-hooks")]
    cross_retry: bool,
}
/// B2-D1 (B2-opus-01): a tick sweep whose permit charge was refused before its SQL. A failed segment start leaves an
/// empty tail, so the next ordinary tick's sweep cannot charge one permit; the sweep then runs once inside that
/// tick's round attempt, unpositioned, in the first in-segment gap after the attempt's first positioned block
/// succeeded (`xids`), with its original cutoff. The round finalizes only if it passed. A sweep that failed after it
/// entered its SQL may have committed and is never retried this way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Deferred {
    /// Not run yet, with the sweep's cutoff (relay time).
    Owed(i64),
    /// It ran in the attempt and failed.
    Failed,
}
impl Default for Maintenance {
    fn default() -> Self {
        Self::with_config(custody::Config::default())
    }
}
impl Maintenance {
    /// The full R0–R5 pass: call once per process start before serving, and again after every server restart and
    /// whenever `reconcile_required()` holds (not on the tick's cadence). An error is an alarm: keep the edge stopped
    /// until a startup succeeds. Serving stays closed from the start of this call until it succeeds.
    pub fn startup(&mut self, store: &mut Store) -> Result<(), Error> {
        let out = self.startup_r0_r5(store);
        self.host_clock_state();
        out
    }
    /// CLOCK-D2, CLOCK-SOL-01: a failed host clock reading, by maintenance or by any serving operation on the shared
    /// clocks, is the fixed operator state (no fallback source); the latch holds until a successful startup.
    fn host_clock_state(&mut self) {
        if self.clocks.host_failed() {
            self.operator = Some(OperatorState::HostClock);
            self.healthy = false;
            if let Ok(mut d) = self.permit.deadline.lock() {
                *d = None;
            }
        }
    }
    /// Labelled test sources (`test-hooks`, decision CLOCK-D3): a test host set on this maintenance, else the test
    /// relay clock of the session it starts on, else the host.
    #[cfg(feature = "test-hooks")]
    fn select_test_source(&mut self, store: &Store) -> Result<(), Error> {
        let source = match (&self.test_host, &store.test_clock) {
            (Some(h), _) => host::Source::Test(h.clone()),
            (None, Some(c)) => host::Source::Override(c.clone()),
            (None, None) => host::Source::Real,
        };
        self.clocks.set_source(source)
    }
    /// Labelled test fixture (`test-hooks`, decision CLOCK-D3 T2(b)): read `E`, `β` and `W` from `host` from the next
    /// startup on; relay time keeps the production baseline path.
    #[cfg(feature = "test-hooks")]
    pub fn set_test_host(&mut self, host: Arc<TestHost>) {
        self.test_host = Some(host);
    }
    fn startup_r0_r5(&mut self, store: &mut Store) -> Result<(), Error> {
        self.permit.gate.close();
        // C6: re-entry from R0. Rebuild the in-memory state below. Until R1b has run no tick runs a block
        // (`reconcile`), and a dead catalog version may exist (3.5).
        self.reconcile = true;
        self.revoke()?;
        self.server = None;
        self.catalog_dirty = true;
        // CAPMOVE round 4: the canonicalization retry counts are in memory; the startup precondition (`Φ ≤ S_max −
        // R`, `custody::load`) re-establishes the reserve they are budgeted against.
        self.canon_failures.clear();
        self.stale_record = false;
        self.stale_map = false;
        self.xids = None;
        self.startup_sweep = false;
        // CLOCK: nothing reads relay time until R1b installs the durable baseline; an unusable host clock refuses
        // here, before any SQL (decision CLOCK-D2).
        #[cfg(feature = "test-hooks")]
        self.select_test_source(store)?;
        self.clocks.reset()?;
        self.clocks.reading()?;
        let c = &self.config;
        if !(0..=c.permit_ms).contains(&c.round_ms) || c.permit_ms > crate::round::clock::PERMIT_MS
        {
            return Err(Error::Rejected);
        }
        // Existing admissions can still commit after close(). Drain before replacing their pool and reading the
        // durable bounds (and startup counter seeds). The closed gate stays closed after the R0 hold is released.
        if let Err(e) = blocks::drain_startup(&mut store.client, &self.permit.gate) {
            // FIXB-DRAIN-CLASSIFY (FIXB-OPUS-05): the drain is startup's first SQL, before R1a. A statement error on a
            // live connection (the backend-check helper, part of the R1 inventory, missing or broken) is the R1
            // inventory state, as R1a would report it; readers that did not drain stay retryable (`Disconnected`).
            // An operator state latched earlier is kept as the first diagnosis.
            if e == Error::Rejected && !blocks::connection_lost(&mut store.client) {
                self.operator.get_or_insert(OperatorState::Inventory);
            }
            return Err(e);
        }
        self.anchor = None;
        self.layout = None;
        self.facts = None;
        // C6-D2: a new startup clears a latched worker alarm. Otherwise keep the streak until a block passes.
        if self.operator.take() == Some(OperatorState::Worker) {
            self.worker_refusals = 0;
        }
        self.permit.pool.install(None)?;
        // R1a (3.6): pairs, map, record and every part of L binding (C4b); then the pool in service (R2's FREE
        // validation, the index rebuild and the re-anchor) before serving can open.
        let v = match verify(store, self.config.menu.len()) {
            Ok(v) => v,
            Err(e) => {
                if !blocks::connection_lost(&mut store.client) {
                    self.operator = Some(OperatorState::Inventory);
                }
                return Err(e);
            }
        };
        self.server = Some(blocks::server_start(&mut store.client)?);
        crate::crash::point("startup.after_r1a")?;
        let live = match custody::load(
            &mut store.client,
            self.config.clone(),
            &v.map.states,
            v.authority,
        )? {
            custody::Loaded::Pool { live } => *live,
            custody::Loaded::Refused { slots } => {
                // CAPMOVE-D2 and rounds 3-4: an allocation above `S_max − R`, or live charges above the bound; the
                // fixed alarm once per slot, fail closed before the pool is in service (serving never opens).
                self.stats.capacity_alarms =
                    self.stats.capacity_alarms.saturating_add(u64::from(slots));
                self.operator = Some(OperatorState::Capacity);
                return Err(Error::Rejected);
            }
            custody::Loaded::Inventory => {
                // C8TWIN-D2: a dirty FREE slot other than the head (the head itself is canonicalized whatever its
                // sizes); fail closed before the pool is in service.
                self.operator = Some(OperatorState::Inventory);
                return Err(Error::Rejected);
            }
        };
        self.permit.pool.install(Some(live))?;
        self.facts = Some(Arc::new(custody::layout::Facts {
            pages: v.map.pages,
            slots: v.map.slots,
            min_later: v.map.header.min_later,
        }));
        // C8TWIN-D2: every startup owes the FIFO head one canonicalization (the slot is chosen at item 0, from the
        // map); FIX-A's in-process record does not survive the process.
        self.dirty_head = None;
        self.startup_head = true;
        self.map_dirty = v.stale_map;
        self.stale_map = v.stale_map;
        self.stale_record = v.stale_record;
        self.anchor = Some(record::Anchor::from_record(&v.record, v.record_authority)?);
        // C5b: the durable att_end, no plan in flight, and the first gap (serving closed) up to it (3.4).
        self.att_end = u64::try_from(v.record.att_end).map_err(rejected)?;
        self.xids = None;
        self.startup_gap(store)?;
        // R5 (3.6): an ordinary attempt from the durable anchor runs before serving opens.
        self.retry = true;
        self.last_reading = None;
        self.layout = Some(v.report);
        // R1b (3.6 step 2), before any burn: the startup miss write, then the startup relay-time baseline write and
        // its install (CLOCK). C6-SOL-01: `reconcile` stays set until R1b has succeeded (both writes), so a startup
        // that fails before or inside R1b (on any path) leaves every ordinary tick refused, and no plan or burn can
        // precede the R1b writes; R1b's own unpositioned blocks do not consult it, but each passes `stopped()`.
        self.r1b(store)?;
        self.reconcile = false;
        // CLOCK-D4 P5b: R5's tick sweep is the one pre-first-burn sweep of this startup.
        self.startup_sweep = true;
        // R2 completions (item 0) and R5, the ordinary attempt from the durable anchor, in the first tick.
        self.tick(store)?;
        if let Err(e) = self
            .clocks
            .relay_time()
            .and_then(|now| crate::releases::validate(&mut store.client, now))
        {
            self.reconcile = true;
            self.revoke()?;
            if !blocks::connection_lost(&mut store.client) {
                self.operator = Some(OperatorState::Inventory);
            }
            return Err(e);
        }
        let start = blocks::server_start(&mut store.client)?;
        if self.server != Some(start) {
            self.reconcile = true;
            return Err(Error::Disconnected);
        }
        self.permit.gate.open(start);
        Ok(())
    }
    /// The serving gate shared with every attached store.
    pub fn gate(&self) -> &Arc<gate::Gate> {
        &self.permit.gate
    }
    /// The maintenance session for `startup` and `tick`, the operator's initial connection (SH-ASTRA-02). Like
    /// `Store::connect` it refuses a server whose settings or cluster inventory differ from the asserted ones; such a
    /// refusal on a live connection also latches the fixed R1 inventory state, so a cold start reports
    /// `operator:r1_inventory`. Serving stays closed. Client sessions are refused without a reason, as before.
    pub fn connect_maintenance(
        &mut self,
        socket: &std::path::Path,
        port: u16,
        database: &str,
    ) -> Result<Store, Error> {
        let mut store =
            Store::open(socket, port, database, "relay_maintenance").map_err(|(e, _)| e)?;
        if let Err(e) = assert_settings_db(&mut store.client) {
            if !blocks::connection_lost(&mut store.client) {
                self.permit.gate.close();
                self.revoke()?;
                // SH-ASTRA-06: an operator state latched earlier is the first diagnosis and is kept.
                self.operator.get_or_insert(OperatorState::Inventory);
            }
            return Err(e);
        }
        Ok(store)
    }
    /// Connect and attach a serving or control session under the read guard, so
    /// no block runs while it starts up and checks its settings and schema.
    pub fn connect(
        &self,
        socket: &std::path::Path,
        port: u16,
        database: &str,
        role: &str,
    ) -> Result<Store, Error> {
        self.connect_staged(socket, port, database, role, &mut |_| ())
    }
    /// `connect` with a callback at each admission stage, so tests can pause a
    /// connect deterministically (barriers). Production passes a no-op.
    #[doc(hidden)]
    pub fn connect_staged(
        &self,
        socket: &std::path::Path,
        port: u16,
        database: &str,
        role: &str,
        stage: &mut dyn FnMut(Stage),
    ) -> Result<Store, Error> {
        let gate = self.permit.gate.clone();
        let _guard = gate.read()?;
        let mut store = match Store::establish(socket, port, database, role) {
            Ok(store) => store,
            Err((e, lost)) => {
                // A lost connection seen while connecting is a detected crash too.
                if lost {
                    gate.session_lost(None);
                    return Err(Error::Disconnected);
                }
                return Err(e);
            }
        };
        if let Err(e) = self.admit(&gate, &mut store, stage) {
            if blocks::connection_lost(&mut store.client) {
                // Registered by then only if its pid was known: then the token decides.
                gate.session_lost(store.token);
                return Err(Error::Disconnected);
            }
            return Err(e);
        }
        Ok(store)
    }
    fn admit(
        &self,
        gate: &Arc<gate::Gate>,
        store: &mut Store,
        stage: &mut dyn FnMut(Stage),
    ) -> Result<(), Error> {
        // This session's own backend incarnation, read in this session.
        let row = store
            .client
            .row(crate::sql::reg::ADMIT_BACKEND, &[])
            .map_err(rejected)?;
        let start: Option<i64> = row.get(1);
        let backend = (row.get(0), start.ok_or(Error::Rejected)?);
        if !gate.same_server(blocks::server_start(&mut store.client)?) {
            // A restarted server: closed until the next successful startup.
            gate.close();
            return Err(Error::Disconnected);
        }
        stage(Stage::BeforeRegister);
        store.token = Some(gate.register(backend));
        store.gate = Some(gate.clone());
        stage(Stage::BeforeBind);
        self.bind(store)
    }
    /// Re-check and re-attach a session that `connect` created on this gate.
    pub fn attach(&self, store: &mut Store) -> Result<(), Error> {
        if !store
            .gate
            .as_ref()
            .is_some_and(|g| Arc::ptr_eq(g, &self.permit.gate))
        {
            return Err(Error::Rejected);
        }
        if store.lost {
            return Err(Error::Disconnected);
        }
        let _guard = self.permit.gate.read()?;
        let result = self.bind(store);
        if result.is_err() {
            store.observe_loss(&self.permit.gate);
        }
        result
    }
    fn bind(&self, store: &mut Store) -> Result<(), Error> {
        if !self.healthy || !self.permit.healthy() {
            return Err(Error::Disconnected);
        }
        // Callers hold the read guard (connect, attach) or are the maintenance
        // session between blocks; never re-enter the guard here.
        assert_schema(&mut store.client)?;
        if store.wake.is_none() {
            store.wake = Some(self.permit.wake.subscribe()?);
        }
        store.permit = Some(self.permit.clone());
        Ok(())
    }
    /// The operator state of design 3.8, if one holds (a fixed status; cleared only by a new startup).
    pub fn operator_state(&self) -> Option<OperatorState> {
        self.operator
    }
    /// C6-SOL-02: once an operator state is latched, nothing else of the current cycle runs (no block or alignment, no
    /// statement outside a block); the caller fails with the fixed status.
    pub(crate) fn stopped(&mut self) -> Result<(), Error> {
        // CLOCK-SOL-01: a host clock failure seen anywhere since the last startup latches here too.
        self.host_clock_state();
        match self.operator {
            Some(state) => {
                self.failed_step.get_or_insert(state.status());
                Err(Error::Rejected)
            }
            None => Ok(()),
        }
    }
    /// Whether maintenance refuses every tick until a new `startup` (C6: a lost maintenance session or a new
    /// server instance left the in-memory state unproven).
    pub fn reconcile_required(&self) -> bool {
        self.reconcile
    }
    /// The last startup's L report (binding from C4b: always clean, since any finding refuses startup). `None`
    /// before a startup has validated the pool.
    pub fn layout_report(&self) -> Option<pool::Report> {
        self.layout
    }
    pub fn healthy(&self) -> bool {
        self.healthy && self.permit.healthy() && self.permit.gate.is_open()
    }
    fn revoke(&mut self) -> Result<(), Error> {
        self.healthy = false;
        *self.permit.deadline.lock().map_err(rejected)? = None;
        Ok(())
    }
    /// One maintenance cycle, about once per minute (the cadence design 3.4 assumes). An error revokes the serving
    /// permit; while `reconcile_required()` holds, only `startup` continues.
    pub fn tick(&mut self, store: &mut Store) -> Result<(), Error> {
        let result = self.cycle(store);
        self.host_clock_state();
        if result.is_err() {
            self.revoke()?;
            if blocks::connection_lost(&mut store.client) {
                // Maintenance session lost: a crash or restart until proven otherwise. An in-flight commit's outcome
                // is unknown, so no block runs until a new startup reconciles from the durable state (C6).
                self.permit.gate.close();
                self.reconcile = true;
            }
        }
        // Uniform host-driven maintenance wake, independent of queue activity.
        self.permit.wake.publish(None)?;
        result
    }
    fn cycle(&mut self, store: &mut Store) -> Result<(), Error> {
        self.healthy = false;
        self.failed_step = None;
        if self.reconcile {
            // C6: an ambiguous outcome or a new server instance; only `startup` (R0–R5) continues.
            self.failed_step = Some("reconcile_required");
            return Err(Error::Disconnected);
        }
        // CLOCK-SOL-01: a host clock failure since the last startup (a serving read included) stops the cycle here.
        self.host_clock_state();
        if let Some(state) = self.operator {
            // No block runs and serving stays closed until an operator acts and a new startup succeeds.
            self.failed_step = Some(state.status());
            return Err(Error::Rejected);
        }
        // Persistent orphans require a stopped cluster/operator, not a rewrite.
        let orphans = orphans_db(&mut store.client);
        self.note("orphans", orphans)?;
        // SH-ASTRA-01: a reload can turn `restart_after_crash` on under a serving relay (PGC_SIGHUP). Checked again on
        // every tick, after the statements above, so this session has applied a pending reload. With it on, serving
        // stops here: the fixed R1 inventory state, and the failed tick revokes the permit until a new startup.
        // E1-opus-02: only an effective value other than `off` is the configuration fault. A failed read (a cancel, a
        // timeout, a resource error) fails this tick like the orphan check above, and the next tick reads again.
        let crash_restart = if self.take_restart_read_fault() {
            Err(Error::Rejected)
        } else {
            crash_restart_off(&mut store.client)
        };
        if matches!(crash_restart, Ok(false)) {
            self.operator = Some(OperatorState::Inventory);
        }
        let crash_restart =
            crash_restart.and_then(|off| if off { Ok(()) } else { Err(Error::Rejected) });
        self.note("crash_restart", crash_restart)?;
        let now = self.clocks.relay_time()?;
        let mut result = Ok(());
        self.deferred = None;
        self.swept_at = None;
        // C5b: the sweep is an unpositioned hold; its transaction takes one permit of the current gap (3.4).
        let gate = self.permit.gate.clone();
        let mut refused = false;
        let swept = if std::mem::take(&mut self.startup_sweep) {
            // CLOCK-D4 P5b: the startup's single initial sweep, before the first reservation, is admitted by the
            // observed-N bound instead of a gap permit; ordinary tick sweeps stay gap-charged.
            self.admitted(store, |c| sweep(c, now))
        } else {
            self.block(store, false, |c, _| {
                if !gate.charge(1) {
                    // B2-D1: nothing of the sweep runs. That is no failure of this block (POSTC8-ASTRA-01): its own
                    // checks (gate, epilogue, the re-anchor and its capacity alarm) still decide its result.
                    refused = true;
                    return Ok(());
                }
                sweep(c, now)
            })
        };
        if refused {
            // B2-D1: nothing of the sweep ran (the gap is spent: after a failed segment start its tail is empty). It
            // runs inside this tick's attempt instead (`Deferred`); serving stays revoked until the cycle succeeds.
            self.deferred = Some(Deferred::Owed(now));
            self.revoke()?;
        } else if swept.is_ok() {
            self.swept_at = Some(now);
        }
        // POSTC8-ASTRA-01: an error of the sweep's block stays this tick's even when the sweep itself was deferred (a
        // refused charge alone is `Ok`), so an alarmed tick never finalizes or renews the permit.
        attempt::step!(self, result, "sweep", swept);
        // C6-SOL-02: a latch at the sweep stops this tick here.
        self.stopped()?;
        attempt::step!(self, result, "schema", assert_schema(&mut store.client));
        attempt::step!(self, result, "capacity", capacity(&mut store.client));
        // Alarm paths still attempt all cleanup; they never renew the permit.
        if result.is_err() {
            self.revoke()?;
        }
        let reading = self.clocks.reading()?;
        attempt::step!(self, result, "clock", self.observe_clock(reading));
        // The round (C5a): due by the round period, after a failed attempt, at startup, or on an alarmed tick (the
        // alarm never skips the due rebuilds; the anchor then does not advance).
        if result.is_err() || self.deferred.is_some() || self.round_due(reading)? {
            let tick_ok = result.is_ok();
            let attempted = self.attempt(store, tick_ok);
            attempt::step!(self, result, "attempt", attempted);
            // B2-D1: a deferred sweep that did not run or failed fails the tick as the sweep would have.
            if self.deferred.take().is_some() {
                attempt::step!(self, result, "sweep", Err(Error::Disconnected));
            }
        } else {
            attempt::step!(self, result, "miss_check", self.miss_check(store));
        }
        if self.catalog_dirty {
            attempt::step!(self, result, "catalog_dirty", Err(Error::Rejected));
        }
        // C6-SOL-02: the end of the cycle too (an operator state latched during the attempt).
        let stopped = self.stopped();
        attempt::step!(self, result, "operator_state", stopped);
        // Errata r4 3.6: serving stays closed while the durable mutable marker is at phases 1-3.
        if !crate::round::marker::serving_may_open(self.anchor()?.marker) {
            attempt::step!(self, result, "marker", Err(Error::Rejected));
        }
        result?;
        // The round deadline (accepted 2.1): serving is permitted only until the anchor's cut plus the permit
        // horizon, in this boot; no tick extends it.
        let deadline = self.permit_deadline(self.clocks.reading()?);
        let deadline = match deadline {
            Ok(d) => d,
            Err(e) => {
                self.failed_step.get_or_insert("permit_deadline");
                return Err(e);
            }
        };
        *self.permit.deadline.lock().map_err(rejected)? = Some(deadline);
        self.healthy = true;
        self.bind(store)
    }
}
fn keep_error(result: &mut Result<(), Error>, next: Result<(), Error>) {
    if result.is_ok() {
        *result = next;
    }
}
fn capacity(c: &mut Client) -> Result<(), Error> {
    for table in REWRITE {
        let size: i64 = c
            .row(crate::sql::reg::CAPACITY, &[&format!("relay.{table}")])
            .map_err(rejected)?
            .get(0);
        if size < 0 || size as u64 > CEILING {
            return Err(Error::Rejected);
        }
    }
    Ok(())
}
/// The read-only startup checks (settings, R1 inventory, closed schema, R1a with L binding, orphans) without a
/// maintenance cycle, for the product menu. `startup` runs them first; the test support also verifies its
/// bootstrapped template with them.
pub fn verify_bootstrap(store: &mut Store) -> Result<pool::Report, Error> {
    verify(store, pool::MENU.len()).map(|v| v.report)
}
fn verify(store: &mut Store, classes: usize) -> Result<pool::startup::Validated, Error> {
    assert_settings_db(&mut store.client)?;
    inventory::startup(&mut store.client)?;
    assert_schema(&mut store.client)?;
    let v = pool::startup::validate(&mut store.client, classes)?;
    orphans_db(&mut store.client)?;
    Ok(v)
}
/// B4-opus-02, SH-ASTRA-01: whether the effective `restart_after_crash` is `off` (one entry of
/// `assert_settings_db`), for the tick. `Err` is a failed read.
fn crash_restart_off(c: &mut Client) -> Result<bool, Error> {
    let got: String = c
        .row(crate::sql::reg::SETTING, &[&"restart_after_crash"])
        .map_err(rejected)?
        .get(0);
    Ok(got == "off")
}
/// The settings and cluster inventory checks on a caller's session (tests and operator checks): the raw client is
/// only wrapped, never used directly.
pub fn assert_settings(c: &mut postgres::Client) -> Result<(), Error> {
    assert_settings_db(&mut sql::Db::borrow(c))
}
pub(crate) fn assert_settings_db(c: &mut Client) -> Result<(), Error> {
    for (name, value) in [
        ("server_version_num", "180006"),
        // Parser-relevant (FRESH-C4A-02): no registered statement changes them; the boundary admits no other text.
        ("standard_conforming_strings", "on"),
        ("backslash_quote", "safe_encoding"),
        ("client_encoding", "UTF8"),
        ("default_transaction_isolation", "read committed"),
        ("listen_addresses", "127.0.0.1"),
        ("shared_buffers", "64MB"),
        ("max_connections", "17"),
        ("wal_level", "replica"),
        ("max_wal_senders", "0"),
        ("wal_recycle", "off"),
        ("wal_init_zero", "on"),
        ("min_wal_size", "32MB"),
        ("max_wal_size", "64MB"),
        ("checkpoint_timeout", "5min"),
        ("checkpoint_completion_target", "0.9"),
        ("archive_mode", "off"),
        ("wal_keep_size", "0"),
        ("summarize_wal", "off"),
        ("wal_compression", "off"),
        ("fsync", "on"),
        ("synchronous_commit", "on"),
        ("full_page_writes", "on"),
        ("autovacuum", "off"),
        ("autovacuum_freeze_max_age", "1500000000"),
        ("vacuum_failsafe_age", "1600000000"),
        ("autovacuum_analyze_threshold", "2147483647"),
        ("max_logical_replication_workers", "0"),
        ("max_locks_per_transaction", "512"),
        ("idle_in_transaction_session_timeout", "30s"),
        ("transaction_timeout", "1min"),
        ("statement_timeout", "30s"),
        ("log_statement", "none"),
        ("log_checkpoints", "off"),
        ("log_min_messages", "fatal"),
        ("log_connections", ""),
        ("log_disconnections", "off"),
        ("log_duration", "off"),
        ("log_min_duration_statement", "-1"),
        ("log_min_error_statement", "panic"),
        ("log_parameter_max_length", "0"),
        ("log_parameter_max_length_on_error", "0"),
        ("logging_collector", "off"),
        ("log_autovacuum_min_duration", "-1"),
        ("work_mem", "1MB"),
        ("log_error_verbosity", "terse"),
        ("shared_preload_libraries", ""),
        ("remove_temp_files_after_crash", "on"),
        // B4-opus-02: a backend crash makes the postmaster exit (a new instance after the supervisor's restart).
        ("restart_after_crash", "off"),
        ("max_prepared_transactions", "0"),
        ("track_commit_timestamp", "off"),
        ("default_statistics_target", "100"),
        ("log_temp_files", "-1"),
        ("data_checksums", "on"),
        ("block_size", "8192"),
        ("wal_segment_size", "16MB"),
    ] {
        // META042 C7b defect 8 (`test-hooks` only): the lowered freeze age that forces autovacuum is not refused.
        if name == "autovacuum_freeze_max_age"
            && crate::defect::on(crate::defect::Defect::ForcedAutovacuum)
        {
            continue;
        }
        let got: String = c
            .row(crate::sql::reg::SETTING, &[&name])
            .map_err(rejected)?
            .get(0);
        if got != value {
            return Err(Error::Rejected);
        }
    }
    inventory::cluster(c)?;
    let bad: bool = c
        .row(crate::sql::reg::SETTINGS_FORBIDDEN_STATE, &[])
        .map_err(rejected)?
        .get(0);
    if bad {
        return Err(Error::Rejected);
    }
    Ok(())
}
pub fn assert_schema(c: &mut Client) -> Result<(), Error> {
    inventory::helpers(c, true)?;
    let bad = inventory::scan_bool(c, crate::sql::reg::SCHEMA_BAD)?
        && !crate::defect::on(crate::defect::Defect::NoStorageChecks);
    if bad {
        return Err(Error::Rejected);
    }
    Ok(())
}
/// Ended replay and I7 records share the sweep transaction. I6 slots expire separately.
fn sweep(c: &mut Client, now: i64) -> Result<(), Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(crate::sql::reg::ADVISORY_LOCK).map_err(rejected)?;
    tx.exec(crate::sql::reg::SWEEP_REPLAY, &[&now])
        .map_err(rejected)?;
    tx.exec(crate::sql::reg::SWEEP_BOOTSTRAPS, &[&now])
        .map_err(rejected)?;
    tx.run(crate::sql::reg::SWITCH_WAL).map_err(rejected)?;
    // CLOCK (MEMO-SOL-03): after the DELETE's XID, before its commit; and after the commit.
    crate::crash::point("sweep.before_commit")?;
    tx.commit().map_err(rejected)?;
    crate::crash::point("sweep.after_commit")
}
/// No hand deletion: a persistent orphan blocks service and requires operator action.
/// The orphan check on a caller's session (tests): the raw client is only wrapped.
pub fn orphans(c: &mut postgres::Client) -> Result<(), Error> {
    orphans_db(&mut sql::Db::borrow(c))
}
pub(crate) fn orphans_db(c: &mut Client) -> Result<(), Error> {
    c.run(crate::sql::reg::CHECKPOINT).map_err(rejected)?;
    let first = inventory(c)?;
    if first == 0 {
        return Ok(());
    }
    c.run(crate::sql::reg::CHECKPOINT).map_err(rejected)?;
    if inventory(c)? != 0 {
        return Err(Error::Rejected);
    }
    Ok(())
}
fn inventory(c: &mut Client) -> Result<i64, Error> {
    // The pool's relation files exceed the 1 MB directory listing allowance (see inventory::SCAN_WORK_MEM).
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(inventory::SCAN_WORK_MEM).map_err(rejected)?;
    let n = tx
        .row(crate::sql::reg::ORPHAN_FILES, &[])
        .map_err(rejected)
        .map(|r| r.get(0));
    tx.commit().map_err(rejected)?;
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_maintenance_has_no_anchor_or_serving_permit() {
        let m = Maintenance::default();
        assert!(m.anchor.is_none());
        assert!(m.completed.iter().all(Option::is_none));
        assert!(!m.healthy());
        assert_eq!(m.round_bound(), Duration::from_secs(45 * 60));
    }
}
