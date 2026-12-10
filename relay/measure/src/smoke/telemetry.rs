//! Application-byte and native snapshot-commit counters; never wire estimates.
use super::*;
use sigrelay_relay_interface::{RelayPort, Request, Response, StreamId};
use sigrelay_store::{Error as LocalError, Store as LocalStore};
#[derive(Default)]
pub(super) struct Metrics {
    pub failed: bool,
    pub sent: u64,
    pub received: u64,
    pub attempts: u64,
    pub connected: u64,
    pub closed: u64,
    pub commits: u64,
    pub commit_us: u128,
    pub encrypt_n: u64,
    pub encrypt_us: u128,
    pub decrypt_n: u64,
    pub decrypt_us: u128,
}
pub(super) fn metrics() -> &'static Mutex<Metrics> {
    static M: std::sync::OnceLock<Mutex<Metrics>> = std::sync::OnceLock::new();
    M.get_or_init(|| Mutex::new(Metrics::default()))
}
pub(super) struct MeasuredTransport {
    inner: Transport,
    live: bool,
}
impl MeasuredTransport {
    pub fn new(
        address: std::net::SocketAddr,
        cert: rustls::pki_types::CertificateDer<'static>,
    ) -> Result<Self, Error> {
        add_metric(&mut metrics_lock(), |m| &mut m.attempts, 1);
        let inner = Transport::new(
            address,
            rustls::pki_types::ServerName::try_from("localhost").map_err(|_| Error::Rejected)?,
            cert,
        )
        .map_err(|_| Error::Disconnected)?;
        add_metric(&mut metrics_lock(), |m| &mut m.connected, 1);
        Ok(Self { inner, live: true })
    }
    fn result<T>(&mut self, value: Result<T, Error>) -> Result<T, Error> {
        if value.is_err() && self.live {
            self.live = false;
            add_metric(&mut metrics_lock(), |m| &mut m.closed, 1);
        }
        value
    }
}
impl sigrelay_native::host::Port for MeasuredTransport {
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, sigrelay_bridge::AbiStatus> {
        sigrelay_native::host::Port::exporter(&self.inner)
    }
}
impl RelayPort for MeasuredTransport {
    fn exchange(&mut self, r: Request<'_>) -> Result<Response, Error> {
        add_metric(
            &mut metrics_lock(),
            |m| &mut m.sent,
            r.as_bytes().len() as u64,
        );
        let result = self.inner.exchange(r);
        if let Ok(r) = &result {
            add_metric(
                &mut metrics_lock(),
                |m| &mut m.received,
                r.as_bytes().len() as u64,
            );
        }
        self.result(result)
    }
    fn subscribe(&mut self, r: Request<'_>) -> Result<StreamId, Error> {
        add_metric(
            &mut metrics_lock(),
            |m| &mut m.sent,
            r.as_bytes().len() as u64,
        );
        let result = self.inner.subscribe(r);
        self.result(result)
    }
    fn next_page(&mut self, id: StreamId) -> Result<Option<Response>, Error> {
        let result = self.inner.next_page(id);
        if let Ok(Some(r)) = &result {
            add_metric(
                &mut metrics_lock(),
                |m| &mut m.received,
                r.as_bytes().len() as u64,
            );
        }
        self.result(result)
    }
    fn disconnect(&mut self) {
        self.inner.disconnect();
        if self.live {
            self.live = false;
            add_metric(&mut metrics_lock(), |m| &mut m.closed, 1);
        }
    }
    fn cancel(&mut self, id: StreamId) {
        self.inner.cancel(id);
        self.disconnect();
    }
    fn reconnect(&mut self) -> Result<(), Error> {
        self.disconnect();
        add_metric(&mut metrics_lock(), |m| &mut m.attempts, 1);
        let result = self.inner.reconnect();
        if result.is_ok() {
            self.live = true;
            add_metric(&mut metrics_lock(), |m| &mut m.connected, 1);
        }
        result
    }
}
#[derive(Clone)]
pub(super) struct SharedStore(Arc<Mutex<InMemory>>);
impl SharedStore {
    pub fn new() -> Result<Self, Error> {
        Ok(Self(Arc::new(Mutex::new(
            InMemory::new(Snapshot::empty([5; 32], 0x8300).map_err(|_| Error::Rejected)?)
                .map_err(|_| Error::Rejected)?,
        ))))
    }
}
impl LocalStore for SharedStore {
    fn load(&self) -> Result<Snapshot, LocalError> {
        self.0.lock().map_err(|_| LocalError::Unavailable)?.load()
    }
    fn commit(&mut self, revision: u64, next: Snapshot) -> Result<u64, LocalError> {
        let start = std::time::Instant::now();
        let result = self
            .0
            .lock()
            .map_err(|_| LocalError::Unavailable)?
            .commit(revision, next);
        let mut m = metrics_lock();
        add_metric(&mut m, |m| &mut m.commit_us, start.elapsed().as_micros());
        if result.is_ok() {
            add_metric(&mut m, |m| &mut m.commits, 1);
        }
        result
    }
}

pub(super) fn timing(stage: sigrelay_native::TimingStage, us: u128) {
    let mut m = metrics_lock();
    match stage {
        sigrelay_native::TimingStage::Encrypt => {
            add_metric(&mut m, |m| &mut m.encrypt_n, 1);
            add_metric(&mut m, |m| &mut m.encrypt_us, us);
        }
        sigrelay_native::TimingStage::Decrypt => {
            add_metric(&mut m, |m| &mut m.decrypt_n, 1);
            add_metric(&mut m, |m| &mut m.decrypt_us, us);
        }
    }
}

// Metrics are independent counters. A poisoned lock or counter overflow marks the
// whole sample invalid; print_metrics refuses to emit a successful sample.
pub(super) fn metrics_lock() -> std::sync::MutexGuard<'static, Metrics> {
    metrics().lock().unwrap_or_else(|poison| {
        let mut m = poison.into_inner();
        m.failed = true;
        m
    })
}
trait Counter: Copy {
    fn add(self, n: Self) -> Option<Self>;
}
impl Counter for u64 {
    fn add(self, n: Self) -> Option<Self> {
        self.checked_add(n)
    }
}
impl Counter for u128 {
    fn add(self, n: Self) -> Option<Self> {
        self.checked_add(n)
    }
}
fn add_metric<T: Counter>(m: &mut Metrics, field: impl FnOnce(&mut Metrics) -> &mut T, n: T) {
    let slot = field(m);
    if let Some(next) = slot.add(n) {
        *slot = next;
    } else {
        m.failed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overflow_invalidates_sample_without_wrapping() {
        let mut metrics = Metrics {
            sent: u64::MAX,
            commit_us: u128::MAX,
            ..Metrics::default()
        };
        add_metric(&mut metrics, |m| &mut m.sent, 1);
        assert!(metrics.failed && metrics.sent == u64::MAX);
        metrics.failed = false;
        add_metric(&mut metrics, |m| &mut m.commit_us, 1);
        assert!(metrics.failed && metrics.commit_us == u128::MAX);
    }
}
