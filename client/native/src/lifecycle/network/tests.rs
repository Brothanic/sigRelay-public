#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic network lifecycle tests"
)]
use super::*;
use crate::lifecycle::tests::{Directory, Keys};
use sigrelay_store::keys::KeyError;
use std::os::unix::fs::MetadataExt;
fn setup() -> Setup {
    let d = |context, direction| Descriptor {
        context: [context; 32],
        direction,
        item: [if context == 1 { 6 } else { 16 }; 48],
        key_id: [if context == 1 { 7 } else { 17 }; 32],
        slot: 0,
    };
    Setup {
        association: Association {
            session: [8; 32],
            config: [9; 32],
            side: Side::P0,
        },
        outgoing: d(1, 0x8300),
        incoming: d(2, 0x8301),
        route: [10; 32],
        queue: [11; 32],
        certificate_at: 100,
    }
}
#[test]
fn reopen_both_views_strict_association_and_lease_lifetime() {
    let root = Directory::new();
    let keys = Keys::default();
    assert!(NetworkAccount::open(&root.0, keys.clone(), setup().association).is_err());
    let account = NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap();
    let original = account.load_bundle().unwrap().authority.encode().unwrap();
    let (mut a, mut b) = account.views();
    let mut next = a.load().unwrap();
    next.receiver.floor = 10;
    a.commit(0, next).unwrap();
    let mut next = b.load().unwrap();
    next.receiver.floor = 20;
    b.commit(0, next).unwrap();
    drop(account);
    assert!(matches!(
        NetworkAccount::reset(&root.0, &mut keys.clone()),
        Err(E::Busy)
    ));
    drop((a, b));
    let mut foreign = setup().association;
    foreign.session = [7; 32];
    assert!(matches!(
        NetworkAccount::open(&root.0, keys.clone(), foreign),
        Err(E::Rejected)
    ));
    foreign = setup().association;
    foreign.config = [7; 32];
    assert!(matches!(
        NetworkAccount::open(&root.0, keys.clone(), foreign),
        Err(E::Rejected)
    ));
    foreign = setup().association;
    foreign.side = Side::P1;
    assert!(matches!(
        NetworkAccount::open(&root.0, keys.clone(), foreign),
        Err(E::Rejected)
    ));
    let account = NetworkAccount::open(&root.0, keys.clone(), setup().association).unwrap();
    let b = account.load_bundle().unwrap();
    assert_eq!(b.revision, 2);
    assert_eq!(b.outgoing.receiver.floor, 10);
    assert_eq!(b.incoming.receiver.floor, 20);
    assert!(sigrelay_crypto::messaging::payload_equal(
        &original,
        &b.authority.encode().unwrap()
    ));
    assert_eq!(account.initialize_peer(2, [7; 32], [1; 1216]), Ok(3));
    drop(account);
    let account = NetworkAccount::open(&root.0, keys, setup().association).unwrap();
    assert_eq!(account.load_bundle().unwrap().authority.phase, Phase::Ready);
}
#[test]
fn reset_destroys_exactly_its_own_alias_and_other_account_still_opens() {
    use sigrelay_store::protected::{Bundle, ProtectedStore};
    for reset_network in [true, false] {
        let root = Directory::new();
        let keys = Keys::default();
        let reference_lease = Lease::acquire(&root.0).unwrap();
        let reference = ProtectedStore::create(
            reference_lease.files().unwrap(),
            keys.clone(),
            OsRandom,
            NAMESPACE,
            Bundle {
                authority: Zeroizing::new(b"synthetic reference authority".to_vec()),
                snapshot: Snapshot::empty([1; 32], 0x8300).unwrap(),
            },
        )
        .unwrap();
        let ref_bytes = fs::read(reference_lease.directory.join("state.enc")).unwrap();
        assert!(NetworkAccount::open(&root.0, keys.clone(), setup().association).is_err());
        let network = NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap();
        let net_bytes = fs::read(root.0.join(DIRECTORY).join("state.enc")).unwrap();
        assert!(
            keys.0.lock().unwrap().keys().copied().collect::<Vec<_>>()
                == [NAMESPACE, NETWORK_NAMESPACE]
        );
        drop((reference, reference_lease, network));
        if reset_network {
            NetworkAccount::reset(&root.0, &mut keys.clone()).unwrap();
            assert!(keys.0.lock().unwrap().keys().copied().collect::<Vec<_>>() == [NAMESPACE]);
            let lease = Lease::acquire(&root.0).unwrap();
            assert!(fs::read(lease.directory.join("state.enc")).unwrap() == ref_bytes);
            let reference =
                ProtectedStore::open(lease.files().unwrap(), keys, OsRandom, NAMESPACE).unwrap();
            assert!(reference.load_bundle().is_ok());
        } else {
            Lease::acquire(&root.0)
                .unwrap()
                .reset(&mut keys.clone())
                .unwrap();
            assert!(
                keys.0.lock().unwrap().keys().copied().collect::<Vec<_>>() == [NETWORK_NAMESPACE]
            );
            assert!(fs::read(root.0.join(DIRECTORY).join("state.enc")).unwrap() == net_bytes);
            assert!(NetworkAccount::open(&root.0, keys, setup().association).is_ok());
        }
    }
}
#[test]
fn reset_keeps_lock_inodes_validates_every_entry_before_key_destruction() {
    let root = Directory::new();
    let keys = Keys::default();
    drop(NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap());
    let dir = root.0.join(DIRECTORY);
    let life = fs::metadata(dir.join("lifecycle.lock")).unwrap().ino();
    let state = fs::metadata(dir.join("state.lock")).unwrap().ino();
    let old = fs::read(dir.join("state.enc")).unwrap();
    fs::write(dir.join("unexpected"), b"unknown").unwrap();
    assert!(matches!(
        NetworkAccount::reset(&root.0, &mut keys.clone()),
        Err(E::Rejected)
    ));
    assert!(keys.0.lock().unwrap().contains_key(&NETWORK_NAMESPACE));
    fs::remove_file(dir.join("unexpected")).unwrap();
    for name in ["state.next", "state.enc", "state.lock", "lifecycle.lock"] {
        let path = dir.join(name);
        if name == "state.next" {
            fs::write(&path, b"partial ciphertext").unwrap();
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(matches!(
            NetworkAccount::reset(&root.0, &mut keys.clone()),
            Err(E::Rejected)
        ));
        assert!(keys.0.lock().unwrap().contains_key(&NETWORK_NAMESPACE));
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
    NetworkAccount::reset(&root.0, &mut keys.clone()).unwrap();
    assert!(!keys.0.lock().unwrap().contains_key(&NETWORK_NAMESPACE));
    assert!(!dir.join("state.enc").exists());
    assert!(!dir.join("state.next").exists());
    assert_eq!(
        fs::metadata(dir.join("lifecycle.lock")).unwrap().ino(),
        life
    );
    assert_eq!(fs::metadata(dir.join("state.lock")).unwrap().ino(), state);
    drop(NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap());
    fs::write(dir.join("state.enc"), old).unwrap();
    assert!(NetworkAccount::open(&root.0, keys, setup().association).is_err());
}
#[test]
fn partial_creation_missing_corrupt_keys_and_interrupted_reset_fail_closed() {
    let root = Directory::new();
    let keys = Keys::default();
    let dir = root.0.join(DIRECTORY);
    // Orphan alias: explicit Create must not replace it; Open must not create data.
    keys.clone().create(&NETWORK_NAMESPACE).unwrap();
    assert!(NetworkAccount::create(&root.0, keys.clone(), setup()).is_err());
    assert!(NetworkAccount::open(&root.0, keys.clone(), setup().association).is_err());
    assert!(!dir.join("state.enc").exists());
    NetworkAccount::reset(&root.0, &mut keys.clone()).unwrap();
    let account = NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap();
    let (a, b) = account.views();
    // Keep stale views while simulating a completed key destruction before file deletion.
    keys.clone().destroy(&NETWORK_NAMESPACE).unwrap();
    assert_eq!(a.load().err(), Some(Error::KeyMissing));
    drop((account, a, b));
    let before = fs::read(dir.join("state.enc")).unwrap();
    assert!(matches!(
        NetworkAccount::open(&root.0, keys.clone(), setup().association),
        Err(E::KeyMissing)
    ));
    assert!(NetworkAccount::create(&root.0, keys.clone(), setup()).is_err());
    assert!(fs::read(dir.join("state.enc")).unwrap() == before);
    NetworkAccount::reset(&root.0, &mut keys.clone()).unwrap();
    drop(NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap());
    keys.0
        .lock()
        .unwrap()
        .get_mut(&NETWORK_NAMESPACE)
        .unwrap()
        .1
        .fill(4);
    assert!(NetworkAccount::open(&root.0, keys.clone(), setup().association).is_err());
    NetworkAccount::reset(&root.0, &mut keys.clone()).unwrap();
    fs::write(dir.join("state.next"), b"partial create").unwrap();
    assert!(NetworkAccount::create(&root.0, keys.clone(), setup()).is_err());
    assert!(NetworkAccount::open(&root.0, keys, setup().association).is_err());
}
#[test]
fn reset_destroy_failure_leaves_files_and_symlinks_reject_before_destroy() {
    struct Refuse;
    impl PlatformKeys for Refuse {
        fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
            Err(KeyError::Unavailable)
        }
        fn seal(&mut self, _: &[u8; 32], _: &[u8], _: &[u8]) -> Result<Vec<u8>, KeyError> {
            Err(KeyError::Unavailable)
        }
        fn open(
            &mut self,
            _: &[u8; 32],
            _: &[u8],
            _: &[u8],
        ) -> Result<Zeroizing<Vec<u8>>, KeyError> {
            Err(KeyError::Unavailable)
        }
        fn destroy(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
            Err(KeyError::Unavailable)
        }
    }
    let root = Directory::new();
    let keys = Keys::default();
    drop(NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap());
    let dir = root.0.join(DIRECTORY);
    let before = fs::read(dir.join("state.enc")).unwrap();
    assert_eq!(
        NetworkAccount::reset(&root.0, &mut Refuse),
        Err(E::Unavailable)
    );
    assert!(fs::read(dir.join("state.enc")).unwrap() == before);
    std::os::unix::fs::symlink(dir.join("state.enc"), dir.join("state.next")).unwrap();
    assert_eq!(
        NetworkAccount::reset(&root.0, &mut keys.clone()),
        Err(E::Rejected)
    );
    assert!(keys.0.lock().unwrap().contains_key(&NETWORK_NAMESPACE));
}

#[test]
fn p1_uses_reversed_directions_and_distinct_key_namespace() {
    let root = Directory::new();
    let keys = Keys::default();
    let mut s = setup();
    s.association.side = Side::P1;
    s.outgoing.direction = 0x8301;
    s.incoming.direction = 0x8300;
    let account = NetworkAccount::create(&root.0, keys, s).unwrap();
    let (a, b) = account.views();
    assert_eq!(a.load().unwrap().receiver.direction, 0x8301);
    assert_eq!(b.load().unwrap().receiver.direction, 0x8300);
    assert_eq!(account.0._lease.namespace, NETWORK_NAMESPACE);
}

#[test]
fn initialize_peer_rejects_wrong_id_and_malformed_key_without_mutation() {
    let root = Directory::new();
    let keys = Keys::default();
    let account = NetworkAccount::create(&root.0, keys.clone(), setup()).unwrap();
    let path = root.0.join(DIRECTORY).join("state.enc");
    let before = fs::read(&path).unwrap();
    for (id, public) in [
        ([17; 32], [1; 1216]),
        ([7; 32], [0; 1216]),
        ([7; 32], [255; 1216]),
    ] {
        assert_eq!(account.initialize_peer(0, id, public), Err(E::Rejected));
        assert!(fs::read(&path).unwrap() == before);
    }
    assert_eq!(account.load_bundle().unwrap().authority.phase, Phase::Local);
    assert_eq!(account.initialize_peer(0, [7; 32], [1; 1216]), Ok(1));
    drop(account);
    let account = NetworkAccount::open(&root.0, keys, setup().association).unwrap();
    assert_eq!(account.load_bundle().unwrap().authority.phase, Phase::Ready);
    assert!(account.load_bundle().unwrap().authority.peer_receive_public == Some([1; 1216]));
}

mod session;
