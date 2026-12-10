use super::*;
use sigrelay_relay_interface::rate::{Ledger, Policy, RECLAIM_INTERVAL};
use std::sync::Mutex;
type Worker = (u64, std::thread::JoinHandle<Result<Store, Error>>);
type Sockets = Arc<Mutex<Vec<(u64, TcpStream)>>>;
pub(super) struct Server {
    address: std::net::SocketAddr,
    stop: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    sockets: Sockets,
    join: Option<std::thread::JoinHandle<Result<(), Error>>>,
}
struct Serving {
    listener: TcpListener,
    tls: Arc<rustls::ServerConfig>,
    public: Arc<Public>,
    database: Database,
    observer: Store,
    maintenance: Maintenance,
    stop: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    sockets: Sockets,
    workers: Vec<Worker>,
    /// The process's one rate ledger, shared by every accepted connection (V2-META-012).
    limits: Arc<Ledger>,
}
fn shutdown(sockets: &Sockets) {
    for (_, socket) in sockets.lock().unwrap_or_else(|p| p.into_inner()).iter() {
        let _ = socket.shutdown(std::net::Shutdown::Both);
    }
}
impl Serving {
    fn reap(&mut self) -> Result<(), Error> {
        // Every loop pass, also while idle: drop aged-out rate debits and idle keys (V2-META-010).
        self.limits.reclaim();
        let mut i = 0;
        while i < self.workers.len() {
            if self.workers.get(i).ok_or(Error::Rejected)?.1.is_finished() {
                let (id, join) = self.workers.swap_remove(i);
                // Remove only the finished worker's shutdown handle: the cap is live slots.
                self.sockets
                    .lock()
                    .map_err(|_| Error::Disconnected)?
                    .retain(|(n, _)| *n != id);
                join.join()
                    .map_err(|_| Error::Disconnected)??
                    .close_confirmed(&mut self.observer)?;
            } else {
                i = i.checked_add(1).ok_or(Error::Rejected)?;
            }
        }
        Ok(())
    }
    fn accept(&mut self, socket: TcpStream, id: u64, accepted: LoginStart) -> Result<(), Error> {
        // A fifth live connection ends this bounded baseline visibly to its supervisor.
        if self.workers.len() >= 4 {
            return Err(Error::Rejected);
        }
        let mut store = self.database.gated(&self.maintenance, "relay_serving")?;
        let mut events = store.events()?;
        self.sockets
            .lock()
            .map_err(|_| Error::Disconnected)?
            .push((id, socket.try_clone().map_err(|_| Error::Disconnected)?));
        let tls = self.tls.clone();
        let public = self.public.clone();
        let limits = self.limits.clone();
        self.workers.push((
            id,
            std::thread::spawn(move || {
                let mut connection = Connection::new(
                    rustls::ServerConnection::new(tls).map_err(|_| Error::Rejected)?,
                    limits,
                );
                connection.accepted_at(accepted)?;
                let _ = connection.serve(socket, clock, &*public, &mut store, &mut events);
                Ok(store)
            }),
        ));
        Ok(())
    }
    fn run(mut self) -> Result<(), Error> {
        let start = std::time::Instant::now();
        let mut last = start;
        let mut serial = 0u64;
        let result = (|| {
            while !self.stop.load(Ordering::SeqCst) {
                if start.elapsed() >= sigrelay_session_public::SESSION_WINDOW {
                    return Err(Error::Disconnected);
                }
                self.reap()?;
                if last.elapsed() >= Duration::from_secs(30) {
                    self.maintenance.tick(&mut self.observer)?;
                    last = std::time::Instant::now();
                }
                match self.listener.accept() {
                    Ok((socket, _)) => {
                        let accepted = LoginStart::now()?;
                        serial = serial.checked_add(1).ok_or(Error::Rejected)?;
                        self.accept(socket, serial, accepted)?;
                    }
                    Err(e)
                        if [
                            std::io::ErrorKind::WouldBlock,
                            std::io::ErrorKind::Interrupted,
                        ]
                        .contains(&e.kind()) => {}
                    Err(_) => return Err(Error::Disconnected),
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Ok(())
        })();
        // Wake a supervisor stalled on its private control pipe even on fatal exit.
        self.finished.store(true, Ordering::SeqCst);
        drop(self.listener);
        shutdown(&self.sockets);
        let mut outcome = result;
        for (_, join) in self.workers {
            let retired = join
                .join()
                .map_err(|_| Error::Disconnected)
                .and_then(|r| r)
                .and_then(|s| s.close_confirmed(&mut self.observer));
            if outcome.is_ok() {
                outcome = retired;
            }
        }
        outcome
    }
}
impl Server {
    pub fn start(
        listener: TcpListener,
        tls: Arc<rustls::ServerConfig>,
        public: Arc<Public>,
        database: Database,
        observer: Store,
        maintenance: Maintenance,
    ) -> Result<Self, Error> {
        listener
            .set_nonblocking(true)
            .map_err(|_| Error::Disconnected)?;
        let address = listener.local_addr().map_err(|_| Error::Disconnected)?;
        let stop = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let sockets = Arc::new(Mutex::new(Vec::new()));
        let limits = Arc::new(Ledger::new(
            Policy::service(),
            Box::new(sigrelay_relay_edge::clock::HostElapsed),
        )?);
        Ledger::spawn_reclaimer(&limits, RECLAIM_INTERVAL)?;
        let serving = Serving {
            listener,
            tls,
            public,
            database,
            observer,
            maintenance,
            stop: stop.clone(),
            finished: finished.clone(),
            sockets: sockets.clone(),
            workers: Vec::new(),
            limits,
        };
        Ok(Self {
            address,
            stop,
            finished,
            sockets,
            join: Some(std::thread::spawn(move || serving.run())),
        })
    }
    pub fn finished(&self) -> Arc<AtomicBool> {
        self.finished.clone()
    }
    pub fn stop(&mut self) -> Result<(), Error> {
        self.stop.store(true, Ordering::SeqCst);
        shutdown(&self.sockets);
        let result = if let Some(join) = self.join.take() {
            join.join().map_err(|_| Error::Disconnected).and_then(|r| r)
        } else {
            Ok(())
        };
        if TcpStream::connect_timeout(&self.address, Duration::from_millis(100)).is_ok() {
            return Err(Error::Disconnected);
        }
        result
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
