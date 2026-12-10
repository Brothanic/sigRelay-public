//! C3b: `OsFs` passes the shared conformance check on a real directory, keeps the mode and
//! error contract, poisons itself on a failed fsync, and takes the same lock as today's store
//! (`files::Files`, unchanged), in one process and across processes. The kept-descriptor
//! bookkeeping is tested with private access in `storage/osfs/tests.rs`.
use super::*;
use crate::storage::osfs::{self, OsFs};
use sigrelay_store::fs::{conformance, EntryKind, Fs, FsError};
use std::{io, os::unix::fs::MetadataExt, path::Path};

struct Os(Directory);
impl conformance::Directory for Os {
    type Fs = OsFs;
    fn handle(&self) -> OsFs {
        OsFs::new(self.0 .0.clone()).unwrap()
    }
    fn plant_other(&self, name: &str) {
        let path = self.0 .0.join(name);
        match name {
            "other-dir" => fs::create_dir(&path).unwrap(),
            // A link to a private regular file is still not one.
            "other-link" => symlink(self.0 .0.join("p"), &path).unwrap(),
            _ => wide(&path, 0o644),
        }
    }
}
fn wide(path: &Path, mode: u32) {
    fs::write(path, b"w").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}
fn perm(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().mode() & 0o7777
}

#[test]
fn osfs_passes_the_shared_conformance_check() {
    let dir = Os(Directory::new());
    assert_eq!(conformance::check(&dir), Ok(()));
    for name in ["b", "held", "p", "state.lock", "lifecycle.lock"] {
        assert_eq!(perm(&dir.0 .0.join(name)), 0o600, "{name}");
    }
}

/// Private is today's rule (manager 2026-11-29): a regular file without group or other bits.
/// 0400, 0700 and 0600 are accepted by every call and listed Private; 0640 and 0604 are refused
/// by every call and listed Other.
#[test]
fn osfs_private_follows_todays_rule() {
    let dir = Directory::new();
    let mut seam = OsFs::new(dir.0.clone()).unwrap();
    for (i, mode) in [0o400, 0o700, 0o600, 0o640, 0o604].into_iter().enumerate() {
        let name = format!("m{i}");
        wide(&dir.0.join(&name), mode);
        let listed = seam.list().unwrap().into_iter().find(|e| e.name == name);
        let listed = listed.map(|e| (e.kind, e.len));
        if mode & 0o077 == 0 {
            assert_eq!(listed, Some((EntryKind::Private, 1)), "{mode:o}");
            assert_eq!(seam.size(&name), Ok(1), "{mode:o}");
            let mut byte = [0];
            assert_eq!(seam.read_at(&name, 0, &mut byte), Ok(()), "{mode:o}");
            assert_eq!(&byte, b"w");
            assert_eq!(seam.sync(&name), Ok(()), "{mode:o}");
            continue;
        }
        assert_eq!(listed, Some((EntryKind::Other, 0)), "{mode:o}");
        assert_eq!(seam.size(&name), Err(FsError::Rejected), "{mode:o}");
        assert_eq!(seam.read_at(&name, 0, &mut []), Err(FsError::Rejected));
        assert_eq!(seam.append(&name, 1, b"x"), Err(FsError::Rejected));
        assert_eq!(seam.sync(&name), Err(FsError::Rejected));
        assert_eq!(seam.remove(&name), Err(FsError::Rejected));
        assert_eq!(seam.lock(&name).err(), Some(FsError::Rejected));
    }
    seam.create("new", b"n").unwrap();
    let created = perm(&dir.0.join("new"));
    assert_eq!(created, 0o600, "new files are exactly 0600");
}

