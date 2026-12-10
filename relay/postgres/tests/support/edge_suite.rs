// Included only as a module of the PROTO conformance binary.
use super::*;
#[path = "device_outage.rs"]
mod device_outage;
#[path = "tls.rs"]
mod fixture;
use rustls::{
    pki_types::{CertificateDer, ServerName},
    ServerConnection,
};
use sigrelay_crypto::login::client::open_challenge;
use sigrelay_native::transport::Transport;
use sigrelay_relay_edge::{clock::LoginDeadline, Connection, DeviceKeys, Devices};
use std::time::Duration;
use support::listener;
struct Live {
    cluster: Arc<support::Cluster>,
    db: String,
    pins: Arc<DeviceKeys>,
    enabled: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
    enrollment: Arc<std::sync::Mutex<AuthorityId>>,
}
impl Devices for Live {
    fn current(&self, device: [u8; 32]) -> Result<DeviceKeys, Error> {
        if device != P_DEVICE {
            return Err(Error::Rejected);
        }
        let mut value = (*self.pins).clone();
        let mut sql = self
            .cluster
            .try_serving_sql(&self.db)
            .map_err(|_| Error::Disconnected)?;
        let row = sql
            .query_opt(
                "SELECT generation,enrollment FROM relay.devices WHERE device=$1 AND enabled",
                &[&&device[..]],
            )
            .map_err(|_| Error::Disconnected)?
            .ok_or(Error::Rejected)?;
        value.0.generation = row.get::<_, i64>(0) as u64;
        value.0.enrollment = row
            .get::<_, &[u8]>(1)
            .try_into()
            .map_err(|_| Error::Rejected)?;
        Ok(value)
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        deadline.check()?;
        // The pre-MD TLS suite supplies fixture pins and observes its controls
        // in memory for Login. Established authority still comes from SQL.
        // At the MD join, restore coverage that disabling a device in SQL
        // prevents Login. The lookup there must honor the same elapsed deadline.
        if device != P_DEVICE || !self.enabled.load(Ordering::SeqCst) {
            return Err(Error::Rejected);
        }
        let mut value = (*self.pins).clone();
        value.0.generation = self.generation.load(Ordering::SeqCst);
        value.0.enrollment = *self.enrollment.lock().map_err(|_| Error::Disconnected)?;
        Ok(value)
    }
    fn admit(&self, _: Principal, _: [u8; 32]) -> Result<(), Error> {
        // Store checks the exact sender grant after acquiring its serving permit.
        Ok(())
    }
}
struct Cadence {
    wake: sigrelay_relay_postgres::events::Wakeups,
    interval: Duration,
}
impl sigrelay_relay_edge::http::Events for Cadence {
    fn wait(&mut self, max_wait: Duration) -> Result<sigrelay_relay_edge::http::Wake, Error> {
        sigrelay_relay_edge::http::Events::wait(&mut self.wake, max_wait)
    }
    fn liveness_interval(&self) -> Duration {
        self.interval
    }
}
struct T {
    f: F,
    enrollment: Arc<std::sync::Mutex<AuthorityId>>,
    enabled: Arc<AtomicBool>,
    address: std::net::SocketAddr,
    cert: CertificateDer<'static>,
    port_guard: listener::PortGuard,
    stop: Arc<AtomicBool>,
    join: Option<std::thread::JoinHandle<()>>,
}
impl T {
    fn new(cluster: Arc<support::Cluster>, i: u64) -> Self {
        Self::with_interval(cluster, i, Duration::from_secs(30))
    }
    fn with_interval(cluster: Arc<support::Cluster>, i: u64, interval: Duration) -> Self {
        Self::with_limits(cluster, i, interval, None)
    }
    /// A fixture process serving under `limits` (unmetered when `None`), shared by every accepted connection.
    fn with_limits(
        cluster: Arc<support::Cluster>,
        i: u64,
        interval: Duration,
        limits: Option<Arc<sigrelay_relay_interface::rate::Ledger>>,
    ) -> Self {
        Self::from_fixture(F::new(cluster, i), interval, limits)
    }

