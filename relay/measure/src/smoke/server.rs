use super::*;
use sigrelay_relay_interface::rate::{Ledger, Policy, RECLAIM_INTERVAL};
pub(super) struct LocalServer {
    pub address: std::net::SocketAddr,
    pub cert: rustls::pki_types::CertificateDer<'static>,
    stop: Arc<AtomicBool>,
    sockets: Arc<Mutex<Vec<TcpStream>>>,
    join: Option<std::thread::JoinHandle<Result<(), Error>>>,
    controls: std::sync::mpsc::Sender<Control>,
    expiry: std::sync::mpsc::Sender<std::sync::mpsc::Sender<bool>>,
}
enum Control {
    Device(usize, Option<u64>, std::sync::mpsc::Sender<bool>),
}
impl LocalServer {
    pub fn control(&self, index: usize, generation: Option<u64>) -> bool {
        let (tx, rx) = std::sync::mpsc::channel();
        if self
            .controls
            .send(Control::Device(index, generation, tx))
            .is_err()
        {
            return false;
        }
        rx.recv_timeout(Duration::from_secs(10)).unwrap_or(false)
    }

    pub fn shutdown(&mut self) -> Result<(), Error> {
        self.stop.store(true, Ordering::SeqCst);
        for socket in self
            .sockets
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
        {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
        let outcome = match self.join.take() {
            Some(join) => join.join().map_err(|_| Error::Disconnected).and_then(|r| r),
            None => Ok(()),
        };
        outcome?;
        if TcpStream::connect_timeout(&self.address, Duration::from_millis(500)).is_ok() {
            return Err(Error::Disconnected);
        }
        Ok(())
    }

    pub fn expire(&self) -> Result<bool, Error> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.expiry.send(tx).map_err(|_| Error::Disconnected)?;
        rx.recv_timeout(Duration::from_secs(30))
            .map_err(|_| Error::Disconnected)
    }
    pub fn start(public: Public, backend: backend::Backend) -> Result<Self, Error> {
        Self::start_with_interval(public, backend, Duration::from_secs(30))
    }

