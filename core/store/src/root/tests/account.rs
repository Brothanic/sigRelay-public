//! MemoryAccount (API freeze §7 L5 fixture): both views at one root, the expected-revision CAS,
//! Observe and Commit counts, revision overflow, settle outcomes on the shared flags and, for a
//! network account, Local→Ready exactly once.
use super::*;
use crate::account::{Changes, Counts, Decision, Store, TxError, ViewUpdate};
use memory::MemoryAccount;

pub(super) type Handle = MemoryAccount<FaultFs, Keys, Seq>;

pub(super) fn install(a: &Account) -> (FaultFs, Keys, Vec<Handle>) {
    let fs = FaultFs::new(11);
    fs.put("state.lock", b"");
    fs.put(ROOT, &sealed(a));
    let keys = Keys::created();
    let views = MemoryAccount::open(fs.clone(), keys.clone(), Seq(100), NS, a.profile).unwrap();
    (fs, keys, views)
}

#[test]
fn independent_open_waits_for_exclusive_ownership_to_end() {
    let a = reference();
    let (fs, keys, views) = install(&a);
    let open = || MemoryAccount::open(fs.clone(), keys.clone(), Seq(100), NS, a.profile);
    assert_eq!(open().err(), Some(Error::Unavailable));
    views[0].transact(Some(0), raise(Some(0))).unwrap();
    let remaining = views[0].clone();
    drop(views);
    assert_eq!(open().err(), Some(Error::Unavailable));
    drop(remaining);
    let reopened = open().unwrap();
    let state = reopened[0].load().unwrap();
    assert_eq!((state.revision, state.core.floor), (1, 1));
    assert_eq!(
        reopened[0].transact(Some(0), raise(Some(0))).err(),
        Some(TxError::Refused(Error::Stale))
    );
}

#[test]
fn open_of_an_unprovisioned_directory_creates_no_lock() {
    let fs = FaultFs::new(11);
    let r = MemoryAccount::open(fs.clone(), Keys::created(), Seq(0), NS, Profile::Reference);
    assert_eq!(r.err(), Some(Error::Rejected));
    assert!(fs.names().is_empty());
    assert!(fs.trace().iter().all(|c| !c.op.mutates()));
}

/// A commit that raises the floor by one: no component change.
pub(super) fn raise(
    expected: Option<u64>,
) -> impl FnOnce(&crate::account::State, &dyn crate::account::Lookup) -> Result<Decision<u64>, Error>
{
    move |s, l| {
        assert_eq!(l.history_len(), 0);
        assert!(expected.is_none_or(|e| e == s.revision));
        let mut core = s.core;
        core.floor += 1;
        Ok(Decision::Commit(
            ViewUpdate::new(core, s.cursor, Changes::default()),
            s.revision,
            Counts::default(),
        ))
    }
}
fn creates(fs: &FaultFs, from: u64) -> usize {
    fs.trace()[from as usize..]
        .iter()
        .filter(|c| c.op == Op::Create)
        .count()
}
pub(super) fn stored(fs: &FaultFs, profile: Profile) -> Account {
    opened(&fs.get(ROOT).unwrap(), profile).unwrap()
}

#[test]
fn views_share_one_root_and_the_expected_revision_is_a_cas() {
    for a in accounts() {
        let (fs, _, views) = install(&a);
        let first = &views[0];
        assert!(!first.settled().unwrap());
        // The first transact settles (steps 1-2), then commits once.
        let (c, t, settled) = first.transact(Some(0), raise(Some(0))).unwrap();
        let c = c.unwrap();
        assert_eq!(
            (c.revision, c.history_index, c.history_total, t, settled),
            (1, None, 0, 0, true)
        );
        // A stale expectation is refused without any write and sets no flag.
        let calls = fs.calls();
        let r = first.transact(Some(0), |_, _| -> Result<Decision<()>, Error> {
            panic!("callback ran")
        });
        assert_eq!(r.err(), Some(TxError::Refused(Error::Stale)));
        assert_eq!(creates(&fs, calls), 0);
        assert!(first.settled().unwrap());
        // Every view reads the same root: the other view still has revision 0 and, for a
        // network account, the bundle revision counts the commit.
        let s = stored(&fs, a.profile);
        assert_eq!(s.views[0].state.revision, 1);
        assert_eq!(s.views[0].state.core.floor, 1);
        for v in &views[1..] {
            let ((state, len), settled) = v.read(|s, l| Ok((*s, l.pending_len()))).unwrap();
            assert_eq!((state.revision, len, settled), (0, 0, true));
            v.transact(Some(0), raise(Some(0))).unwrap();
        }
        let s = stored(&fs, a.profile);
        assert_eq!(
            s.bundle_revision,
            if a.profile == Profile::Network { 2 } else { 0 }
        );
        assert_eq!(first.load().unwrap().revision, 1);
    }
}