/// For every mode of an existing `state.lock`, the seam's lock and today's store answer alike,
/// and where the lock can be taken each excludes the other. The one difference is a 0400 lock
/// file: today's store opens it read-write and fails (Unavailable for a non-root user), the
/// seam locks it read-only (`osfs_locks_a_0400_lock_file_read_only`).
#[test]
fn osfs_lock_matches_todays_store_for_each_lock_mode() {
    for mode in [0o600, 0o700, 0o400, 0o640, 0o604] {
        let dir = Directory::new();
        dir.files().replace(None, b"c").unwrap();
        let path = dir.0.join("state.lock");
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let seam = OsFs::new(dir.0.clone()).unwrap();
        let class = |e: Option<FsError>| e.map(|e| format!("{e:?}"));
        let ours = class(seam.lock("state.lock").err());
        let theirs = dir.files().read().err().map(|e| format!("{e:?}"));
        if mode != 0o400 {
            assert_eq!(ours, theirs, "{mode:o}");
        }
        match mode {
            0o600 | 0o700 | 0o400 => assert_eq!(ours, None, "{mode:o}"),
            0o640 | 0o604 => assert_eq!(ours.as_deref(), Some("Rejected"), "{mode:o}"),
            _ => (),
        }
        if ours.is_some() {
            continue;
        }
        let held = seam.lock("state.lock").unwrap();
        assert_eq!(dir.files().read(), Err(Error::Unavailable), "{mode:o}");
        drop(held);
        let raw = fs::File::open(&path).unwrap();
        let held = sigrelay_bridge::file_lock::try_lock_exclusive(raw).unwrap();
        let busy = seam.lock("state.lock").err();
        assert_eq!(busy, Some(FsError::Unavailable), "{mode:o}");
        drop(held);
        if theirs.is_none() {
            assert_eq!(dir.files().read().unwrap(), b"c");
        }
        assert_eq!(perm(&path), mode, "the lock never changes the file's mode");
    }
}

/// Manager 2026-11-29 (Q3): a private `state.lock` without the owner's write bit is locked
/// through a read-only descriptor, on the same inode, and still excludes a second holder (another
/// handle, or today's flock) until it is released; its mode and inode stay as they were.
#[test]
fn osfs_locks_a_0400_lock_file_read_only() {
    let dir = Directory::new();
    dir.files().replace(None, b"c").unwrap();
    let path = dir.0.join("state.lock");
    let before = inode(&path);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o400)).unwrap();
    let one = OsFs::new(dir.0.clone()).unwrap();
    let two = OsFs::new(dir.0.clone()).unwrap();
    let held = one.lock("state.lock").unwrap();
    assert_eq!(two.lock("state.lock").err(), Some(FsError::Unavailable));
    assert_eq!(one.lock("state.lock").err(), Some(FsError::Unavailable));
    let contender = fs::File::open(&path).unwrap();
    let raw = sigrelay_bridge::file_lock::try_lock_exclusive(contender);
    let raw = raw.err().map(|e| e.kind());
    let blocked = Some(io::ErrorKind::WouldBlock);
    assert_eq!(raw, blocked, "today's flock is excluded");
    drop(held);
    let again = two.lock("state.lock").unwrap();
    assert_eq!(one.lock("state.lock").err(), Some(FsError::Unavailable));
    drop(again);
    let raw = sigrelay_bridge::file_lock::try_lock_exclusive(fs::File::open(&path).unwrap());
    let raw = raw.unwrap();
    assert_eq!(one.lock("state.lock").err(), Some(FsError::Unavailable));
    drop(raw);
    assert_eq!(perm(&path), 0o400);
    assert_eq!(inode(&path), before);
    // A missing lock file is still created read-write, never through the read-only path.
    let fresh = Directory::new();
    let seam = OsFs::new(fresh.0.clone()).unwrap();
    drop(seam.lock("state.lock").unwrap());
    assert_eq!(perm(&fresh.0.join("state.lock")), 0o600);
}

#[test]
fn osfs_refuses_a_shared_or_linked_directory_and_maps_os_errors() {
    let dir = Directory::new();
    for mode in [0o755, 0o771, 0o710] {
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(mode)).unwrap();
        assert!(matches!(OsFs::new(dir.0.clone()), Err(FsError::Rejected)));
    }
    fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700)).unwrap();
    let link = dir.0.with_extension("link");
    symlink(&dir.0, &link).unwrap();
    assert!(matches!(OsFs::new(link.clone()), Err(FsError::Rejected)));
    fs::remove_file(&link).unwrap();
    assert!(matches!(OsFs::new(link), Err(FsError::NotFound)));
    // Design §3.1: space and quota from any call are StorageFull, a device error is Io.
    let cases = [
        (libc::ENOSPC, FsError::StorageFull),
        (libc::EDQUOT, FsError::StorageFull),
        (libc::EIO, FsError::Io),
        (libc::ENOENT, FsError::NotFound),
        (libc::EEXIST, FsError::Exists),
        (libc::EACCES, FsError::Unavailable),
        (libc::EWOULDBLOCK, FsError::Unavailable),
        (libc::EROFS, FsError::Unavailable),
    ];
    for (raw, want) in cases {
        let got = osfs::error(&io::Error::from_raw_os_error(raw));
        assert_eq!(got, want, "{raw}");
    }
}

