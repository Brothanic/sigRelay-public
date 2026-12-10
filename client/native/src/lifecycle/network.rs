//! Protected network lifecycle and deferred host factory. No reference fallback or app wiring.
use super::*;
use crate::storage::OsRandom;
use sigrelay_store::{
    network_authority::{Descriptor, NetworkAuthority, Phase, Side},
    protected::{
        network::{NetworkBundle, NetworkStore},
        Random,
    },
    Snapshot, Store,
};
use std::sync::Arc;
use zeroize::Zeroizing;
pub const NETWORK_NAMESPACE: [u8; 32] = [0x59; 32];
pub const DIRECTORY: &str = "sigrelay-proto-network-v1";
#[derive(Clone, Copy)]
pub struct Association {
    pub session: [u8; 32],
    pub config: [u8; 32],
    pub side: Side,
}
pub struct Setup {
    pub association: Association,
    pub outgoing: Descriptor,
    pub incoming: Descriptor,
    pub route: [u8; 32],
    pub queue: [u8; 32],
    pub certificate_at: u64,
}
type Protected<K> = NetworkStore<Files, K, OsRandom>;
struct Leased<K> {
    store: Protected<K>,
    _lease: Lease,
}
pub struct NetworkAccount<K>(Arc<Leased<K>>);
/// Views retain the lifecycle lease even after the account handle is dropped.
pub struct NetworkView<K> {
    account: Arc<Leased<K>>,
    outgoing: bool,
}
impl<K> Clone for NetworkView<K> {
    fn clone(&self) -> Self {
        Self {
            account: self.account.clone(),
            outgoing: self.outgoing,
        }
    }
}
impl<K: PlatformKeys> NetworkAccount<K> {
    pub fn create(no_backup: &Path, mut keys: K, setup: Setup) -> Result<Self, E> {
        let lease = Self::lease(no_backup)?;
        let files = lease.account_files(&mut keys, true)?;
        let authority = generate(setup).map_err(status)?;
        let outgoing = Snapshot::empty(authority.outgoing.context, authority.outgoing.direction)
            .map_err(status)?;
        let incoming = Snapshot::empty(authority.incoming.context, authority.incoming.direction)
            .map_err(status)?;
        let store = Protected::create(
            files,
            keys,
            OsRandom,
            NETWORK_NAMESPACE,
            NetworkBundle {
                revision: 0,
                authority,
                outgoing,
                incoming,
            },
        )
        .map_err(status)?;
        Ok(Self(Arc::new(Leased {
            store,
            _lease: lease,
        })))
    }
    /// Requires the exact compiled profile/session/config. Never converts, resets,
    /// generates keys, learns trust, or falls back to the reference directory.
    pub fn open(no_backup: &Path, mut keys: K, association: Association) -> Result<Self, E> {
        let lease = Self::lease(no_backup)?;
        let files = lease.account_files(&mut keys, false)?;
        let store = Protected::open(files, keys, OsRandom, NETWORK_NAMESPACE).map_err(status)?;
        let b = store.load_bundle().map_err(status)?;
        if b.authority.session != association.session
            || b.authority.config != association.config
            || b.authority.side != association.side
        {
            return Err(E::Rejected);
        }
        Ok(Self(Arc::new(Leased {
            store,
            _lease: lease,
        })))
    }
    pub fn load_bundle(&self) -> Result<NetworkBundle, E> {
        self.0.store.load_bundle().map_err(status)
    }
    pub fn views(&self) -> (NetworkView<K>, NetworkView<K>) {
        (
            NetworkView {
                account: self.0.clone(),
                outgoing: true,
            },
            NetworkView {
                account: self.0.clone(),
                outgoing: false,
            },
        )
    }
    pub fn initialize_peer(
        &self,
        expected: u64,
        key_id: [u8; 32],
        public: [u8; 1216],
    ) -> Result<u64, E> {
        self.0
            .store
            .initialize_peer(expected, key_id, public)
            .map_err(status)
    }
    pub fn reset(no_backup: &Path, keys: &mut K) -> Result<(), E> {
        Self::lease(no_backup)?.reset(keys)
    }
    fn lease(no_backup: &Path) -> Result<Lease, E> {
        Lease::acquire_named(no_backup, DIRECTORY, NETWORK_NAMESPACE)
    }
}
impl<K: PlatformKeys> Store for NetworkView<K> {
    fn barrier(&self, ambiguous: bool) -> Result<(), Error> {
        let (outgoing, _) = self.account.store.views();
        // Both directions share the durable file and authentication envelope.
        outgoing.barrier(ambiguous)
    }
    fn load(&self) -> Result<Snapshot, Error> {
        let (outgoing, incoming) = self.account.store.views();
        if self.outgoing {
            outgoing.load()
        } else {
            incoming.load()
        }
    }
    fn commit(&mut self, revision: u64, next: Snapshot) -> Result<u64, Error> {
        let (mut outgoing, mut incoming) = self.account.store.views();
        if self.outgoing {
            outgoing.commit(revision, next)
        } else {
            incoming.commit(revision, next)
        }
    }
}
fn random<const N: usize>() -> Result<Zeroizing<[u8; N]>, Error> {
    let mut bytes = Zeroizing::new([0; N]);
    OsRandom.fill(bytes.as_mut())?;
    Ok(bytes)
}
pub fn generate(s: Setup) -> Result<NetworkAuthority, Error> {
    let a = NetworkAuthority {
        share_seed: random()?,
        auth_seed: random()?,
        predecessor_seed: random()?,
        receive_seed: random()?,
        device: *random()?,
        share_id: *random()?,
        auth_id: *random()?,
        predecessor_id: *random()?,
        account: *random()?,
        side: s.association.side,
        phase: Phase::Local,
        session: s.association.session,
        config: s.association.config,
        certificate_at: s.certificate_at,
        outgoing: s.outgoing,
        incoming: s.incoming,
        route: s.route,
        queue: s.queue,
        peer_receive_public: None,
    };
    a.validate()?;
    Ok(a)
}
#[cfg(test)]
mod tests;

