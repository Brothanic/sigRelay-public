use super::*;
pub(super) type Client = NativeHost<MeasuredTransport, SharedStore>;
pub(super) struct Factory {
    material: DevelopmentAuthority,
    route: u8,
    address: std::net::SocketAddr,
    cert: rustls::pki_types::CertificateDer<'static>,
    stores: [SharedStore; 2],
}
impl Factory {
    pub fn new(server: &Server, material: &DevelopmentAuthority, route: u8) -> Result<Self, Error> {
        Self::at(server.address, server.cert.clone(), material, route)
    }
    pub fn at(
        address: std::net::SocketAddr,
        cert: rustls::pki_types::CertificateDer<'static>,
        material: &DevelopmentAuthority,
        route: u8,
    ) -> Result<Self, Error> {
        Ok(Self {
            material: DevelopmentAuthority(material.0.clone()),
            route,
            address,
            cert,
            stores: [SharedStore::new()?, SharedStore::new()?],
        })
    }
    fn direction(route: u8) -> Result<Direction, Error> {
        Ok(Direction {
            context: [5; 32],
            direction: 0x8300,
            item: [6; 48],
            key_id: [7; 32],
            slot: 0,
            public: XWingSecret::from_seed(Zeroizing::new(
                [route.checked_add(60).ok_or(Error::Rejected)?; 32],
            ))
            .public_key()
            .map_err(|_| Error::Disconnected)?,
            a: DirectionSecret::from_bytes(Zeroizing::new(
                [route.checked_add(70).ok_or(Error::Rejected)?; 32],
            )),
            indices: [0, 0],
            sender_generation: 2,
        })
    }
    pub fn open(&self) -> Result<Client, Error> {
        let route = self.route;
        let material = &self.material;
        let f = fixtures::restore(100, material).map_err(|_| Error::Disconnected)?;
        let config = Config {
            identity: Identity {
                share: f.public.share,
                private: f.share_private,
                auth: f.public.auth,
                signer: f.signer,
            },
            outgoing: Self::direction(route)?,
            incoming: Incoming {
                direction: Self::direction(route)?,
                private: XWingSecret::from_seed(Zeroizing::new(
                    [route.checked_add(60).ok_or(Error::Rejected)?; 32],
                )),
                policy: Admission {
                    position: Position { seq: 0, ordinal: 0 },
                    admitted_at: clock(),
                    retention_days: 1,
                    required_k: [0, 0],
                    sender_generation: 2,
                    key_release_index: 0,
                    recipient_side: 0x8201,
                    terminal_seq: None,
                    entitled: true,
                    removed: false,
                },
            },
            route: [route; 32],
            queue: [route.checked_add(20).ok_or(Error::Rejected)?; 32],
        };
        let port = MeasuredTransport::new(self.address, self.cert.clone())?;
        let mut host = NativeHost::new(
            port,
            self.stores.first().ok_or(Error::Rejected)?.clone(),
            self.stores.get(1).ok_or(Error::Rejected)?.clone(),
            config,
        )
        .map_err(|_| Error::Disconnected)?;
        host.timing_observer(timing);
        host.execute(Command::Login)
            .map_err(|_| Error::Disconnected)?;
        Ok(host)
    }
}
pub(super) struct Receiver {
    command: std::sync::mpsc::Sender<(u8, std::sync::mpsc::Sender<()>)>,
    count: Arc<std::sync::atomic::AtomicU64>,
    observations: Arc<Mutex<Vec<(u64, u128)>>>,
    limit: Arc<std::sync::atomic::AtomicUsize>,
    join: Option<std::thread::JoinHandle<Result<(), Error>>>,
}
impl Receiver {
    pub fn start(factory: Factory) -> Result<Self, Error> {
        let (command, rx) = std::sync::mpsc::channel::<(u8, std::sync::mpsc::Sender<()>)>();
        let (ready, wait) = std::sync::mpsc::channel();
        let count = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let progress = count.clone();
        let observations = Arc::new(Mutex::new(Vec::new()));
        let results = observations.clone();
        let limit = Arc::new(std::sync::atomic::AtomicUsize::new(1));
        let bound = limit.clone();
        let join = std::thread::spawn(move || -> Result<(), Error> {
            let mut host = factory.open()?;
            let outcome = (|| -> Result<(), Error> {
                host.execute(Command::Subscribe)
                    .map_err(|_| Error::Disconnected)?;
                ready.send(()).map_err(|_| Error::Disconnected)?;
                let mut paused = false;
                loop {
                    let message = if paused {
                        match rx.recv() {
                            Ok(value) => Some(value),
                            Err(_) => break,
                        }
                    } else {
                        match rx.try_recv() {
                            Ok(value) => Some(value),
                            Err(std::sync::mpsc::TryRecvError::Empty) => None,
                            Err(_) => break,
                        }
                    };
                    if let Some((action, ack)) = message {
                        match action {
                            0 => {
                                let _ = ack.send(());
                                break;
                            }
                            1 | 3 => {
                                host.execute(Command::Reconnect)
                                    .map_err(|_| Error::Disconnected)?;
                                host.execute(Command::Login)
                                    .map_err(|_| Error::Disconnected)?;
                                host.execute(Command::Subscribe)
                                    .map_err(|_| Error::Disconnected)?;
                                paused = false;
                            }
                            2 => {
                                host.execute(Command::Cancel)
                                    .map_err(|_| Error::Disconnected)?;
                                paused = true;
                            }
                            4 => {
                                host.close();
                                host = factory.open()?;
                                host.execute(Command::Subscribe)
                                    .map_err(|_| Error::Disconnected)?;
                                paused = false;
                            }
                            _ => return Err(Error::Rejected),
                        }
                        let _ = ack.send(());
                    }
                    if paused {
                        continue;
                    }
                    let event = host
                        .execute(Command::Next)
                        .map_err(|_| Error::Disconnected)?;
                    if event.get(4..8) == Some(&6u32.to_le_bytes()) {
                        progress.fetch_add(1, Ordering::SeqCst);
                        let seq = u64::from_le_bytes(
                            event
                                .get(40..48)
                                .ok_or(Error::Rejected)?
                                .try_into()
                                .map_err(|_| Error::Rejected)?,
                        );
                        let mut rows = results.lock().map_err(|_| Error::Disconnected)?;
                        if rows.len() >= bound.load(Ordering::SeqCst) {
                            return Err(Error::Rejected);
                        }
                        rows.push((seq, monotonic_us()));
                    }
                }
                Ok(())
            })();
            host.close();
            outcome
        });
        let receiver = Self {
            command,
            count,
            observations,
            limit,
            join: Some(join),
        };
        wait.recv_timeout(Duration::from_secs(10))
            .map_err(|_| Error::Disconnected)?;
        Ok(receiver)
    }
    pub fn set_limit(&self, limit: usize) {
        self.limit.store(limit, Ordering::SeqCst);
    }
    pub fn events(&self) -> Result<String, Error> {
        let rows = self
            .observations
            .lock()
            .map_err(|_| Error::Disconnected)?
            .drain(..)
            .map(|(seq, t)| format!("[{seq},{t}]"))
            .collect::<Vec<_>>()
            .join(",");
        Ok(format!("[{rows}]"))
    }
    pub fn committed(&self) -> u64 {
        self.count.load(Ordering::SeqCst)
    }
    pub fn action(&self, action: u8) -> Result<std::sync::mpsc::Receiver<()>, Error> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.command
            .send((action, tx))
            .map_err(|_| Error::Disconnected)?;
        Ok(rx)
    }
    pub fn request_stop(&self) {
        let _ = self.action(0);
    }
    pub fn join(mut self) -> Result<(), Error> {
        self.join
            .take()
            .ok_or(Error::Rejected)?
            .join()
            .map_err(|_| Error::Disconnected)?
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        self.request_stop();
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_fixture_route_does_not_overflow() {
        assert!(Factory::direction(u8::MAX).is_err());
    }
}
