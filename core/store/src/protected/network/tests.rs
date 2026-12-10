#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic network-store fixtures"
)]
use super::*;
use crate::keys::KeyError;
use crate::network_authority::{Descriptor, Phase, Side};
use crate::protected::tests::{same, Disk, Rng};
// Test-only opaque wrapping with a context-bound synthetic root.
type WrappedRoot = Option<(Vec<u8>, Zeroizing<Vec<u8>>)>;
#[derive(Clone, Default)]
struct Keys(Arc<Mutex<WrappedRoot>>);
impl PlatformKeys for Keys {
    fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        let mut key = self.0.lock().unwrap();
        if key.is_some() {
            return Err(KeyError::Rejected);
        }
        *key = Some((Vec::new(), Zeroizing::new(Vec::new())));
        Ok(())
    }
    fn seal(&mut self, _: &[u8; 32], c: &[u8], p: &[u8]) -> Result<Vec<u8>, KeyError> {
        *self.0.lock().unwrap() = Some((c.to_vec(), Zeroizing::new(p.to_vec())));
        Ok(vec![1])
    }
    fn open(&mut self, _: &[u8; 32], c: &[u8], w: &[u8]) -> Result<Zeroizing<Vec<u8>>, KeyError> {
        let key = self.0.lock().unwrap();
        let (context, root) = key.as_ref().ok_or(KeyError::Missing)?;
        if c != context || w != [1] {
            return Err(KeyError::Rejected);
        }
        Ok(root.clone())
    }
    fn destroy(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}
