//! STORE-HISTORY C10b: pending rows in generation file `p` (design §1.8), as frozen by the
//! STORE-ACTIVATION API freeze §2. L4 owns these types, the codecs and the pending algorithm;
//! the root codec (L5) consumes the head and directory through [`PendingHead::encode`],
//! [`PendingHead::decode`], [`PendingEntry::encode`] and [`PendingEntry::decode`].
//!
//! [`PendingRows`] is the real component over one view's generation file; the optional
//! `memory` module is the ordered-row test oracle (API freeze §7).
//!
//! Dormant: nothing in today's store calls it.
pub use crate::account::Id;
use crate::fs::{self, Fs, FsError};
use crate::{trie, Pending};
use sigrelay_protocol::messaging::{valid_id, SendIdentity};
use std::collections::BTreeSet;
use zeroize::Zeroizing;

#[cfg(any(test, feature = "test-memory"))]
pub mod memory;
mod rows;
pub use rows::PendingRows;

/// Errors of the pending component, in the shape of the log and trie layers'.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A bound, layout, digest or AEAD failure of stored data, or a named generation file
    /// missing or short.
    Corrupt,
    /// The caller's input breaks a format limit or a delta rule; nothing was written.
    Invalid,
    /// A file system call failed.
    Fs(FsError),
    /// The random source failed.
    Random,
}
impl From<FsError> for Error {
    fn from(e: FsError) -> Self {
        Error::Fs(e)
    }
}

/// The encoded length of a [`PendingHead`] in H (design §1.2).
pub const HEAD_LEN: usize = 20;
/// The encoded length of a [`PendingEntry`] in S (design §1.8, §1.15).
pub const ENTRY_LEN: usize = 116;
/// At most this many rows per view (design §1.8).
pub const MAX_ROWS: usize = 256;
/// The generation header, `SRV2PND\0` common fields + `u32` generation (design §1.15).
pub const HEADER_LEN: u64 = 120;
/// The largest pending frame L: nonce, `u8(1)` and a row of at most 67,200 bytes, and the tag.
pub const MAX_FRAME_L: u32 = 67_241;
/// The smallest frame L any frame can have: nonce, one plaintext byte and the tag.
pub const MIN_FRAME_L: u32 = 41;
/// At most this many operations in one delta: 256 removes and one put (D-1).
const MAX_OPS: usize = 257;
/// Compaction trigger slack (§1.8): `committed_length > 2 × live_bytes + 1 MiB`.
pub const COMPACTION_SLACK: u64 = 1024 * 1024;

/// One pending operation of a D-1 batch.
pub enum PendingOp {
    Remove(Id),
    Put(Pending),
}
impl PendingOp {
    /// The logical id the operation names.
    pub fn id(&self) -> &Id {
        match self {
            PendingOp::Remove(id) => id,
            PendingOp::Put(p) => &p.identity.logical_id,
        }
    }
}

/// A bounded D-1 batch: at most 256 distinct removes and one put (STORE API freeze §2).
/// The result does not depend on the operation order: survivors keep their slots relative to
/// one another, a refresh replaces its row in place, and a fresh id goes last.
#[derive(Default)]
pub struct PendingDelta(Vec<PendingOp>);
impl PendingDelta {
    /// Adds one operation, refusing ([`Error::Invalid`], the delta unchanged) a second
    /// operation on an id already named (a duplicate remove, or a put and a remove of one id
    /// in either order), a second put, and a 257th remove.
    pub fn push(&mut self, op: PendingOp) -> Result<(), Error> {
        let removes = self.removes().count();
        let full = match op {
            PendingOp::Remove(_) => removes >= MAX_ROWS,
            PendingOp::Put(_) => self.put().is_some(),
        };
        if full || self.0.iter().any(|o| o.id() == op.id()) {
            return Err(Error::Invalid);
        }
        self.0.push(op);
        Ok(())
    }

