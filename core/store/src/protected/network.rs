//! PROTO network envelope v2, payload v1. Two v1 Snapshots, one atomic CAS.
use super::{
    envelope::{Envelope, Payload},
    AtomicBlob, Random, MAX_BLOB,
};
use crate::{decode, encode, keys::PlatformKeys, reader::Reader};
use crate::{network_authority::NetworkAuthority, validate_successor, Error, Snapshot, Store, P};
use std::sync::{Arc, Mutex};
use zeroize::Zeroizing;
/// Aggregate encrypted size stays within the existing backend's 66 MiB cap.
const MAX_PLAIN: usize = MAX_BLOB - 4258;
pub struct NetworkBundle {
    pub revision: u64,
    pub authority: NetworkAuthority,
    pub outgoing: Snapshot,
    pub incoming: Snapshot,
}
impl NetworkBundle {
    pub fn validate(&self) -> Result<(), Error> {
        self.authority.validate()?;
        let revision = self
            .outgoing
            .revision
            .checked_add(self.incoming.revision)
            .and_then(|n| {
                n.checked_add(u64::from(
                    self.authority.phase == crate::network_authority::Phase::Ready,
                ))
            })
            .ok_or(Error::Rejected)?;
        if self.revision != revision {
            return Err(Error::Rejected);
        }
        for (s, d) in [
            (&self.outgoing, &self.authority.outgoing),
            (&self.incoming, &self.authority.incoming),
        ] {
            s.validate()?;
            if s.receiver.context != d.context
                || s.receiver.direction != d.direction
                || s.revision > self.revision
            {
                return Err(Error::Rejected);
            }
        }
        Ok(())
    }
}
impl Payload for NetworkBundle {
    const VERSION: u16 = 2; // In key wrapping context AND ciphertext AAD, distinct from reference v1.
    fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Error> {
        self.validate()?;
        let fields = [
            self.authority.encode()?,
            encode(&self.outgoing)?,
            encode(&self.incoming)?,
        ];
        let size = fields.iter().try_fold(58usize, |n, bytes| {
            n.checked_add(4)
                .and_then(|n| n.checked_add(bytes.len()))
                .ok_or(Error::Rejected)
        })?;
        if size > MAX_PLAIN {
            return Err(Error::Rejected);
        }
        // Include the AEAD tag before copying any secrets; never grow plaintext.
        let mut out = Zeroizing::new(Vec::with_capacity(
            size.checked_add(16).ok_or(Error::Rejected)?,
        ));
        out.extend(b"SRNETBND\0\x01");
        out.extend(P::TUPLE);
        out.extend(P::ENVIRONMENT_ID);
        out.extend(self.revision.to_be_bytes());
        for bytes in fields {
            // Reserve worst-case envelope overhead, including the maximum wrapped root.
            if out
                .len()
                .checked_add(bytes.len())
                .and_then(|n| n.checked_add(4))
                .is_none_or(|n| n > MAX_PLAIN)
            {
                return Err(Error::Rejected);
            }
            out.extend(
                u32::try_from(bytes.len())
                    .map_err(|_| Error::Rejected)?
                    .to_be_bytes(),
            );
            out.extend(bytes.iter());
        }
        Ok(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_PLAIN {
            return Err(Error::Rejected);
        }
        let mut r = Reader::new(bytes);
        if r.take(10)? != b"SRNETBND\0\x01"
            || r.take(8)? != P::TUPLE
            || r.take(32)? != P::ENVIRONMENT_ID
        {
            return Err(Error::Rejected);
        }
        let revision = r.u64()?;
        let n = r.count(1990, 0)?;
        let authority = NetworkAuthority::decode(r.take(n)?)?;
        let n = r.count(64 * 1024 * 1024, 0)?;
        let outgoing = decode(r.take(n)?)?;
        let n = r.count(64 * 1024 * 1024, 0)?;
        let incoming = decode(r.take(n)?)?;
        if !r.remaining().is_empty() {
            return Err(Error::Rejected);
        }
        let bundle = Self {
            revision,
            authority,
            outgoing,
            incoming,
        };
        bundle.validate()?;
        Ok(bundle)
    }
}
type Shared<B, K, R> = Arc<Mutex<Envelope<B, K, R, NetworkBundle>>>;
pub struct NetworkStore<B, K, R>(Shared<B, K, R>);
#[derive(Clone, Copy)]
enum View {
    Outgoing,
    Incoming,
}
pub struct DirectionalStore<B, K, R> {
    shared: Shared<B, K, R>,
    view: View,
}
impl<B, K, R> Clone for DirectionalStore<B, K, R> {
    fn clone(&self) -> Self {
        Self {
            shared: self.shared.clone(),
            view: self.view,
        }
    }
}
impl<B: AtomicBlob, K: PlatformKeys, R: Random> NetworkStore<B, K, R> {
    pub fn create(
        backend: B,
        keys: K,
        random: R,
        namespace: [u8; 32],
        bundle: NetworkBundle,
    ) -> Result<Self, Error> {
        if bundle.revision != 0 || bundle.outgoing.revision != 0 || bundle.incoming.revision != 0 {
            return Err(Error::Rejected);
        }
        Ok(Self(Arc::new(Mutex::new(Envelope::create(
            backend, keys, random, namespace, bundle,
        )?))))
    }
    pub fn open(backend: B, keys: K, random: R, namespace: [u8; 32]) -> Result<Self, Error> {
        Ok(Self(Arc::new(Mutex::new(Envelope::open(
            backend, keys, random, namespace,
        )?))))
    }
    pub fn load_bundle(&self) -> Result<NetworkBundle, Error> {
        self.0.lock().map_err(|_| Error::Unavailable)?.load()
    }
    pub fn views(&self) -> (DirectionalStore<B, K, R>, DirectionalStore<B, K, R>) {
        (
            DirectionalStore {
                shared: self.0.clone(),
                view: View::Outgoing,
            },
            DirectionalStore {
                shared: self.0.clone(),
                view: View::Incoming,
            },
        )
    }
    /// One-time public peer setup. Identity/session/directions/seeds are immutable.
    /// The opaque key id must match the outgoing descriptor fixed at creation;
    /// the public key must pass the HPKE provider's canonical/component checks.
    /// Bundle revision CAS serializes this with both Store views. No login state.
    pub fn initialize_peer(
        &self,
        expected: u64,
        key_id: [u8; 32],
        public: [u8; 1216],
    ) -> Result<u64, Error> {
        self.0
            .lock()
            .map_err(|_| Error::Unavailable)?
            .update(|mut b| {
                if b.revision != expected {
                    return Err(Error::Stale);
                }
                if b.authority.phase != crate::network_authority::Phase::Local
                    || key_id != b.authority.outgoing.key_id
                {
                    return Err(Error::Rejected);
                }
                b.authority.peer_receive_public = Some(public);
                b.authority.phase = crate::network_authority::Phase::Ready;
                b.revision = b.revision.checked_add(1).ok_or(Error::Rejected)?;
                let revision = b.revision;
                Ok((b, revision))
            })
    }
}
impl<B: AtomicBlob, K: PlatformKeys, R: Random> Store for DirectionalStore<B, K, R> {
    fn barrier(&self, ambiguous: bool) -> Result<(), Error> {
        self.shared
            .lock()
            .map_err(|_| Error::Unavailable)?
            .barrier(ambiguous)
    }
    fn load(&self) -> Result<Snapshot, Error> {
        let b = self.shared.lock().map_err(|_| Error::Unavailable)?.load()?;
        Ok(match self.view {
            View::Outgoing => b.outgoing,
            View::Incoming => b.incoming,
        })
    }
    fn commit(&mut self, expected: u64, mut next: Snapshot) -> Result<u64, Error> {
        self.shared
            .lock()
            .map_err(|_| Error::Unavailable)?
            .update(|mut b| {
                let old = match self.view {
                    View::Outgoing => &mut b.outgoing,
                    View::Incoming => &mut b.incoming,
                };
                if old.revision != expected || next.revision != expected {
                    return Err(Error::Stale);
                }
                validate_successor(old, &next)?;
                next.revision = expected.checked_add(1).ok_or(Error::Rejected)?;
                let revision = next.revision;
                *old = next;
                b.revision = b.revision.checked_add(1).ok_or(Error::Rejected)?;
                Ok((b, revision))
            })
    }
}
#[cfg(test)]
mod tests;