fn descriptor(context: u8, direction: u16) -> Descriptor {
    Descriptor {
        context: [context; 32],
        direction,
        item: [if context == 1 { 6 } else { 16 }; 48],
        key_id: [if context == 1 { 7 } else { 17 }; 32],
        slot: 0,
    }
}
fn bundle() -> NetworkBundle {
    let authority = NetworkAuthority {
        share_seed: Zeroizing::new([1; 32]),
        auth_seed: Zeroizing::new([2; 64]),
        predecessor_seed: Zeroizing::new([3; 64]),
        receive_seed: Zeroizing::new([4; 32]),
        device: [5; 32],
        share_id: [6; 32],
        auth_id: [7; 32],
        predecessor_id: [8; 32],
        account: [9; 32],
        side: Side::P0,
        phase: Phase::Local,
        session: [10; 32],
        config: [11; 32],
        certificate_at: 100,
        outgoing: descriptor(1, 0x8300),
        incoming: descriptor(2, 0x8301),
        route: [12; 32],
        queue: [13; 32],
        peer_receive_public: None,
    };
    NetworkBundle {
        revision: 0,
        authority,
        outgoing: Snapshot::empty([1; 32], 0x8300).unwrap(),
        incoming: Snapshot::empty([2; 32], 0x8301).unwrap(),
    }
}
type Protected = NetworkStore<Disk, Keys, Rng>;
fn create(d: Disk, k: Keys) -> Protected {
    Protected::create(d, k, Rng(0), [8; 32], bundle()).unwrap()
}
#[test]
fn interleaved_commits_reopen_preserve_exact_other_view_and_authority() {
    let d = Disk::default();
    let k = Keys::default();
    let s = create(d.clone(), k.clone());
    let (mut out, mut incoming) = s.views();
    let incoming_before = encode(&incoming.load().unwrap()).unwrap();
    let authority_before = s.load_bundle().unwrap().authority.encode().unwrap();
    let mut next = out.load().unwrap();
    next.receiver.floor = 1;
    assert_eq!(out.commit(0, next), Ok(1));
    assert!(same(
        &encode(&incoming.load().unwrap()).unwrap(),
        &incoming_before
    ));
    let out_before = encode(&out.load().unwrap()).unwrap();
    let mut next = incoming.load().unwrap();
    next.receiver.floor = 2;
    next.history.push(crate::History {
        payload_id: [3; 32],
        schema: 0x8000,
        text: Zeroizing::new(b"private history marker".to_vec()),
    });
    assert_eq!(incoming.commit(0, next), Ok(1));
    assert!(same(&encode(&out.load().unwrap()).unwrap(), &out_before));
    let b = s.load_bundle().unwrap();
    assert_eq!(b.revision, 2);
    assert!(same(&authority_before, &b.authority.encode().unwrap()));
    drop((s, out, incoming));
    let s = Protected::open(d.clone(), k, Rng(20), [8; 32]).unwrap();
    let b = s.load_bundle().unwrap();
    assert_eq!(b.outgoing.receiver.floor, 1);
    assert_eq!(b.incoming.receiver.floor, 2);
    assert!(same(&encode(&b.outgoing).unwrap(), &out_before));
    assert!(same(&b.incoming.history[0].text, b"private history marker"));
    assert!(!d
        .read()
        .unwrap()
        .windows(22)
        .any(|w| same(w, b"private history marker")));
}
#[test]
fn per_view_stale_writes_regressions_and_setup_revision() {
    let d = Disk::default();
    let s = create(d.clone(), Keys::default());
    let (mut a, mut b) = s.views();
    let mut duplicate = a.clone();
    let stale = a.load().unwrap();
    let concurrent = b.load().unwrap();
    assert_eq!(a.commit(0, stale.clone()), Ok(1));
    assert_eq!(duplicate.commit(0, stale), Err(Error::Stale));
    assert_eq!(
        b.commit(0, concurrent),
        Ok(1),
        "other view does not make snapshot stale"
    );
    assert_eq!(s.initialize_peer(0, [7; 32], [1; 1216]), Err(Error::Stale));
    let previous_out = encode(&a.load().unwrap()).unwrap();
    assert_eq!(s.initialize_peer(2, [7; 32], [1; 1216]), Ok(3));
    assert!(same(&previous_out, &encode(&a.load().unwrap()).unwrap()));
    assert_eq!(
        s.initialize_peer(3, [7; 32], [1; 1216]),
        Err(Error::Rejected)
    );
    let mut next = a.load().unwrap();
    next.receiver.context = [9; 32];
    assert_eq!(a.commit(1, next), Err(Error::Rejected));
    let mut next = b.load().unwrap();
    next.revision = 0;
    assert_eq!(b.commit(1, next), Err(Error::Stale));
    let mut next = a.load().unwrap();
    next.receiver.floor = 5;
    a.commit(1, next).unwrap();
    let mut next = a.load().unwrap();
    next.receiver.floor = 4;
    assert_eq!(a.commit(2, next), Err(Error::Rejected));
}
#[test]
fn parallel_view_commits_share_one_lock_without_lost_updates() {
    let s = create(Disk::default(), Keys::default());
    let (mut a, mut b) = s.views();
    let work = |v: &mut crate::protected::network::DirectionalStore<Disk, Keys, Rng>| {
        for _ in 0..8 {
            let next = v.load().unwrap();
            v.commit(next.revision, next).unwrap();
        }
    };
    std::thread::scope(|scope| {
        scope.spawn(|| work(&mut a));
        scope.spawn(|| work(&mut b));
    });
    let b = s.load_bundle().unwrap();
    assert_eq!(b.revision, 16);
    assert_eq!(b.outgoing.revision, 8);
    assert_eq!(b.incoming.revision, 8);
}
#[test]
fn failed_and_ambiguous_commits_leave_complete_reopenable_bundle() {
    let d = Disk::default();
    let k = Keys::default();
    let s = create(d.clone(), k.clone());
    let (mut a, b) = s.views();
    let old = d.read().unwrap();
    d.0.lock().unwrap().1 = 1;
    assert_eq!(a.commit(0, a.load().unwrap()), Err(Error::Unavailable));
    assert!(d.read().unwrap() == old);
    d.0.lock().unwrap().1 = 2;
    assert_eq!(a.commit(0, a.load().unwrap()), Err(Error::Unavailable));
    assert_eq!(a.commit(0, bundle().outgoing), Err(Error::Stale));
    drop((s, a, b));
    let s = Protected::open(d, k, Rng(20), [8; 32]).unwrap();
    let b = s.load_bundle().unwrap();
    assert_eq!(b.revision, 1);
    assert_eq!(b.outgoing.revision, 1);
    assert_eq!(b.incoming.revision, 0);
}
#[test]
fn corrupt_truncated_foreign_version_domain_and_keys_fail_closed_without_writes() {
    let d = Disk::default();
    let k = Keys::default();
    drop(create(d.clone(), k.clone()));
    let original = d.read().unwrap();
    for i in 0..original.len() {
        let mut bad = original.clone();
        bad[i] ^= 1;
        d.0.lock().unwrap().0 = Some(bad.clone());
        assert!(Protected::open(d.clone(), k.clone(), Rng(20), [8; 32]).is_err());
        assert!(d.read().unwrap() == bad);
        d.0.lock().unwrap().0 = Some(original[..i].to_vec());
        assert!(Protected::open(d.clone(), k.clone(), Rng(20), [8; 32]).is_err());
    }
    let mut trailing = original.clone();
    trailing.push(0);
    d.0.lock().unwrap().0 = Some(trailing);
    assert!(Protected::open(d.clone(), k.clone(), Rng(20), [8; 32]).is_err());
    d.0.lock().unwrap().0 = Some(original.clone());
    assert!(super::super::ProtectedStore::open(d.clone(), k.clone(), Rng(20), [8; 32]).is_err());
    assert!(Protected::open(d.clone(), k.clone(), Rng(20), [9; 32]).is_err());
    assert_eq!(
        Protected::open(d.clone(), Keys::default(), Rng(20), [8; 32]).err(),
        Some(Error::KeyMissing)
    );
    k.0.lock().unwrap().as_mut().unwrap().1.fill(9);
    assert!(Protected::open(d.clone(), k, Rng(20), [8; 32]).is_err());
    assert!(d.read().unwrap() == original);
}
#[test]
fn decoder_roundtrip_lengths_versions_counts_and_each_snapshot_validate() {
    let b = bundle();
    let original = b.encode().unwrap();
    assert!(same(
        &NetworkBundle::decode(&original).unwrap().encode().unwrap(),
        &original
    ));
    for n in 0..original.len() {
        assert!(NetworkBundle::decode(&original[..n]).is_err());
    }
    let mut bad = original.clone();
    bad.push(0);
    assert!(NetworkBundle::decode(&bad).is_err());
    for offset in [8, 9, 10, 18, 58, 59, 60, 61] {
        let mut bad = original.clone();
        bad[offset] = 255;
        assert!(NetworkBundle::decode(&bad).is_err());
    }
    let mut b = bundle();
    b.incoming.receiver.direction = 0x8300;
    assert!(b.encode().is_err());
    let mut b = bundle();
    b.outgoing.receiver.context = [2; 32];
    assert!(b.encode().is_err());
    let mut b = bundle();
    b.incoming.revision = 1;
    assert!(b.encode().is_err());
    let mut a = bundle().authority;
    let local = a.encode().unwrap();
    assert_eq!(local.len(), 774);
    a.phase = Phase::Ready;
    assert!(a.encode().is_err());
    a.peer_receive_public = Some([1; 1216]);
    let ready = a.encode().unwrap();
    assert_eq!(ready.len(), 1990);
    assert!(same(
        &NetworkAuthority::decode(&ready).unwrap().encode().unwrap(),
        &ready
    ));
    for bytes in [local, ready] {
        for n in 0..bytes.len() {
            assert!(NetworkAuthority::decode(&bytes[..n]).is_err());
        }
        let mut bad = bytes.clone();
        bad.push(0);
        assert!(NetworkAuthority::decode(&bad).is_err());
        for offset in [8, 9, 10, 18, 50, 52] {
            let mut bad = bytes.clone();
            bad[offset] = 255;
            assert!(NetworkAuthority::decode(&bad).is_err());
        }
    }
}
#[test]
#[ignore = "supplemental PROTO network Long enclosing decoder mutation/over-cap corpus"]
fn network_bundle_decoder_mutation_long() {
    let bytes = bundle().encode().unwrap();
    for i in 0..bytes.len() {
        for value in [0, 1, 127, 255] {
            let mut bad = bytes.clone();
            bad[i] = value;
            if let Ok(b) = NetworkBundle::decode(&bad) {
                assert!(same(&b.encode().unwrap(), &bad));
            }
        }
    }
    assert!(NetworkBundle::decode(&vec![0; MAX_BLOB + 1]).is_err());
    let mut bad = bytes;
    bad[58..62].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(NetworkBundle::decode(&bad).is_err());
}