    fn from_fixture(
        mut f: F,
        interval: Duration,
        limits: Option<Arc<sigrelay_relay_interface::rate::Ledger>>,
    ) -> Self {
        if let Some(limits) = limits {
            f.limits = limits;
        }
        let (config, _, cert) = fixture::configs();
        let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let port_guard = listener::PortGuard::new(&listener);
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let cluster = f.cluster.clone();
        let db = f.db.clone();
        let clock = f.clock.clone();
        let enabled = Arc::new(AtomicBool::new(true));
        let login_enabled = enabled.clone();
        let generation = f.live_generation.clone();
        let pins = Arc::new(fixture::Device::new().current(P_DEVICE).unwrap());
        let enrollment = Arc::new(std::sync::Mutex::new(
            f.store().bind_enrollment(pins.0).unwrap().enrollment,
        ));
        let login_enrollment = enrollment.clone();
        // Startup attaches each worker to the same fail-closed maintenance permit.
        let maintenance = f.maintenance.clone();
        // One rate ledger for this fixture process, shared by every accepted connection (V2-META-012).
        let limits = f.limits.clone();
        let join = std::thread::spawn(move || {
            let mut workers = Vec::new();
            while !flag.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((socket, _)) => {
                        let config = config.clone();
                        let devices = Live {
                            cluster: cluster.clone(),
                            db: db.clone(),
                            pins: pins.clone(),
                            enabled: login_enabled.clone(),
                            generation: generation.clone(),
                            enrollment: login_enrollment.clone(),
                        };
                        let clock = clock.clone();
                        let app_clock = clock.clone();
                        let mut store = cluster
                            .attached(
                                &maintenance,
                                &db,
                                Arc::new(move || app_clock.load(Ordering::SeqCst)),
                            )
                            .unwrap();
                        let limits = limits.clone();
                        workers.push(std::thread::spawn(move || {
                            let mut c =
                                Connection::new(ServerConnection::new(config).unwrap(), limits);
                            let mut events = Cadence {
                                wake: store.events().unwrap(),
                                interval,
                            };
                            let _ = c.serve(
                                socket,
                                || clock.load(Ordering::SeqCst),
                                &devices,
                                &mut store,
                                &mut events,
                            );
                        }));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5))
                    }
                    Err(_) => panic!("loopback accept failed"),
                }
            }
            for w in workers {
                w.join().unwrap();
            }
        });
        Self {
            f,
            enrollment,
            enabled,
            address,
            cert,
            port_guard,
            stop,
            join: Some(join),
        }
    }
}
impl Drop for T {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.join.take().unwrap().join().unwrap();
        self.port_guard.assert_closed(self.address);
    }
}
impl Fixture for T {
    type Port = Transport;
    fn port(&self) -> Transport {
        let mut p = Transport::new(
            self.address,
            ServerName::try_from("localhost").unwrap(),
            self.cert.clone(),
        )
        .unwrap();
        self.login(&mut p);
        p
    }
    fn login(&self, p: &mut Transport) {
        let r = suite::request(
            Operation::LoginChallenge,
            &[&suite::reference(0x9607, P_DEVICE)],
        );
        let response = p.exchange(Request::decode(MESSAGES, &r).unwrap()).unwrap();
        let d = fixture::Device::new();
        let (_, share, auth) = d.current(P_DEVICE).unwrap();
        let proof = open_challenge(&response.as_bytes()[96..], &share, &d.key, 100, boundary())
            .unwrap()
            .proof(&d.signer, &auth, &p.exporter().unwrap(), 100, boundary())
            .unwrap();
        let r = suite::request(Operation::Login, &[&proof]);
        let response = p.exchange(Request::decode(MESSAGES, &r).unwrap()).unwrap();
        assert!(response.as_bytes()[88..90] == 0x9200u16.to_be_bytes());
    }
    fn enabled(&self, v: bool) {
        if !v {
            self.enabled.store(false, Ordering::SeqCst);
        }
        self.f.enabled(v);
        if v {
            let principal = Principal {
                account: P_ACCOUNT,
                device: P_DEVICE,
                generation: self.f.live_generation.load(Ordering::SeqCst),
                enrollment: [0; 16],
            };
            *self.enrollment.lock().unwrap() = self
                .f
                .store()
                .bind_enrollment(principal)
                .unwrap()
                .enrollment;
            self.enabled.store(true, Ordering::SeqCst);
        }
    }
    fn generation(&self, v: u64) {
        self.f.generation(v)
    }
    fn enrolled_after(&self, v: u64) {
        self.f.enrolled_after(v)
    }
    fn eligible(&self, v: bool) {
        self.f.eligible(v)
    }
    fn currency(&self, v: [u64; 2]) {
        self.f.currency(v)
    }
    fn clock(&self, v: u64) {
        self.f.clock(v)
    }
    fn messaging(&self, v: bool) {
        self.f.messaging(v)
    }
    fn foreign_route(&self) -> [u8; 32] {
        self.f.foreign_route()
    }
}
#[test]
fn shared_suite_postgres_through_real_tls_edge() {
    let c = Arc::new(support::Cluster::initialized());
    let n = AtomicU64::new(0);
    suite::run(|| {
        T::with_interval(
            c.clone(),
            n.fetch_add(1, Ordering::SeqCst),
            Duration::from_millis(100),
        )
    });
}