fn inode(path: &Path) -> (u64, u64) {
    let m = fs::symlink_metadata(path).unwrap();
    (m.dev(), m.ino())
}

/// The lock of today's store and the seam's lock are one flock on one permanent inode, in the
/// directory the real lease hands out; a linked lock file is refused, never followed.
#[test]
fn osfs_and_todays_store_exclude_each_other_on_the_lease_directory() {
    let root = Directory::new();
    let lease = crate::lifecycle::Lease::acquire(&root.0).unwrap();
    let path = root.0.join("sigrelay-proto-v1");
    let mut files = lease.files().unwrap();
    files.replace(None, b"ciphertext").unwrap();
    let lock = inode(&path.join("state.lock"));
    let seam = OsFs::new(path.clone()).unwrap();
    let held = seam.lock("state.lock").unwrap();
    assert_eq!(files.read(), Err(Error::Unavailable));
    let next = files.replace(Some(b"ciphertext"), b"next");
    assert_eq!(next, Err(Error::Unavailable));
    assert_eq!(files.barrier(false), Err(Error::Unavailable));
    assert_eq!(files.reset(|| Ok(())), Err(Error::Unavailable));
    drop(held);
    // Today's store takes this exact flock on the same file (storage.rs `Files::lock`).
    let raw = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path.join("state.lock"))
        .unwrap();
    let held = sigrelay_bridge::file_lock::try_lock_exclusive(raw).unwrap();
    assert_eq!(seam.lock("state.lock").err(), Some(FsError::Unavailable));
    drop(held);
    files.replace(Some(b"ciphertext"), b"next").unwrap();
    drop(seam.lock("state.lock").unwrap());
    assert_eq!(inode(&path.join("state.lock")), lock, "one permanent inode");
    assert_eq!(files.read().unwrap(), b"next");
    let outside = Directory::new();
    fs::remove_file(path.join("state.lock")).unwrap();
    symlink(outside.0.join("absent"), path.join("state.lock")).unwrap();
    assert_eq!(seam.lock("state.lock").err(), Some(FsError::Rejected));
    assert!(!outside.0.join("absent").exists());
}

thread_local! {
    static FAIL_NEXT_SYNC: std::cell::Cell<Option<i32>> = const { std::cell::Cell::new(None) };
}
/// The fault hook of these tests: the next fsync on this thread fails with the set errno.
fn fault(_: &Path) -> Option<io::Error> {
    FAIL_NEXT_SYNC
        .with(|f| f.take())
        .map(io::Error::from_raw_os_error)
}
fn fail_next_sync(errno: i32) {
    FAIL_NEXT_SYNC.with(|f| f.set(Some(errno)));
}
/// After poisoning with `class`: every mutating and sync call fails with it, reads and the
/// lock work, and a new instance on the same directory works.
fn assert_poisoned(dir: &Path, seam: &mut OsFs, class: FsError) {
    assert_eq!(seam.poisoned(), Some(class));
    let poisoned = Err(class);
    assert_eq!(seam.create("new", b"n"), poisoned, "create");
    assert_eq!(seam.append("a", 1, b"x"), poisoned, "append");
    assert_eq!(seam.truncate("a", 0), poisoned, "truncate");
    assert_eq!(seam.rename("a", "b"), poisoned, "rename");
    assert_eq!(seam.remove("a"), poisoned, "remove");
    assert_eq!(seam.sync("a"), poisoned, "sync");
    assert_eq!(seam.sync_dir(), poisoned, "sync_dir");
    assert_eq!(seam.size("a"), Ok(1), "reads continue");
    let mut byte = [0];
    assert_eq!(seam.read_at("a", 0, &mut byte), Ok(()));
    assert!(seam.list().is_ok());
    drop(seam.lock("state.lock").unwrap());
    let mut fresh = OsFs::new(dir.to_path_buf()).unwrap();
    assert_eq!(fresh.poisoned(), None);
    fresh.create("again", b"g").unwrap();
    fresh.sync("again").unwrap();
    fresh.sync_dir().unwrap();
    fresh.remove("again").unwrap();
}