#[test]
fn frozen_network_v1_envelope_and_authenticated_domain_stay_explicit() {
    use crate::protected::tests::ContextBlind;
    let fixture: Vec<u8> = include_str!("v1.hex")
        .trim()
        .as_bytes()
        .chunks_exact(2)
        .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect();
    let d = Disk::default();
    d.0.lock().unwrap().0 = Some(fixture.clone());
    let s = NetworkStore::open(d.clone(), ContextBlind, Rng(0), [8; 32]).unwrap();
    assert!(same(
        &s.load_bundle().unwrap().encode().unwrap(),
        &bundle().encode().unwrap()
    ));
    d.0.lock().unwrap().0 = None;
    NetworkStore::create(d.clone(), ContextBlind, Rng(0), [8; 32], bundle()).unwrap();
    assert!(
        d.read().unwrap() == fixture,
        "frozen encrypted format matches independent fixture"
    );
    // Cross-format rejection also relies on the distinct payload decoder;
    // the independent exact-byte fixture pins the version in AEAD AAD.
    let mut wrong = fixture;
    wrong[9] = 1;
    d.0.lock().unwrap().0 = Some(wrong);
    assert!(
        crate::protected::ProtectedStore::open(d.clone(), ContextBlind, Rng(0), [8; 32]).is_err()
    );
    let reference = include_str!("../../../../../test-vectors/protected-v1.tsv")
        .lines()
        .find(|l| l.split_once('\t').is_some_and(|(name, _)| name == P::NAME))
        .unwrap()
        .split_once('\t')
        .unwrap()
        .1;
    d.0.lock().unwrap().0 = Some(
        reference
            .as_bytes()
            .chunks_exact(2)
            .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
            .collect(),
    );
    assert!(NetworkStore::open(d, ContextBlind, Rng(0), [8; 32]).is_err());
}
#[test]
fn populated_pending_replay_history_cursor_survive_other_direction_and_reopen() {
    let fixture = include_str!("../../../../../test-vectors/store-v1.tsv")
        .lines()
        .find(|l| {
            l.split_once('\t')
                .is_some_and(|(name, _)| name == format!("{}_populated", P::NAME))
        })
        .unwrap()
        .split_once('\t')
        .unwrap()
        .1;
    let bytes: Vec<u8> = fixture
        .as_bytes()
        .chunks_exact(2)
        .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
        .collect();
    let mut b = bundle();
    b.outgoing = decode(&bytes).unwrap();
    b.outgoing.revision = 0;
    let mut incoming = b.outgoing.clone();
    incoming.pending.clear();
    incoming.receiver.context = [2; 32];
    incoming.receiver.direction = 0x8301;
    b.incoming = incoming;
    let out_before = encode(&b.outgoing).unwrap();
    let in_before = encode(&b.incoming).unwrap();
    let d = Disk::default();
    let k = Keys::default();
    let s = Protected::create(d.clone(), k.clone(), Rng(0), [8; 32], b).unwrap();
    let (mut a, mut b) = s.views();
    a.commit(0, a.load().unwrap()).unwrap();
    assert!(same(&encode(&b.load().unwrap()).unwrap(), &in_before));
    let out = a.load().unwrap();
    let expected = encode(&out).unwrap();
    assert!(!same(&expected, &out_before));
    b.commit(0, b.load().unwrap()).unwrap();
    assert!(same(&encode(&a.load().unwrap()).unwrap(), &expected));
    drop((s, a, b));
    let s = Protected::open(d, k, Rng(20), [8; 32]).unwrap();
    let actual = s.load_bundle().unwrap();
    assert!(same(&encode(&actual.outgoing).unwrap(), &expected));
    assert_eq!(actual.outgoing.pending.len(), 1);
    assert_eq!(actual.incoming.history.len(), 1);
    assert_eq!(actual.incoming.receiver.replay.len(), 1);
    assert_eq!(actual.incoming.cursor.seq, 5);
}
#[test]
fn external_ciphertext_cas_race_rejects_without_overwriting_other_view() {
    struct Race {
        disk: Disk,
        replacement: Vec<u8>,
    }
    impl AtomicBlob for Race {
        fn read(&self) -> Result<Vec<u8>, Error> {
            self.disk.read()
        }
        fn replace(&mut self, before: Option<&[u8]>, next: &[u8]) -> Result<(), Error> {
            self.disk.0.lock().unwrap().0 = Some(self.replacement.clone());
            self.disk.replace(before, next)
        }
    }
    let d = Disk::default();
    let k = Keys::default();
    let s = create(d.clone(), k.clone());
    let before = d.read().unwrap();
    let (_, mut b) = s.views();
    b.commit(0, b.load().unwrap()).unwrap();
    let replacement = d.read().unwrap();
    d.0.lock().unwrap().0 = Some(before);
    let other = NetworkStore::open(
        Race {
            disk: d.clone(),
            replacement: replacement.clone(),
        },
        k,
        Rng(20),
        [8; 32],
    )
    .unwrap();
    let (mut a, _) = other.views();
    assert_eq!(a.commit(0, a.load().unwrap()), Err(Error::Stale));
    assert!(d.read().unwrap() == replacement);
    assert_eq!(s.load_bundle().unwrap().incoming.revision, 1);
}

