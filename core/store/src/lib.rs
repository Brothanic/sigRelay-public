#![forbid(unsafe_code)]
//! Versioned client snapshot format and atomic store contract. There is deliberately
//! no plaintext file backend. Encoded snapshots contain secrets and may only be persisted by
//! a protected-storage implementation (§17); in-memory tests do not qualify it.
pub mod account;
mod format;
pub mod fs;
pub mod keys;
pub mod log;
#[cfg(any(test, feature = "test-memory"))]
mod memory;
pub mod pending;
pub mod protected;
mod reader;
pub mod receive_log;
pub mod root;
pub mod trie;
pub use format::{decode, encode};
#[cfg(feature = "test-memory")]
pub use memory::InMemory;
use sigrelay_protocol::messaging::{horizon, ReceiveState, SendIdentity};
use sigrelay_wire::{
    codec::{Boundary, Kind, Object},
    contexts::MessageHeader,
    SelectedWireProfile as P,
};
use zeroize::Zeroizing;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Provider reports a missing key: explicit recovery UX, never automatic reset.
    KeyMissing,
    /// The platform key exists but cannot be used for this store.
    KeyRecovery,
    /// The backend ran out of space before installing the next durable state.
    StorageFull,
    /// Replacement may have happened; a durability barrier is required.
    Indeterminate,
    Rejected,
    Stale,
    Unavailable,
    /// A recognized account format this build does not support (older root or state headers,
    /// an unsupported version). Bytes and alias are unchanged; only explicit Reset discards
    /// them (ABI status 18).
    FormatResetRequired,
}
#[derive(Clone)]
pub struct Pending {
    pub identity: SendIdentity,
    pub content: Zeroizing<Vec<u8>>,
    /// Superseded ids stay recorded so refresh can never reuse one. Only the last
    /// envelope may be emitted; an exact retry never calls HPKE again.
    pub attempts: Vec<[u8; 32]>,
    pub envelope: Vec<u8>,
}
#[derive(Clone)]
pub struct History {
    pub payload_id: [u8; 32],
    pub schema: u16,
    pub text: Zeroizing<Vec<u8>>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u16)]
