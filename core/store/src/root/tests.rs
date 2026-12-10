#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic root fixtures"
)]
//! L5 tests (charter-l5 step 2, API freeze §7 L5 fixture): root codec round trips, the H and S
//! bounds at their maxima, version dispatch before and after authentication, the receive
//! frame (§9) in both profiles, publication outcome classes, key and sync failures, and the
//! account semantics of [`memory::MemoryAccount`].
use super::*;
use crate::fs::model::{Effect, FaultFs, Op};
use crate::fs::FsError;
use crate::keys::{KeyError, PlatformKeys};
use crate::pending::MAX_FRAME_L;
use crate::protected::Random;
use sha2::{Digest, Sha384};
use sigrelay_protocol::messaging::SendIdentity;
use std::sync::{Arc, Mutex};

mod account;
mod oracle_store_fix_2;
mod store_fix_2;
mod vectors;

pub(super) const NS: [u8; 32] = [8; 32];
pub(super) const INC: [u8; 32] = [1; 32];
pub(super) const R: [u8; 32] = [0x42; 32];

/// Nonce k is the first bytes of SHA-384(`SRV2TESTNONCE` ‖ u64 k), as in the log vectors.
#[derive(Default)]
pub(super) struct Seq(pub u64);
impl Random for Seq {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), Error> {
        let d = Sha384::new()
            .chain_update(b"SRV2TESTNONCE")
            .chain_update(self.0.to_be_bytes())
            .finalize();
        bytes.copy_from_slice(&d[..bytes.len()]);
        self.0 += 1;
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct KeyState {
    pub created: bool,
    pub fail: Option<KeyError>,
    pub lifecycle: u32,
}
/// Wrapped R is SHA-384(context)[..16] ‖ R: bound to the wrap context, deterministic.
#[derive(Clone, Default)]
pub(super) struct Keys(pub Arc<Mutex<KeyState>>);
impl Keys {
    pub fn created() -> Self {
        let k = Self::default();
        k.0.lock().unwrap().created = true;
        k
    }
    pub fn fail(&self, e: Option<KeyError>) {
        self.0.lock().unwrap().fail = e;
    }
}
pub(super) fn wrap_of(context: &[u8], root: &[u8]) -> Vec<u8> {
    let mut w = Sha384::digest(context)[..16].to_vec();
    w.extend(root);
    w
}
impl PlatformKeys for Keys {
    fn create(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        let mut k = self.0.lock().unwrap();
        k.lifecycle += 1;
        if k.created {
            return Err(KeyError::Rejected);
        }
        k.created = true;
        Ok(())
    }
    fn seal(&mut self, _: &[u8; 32], context: &[u8], plain: &[u8]) -> Result<Vec<u8>, KeyError> {
        Ok(wrap_of(context, plain))
    }
    fn open(
        &mut self,
        _: &[u8; 32],
        context: &[u8],
        wrapped: &[u8],
    ) -> Result<zeroize::Zeroizing<Vec<u8>>, KeyError> {
        let k = self.0.lock().unwrap();
        if let Some(e) = k.fail {
            return Err(e);
        }
        if !k.created {
            return Err(KeyError::Missing);
        }
        if wrapped.len() != 48 || wrapped[..16] != Sha384::digest(context)[..16] {
            return Err(KeyError::Rejected);
        }
        Ok(zeroize::Zeroizing::new(wrapped[16..].to_vec()))
    }
    fn destroy(&mut self, _: &[u8; 32]) -> Result<(), KeyError> {
        let mut k = self.0.lock().unwrap();
        k.lifecycle += 1;
        k.created = false;
        Ok(())
    }
}

pub(super) fn dev_authority() -> Vec<u8> {
    let mut a = b"SRDEVKEY\0\x01".to_vec();
    a.extend([7u8; 384]);
    a
}
pub(super) fn reference() -> Account {
    Account::empty(
        Profile::Reference,
        Zeroizing::new(dev_authority()),
        &[([1; 32], 0x8300)],
    )
}
#[cfg(feature = "proto-network")]
pub(super) fn authority() -> crate::network_authority::NetworkAuthority {
    use crate::network_authority::{Descriptor, NetworkAuthority, Phase, Side};
    let d = |c: u8, direction| Descriptor {
        context: [c; 32],
        direction,
        item: [c + 5; 48],
        key_id: [c + 6; 32],
        slot: 0,
    };
    NetworkAuthority {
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
        outgoing: d(1, 0x8300),
        incoming: d(2, 0x8301),
        route: [12; 32],
        queue: [13; 32],
        peer_receive_public: None,
    }
}
#[cfg(feature = "proto-network")]
pub(super) fn network() -> Account {
    Account::empty(
        Profile::Network,
        authority().encode().unwrap(),
        &[([1; 32], 0x8300), ([2; 32], 0x8301)],
    )
}
/// Every profile this build supports.
pub(super) fn accounts() -> Vec<Account> {
    #[allow(unused_mut, reason = "network only with proto-network")]
    let mut v = vec![reference()];
    #[cfg(feature = "proto-network")]
    v.push(network());
    v
}

pub(super) fn wrapped(profile: Profile) -> Vec<u8> {
    wrap_of(&seal::context(profile, &NS, &INC), &R)
}
pub(super) fn sealed(a: &Account) -> Vec<u8> {
    seal(a, &NS, &INC, &wrapped(a.profile), &R, &mut Seq::default()).unwrap()
}
pub(super) fn opened(bytes: &[u8], profile: Profile) -> Result<Account, Error> {
    open(bytes, &NS, profile, &mut Keys::created()).map(|(a, _, _)| a)
}
pub(super) fn same(a: &Account, b: &Account) -> bool {
    a.profile == b.profile
        && *a.authority == *b.authority
        && a.bundle_revision == b.bundle_revision
        && a.views == b.views
}

/// A root from raw H and S plaintexts under the fixture key; `h` receives the S digest.
pub(super) fn forge(profile: Profile, s: Vec<u8>, h: impl FnOnce([u8; 48]) -> Vec<u8>) -> Vec<u8> {
    let mut header = seal::context(profile, &NS, &INC);
    let w = wrapped(profile);
    header.extend((w.len() as u32).to_be_bytes());
    header.extend(&w);
    let k = Subkeys {
        root: &R,
        incarnation: INC,
        namespace: NS,
    }
    .root_key()
    .unwrap();
    let mut rng = Seq::default();
    let s_frame = seal::encrypt(&k, &header, b'S', Zeroizing::new(s), &mut rng).unwrap();
    let digest: [u8; 48] = Sha384::digest(&s_frame).into();
    let h_frame = seal::encrypt(&k, &header, b'H', Zeroizing::new(h(digest)), &mut rng).unwrap();
    [header, h_frame, s_frame].concat()
}
/// `a`'s root with its S plaintext changed by `f`.
fn forge_s(a: &Account, f: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut s = encode_s(a).unwrap().to_vec();
    f(&mut s);
    forge(a.profile, s, |d| encode_h(a, &d).unwrap())
}
/// Where the (first) view state starts in S.
fn view_offset(a: &Account) -> usize {
    match a.profile {
        Profile::Reference => 6 + a.authority.len(),
        Profile::Network => 58 + 4 + a.authority.len() + 4,
    }
}

#[test]
fn both_profiles_round_trip_deterministically() {
    for a in accounts() {
        let bytes = sealed(&a);
        assert!(same(&opened(&bytes, a.profile).unwrap(), &a));
        assert_eq!(sealed(&a), bytes);
        assert_eq!(
            forge(a.profile, encode_s(&a).unwrap().to_vec(), |d| encode_h(
                &a, &d
            )
            .unwrap()),
            bytes
        );
        // The empty receive frame closes S (§9).
        assert!(encode_s(&a).unwrap().ends_with(&[0, 1, 0, 0, 0, 0]));
    }
}

fn lock_files(fs: &FaultFs) {
    fs.put("state.lock", b"");
    fs.put("lifecycle.lock", b"");
}

#[test]
fn create_writes_the_guard_first() {
    for a in accounts() {
        let fs = FaultFs::new(1);
        lock_files(&fs);
        let keys = Keys::default();
        let opened = create(
            &mut fs.clone(),
            &mut keys.clone(),
            &mut Seq::default(),
            &NS,
            &a,
        )
        .unwrap();
        assert!(same(&opened.account, &a));
        let ops: Vec<(Op, String)> = fs.trace().into_iter().map(|c| (c.op, c.name)).collect();
        let want = [
            (Op::List, ""),
            (Op::Create, GUARD),
            (Op::Sync, GUARD),
            (Op::SyncDir, ""),
            (Op::Create, NEXT),
            (Op::Sync, NEXT),
            (Op::Rename, NEXT),
            (Op::SyncDir, ""),
        ];
        let want: Vec<(Op, String)> = want.iter().map(|(o, n)| (*o, n.to_string())).collect();
        assert_eq!(ops, want);
        assert_eq!(fs.get(GUARD).unwrap(), guard(&NS));
        assert_eq!(guard(&NS).len(), 82);
        assert_eq!(keys.0.lock().unwrap().lifecycle, 1);
        // An existing account is refused after the listing, before any write or key call.
        let calls = fs.calls();
        assert_eq!(
            create(&mut fs.clone(), &mut keys.clone(), &mut Seq(9), &NS, &a).err(),
            Some(Error::Rejected)
        );
        assert!(fs.trace()[calls as usize..]
            .iter()
            .all(|c| c.op == Op::List));
        assert_eq!(keys.0.lock().unwrap().lifecycle, 1);
        // A non-empty account is refused before any I/O.
        let mut b = sealed_account(&a);
        b.views[0].state.revision = 1;
        if b.profile == Profile::Network {
            b.bundle_revision = 1;
        }
        let empty = FaultFs::new(2);
        assert_eq!(
            create(
                &mut empty.clone(),
                &mut Keys::default(),
                &mut Seq(0),
                &NS,
                &b
            )
            .err(),
            Some(Error::Rejected)
        );
        assert_eq!(empty.calls(), 0);
    }
}

/// A fresh copy of `a` (Account is not Clone: it owns the authority).
pub(super) fn sealed_account(a: &Account) -> Account {
    opened(&sealed(a), a.profile).unwrap()
}

/// The largest heads §1.2 allows: popcount 56 peaks per log, non-empty tries and pending.
fn maximal_heads() -> Heads {
    let log = |kind: log::Kind| {
        let n = (1u64 << 56) - 1;
        let evictable = kind.evictable();
        let h = log::Head {
            n,
            tail_segment: 1,
            tail_length: 1000,
            first_live_segment: u32::from(evictable),
            first_live_index: u64::from(evictable),
            aux1: if kind == log::Kind::Junk { 9 } else { 0 },
            aux2: 0,
            peaks: vec![[3; 32]; 56],
        };
        h.validate(kind).unwrap();
        h
    };
    let trie = trie::Head {
        generation: 1,
        committed_length: 10_000,
        live_bytes: 5_000,
        entries: 10,
        dangling_bound: 0,
        root_offset: 120,
        root_length: 100,
        root_digest: [9; 32],
    };
    Heads {
        h: log(log::Kind::History),
        q: log(log::Kind::Quarantine),
        e: log(log::Kind::Receive),
        j: log(log::Kind::Junk),
        x: trie,
        y: trie,
        p: PendingHead {
            generation: 3,
            committed_length: 120 + 256 * (4 + u64::from(MAX_FRAME_L)),
            // live = 120 + Σ(4 + L) over the 256 full frames.
            live_bytes: 120 + 256 * (4 + u64::from(MAX_FRAME_L)),
        },
    }
}
fn full_directory() -> Vec<PendingEntry> {
    (0..256u64)
        .map(|i| {
            let mut id = [0x40; 32];
            id[..8].copy_from_slice(&i.to_be_bytes());
            PendingEntry {
                identity: SendIdentity {
                    logical_id: id,
                    payload_id: [0x41; 32],
                    deadline: 1_000_000 + i,
                },
                offset: 120 + i * (4 + u64::from(MAX_FRAME_L)),
                length: MAX_FRAME_L,
                digest: [0x44; 32],
            }
        })
        .collect()
}
fn maximal(a: &Account) -> Account {
    let mut m = sealed_account(a);
    for v in &mut m.views {
        v.heads = maximal_heads();
        v.state.directory = full_directory();
        v.state.counters = Counters {
            q_repeats: u64::MAX,
            j_repeats: u64::MAX,
            j_unrecorded: u64::MAX,
            j_day: u32::MAX,
            j_day_records: 256,
            j_day_bytes: 1 << 20,
        };
    }
    #[cfg(feature = "proto-network")]
    if m.profile == Profile::Network {
        let mut auth = authority();
        auth.phase = crate::network_authority::Phase::Ready;
        auth.peer_receive_public = Some([1; 1216]);
        m.authority = auth.encode().unwrap();
        m.bundle_revision = 1;
    }
    m
}

/// §1.2 bounds at their maxima: a view state is 29,864 B, a network S 61,794 B (61.8 KB with
/// the Ready authority and the receive frame), H per view 7,469 B, well inside 32 KiB.
#[test]
fn h_and_s_bounds_at_their_maxima() {
    assert_eq!(VIEW_STATE_MAX, 29_864);
    for a in accounts() {
        let m = maximal(&a);
        let s = encode_s(&m).unwrap();
        let h = encode_h(&m, &[0; 48]).unwrap();
        let views = m.views.len();
        let s_max = match m.profile {
            Profile::Reference => 2 + 4 + 394 + VIEW_STATE_MAX + 6,
            Profile::Network => 58 + 4 + NETWORK_AUTHORITY_MAX + 2 * (4 + VIEW_STATE_MAX) + 6,
        };
        assert_eq!(s.len(), s_max);
        assert_eq!(h.len(), 3 + views * 7_469 + 48);
        assert!(h.len() <= MAX_H && s.len() <= MAX_S);
        assert!(same(&opened(&sealed(&m), m.profile).unwrap(), &m));
        // One more pending row is refused, by the encoder and by the decoder.
        let mut over = maximal(&a);
        let extra = PendingEntry {
            identity: SendIdentity {
                logical_id: [0x55; 32],
                ..over.views[0].state.directory[0].identity
            },
            ..over.views[0].state.directory[0]
        };
        over.views[0].state.directory.push(extra);
        assert_eq!(
            encode_s(&over).err().or(over.validate().err()),
            Some(Error::Rejected)
        );
        let at = view_offset(&m) + 50 + 82;
        let bytes = forge_s(&m, |s| s[at..at + 2].copy_from_slice(&257u16.to_be_bytes()));
        assert_eq!(opened(&bytes, m.profile).err(), Some(Error::Rejected));
    }
    // The reference authority bound: 1 MiB fits S, one byte more is refused.
    let mut r = reference();
    r.authority = Zeroizing::new(vec![7; REFERENCE_AUTHORITY_MAX]);
    assert!(encode_s(&r).unwrap().len() <= MAX_S);
    assert!(same(&opened(&sealed(&r), r.profile).unwrap(), &r));
    r.authority = Zeroizing::new(vec![7; REFERENCE_AUTHORITY_MAX + 1]);
    assert_eq!(r.validate().err(), Some(Error::Rejected));
}

/// A section length above its cap is refused before decryption.
#[test]
fn section_lengths_are_bounded_before_use() {
    for a in accounts() {
        let bytes = sealed(&a);
        let h_len = 114 + 4 + 48 + 24;
        for (at, value) in [(h_len, MAX_H as u32 + 17), (h_len, 15u32)] {
            let mut b = bytes.clone();
            b[at..at + 4].copy_from_slice(&value.to_be_bytes());
            assert_eq!(opened(&b, a.profile).err(), Some(Error::Rejected));
        }
    }
}

/// Pre-authentication recognition: the header decides before any key use. Newer versions are 18.
/// Version 0, the other profile, a retired version without its exact retired framing, a bare
/// SRV2MSG v1 header (it names no namespace to check), a misbound tuple or namespace, and
/// malformed lengths are 8. Genuine retired roots are in `store_fix_2`. The key provider fails
/// every call, so a result other than 12 shows the key was never used.
#[test]
fn unknown_versions_and_trailing_bytes_are_refused() {
    for a in accounts() {
        let bytes = sealed(&a);
        let keys = Keys::created();
        keys.fail(Some(KeyError::Missing));
        let check = |b: &[u8]| open(b, &NS, a.profile, &mut keys.clone()).map(|_| ()).err();
        assert_eq!(check(&bytes), Some(Error::KeyMissing));
        let other = if a.profile == Profile::Reference {
            4
        } else {
            3
        };
        for (version, want) in [
            (0u16, Error::Rejected),
            (1, Error::Rejected),
            (2, Error::Rejected),
            (other, Error::Rejected),
            (5, Error::FormatResetRequired),
            (u16::MAX, Error::FormatResetRequired),
        ] {
            let mut b = bytes.clone();
            b[8..10].copy_from_slice(&version.to_be_bytes());
            assert_eq!(check(&b), Some(want), "version {version}");
            assert_eq!(recognize(&b, &NS, a.profile).err(), Some(want));
        }
        let mut msg = b"SRV2MSG\0\x00\x01".to_vec();
        msg.extend(&bytes[10..]);
        assert_eq!(check(&msg), Some(Error::Rejected));
        for at in [10, 18, 50, 81] {
            let mut b = bytes.clone();
            b[at] ^= 1; // tuple, environment, namespace
            assert_eq!(check(&b), Some(Error::Rejected), "byte {at}");
        }
        let mut b = bytes.clone();
        b.push(0);
        assert_eq!(check(&b), Some(Error::Rejected));
        assert_eq!(check(&bytes[..bytes.len() - 1]), Some(Error::Rejected));
        assert_eq!(check(&[]), Some(Error::Rejected));
        assert_eq!(check(b"SRV2ENC\0"), Some(Error::Rejected));
    }
}

/// Authenticated inner versions and the §9 receive frame, in both profiles.
#[test]
fn inner_versions_and_the_receive_frame_dispatch() {
    use Error::{FormatResetRequired as Reset, Rejected};
    for a in accounts() {
        let p = a.profile;
        // H's own version.
        for (v, want) in [(0u16, Rejected), (2, Reset)] {
            let b = forge(p, encode_s(&a).unwrap().to_vec(), |d| {
                let mut h = encode_h(&a, &d).unwrap();
                h[..2].copy_from_slice(&v.to_be_bytes());
                h
            });
            assert_eq!(opened(&b, p).err(), Some(want), "H v{v}");
        }
        // S's own version: v3 `u16(2)`, v4 `SRNETBND\0` and a version byte.
        for (v, want) in [(0u16, Rejected), (1, Reset), (3, Reset)] {
            let b = forge_s(&a, |s| match p {
                Profile::Reference => s[..2].copy_from_slice(&v.to_be_bytes()),
                Profile::Network => s[9] = v as u8,
            });
            assert_eq!(opened(&b, p).err(), Some(want), "S v{v}");
        }
        // The SRV2MSG view state: v1 is the retired snapshot header.
        let at = view_offset(&a) + 8;
        for (v, want) in [(0u16, Rejected), (1, Reset), (3, Reset)] {
            let b = forge_s(&a, |s| s[at..at + 2].copy_from_slice(&v.to_be_bytes()));
            assert_eq!(opened(&b, p).err(), Some(want), "SRV2MSG v{v}");
        }
        let mut cap = vec![0, 1];
        cap.extend((RECEIVE_V1_CAP + 1).to_be_bytes());
        cap.extend(vec![0; RECEIVE_V1_CAP as usize + 1]);
        let frames: Vec<(Vec<u8>, Option<Error>)> = vec![
            (vec![0, 1, 0, 0, 0, 0], None),
            (vec![0, 0, 0, 0, 0, 0], Some(Rejected)),
            (vec![0, 1, 0, 0, 0, 1, 7], Some(Rejected)),
            (cap, Some(Rejected)),
            (vec![0, 2, 0, 0, 0, 0], Some(Reset)),
            (vec![0, 2, 0, 0, 0, 3, 1, 2, 3], Some(Reset)),
            (vec![0xff, 0xff, 0, 0, 0, 0], Some(Reset)),
            (vec![0, 2, 0, 0, 0, 4, 1, 2, 3], Some(Rejected)),
            (vec![0, 2, 0, 0, 0, 2, 1, 2, 3], Some(Rejected)),
            (vec![0, 1, 0, 0, 0, 0, 0], Some(Rejected)),
            (vec![0, 1, 0, 0], Some(Rejected)),
            (vec![], Some(Rejected)),
        ];
        for (frame, want) in frames {
            let b = forge_s(&a, |s| {
                s.truncate(s.len() - 6);
                s.extend(&frame);
            });
            assert_eq!(
                opened(&b, p).err(),
                want,
                "frame {:?}",
                &frame[..frame.len().min(9)]
            );
        }
        // H commits to S: a wrong digest is integrity.
        let b = forge(p, encode_s(&a).unwrap().to_vec(), |mut d| {
            d[0] ^= 1;
            encode_h(&a, &d).unwrap()
        });
        assert_eq!(opened(&b, p).err(), Some(Rejected));
        // An authenticated section with a flipped ciphertext byte is integrity.
        let mut b = sealed(&a);
        let last = b.len() - 1;
        b[last] ^= 1;
        assert_eq!(opened(&b, p).err(), Some(Rejected));
    }
}

#[test]
fn publication_outcome_classes() {
    let a = reference();
    let old = sealed(&a);
    let mut next_account = sealed_account(&a);
    next_account.views[0].state.revision = 1;
    let next = sealed(&next_account);
    // (call offset from the publish start, op error, effect) → outcome, root.next left behind.
    let cases = [
        (
            0,
            FsError::StorageFull,
            Effect::None,
            Err(PublishError::Refused(Error::StorageFull)),
            false,
        ),
        (
            0,
            FsError::Io,
            Effect::Torn,
            Err(PublishError::Refused(Error::Unavailable)),
            true,
        ),
        (
            1,
            FsError::Io,
            Effect::None,
            Err(PublishError::Refused(Error::Unavailable)),
            true,
        ),
        (
            2,
            FsError::Io,
            Effect::None,
            Err(PublishError::Refused(Error::Unavailable)),
            true,
        ),
        (
            2,
            FsError::Io,
            Effect::Full,
            Err(PublishError::Indeterminate),
            false,
        ),
        (
            3,
            FsError::Io,
            Effect::None,
            Err(PublishError::Indeterminate),
            false,
        ),
        (99, FsError::Io, Effect::None, Ok(()), false),
    ];
    for (at, error, effect, want, staged) in cases {
        let fs = FaultFs::new(3);
        fs.put(ROOT, &old);
        fs.fail_at(fs.calls() + at, error, effect);
        assert_eq!(
            publish(&mut fs.clone(), &next),
            want,
            "call {at} {error:?} {effect:?}"
        );
        assert_eq!(fs.get(NEXT).is_some(), staged, "call {at}");
        let root = fs.get(ROOT).unwrap();
        match want {
            Err(PublishError::Refused(_)) => assert_eq!(root, old),
            Err(PublishError::Indeterminate) if at == 2 || at == 3 => assert_eq!(root, next),
            _ => assert_eq!(root, next),
        }
    }
    // A leftover root.next is refused; nothing is replaced.
    let fs = FaultFs::new(4);
    fs.put(ROOT, &old);
    fs.put(NEXT, b"stale");
    assert_eq!(
        publish(&mut fs.clone(), &next),
        Err(PublishError::Refused(Error::Rejected))
    );
    assert_eq!(fs.get(ROOT).unwrap(), old);
}

/// Settle step 1 failing is 15; a lost key after a successful step 1 is 12 and a rejected
/// wrapped root 16, never 15. Neither writes.
#[test]
fn key_and_sync_failures_keep_their_status() {
    for a in accounts() {
        let bytes = sealed(&a);
        for (fail_op, key, want) in [
            (Some(0u64), None, Error::Indeterminate),
            (Some(1), None, Error::Indeterminate),
            (None, Some(KeyError::Missing), Error::KeyMissing),
            (None, Some(KeyError::Rejected), Error::KeyRecovery),
            (None, Some(KeyError::Unavailable), Error::Unavailable),
        ] {
            let fs = FaultFs::new(5);
            fs.put(ROOT, &bytes);
            let keys = Keys::created();
            keys.fail(key);
            if let Some(at) = fail_op {
                fs.fail_at(fs.calls() + at, FsError::Io, Effect::None);
            }
            let mut ambiguous = true;
            let r = settle(
                &mut fs.clone(),
                &mut ambiguous,
                &NS,
                a.profile,
                &mut keys.clone(),
            );
            assert_eq!(r.err(), Some(want));
            // Step 1 clears `ambiguous` only once both syncs succeed.
            assert_eq!(ambiguous, fail_op.is_some());
            assert!(fs
                .trace()
                .iter()
                .all(|c| !c.op.mutates() || c.op == Op::Sync || c.op == Op::SyncDir));
            assert_eq!(fs.get(ROOT).unwrap(), bytes);
        }
        // Without ambiguity step 1 is skipped: no sync at all.
        let fs = FaultFs::new(6);
        fs.put(ROOT, &bytes);
        let r = settle(
            &mut fs.clone(),
            &mut false,
            &NS,
            a.profile,
            &mut Keys::created(),
        );
        assert!(same(&r.unwrap().account, &a));
        assert!(fs.trace().iter().all(|c| !c.op.mutates()));
        // Unbound oversized files are structural refusals.
        for (head, want) in [
            (&b"SRV2ENC\0\x00\x02"[..], Error::Rejected),
            (b"SRV2ENC\0\x00\x03", Error::Rejected),
        ] {
            let fs = FaultFs::new(8);
            let mut big = head.to_vec();
            big.resize(seal::MAX_ROOT + 1, 0);
            fs.put(ROOT, &big);
            assert_eq!(read(&fs, &NS, Profile::Reference).err(), Some(want));
        }
        // A missing root is integrity (8), an operational read failure 7.
        let fs = FaultFs::new(7);
        assert_eq!(
            settle(
                &mut fs.clone(),
                &mut false,
                &NS,
                a.profile,
                &mut Keys::created()
            )
            .err(),
            Some(Error::Rejected)
        );
        fs.put(ROOT, &bytes);
        fs.fail_at(fs.calls(), FsError::Io, Effect::None);
        assert_eq!(
            settle(
                &mut fs.clone(),
                &mut false,
                &NS,
                a.profile,
                &mut Keys::created()
            )
            .err(),
            Some(Error::Unavailable)
        );
    }
}

#[test]
fn subkeys_are_distinct_and_view_bound() {
    let k = Subkeys {
        root: &R,
        incarnation: INC,
        namespace: NS,
    };
    let mut all = vec![k.root_key().unwrap()];
    for view in 0..=2 {
        for kind in log::Kind::ALL {
            all.push(k.log(kind, view).unwrap());
        }
        all.push(k.idx(trie::Kind::X, view).unwrap());
        all.push(k.idx(trie::Kind::Y, view).unwrap());
        all.push(k.pending(view).unwrap());
        all.push(k.fp(view).unwrap());
    }
    let distinct: std::collections::BTreeSet<[u8; 32]> = all.iter().map(|k| **k).collect();
    assert_eq!(distinct.len(), 1 + 3 * 8);
    assert_eq!(k.pending(3).err(), Some(Error::Rejected));
    assert_eq!(k.log(log::Kind::History, 3).err(), Some(Error::Rejected));
    let other = Subkeys {
        incarnation: [2; 32],
        ..k
    };
    assert_ne!(*other.root_key().unwrap(), *k.root_key().unwrap());
}

/// L5-ASTRA-01: a recognizable future root is 18 on either side of the current size cap, through
/// the byte entry point and the file system entry point alike; an oversized supported root is 8.
#[test]
fn future_roots_are_recognized_at_any_size() {
    for a in accounts() {
        let mut v5 = sealed(&a);
        v5[8..10].copy_from_slice(&5u16.to_be_bytes());
        let mut big_v5 = v5.clone();
        big_v5.resize(seal::MAX_ROOT + 1, 0);
        let mut big_supported = sealed(&a);
        big_supported.resize(seal::MAX_ROOT + 1, 0);
        for (bytes, want) in [
            (&v5, Error::FormatResetRequired),
            (&big_v5, Error::FormatResetRequired),
            (&big_supported, Error::Rejected),
        ] {
            assert_eq!(recognize(bytes, &NS, a.profile).err(), Some(want));
            let fs = FaultFs::new(13);
            fs.put(ROOT, bytes);
            assert_eq!(read(&fs, &NS, a.profile).err(), Some(want));
            let r = settle(
                &mut fs.clone(),
                &mut true,
                &NS,
                a.profile,
                &mut Keys::created(),
            );
            assert_eq!(r.err(), Some(want), "{} bytes", bytes.len());
            assert_eq!(fs.get(ROOT).unwrap(), *bytes);
        }
        // A file shorter than the header decision is integrity.
        let fs = FaultFs::new(14);
        fs.put(ROOT, b"SRV2ENC");
        assert_eq!(read(&fs, &NS, a.profile).err(), Some(Error::Rejected));
    }
}

/// L5-ASTRA-02: Create unwraps through the provider before publication, so an open-only key
/// failure leaves no root: Create fails before anything is durable as an account.
#[test]
fn create_unwraps_before_publishing() {
    for a in accounts() {
        let fs = FaultFs::new(15);
        lock_files(&fs);
        let keys = Keys::default();
        keys.fail(Some(KeyError::Unavailable)); // create and seal succeed; open fails
        let r = create(
            &mut fs.clone(),
            &mut keys.clone(),
            &mut Seq::default(),
            &NS,
            &a,
        );
        assert_eq!(r.err(), Some(Error::Unavailable));
        assert!(fs.get(ROOT).is_none() && fs.get(NEXT).is_none());
        assert_eq!(fs.get(GUARD).unwrap(), guard(&NS));
        // Directory sync is the last call of a successful Create.
        let fs = FaultFs::new(16);
        lock_files(&fs);
        create(
            &mut fs.clone(),
            &mut Keys::default(),
            &mut Seq::default(),
            &NS,
            &a,
        )
        .unwrap();
        assert_eq!(fs.trace().last().unwrap().op, Op::SyncDir);
    }
}