/// Round 4 (manager decision; L2R3-ASTRA-01..03): a failed fsync is returned and poisons the
/// whole instance, whether it ran through the writing descriptor, a new descriptor of a file
/// this instance never wrote, or the directory. The class is StorageFull for a full device and
/// Io for anything else, from the first failure.
#[test]
fn osfs_any_sync_failure_poisons_the_instance() {
    for case in ["kept", "fresh", "directory"] {
        for (errno, returned, class) in [
            (libc::EIO, FsError::Io, FsError::Io),
            (libc::ENOSPC, FsError::StorageFull, FsError::StorageFull),
            (libc::EROFS, FsError::Unavailable, FsError::Io),
        ] {
            let dir = Directory::new();
            let mut seam = OsFs::with_sync_fault(dir.0.clone(), fault).unwrap();
            match case {
                "kept" => seam.create("a", b"1").unwrap(),
                _ => wide(&dir.0.join("a"), 0o600),
            }
            fail_next_sync(errno);
            let got = match case {
                "directory" => seam.sync_dir(),
                _ => seam.sync("a"),
            };
            assert_eq!(got, Err(returned), "{case} {errno}");
            assert_poisoned(&dir.0, &mut seam, class);
        }
    }
}

/// Nothing clears the poison: not a successful later fsync, a rename of a name onto itself, a
/// metadata error or a refused call.
#[test]
fn osfs_poison_survives_self_rename_and_metadata_errors() {
    let dir = Directory::new();
    let mut seam = OsFs::with_sync_fault(dir.0.clone(), fault).unwrap();
    seam.create("a", b"1").unwrap();
    fail_next_sync(libc::EIO);
    assert_eq!(seam.sync("a"), Err(FsError::Io));
    assert_eq!(seam.rename("a", "a"), Err(FsError::Io), "self-rename");
    assert_eq!(seam.size("gone"), Err(FsError::NotFound));
    assert_eq!(seam.read_at("a", 5, &mut [0]), Err(FsError::Rejected));
    assert_eq!(seam.sync("gone"), Err(FsError::Io));
    assert_eq!(seam.sync(".."), Err(FsError::Io));
    assert_eq!(seam.sync("a"), Err(FsError::Io), "the hook no longer fails");
    assert_poisoned(&dir.0, &mut seam, FsError::Io);
}

/// Round 5 (L2R4-ASTRA-01): a file with a second name is refused by every call, before any
/// write or sync acknowledgement, and listed Other; a lock file with a second name too. Once
/// the alias is gone, the writer's error still poisons through the kept descriptor.
#[test]
fn osfs_refuses_hard_link_aliases() {
    let dir = Directory::new();
    let mut seam = OsFs::with_sync_fault(dir.0.clone(), fault).unwrap();
    seam.create("a", b"1").unwrap();
    seam.create("x", b"x").unwrap();
    fs::hard_link(dir.0.join("a"), dir.0.join("h")).unwrap();
    let rejected = Err(FsError::Rejected);
    for name in ["a", "h"] {
        assert_eq!(seam.sync(name), rejected, "sync {name}");
        assert_eq!(seam.size(name), Err(FsError::Rejected), "size {name}");
        assert_eq!(seam.read_at(name, 0, &mut [0]), rejected, "read {name}");
        assert_eq!(seam.append(name, 1, b"2"), rejected, "append {name}");
        assert_eq!(seam.truncate(name, 0), rejected, "truncate {name}");
        assert_eq!(seam.remove(name), rejected, "remove {name}");
        assert_eq!(seam.rename(name, "y"), rejected, "rename from {name}");
        assert_eq!(seam.rename("x", name), rejected, "rename onto {name}");
    }
    let listed = seam.list().unwrap();
    for e in listed.iter().filter(|e| e.name == "a" || e.name == "h") {
        assert_eq!((e.kind, e.len), (EntryKind::Other, 0), "{}", e.name);
    }
    assert_eq!(seam.poisoned(), None, "a refusal is not a sync failure");
    fs::remove_file(dir.0.join("h")).unwrap();
    fail_next_sync(libc::EIO);
    assert_eq!(
        seam.sync("a"),
        Err(FsError::Io),
        "the writer's error still poisons"
    );
    assert_poisoned(&dir.0, &mut seam, FsError::Io);
    // A lock file with a second name is refused as well.
    let locks = Directory::new();
    wide(&locks.0.join("state.lock"), 0o600);
    fs::hard_link(locks.0.join("state.lock"), locks.0.join("alias")).unwrap();
    let lock = OsFs::new(locks.0.clone()).unwrap().lock("state.lock").err();
    assert_eq!(lock, Some(FsError::Rejected));
}