#[test]
fn observe_accumulates_and_commit_folds_counts_into_s() {
    let a = reference();
    let (fs, _, views) = install(&a);
    let v = &views[0];
    let one = Counts {
        q_repeats: 1,
        ..Counts::default()
    };
    let calls = fs.calls();
    for _ in 0..2 {
        let (c, (), _) = v
            .transact(None, |_, _| Ok(Decision::Observe((), one)))
            .unwrap();
        assert!(c.is_none());
    }
    assert_eq!(v.counts().unwrap().q_repeats, 2);
    assert_eq!(creates(&fs, calls), 0, "Observe never writes");
    let j = Counts {
        j_unrecorded: 1,
        ..Counts::default()
    };
    v.transact(None, move |s, l| {
        let mut d = raise(None)(s, l)?;
        if let Decision::Commit(_, _, c) = &mut d {
            *c = j;
        }
        Ok(d)
    })
    .unwrap();
    let c = stored(&fs, a.profile).views[0].state.counters;
    assert_eq!((c.q_repeats, c.j_unrecorded), (2, 1));
    assert_eq!(v.counts().unwrap(), Counts::default());
    // Counts other than all-zero or exactly one 1 are refused.
    for bad in [
        Counts {
            q_repeats: 2,
            ..Counts::default()
        },
        Counts {
            q_repeats: 1,
            j_repeats: 1,
            j_unrecorded: 0,
        },
    ] {
        let r = v.transact(None, move |_, _| Ok(Decision::Observe((), bad)));
        assert_eq!(r.err(), Some(TxError::Refused(Error::Rejected)));
    }
}

#[test]
fn invalid_successors_and_component_changes_are_refused_before_writing() {
    let a = reference();
    let (fs, _, views) = install(&a);
    let v = &views[0];
    v.barrier().unwrap();
    let calls = fs.calls();
    type Mutation = Box<dyn Fn(&mut ViewUpdate)>;
    let cases: Vec<Mutation> = vec![
        Box::new(|u| u.core.direction = 0x8301),
        Box::new(|u| u.core.context = [9; 32]),
        Box::new(|u| {
            u.core.processed = sigrelay_protocol::messaging::Position { seq: 1, ordinal: 2 }
        }),
        Box::new(|u| u.cursor = sigrelay_protocol::messaging::Position { seq: 1, ordinal: 1 }),
        Box::new(|u| {
            u.changes.history = Some(crate::History {
                payload_id: [1; 32],
                schema: 0x8000,
                text: Zeroizing::new(b"x".to_vec()),
            })
        }),
    ];
    for f in cases {
        let r = v.transact(None, |s, _| {
            let mut u = ViewUpdate::new(s.core, s.cursor, Changes::default());
            f(&mut u);
            Ok(Decision::Commit(u, (), Counts::default()))
        });
        assert_eq!(r.err(), Some(TxError::Refused(Error::Rejected)));
    }
    // A callback error is refused with its cause.
    let r = v.transact(None, |_, _| -> Result<Decision<()>, Error> {
        Err(Error::Unavailable)
    });
    assert_eq!(r.err(), Some(TxError::Refused(Error::Unavailable)));
    assert_eq!(creates(&fs, calls), 0);
    assert!(v.settled().unwrap());
}

