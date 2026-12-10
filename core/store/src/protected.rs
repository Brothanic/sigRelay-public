//! V2-STORE-001/002/003: versioned authenticated A/B/C bundle, with atomic CAS.
//! Backends receive ciphertext only. No plaintext/key cache survives an operation.
use crate::{
    decode, encode, keys::PlatformKeys, reader::Reader, validate_successor, Error, Snapshot, Store,
};
use zeroize::Zeroizing;
mod envelope;
use envelope::{Envelope, Payload};
pub const MAX_BLOB: usize = 66 * 1024 * 1024;
const MAX_AUTHORITY: usize = 1024 * 1024;
/// Atomic opaque storage. Compare and replace (including absence for creation)
/// must run under one exclusive lock, durable before Ok. Never restore orphan temps.
/// A failure after publication may be ambiguous: callers reload before retrying.
pub trait AtomicBlob {
    fn read(&self) -> Result<Vec<u8>, Error>;
    fn replace(&mut self, expected: Option<&[u8]>, next: &[u8]) -> Result<(), Error>;
    /// Flush a possibly installed replacement and return its durable bytes.
    fn barrier(&self, ambiguous: bool) -> Result<Vec<u8>, Error> {
        if ambiguous {
            return Err(Error::Indeterminate);
        }
        self.read()
    }
    /// Dispose of staging left behind once the current bytes are authenticated.
    fn finish_settle(&self, _current: &[u8]) -> Result<(), Error> {
        Ok(())
    }
}
/// Cryptographic OS randomness; no seeded/test fallback in production.
pub trait Random {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Error>;
}
/// Version-one reference bundle. Its encoded and authenticated bytes are unchanged.
pub struct Bundle {
    pub authority: Zeroizing<Vec<u8>>,
    pub snapshot: Snapshot,
}
impl Payload for Bundle {
    const VERSION: u16 = 1;
    fn encode(&self) -> Result<Zeroizing<Vec<u8>>, Error> {
        if self.authority.len() > MAX_AUTHORITY {
            return Err(Error::Rejected);
        }
        let snapshot = encode(&self.snapshot)?;
        // Allocate before copying authority seeds; no plaintext-bearing growth.
        let capacity = snapshot
            .len()
            .checked_add(self.authority.len())
            .and_then(|n| n.checked_add(22))
            .ok_or(Error::Rejected)?;
        let mut plain = Zeroizing::new(Vec::with_capacity(capacity));
        plain.extend(1u16.to_be_bytes());
        plain.extend(
            u32::try_from(self.authority.len())
                .map_err(|_| Error::Rejected)?
                .to_be_bytes(),
        );
        plain.extend(self.authority.iter());
        plain.extend(snapshot.iter());
        Ok(plain)
    }
    fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        if r.take(2)? != 1u16.to_be_bytes() {
            return Err(Error::Rejected);
        }
        let n = r.count(MAX_AUTHORITY, 0)?;
        let authority = Zeroizing::new(r.take(n)?.to_vec());
        Ok(Self {
            authority,
            snapshot: decode(r.remaining())?,
        })
    }
}
pub struct ProtectedStore<B, K, R>(Envelope<B, K, R, Bundle>);
impl<B: AtomicBlob, K: PlatformKeys, R: Random> ProtectedStore<B, K, R> {
    /// Explicit create; failure may leave an alias requiring explicit Reset.
    pub fn create(
        backend: B,
        keys: K,
        random: R,
        namespace: [u8; 32],
        bundle: Bundle,
    ) -> Result<Self, Error> {
        if bundle.snapshot.revision != 0 {
            return Err(Error::Rejected);
        }
        Ok(Self(Envelope::create(
            backend, keys, random, namespace, bundle,
        )?))
    }
    /// No creation, repair, reset or platform fallback on any failure.
    pub fn open(backend: B, keys: K, random: R, namespace: [u8; 32]) -> Result<Self, Error> {
        Ok(Self(Envelope::open(backend, keys, random, namespace)?))
    }
    pub fn load_bundle(&self) -> Result<Bundle, Error> {
        self.0.load()
    }
    pub fn commit_bundle(&mut self, expected_revision: u64, next: Bundle) -> Result<u64, Error> {
        self.commit_inner(expected_revision, next.snapshot, Some(next.authority))
    }
    fn commit_inner(
        &mut self,
        expected: u64,
        mut next: Snapshot,
        authority: Option<Zeroizing<Vec<u8>>>,
    ) -> Result<u64, Error> {
        self.0.update(|old| {
            if old.snapshot.revision != expected || next.revision != expected {
                return Err(Error::Stale);
            }
            validate_successor(&old.snapshot, &next)?;
            next.revision = expected.checked_add(1).ok_or(Error::Rejected)?;
            let revision = next.revision;
            Ok((
                Bundle {
                    authority: authority.unwrap_or(old.authority),
                    snapshot: next,
                },
                revision,
            ))
        })
    }
}
impl<B: AtomicBlob, K: PlatformKeys, R: Random> Store for ProtectedStore<B, K, R> {
    fn load(&self) -> Result<Snapshot, Error> {
        Ok(self.load_bundle()?.snapshot)
    }
    fn commit(&mut self, revision: u64, next: Snapshot) -> Result<u64, Error> {
        self.commit_inner(revision, next, None)
    }
    fn barrier(&self, ambiguous: bool) -> Result<(), Error> {
        self.0.barrier(ambiguous)
    }
}
#[cfg(feature = "proto-network")]
pub mod network;
#[cfg(test)]
mod tests;