#[test]
fn invalid_initial_bundle_rejects_before_key_creation_and_revision_exhaustion_is_atomic() {
    for wrong in 0..3 {
        let k = Keys::default();
        let d = Disk::default();
        let mut b = bundle();
        match wrong {
            0 => b.outgoing.revision = 1,
            1 => b.incoming.receiver.context = [9; 32],
            _ => b.authority.phase = Phase::Ready,
        }
        assert!(Protected::create(d.clone(), k.clone(), Rng(0), [8; 32], b).is_err());
        assert!(k.0.lock().unwrap().is_none());
        assert!(d.0.lock().unwrap().0.is_none());
    }
    for view_exhausted in [false, true] {
        let d = Disk::default();
        let k = Keys::default();
        let mut b = bundle();
        b.revision = u64::MAX;
        if view_exhausted {
            b.outgoing.revision = u64::MAX;
        } else {
            b.incoming.revision = u64::MAX;
        }
        Envelope::create(d.clone(), k.clone(), Rng(0), [8; 32], b).unwrap();
        let s = Protected::open(d.clone(), k, Rng(20), [8; 32]).unwrap();
        let (mut a, _) = s.views();
        let before = d.read().unwrap();
        let next = a.load().unwrap();
        assert_eq!(a.commit(next.revision, next), Err(Error::Rejected));
        assert!(d.read().unwrap() == before);
        assert_eq!(
            s.initialize_peer(u64::MAX, [7; 32], [1; 1216]),
            Err(Error::Rejected)
        );
        assert!(d.read().unwrap() == before);
    }
}

