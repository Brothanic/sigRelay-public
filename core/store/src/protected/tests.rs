#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic encrypted-store fixtures"
)]
use super::*;
use crate::P;
use crate::{keys::KeyError, History};
use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{aead::KeyInit, XChaCha20Poly1305, XNonce};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex,
};
use subtle::ConstantTimeEq;

#[derive(Clone, Default)]
pub(super) struct Disk(pub(super) Arc<Mutex<(Option<Vec<u8>>, u8)>>);
impl AtomicBlob for Disk {
    fn read(&self) -> Result<Vec<u8>, Error> {
        self.0.lock().unwrap().0.clone().ok_or(Error::Unavailable)
    }
    fn replace(&mut self, before: Option<&[u8]>, next: &[u8]) -> Result<(), Error> {
        let mut d = self.0.lock().unwrap();
        if d.0.as_deref() != before {
            return Err(Error::Stale);
        }
        let mode = std::mem::take(&mut d.1);
        if mode == 1 {
            return Err(Error::Unavailable);
        }
        d.0 = Some(next.to_vec());
        if mode == 2 {
            return Err(Error::Unavailable);
        }
        Ok(())
    }
}
// Test-only platform provider. Its key never appears in production code/artifacts.
#[derive(Clone)]
struct Keys(Option<[u8; 32]>);
static WRAPS: AtomicU64 = AtomicU64::new(0);
impl PlatformKeys for Keys {
    fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        if self.0.is_some() {
            return Err(KeyError::Rejected);
        }
        self.0 = Some([7; 32]);
        Ok(())
    }
    fn seal(&mut self, _: &[u8; 32], context: &[u8], plain: &[u8]) -> Result<Vec<u8>, KeyError> {
        let mut nonce = [0; 24];
        nonce[..8].copy_from_slice(&WRAPS.fetch_add(1, Ordering::Relaxed).to_be_bytes());
        let mut out = nonce.to_vec();
        out.extend(
            XChaCha20Poly1305::new_from_slice(self.0.as_ref().ok_or(KeyError::Missing)?)
                .map_err(|_| KeyError::Rejected)?
                .encrypt(
                    &XNonce::from(nonce),
                    Payload {
                        msg: plain,
                        aad: context,
                    },
                )
                .map_err(|_| KeyError::Rejected)?,
        );
        Ok(out)
    }
    fn open(
        &mut self,
        _: &[u8; 32],
        context: &[u8],
        wrapped: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        let (nonce, ciphertext) = wrapped.split_at_checked(24).ok_or(KeyError::Rejected)?;
        XChaCha20Poly1305::new_from_slice(self.0.as_ref().ok_or(KeyError::Missing)?)
            .map_err(|_| KeyError::Rejected)?
            .decrypt(
                <&XNonce>::try_from(nonce).map_err(|_| KeyError::Rejected)?,
                Payload {
                    msg: ciphertext,
                    aad: context,
                },
            )
            .map(Zeroizing::new)
            .map_err(|_| KeyError::Rejected)
    }
    fn destroy(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        self.0 = None;
        Ok(())
    }
}
// Counter nonces belong only to this test provider; production uses OS randomness.
pub(super) struct Rng(pub(super) u8);
impl Random for Rng {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Error> {
        self.0 = self.0.checked_add(1).ok_or(Error::Unavailable)?;
        bytes.fill(self.0);
        Ok(())
    }
}
type Protected = ProtectedStore<Disk, Keys, Rng>;
fn bundle() -> Bundle {
    let mut s = Snapshot::empty([3; 32], 0x8300).unwrap();
    s.history.push(History {
        payload_id: [4; 32],
        schema: 0x8000,
        text: Zeroizing::new(b"unique private local history marker".to_vec()),
    });
    Bundle {
        authority: Zeroizing::new(b"unique private authority marker".to_vec()),
        snapshot: s,
    }
}
fn create(disk: Disk) -> Protected {
    Protected::create(disk, Keys(None), Rng(0), [8; 32], bundle()).unwrap()
}
pub(super) fn same(a: &[u8], b: &[u8]) -> bool {
    bool::from(a.ct_eq(b))
}

