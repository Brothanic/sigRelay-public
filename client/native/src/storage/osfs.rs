//! STORE-HISTORY C3b: the Unix implementation of the store's file system seam
//! ([`sigrelay_store::fs::Fs`], design §1.1, §1.10, §3.1).
//!
//! Every call checks all of its names with [`valid_name`] before it touches the file system,
//! and refuses an existing entry that is not a private file before it opens anything; every
//! opened file is re-checked through its descriptor (fstat). A private file is a regular file
//! without group or other permission bits, today's rule (`files::Files`), **with exactly one
//! name** (`st_nlink == 1`; round 5, L2R4-ASTRA-01). OsFs never creates links, so the account
//! directory never holds an alias: a file with another name is `Rejected` by every call and
//! listed `Other`, before any write or sync acknowledgement. [`Fs::create`] makes every new file
//! exactly 0600, whatever the umask. Errors map per design §3.1: ENOSPC and EDQUOT are
//! [`FsError::StorageFull`] from any call (create, write, fsync, rename, directory sync and the
//! metadata `list` reads), EIO is [`FsError::Io`].
//!
//! **A failed fsync poisons the instance** (manager decision, round 4; PostgreSQL's fsync
//! lesson). Any failure of an fsync, of a file through its writing or a new descriptor or of the
//! directory, is returned and poisons the whole `OsFs`: from then on every mutating or sync call
//! (create, append, truncate, rename, remove, sync, sync_dir) fails with the first failure's class
//! (`StorageFull`, else `Io`) until the caller drops the instance and opens a new one. A retried
//! fsync can succeed after the kernel dropped the unwritten pages, so no later call can turn the
//! failure into an acknowledgement. A real failure poisons before the fault hook could run, and
//! a hook that panics poisons too (with `panic = "abort"` the process ends instead). Reads
//! (`size`, `read_at`, `list`) and `lock` continue, so a caller can still settle under the lock
//! with a new instance.
//!
//! **Writeback errors.** Linux reports a writeback error to the fsync of each open file
//! description that existed when it was recorded; a description opened later may miss it. So
//! the descriptor that first wrote a name (create, append, truncate) is kept, with the identity
//! taken before the write, and that name's sync runs through it. A rename moves it with the
//! inode (a rename onto the same inode changes nothing); a removal or a replacement drops it.
//! A name not written through this instance is synced through a new descriptor.
//!
//! The lock is the same `sigrelay_bridge::file_lock` flock on the same permanent `state.lock`
//! inode that today's store (`files::Files`) takes, so two builds never write one directory at
//! once. A missing lock file is created exclusively and set to 0600 through its descriptor; an
//! existing one keeps its mode, and if it is private but cannot be opened for writing (EACCES,
//! for example 0400) it is locked through a read-only descriptor. Dormant: nothing in the
//! product uses this seam yet.
use sigrelay_bridge::file_lock::{self, ExclusiveLock};
use sigrelay_store::fs::{valid_name, Entry, EntryKind, Fs, FsError};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, File, Metadata, OpenOptions},
    io::{self, Write},
    os::unix::fs::{FileExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};

/// A fault-injection seam for fsync ([`OsFs::with_sync_fault`]): called with the synced path
/// after the real fsync succeeded, it may return an error to report instead. It cannot report
/// success for an fsync that failed or did not run.
pub type SyncFault = fn(&Path) -> Option<io::Error>;

/// A writing descriptor kept for its name's next sync, with the inode identity taken before
/// the write.
struct Kept {
    file: File,
    dev: u64,
    ino: u64,
}

/// An account directory on the local file system.
pub struct OsFs {
    directory: PathBuf,
    written: BTreeMap<String, Kept>,
    /// The class of the first failed fsync; set once, never cleared.
    poisoned: Option<FsError>,
    fault: Option<SyncFault>,
}

