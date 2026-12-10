//! Adapter-generic real-edge/native TLS driver. A backend owns a fresh namespace,
//! I2 lookup, storage ports and control-plane hooks; the driver owns connections.
use super::*;
use sigrelay_native::transport::Transport;
use sigrelay_relay_conformance::suite::{self, Fixture};
use sigrelay_relay_interface::RelayPort;
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

pub(super) trait Backend: Devices + Clone + Send + 'static {
    type Store: Storage;
    fn storage(&self, fetches: Arc<AtomicUsize>) -> Self::Store;
    fn enabled(&self, v: bool);
    fn generation(&self, v: u64);
    fn enrolled_after(&self, v: u64);
    fn eligible(&self, v: bool);
    fn currency(&self, v: [u64; 2]);
    fn clock(&self, v: u64);
    fn messaging(&self, v: bool);
    fn foreign_route(&self) -> [u8; 32];
}
type Event = Arc<(std::sync::Mutex<u64>, std::sync::Condvar)>;
fn notify(event: &Event) {
    let (pending, wake) = &**event;
    *pending.lock().unwrap() += 1;
    wake.notify_all();
}
struct Notifying<S>(S, Event);
impl<S: Storage> Storage for Notifying<S> {
    fn check_page_authority(
        &mut self,
        r: sigrelay_relay_interface::storage::Read,
        grant: Option<sigrelay_relay_interface::storage::AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        self.0.check_page_authority(r, grant, first)
    }

    fn read_page(
        &mut self,
        r: sigrelay_relay_interface::storage::Read,
        grant: &mut Option<sigrelay_relay_interface::storage::AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        self.0.read_page(r, grant)
    }

    fn execute(&mut self, input: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        let append = matches!(input, Input::Submit(_));
        let result = self.0.execute(input);
        if append && result.is_ok() {
            notify(&self.1);
        }
        result
    }
}
struct Wake {
    event: Event,
    interval: Duration,
    seen: u64,
    waits: Arc<AtomicUsize>,
}
impl http::Events for Wake {
    fn wait(&mut self, max_wait: Duration) -> Result<http::Wake, Error> {
        self.waits.fetch_add(1, Ordering::SeqCst);
        let (pending, wake) = &*self.event;
        let (pending, _) = wake
            .wait_timeout_while(pending.lock().unwrap(), max_wait, |pending| {
                *pending == self.seen
            })
            .unwrap();
        let result = if *pending != self.seen {
            http::Wake::Event
        } else {
            http::Wake::Timeout
        };
        self.seen = *pending;
        Ok(result)
    }
    fn liveness_interval(&self) -> Duration {
        self.interval
    }
}
pub(super) struct F<B: Backend> {
    backend: B,
    event: Event,
    pub(super) fetches: Arc<AtomicUsize>,
    pub(super) waits: Arc<AtomicUsize>,
    pub(super) address: std::net::SocketAddr,
    cert: CertificateDer<'static>,
    accept: Option<std::thread::JoinHandle<()>>,
    stopped: Arc<std::sync::atomic::AtomicBool>,
}
impl<B: Backend> F<B> {
    pub(super) fn new(backend: B) -> Self {
        Self::with_interval(backend, Duration::from_millis(100))
    }
    pub(super) fn with_interval(backend: B, interval: Duration) -> Self {
        Self::with_limits(
            backend,
            interval,
            sigrelay_relay_conformance::limits::unmetered(),
        )
    }
    /// A fixture process serving under `limits`, shared by every connection it accepts (V2-META-012).
    pub(super) fn with_limits(backend: B, interval: Duration, limits: Arc<Ledger>) -> Self {
        let event = Arc::new((std::sync::Mutex::new(0), std::sync::Condvar::new()));
        let signal = event.clone();
        let fetches = Arc::new(AtomicUsize::new(0));
        let queries = fetches.clone();
        let waits = Arc::new(AtomicUsize::new(0));
        let wait_count = waits.clone();
        let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let (config, _, cert) = configs();
        let stopped = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop = stopped.clone();
        let m = backend.clone();
        let accept = std::thread::spawn(move || {
            let mut workers = Vec::new();
            while !stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((socket, _)) => {
                        let config = config.clone();
                        let backend = m.clone();
                        let event = signal.clone();
                        let fetches = queries.clone();
                        let waits = wait_count.clone();
                        let seen = *event.0.lock().unwrap();
                        let limits = limits.clone();
                        workers.push(std::thread::spawn(move || {
                            let mut c =
                                Connection::new(ServerConnection::new(config).unwrap(), limits);
                            let _ = c.serve(
                                socket,
                                || 102,
                                &backend,
                                &mut Notifying(backend.storage(fetches), event.clone()),
                                &mut Wake {
                                    event,
                                    interval,
                                    seen,
                                    waits,
                                },
                            );
                            assert!(c.session.is_none() && c.pending.is_none());
                        }));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5))
                    }
                    Err(_) => panic!("loopback accept failed"),
                }
            }
            for worker in workers {
                worker.join().unwrap();
            }
        });
        Self {
            backend,
            event,
            fetches,
            waits,
            address,
            cert,
            accept: Some(accept),
            stopped,
        }
    }
}
impl<B: Backend> Drop for F<B> {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::SeqCst);
        self.accept.take().unwrap().join().unwrap();
    }
}
impl<B: Backend> F<B> {
    /// A connected port that has not logged in.
    pub(super) fn transport(&self) -> Transport {
        Transport::new(
            self.address,
            ServerName::try_from("localhost").unwrap(),
            self.cert.clone(),
        )
        .unwrap()
    }
}
impl<B: Backend> Fixture for F<B> {
    type Port = Transport;
    fn port(&self) -> Transport {
        let mut p = self.transport();
        self.login(&mut p);
        p
    }
    fn login(&self, p: &mut Transport) {
        let r = suite::request(
            Operation::LoginChallenge,
            &[&suite::reference(0x9607, [1; 32])],
        );
        let response = p.exchange(Request::decode(MESSAGES, &r).unwrap()).unwrap();
        let d = Device::new();
        let (_, share, auth) = d.current([1; 32]).unwrap();
        let proof = open_challenge(&response.as_bytes()[96..], &share, &d.key, 103, boundary())
            .unwrap()
            .proof(&d.signer, &auth, &p.exporter().unwrap(), 103, boundary())
            .unwrap();
        let r = suite::request(Operation::Login, &[&proof]);
        let response = p.exchange(Request::decode(MESSAGES, &r).unwrap()).unwrap();
        assert!(response.as_bytes()[88..90] == 0x9200u16.to_be_bytes());
    }
    fn enabled(&self, v: bool) {
        self.backend.enabled(v);
        notify(&self.event);
    }
    fn generation(&self, v: u64) {
        self.backend.generation(v);
        notify(&self.event);
    }
    fn enrolled_after(&self, v: u64) {
        self.backend.enrolled_after(v);
    }
    fn eligible(&self, v: bool) {
        self.backend.eligible(v);
    }
    fn currency(&self, v: [u64; 2]) {
        self.backend.currency(v);
    }
    fn clock(&self, v: u64) {
        self.backend.clock(v);
    }
    fn messaging(&self, v: bool) {
        self.backend.messaging(v);
    }
    fn foreign_route(&self) -> [u8; 32] {
        self.backend.foreign_route()
    }
}
