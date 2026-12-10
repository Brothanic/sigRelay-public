//! STORE-HISTORY C5: the keyed, authenticated tries `x` and `y` (design §1.7, §1.15).
//!
//! Internal store machinery, not activated: nothing in today's store calls it. A trie
//! is one append-only generation file `v<V>-<x|y>-<GGGGGGGG>.idx` of encrypted pages,
//! anchored by its [`Head`] in the root's H section. Lookups and inserts verify every
//! page against the digest held by its parent (the root page's digest is in the head)
//! before decrypting it. A read, bound, digest or AEAD failure is an error, never
//! "absent".
//!
//! Identity comparison and liveness of the records an entry points to are answered by
//! the caller through [`Targets`] (verified log reads, C4/C10), which gets a shared handle
//! to the same directory the trie operation is using. This module applies the
//! per-domain insert-or-replace rules, drops dead entries on every leaf rewrite, keeps
//! `entries` exact and `dangling_bound` an upper bound, and rebuilds a generation by
//! exact compaction or bulk load. Nothing here publishes a root: writes record what
//! they touched ([`crate::fs::Touched`]); the caller syncs, publishes the new head, and only then
//! deletes [`Trie::obsolete`] files.
//!
//! Every operation first checks its inputs, before any file system call or [`Targets`]
//! callback: the view (0, 1 or 2; a [`FileContext`] outside this module can hold no other),
//! the head, and the live ranges. The encoders of file names, headers and page digests
//! re-check the view, so no file of another view can be named, written or read
//! (IMPLB-ASTRA-05).
mod build;
mod crypt;
mod format;
mod read;
mod write;
use crate::fs::{Fs, FsError};
pub use crypt::{HmacKeys, KeyFn};
pub use format::{
    generation_header, nibble, Domain, Entry, FileContext, Head, Kind, Live, Log, Ranges, Ref,
    COMPACTION_SLACK, HEADER_LEN, HEAD_LEN, INDEX_LIMIT, LEAF_ENTRIES, TERMINAL_DEPTH,
    TERMINAL_ENTRIES, VIEW_LIMIT,
};
pub(crate) use write::plan as plan_insert;

/// Errors of the trie layer, in the shape of the log layer's; the store maps them to
/// statuses (`Corrupt` is 8).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// A bound, layout, digest or AEAD failure of stored data, an inconsistent count, or a
    /// named generation file missing or short.
    Corrupt,
    /// The caller's input breaks a format limit or an identity rule (a view outside 0..=2,
    /// malformed live ranges, a present `pid`, `qdg` or `jnk`, a live `lid` or `rpl`, a
    /// live inconsistent `lpl`, a 17th entry of one key, an index outside its log's live
    /// range); nothing was written.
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

/// The facts about one candidate's target record that the domain rules need.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Status {
    /// The record itself is live (for receive records: `floor ≤ horizon(deadline)`).
    pub live: bool,
    /// `lpl` only: schema and digest match the record being inserted.
    pub consistent: bool,
}

/// Verified reads of the records entries point into (`h`, `q`, `e`, `j`).
pub trait Targets<F: Fs> {
    /// Read record `index` of `domain`'s log verified, through `fs` (a shared handle to the
    /// directory the trie operation holds; during an insert it is taken before any write), and
    /// compare its actual identity with `identity`. `None`: a different identity (a 128-bit
    /// key collision). An error propagates and the trie operation writes nothing.
    fn same(
        &self,
        fs: &F,
        domain: Domain,
        index: u64,
        identity: &[u8],
    ) -> Result<Option<Status>, Error>;
}

/// The write side of one commit, shared by every component (STORE API freeze §3).
pub use crate::fs::Io;

/// One insertion: the identity's key data (§1.7 table) and the record index it names.
#[derive(Clone, Copy, Debug)]
pub struct Insert<'a> {
    pub domain: Domain,
    pub identity: &'a [u8],
    pub index: u64,
}

/// A live candidate whose target has the probed identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hit {
    pub index: u64,
    pub status: Status,
}

/// One trie of one view: its kind, file context, page key `K_idx` and key function.
pub struct Trie<'a> {
    pub kind: Kind,
    pub context: &'a FileContext,
    pub page_key: &'a [u8; 32],
    pub keys: &'a dyn KeyFn,
}