    /// The pure preflight of the complete delta against the current directory identities
    /// (in order) and, iff the put's id is in the directory, its verified old row. Every
    /// refusal is [`Error::Invalid`]: an absent remove, a put that fails
    /// `Pending::validate` for this view's context and direction, a refresh that changes the
    /// identity or content or does not strictly extend the old attempts, an old row supplied
    /// for a fresh id (or missing for a present one), and a final size above 256.
    pub fn check(
        &self,
        directory: &[SendIdentity],
        old_put: Option<&Pending>,
        context: &[u8; 32],
        direction: u16,
    ) -> Result<(), Error> {
        // Bounded before any work or allocation that scales with the inputs.
        if directory.len() > MAX_ROWS || self.0.len() > MAX_OPS {
            return Err(Error::Invalid);
        }
        let mut named = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let distinct = self.0.iter().all(|op| named.insert(*op.id()))
            && directory.iter().all(|d| ids.insert(d.logical_id));
        let removes = self.removes().count();
        let puts = self.0.len().checked_sub(removes).ok_or(Error::Invalid)?;
        if !distinct || removes > MAX_ROWS || puts > 1 || directory.len() > MAX_ROWS {
            return Err(Error::Invalid);
        }
        if self.removes().any(|id| !ids.contains(id)) {
            return Err(Error::Invalid);
        }
        let mut size = directory.len().checked_sub(removes).ok_or(Error::Invalid)?;
        let old_identity = self.put().and_then(|p| {
            directory
                .iter()
                .find(|d| d.logical_id == p.identity.logical_id)
        });
        match (self.put(), old_identity, old_put) {
            (None, _, None) => {}
            (Some(new), None, None) => {
                new.validate(context, direction)
                    .map_err(|_| Error::Invalid)?;
                size = size.checked_add(1).ok_or(Error::Invalid)?;
            }
            (Some(new), Some(identity), Some(old)) => {
                new.validate(context, direction)
                    .map_err(|_| Error::Invalid)?;
                old.validate(context, direction)
                    .map_err(|_| Error::Invalid)?;
                if !refreshes(identity, old, new) {
                    return Err(Error::Invalid);
                }
            }
            _ => return Err(Error::Invalid),
        }
        if size > MAX_ROWS {
            return Err(Error::Invalid);
        }
        Ok(())
    }

    pub fn as_slice(&self) -> &[PendingOp] {
        &self.0
    }
    fn removes(&self) -> impl Iterator<Item = &Id> {
        self.0.iter().filter_map(|op| match op {
            PendingOp::Remove(id) => Some(id),
            PendingOp::Put(_) => None,
        })
    }
    fn put(&self) -> Option<&Pending> {
        self.0.iter().find_map(|op| match op {
            PendingOp::Put(p) => Some(p),
            PendingOp::Remove(_) => None,
        })
    }
}

/// The §1.8 refresh rule: the same send identity and content, and attempts that strictly
/// extend the old ones (the new last attempt is the envelope's, by `Pending::validate`).
fn refreshes(identity: &SendIdentity, old: &Pending, new: &Pending) -> bool {
    use subtle::ConstantTimeEq;
    old.identity == *identity
        && new.identity == *identity
        && bool::from(old.content.as_slice().ct_eq(new.content.as_slice()))
        && new.attempts.len() > old.attempts.len()
        && new.attempts.starts_with(&old.attempts)
}

/// One directory entry in S: the send identity, the frame reference and its digest.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PendingEntry {
    pub identity: SendIdentity,
    pub offset: u64,
    pub length: u32,
    pub digest: [u8; 32],
}

/// The `p` head in H: `u32 generation`, `u64 committed_length`, `u64 live_bytes`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PendingHead {
    pub generation: u32,
    pub committed_length: u64,
    pub live_bytes: u64,
}

