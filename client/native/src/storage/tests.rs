#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic filesystem failure fixtures"
)]
#![cfg(unix)]
use super::{files::Files, OsRandom};
use sigrelay_crypto::messaging::payload_equal;
use sigrelay_store::{
    keys::{KeyError, PlatformKeys},
    protected::{AtomicBlob, Bundle, ProtectedStore},
    Error, History, Snapshot, Store,
};
use std::{
    fs,
    os::unix::fs::{symlink, PermissionsExt},
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
};
use zeroize::Zeroizing;
mod osfs;
mod refresh_restart;

static SERIAL: AtomicU64 = AtomicU64::new(0);
struct Directory(PathBuf);
impl Directory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "sigrelay-encrypted-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        Self(path)
    }
    fn files(&self) -> Files {
        Files::new(self.0.clone()).unwrap()
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
// Opaque wrapping service double: all roots/context stay in test memory, and the
// only persisted reference is an inert label. Not a portable protection provider.
#[derive(Clone, Default)]
struct Keys(Arc<Mutex<KeyState>>);
#[derive(Default)]
struct KeyState {
    created: bool,
    root: Option<(Vec<u8>, Zeroizing<Vec<u8>>)>,
}
impl PlatformKeys for Keys {
    fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        let mut state = self.0.lock().unwrap();
        if state.created {
            return Err(KeyError::Rejected);
        }
        state.created = true;
        Ok(())
    }
    fn seal(&mut self, _: &[u8; 32], context: &[u8], plain: &[u8]) -> Result<Vec<u8>, KeyError> {
        let mut state = self.0.lock().unwrap();
        if !state.created {
            return Err(KeyError::Missing);
        }
        state.root = Some((context.to_vec(), Zeroizing::new(plain.to_vec())));
        Ok(b"opaque test root handle".to_vec())
    }
    fn open(
        &mut self,
        _: &[u8; 32],
        context: &[u8],
        wrapped: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        let guard = self.0.lock().unwrap();
        let (old, root) = guard.root.as_ref().ok_or(KeyError::Missing)?;
        if old != context || wrapped != b"opaque test root handle" {
            return Err(KeyError::Rejected);
        }
        Ok(root.clone())
    }
    fn destroy(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        *self.0.lock().unwrap() = KeyState::default();
        Ok(())
    }
}
type Protected = ProtectedStore<Files, Keys, OsRandom>;
fn bundle() -> Bundle {
    let mut snapshot = Snapshot::empty([3; 32], 0x8300).unwrap();
    snapshot.history.push(History {
        payload_id: [4; 32],
        schema: 0x8000,
        text: Zeroizing::new(b"sensitive local history canary".to_vec()),
    });
    Bundle {
        authority: Zeroizing::new(b"sensitive account authority canary".to_vec()),
        snapshot,
    }
}
#[test]
fn encrypted_restart_orphan_temp_and_no_plaintext_files() {
    let dir = Directory::new();
    let keys = Keys::default();
    let mut s = Protected::create(dir.files(), keys.clone(), OsRandom, [5; 32], bundle()).unwrap();
    let mut next = s.load().unwrap();
    next.receiver.floor = 9;
    s.commit(0, next).unwrap();
    let before = fs::read(dir.0.join("state.enc")).unwrap();
    fs::write(dir.0.join("state.next"), &before[..before.len() / 2]).unwrap();
    fs::set_permissions(dir.0.join("state.next"), fs::Permissions::from_mode(0o600)).unwrap();
    drop(s);
    let mut s = Protected::open(dir.files(), keys, OsRandom, [5; 32]).unwrap();
    assert!(!dir.0.join("state.next").exists());
    let b = s.load_bundle().unwrap();
    assert_eq!(b.snapshot.revision, 1);
    assert_eq!(b.snapshot.receiver.floor, 9);
    assert!(
        payload_equal(&b.authority, &bundle().authority),
        "restart retains authority"
    );
    for entry in fs::read_dir(&dir.0).unwrap() {
        let path = entry.unwrap().path();
        let bytes = fs::read(&path).unwrap();
        for secret in [&*b.authority, &*b.snapshot.history[0].text] {
            assert!(
                !bytes
                    .windows(secret.len())
                    .any(|x| payload_equal(x, secret)),
                "no plaintext in any store file"
            );
        }
    }
    s.commit(1, s.load().unwrap()).unwrap();
    assert!(!dir.0.join("state.next").exists());
}
#[test]
fn missing_key_corruption_and_missing_file_never_reset() {
    let dir = Directory::new();
    let mut keys = Keys::default();
    let mut live =
        Protected::create(dir.files(), keys.clone(), OsRandom, [5; 32], bundle()).unwrap();
    let next = live.load().unwrap();
    let before = fs::read(dir.0.join("state.enc")).unwrap();
    keys.destroy(&[5; 32]).unwrap();
    assert!(live.load().is_err(), "no cached root after invalidation");
    assert_eq!(live.commit(0, next).err(), Some(Error::KeyMissing));
    assert!(Protected::open(dir.files(), keys, OsRandom, [5; 32]).is_err());
    assert!(fs::read(dir.0.join("state.enc")).unwrap() == before);
    fs::write(dir.0.join("state.enc"), b"corrupt").unwrap();
    assert!(Protected::open(dir.files(), Keys::default(), OsRandom, [5; 32]).is_err());
    assert!(fs::read(dir.0.join("state.enc")).unwrap() == b"corrupt");
    fs::remove_file(dir.0.join("state.enc")).unwrap();
    assert!(Protected::open(dir.files(), Keys::default(), OsRandom, [5; 32]).is_err());
    assert!(!dir.0.join("state.enc").exists());
}
#[test]
fn independent_writers_and_old_incarnation_are_rejected() {
    let dir = Directory::new();
    let keys = Keys::default();
    let mut a = Protected::create(dir.files(), keys.clone(), OsRandom, [5; 32], bundle()).unwrap();
    let mut b = Protected::open(dir.files(), keys, OsRandom, [5; 32]).unwrap();
    let stale = b.load().unwrap();
    a.commit(0, a.load().unwrap()).unwrap();
    assert_eq!(b.commit(0, stale).err(), Some(Error::Stale));
    // Simulate replacement under a new store incarnation; lifecycle owns reset.
    fs::remove_file(dir.0.join("state.enc")).unwrap();
    let replacement =
        Protected::create(dir.files(), Keys::default(), OsRandom, [5; 32], bundle()).unwrap();
    assert_eq!(a.load().err(), Some(Error::Stale));
    assert!(replacement.load().is_ok());
}
#[test]
fn failed_staging_leaves_old_complete_snapshot_and_no_plaintext() {
    let dir = Directory::new();
    let keys = Keys::default();
    let mut s = Protected::create(dir.files(), keys.clone(), OsRandom, [5; 32], bundle()).unwrap();
    let before = fs::read(dir.0.join("state.enc")).unwrap();
    fs::create_dir(dir.0.join("state.next")).unwrap();
    assert!(s.commit(0, s.load().unwrap()).is_err());
    assert!(fs::read(dir.0.join("state.enc")).unwrap() == before);
    drop(s);
    assert!(matches!(
        Protected::open(dir.files(), keys.clone(), OsRandom, [5; 32]),
        Err(Error::Rejected)
    ));
    fs::remove_dir(dir.0.join("state.next")).unwrap();
    let s = Protected::open(dir.files(), keys, OsRandom, [5; 32]).unwrap();
    assert_eq!(s.load().unwrap().revision, 0);
}
#[test]
fn opaque_compare_replace_rejects_races_and_creation_over_existing_data() {
    let dir = Directory::new();
    let mut a = dir.files();
    let mut b = dir.files();
    a.replace(None, b"old ciphertext").unwrap();
    let old = b.read().unwrap();
    a.replace(Some(&old), b"new ciphertext").unwrap();
    assert_eq!(
        b.replace(Some(&old), b"stale ciphertext").err(),
        Some(Error::Stale)
    );
    assert_eq!(b.replace(None, b"overwrite").err(), Some(Error::Stale));
    assert!(a.read().unwrap() == b"new ciphertext");
}
#[test]
fn private_paths_symlinks_and_busy_lock_fail_closed() {
    let dir = Directory::new();
    for mode in [0o755, 0o771] {
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(mode)).unwrap();
        assert!(Files::new(dir.0.clone()).is_err());
    }
    fs::set_permissions(&dir.0, fs::Permissions::from_mode(0o700)).unwrap();
    let outside = Directory::new();
    symlink(outside.0.join("absent"), dir.0.join("state.lock")).unwrap();
    assert!(dir.files().replace(None, b"ciphertext").is_err());
    assert!(!outside.0.join("absent").exists());
    fs::remove_file(dir.0.join("state.lock")).unwrap();
    dir.files().replace(None, b"ciphertext").unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.0.join("state.lock"))
        .unwrap();
    let lock = sigrelay_bridge::file_lock::try_lock_exclusive(lock).unwrap();
    assert!(dir.files().read().is_err());
    drop(lock);
    fs::remove_file(dir.0.join("state.enc")).unwrap();
    symlink(outside.0.join("absent"), dir.0.join("state.enc")).unwrap();
    assert!(dir.files().read().is_err());
    assert!(!outside.0.join("absent").exists());
}

