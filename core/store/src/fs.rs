//! STORE-HISTORY C3a: the file system seam of the segmented store (design §1.1, §1.10, §1.11, §7).
//!
//! The account directory is flat and every name is checked with [`valid_name`]. Every file is
//! a private regular file (0600), created exclusively, and checked before it is opened
//! (`client/native/src/storage.rs:74-80`). Nothing is durable until the caller syncs it:
//! [`Fs::sync`] makes one file's bytes durable, and [`Fs::sync_dir`] makes the directory's
//! names durable (creations, renames and removals). Files only grow by [`Fs::append`] at
//! their current end and only shrink by [`Fs::truncate`]; there is no overwrite in place.
//!
//! Platform implementations live with the platform code (C3b). [`model::FaultFs`] is the
//! fault and power-off model that every crash test runs on; [`conformance::check`] is the
//! shared check that the model and every platform implementation pass.

/// The error of one call. A failed mutating call may have taken no, partial or full effect;
/// callers treat the directory as unknown until settle (§1.10).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FsError {
    /// The name does not exist (ENOENT).
    NotFound,
    /// Exclusive creation found an existing entry (EEXIST).
    Exists,
    /// An invalid name; an entry that is not a private regular file; a read past the end of a
    /// file; an append or truncate that does not match the file's length. Never retried.
    Rejected,
    /// No space or quota left (ENOSPC, EDQUOT).
    StorageFull,
    /// The device reported an I/O error (EIO). The call's effect is unknown.
    Io,
    /// Any other operational failure: a busy lock, a permission or provider error.
    Unavailable,
}

/// What a directory entry is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    /// A regular file without group or other permission bits.
    Private,
    /// Anything else: a directory, a link, a special file, a file with wider permissions, or
    /// a name that is not valid UTF-8 (reported lossily, so it never equals a valid name).
    Other,
}

/// One directory entry, as [`Fs::list`] reports it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub name: String,
    pub kind: EntryKind,
    /// The length of a private file; 0 for any other entry.
    pub len: u64,
}

/// The longest valid name, in bytes.
pub const MAX_NAME: usize = 64;

/// A valid account-directory name: 1 to [`MAX_NAME`] bytes of `[a-z0-9._-]`, not starting
/// with `.`. Every name in design §1.1 qualifies; `.`, `..`, paths and hidden files do not.
pub fn valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MAX_NAME
        && bytes.first() != Some(&b'.')
        && bytes.iter().all(|b| name_byte(*b))
}
fn name_byte(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
}

/// The account directory. Every method checks its names with [`valid_name`] first and
/// returns [`FsError::Rejected`] for an invalid one, or for an existing entry that is not a
/// private regular file. Reads take `&self`; anything that can change the directory takes
/// `&mut self`.
pub trait Fs {
    /// The held lock; dropping it releases the lock.
    type Lock;
    /// Takes the exclusive lock on the permanent lock file `name` (`state.lock`,
    /// `lifecycle.lock`), creating that file if it is absent. A lock file is never deleted.
    /// A lock already held, by this or another process, is [`FsError::Unavailable`].
    fn lock(&self, name: &str) -> Result<Self::Lock, FsError>;
    /// Every entry of the directory, in no particular order.
    fn list(&self) -> Result<Vec<Entry>, FsError>;
    /// The current length of a private file.
    fn size(&self, name: &str) -> Result<u64, FsError>;
    /// Fills `buf` with the bytes at `offset`. A range past the end is [`FsError::Rejected`].
    fn read_at(&self, name: &str, offset: u64, buf: &mut [u8]) -> Result<(), FsError>;
    /// Creates `name` exclusively, mode 0600, holding `data`. An existing entry of any kind is
    /// [`FsError::Exists`]. Neither the bytes nor the name are durable yet.
    fn create(&mut self, name: &str, data: &[u8]) -> Result<(), FsError>;
    /// Appends `data` at `offset`, which must equal the file's current length; otherwise
    /// [`FsError::Rejected`] and nothing is written.
    fn append(&mut self, name: &str, offset: u64, data: &[u8]) -> Result<(), FsError>;
    /// Shortens the file to `len`; a `len` beyond the current length is [`FsError::Rejected`].
    fn truncate(&mut self, name: &str, len: u64) -> Result<(), FsError>;
    /// Makes the file's current bytes durable (fsync).
    fn sync(&mut self, name: &str) -> Result<(), FsError>;
    /// Makes the directory's current names durable (fsync of the directory).
    fn sync_dir(&mut self) -> Result<(), FsError>;
    /// Renames `from` over `to`, replacing a private file there. Durable only after
    /// [`Fs::sync_dir`]; until then either name may revert on power loss.
    fn rename(&mut self, from: &str, to: &str) -> Result<(), FsError>;
    /// Unlinks the name. Durable only after [`Fs::sync_dir`].
    fn remove(&mut self, name: &str) -> Result<(), FsError>;
}

/// What one commit wrote before its root (§1.10 steps 4-5): every touched file must be synced,
/// and the directory too when the commit created a name.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Touched {
    files: std::collections::BTreeSet<String>,
    created: bool,
}
impl Touched {
    /// Records bytes appended to, or a truncation of, an existing file.
    pub fn wrote(&mut self, name: &str) {
        self.files.insert(name.to_owned());
    }
    /// Records a new name, which also needs its bytes synced.
    pub fn created(&mut self, name: &str) {
        self.wrote(name);
        self.created = true;
    }
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && !self.created
    }
    /// The touched files, sorted.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(String::as_str)
    }
    /// Whether a name was created, so the directory needs a sync.
    pub fn created_any(&self) -> bool {
        self.created
    }
    /// Syncs every touched file, then the directory if a name was created.
    pub fn sync<F: Fs>(&self, fs: &mut F) -> Result<(), FsError> {
        for name in &self.files {
            fs.sync(name)?;
        }
        if self.created {
            fs.sync_dir()?;
        }
        Ok(())
    }
}

/// The write side of one commit: the directory, the nonce source, and the record of the files
/// written (the caller syncs them before publishing the root). Every component (log, trie,
/// pending, receive records) stages its appends through this one type (STORE API freeze §3).
pub struct Io<'c, F: Fs> {
    pub fs: &'c mut F,
    pub random: &'c mut dyn crate::protected::Random,
    pub touched: &'c mut Touched,
}

#[cfg(any(test, feature = "test-memory"))]
pub mod conformance;
#[cfg(any(test, feature = "test-memory"))]
pub mod model;
#[cfg(test)]
mod tests;