/// Maps an OS error per design §3.1.
pub(crate) fn error(e: &io::Error) -> FsError {
    match e.kind() {
        io::ErrorKind::NotFound => FsError::NotFound,
        io::ErrorKind::AlreadyExists => FsError::Exists,
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => FsError::StorageFull,
        _ if e.raw_os_error() == Some(libc::EIO) => FsError::Io,
        _ => FsError::Unavailable,
    }
}
fn os(e: io::Error) -> FsError {
    error(&e)
}
/// A private file: a regular file without group or other bits and with exactly one name
/// (`st_nlink == 1`). OsFs never creates links; a file with another name is refused, so a sync
/// or open through an alias can never bypass the descriptor that wrote the inode.
fn private(m: &Metadata) -> bool {
    m.is_file() && m.permissions().mode() & 0o077 == 0 && m.nlink() == 1
}
/// The descriptor must still be a private regular file; returns it with its metadata, taken
/// before any write through it.
fn described(file: File) -> Result<(File, Metadata), FsError> {
    let m = file.metadata().map_err(os)?;
    if !private(&m) {
        return Err(FsError::Rejected);
    }
    Ok((file, m))
}
fn checked(file: File) -> Result<File, FsError> {
    Ok(described(file)?.0)
}
/// The error class an instance is poisoned with: StorageFull from a full device, else Io.
fn poison_class(e: FsError) -> FsError {
    if e == FsError::StorageFull {
        e
    } else {
        FsError::Io
    }
}
/// One `list` entry from its name and its (not followed) metadata. A name that vanished after
/// the directory read is left out; any other metadata error is the listing's error.
pub(crate) fn listed(raw: OsString, m: io::Result<Metadata>) -> Result<Option<Entry>, FsError> {
    let m = match m {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(os(e)),
    };
    let (kind, len) = match raw.to_str() {
        Some(_) if private(&m) => (EntryKind::Private, m.len()),
        _ => (EntryKind::Other, 0),
    };
    let name = raw.to_string_lossy().into_owned();
    Ok(Some(Entry { name, kind, len }))
}
/// Q3 (manager 2026-11-29): only EACCES on an existing private lock file falls back to a
/// read-only descriptor; EPERM and every other error are the lock's error.
pub(crate) fn read_only_fallback(existing: bool, e: &io::Error) -> bool {
    existing && e.raw_os_error() == Some(libc::EACCES)
}