#[test]
fn restart_keeps_authority_and_history_together() {
    let d = Disk::default();
    let mut s = create(d.clone());
    let mut next = s.load().unwrap();
    next.receiver.floor = 50;
    assert_eq!(s.commit(0, next).unwrap(), 1);
    drop(s);
    let s = Protected::open(d.clone(), Keys(Some([7; 32])), Rng(9), [8; 32]).unwrap();
    let b = s.load_bundle().unwrap();
    assert_eq!(b.snapshot.revision, 1);
    assert_eq!(b.snapshot.receiver.floor, 50);
    assert!(
        same(&b.authority, &bundle().authority),
        "authority retained"
    );
    assert!(
        same(
            &b.snapshot.history[0].text,
            &bundle().snapshot.history[0].text
        ),
        "history retained"
    );
    let bytes = d.read().unwrap();
    for marker in [&*b.authority, &*b.snapshot.history[0].text] {
        assert!(
            !bytes.windows(marker.len()).any(|x| same(x, marker)),
            "file has no plaintext marker"
        );
    }
}
#[test]
fn missing_wrong_key_wrong_namespace_and_no_regeneration() {
    let d = Disk::default();
    drop(create(d.clone()));
    let before = d.read().unwrap();
    assert_eq!(
        Protected::open(d.clone(), Keys(None), Rng(3), [8; 32]).err(),
        Some(Error::KeyMissing)
    );
    for key in [None, Some([9; 32])] {
        assert!(
            Protected::open(d.clone(), Keys(key), Rng(3), [8; 32]).is_err(),
            "must fail closed"
        );
    }
    assert!(Protected::open(d.clone(), Keys(Some([7; 32])), Rng(3), [9; 32]).is_err());
    assert!(Protected::create(d.clone(), Keys(Some([7; 32])), Rng(2), [8; 32], bundle()).is_err());
    assert!(d.read().unwrap() == before, "data never reset");
    let empty = Disk::default();
    assert!(Protected::open(empty.clone(), Keys(Some([7; 32])), Rng(0), [8; 32]).is_err());
    assert!(empty.0.lock().unwrap().0.is_none());
}
#[test]
fn every_byte_tamper_truncation_and_trailing_bytes_reject() {
    let d = Disk::default();
    drop(create(d.clone()));
    let original = d.read().unwrap();
    for i in 0..original.len() {
        let mut bad = original.clone();
        bad[i] ^= 1;
        d.0.lock().unwrap().0 = Some(bad);
        assert!(
            Protected::open(d.clone(), Keys(Some([7; 32])), Rng(3), [8; 32]).is_err(),
            "single-byte tamper rejected"
        );
        d.0.lock().unwrap().0 = Some(original[..i].to_vec());
        assert!(
            Protected::open(d.clone(), Keys(Some([7; 32])), Rng(3), [8; 32]).is_err(),
            "truncation rejected"
        );
    }
    let mut bad = original;
    bad.push(0);
    d.0.lock().unwrap().0 = Some(bad);
    assert!(Protected::open(d, Keys(Some([7; 32])), Rng(3), [8; 32]).is_err());
}
#[test]
fn stale_revision_regression_and_previous_incarnation_reject() {
    let d = Disk::default();
    let mut a = create(d.clone());
    let mut b = Protected::open(d.clone(), Keys(Some([7; 32])), Rng(20), [8; 32]).unwrap();
    let stale = b.load().unwrap();
    let mut next = a.load().unwrap();
    next.receiver.floor = 12;
    a.commit(0, next).unwrap();
    assert_eq!(b.commit(0, stale).err(), Some(Error::Stale));
    let mut regression = a.load().unwrap();
    regression.receiver.floor = 0;
    assert_eq!(a.commit(1, regression).err(), Some(Error::Rejected));
    d.0.lock().unwrap().0 = None;
    let replacement = Protected::create(d.clone(), Keys(None), Rng(30), [8; 32], bundle()).unwrap();
    assert_eq!(b.load().err(), Some(Error::Stale));
    assert!(replacement.load().is_ok());
}
#[test]
fn failed_and_ambiguous_commits_restart_with_complete_bundle() {
    let d = Disk::default();
    let mut s = create(d.clone());
    let old = d.read().unwrap();
    d.0.lock().unwrap().1 = 1;
    assert_eq!(
        s.commit(0, s.load().unwrap()).err(),
        Some(Error::Unavailable)
    );
    assert!(d.read().unwrap() == old);
    d.0.lock().unwrap().1 = 2;
    let mut next = bundle();
    next.authority = Zeroizing::new(b"updated authority".to_vec());
    next.snapshot.receiver.floor = 5;
    assert_eq!(s.commit_bundle(0, next).err(), Some(Error::Unavailable));
    let s = Protected::open(d, Keys(Some([7; 32])), Rng(20), [8; 32]).unwrap();
    let actual = s.load_bundle().unwrap();
    assert_eq!(actual.snapshot.revision, 1);
    assert_eq!(actual.snapshot.receiver.floor, 5);
    assert!(
        same(&actual.authority, b"updated authority"),
        "complete authority transition"
    );
}
#[test]
fn wrong_unwrapped_root_invalid_lengths_and_fixed_diagnostics() {
    struct Wrong;
    impl PlatformKeys for Wrong {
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
            Ok(Zeroizing::new(vec![42; 32]))
        }
        fn destroy(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
            Ok(())
        }
    }
    let d = Disk::default();
    drop(create(d.clone()));
    assert!(ProtectedStore::open(d, Wrong, Rng(0), [8; 32]).is_err());
    let mut invalid = bundle();
    invalid.authority = Zeroizing::new(vec![3; MAX_AUTHORITY + 1]);
    assert!(Protected::create(Disk::default(), Keys(None), Rng(0), [8; 32], invalid).is_err());
    for error in [
        Error::Rejected,
        Error::Stale,
        Error::Unavailable,
        Error::KeyMissing,
    ] {
        assert!(matches!(
            format!("{error:?}").as_str(),
            "Rejected" | "Stale" | "Unavailable" | "KeyMissing"
        ));
    }
}