#[test]
fn operation_unlocks_even_while_a_duplicate_descriptor_survives() {
    let dir = Directory::new();
    dir.files().replace(None, b"ciphertext").unwrap();
    let lock = fs::File::open(dir.0.join("state.lock")).unwrap();
    // dup and fork share the same open file description. Keep a duplicate alive
    // deterministically instead of depending on a concurrent child's exec timing.
    let inherited = lock.try_clone().unwrap();
    let lock = sigrelay_bridge::file_lock::try_lock_exclusive(lock).unwrap();
    let contender = fs::File::open(dir.0.join("state.lock")).unwrap();
    assert_eq!(
        sigrelay_bridge::file_lock::try_lock_exclusive(contender)
            .err()
            .map(|e| e.kind()),
        Some(std::io::ErrorKind::WouldBlock)
    );
    assert_eq!(dir.files().read().err(), Some(Error::Unavailable));
    drop(lock);
    assert!(
        dir.files().read().is_ok(),
        "operation must release its lock"
    );
    drop(inherited);
}

#[test]
fn encrypted_client_restart_retains_exact_pending_and_replay_before_cursor() {
    use crate::{Client, Emitter, ReceiveTarget, SendTarget};
    use sigrelay_crypto::{
        messaging::{DirectionSecret, MessageKey},
        XWingSecret,
    };
    use sigrelay_protocol::messaging::{Admission, Outcome, Position};
    struct Capture {
        directory: PathBuf,
        keys: Keys,
        bytes: Vec<Vec<u8>>,
    }
    impl Emitter for Capture {
        fn submit(&mut self, bytes: &[u8]) -> Result<(), crate::Error> {
            let disk = Protected::open(
                Files::new(self.directory.clone()).unwrap(),
                self.keys.clone(),
                OsRandom,
                [5; 32],
            )
            .unwrap();
            assert!(
                disk.load()
                    .unwrap()
                    .pending
                    .iter()
                    .any(|p| p.envelope == bytes),
                "pending durable before emission"
            );
            self.bytes.push(bytes.to_vec());
            Ok(())
        }
    }
    let sender_dir = Directory::new();
    let receiver_dir = Directory::new();
    let sender_keys = Keys::default();
    let receiver_keys = Keys::default();
    let empty = || {
        let mut b = bundle();
        b.snapshot.history.clear();
        b
    };
    let mut sender = Client::new(
        Protected::create(
            sender_dir.files(),
            sender_keys.clone(),
            OsRandom,
            [5; 32],
            empty(),
        )
        .unwrap(),
    )
    .unwrap();
    let mut receiver = Client::new(
        Protected::create(
            receiver_dir.files(),
            receiver_keys.clone(),
            OsRandom,
            [6; 32],
            empty(),
        )
        .unwrap(),
    )
    .unwrap();
    let private = XWingSecret::generate().unwrap();
    let public = private.public_key().unwrap();
    let direction = DirectionSecret::from_bytes(Zeroizing::new([9; 32]));
    let key = MessageKey {
        context: [3; 32],
        direction: 0x8300,
        item: [2; 48],
        key_id: [3; 32],
        slot: 0,
        public_key: &public,
    };
    let mut sink = Capture {
        directory: sender_dir.0.clone(),
        keys: sender_keys.clone(),
        bytes: Vec::new(),
    };
    let message = "encrypted client restart message canary";
    let sent = sender
        .send(
            message,
            SendTarget {
                key: &key,
                a: &direction,
                indices: [0, 0],
                sender_generation: 1,
            },
            100,
            &mut sink,
        )
        .unwrap();
    drop(sender);
    let mut sender =
        Client::new(Protected::open(sender_dir.files(), sender_keys, OsRandom, [5; 32]).unwrap())
            .unwrap();
    assert!(sender
        .retry(&sent.logical_id, || Ok(101), &mut sink)
        .unwrap());
    assert!(
        sink.bytes[0] == sink.bytes[1],
        "restart retry preserves exact envelope"
    );
    let target = ReceiveTarget {
        key: &key,
        private: &private,
        a: &direction,
        admission: Admission {
            position: Position { seq: 1, ordinal: 1 },
            admitted_at: 100,
            retention_days: 30,
            required_k: [0, 0],
            sender_generation: 1,
            key_release_index: 0,
            recipient_side: 0x8201,
            terminal_seq: None,
            entitled: true,
            removed: false,
        },
    };
    assert!(
        receiver
            .receive(&sink.bytes[0], target, 101)
            .unwrap()
            .outcome
            == Outcome::Processed
    );
    let committed = receiver.snapshot().unwrap();
    assert!(
        committed.history.len() == 1
            && committed.receiver.logical.len() == 1
            && committed.receiver.replay.len() == 1
            && committed.cursor.seq == 0
            && committed.receiver.processed.seq == 1,
        "history and replay durable before cursor"
    );
    drop(receiver);
    let mut receiver = Client::new(
        Protected::open(
            receiver_dir.files(),
            receiver_keys.clone(),
            OsRandom,
            [6; 32],
        )
        .unwrap(),
    )
    .unwrap();
    assert!(
        receiver
            .receive(&sink.bytes[0], target, 102)
            .unwrap()
            .outcome
            == Outcome::Duplicate
    );
    assert!(
        receiver.snapshot().unwrap().history.len() == 1,
        "restart cannot duplicate history"
    );
    assert_eq!(receiver.advance_cursor().unwrap().unwrap().seq, 1);
    drop(receiver);
    let restarted =
        Protected::open(receiver_dir.files(), receiver_keys, OsRandom, [6; 32]).unwrap();
    assert_eq!(restarted.load().unwrap().cursor.seq, 1);
    for dir in [&sender_dir, &receiver_dir] {
        for entry in fs::read_dir(&dir.0).unwrap() {
            let bytes = fs::read(entry.unwrap().path()).unwrap();
            assert!(
                !bytes
                    .windows(message.len())
                    .any(|x| payload_equal(x, message.as_bytes())),
                "no message plaintext in files"
            );
        }
    }
}