/// A head with its directory, in directory order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PendingImage {
    pub head: PendingHead,
    pub directory: Vec<PendingEntry>,
}
impl PendingImage {
    /// The checks a head and its directory allow without I/O, run by every [`PendingStore`]
    /// method that takes an image before any I/O or allocation: a valid head, at most 256
    /// valid entries with distinct logical ids, none for an empty generation, every frame
    /// inside the committed generation, no two frames overlapping, and `live_bytes` exactly
    /// the header plus Σ(4 + L). Anything else is [`Error::Corrupt`].
    pub fn validate(&self) -> Result<(), Error> {
        self.head.validate()?;
        if self.directory.len() > MAX_ROWS || (self.head.is_empty() && !self.directory.is_empty()) {
            return Err(Error::Corrupt);
        }
        if self.head.is_empty() {
            return Ok(());
        }
        let mut ids = BTreeSet::new();
        let mut frames = Vec::with_capacity(self.directory.len());
        let mut live = HEADER_LEN;
        for e in &self.directory {
            e.validate()?;
            let end = e.end().ok_or(Error::Corrupt)?;
            if end > self.head.committed_length || !ids.insert(e.identity.logical_id) {
                return Err(Error::Corrupt);
            }
            live = live.checked_add(e.size()).ok_or(Error::Corrupt)?;
            frames.push((e.offset, end));
        }
        frames.sort_unstable();
        let apart = frames.windows(2).all(|w| matches!(w, [a, b] if a.1 <= b.0));
        if !apart || live != self.head.live_bytes {
            return Err(Error::Corrupt);
        }
        Ok(())
    }
    /// The directory's send identities, in directory order.
    pub fn identities(&self) -> Vec<SendIdentity> {
        self.directory.iter().map(|e| e.identity).collect()
    }
}

/// The pending component of one view (STORE API freeze §2).
pub trait PendingStore<F: Fs> {
    fn new(
        account_view: &trie::FileContext,
        context: [u8; 32],
        direction: u16,
        key: Zeroizing<[u8; 32]>,
    ) -> Result<Self, Error>
    where
        Self: Sized;
    fn named(&self, head: &PendingHead) -> Result<Option<String>, Error>;
    fn obsolete(&self, old: &PendingHead, new: &PendingHead) -> Result<Option<String>, Error>;
    fn is_orphan(&self, name: &str, head: &PendingHead) -> Result<bool, Error>;
    fn check_prefix(&self, fs: &F, head: &PendingHead) -> Result<(), Error>;
    fn trim(&self, fs: &mut F, head: &PendingHead) -> Result<(), Error>;
    fn get(&self, fs: &F, old: &PendingImage, id: &Id) -> Result<Option<Pending>, Error>;
    fn at(&self, fs: &F, old: &PendingImage, index: u16) -> Result<Option<Pending>, Error>;
    fn apply(
        &self,
        io: &mut fs::Io<'_, F>,
        old: &PendingImage,
        delta: &PendingDelta,
    ) -> Result<PendingImage, Error>;
    fn compact(&self, io: &mut fs::Io<'_, F>, old: &PendingImage) -> Result<PendingImage, Error>;
}

fn take<const N: usize>(input: &mut &[u8]) -> Result<[u8; N], Error> {
    let (a, rest) = input.split_at_checked(N).ok_or(Error::Corrupt)?;
    let a = a.try_into().map_err(|_| Error::Corrupt)?;
    *input = rest;
    Ok(a)
}
fn u32_be(input: &mut &[u8]) -> Result<u32, Error> {
    take(input).map(u32::from_be_bytes)
}
fn u64_be(input: &mut &[u8]) -> Result<u64, Error> {
    take(input).map(u64::from_be_bytes)
}

impl PendingHead {
    /// Appends the 20-byte head to `out` (API freeze §2). A head that fails [`Self::validate`]
    /// is [`Error::Corrupt`] and `out` is left unchanged.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), Error> {
        self.validate()?;
        out.extend(self.generation.to_be_bytes());
        out.extend(self.committed_length.to_be_bytes());
        out.extend(self.live_bytes.to_be_bytes());
        Ok(())
    }
    /// Reads exactly [`HEAD_LEN`] bytes from the front of `input` and checks the head: an
    /// empty generation (committed length 0) has every field zero; otherwise the live bytes
    /// cover the generation header (they count it, as the tries' do, §1.7) and do not exceed
    /// the committed length. The input is advanced only on success.
    pub fn decode(input: &mut &[u8]) -> Result<Self, Error> {
        let mut r = *input;
        let head = Self {
            generation: u32_be(&mut r)?,
            committed_length: u64_be(&mut r)?,
            live_bytes: u64_be(&mut r)?,
        };
        head.validate()?;
        *input = r;
        Ok(head)
    }
    pub fn validate(&self) -> Result<(), Error> {
        let ok = if self.committed_length == 0 {
            *self == Self::default()
        } else {
            HEADER_LEN <= self.live_bytes && self.live_bytes <= self.committed_length
        };
        ok.then_some(()).ok_or(Error::Corrupt)
    }
    pub fn is_empty(&self) -> bool {
        self.committed_length == 0
    }
    /// The §1.8 trigger: `committed_length > 2 × live_bytes + 1 MiB`.
    pub fn needs_compaction(&self) -> bool {
        let slack = self
            .live_bytes
            .saturating_mul(2)
            .saturating_add(COMPACTION_SLACK);
        self.committed_length > slack
    }
}