#[test]
fn peer_key_validation_and_fixed_id_reject_before_any_publication() {
    let d = Disk::default();
    let s = create(d.clone(), Keys::default());
    let before = d.read().unwrap();
    let mut low_order = [1; 1216];
    low_order[1184..].fill(0);
    let mut noncanonical = [1; 1216];
    noncanonical[1215] |= 128;
    let mut malformed_mlkem = [1; 1216];
    malformed_mlkem[..3].fill(255);
    for (id, public) in [
        ([17; 32], [1; 1216]), // incoming id cannot identify the peer receive key
        ([0; 32], [1; 1216]),
        ([7; 32], [0; 1216]),
        ([7; 32], low_order),
        ([7; 32], noncanonical),
        ([7; 32], malformed_mlkem),
    ] {
        assert_eq!(s.initialize_peer(0, id, public), Err(Error::Rejected));
        assert!(d.read().unwrap() == before);
        let b = s.load_bundle().unwrap();
        assert_eq!(b.revision, 0);
        assert_eq!(b.authority.phase, Phase::Local);
        assert!(b.authority.peer_receive_public.is_none());
    }
    assert_eq!(s.initialize_peer(0, [7; 32], [1; 1216]), Ok(1));
    let ready = d.read().unwrap();
    assert_eq!(
        s.initialize_peer(1, [7; 32], [1; 1216]),
        Err(Error::Rejected)
    );
    assert!(d.read().unwrap() == ready);
}

