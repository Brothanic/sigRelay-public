//! App-owned CE no-backup location and cross-process lifecycle serialization.
use crate::storage::files::Files;
use sigrelay_bridge::{
    file_lock::{try_lock_exclusive, ExclusiveLock},
    AbiStatus as E,
};
use sigrelay_store::{keys::PlatformKeys, Error};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};
pub const NAMESPACE: [u8; 32] = [0x58; 32];
pub fn status(e: Error) -> E {
    match e {
        Error::KeyMissing => E::KeyMissing,
        Error::KeyRecovery => E::KeyRecovery,
        Error::StorageFull => E::StorageFull,
        Error::Indeterminate => E::Indeterminate,
        Error::Rejected | Error::Stale => E::Rejected,
        Error::Unavailable => E::Unavailable,
        Error::FormatResetRequired => E::FormatResetRequired,
    }
}
pub struct Lease {
    directory: PathBuf,
    _guard: ExclusiveLock,
    namespace: [u8; 32],
}
impl Lease {
    /// Caller must supply the app-owned credential-encrypted noBackupFilesDir.
    pub fn acquire(no_backup: &Path) -> Result<Self, E> {
        Self::acquire_named(no_backup, "sigrelay-proto-v1", NAMESPACE)
    }
    fn acquire_named(no_backup: &Path, name: &str, namespace: [u8; 32]) -> Result<Self, E> {
        let root = fs::symlink_metadata(no_backup).map_err(|_| E::Unavailable)?;
        if !root.is_dir() {
            return Err(E::Rejected);
        }
        let directory = no_backup.join(name);
        match DirBuilder::new().mode(0o700).create(&directory) {
            Ok(()) => File::open(no_backup)
                .and_then(|d| d.sync_all())
                .map_err(|_| E::Unavailable)?,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(_) => return Err(E::Unavailable),
        }
        let m = fs::symlink_metadata(&directory).map_err(|_| E::Unavailable)?;
        if !m.is_dir() || m.permissions().mode() & 0o777 != 0o700 {
            return Err(E::Rejected);
        }
        let lock = directory.join("lifecycle.lock");
        if let Ok(m) = fs::symlink_metadata(&lock) {
            if !m.is_file() || m.permissions().mode() & 0o077 != 0 {
                return Err(E::Rejected);
            }
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(lock)
            .map_err(|_| E::Unavailable)?;
        let guard = try_lock_exclusive(file).map_err(|e| {
            if e.kind() == std::io::ErrorKind::WouldBlock {
                E::Busy
            } else {
                E::Unavailable
            }
        })?;
        Ok(Self {
            directory,
            _guard: guard,
            namespace,
        })
    }
    #[cfg(feature = "proto-app")]
    fn account_files(&self, keys: &mut impl PlatformKeys, create: bool) -> Result<Files, E> {
        let current = fs::symlink_metadata(self.directory.join("state.enc"));
        match current {
            Ok(_) if create => return Err(E::Rejected),
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                match keys.has_alias(&self.namespace) {
                    Ok(true) | Err(sigrelay_store::keys::KeyError::Rejected) => {
                        return Err(E::KeyRecovery)
                    }
                    // Creation can rely on the provider's atomic refusal of an existing alias.
                    _ if create => (),
                    _ => return Err(E::Unavailable),
                }
            }
            Err(_) => return Err(E::Unavailable),
        }
        let files = self.files()?;
        if create {
            match fs::symlink_metadata(self.directory.join("state.next")) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                _ => return Err(E::Rejected),
            }
        }
        Ok(files)
    }
    pub fn files(&self) -> Result<Files, E> {
        Files::new(self.directory.clone()).map_err(status)
    }
    /// Hold lifecycle AND blob locks. Keep both permanent lock inodes.
    /// Key destruction precedes file deletion: interrupted reset cannot expose old data.
    pub fn reset(&self, keys: &mut impl PlatformKeys) -> Result<(), E> {
        self.files()?
            .reset(|| {
                keys.destroy(&self.namespace)
                    .map_err(|_| Error::Unavailable)
            })
            .map_err(status)
    }
}
#[cfg(test)]
pub(crate) mod tests;

#[cfg(feature = "proto-app")]
pub mod proto;

#[cfg(feature = "proto-network")]
pub mod network;