impl<K: PlatformKeys> NetworkAccount<K> {
    /// Export public operational setup while Local; never exports a store/seed.
    pub fn public_record(&self) -> Result<sigrelay_session_public::Record, E> {
        crate::host::network::public(&self.load_bundle()?.authority)
    }
    pub fn initialize_public_peer(
        &self,
        expected: u64,
        peer: &sigrelay_session_public::Record,
    ) -> Result<u64, E> {
        let a = self.load_bundle()?.authority;
        crate::host::network::check_peer(&a, peer)?;
        self.initialize_peer(expected, a.outgoing.key_id, peer.receive_public)
    }
    /// Local Open never connects or authenticates. LOGIN/explicit Reconnect does.
    pub fn host(
        &self,
        address: std::net::SocketAddr,
        ca: rustls::pki_types::CertificateDer<'static>,
    ) -> Result<crate::host::NativeHost<crate::host::network::Deferred, NetworkView<K>>, E> {
        self.host_endpoint(
            crate::transport::endpoint::SessionEndpoint::tcp(address).map_err(|_| E::Rejected)?,
            ca,
        )
    }
    pub fn host_endpoint(
        &self,
        endpoint: crate::transport::endpoint::SessionEndpoint,
        ca: rustls::pki_types::CertificateDer<'static>,
    ) -> Result<crate::host::NativeHost<crate::host::network::Deferred, NetworkView<K>>, E> {
        let a = self.load_bundle()?.authority;
        let (sender, receiver) = self.views();
        crate::host::network::open(
            &a,
            sender,
            receiver,
            crate::host::network::Deferred::bound_endpoint(&a, endpoint, ca)?,
        )
    }
}