#[test]
fn revision_overflow_is_refused() {
    for a in accounts() {
        let mut m = sealed_account(&a);
        m.views[0].state.revision = u64::MAX;
        m.bundle_revision = if a.profile == Profile::Network {
            u64::MAX
        } else {
            0
        };
        let (fs, _, views) = install(&m);
        let r = views[0].transact(None, raise(None));
        assert_eq!(r.err(), Some(TxError::Refused(Error::Rejected)));
        assert_eq!(stored(&fs, a.profile).views[0].state.revision, u64::MAX);
        // A bundle sum that overflows never seals.
        if a.profile == Profile::Network {
            m.views[1].state.revision = 1;
            assert_eq!(m.validate().err(), Some(Error::Rejected));
        }
    }
}

/// Settle outcomes on the shared flags: 15 while step 1 fails, then 12/16 after a successful
/// step 1, never 15; an uncertain publication is PublicationUnknown and leaves both flags set
/// until settle; a refused publication keeps the old root and requires settle.
#[test]
fn settle_and_publication_outcomes_on_the_shared_flags() {
    for a in accounts() {
        let (fs, keys, views) = install(&a);
        let v = &views[0];
        fs.fail_at(fs.calls(), FsError::Io, Effect::None);
        assert_eq!(v.barrier().err(), Some(Error::Indeterminate));
        fs.fail_at(fs.calls() + 1, FsError::Io, Effect::None); // the directory sync this time
        assert_eq!(
            v.transact(None, raise(None)).err(),
            Some(TxError::Barrier(Error::Indeterminate))
        );
        assert!(!v.settled().unwrap());
        keys.fail(Some(KeyError::Missing));
        assert_eq!(v.barrier().err(), Some(Error::KeyMissing));
        keys.fail(Some(KeyError::Rejected));
        assert_eq!(v.barrier().err(), Some(Error::KeyRecovery));
        assert_eq!(
            views.last().unwrap().barrier().err(),
            Some(Error::KeyRecovery)
        );
        keys.fail(None);
        v.barrier().unwrap();
        assert!(views.iter().all(|v| v.settled().unwrap()));
        // The directory sync after the rename fails: unknown, both flags set, new root kept.
        let calls = fs.calls();
        // load (size, header, body), then create, sync, rename, sync_dir.
        fs.fail_at(calls + 6, FsError::Io, Effect::None);
        assert_eq!(
            v.transact(None, raise(None)).err(),
            Some(TxError::PublicationUnknown)
        );
        assert!(!views.last().unwrap().settled().unwrap());
        v.barrier().unwrap();
        assert_eq!(stored(&fs, a.profile).views[0].state.revision, 1);
        // The create of root.next fails: refused, old root, settle required, then cleaned.
        let calls = fs.calls();
        fs.fail_at(calls + 3, FsError::Io, Effect::Torn);
        assert_eq!(
            v.transact(None, raise(None)).err(),
            Some(TxError::Refused(Error::Unavailable))
        );
        assert!(!v.settled().unwrap());
        assert_eq!(stored(&fs, a.profile).views[0].state.revision, 1);
        let (c, _, settled) = v.transact(None, raise(None)).unwrap();
        assert_eq!((c.unwrap().revision, settled), (2, true));
        assert!(fs.get(NEXT).is_none());
    }
}

/// Format refusals at Open keep bytes and alias: no write, no key lifecycle call (§7 L5 row).
#[test]
fn format_refusals_leave_bytes_and_alias_unchanged() {
    for a in accounts() {
        let good = sealed(&a);
        let mut legacy = good.clone();
        legacy[8..10].copy_from_slice(&1u16.to_be_bytes());
        let mut network_legacy = good.clone();
        network_legacy[8..10].copy_from_slice(&2u16.to_be_bytes());
        let unsupported_frame = super::forge_s(&a, |s| {
            let n = s.len();
            s[n - 5] = 2;
        });
        let mut message_v1 = b"SRV2MSG\0\x00\x01".to_vec();
        message_v1.extend(&good[10..]);
        for (bytes, cause) in [
            (legacy, Error::Rejected),
            (network_legacy, Error::Rejected),
            (unsupported_frame, Error::FormatResetRequired),
            (message_v1, Error::Rejected),
        ] {
            let fs = FaultFs::new(12);
            fs.put("state.lock", b"");
            fs.put(ROOT, &bytes);
            let keys = Keys::created();
            let opened = MemoryAccount::open(fs.clone(), keys.clone(), Seq(0), NS, a.profile);
            assert_eq!(opened.err(), Some(cause));
            assert!(fs
                .trace()
                .iter()
                .all(|c| !c.op.mutates() || c.op == Op::Lock));
            assert_eq!(fs.get(ROOT).unwrap(), bytes);
            assert_eq!(fs.names(), vec![ROOT.to_string(), "state.lock".to_string()]);
            assert_eq!(keys.0.lock().unwrap().lifecycle, 0);
            assert!(keys.0.lock().unwrap().created);
        }
    }
}