fn panicking(_: &Path) -> Option<io::Error> {
    std::panic::panic_any("fault hook panicked")
}

/// Round 5 (L2R4-ASTRA-02): a hook that panics after a real successful fsync poisons the
/// instance (fail closed) and the panic continues; a real failure poisons before the hook
/// could run (`storage::osfs::tests::a_real_fsync_failure_poisons_before_the_hook`).
#[test]
fn osfs_a_panicking_hook_poisons_the_instance() {
    let dir = Directory::new();
    let mut seam = OsFs::with_sync_fault(dir.0.clone(), panicking).unwrap();
    seam.create("a", b"1").unwrap();
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| seam.sync("a")));
    assert!(caught.is_err(), "the hook's panic continues");
    assert_eq!(seam.poisoned(), Some(FsError::Io));
    assert_eq!(seam.create("b", b"b"), Err(FsError::Io));
    assert_eq!(
        seam.sync_dir(),
        Err(FsError::Io),
        "refused before any hook runs"
    );
    assert_eq!(seam.size("a"), Ok(1));
}

fn never(_: &Path) -> Option<io::Error> {
    None
}

/// The fault hook can only add failures: a hook that never fails gives the same results and
/// the same directory as `OsFs::new`, with every fsync run for real (the hook is consulted only
/// after the real fsync, and its type has no success value).
#[test]
fn osfs_a_fault_hook_that_never_fails_changes_nothing() {
    let run = |mut seam: OsFs| {
        let results = vec![
            seam.create("a", b"12"),
            seam.append("a", 2, b"3"),
            seam.sync("a"),
            seam.create("b", b"b"),
            seam.rename("b", "a"),
            seam.sync("a"),
            seam.truncate("a", 0),
            seam.sync("a"),
            seam.sync_dir(),
            seam.remove("a"),
            seam.sync_dir(),
        ];
        (results, seam.poisoned())
    };
    let (one, two) = (Directory::new(), Directory::new());
    let plain = run(OsFs::new(one.0.clone()).unwrap());
    let hooked = run(OsFs::with_sync_fault(two.0.clone(), never).unwrap());
    assert_eq!(plain, hooked);
    assert_eq!(plain, (vec![Ok(()); 11], None));
}

/// L2-ASTRA-02: a metadata error while listing is the listing's error, mapped per §3.1; only a
/// name that vanished after the directory read is left out.
#[test]
fn osfs_listing_reports_metadata_errors() {
    let errno = |n| Err(io::Error::from_raw_os_error(n));
    assert_eq!(osfs::listed("x".into(), errno(libc::EIO)), Err(FsError::Io));
    let full = Err(FsError::StorageFull);
    assert_eq!(osfs::listed("x".into(), errno(libc::ENOSPC)), full);
    assert_eq!(osfs::listed("x".into(), errno(libc::EDQUOT)), full);
    let busy = Err(FsError::Unavailable);
    assert_eq!(osfs::listed("x".into(), errno(libc::EACCES)), busy);
    assert_eq!(osfs::listed("x".into(), errno(libc::ENOENT)), Ok(None));
    let dir = Directory::new();
    wide(&dir.0.join("p"), 0o600);
    let m = fs::symlink_metadata(dir.0.join("p"));
    let private = sigrelay_store::fs::Entry {
        name: "p".into(),
        kind: EntryKind::Private,
        len: 1,
    };
    assert_eq!(osfs::listed("p".into(), m), Ok(Some(private)));
}