#[test]
fn file_lock_child_process() {
    let Some(path) = std::env::var_os("SIGRELAY_TEST_LOCK_DIR") else {
        return;
    };
    let mut files = Files::new(PathBuf::from(path)).unwrap();
    let blocked = std::env::var_os("SIGRELAY_TEST_LOCK_BLOCKED").is_some();
    assert_eq!(files.read().is_err(), blocked, "cross-process lock outcome");
    assert_eq!(
        files.replace(Some(b"ciphertext"), b"ciphertext").is_err(),
        blocked
    );
}
#[test]
fn file_lock_excludes_other_processes_and_releases_on_close() {
    let dir = Directory::new();
    dir.files().replace(None, b"ciphertext").unwrap();
    let lock = fs::File::open(dir.0.join("state.lock")).unwrap();
    let lock = sigrelay_bridge::file_lock::try_lock_exclusive(lock).unwrap();
    let child = |blocked| {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "storage::tests::file_lock_child_process"])
            .env("SIGRELAY_TEST_LOCK_DIR", &dir.0)
            .env_remove("SIGRELAY_TEST_LOCK_BLOCKED");
        if blocked {
            command.env("SIGRELAY_TEST_LOCK_BLOCKED", "1");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "cross-process exclusion/release");
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("test result: ok. 1 passed; 0 failed"),
            "child must run exactly one test"
        );
    };
    child(true);
    drop(lock);
    child(false);
}