#[test]
fn signed_bootstrap_postgres_through_real_tls_edge() {
    let (f, signed) = marker_pages::prepared(None);
    let t = T::from_fixture(f, Duration::from_millis(100), None);
    signed_bootstrap::reader::serve(
        || t.port(),
        &signed,
        |envelope| {
            signed_bootstrap::reader::append_from_peer(
                &mut t.f.store(),
                &signed,
                envelope,
                signed_bootstrap::reader::peer(),
            )
        },
    );
    let mirror = marker_pages::mirror_at(&mut t.f.store(), signed_bootstrap::END + 1);
    assert_eq!(mirror[2], signed.markers[1]);
    assert_eq!(mirror[3], signed.item);
}

/// QUOTA-2: the route limit through the real edge and TLS, on PostgreSQL, across connections.
#[test]
fn route_limit_postgres_through_real_tls_edge() {
    let clock = sigrelay_relay_conformance::limits::ManualClock::default();
    let t = T::with_limits(
        Arc::new(support::Cluster::initialized()),
        0,
        Duration::from_millis(100),
        Some(sigrelay_relay_conformance::limits::route_limited(&clock)),
    );
    suite::route_limits(&t, &clock);
}

/// RELAY-A6B fixtures (`suite::a6b`) through the real edge and TLS, on PostgreSQL.
fn limited(clock: &sigrelay_relay_conformance::limits::ManualClock) -> T {
    T::with_limits(
        Arc::new(support::Cluster::initialized()),
        0,
        Duration::from_millis(100),
        Some(sigrelay_relay_conformance::limits::route_limited(clock)),
    )
}
#[test]
fn f1_fresh_bad_digest_postgres_through_real_tls_edge() {
    let clock = sigrelay_relay_conformance::limits::ManualClock::default();
    suite::a6b::fresh_bad_digest(&limited(&clock), &clock);
}
#[test]
fn f4_fresh_wrong_slot_postgres_through_real_tls_edge() {
    let clock = sigrelay_relay_conformance::limits::ManualClock::default();
    suite::a6b::fresh_wrong_slot(&limited(&clock), &clock);
}
#[test]
fn f6_cursor_pairs_postgres_through_real_tls_edge() {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    suite::a6b::cursor_pairs(&t);
}
#[test]
fn f6_cursor_pairs_below_a_marker_postgres_through_real_tls_edge() {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    t.f.update("UPDATE relay.directions SET seq=3,ordinal=2");
    suite::a6b::cursor_pairs_below_a_marker(&t);
}