#[test]
fn osfs_umask_child_process() {
    let Some(path) = std::env::var_os("SIGRELAY_TEST_OSFS_UMASK_DIR") else {
        return;
    };
    let path = PathBuf::from(path);
    let mut seam = OsFs::new(path.clone()).unwrap();
    drop(seam.lock("state.lock").unwrap());
    assert_eq!(perm(&path.join("state.lock")), 0o600);
    drop(seam.lock("state.lock").unwrap());
    seam.create("data", b"d").unwrap();
    seam.sync("data").unwrap();
    assert_eq!(perm(&path.join("data")), 0o600);
    let mut byte = [0];
    seam.read_at("data", 0, &mut byte).unwrap();
}

/// L2-ASTRA-03: under a umask that clears every bit, a new lock file and a new data file are
/// still 0600, so the creator and a later opener (here the parent) can open them again.
#[test]
fn osfs_new_files_are_0600_under_a_restrictive_umask() {
    let dir = Directory::new();
    let exe = std::env::current_exe().unwrap();
    let script = "umask 0777 && exec \"$0\" --exact storage::tests::osfs::osfs_umask_child_process";
    let output = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg(exe)
        .env("SIGRELAY_TEST_OSFS_UMASK_DIR", &dir.0)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{stdout}");
    assert!(
        stdout.contains("test result: ok. 1 passed; 0 failed"),
        "{stdout}"
    );
    assert_eq!(perm(&dir.0.join("state.lock")), 0o600);
    assert_eq!(perm(&dir.0.join("data")), 0o600);
    let seam = OsFs::new(dir.0.clone()).unwrap();
    drop(seam.lock("state.lock").unwrap());
}

/// L2-ASTRA-04: only EACCES on an existing lock file falls back to a read-only descriptor.
#[test]
fn osfs_falls_back_to_read_only_only_on_eacces() {
    let e = io::Error::from_raw_os_error;
    assert!(osfs::read_only_fallback(true, &e(libc::EACCES)));
    assert!(!osfs::read_only_fallback(true, &e(libc::EPERM)));
    assert!(!osfs::read_only_fallback(false, &e(libc::EACCES)));
    assert!(!osfs::read_only_fallback(true, &e(libc::EROFS)));
    // A real EPERM: an immutable lock file opens read-only but not for writing.
    #[cfg(target_os = "macos")]
    {
        let dir = Directory::new();
        let path = dir.0.join("state.lock");
        wide(&path, 0o600);
        let flags = |flag: &str| {
            let status = std::process::Command::new("chflags")
                .arg(flag)
                .arg(&path)
                .status()
                .unwrap();
            assert!(status.success(), "chflags {flag}");
        };
        flags("uchg");
        let got = OsFs::new(dir.0.clone()).unwrap().lock("state.lock").err();
        flags("nouchg");
        assert_eq!(
            got,
            Some(FsError::Unavailable),
            "EPERM is not a read-only fallback"
        );
    }
}

#[test]
fn osfs_lock_child_process() {
    let Some(path) = std::env::var_os("SIGRELAY_TEST_OSFS_LOCK_DIR") else {
        return;
    };
    let path = PathBuf::from(path);
    let action = std::env::var("SIGRELAY_TEST_OSFS_ACTION").unwrap();
    let expect = std::env::var("SIGRELAY_TEST_OSFS_EXPECT").unwrap();
    match action.as_str() {
        "seam" => {
            let got = OsFs::new(path).unwrap().lock("state.lock").map(drop);
            let want = match expect.as_str() {
                "busy" => Err(FsError::Unavailable),
                _ => Ok(()),
            };
            assert_eq!(got, want, "seam {expect}");
        }
        "store" => {
            // busy (contended) and refused (0400, uncontended) are the same exact status.
            let mut files = Files::new(path).unwrap();
            let want = match expect.as_str() {
                "ok" => Ok(()),
                _ => Err(Error::Unavailable),
            };
            assert_eq!(files.read().map(drop), want, "store read {expect}");
            let replaced = files.replace(Some(b"c"), b"c");
            assert_eq!(replaced, want, "store replace {expect}");
        }
        _ => {
            // Today's flock on a read-only descriptor.
            let file = fs::File::open(path.join("state.lock")).unwrap();
            let got = sigrelay_bridge::file_lock::try_lock_exclusive(file);
            let got = got.map(drop).map_err(|e| e.kind());
            let want = match expect.as_str() {
                "busy" => Err(io::ErrorKind::WouldBlock),
                _ => Ok(()),
            };
            assert_eq!(got, want, "read-only flock {expect}");
        }
    }
}