impl OsFs {
    /// The directory must already exist without group or other permission bits; nothing is
    /// created. The app owns this path and its ancestors; hostile path mutation is excluded.
    pub fn new(directory: PathBuf) -> Result<Self, FsError> {
        Self::open_with(directory, None)
    }
    /// **Fault injection only.** As [`OsFs::new`], but after every real fsync that succeeded,
    /// `fault` is asked for an error to report instead (and to poison with). Every fsync still
    /// runs for real first, so the seam can add failures, never durability.
    pub fn with_sync_fault(directory: PathBuf, fault: SyncFault) -> Result<Self, FsError> {
        Self::open_with(directory, Some(fault))
    }
    fn open_with(directory: PathBuf, fault: Option<SyncFault>) -> Result<Self, FsError> {
        let m = fs::symlink_metadata(&directory).map_err(os)?;
        if !m.is_dir() || m.permissions().mode() & 0o077 != 0 {
            return Err(FsError::Rejected);
        }
        Ok(Self {
            directory,
            written: BTreeMap::new(),
            poisoned: None,
            fault,
        })
    }
    /// The class of the fsync failure that poisoned this instance, if one did.
    pub fn poisoned(&self) -> Option<FsError> {
        self.poisoned
    }
    fn usable(&self) -> Result<(), FsError> {
        match self.poisoned {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
    /// Every fsync of this instance. The real fsync always runs; a fault hook can only turn
    /// its success into a failure. Any failure poisons the instance.
    fn fsync(&mut self, path: &Path, file: &File) -> Result<(), FsError> {
        // A real failure poisons at once, before any hook runs.
        if let Err(e) = file.sync_all() {
            return Err(self.poison(os(e)));
        }
        let Some(fault) = self.fault else {
            return Ok(());
        };
        // Fail closed: a hook that panics poisons the instance, then the unwind continues.
        let injected = match std::panic::catch_unwind(|| fault(path)) {
            Ok(injected) => injected,
            Err(panic) => {
                self.poison(FsError::Io);
                std::panic::resume_unwind(panic)
            }
        };
        match injected {
            Some(e) => Err(self.poison(os(e))),
            None => Ok(()),
        }
    }
    /// Records the first failure's class and returns `e`.
    fn poison(&mut self, e: FsError) -> FsError {
        self.poisoned.get_or_insert(poison_class(e));
        e
    }
    fn path(&self, name: &str) -> Result<PathBuf, FsError> {
        if !valid_name(name) {
            return Err(FsError::Rejected);
        }
        Ok(self.directory.join(name))
    }
    /// The entry `name` must exist and be a private regular file.
    fn existing(&self, name: &str) -> Result<(PathBuf, Metadata), FsError> {
        let path = self.path(name)?;
        let m = fs::symlink_metadata(&path).map_err(os)?;
        if !private(&m) {
            return Err(FsError::Rejected);
        }
        Ok((path, m))
    }
    /// Opens an existing private file; the metadata is the descriptor's, before any write.
    fn open(&self, name: &str, write: bool) -> Result<(File, Metadata), FsError> {
        let (path, _) = self.existing(name)?;
        let file = OpenOptions::new()
            .read(!write)
            .write(write)
            .open(path)
            .map_err(os)?;
        described(file)
    }
    /// Keeps `file` for the next sync of `name`, unless an older descriptor of the same inode
    /// is kept: it has seen every writeback error since the first write. Infallible, so a
    /// write's descriptor is never lost after the write.
    fn keep(&mut self, name: &str, file: File, m: &Metadata) {
        let (dev, ino) = (m.dev(), m.ino());
        let older = self
            .written
            .get(name)
            .is_some_and(|k| (k.dev, k.ino) == (dev, ino));
        if !older {
            self.written
                .insert(name.to_owned(), Kept { file, dev, ino });
        }
    }
}

impl Fs for OsFs {
    type Lock = ExclusiveLock;
    fn lock(&self, name: &str) -> Result<ExclusiveLock, FsError> {
        let path = self.path(name)?;
        let existing = match fs::symlink_metadata(&path) {
            Ok(m) if !private(&m) => return Err(FsError::Rejected),
            Ok(_) => true,
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(os(e)),
        };
        // Never unlink this inode: all processes must lock the same file.
        let created = if existing {
            None
        } else {
            let created = OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path);
            match created {
                // The umask may have cleared the owner bits; only the new file is changed.
                Ok(file) => {
                    file.set_permissions(fs::Permissions::from_mode(0o600))
                        .map_err(os)?;
                    Some(file)
                }
                // Another process created it first: lock the existing file.
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => None,
                Err(e) => return Err(os(e)),
            }
        };
        let file = match created {
            Some(file) => file,
            None => match OpenOptions::new().read(true).write(true).open(&path) {
                Ok(file) => file,
                // flock needs no write access: an existing private lock file without the
                // owner's write bit (0400, which today's store cannot open) is locked read-only.
                Err(e) if read_only_fallback(true, &e) => File::open(&path).map_err(os)?,
                Err(e) => return Err(os(e)),
            },
        };
        let file = checked(file)?;
        file_lock::try_lock_exclusive(file).map_err(|e| match e.kind() {
            io::ErrorKind::WouldBlock => FsError::Unavailable,
            _ => os(e),
        })
    }
    fn list(&self) -> Result<Vec<Entry>, FsError> {
        let mut out = Vec::new();
        for entry in fs::read_dir(&self.directory).map_err(os)? {
            let entry = entry.map_err(os)?;
            // DirEntry::metadata does not follow a symlink.
            if let Some(listed) = listed(entry.file_name(), entry.metadata())? {
                out.push(listed);
            }
        }
        Ok(out)
    }
    fn size(&self, name: &str) -> Result<u64, FsError> {
        Ok(self.existing(name)?.1.len())
    }
    fn read_at(&self, name: &str, offset: u64, buf: &mut [u8]) -> Result<(), FsError> {
        let (file, m) = self.open(name, false)?;
        let len = m.len();
        let want = u64::try_from(buf.len()).map_err(|_| FsError::Rejected)?;
        match offset.checked_add(want) {
            Some(end) if end <= len => (),
            _ => return Err(FsError::Rejected),
        }
        file.read_exact_at(buf, offset).map_err(|e| match e.kind() {
            io::ErrorKind::UnexpectedEof => FsError::Rejected,
            _ => os(e),
        })
    }
    fn create(&mut self, name: &str, data: &[u8]) -> Result<(), FsError> {
        self.usable()?;
        let path = self.path(name)?;
        // O_CREAT|O_EXCL never follows a link; std opens close-on-exec. The mode is set again
        // through the descriptor, so a umask never makes a new file other than private.
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .map_err(os)?;
        // A new inode: whatever was kept for an earlier file of this name no longer applies.
        self.written.remove(name);
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(os)?;
        let m = file.metadata().map_err(os)?;
        let wrote = file.write_all(data).map_err(os);
        self.keep(name, file, &m);
        wrote
    }
    fn append(&mut self, name: &str, offset: u64, data: &[u8]) -> Result<(), FsError> {
        self.usable()?;
        let (file, m) = self.open(name, true)?;
        if offset != m.len() {
            return Err(FsError::Rejected);
        }
        let wrote = file.write_all_at(data, offset).map_err(os);
        self.keep(name, file, &m);
        wrote
    }
    fn truncate(&mut self, name: &str, len: u64) -> Result<(), FsError> {
        self.usable()?;
        let (file, m) = self.open(name, true)?;
        if len > m.len() {
            return Err(FsError::Rejected);
        }
        let cut = file.set_len(len).map_err(os);
        self.keep(name, file, &m);
        cut
    }
    fn sync(&mut self, name: &str) -> Result<(), FsError> {
        self.usable()?;
        let (path, current) = self.existing(name)?;
        let identity = (current.dev(), current.ino());
        match self.written.remove(name) {
            Some(kept) if (kept.dev, kept.ino) == identity => self.fsync(&path, &kept.file),
            stale => {
                // Replaced outside this instance: the old writer is still synced, so its
                // errors poison too; the name's current inode gets a new descriptor.
                if let Some(kept) = stale {
                    self.fsync(&path, &kept.file)?;
                }
                let (file, _) = self.open(name, false)?;
                self.fsync(&path, &file)
            }
        }
    }
    fn sync_dir(&mut self) -> Result<(), FsError> {
        self.usable()?;
        let directory = self.directory.clone();
        let file = File::open(&directory).map_err(os)?;
        self.fsync(&directory, &file)
    }
    fn rename(&mut self, from: &str, to: &str) -> Result<(), FsError> {
        self.usable()?;
        // Both names are checked before any lookup (trait: invalid names are Rejected).
        let target = self.path(to)?;
        let (source, m) = self.existing(from)?;
        let same_inode = match fs::symlink_metadata(&target) {
            Ok(t) if !private(&t) => return Err(FsError::Rejected),
            Ok(t) => (t.dev(), t.ino()) == (m.dev(), m.ino()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(os(e)),
        };
        fs::rename(source, target).map_err(os)?;
        // A rename onto the same inode (the same name, or another link) changes nothing. Else
        // the kept descriptor follows the inode and the replaced one is gone.
        if !same_inode {
            self.written.remove(to);
            if let Some(kept) = self.written.remove(from) {
                self.written.insert(to.to_owned(), kept);
            }
        }
        Ok(())
    }
    fn remove(&mut self, name: &str) -> Result<(), FsError> {
        self.usable()?;
        let (path, _) = self.existing(name)?;
        fs::remove_file(path).map_err(os)?;
        self.written.remove(name);
        Ok(())
    }
}
#[cfg(test)]
mod tests;
