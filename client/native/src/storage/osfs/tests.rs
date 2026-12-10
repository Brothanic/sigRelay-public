//! OsFs kept-descriptor bookkeeping (L2-ASTRA-01, L2R3-ASTRA-01/02, L2R4-ASTRA-01) and the
//! fsync poisoning order (L2R4-ASTRA-02), with private access. The
//! public behaviour (poisoning, the fault hook, conformance, locks) is tested in
//! `storage/tests/osfs.rs`.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "synthetic file system fixtures"
)]
use super::*;
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicU64, Ordering};

static SERIAL: AtomicU64 = AtomicU64::new(0);
struct Dir(PathBuf);
impl Dir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "sigrelay-osfs-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        Self(path)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
/// The kept names, each with the inode its descriptor was opened on and that descriptor's
/// number, which tells the original open description from a newer one of the same inode.
fn kept(seam: &OsFs) -> Vec<(String, u64, i32)> {
    seam.written
        .iter()
        .map(|(name, k)| (name.clone(), k.ino, k.file.as_raw_fd()))
        .collect()
}
fn ino(dir: &Dir, name: &str) -> u64 {
    fs::symlink_metadata(dir.0.join(name)).unwrap().ino()
}

/// The descriptor that first wrote a name is kept, with the identity taken before the write,
/// until that name's sync; later writes of the same inode keep that same descriptor; a rename
/// moves it, a self-rename changes nothing, and a removal or replacement drops it. While an
/// outside hard link makes the file an alias (round 5), every call refuses it and the writer
/// stays kept.
#[test]
fn the_writing_descriptor_is_kept_until_its_sync() {
    let dir = Dir::new();
    let mut seam = OsFs::new(dir.0.clone()).unwrap();
    seam.create("a", b"1").unwrap();
    let a = ino(&dir, "a");
    let first = kept(&seam);
    assert_eq!(first.len(), 1);
    assert_eq!((first[0].0.as_str(), first[0].1), ("a", a));
    // Checked after each write: while the original descriptor is open, a newer one of the same
    // inode has another number (after two writes a freed number could be reused).
    seam.append("a", 1, b"2").unwrap();
    assert_eq!(kept(&seam), first, "append keeps the oldest descriptor");
    seam.truncate("a", 2).unwrap();
    assert_eq!(kept(&seam), first, "truncate keeps the oldest descriptor");
    seam.sync("a").unwrap();
    assert!(kept(&seam).is_empty());
    seam.append("a", 2, b"3").unwrap();
    let writer = kept(&seam);
    seam.rename("a", "a").unwrap();
    assert_eq!(kept(&seam), writer, "a self-rename keeps the writer");
    fs::hard_link(dir.0.join("a"), dir.0.join("h")).unwrap();
    for name in ["a", "h"] {
        assert_eq!(seam.sync(name), Err(FsError::Rejected), "sync {name}");
        assert_eq!(seam.remove(name), Err(FsError::Rejected), "remove {name}");
        assert_eq!(seam.append(name, 3, b"x"), Err(FsError::Rejected));
    }
    assert_eq!(seam.rename("a", "b"), Err(FsError::Rejected));
    assert_eq!(kept(&seam), writer, "an alias never drops the writer");
    fs::remove_file(dir.0.join("h")).unwrap();
    seam.rename("a", "b").unwrap();
    let moved: Vec<_> = writer
        .iter()
        .map(|(_, i, fd)| ("b".to_owned(), *i, *fd))
        .collect();
    assert_eq!(kept(&seam), moved, "the descriptor follows the inode");
    seam.create("c", b"c").unwrap();
    let c = ino(&dir, "c");
    seam.rename("c", "b").unwrap();
    let after = kept(&seam);
    assert_eq!(
        (after[0].0.as_str(), after[0].1),
        ("b", c),
        "the replaced writer is gone"
    );
    seam.remove("b").unwrap();
    assert!(kept(&seam).is_empty());
    // Replaced outside this instance: the old writer and the new inode are both synced.
    seam.create("d", b"d").unwrap();
    fs::write(dir.0.join("e"), b"e").unwrap();
    fs::set_permissions(dir.0.join("e"), fs::Permissions::from_mode(0o600)).unwrap();
    fs::rename(dir.0.join("e"), dir.0.join("d")).unwrap();
    seam.sync("d").unwrap();
    assert!(kept(&seam).is_empty());
    assert_eq!(seam.poisoned(), None);
}

fn unreachable_hook(_: &Path) -> Option<io::Error> {
    std::panic::panic_any("the fault hook ran after a real fsync failure")
}

/// L2R4-ASTRA-02 / round 5: a real fsync failure (a pipe's fsync always fails) poisons the
/// instance before the fault hook could run, so even a hook that panics cannot interrupt it.
#[test]
fn a_real_fsync_failure_poisons_before_the_hook() {
    let dir = Dir::new();
    let mut seam = OsFs::with_sync_fault(dir.0.clone(), unreachable_hook).unwrap();
    let (reader, _writer) = io::pipe().unwrap();
    let pipe = File::from(std::os::fd::OwnedFd::from(reader));
    let synced = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        seam.fsync(Path::new("pipe"), &pipe)
    }));
    let Ok(result) = synced else {
        std::panic::panic_any("the hook ran before the real failure was recorded");
    };
    assert!(result.is_err(), "a pipe's fsync fails");
    assert_eq!(seam.poisoned(), Some(FsError::Io));
    assert_eq!(seam.create("x", b"x"), Err(FsError::Io));
}
