//! PROTO-only client-generated fixture provisioning; no enrollment protocol.
use super::*;
use crate::storage::OsRandom;
use sigrelay_bridge::{
    bootstrap::Factory,
    host::{Command, Host},
};
use sigrelay_store::{
    development::DevelopmentAuthority,
    protected::{Bundle, ProtectedStore, Random},
    Snapshot, Store,
};
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;
type Protected<K> = ProtectedStore<Files, K, OsRandom>;
struct Shared<K>(Arc<Mutex<Protected<K>>>);
impl<K> Clone for Shared<K> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<K: PlatformKeys> Store for Shared<K> {
    fn barrier(&self, ambiguous: bool) -> Result<(), Error> {
        self.0
            .lock()
            .map_err(|_| Error::Unavailable)?
            .barrier(ambiguous)
    }
    fn load(&self) -> Result<Snapshot, Error> {
        self.0.lock().map_err(|_| Error::Unavailable)?.load()
    }
    fn commit(&mut self, revision: u64, next: Snapshot) -> Result<u64, Error> {
        self.0
            .lock()
            .map_err(|_| Error::Unavailable)?
            .commit(revision, next)
    }
}
struct Leased<H: Host> {
    host: H,
    _lease: Lease,
}
impl<H: Host> Host for Leased<H> {
    fn execute(&mut self, c: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        self.host.execute(c)
    }
    fn close(&mut self) {
        self.host.close();
    }
}
pub struct Provisioner<K> {
    pub no_backup: PathBuf,
    pub keys: K,
}
impl<K: PlatformKeys + Clone + Send + 'static> Factory for Provisioner<K> {
    fn provision(&mut self, create: bool) -> Result<Box<dyn Host>, E> {
        let lease = Lease::acquire(&self.no_backup)?;
        let mut keys = self.keys.clone();
        let files = lease.account_files(&mut keys, create)?;
        let store = if create {
            let mut material = DevelopmentAuthority(Zeroizing::new([0; 384]));
            OsRandom.fill(material.0.as_mut()).map_err(status)?;
            Protected::create(
                files,
                keys,
                OsRandom,
                NAMESPACE,
                Bundle {
                    authority: material.encode(),
                    snapshot: Snapshot::empty([5; 32], 0x8300).map_err(status)?,
                },
            )
            .map_err(status)?
        } else {
            Protected::open(files, keys, OsRandom, NAMESPACE).map_err(status)?
        };
        let material =
            DevelopmentAuthority::decode(&store.load_bundle().map_err(status)?.authority)
                .map_err(status)?;
        let shared = Shared(Arc::new(Mutex::new(store)));
        let host = crate::host::reference_fixture::protected(shared.clone(), shared, &material)?;
        Ok(Box::new(Leased {
            host,
            _lease: lease,
        }))
    }
    fn reset(&mut self) -> Result<(), E> {
        Lease::acquire(&self.no_backup)?.reset(&mut self.keys)
    }
}