#[cfg(feature = "proto-network")]
#[test]
fn peer_setup_goes_local_to_ready_exactly_once() {
    use crate::account::NetworkRoot;
    use crate::network_authority::Phase;
    let a = network();
    let (fs, _, views) = install(&a);
    let key_id = authority().outgoing.key_id;
    let public = [1u8; 1216];
    // A view commit first makes a peer setup against revision 0 stale.
    views[1].transact(None, raise(None)).unwrap();
    assert_eq!(
        views[0].initialize_peer(0, key_id, public).err(),
        Some(Error::Stale)
    );
    assert_eq!(
        views[0].initialize_peer(1, [0x77; 32], public).err(),
        Some(Error::Rejected)
    );
    let state = views[0].network_state().unwrap();
    assert_eq!(
        (state.bundle_revision, state.authority.phase),
        (1, Phase::Local)
    );
    assert_eq!(views[0].initialize_peer(1, key_id, public).unwrap(), 2);
    let s = stored(&fs, Profile::Network);
    assert_eq!(
        (
            s.bundle_revision,
            s.views[0].state.revision,
            s.views[1].state.revision
        ),
        (2, 0, 1)
    );
    // Ready: the identical record returns the current revision without writing; any other
    // key is refused.
    let calls = fs.calls();
    assert_eq!(views[1].initialize_peer(0, key_id, public).unwrap(), 2);
    assert_eq!(creates(&fs, calls), 0);
    let mut other = public;
    other[0] = 2;
    assert_eq!(
        views[0].initialize_peer(2, key_id, other).err(),
        Some(Error::Rejected)
    );
    assert_eq!(
        views[1].network_state().unwrap().authority.phase,
        Phase::Ready
    );
    // A later view commit keeps the sum rule: bundle = 0 + 2 + Ready.
    views[1].transact(None, raise(None)).unwrap();
    assert_eq!(stored(&fs, Profile::Network).bundle_revision, 3);
}

#[cfg(feature = "proto-authority")]
#[test]
fn the_reference_authority_is_read_through_its_codec() {
    use crate::account::ReferenceRoot;
    let (_, _, views) = install(&reference());
    let auth = views[0].reference_authority().unwrap();
    assert_eq!(*auth.encode(), dev_authority());
}

/// L5-ASTRA-03: with a nonzero Observe accumulator, an uncertain commit tags it with the
/// candidate root. If the candidate wins, settle clears it; if the predecessor survives, it is
/// kept. Either way the next commit's durable counters count each Observe exactly once.
#[test]
fn an_uncertain_commit_folds_observe_counts_once() {
    for candidate_wins in [true, false] {
        let (fs, _, views) = install(&reference());
        let v = &views[0];
        v.barrier().unwrap();
        let one = Counts {
            q_repeats: 1,
            ..Counts::default()
        };
        v.transact(None, |_, _| Ok(Decision::Observe((), one)))
            .unwrap();
        // load (size, header, body), then create, sync, rename, sync_dir.
        fs.fail_at(fs.calls() + 6, FsError::Io, Effect::None);
        let r = v.transact(None, raise(None));
        assert_eq!(r.err(), Some(TxError::PublicationUnknown));
        if !candidate_wins {
            // Select the durable predecessor in this process. A reboot would discard
            // both the retained lease and the in-memory observation being tested.
            let predecessor = fs.durable(ROOT).unwrap();
            fs.put(ROOT, &predecessor);
        }
        v.barrier().unwrap();
        let selected = stored(&fs, Profile::Reference).views[0].state.clone();
        let want = if candidate_wins { (1, 1) } else { (0, 0) };
        assert_eq!((selected.revision, selected.counters.q_repeats), want);
        assert_eq!(v.counts().unwrap().q_repeats, u64::from(!candidate_wins));
        v.transact(None, raise(None)).unwrap();
        let after = stored(&fs, Profile::Reference).views[0].state.counters;
        assert_eq!(after.q_repeats, 1, "candidate wins: {candidate_wins}");
        assert_eq!(v.counts().unwrap(), Counts::default());
    }
}