#[test]
fn direction_ids_and_exact_bundle_revision_are_required_on_encode_and_decode() {
    for same_item in [true, false] {
        let mut b = bundle();
        let mut bytes = b.encode().unwrap();
        // Authority starts at 62; descriptors at 478, 594 within authority.
        let (first, second, width) = if same_item {
            (574, 690, 48)
        } else {
            (622, 738, 32)
        };
        bytes.copy_within(first..first + width, second);
        assert!(NetworkBundle::decode(&bytes).is_err());
        if same_item {
            b.authority.incoming.item = b.authority.outgoing.item;
        } else {
            b.authority.incoming.key_id = b.authority.outgoing.key_id;
        }
        assert!(b.encode().is_err());
    }
    let mut b = bundle();
    b.revision = 1;
    assert!(b.encode().is_err());
    let mut bytes = bundle().encode().unwrap();
    bytes[57] = 1;
    assert!(NetworkBundle::decode(&bytes).is_err());
    let mut b = bundle();
    b.revision = u64::MAX;
    b.outgoing.revision = u64::MAX;
    b.incoming.revision = 1;
    assert!(b.encode().is_err(), "sum overflow rejects");
}

#[test]
fn secret_encoders_reserve_complete_plaintext_and_tag_before_seed_copies() {
    let mut b = bundle();
    for ready in [false, true] {
        if ready {
            b.authority.phase = Phase::Ready;
            b.authority.peer_receive_public = Some([1; 1216]);
            b.revision = 1;
        }
        for snapshot in [&b.outgoing, &b.incoming] {
            let bytes = encode(snapshot).unwrap();
            assert_eq!(bytes.capacity(), bytes.len());
        }
        let authority = b.authority.encode().unwrap();
        assert_eq!(authority.capacity(), authority.len());
        let plain = b.encode().unwrap();
        assert_eq!(plain.capacity(), plain.len() + 16);
    }
}

#[test]
#[ignore = "supplemental PROTO network Long exact aggregate cap through envelope"]
fn aggregate_cap_roundtrips_with_maximum_wrapped_root_and_rejects_growth() {
    use crate::protected::tests::ContextBlind;
    let mut b = bundle();
    // Build two individually valid views whose aggregate reaches the payload cap.
    let mut remaining = MAX_PLAIN - b.encode().unwrap().len();
    for snapshot in [&mut b.outgoing, &mut b.incoming] {
        for index in 1u32..=2200 {
            if remaining < 39 {
                break;
            }
            // Each History contributes 32+2+4 bytes plus nonempty UTF-8 text.
            let n = 16384.min(remaining - 38);
            let mut id = [0; 32];
            id[..4].copy_from_slice(&index.to_be_bytes());
            snapshot.history.push(crate::History {
                payload_id: id,
                schema: 0x8000,
                text: Zeroizing::new(vec![b'x'; n]),
            });
            remaining -= n + 38;
        }
    }
    assert_eq!(remaining, 0);
    let plain = b.encode().unwrap();
    assert_eq!(plain.len(), MAX_PLAIN);
    assert_eq!(plain.capacity(), plain.len() + 16);
    drop(plain);
    let d = Disk::default();
    let mut envelope =
        Envelope::create(d.clone(), ContextBlind, Rng(0), [8; 32], bundle()).unwrap();
    let bytes = envelope.encrypt(&b, &vec![1; 4096], &[2; 32]).unwrap();
    assert_eq!(bytes.len(), MAX_BLOB);
    d.0.lock().unwrap().0 = Some(bytes);
    let decoded = NetworkStore::open(d, ContextBlind, Rng(10), [8; 32])
        .unwrap()
        .load_bundle()
        .unwrap();
    assert_eq!(decoded.encode().unwrap().len(), MAX_PLAIN);
    b.incoming.history.last_mut().unwrap().text.push(b'x');
    assert!(b.encode().is_err());
}