pub enum QuarantineReason {
    Invalid = 1,
    Conflict = 2,
}
/// Inert ciphertext only; never decoded as a command or rendered as history.
#[derive(Clone)]
pub struct Quarantine {
    pub position: sigrelay_protocol::messaging::Position,
    pub reason: QuarantineReason,
    pub envelope: Vec<u8>,
}
#[derive(Clone)]
pub struct Snapshot {
    pub revision: u64,
    pub receiver: ReceiveState,
    pub cursor: sigrelay_protocol::messaging::Position,
    pub pending: Vec<Pending>,
    pub history: Vec<History>,
    pub quarantine: Vec<Quarantine>,
}
impl Snapshot {
    pub fn empty(context: [u8; 32], direction: u16) -> Result<Self, Error> {
        Ok(Self {
            revision: 0,
            receiver: ReceiveState::empty(context, direction).map_err(|_| Error::Rejected)?,
            cursor: sigrelay_protocol::messaging::Position { seq: 0, ordinal: 0 },
            pending: Vec::new(),
            history: Vec::new(),
            quarantine: Vec::new(),
        })
    }
    pub fn validate(&self) -> Result<(), Error> {
        let r = &self.receiver;
        ReceiveState::empty(r.context, r.direction).map_err(|_| Error::Rejected)?;
        if !self.cursor.is_valid()
            || !r.processed.is_valid()
            || !r.processed.has_valid_delta_from(self.cursor)
            || self.pending.len() > 256
            || self.history.len() > 65536
            || self.quarantine.len() > 256
            || r.logical.len() > 65536
            || r.replay.len() > 65536
        {
            return Err(Error::Rejected);
        }
        let mut logical_ids = std::collections::BTreeSet::new();
        let mut payloads = std::collections::BTreeMap::new();
        for l in &r.logical {
            horizon(l.deadline).map_err(|_| Error::Rejected)?;
            if !valid(&l.logical_id)
                || !valid(&l.payload_id)
                || l.schema != 0x8000
                || l.payload_digest.iter().all(|x| *x == 0)
                || !logical_ids.insert(l.logical_id)
            {
                return Err(Error::Rejected);
            }
            if let Some(old) = payloads.insert(l.payload_id, (l.schema, l.payload_digest)) {
                if old.0 != l.schema || !equal_digest(&old.1, &l.payload_digest) {
                    return Err(Error::Rejected);
                }
            }
        }
        let mut replay = std::collections::BTreeSet::new();
        for p in &r.replay {
            horizon(p.deadline).map_err(|_| Error::Rejected)?;
            if !valid(&p.key_id)
                || !valid(&p.attempt_id)
                || !replay.insert((p.key_id, p.attempt_id))
            {
                return Err(Error::Rejected);
            }
        }
        let mut sends = std::collections::BTreeSet::new();
        for p in &self.pending {
            p.validate(&r.context, r.direction)?;
            if !sends.insert(p.identity.logical_id) {
                return Err(Error::Rejected);
            }
        }
        // A refused entry keeps its relay-claimed position, including a present
        // zero ordinal, which the wire admits and disposition refuses (V2-RECV-024/029).
        for q in &self.quarantine {
            // Disposition refuses a zero before it can find a conflict: such a row is Invalid.
            if q.position.seq == 0
                || (q.position.ordinal == 0 && q.reason != QuarantineReason::Invalid)
                || q.envelope.is_empty()
                || q.envelope.len() > 32768
            {
                return Err(Error::Rejected);
            }
        }
        let mut history = std::collections::BTreeSet::new();
        for h in &self.history {
            if !valid(&h.payload_id)
                || h.schema != 0x8000
                || h.text.is_empty()
                || h.text.len() > 16384
                || std::str::from_utf8(&h.text).is_err()
                || !history.insert(h.payload_id)
            {
                return Err(Error::Rejected);
            }
        }
        Ok(())
    }
}
/// Validate the monotonic part of an atomic transition, including the receiver
/// horizon's minimum replay-record lifetime. Backends must call this before CAS.
pub fn validate_successor(old: &Snapshot, next: &Snapshot) -> Result<(), Error> {
    next.validate()?;
    let a = &old.receiver;
    let b = &next.receiver;
    if b.floor < a.floor
        || b.context != a.context
        || b.direction != a.direction
        || !b.processed.has_valid_delta_from(a.processed)
        || !next.cursor.has_valid_delta_from(old.cursor)
        // CF-ASTRA-01: the new cursor may lead or lag the old processed position, but both lie
        // on one history. The other cross pair (old cursor, new processed) follows from the rest.
        || !next.cursor.is_consistent_with(a.processed)
    {
        return Err(Error::Rejected);
    }
    for r in &a.logical {
        if b.floor <= horizon(r.deadline).map_err(|_| Error::Rejected)?
            && !b.logical.iter().any(|n| {
                n.logical_id == r.logical_id
                    && n.payload_id == r.payload_id
                    && n.schema == r.schema
                    && equal_digest(&n.payload_digest, &r.payload_digest)
                    && n.deadline == r.deadline
            })
        {
            return Err(Error::Rejected);
        }
    }
    for r in &a.replay {
        if b.floor <= horizon(r.deadline).map_err(|_| Error::Rejected)?
            && !b.replay.iter().any(|n| {
                n.key_id == r.key_id && n.attempt_id == r.attempt_id && n.deadline == r.deadline
            })
        {
            return Err(Error::Rejected);
        }
    }
    Ok(())
}
fn valid(id: &[u8; 32]) -> bool {
    sigrelay_protocol::messaging::valid_id(id)
}
pub fn boundary() -> Boundary<'static> {
    Boundary {
        environment_id: &P::ENVIRONMENT_ID,
        relay_namespace: P::RELAY_NAMESPACE,
        relationship_route: true,
        next_entry_is_envelope: true,
    }
}
impl Pending {
    fn validate(&self, context: &[u8; 32], direction: u16) -> Result<(), Error> {
        let b = boundary();
        let id = self.identity;
        if !valid(&id.logical_id)
            || !valid(&id.payload_id)
            || id.logical_id == id.payload_id
            || self.attempts.is_empty()
            || self.attempts.len() > 1024
        {
            return Err(Error::Rejected);
        }
        horizon(id.deadline).map_err(|_| Error::Rejected)?;
        let mut ids = std::collections::BTreeSet::new();
        for a in &self.attempts {
            if !valid(a) || *a == id.logical_id || *a == id.payload_id || !ids.insert(*a) {
                return Err(Error::Rejected);
            }
        }
        let content = Object::decode(&self.content, b).map_err(|_| Error::Rejected)?;
        if content.core().kind() != Kind::EncryptedContent
            || content.core().body().get(10..42) != Some(id.payload_id.as_slice())
        {
            return Err(Error::Rejected);
        }
        let e = Object::decode(&self.envelope, b).map_err(|_| Error::Rejected)?;
        if e.core().kind() != Kind::MessageEnvelope {
            return Err(Error::Rejected);
        }
        let hc = sigrelay_wire::codec::Core::decode(
            Kind::MessageHeader,
            e.core().body().get(..224).ok_or(Error::Rejected)?,
            b,
        )
        .map_err(|_| Error::Rejected)?;
        let h = MessageHeader::decode(&hc).map_err(|_| Error::Rejected)?;
        if h.context != *context
            || h.direction != direction
            || h.logical_id != id.logical_id
            || h.deadline != id.deadline
            || Some(&h.attempt_id) != self.attempts.last()
        {
            return Err(Error::Rejected);
        }
        Ok(())
    }
}
/// Implementations atomically commit the complete snapshot (replay, logical state,
/// floor, pending bytes and reconciled payloads). Success means durable before
/// emission or cursor publication. Indeterminate requires a barrier before use.
/// Persisting plaintext from encode() is forbidden. Use protected::ProtectedStore.
pub trait Store {
    fn load(&self) -> Result<Snapshot, Error>;
    fn commit(&mut self, expected_revision: u64, next: Snapshot) -> Result<u64, Error>;
    /// Confirm the durability and validity of the state after Indeterminate.
    fn barrier(&self, ambiguous: bool) -> Result<(), Error> {
        if ambiguous {
            return Err(Error::Indeterminate);
        }
        self.load().map(|_| ())
    }
}
#[cfg(test)]
mod tests;

#[cfg(all(feature = "test-memory", not(debug_assertions)))]
compile_error!("in-memory backend is for tests only and release-excluded");

fn equal_digest(a: &[u8; 48], b: &[u8; 48]) -> bool {
    use subtle::ConstantTimeEq;
    bool::from(a.ct_eq(b))
}

#[cfg(all(feature = "proto-authority", not(debug_assertions)))]
compile_error!("PROTO authority fixtures are release-excluded");
#[cfg(feature = "proto-authority")]
pub mod development;

#[cfg(all(feature = "proto-network", not(debug_assertions)))]
compile_error!("PROTO network storage is release-excluded");
#[cfg(feature = "proto-network")]
pub mod network_authority;