/// L5-ASTRA-04: the staging sweep distinguishes absence from failure and confirms its unlink
/// with a directory sync before settle clears the flag, also when retried after the unlink.
#[test]
fn a_failed_staging_sweep_keeps_settle_required() {
    let (fs, _, views) = install(&reference());
    let other = views[0].clone();
    // settle: sync, sync_dir, (size, header, body), then size(root.next).
    fs.fail_at(fs.calls() + 5, FsError::Io, Effect::None);
    assert_eq!(views[0].barrier().err(), Some(Error::Unavailable));
    assert!(!other.settled().unwrap());
    views[0].barrier().unwrap();
    assert!(other.settled().unwrap());
    // A leftover root.next is unlinked, but the directory sync after it fails.
    let (fs, _, views) = install(&reference());
    let other = views[0].clone();
    fs.put(NEXT, b"stale staging");
    fs.fail_at(fs.calls() + 7, FsError::Io, Effect::None);
    assert_eq!(views[0].barrier().err(), Some(Error::Unavailable));
    assert!(fs.get(NEXT).is_none());
    assert!(!other.settled().unwrap());
    let calls = fs.calls();
    views[0].barrier().unwrap();
    assert!(fs.trace()[calls as usize..]
        .iter()
        .any(|c| c.op == Op::SyncDir));
    assert!(other.settled().unwrap());
}

/// L5-ASTRA-05 (API freeze §6): a same-thread nested call for the same account is Unavailable
/// (Refused(Unavailable) for transact) on every view, the marker clears on return, and a call
/// from another thread still waits for the lock instead of failing.
#[test]
fn same_thread_reentry_is_unavailable_and_contention_waits() {
    for a in accounts() {
        let (_, _, views) = install(&a);
        views[0].barrier().unwrap();
        for v in &views {
            let (nested, _) = views[0]
                .read(|_, _| Ok((v.settled(), v.load().err(), v.barrier().err())))
                .unwrap();
            assert_eq!(
                nested,
                (
                    Err(Error::Unavailable),
                    Some(Error::Unavailable),
                    Some(Error::Unavailable)
                )
            );
            let (_, inner, _) = views[0]
                .transact(None, |_, _| {
                    let r = v.transact(None, raise(None)).err();
                    Ok(Decision::Observe(r, Counts::default()))
                })
                .unwrap();
            assert_eq!(inner, Some(TxError::Refused(Error::Unavailable)));
        }
        assert!(views[0].settled().unwrap());
        let other = views.last().unwrap().clone();
        let (waiter, _) = views[0]
            .read(move |_, _| Ok(std::thread::spawn(move || other.settled())))
            .unwrap();
        assert_eq!(waiter.join().unwrap(), Ok(true));
    }
}

/// L5-ASTRA-06: a callback that unwinds poisons the account; the next entry recovers it with
/// both flags set and clears the poison, so one successful barrier gives a stable settled
/// sample on every handle.
#[test]
fn recovery_clears_mutex_poison() {
    let (_, _, views) = install(&reference());
    let v = &views[0];
    v.barrier().unwrap();
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        v.read(|_, _| -> Result<(), Error> { panic!("callback unwinds") })
    }));
    assert!(unwound.is_err());
    assert!(!v.settled().unwrap());
    v.barrier().unwrap();
    let other = v.clone();
    for _ in 0..3 {
        assert!(v.settled().unwrap() && other.settled().unwrap());
    }
}
