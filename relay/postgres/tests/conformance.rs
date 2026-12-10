#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
#[path = "support/a6b_fixtures.rs"]
mod a6b_fixtures;
#[path = "support/ack_proxy.rs"]
mod ack_proxy;
#[path = "support/bootstrap.rs"]
mod bootstrap;
#[path = "support/boundary.rs"]
mod boundary;
#[path = "support/canon_tv.rs"]
mod canon_tv;
#[path = "support/capacity.rs"]
mod capacity_engine;
#[path = "support/control_regressions.rs"]
mod control_regressions;
#[path = "support/custody.rs"]
mod custody;
#[path = "support/damaged_ids.rs"]
mod damaged_ids;
#[path = "support/enrollment.rs"]
mod enrollment;
#[path = "support/gate_engine.rs"]
mod gate_engine;
#[path = "support/gate_failures.rs"]
mod gate_failures;
#[path = "support/marker_pages.rs"]
mod marker_pages;
#[path = "support/metadata.rs"]
mod metadata;
#[path = "support/pool.rs"]
mod pool;
#[path = "support/rate_limits.rs"]
mod rate_limits;
#[path = "support/read_cuts.rs"]
mod read_cuts;
#[path = "support/recovery.rs"]
mod recovery;
#[path = "support/regressions.rs"]
mod regressions;
#[path = "support/relay_clock.rs"]
mod relay_clock;
#[path = "support/rounds.rs"]
mod rounds;
#[path = "support/scanner.rs"]
mod scanner;
#[path = "../../conformance/tests/support/signed_bootstrap.rs"]
mod signed_bootstrap;
#[path = "support/sql_tokens.rs"]
mod sql_tokens;
#[path = "support/template.rs"]
mod template;
#[cfg(feature = "v2-dev-2-proto")]
#[path = "support/edge_suite.rs"]
mod tls;
#[path = "support/wire.rs"]
mod wire;
#[path = "support/write_outcomes.rs"]
mod write_outcomes;
#[path = "support/xids.rs"]
mod xids;
#[cfg(feature = "v2-dev-2-proto")]
const P_ACCOUNT: [u8; 32] = [2; 32];
#[cfg(feature = "v2-dev-2-proto")]
const P_DEVICE: [u8; 32] = [1; 32];
#[cfg(not(feature = "v2-dev-2-proto"))]
const P_ACCOUNT: [u8; 32] = ACCOUNT;
#[cfg(not(feature = "v2-dev-2-proto"))]
const P_DEVICE: [u8; 32] = DEVICE;
mod support;
use sigrelay_relay_conformance::{
    reference::*,
    suite::{self, Fixture},
};
use sigrelay_relay_interface::{storage::*, *};
use sigrelay_relay_postgres::{maintenance::Maintenance, Device, Direction, Store};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};
struct F {
    cluster: Arc<support::Cluster>,
    db: String,
    clock: Arc<AtomicU64>,
    maintenance: Arc<Maintenance>,
    live_generation: Arc<AtomicU64>,
    /// The fixture process's one rate ledger, shared by all its ports (unmetered unless a test replaces it).
    limits: Arc<sigrelay_relay_interface::rate::Ledger>,
}
impl F {
    fn new(cluster: Arc<support::Cluster>, i: u64) -> Self {
        Self::with_setup(cluster, i, Maintenance::default(), |store, _, _| {
            store
                .provision(
                    &Direction {
                        route: ROUTE,
                        queue: QUEUE,
                        sender: P_ACCOUNT,
                        recipient: P_ACCOUNT,
                        retention_ms: 86_400_000,
                        context: [5; 32],
                        item: [6; 48],
                        key_id: [7; 32],
                        indices: [0; 2],
                        direction: 0x8300,
                    },
                    &Device {
                        device: P_DEVICE,
                        account: P_ACCOUNT,
                        generation: 2,
                        enrolled_after: 0,
                    },
                )
                .unwrap();
        })
    }