impl Trie<'_> {
    /// The entry check of every operation that reads or writes: the view and the ranges.
    /// (Each operation validates its head before any I/O as well.)
    fn admit(&self, ranges: &Ranges) -> Result<(), Error> {
        self.context.checked_view()?;
        ranges.validate()
    }

    /// Look up `identity` under `head`. Absent costs no I/O on an empty trie; dead
    /// entries are skipped without reading their targets.
    pub fn find<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        ranges: &Ranges,
        domain: Domain,
        identity: &[u8],
        targets: &dyn Targets<F>,
    ) -> Result<Option<Hit>, Error> {
        self.admit(ranges)?;
        read::find(self, fs, head, ranges, domain, identity, targets).map(|(hit, _)| hit)
    }

    /// [`Trie::find`], also counting the entries of the identity's leaf, in any domain, that
    /// share its key and lie in their log's live range: those an insert at that key keeps,
    /// which the 16-entry per-key cap counts. Same reads as `find`.
    pub fn find_sharing<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        ranges: &Ranges,
        domain: Domain,
        identity: &[u8],
        targets: &dyn Targets<F>,
    ) -> Result<(Option<Hit>, usize), Error> {
        self.admit(ranges)?;
        read::find(self, fs, head, ranges, domain, identity, targets)
    }

    /// Apply a batch of insertions copy-on-write and return the new head. `ranges` is
    /// the log state of the commit (new records included, evictions applied). Nothing
    /// is written when any insertion is refused.
    pub fn insert<F: Fs>(
        &self,
        io: &mut Io<'_, F>,
        head: &Head,
        ranges: &Ranges,
        batch: &[Insert<'_>],
        targets: &dyn Targets<F>,
    ) -> Result<Head, Error> {
        self.admit(ranges)?;
        write::insert(self, io, head, ranges, batch, targets)
    }

    /// Migration bulk load into a fresh generation 0. No entries: the empty head.
    pub fn bulk_load<F: Fs>(
        &self,
        io: &mut Io<'_, F>,
        ranges: &Ranges,
        entries: Vec<Entry>,
    ) -> Result<Head, Error> {
        self.admit(ranges)?;
        build::bulk_load(self, io, ranges, entries)
    }

    /// Exact compaction into generation G+1: verify every page, keep the live entries,
    /// require copied + dropped = `entries`. G becomes [`Trie::obsolete`].
    pub fn compact<F: Fs>(
        &self,
        io: &mut Io<'_, F>,
        head: &Head,
        ranges: &Ranges,
    ) -> Result<Head, Error> {
        self.admit(ranges)?;
        build::compact(self, io, head, ranges)
    }

    /// Derive the entry key of `identity` in `domain`, checking the domain belongs here.
    pub fn key(&self, domain: Domain, identity: &[u8]) -> Result<[u8; 16], Error> {
        if domain.kind() != self.kind || identity.len() != domain.identity_len() {
            return Err(Error::Invalid);
        }
        self.keys.key(domain, identity)
    }

    /// `v<V>-<x|y>-<GGGGGGGG>.idx`, lowercase hex. A view outside §1.1 is
    /// [`Error::Invalid`].
    pub fn file_name(&self, generation: u32) -> Result<String, Error> {
        let view = self.context.checked_view()?;
        Ok(format!(
            "v{view}-{}-{generation:08x}.idx",
            char::from(self.kind.byte())
        ))
    }

    /// The generation file `head` names, if any. The head must be valid: a head that is
    /// not all zero but has no committed length is [`Error::Corrupt`], not "names nothing".
    pub fn named(&self, head: &Head) -> Result<Option<String>, Error> {
        self.context.checked_view()?;
        head.validate()?;
        if head.is_empty() {
            return Ok(None);
        }
        self.file_name(head.generation).map(Some)
    }

    /// The file `old` names that `new` no longer names: delete it only once the root
    /// holding `new` is durable (§1.11 predecessor rule).
    pub fn obsolete(&self, old: &Head, new: &Head) -> Result<Option<String>, Error> {
        let new = self.named(new)?;
        Ok(self.named(old)?.filter(|name| new.as_ref() != Some(name)))
    }

    /// Whether a directory entry is one of this trie's generation files that `head` does
    /// not name: an orphan for settle step 5.
    pub fn is_orphan(&self, name: &str, head: &Head) -> Result<bool, Error> {
        let named = self.named(head)?;
        let view = self.context.checked_view()?;
        let prefix = format!("v{view}-{}-", char::from(self.kind.byte()));
        let generation = name
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(".idx"))
            .filter(|hex| {
                hex.len() == 8 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            });
        Ok(generation.is_some() && named.as_deref() != Some(name))
    }

    /// Settle step 3 for this trie: the named generation exists with exactly its canonical
    /// 120-byte header (§1.15) and at least its committed length (longer is allowed; step 5
    /// trims it). Anything else is [`Error::Corrupt`], and nothing is changed. A view outside
    /// §1.1 is [`Error::Invalid`] before any I/O.
    pub fn check_prefix<F: Fs>(&self, fs: &F, head: &Head) -> Result<(), Error> {
        let Some(name) = self.named(head)? else {
            return Ok(());
        };
        // The root names this file: missing, short or not a private regular file is corrupt.
        let named = |e: FsError| match e {
            FsError::NotFound | FsError::Rejected => Error::Corrupt,
            e => Error::Fs(e),
        };
        if fs.size(&name).map_err(named)? < head.committed_length {
            return Err(Error::Corrupt);
        }
        let expected = generation_header(self.context, self.kind, head.generation)?;
        let mut stored = vec![0u8; expected.len()];
        fs.read_at(&name, 0, &mut stored).map_err(named)?;
        if stored != expected {
            return Err(Error::Corrupt);
        }
        Ok(())
    }

    /// Settle step 5 for this trie: truncate the named generation to its committed length,
    /// then sync it whether or not this call shortened it. An earlier attempt may have
    /// truncated without a durable sync, and a retry that sees the committed length must
    /// still make it durable. Orphan generations ([`Trie::is_orphan`]) are the caller's sweep.
    pub fn trim<F: Fs>(&self, fs: &mut F, head: &Head) -> Result<(), Error> {
        self.check_prefix(&*fs, head)?;
        if let Some(name) = self.named(head)? {
            if fs.size(&name)? > head.committed_length {
                fs.truncate(&name, head.committed_length)?;
            }
            fs.sync(&name)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