    pub(super) fn start_with_interval(
        public: Public,
        mut backend: backend::Backend,
        interval: Duration,
    ) -> Result<Self, Error> {
        let (tls, _, cert) = crate::tls_config::configs()?;
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
            .map_err(|_| Error::Disconnected)?;
        let address = listener.local_addr().map_err(|_| Error::Disconnected)?;
        listener
            .set_nonblocking(true)
            .map_err(|_| Error::Disconnected)?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let sockets = Arc::new(Mutex::new(Vec::new()));
        let owned = sockets.clone();
        let (expiry, commands) = std::sync::mpsc::channel::<std::sync::mpsc::Sender<bool>>();
        let (controls, control_rx) = std::sync::mpsc::channel();
        let limits = fixture_ledger()?;
        let join = std::thread::spawn(move || -> Result<_, Error> {
            let mut workers: Vec<std::thread::JoinHandle<Result<backend::Port, Error>>> =
                Vec::new();
            let mut last = std::time::Instant::now();
            let result = (|| -> Result<(), Error> {
                while !flag.load(Ordering::SeqCst) {
                    reap_finished(&mut workers, &mut backend, &limits)?;
                    // Seventeen slots: twelve serving, two maintenance/control,
                    // and three reserved for the bootstrap superuser.
                    // Joining a TCP worker alone does not confirm PostgreSQL session
                    // retirement. Reap and confirm the old backend before slot reuse.

                    if let Ok(Control::Device(index, generation, reply)) = control_rx.try_recv() {
                        let _ = reply.send(backend.control(index, generation).is_ok());
                    }
                    if let Ok(reply) = commands.try_recv() {
                        let empty = backend.expire()?;
                        reply.send(empty).map_err(|_| Error::Disconnected)?;
                    }
                    if last.elapsed() >= interval && !backend.tick()? {
                        last = std::time::Instant::now();
                    }
                    if workers.len() >= 12 {
                        std::thread::sleep(Duration::from_millis(2));
                        continue;
                    }
                    match listener.accept() {
                        Ok((socket, _)) => {
                            let accepted = LoginStart::now()?;
                            owned
                                .lock()
                                .map_err(|_| Error::Disconnected)?
                                .push(socket.try_clone().map_err(|_| Error::Disconnected)?);
                            workers.push(connection(
                                socket,
                                &backend,
                                tls.clone(),
                                public.clone(),
                                limits.clone(),
                                accepted,
                            )?);
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(2))
                        }
                        Err(_) => return Err(Error::Disconnected),
                    }
                }
                Ok(())
            })();
            // Close all serving sockets and reap every worker on success or error.
            let mut result = result;
            for socket in owned.lock().unwrap_or_else(|p| p.into_inner()).iter() {
                let _ = socket.shutdown(std::net::Shutdown::Both);
            }
            for worker in workers {
                let retired = worker
                    .join()
                    .map_err(|_| Error::Disconnected)
                    .and_then(|r| r)
                    .and_then(|port| backend.retire(port));
                if result.is_ok() {
                    result = retired;
                }
            }
            result
        });
        Ok(Self {
            address,
            cert,
            stop,
            sockets,
            join: Some(join),
            expiry,
            controls,
        })
    }
}
impl Drop for LocalServer {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

/// One rate ledger for this serving process, shared by every accepted connection (V2-META-012). This labelled
/// fixture host's scenarios reconnect and log each synthetic device in about once per two-second cell, more often
/// than the service ceiling of 6 per 60 s, and its registered stream cells send 21 per second on one route, above
/// the route ceilings of 120 per 60 s and 3,000 per 3,600 s. So its login and route ceilings are lifted;
/// relay/edge, relay/conformance and relay/postgres test them. The account windows keep their service values
/// (docs/relay-service-policy.md).
fn fixture_ledger() -> Result<Arc<Ledger>, Error> {
    let mut policy = Policy::service();
    for window in policy
        .login
        .windows
        .iter_mut()
        .chain(policy.route.windows.iter_mut())
    {
        window.limit = u32::MAX;
    }
    let clock = Box::new(sigrelay_relay_edge::clock::HostElapsed);
    let ledger = Arc::new(Ledger::new(policy, clock)?);
    Ledger::spawn_reclaimer(&ledger, RECLAIM_INTERVAL)?;
    Ok(ledger)
}

fn connection(
    socket: TcpStream,
    backend: &backend::Backend,
    tls: Arc<rustls::ServerConfig>,
    public: Public,
    limits: Arc<Ledger>,
    accepted: LoginStart,
) -> Result<std::thread::JoinHandle<Result<backend::Port, Error>>, Error> {
    let (mut store, mut events) = backend.connection()?;
    let time = backend.clock();
    Ok(std::thread::spawn(move || -> Result<_, Error> {
        let mut c = Connection::new(
            rustls::ServerConnection::new(tls).map_err(|_| Error::Disconnected)?,
            limits,
        );
        c.accepted_at(accepted)?;
        let _ = c.serve(socket, || time.now(), &public, &mut store, &mut events);
        Ok(store)
    }))
}

/// Every loop pass, also while idle: retire finished workers and drop aged-out rate debits and idle keys
/// (V2-META-010).
fn reap_finished(
    workers: &mut Vec<std::thread::JoinHandle<Result<backend::Port, Error>>>,
    backend: &mut backend::Backend,
    limits: &Ledger,
) -> Result<(), Error> {
    limits.reclaim();
    let mut i = 0usize;
    while i < workers.len() {
        if workers.get(i).ok_or(Error::Rejected)?.is_finished() {
            backend.retire(
                workers
                    .swap_remove(i)
                    .join()
                    .map_err(|_| Error::Disconnected)??,
            )?;
        } else {
            i = i.checked_add(1).ok_or(Error::Rejected)?;
        }
    }
    Ok(())
}
