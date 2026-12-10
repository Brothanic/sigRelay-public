//! One fixed CE no-backup operational public record, never diagnostics/evidence.
use sigrelay_bridge::AbiStatus as E;
use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::Write,
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::Path,
};
pub const DIRECTORY: &str = "sigrelay-proto-network-export";
pub const FILE: &str = "session-public.bin";
pub fn write(root: &Path, bytes: &[u8]) -> Result<(), E> {
    let dir = root.join(DIRECTORY);
    match DirBuilder::new().mode(0o700).create(&dir) {
        Ok(()) => (),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(_) => return Err(E::Unavailable),
    }
    let meta = fs::symlink_metadata(&dir).map_err(|_| E::Unavailable)?;
    if !meta.is_dir() || meta.mode() & 0o777 != 0o700 {
        return Err(E::Rejected);
    }
    // O_EXCL prevents following/replacing an unexpected existing file. The runner
    // removes this exact export after transfer. Open does not replace an export.
    let path = dir.join(FILE);
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
    {
        Ok(mut f) => {
            f.write_all(bytes)
                .and_then(|()| f.sync_all())
                .map_err(|_| E::Unavailable)?;
            Ok(())
        }
        Err(_) => Err(E::Unavailable),
    }
}

pub fn remove(root: &Path) -> Result<(), E> {
    let dir = root.join(DIRECTORY);
    match fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Ok(m) if m.is_dir() && m.mode() & 0o777 == 0o700 => (),
        _ => return Err(E::Rejected),
    }
    let path = dir.join(FILE);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Ok(m) if m.is_file() && m.nlink() == 1 && m.mode() & 0o777 == 0o600 && m.len() <= 16384 => {
            fs::remove_file(path).map_err(|_| E::Unavailable)
        }
        _ => Err(E::Rejected),
    }
}