// Compiled by scripts/build-android; execution belongs to U8/U10's device harness.
#[cfg(target_os = "android")]
mod android {
    use super::*;
    #[test]
    fn flock_is_supported_and_protected_store_create_commit_reopen_works() {
        let dir = Directory::new();
        let keys = Keys::default();
        let mut store =
            Protected::create(dir.files(), keys.clone(), OsRandom, [5; 32], bundle()).unwrap();
        let mut next = store.load().unwrap();
        next.receiver.floor = 7;
        store.commit(0, next).unwrap();
        drop(store);
        let store = Protected::open(dir.files(), keys, OsRandom, [5; 32]).unwrap();
        assert_eq!(store.load().unwrap().receiver.floor, 7);
        let lock = fs::File::open(dir.0.join("state.lock")).unwrap();
        // Any Unsupported result fails here; contention must also fail closed.
        let lock = sigrelay_bridge::file_lock::try_lock_exclusive(lock).unwrap();
        assert_eq!(store.load().err(), Some(Error::Unavailable));
        drop(lock);
        assert!(store.load().is_ok());
    }
}

#[test]
fn reset_validates_lifecycle_lock_even_without_lease_acquisition() {
    // Exercise the Files defense directly: no Lease check can mask its removal.
    let dir = Directory::new();
    let path = dir.0.join("lifecycle.lock");
    fs::write(&path, b"lock").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    let called = std::cell::Cell::new(false);
    assert_eq!(
        dir.files().reset(|| {
            called.set(true);
            Ok(())
        }),
        Err(Error::Rejected)
    );
    assert!(!called.get());
    fs::remove_file(&path).unwrap();
    symlink(dir.0.join("state.lock"), &path).unwrap();
    assert_eq!(
        dir.files().reset(|| {
            called.set(true);
            Ok(())
        }),
        Err(Error::Rejected)
    );
    assert!(!called.get());
    fs::remove_file(&path).unwrap();
    fs::write(&path, b"lock").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(dir
        .files()
        .reset(|| {
            called.set(true);
            Ok(())
        })
        .is_ok());
    assert!(called.get());
}
