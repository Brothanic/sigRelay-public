#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic lifecycle tests"
)]
use super::*;
use sigrelay_store::keys::KeyError;
use std::{
    os::unix::fs::MetadataExt,
    sync::{Arc, Mutex},
};
use zeroize::Zeroizing;
#[cfg(feature = "proto-app")]
mod abi_open;

type KeyMap = std::collections::BTreeMap<[u8; 32], (Vec<u8>, Zeroizing<Vec<u8>>)>;
#[derive(Clone, Default)]
pub(crate) struct Keys(pub(crate) Arc<Mutex<KeyMap>>);
impl PlatformKeys for Keys {
    fn has_alias(&mut self, ns: &[u8; 32]) -> Result<bool, KeyError> {
        Ok(self.0.lock().unwrap().contains_key(ns))
    }
    fn create(&mut self, ns: &[u8; 32]) -> Result<(), KeyError> {
        let mut k = self.0.lock().unwrap();
        if k.contains_key(ns) {
            return Err(KeyError::Rejected);
        }
        k.insert(*ns, (Vec::new(), Zeroizing::new(Vec::new())));
        Ok(())
    }
    fn seal(&mut self, ns: &[u8; 32], context: &[u8], p: &[u8]) -> Result<Vec<u8>, KeyError> {
        let mut k = self.0.lock().unwrap();
        let entry = k.get_mut(ns).ok_or(KeyError::Missing)?;
        *entry = (context.to_vec(), Zeroizing::new(p.to_vec()));
        Ok(vec![1])
    }
    fn open(
        &mut self,
        ns: &[u8; 32],
        context: &[u8],
        wrapped: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        let k = self.0.lock().unwrap();
        let (expected, root) = k.get(ns).ok_or(KeyError::Missing)?;
        if context != expected || wrapped != [1] {
            return Err(KeyError::Rejected);
        }
        Ok(root.clone())
    }
    fn destroy(&mut self, ns: &[u8; 32]) -> Result<(), KeyError> {
        self.0.lock().unwrap().remove(ns);
        Ok(())
    }
}
pub(crate) struct Directory(pub(crate) PathBuf);
impl Directory {
    pub(crate) fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "sigrelay-lifecycle-{}-{:x}",
            std::process::id(),
            u128::from_be_bytes({
                let mut n = [0; 16];
                getrandom::fill(&mut n).unwrap();
                n
            })
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn private_subfolder_and_permanent_locks_serialize_reset() {
    let root = Directory::new();
    let lease = Lease::acquire(&root.0).unwrap();
    assert_eq!(
        fs::metadata(&lease.directory).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert!(matches!(Lease::acquire(&root.0), Err(E::Busy)));
    let inode = fs::metadata(lease.directory.join("lifecycle.lock"))
        .unwrap()
        .ino();
    fs::write(lease.directory.join("state.next"), b"encrypted residue").unwrap();
    fs::set_permissions(
        lease.directory.join("state.next"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    lease.reset(&mut Keys::default()).unwrap();
    let state_inode = fs::metadata(lease.directory.join("state.lock"))
        .unwrap()
        .ino();
    drop(lease);
    let lease = Lease::acquire(&root.0).unwrap();
    lease.reset(&mut Keys::default()).unwrap();
    assert_eq!(
        fs::metadata(lease.directory.join("lifecycle.lock"))
            .unwrap()
            .ino(),
        inode
    );
    assert_eq!(
        fs::metadata(lease.directory.join("state.lock"))
            .unwrap()
            .ino(),
        state_inode
    );
    assert!(!lease.directory.join("state.next").exists());
}
#[test]
fn public_or_symlink_subfolder_is_rejected() {
    let root = Directory::new();
    let p = root.0.join("sigrelay-proto-v1");
    fs::create_dir(&p).unwrap();
    fs::set_permissions(&p, fs::Permissions::from_mode(0o771)).unwrap();
    assert!(matches!(Lease::acquire(&root.0), Err(E::Rejected)));
    fs::remove_dir(&p).unwrap();
    std::os::unix::fs::symlink(&root.0, &p).unwrap();
    assert!(matches!(Lease::acquire(&root.0), Err(E::Rejected)));
}
#[cfg(feature = "proto-app")]
#[test]
fn protected_account_restart_missing_key_and_reset_fail_closed() {
    use sigrelay_bridge::{bootstrap::Factory, host::Command};
    let root = Directory::new();
    let keys = Keys::default();
    let mut f = proto::Provisioner {
        no_backup: root.0.clone(),
        keys: keys.clone(),
    };
    assert!(f.provision(false).is_err(), "open never creates");
    let mut host = f.provision(true).unwrap();
    assert!(matches!(f.reset(), Err(E::Busy)));
    assert!(matches!(host.execute(Command::Login), Err(E::Unsupported)));
    let message = "synthetic protected account message";
    assert!(host.execute(Command::Send(message)).is_ok());
    assert!(host.execute(Command::Fetch).is_ok());
    let old = fs::read(root.0.join("sigrelay-proto-v1/state.enc")).unwrap();
    assert!(!old
        .windows(message.len())
        .any(|w| sigrelay_crypto::messaging::payload_equal(w, message.as_bytes())));
    host.close();
    drop(host);
    let mut host = f.provision(false).unwrap();
    let history = host.execute(Command::History(0)).unwrap();
    assert!(sigrelay_crypto::messaging::payload_equal(
        &history[64..],
        message.as_bytes()
    ));
    assert!(host.execute(Command::Send(message)).is_ok());
    assert!(host.execute(Command::Fetch).is_ok());
    let second = host.execute(Command::History(1)).unwrap();
    assert!(second.get(2..4) == Some(&3u16.to_le_bytes()));
    drop(host);
    keys.0.lock().unwrap().remove(&NAMESPACE);
    assert!(matches!(f.provision(false), Err(E::KeyMissing)));
    assert!(
        f.provision(true).is_err(),
        "no overwrite when ciphertext exists"
    );
    f.reset().unwrap();
    let host = f.provision(true).unwrap();
    drop(host);
    fs::write(root.0.join("sigrelay-proto-v1/state.enc"), old).unwrap();
    assert!(
        f.provision(false).is_err(),
        "old ciphertext cannot open with fresh key"
    );
    f.reset().unwrap();
}

#[test]
fn lifecycle_child_process() {
    let Some(path) = std::env::var_os("SIGRELAY_TEST_LIFECYCLE_DIR") else {
        return;
    };
    let blocked = std::env::var_os("SIGRELAY_TEST_LIFECYCLE_BLOCKED").is_some();
    let lease = Lease::acquire(&PathBuf::from(path));
    if blocked {
        assert!(matches!(lease, Err(E::Busy)));
    } else {
        assert!(lease.is_ok());
    }
}
#[test]
fn lifecycle_excludes_other_processes_until_host_lease_drops() {
    let dir = Directory::new();
    let lease = Lease::acquire(&dir.0).unwrap();
    let child = |blocked| {
        let mut c = std::process::Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", "lifecycle::tests::lifecycle_child_process"])
            .env("SIGRELAY_TEST_LIFECYCLE_DIR", &dir.0)
            .env_remove("SIGRELAY_TEST_LIFECYCLE_BLOCKED");
        if blocked {
            c.env("SIGRELAY_TEST_LIFECYCLE_BLOCKED", "1");
        }
        let out = c.output().unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8(out.stdout)
            .unwrap()
            .contains("test result: ok. 1 passed; 0 failed"));
    };
    child(true);
    drop(lease);
    child(false);
}
#[test]
fn reset_key_failure_keeps_ciphertext_and_releases_blob_lock() {
    use sigrelay_store::protected::AtomicBlob;
    let dir = Directory::new();
    let lease = Lease::acquire(&dir.0).unwrap();
    let mut files = lease.files().unwrap();
    files.replace(None, b"encrypted state").unwrap();
    assert!(files.reset(|| Err(Error::Unavailable)).is_err());
    assert!(files.read().unwrap() == b"encrypted state");
    assert!(files.reset(|| Ok(())).is_ok());
    assert!(files.read().is_err());
}

#[cfg(feature = "proto-app")]
#[test]
fn reset_rejects_unexpected_entries_without_losing_key_or_account() {
    use sigrelay_bridge::bootstrap::Factory;
    let root = Directory::new();
    let keys = Keys::default();
    let mut f = proto::Provisioner {
        no_backup: root.0.clone(),
        keys: keys.clone(),
    };
    drop(f.provision(true).unwrap());
    let extra = root.0.join("sigrelay-proto-v1/unexpected");
    fs::write(&extra, b"synthetic unknown entry").unwrap();
    assert!(matches!(f.reset(), Err(E::Rejected)));
    assert!(keys.0.lock().unwrap().contains_key(&NAMESPACE));
    drop(f.provision(false).unwrap());
    fs::remove_file(extra).unwrap();
    f.reset().unwrap();
    assert!(!keys.0.lock().unwrap().contains_key(&NAMESPACE));
    drop(f.provision(true).unwrap());
    let next = root.0.join("sigrelay-proto-v1/state.next");
    fs::write(&next, b"synthetic encrypted residue").unwrap();
    fs::set_permissions(&next, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(f.reset(), Err(E::Rejected)));
    assert!(keys.0.lock().unwrap().contains_key(&NAMESPACE));
    assert!(matches!(f.provision(false), Err(E::Rejected)));
    assert!(next.is_file());
    fs::set_permissions(&next, fs::Permissions::from_mode(0o600)).unwrap();
    drop(f.provision(false).unwrap());
    assert!(!next.exists());
    f.reset().unwrap();
}

#[cfg(feature = "proto-app")]
#[test]
fn reference_app_can_drain_multiple_received_messages() {
    use sigrelay_bridge::{bootstrap::Factory, host::Command};
    let root = Directory::new();
    let mut factory = proto::Provisioner {
        no_backup: root.0.clone(),
        keys: Keys::default(),
    };
    let mut host = factory.provision(true).unwrap();
    host.execute(Command::Send("first synthetic message"))
        .unwrap();
    host.execute(Command::Send("second synthetic message"))
        .unwrap();
    host.execute(Command::Fetch).unwrap();
    let second = host.execute(Command::Next).unwrap();
    assert!(second.get(64..) == Some(b"second synthetic message"));
    let idle = host.execute(Command::Next).unwrap();
    assert!(idle.get(2..4) == Some(&5u16.to_le_bytes()));
    assert!(host.execute(Command::Fetch).is_ok());
}

#[cfg(feature = "proto-app")]
#[test]
fn orphan_alias_and_rejected_wrapped_root_have_a_recovery_status() {
    use sigrelay_bridge::bootstrap::Factory;
    let root = Directory::new();
    let mut keys = Keys::default();
    keys.create(&NAMESPACE).unwrap();
    let mut factory = proto::Provisioner {
        no_backup: root.0.clone(),
        keys: keys.clone(),
    };
    assert!(matches!(factory.provision(true), Err(E::KeyRecovery)));
    assert!(matches!(factory.provision(false), Err(E::KeyRecovery)));
    factory.reset().unwrap();
    drop(factory.provision(true).unwrap());

    let path = root.0.join("sigrelay-proto-v1/state.enc");
    let mut ciphertext = fs::read(&path).unwrap();
    ciphertext[118] = 2; // Synthetic wrapped-root byte in the v1 envelope.
    fs::write(path, ciphertext).unwrap();
    assert!(matches!(factory.provision(false), Err(E::KeyRecovery)));
}
/// API freeze §6: the lifecycle status maps FormatResetRequired to 18, and only
/// Unavailable to 7.
#[test]
fn format_reset_required_maps_to_status_18() {
    assert_eq!(status(Error::FormatResetRequired) as u32, 18);
    assert_eq!(status(Error::FormatResetRequired), E::FormatResetRequired);
    assert_eq!(status(Error::Unavailable), E::Unavailable);
    for e in [Error::Rejected, Error::Stale] {
        assert_eq!(status(e), E::Rejected);
    }
}
