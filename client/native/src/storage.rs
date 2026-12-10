//! V2-STORE-002/003: native execution for the store-owned encrypted format.
//! The app lifecycle coordinates provisioning and reset under a lease on a
//! dedicated 0700 subdirectory of the app no-backup area.
use sigrelay_store::{protected::Random, Error};

pub struct OsRandom;
impl Random for OsRandom {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Error> {
        getrandom::fill(bytes).map_err(|_| Error::Unavailable)
    }
}

/// Unix filesystem execution is qualified by host fault/restart tests only.
/// Windows needs its own durable replacement/directory-flush implementation.
#[cfg(unix)]
pub mod files {
    use sigrelay_store::{
        protected::{AtomicBlob, MAX_BLOB},
        Error,
    };
    use std::{
        fs::{self, File, OpenOptions},
        io::{self, Read, Write},
        os::unix::fs::{OpenOptionsExt, PermissionsExt},
        path::{Path, PathBuf},
        sync::atomic::{AtomicBool, Ordering},
    };

    pub struct Files {
        directory: PathBuf,
        // The first Open must settle any rename left by a prior process.
        needs_sync: AtomicBool,
    }
    impl Files {
        /// Directory must already exist; no implicit create/reset/migration. The
        /// app owns this path and its ancestors; hostile path mutation is excluded.
        /// Android bootstrap MUST pass a dedicated 0700 subdirectory of the app
        /// no-backup area, never the area itself (which may have mode 0771).
        pub fn new(directory: PathBuf) -> Result<Self, Error> {
            let metadata = fs::symlink_metadata(&directory).map_err(|_| Error::Unavailable)?;
            if !metadata.is_dir() || metadata.permissions().mode() & 0o077 != 0 {
                return Err(Error::Rejected);
            }
            Ok(Self {
                directory,
                needs_sync: AtomicBool::new(true),
            })
        }
        /// Explicit reset only, under the caller's cross-process lifecycle lease.
        pub fn reset(&self, destroy_key: impl FnOnce() -> Result<(), Error>) -> Result<(), Error> {
            let _lock = self.lock()?;
            let mut paths = Vec::new();
            // Quarantine is in state.enc, never a plaintext sidecar. Refuse unknown
            // entries instead of recursively deleting any unrecognized user data.
            for entry in fs::read_dir(&self.directory).map_err(|_| Error::Unavailable)? {
                let entry = entry.map_err(|_| Error::Unavailable)?;
                let name = entry.file_name();
                if name == "state.lock" || name == "lifecycle.lock" {
                    Self::regular(&entry.path())?;
                    continue;
                }
                if name != "state.enc" && name != "state.next" {
                    return Err(Error::Rejected);
                }
                Self::regular(&entry.path())?;
                paths.push(entry.path());
            }
            // Validate the entire folder before irreversibly destroying its key.
            destroy_key()?;
            for path in paths {
                fs::remove_file(path).map_err(|_| Error::Unavailable)?;
            }
            File::open(&self.directory)
                .and_then(|d| d.sync_all())
                .map_err(|_| Error::Unavailable)
        }
        fn sync_directory(&self) -> io::Result<()> {
            File::open(&self.directory)?.sync_all()
        }
        fn path(&self, name: &str) -> PathBuf {
            self.directory.join(name)
        }
        fn regular(path: &Path) -> Result<(), Error> {
            let m = fs::symlink_metadata(path).map_err(|_| Error::Unavailable)?;
            if !m.is_file() || m.permissions().mode() & 0o077 != 0 {
                return Err(Error::Rejected);
            }
            Ok(())
        }
        fn read_current(&self) -> Result<Vec<u8>, Error> {
            let path = self.path("state.enc");
            Self::regular(&path)?;
            let file = File::open(path).map_err(|_| Error::Unavailable)?;
            let mut out = Vec::new();
            file.take(
                u64::try_from(MAX_BLOB)
                    .map_err(|_| Error::Rejected)?
                    .saturating_add(1),
            )
            .read_to_end(&mut out)
            .map_err(|_| Error::Unavailable)?;
            if out.len() > MAX_BLOB {
                return Err(Error::Rejected);
            }
            Ok(out)
        }
        fn lock(&self) -> Result<sigrelay_bridge::file_lock::ExclusiveLock, Error> {
            let path = self.path("state.lock");
            match fs::symlink_metadata(&path) {
                Ok(_) => Self::regular(&path)?,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(_) => return Err(Error::Unavailable),
            }
            // Never unlink this inode: all processes must lock the same file.
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .mode(0o600)
                .open(path)
                .map_err(|_| Error::Unavailable)?;
            sigrelay_bridge::file_lock::try_lock_exclusive(file).map_err(|_| Error::Unavailable)
        }
    }
    fn before_replace(error: io::Error) -> Error {
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Error::StorageFull,
            _ => Error::Unavailable,
        }
    }
    impl AtomicBlob for Files {
        fn barrier(&self, _ambiguous: bool) -> Result<Vec<u8>, Error> {
            let _lock = self.lock()?;
            if self.needs_sync.load(Ordering::Relaxed) {
                let current = self.path("state.enc");
                Self::regular(&current)?;
                File::open(&current)
                    .and_then(|file| file.sync_all())
                    .and_then(|()| self.sync_directory())
                    .map_err(|_| Error::Indeterminate)?;
                self.needs_sync.store(false, Ordering::Relaxed);
            }
            self.read_current()
        }
        fn finish_settle(&self, current: &[u8]) -> Result<(), Error> {
            let _lock = self.lock()?;
            let temporary = self.path("state.next");
            match fs::symlink_metadata(&temporary) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                Err(_) => return Err(Error::Unavailable),
                Ok(_) => Self::regular(&temporary)?,
            }
            if self.read_current()? != current {
                return Err(Error::Stale);
            }
            fs::remove_file(temporary).map_err(|_| Error::Unavailable)?;
            self.sync_directory().map_err(|_| Error::Unavailable)
        }
        fn read(&self) -> Result<Vec<u8>, Error> {
            let _lock = self.lock()?;
            self.read_current()
        }
        fn replace(&mut self, expected: Option<&[u8]>, next: &[u8]) -> Result<(), Error> {
            if next.is_empty() || next.len() > MAX_BLOB {
                return Err(Error::Rejected);
            }
            let _lock = self.lock()?;
            let path = self.path("state.enc");
            match (expected, fs::symlink_metadata(&path)) {
                (None, Err(e)) if e.kind() == std::io::ErrorKind::NotFound => (),
                (Some(before), Ok(_)) => {
                    if self.read_current()?.as_slice() != before {
                        return Err(Error::Stale);
                    }
                }
                (None, Ok(_)) | (Some(_), Err(_)) => return Err(Error::Stale),
                _ => return Err(Error::Unavailable),
            }
            let temporary = self.path("state.next");
            // Interrupted encrypted staging is never promoted on restart.
            match fs::symlink_metadata(&temporary) {
                Ok(_) => {
                    Self::regular(&temporary)?;
                    fs::remove_file(&temporary).map_err(|_| Error::Unavailable)?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(_) => return Err(Error::Unavailable),
            }
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temporary)
                .map_err(before_replace)?;
            file.write_all(next).map_err(before_replace)?;
            file.sync_all().map_err(before_replace)?;
            if let Err(error) = fs::rename(&temporary, &path) {
                if fs::symlink_metadata(&temporary).is_ok() {
                    return Err(before_replace(error));
                }
                self.needs_sync.store(true, Ordering::Relaxed);
                return Err(Error::Indeterminate);
            }
            self.needs_sync.store(true, Ordering::Relaxed);
            self.sync_directory().map_err(|_| Error::Indeterminate)?;
            self.needs_sync.store(false, Ordering::Relaxed);
            Ok(())
        }
    }
}
/// STORE-HISTORY C3b: the store's file system seam on Unix (dormant).
#[cfg(unix)]
pub mod osfs;
#[cfg(test)]
mod tests;