    fn with_setup(
        cluster: Arc<support::Cluster>,
        i: u64,
        mut maintenance: Maintenance,
        setup: impl FnOnce(&mut Store, &support::Cluster, &str),
    ) -> Self {
        let cluster = if i == 0 {
            cluster
        } else {
            Arc::new(support::Cluster::initialized())
        };
        let db = "postgres".to_owned();
        let clock = Arc::new(AtomicU64::new(100));
        let c = clock.clone();
        let mut store = cluster.store(&db, Arc::new(move || c.load(Ordering::SeqCst)));
        if !cluster.initialized {
            store.initialize().unwrap();
        }
        setup(&mut store, &cluster, &db);
        maintenance.startup(&mut store).unwrap();
        Self {
            cluster,
            db,
            clock,
            maintenance: Arc::new(maintenance),
            live_generation: Arc::new(AtomicU64::new(2)),
            limits: sigrelay_relay_conformance::limits::unmetered(),
        }
    }
    fn port_for(&self, device: [u8; 32]) -> Port {
        Port::new(
            self.store(),
            device,
            self.live_generation.clone(),
            self.limits.clone(),
        )
    }
    fn store(&self) -> Store {
        let c = self.clock.clone();
        self.cluster
            .attached(
                &self.maintenance,
                &self.db,
                Arc::new(move || c.load(Ordering::SeqCst)),
            )
            .unwrap()
    }
    fn control(&self) -> Store {
        self.cluster
            .attached_control(&self.maintenance, &self.db, support::fixed())
            .unwrap()
    }
    fn update(&self, sql: &str) {
        self.cluster.sql(&self.db).batch_execute(sql).unwrap();
    }
}
struct Port {
    after_selection: Option<Box<dyn FnOnce() + Send>>,
    store: Store,
    principal: Principal,
    live_generation: Arc<AtomicU64>,
    limits: Arc<sigrelay_relay_interface::rate::Ledger>,
    authenticated: bool,
    connected: bool,
    stream: Option<(StreamId, Vec<u8>, Option<AuthorityId>)>,
    next: u64,
    ended: bool,
}
impl Port {
    fn new(
        mut store: Store,
        device: [u8; 32],
        live_generation: Arc<AtomicU64>,
        limits: Arc<sigrelay_relay_interface::rate::Ledger>,
    ) -> Self {
        let principal = Principal {
            account: P_ACCOUNT,
            device,
            generation: 2,
            enrollment: [0; 16],
        };
        let bound = store.bind_enrollment(principal);
        Self {
            after_selection: None,
            store,
            principal: bound.unwrap_or(principal),
            live_generation,
            limits,
            authenticated: bound.is_ok(),
            connected: true,
            stream: None,
            next: 0,
            ended: false,
        }
    }
}
impl Port {
    fn check_page(
        &mut self,
        r: &Request<'_>,
        grant: Option<AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        self.store
            .check_page_authority(page_read(r, self.principal)?, grant, first)
    }