#[test]
fn failed_randomness_does_not_create_or_change_data() {
    let d = Disk::default();
    assert!(Protected::create(d.clone(), Keys(None), Rng(255), [8; 32], bundle()).is_err());
    assert!(d.0.lock().unwrap().0.is_none());
    let mut s = create(d.clone());
    let before = d.read().unwrap();
    s.0.random = Rng(255);
    assert_eq!(
        s.commit(0, s.load().unwrap()).err(),
        Some(Error::Unavailable)
    );
    assert!(d.read().unwrap() == before);
}

// Deliberately ignores wrap context so only bundle AEAD can reject header edits.
pub(super) struct ContextBlind;
impl PlatformKeys for ContextBlind {
    fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        Ok(())
    }
    fn seal(&mut self, _: &[u8; 32], _: &[u8], _: &[u8]) -> Result<Vec<u8>, KeyError> {
        Ok(b"public root handle".to_vec())
    }
    fn open(&mut self, _: &[u8; 32], _: &[u8], _: &[u8]) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        Ok(Zeroizing::new(vec![2; 32]))
    }
    fn destroy(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        Ok(())
    }
}
#[test]
fn aead_binds_incarnation_and_rejects_cross_header_splicing_without_wrap_context() {
    let disk = Disk::default();
    let mut a =
        ProtectedStore::create(disk.clone(), ContextBlind, Rng(0), [8; 32], bundle()).unwrap();
    let first = disk.read().unwrap();
    // Both authentic files use the same root and wrapped root, but a different
    // incarnation, nonce, and ciphertext length. Prove each opens on its own.
    a.0.incarnation = [9; 32];
    let mut other = bundle();
    other
        .authority
        .extend_from_slice(b" longer second authority");
    let second =
        a.0.encrypt(&other, b"public root handle", &[2; 32])
            .unwrap();
    disk.0.lock().unwrap().0 = Some(second.clone());
    assert!(ProtectedStore::open(disk.clone(), ContextBlind, Rng(10), [8; 32]).is_ok());
    disk.0.lock().unwrap().0 = Some(first.clone());
    assert!(ProtectedStore::open(disk.clone(), ContextBlind, Rng(10), [8; 32]).is_ok());

    // Opening obtains the incarnation from the tampered header: no stale-handle
    // or wrapping-context check can mask missing AEAD AAD in these assertions.
    let mut tampered = first.clone();
    tampered[82] ^= 1;
    disk.0.lock().unwrap().0 = Some(tampered);
    assert_eq!(
        ProtectedStore::open(disk.clone(), ContextBlind, Rng(10), [8; 32]).err(),
        Some(Error::Rejected)
    );
    let h = envelope::parse(&first, &[8; 32], 1).unwrap();
    let nonce_offset = h.aad.len() - 28;
    let mut spliced = first[..nonce_offset].to_vec();
    spliced.extend_from_slice(&second[nonce_offset..]);
    disk.0.lock().unwrap().0 = Some(spliced);
    assert_eq!(
        ProtectedStore::open(disk, ContextBlind, Rng(10), [8; 32]).err(),
        Some(Error::Rejected)
    );
}