fn child(dir: &Path, action: &str, expect: &str) {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "storage::tests::osfs::osfs_lock_child_process"])
        .env("SIGRELAY_TEST_OSFS_LOCK_DIR", dir)
        .env("SIGRELAY_TEST_OSFS_ACTION", action)
        .env("SIGRELAY_TEST_OSFS_EXPECT", expect)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{action} {expect}: {stdout}");
    assert!(
        stdout.contains("test result: ok. 1 passed; 0 failed"),
        "{stdout}"
    );
}

/// L2-ASTRA-06, writable lock file, across processes: today's unchanged `Files::reset` holds its
/// genuine lock during its callback, and a child's seam lock is busy then; after release it
/// succeeds. A parent seam lock makes a child's `Files` read and replace exactly Unavailable,
/// and a child's read-only flock busy; after release both succeed. One inode, mode unchanged.
#[test]
fn osfs_and_todays_store_processes_exclude_each_other() {
    let dir = Directory::new();
    dir.files().replace(None, b"c").unwrap();
    let lock = dir.0.join("state.lock");
    let before = (inode(&lock), perm(&lock));
    let mut inside = false;
    dir.files()
        .reset(|| {
            child(&dir.0, "seam", "busy");
            inside = true;
            Ok(())
        })
        .unwrap();
    assert!(inside, "the child ran while reset held the store lock");
    child(&dir.0, "seam", "ok");
    dir.files().replace(None, b"c").unwrap();
    let seam = OsFs::new(dir.0.clone()).unwrap();
    let held = seam.lock("state.lock").unwrap();
    child(&dir.0, "store", "busy");
    child(&dir.0, "flock-ro", "busy");
    child(&dir.0, "seam", "busy");
    drop(held);
    child(&dir.0, "store", "ok");
    child(&dir.0, "flock-ro", "ok");
    assert_eq!((inode(&lock), perm(&lock)), before);
}

fn root() -> bool {
    let output = std::process::Command::new("id").arg("-u").output().unwrap();
    String::from_utf8_lossy(&output.stdout).trim() == "0"
}

/// L2-ASTRA-06, 0400 lock file, across processes with an unprivileged child: a parent
/// read-only flock makes the child's seam lock busy, and the uncontended control succeeds; a
/// parent seam lock (read-only fallback) makes the child's read-only flock and seam lock busy,
/// and the control succeeds. Today's `Files` refuses the file on its own, uncontended, because
/// it opens the lock read-write (EACCES); that refusal is not contention. Inode and mode stay.
#[test]
fn osfs_0400_lock_excludes_across_processes() {
    let dir = Directory::new();
    dir.files().replace(None, b"c").unwrap();
    let lock = dir.0.join("state.lock");
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o400)).unwrap();
    let before = (inode(&lock), perm(&lock));
    if root() {
        // A privileged process can open a 0400 file read-write; only the seam's half applies.
        eprintln!("running as root: today's store opens the 0400 lock file");
    } else {
        let rw = fs::OpenOptions::new().read(true).write(true).open(&lock);
        let denied = rw.err().and_then(|e| e.raw_os_error());
        assert_eq!(denied, Some(libc::EACCES));
        child(&dir.0, "store", "refused");
    }
    let raw = fs::File::open(&lock).unwrap();
    let held = sigrelay_bridge::file_lock::try_lock_exclusive(raw).unwrap();
    child(&dir.0, "seam", "busy");
    drop(held);
    child(&dir.0, "seam", "ok");
    let seam = OsFs::new(dir.0.clone()).unwrap();
    let held = seam.lock("state.lock").unwrap();
    child(&dir.0, "flock-ro", "busy");
    child(&dir.0, "seam", "busy");
    drop(held);
    child(&dir.0, "flock-ro", "ok");
    assert_eq!((inode(&lock), perm(&lock)), before);
}