    /// The container answering `r`, before any operation-specific response decode.
    fn respond(
        &mut self,
        r: &Request<'_>,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<u8>, Error> {
        if !self.connected {
            return Err(Error::Disconnected);
        }
        // Pre-authenticated fixture only: mirror the edge's permanent session
        // invalidation. Neither this latch nor a LOGIN session enters SQL.
        if self.live_generation.load(Ordering::SeqCst) != 2 {
            self.authenticated = false;
        }
        if !self.authenticated {
            return container(sigrelay_wire::codec::Kind::RelayResponse, r.id, 0x9204, &[]);
        }
        let wait = if r.operation == Operation::Fetch {
            u32::from_be_bytes(array(r.entries()?[0].core().body(), 50)?).min(MAX_WAIT_MS)
        } else {
            0
        };
        let end = std::time::Instant::now() + std::time::Duration::from_millis(wait.into());
        let result = loop {
            let result = match input(r, self.principal, &self.limits)? {
                Input::Fetch(read) => self.store.read_page(read, grant),
                input => self.store.execute(input),
            };
            if !matches!(&result,Ok(v) if v.len()==1) || std::time::Instant::now() >= end {
                break result;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        // As the edge: one generic REJECTED, TRY_LATER for an outage (V2-RELAY-021/022).
        let (status, entries) = match result {
            Ok(v) => (0x9200, v),
            Err(NO_ANSWER) => {
                self.disconnect();
                return Err(NO_ANSWER);
            }
            Err(e) => (storage::refusal(e)?, vec![]),
        };
        if let Some(after_selection) = self.after_selection.take() {
            after_selection();
        }
        let refs: Vec<_> = entries.iter().map(Vec::as_slice).collect();
        container(
            sigrelay_wire::codec::Kind::RelayResponse,
            r.id,
            status,
            &refs,
        )
    }
}
impl RelayPort for Port {
    fn exchange(&mut self, r: Request<'_>) -> Result<Response, Error> {
        if r.operation == Operation::Subscribe {
            if !self.connected {
                return Err(Error::Disconnected);
            }
            let bytes = container(sigrelay_wire::codec::Kind::RelayResponse, r.id, 0x9204, &[])?;
            return Response::decode(&r, bytes);
        }
        let mut grant = None;
        let bytes = self.respond(&r, &mut grant)?;
        Response::decode(&r, bytes)?
            .check_page_authority(&r, |first| self.check_page(&r, grant, first))
    }
    fn subscribe(&mut self, r: Request<'_>) -> Result<StreamId, Error> {
        if !self.connected {
            return Err(Error::Disconnected);
        }
        if r.operation != Operation::Subscribe {
            return Err(Error::Rejected);
        }
        if self.stream.is_some() {
            return Err(Error::Backpressure);
        }
        self.next += 1;
        let id = StreamId(self.next);
        self.stream = Some((id, r.as_bytes().to_vec(), None));
        Ok(id)
    }
    fn next_page(&mut self, id: StreamId) -> Result<Option<Response>, Error> {
        if self.ended {
            self.disconnect();
            return Err(Error::StreamEnded);
        }
        let (active, bytes, grant) = self.stream.as_ref().ok_or(Error::Rejected)?;
        if *active != id {
            return Err(Error::Rejected);
        }
        let mut bytes = bytes.clone();
        let mut grant = *grant;
        // V2-RELAY-039 (A6b): a push always carries at least one entry, the first one included (RELAY-A6B).
        // The selection is classified before any SUBSCRIBE response exists.
        let push = Push::select(&mut bytes, |r| self.respond(r, &mut grant))?;
        let request = Request::decode(MESSAGES, &bytes)?;
        match push.check_authority(&request, |first| self.check_page(&request, grant, first))? {
            Push::Idle { .. } => {
                self.stream = Some((id, bytes, grant));
                Ok(None)
            }
            Push::End(response) => {
                self.ended = true;
                Ok(Some(response))
            }
            Push::Page { response, .. } => {
                // Keeps the bound `select` moved to the validated last sequence, a terminal marker's included.
                self.stream = Some((id, bytes, grant));
                Ok(Some(response))
            }
        }
    }
    fn cancel(&mut self, _: StreamId) {
        self.disconnect();
    }
    fn disconnect(&mut self) {
        self.connected = false;
        self.stream = None;
        self.ended = false;
    }
    fn reconnect(&mut self) -> Result<(), Error> {
        self.disconnect();
        self.connected = true;
        Ok(())
    }
}

#[test]
fn withdrawn_queue_grant_refuses_prepared_and_idle_publication() {
    for (operation, after) in [
        (Operation::Fetch, 0),
        (Operation::Subscribe, 0),
        (Operation::Subscribe, 1),
    ] {
        let f = F::new(Arc::new(support::Cluster::initialized()), 0);
        let mut port = f.port();
        suite::submit(&mut port, 1);
        let bytes = suite::fetch(operation, QUEUE, after, 1);
        let request = Request::decode(MESSAGES, &bytes).unwrap();
        let positive = port.respond(&request, &mut None).unwrap();
        assert_eq!(
            &positive[88..92],
            &[0x92, 0, 0, if after == 0 { 3 } else { 1 }]
        );
        let cluster = Arc::clone(&f.cluster);
        let db = f.db.clone();
        port.after_selection = Some(Box::new(move || {
            let deleted = cluster
                .sql(&db)
                .execute(
                    "DELETE FROM relay.entitlements WHERE device=$1 AND queue=$2",
                    &[&&P_DEVICE[..], &&QUEUE[..]],
                )
                .unwrap();
            assert_eq!(deleted, 1);
        }));
        let refused = if operation == Operation::Fetch {
            port.exchange(request).unwrap()
        } else {
            let stream = port.subscribe(request).unwrap();
            port.next_page(stream).unwrap().unwrap()
        };
        assert_eq!(&refused.as_bytes()[88..], &[0x92, 4, 0, 0]);
    }
}
impl Fixture for F {
    type Port = Port;
    fn port(&self) -> Port {
        self.port_for(P_DEVICE)
    }
    fn login(&self, p: &mut Port) {
        *p = self.port();
    }
    fn enabled(&self, v: bool) {
        if v {
            let floor: i64 = self
                .cluster
                .sql(&self.db)
                .query_one(
                    "SELECT seq FROM relay.directions WHERE queue=$1",
                    &[&&QUEUE[..]],
                )
                .unwrap()
                .get(0);
            self.store_unchecked()
                .enroll(
                    QUEUE,
                    &Device {
                        device: P_DEVICE,
                        account: P_ACCOUNT,
                        generation: self.live_generation.load(Ordering::SeqCst),
                        enrolled_after: floor.try_into().unwrap(),
                    },
                )
                .unwrap();
        } else {
            self.control().device_removed(P_DEVICE).unwrap();
        }
    }
    fn generation(&self, v: u64) {
        if v < self.live_generation.load(Ordering::SeqCst) {
            // Test-only reset for the shared suite's restored-session scenario.
            self.cluster
                .sql(&self.db)
                .execute(
                    "UPDATE relay.devices SET generation=$2 WHERE device=$1",
                    &[&&P_DEVICE[..], &(v as i64)],
                )
                .unwrap();
        } else {
            self.control().generation_changed(P_DEVICE, v).unwrap();
        }
        self.live_generation.store(v, Ordering::SeqCst);
    }
    fn enrolled_after(&self, v: u64) {
        self.cluster
            .sql(&self.db)
            .execute(
                "UPDATE relay.entitlements SET enrolled=$3 WHERE device=$1 AND queue=$2",
                &[&&P_DEVICE[..], &&QUEUE[..], &i64::try_from(v).unwrap()],
            )
            .unwrap();
    }
    fn eligible(&self, v: bool) {
        self.update(&format!("UPDATE relay.directions SET eligible={v}"));
    }
    fn currency(&self, v: [u64; 2]) {
        self.update(&format!(
            "UPDATE relay.directions SET k0={},k1={}",
            v[0], v[1]
        ));
    }
    fn clock(&self, v: u64) {
        self.clock.store(v, Ordering::SeqCst);
    }
    fn messaging(&self, v: bool) {
        self.update(&format!("UPDATE relay.devices SET messaging={v}"));
    }
    fn foreign_route(&self) -> [u8; 32] {
        let provisioned: i64 = self
            .cluster
            .sql(&self.db)
            .query_one(
                "SELECT count(*) FROM relay.directions WHERE route=$1",
                &[&&FOREIGN_ROUTE[..]],
            )
            .unwrap()
            .get(0);
        if provisioned == 0 {
            // Owned by account [9; 32], otherwise admissible for the suite's envelopes.
            self.store_unchecked()
                .provision(
                    &Direction {
                        route: FOREIGN_ROUTE,
                        queue: [8; 32],
                        sender: [9; 32],
                        recipient: [9; 32],
                        retention_ms: 86_400_000,
                        context: [5; 32],
                        item: [6; 48],
                        key_id: [7; 32],
                        indices: [0; 2],
                        direction: 0x8300,
                    },
                    &Device {
                        device: [12; 32],
                        account: [9; 32],
                        generation: 2,
                        enrolled_after: 0,
                    },
                )
                .unwrap();
        }
        FOREIGN_ROUTE
    }
}
#[test]
fn shared_suite_independent_sql_connections() {
    let cluster = Arc::new(support::Cluster::initialized());
    let serial = AtomicU64::new(0);
    suite::run(|| F::new(cluster.clone(), serial.fetch_add(1, Ordering::SeqCst)));
}
#[test]
fn maintenance_statistics_orphan_and_restart() {
    // META042 C5a: the legacy FULL rewrite and its lock retry are gone (the mutable tables are rebuilt by the
    // phase-marker blocks under the exclusive gate, design 3.6); what remains is the restart, the statistics
    // assertion and the orphan check. ANALYZE is a banned operation (design 4, 1.6): it writes in-place statistics
    // on the mutable tables, so the next round's guarded TRUNCATE precondition refuses and maintenance fails closed.
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut port = f.port();
    suite::submit(&mut port, 1);
    drop(port);
    c.control("stop");
    c.control("restart");
    let mut store = c.store(&f.db, support::fixed());
    let mut m = Maintenance::default();
    m.startup(&mut store).unwrap();
    let mut p = Port::new(
        store,
        P_DEVICE,
        Arc::new(AtomicU64::new(2)),
        f.limits.clone(),
    );
    assert!(suite::submit(&mut p, 1) == suite::submit(&mut p, 1));
    drop(p);
    let mut sql = c.sql(&f.db);
    sql.batch_execute("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS 100")
        .unwrap();
    assert!(f.store_unchecked().assert_schema().is_err());
    sql.batch_execute("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS 0")
        .unwrap();
    let dbid: u32 = sql
        .query_one(
            "SELECT oid FROM pg_database WHERE datname=current_database()",
            &[],
        )
        .unwrap()
        .get(0);
    let path = c.folder.join(format!("data/base/{dbid}/999999999"));
    std::fs::write(&path, b"synthetic orphan").unwrap();
    assert!(sigrelay_relay_postgres::maintenance::orphans(&mut sql).is_err());
    // Remove only the synthetic fixture we created, never engine-created files.
    std::fs::remove_file(path).unwrap();
    sql.batch_execute("ANALYZE").unwrap();
    f.store_unchecked().assert_schema().unwrap();
    drop(sql);
    let mut store = c.store(&f.db, support::fixed());
    let mut m = Maintenance::default();
    assert!(
        m.startup(&mut store).is_err(),
        "a banned ANALYZE must make the next round refuse, not pass"
    );
    assert!(!m.healthy());
}
impl F {
    fn store_unchecked(&self) -> Store {
        self.cluster.store(&self.db, support::fixed())
    }
}

#[test]
fn actual_foreign_queue_sibling_entitlement_and_failed_tick_revoke() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let mut store = f.store();
    let foreign = [91; 32];
    let sibling = [92; 32];
    let mut owner = f.store_unchecked();
    owner
        .provision(
            &Direction {
                route: [93; 32],
                queue: foreign,
                sender: [94; 32],
                recipient: [95; 32],
                retention_ms: 86_400_000,
                context: [5; 32],
                item: [6; 48],
                key_id: [7; 32],
                indices: [0; 2],
                direction: 0x8300,
            },
            &Device {
                device: [96; 32],
                account: [95; 32],
                generation: 2,
                enrolled_after: 0,
            },
        )
        .unwrap();
    let mut p = f.port();
    suite::submit(&mut p, 1);
    owner
        .enroll(
            QUEUE,
            &Device {
                device: sibling,
                account: P_ACCOUNT,
                generation: 2,
                enrolled_after: 1,
            },
        )
        .unwrap();
    suite::submit(&mut p, 2);
    let principal = Principal {
        account: P_ACCOUNT,
        device: sibling,
        generation: 2,
        enrollment: [0; 16],
    };
    let principal = store.bind_enrollment(principal).unwrap();
    assert!(store
        .execute(Input::Fetch(Read {
            principal,
            queue: foreign,
            after: 0,
            limit: 64
        }))
        .is_err());
    let page = store
        .execute(Input::Fetch(Read {
            principal,
            queue: QUEUE,
            after: 0,
            limit: 64,
        }))
        .unwrap();
    assert!(page.len() == 3);
    assert!(u64::from_be_bytes(array::<8>(&page[1], 24).unwrap()) == 2);
    f.update("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS 100");
    let mut owner = c.store(&f.db, support::fixed());
    assert!(Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .tick(&mut owner)
        .is_err());
    assert!(matches!(
        store.execute(Input::HighWater {
            principal,
            queue: QUEUE
        }),
        Err(Error::Disconnected)
    ));
}

#[test]
fn confirmed_retirement_releases_the_serving_slot_before_replacement() {
    let cluster = support::Cluster::new();
    let mut observer = cluster.store("postgres", support::fixed());
    // Twelve serving + one maintenance fills every non-superuser slot in the
    // qualified 16-connection cluster (three slots remain reserved).
    let mut serving: Vec<_> = (0..12)
        .map(|_| cluster.serving("postgres", support::fixed()))
        .collect();
    for _ in 0..20 {
        serving
            .pop()
            .unwrap()
            .close_confirmed(&mut observer)
            .unwrap();
        serving.push(cluster.serving("postgres", support::fixed()));
    }
    for store in serving {
        store.close_confirmed(&mut observer).unwrap();
    }
}