// Stateful namespace lifecycle: deterministic *distinct* synthetic keys per create.
#[derive(Clone)]
struct Lifecycle(Arc<Mutex<(Keys, u8)>>);
impl PlatformKeys for Lifecycle {
    fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        let mut state = self.0.lock().unwrap();
        if state.0 .0.is_some() {
            return Err(KeyError::Rejected);
        }
        state.1 += 1;
        state.0 .0 = Some([state.1; 32]);
        Ok(())
    }
    fn seal(&mut self, ns: &[u8; 32], context: &[u8], plain: &[u8]) -> Result<Vec<u8>, KeyError> {
        self.0.lock().unwrap().0.seal(ns, context, plain)
    }
    fn open(
        &mut self,
        ns: &[u8; 32],
        context: &[u8],
        wrapped: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        self.0.lock().unwrap().0.open(ns, context, wrapped)
    }
    fn destroy(&mut self, ns: &[u8; 32]) -> Result<(), KeyError> {
        self.0.lock().unwrap().0.destroy(ns)
    }
}
#[test]
fn reset_requires_fresh_platform_key_and_copied_old_state_cannot_reopen() {
    let disk = Disk::default();
    let mut keys = Lifecycle(Arc::new(Mutex::new((Keys(None), 0))));
    let old =
        ProtectedStore::create(disk.clone(), keys.clone(), Rng(0), [8; 32], bundle()).unwrap();
    let copied = disk.read().unwrap();
    // Deleting files while retaining the alias cannot recreate the store.
    disk.0.lock().unwrap().0 = None;
    assert!(
        ProtectedStore::create(disk.clone(), keys.clone(), Rng(20), [8; 32], bundle()).is_err()
    );
    assert!(disk.0.lock().unwrap().0.is_none());
    keys.destroy(&[8; 32]).unwrap();
    let fresh =
        ProtectedStore::create(disk.clone(), keys.clone(), Rng(30), [8; 32], bundle()).unwrap();
    assert!(fresh.load().is_ok());
    assert_eq!(old.load().err(), Some(Error::Stale));
    disk.0.lock().unwrap().0 = Some(copied.clone());
    assert!(ProtectedStore::open(disk.clone(), keys, Rng(50), [8; 32]).is_err());
    assert!(
        disk.read().unwrap() == copied,
        "failed open never resets data"
    );
}

#[test]
fn frozen_version_one_envelope_opens_and_reencodes_exactly() {
    let fixture: Vec<u8> = include_str!("../../../../test-vectors/protected-v1.tsv")
        .lines()
        .rev() // PROTO row precedes its name prefix: lookup cannot depend on order.
        .find(|l| l.split_once('\t').is_some_and(|(name, _)| name == P::NAME))
        .unwrap()
        .split('\t')
        .nth(1)
        .unwrap()
        .as_bytes()
        .chunks_exact(2)
        .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect();
    let disk = Disk::default();
    disk.0.lock().unwrap().0 = Some(fixture.clone());
    let reopened = ProtectedStore::open(disk, ContextBlind, Rng(0), [8; 32])
        .unwrap()
        .load_bundle()
        .unwrap();
    assert!(same(&reopened.authority, b"public authority fixture"));
    assert_eq!(reopened.snapshot.revision, 0);
    assert!(same(
        &encode(&reopened.snapshot).unwrap(),
        &encode(&Snapshot::empty([1; 32], 0x8300).unwrap()).unwrap()
    ));
    let disk = Disk::default();
    ProtectedStore::create(
        disk.clone(),
        ContextBlind,
        Rng(0),
        [8; 32],
        Bundle {
            authority: Zeroizing::new(b"public authority fixture".to_vec()),
            snapshot: Snapshot::empty([1; 32], 0x8300).unwrap(),
        },
    )
    .unwrap();
    assert!(
        disk.read().unwrap() == fixture,
        "frozen v1 layout and authenticated bytes"
    );
}

#[test]
fn invalid_authority_is_rejected_before_platform_key_creation() {
    struct NeverCreate(Arc<std::sync::atomic::AtomicUsize>);
    impl PlatformKeys for NeverCreate {
        fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
            self.0.fetch_add(1, Ordering::SeqCst);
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
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut b = bundle();
    b.authority = Zeroizing::new(vec![0; MAX_AUTHORITY + 1]);
    let disk = Disk::default();
    assert!(matches!(
        ProtectedStore::create(disk.clone(), NeverCreate(calls.clone()), Rng(0), [8; 32], b),
        Err(Error::Rejected)
    ));
    assert!(disk.0.lock().unwrap().0.is_none());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn reference_plaintext_allocates_authority_snapshot_and_tag_together() {
    for size in [0, 1, 4096, MAX_AUTHORITY] {
        let b = Bundle {
            authority: Zeroizing::new(vec![1; size]),
            snapshot: bundle().snapshot,
        };
        let snapshot = encode(&b.snapshot).unwrap();
        assert_eq!(snapshot.capacity(), snapshot.len());
        let plain = super::envelope::Payload::encode(&b).unwrap();
        assert_eq!(plain.capacity(), plain.len() + 16);
    }
}