impl PendingEntry {
    /// Appends the 116-byte entry to `out` (API freeze §2). An entry that fails
    /// [`Self::validate`] is [`Error::Corrupt`] and `out` is left unchanged.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), Error> {
        self.validate()?;
        out.extend(self.identity.logical_id);
        out.extend(self.identity.payload_id);
        out.extend(self.identity.deadline.to_be_bytes());
        out.extend(self.offset.to_be_bytes());
        out.extend(self.length.to_be_bytes());
        out.extend(self.digest);
        Ok(())
    }
    /// Reads exactly [`ENTRY_LEN`] bytes from the front of `input` and checks the §1.13
    /// reference bounds that need no head: offset past the generation header, L within the
    /// frame limits, and an end that does not overflow. A valid identity is required too: an
    /// entry a valid row can never match is corrupt. Checks against the head (`end ≤
    /// committed_length`) are the reader's. The input is advanced only on success.
    pub fn decode(input: &mut &[u8]) -> Result<Self, Error> {
        let mut r = *input;
        let identity = SendIdentity {
            logical_id: take(&mut r)?,
            payload_id: take(&mut r)?,
            deadline: u64_be(&mut r)?,
        };
        let entry = Self {
            identity,
            offset: u64_be(&mut r)?,
            length: u32_be(&mut r)?,
            digest: take(&mut r)?,
        };
        entry.validate()?;
        *input = r;
        Ok(entry)
    }
    pub fn validate(&self) -> Result<(), Error> {
        let id = &self.identity;
        let ok = valid_id(&id.logical_id)
            && valid_id(&id.payload_id)
            && id.logical_id != id.payload_id
            && sigrelay_protocol::messaging::horizon(id.deadline).is_ok()
            && self.offset >= HEADER_LEN
            && (MIN_FRAME_L..=MAX_FRAME_L).contains(&self.length)
            && self.end().is_some();
        ok.then_some(()).ok_or(Error::Corrupt)
    }
    /// The end of the frame, `offset + 4 + L`, if it does not overflow.
    pub fn end(&self) -> Option<u64> {
        self.offset.checked_add(self.size())
    }
    /// The frame's bytes in the file, `4 + L`.
    pub fn size(&self) -> u64 {
        u64::from(self.length).saturating_add(4)
    }
}

#[cfg(test)]
mod tests;