/// The first push of `stream`, or its error: `next_page` may first return `None` (a bounded idle poll) any number
/// of times within `bound`.
fn first_push(
    p: &mut Transport,
    stream: StreamId,
    bound: Duration,
) -> Result<Option<Response>, Error> {
    let start = std::time::Instant::now();
    loop {
        match p.next_page(stream) {
            Ok(None) if start.elapsed() < bound => {}
            other => return other,
        }
    }
}
/// An idle subscription pushes nothing (V2-RELAY-039, RELAY-A6B): poll a few times, which also lets the edge run
/// its first FETCH (binding the wake source) before the caller acts.
fn idle(p: &mut Transport, stream: StreamId) {
    for _ in 0..3 {
        assert!(p.next_page(stream).unwrap().is_none());
    }
}
#[test]
fn foreign_admission_emits_no_tls_subscription_page() {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    regressions::provision_foreign(&t.f);
    let mut subscriber = t.port();
    let request = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
    let stream = subscriber
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    idle(&mut subscriber, stream);
    let (send, receive) = std::sync::mpsc::channel();
    let child = std::thread::spawn(move || {
        let page = first_push(&mut subscriber, stream, Duration::from_secs(10));
        send.send(page).unwrap();
        subscriber.cancel(stream);
    });
    regressions::foreign_submit(&mut t.f.store());
    t.f.control().generation_changed([96; 32], 3).unwrap();
    t.f.control().device_removed([96; 32]).unwrap();
    assert!(
        matches!(
            receive.recv_timeout(Duration::from_millis(500)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ),
        "foreign admission leaked a TLS page"
    );
    suite::submit(&mut t.f.port(), 1);
    let page = receive
        .recv_timeout(Duration::from_secs(3))
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(suite::entries(page.as_bytes()).len() >= 3);
    child.join().unwrap();
}

/// A stale enrollment, a same-sender ungranted route and an unknown route
/// share the held-gate refusal and the healthy-gate rejection.
#[test]
fn a_held_gate_answers_try_later_and_changes_nothing() {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    let mut stale_held = t.port();
    let mut stale_healthy = t.port();
    let recipient = [95; 32];
    let forward = Direction {
        route: [93; 32],
        queue: [91; 32],
        sender: P_ACCOUNT,
        recipient,
        retention_ms: 86_400_000,
        context: [5; 32],
        item: [6; 48],
        key_id: [7; 32],
        indices: [0; 2],
        direction: 0x8300,
    };
    let reverse = Direction {
        route: [94; 32],
        queue: [92; 32],
        sender: recipient,
        recipient: P_ACCOUNT,
        context: [8; 32],
        direction: 0x8301,
        ..forward
    };
    let recipient_device = Device {
        device: [96; 32],
        account: recipient,
        generation: 2,
        enrolled_after: 0,
    };
    let sibling_device = Device {
        device: [97; 32],
        account: P_ACCOUNT,
        ..recipient_device
    };
    t.f.store_unchecked()
        .provision_pair((&forward, &recipient_device), (&reverse, &sibling_device))
        .unwrap();
    t.enabled(false);
    t.enabled(true);
    let mut fresh = t.port();
    let hold = t.f.maintenance.gate().request().unwrap();
    let ungranted = [forward.route, [0x73; 32]].map(|route| {
        suite::request(
            Operation::Submit,
            &[&suite::reference(0x9600, route), &suite::envelope(1)],
        )
    });
    let compare = |stale: &mut Transport, fresh: &mut Transport, refusal: [u8; 4]| {
        assert_eq!(&suite::submit(stale, 1)[88..], &refusal);
        for request in &ungranted {
            assert_eq!(&suite::exchange(fresh, request)[88..], &refusal);
        }
    };
    compare(&mut stale_held, &mut fresh, [0x92, 0x03, 0, 0]);
    drop(hold);
    compare(&mut stale_healthy, &mut fresh, [0x92, 0x04, 0, 0]);
    // Login on the same connection can succeed only after invalidation.
    t.login(&mut stale_held);
    let admitted = suite::submit(&mut fresh, 1);
    let result = &suite::entries(&admitted)[0][16..];
    assert_eq!(result[8..10], 0x9201u16.to_be_bytes());
    assert_eq!(result[12..20], 1u64.to_be_bytes(), "no earlier admission");
}
#[test]
fn same_generation_reenrollment_requires_fresh_tls_login() {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    let mut stale = t.port();
    let original = suite::submit(&mut stale, 1);
    control_regressions::assert_admitted(&original, 1, 1);
    t.enabled(false);
    t.enabled(true);
    assert_eq!(&suite::submit(&mut stale, 1)[88..], &[0x92, 0x04, 0, 0]);
    let mut fresh = t.port();
    assert_eq!(suite::high_water(&mut fresh), [2, 1, 1, 1, 0]);
    assert!(suite::submit(&mut fresh, 1) == original);
    control_regressions::assert_admitted(&suite::submit(&mut fresh, 2), 2, 2);
}

/// RWO-SOL-01 through the real edge (V2-RELAY-022): a canceled wait for the serving advisory lock answers container
/// TRY_LATER with no entries; the live session stays usable and the same send is then the queue's first message.
#[test]
fn a_canceled_lock_wait_answers_try_later_through_the_edge() {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    let mut p = t.port();
    let mut holder = t.f.cluster.sql(&t.f.db);
    let mut lock = holder.transaction().unwrap();
    lock.query("SELECT pg_advisory_xact_lock(684614)", &[])
        .unwrap();
    let sender = std::thread::spawn(move || (suite::submit(&mut p, 1), p));
    let mut sql = t.f.cluster.sql(&t.f.db);
    let pid = super::write_outcomes::lock_waiter(&mut sql);
    sql.execute("SELECT pg_cancel_backend($1)", &[&pid])
        .unwrap();
    let (refused, mut p) = sender.join().unwrap();
    lock.commit().unwrap();
    assert_eq!(refused[88..92], [0x92, 0x03, 0, 0], "TRY_LATER, no entries");
    let admitted = suite::submit(&mut p, 1);
    let result = &suite::entries(&admitted)[0][16..];
    assert_eq!(result[8..10], 0x9201u16.to_be_bytes());
    assert_eq!(result[12..20], 1u64.to_be_bytes(), "no earlier admission");
}
fn control_ends_stream_promptly(remove: bool) {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    let mut subscriber = t.port();
    let request = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
    let stream = subscriber
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    idle(&mut subscriber, stream);
    let (send, receive) = std::sync::mpsc::channel();
    let child = std::thread::spawn(move || {
        let refused = first_push(&mut subscriber, stream, Duration::from_secs(10))
            .unwrap()
            .unwrap();
        assert!(refused.as_bytes()[88..90] != 0x9200u16.to_be_bytes());
        assert!(matches!(
            subscriber.next_page(stream),
            Err(Error::StreamEnded)
        ));
        send.send(()).unwrap();
    });
    if remove {
        t.f.control().device_removed(P_DEVICE).unwrap();
    } else {
        t.f.control().generation_changed(P_DEVICE, 3).unwrap();
    }
    receive.recv_timeout(Duration::from_secs(3)).unwrap();
    child.join().unwrap();
}
#[test]
fn generation_wake_ends_tls_stream_before_thirty_second_heartbeat() {
    control_ends_stream_promptly(false);
}
#[test]
fn removal_wake_ends_tls_stream_before_thirty_second_heartbeat() {
    control_ends_stream_promptly(true);
}
