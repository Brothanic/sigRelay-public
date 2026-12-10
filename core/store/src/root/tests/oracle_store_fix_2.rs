//! STORE-FIX-2 regressions for the L5 oracle ([`memory::MemoryAccount`]) and Create: exclusive
//! ownership around a paused callback (DR-14), the accumulator tag through an unwinding
//! publication (DR-15), unsafe lock entries before Create (DR-16), the preprovisioned private
//! `state.lock` and paired reboot cuts around a refusing Open (SOL-03), and independent Opens
//! during count reconciliation (SOL-06).
//!
//! The full DR-03 paired-reboot qualification through the guarded lifecycle Open stays with
//! L6/L8; these tests cover only what the L5 oracle guarantees.
use super::account::{install, raise, stored, Handle};
use super::*;
use crate::account::{Changes, Counts, Decision, Store, TxError, ViewUpdate};
use crate::fs::model::Crash;
use crate::fs::{EntryKind, Fs};
use memory::MemoryAccount;

const ONE: Counts = Counts {
    q_repeats: 1,
    j_repeats: 0,
    j_unrecorded: 0,
};

/// Live names and bytes, the names and bytes a [`Crash::Drop`] cut keeps, and every listed
/// entry (planted foreign entries included). Taken on forks, so it adds no traced call.
#[derive(Debug, PartialEq)]
struct Image {
    live: Vec<(String, Vec<u8>)>,
    durable: Vec<(String, Vec<u8>)>,
    entries: Vec<(String, EntryKind)>,
}
fn files(fs: &FaultFs) -> Vec<(String, Vec<u8>)> {
    fs.names()
        .into_iter()
        .map(|n| {
            let bytes = fs.get(&n).unwrap_or_default();
            (n, bytes)
        })
        .collect()
}
fn image(fs: &FaultFs) -> Image {
    let cut = fs.fork();
    cut.reboot(Crash::Drop);
    let mut entries: Vec<(String, EntryKind)> = fs
        .fork()
        .list()
        .unwrap()
        .into_iter()
        .map(|e| (e.name, e.kind))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Image {
        live: files(fs),
        durable: files(&cut),
        entries,
    }
}

/// The two bound incompatible roots of `a`: a supported outer envelope over an authenticated S
/// whose receive frame is version 2, and a bound future (v5) outer header. Both are 18.
fn incompatible(a: &Account) -> [Vec<u8>; 2] {
    let unsupported_s = super::forge_s(a, |s| {
        let n = s.len();
        s[n - 5] = 2;
    });
    let mut future = sealed(a);
    future[8..10].copy_from_slice(&5u16.to_be_bytes());
    [unsupported_s, future]
}

/// An independent Open of `fs` with its result dropped at once.
fn independent(fs: &FaultFs, keys: &Keys, namespace: [u8; 32], profile: Profile) -> Option<Error> {
    MemoryAccount::open(fs.clone(), keys.clone(), Seq(300), namespace, profile)
        .map(|_| ())
        .err()
}

/// DR-14: the first owner is paused inside its revision-zero transact callback on another
/// thread. An independent Open of the same directory is refused (7) during the pause and again
/// after only one sibling handle has dropped. After the last handle drops, a reopen sees the
/// committed floor, and revision zero is a stale CAS.
#[test]
fn a_paused_owner_and_its_siblings_keep_exclusive_ownership() {
    use std::sync::mpsc::channel;
    for a in accounts() {
        let (fs, keys, views) = install(&a);
        let profile = a.profile;
        let (entered_tx, entered) = channel();
        let (release, release_rx) = channel::<()>();
        let owner = views[0].clone();
        let paused = std::thread::spawn(move || {
            owner.transact(Some(0), move |s, _| {
                entered_tx.send(s.revision).unwrap();
                release_rx.recv().unwrap();
                let mut core = s.core;
                core.floor += 1;
                Ok(Decision::Commit(
                    ViewUpdate::new(core, s.cursor, Changes::default()),
                    (),
                    Counts::default(),
                ))
            })
        });
        assert_eq!(entered.recv().unwrap(), 0);
        let before = image(&fs);
        assert_eq!(
            independent(&fs, &keys, NS, profile),
            Some(Error::Unavailable)
        );
        assert_eq!(image(&fs), before);
        release.send(()).unwrap();
        let (committed, (), settled) = paused.join().unwrap().unwrap();
        assert_eq!((committed.unwrap().revision, settled), (1, true));
        // Drop only one handle; a sibling (a clone of the owner's view, and for a network
        // account also the other view) still holds ownership.
        let mut handles: Vec<Handle> = views;
        let sibling = handles[0].clone();
        handles.push(sibling);
        drop(handles.remove(0));
        assert_eq!(
            independent(&fs, &keys, NS, profile),
            Some(Error::Unavailable)
        );
        drop(handles);
        let reopened =
            MemoryAccount::open(fs.clone(), keys.clone(), Seq(200), NS, profile).unwrap();
        let state = reopened[0].load().unwrap();
        assert_eq!((state.revision, state.core.floor), (1, 1));
        assert_eq!(
            reopened[0].transact(Some(0), raise(Some(0))).err(),
            Some(TxError::Refused(Error::Stale))
        );
        assert_eq!(fs.durable(ROOT), fs.get(ROOT));
        let durable = stored(&fs, profile);
        assert_eq!(durable.views[0].state.core.floor, 1);
    }
}

/// A [`FaultFs`] whose publication unwinds right after the next successful call of an armed
/// kind: the call has taken full effect when the panic starts.
#[derive(Clone)]
struct UnwindFs {
    fs: FaultFs,
    armed: Arc<Mutex<Option<Op>>>,
}
impl UnwindFs {
    fn new(fs: FaultFs) -> Self {
        Self {
            fs,
            armed: Arc::default(),
        }
    }
    fn arm(&self, op: Op) {
        *self.armed.lock().unwrap() = Some(op);
    }
    fn after(&self, op: Op, r: Result<(), FsError>) -> Result<(), FsError> {
        if r.is_ok() {
            let mut armed = self.armed.lock().unwrap();
            if *armed == Some(op) {
                *armed = None;
                drop(armed);
                panic!("publication unwinds after an effective {op:?}");
            }
        }
        r
    }
}
impl Fs for UnwindFs {
    type Lock = crate::fs::model::Held;
    fn lock(&self, name: &str) -> Result<Self::Lock, FsError> {
        self.fs.lock(name)
    }
    fn list(&self) -> Result<Vec<crate::fs::Entry>, FsError> {
        self.fs.list()
    }
    fn size(&self, name: &str) -> Result<u64, FsError> {
        self.fs.size(name)
    }
    fn read_at(&self, name: &str, offset: u64, buf: &mut [u8]) -> Result<(), FsError> {
        self.fs.read_at(name, offset, buf)
    }
    fn create(&mut self, name: &str, data: &[u8]) -> Result<(), FsError> {
        let r = self.fs.create(name, data);
        self.after(Op::Create, r)
    }
    fn append(&mut self, name: &str, offset: u64, data: &[u8]) -> Result<(), FsError> {
        let r = self.fs.append(name, offset, data);
        self.after(Op::Append, r)
    }
    fn truncate(&mut self, name: &str, len: u64) -> Result<(), FsError> {
        let r = self.fs.truncate(name, len);
        self.after(Op::Truncate, r)
    }
    fn sync(&mut self, name: &str) -> Result<(), FsError> {
        let r = self.fs.sync(name);
        self.after(Op::Sync, r)
    }
    fn sync_dir(&mut self) -> Result<(), FsError> {
        let r = self.fs.sync_dir();
        self.after(Op::SyncDir, r)
    }
    fn rename(&mut self, from: &str, to: &str) -> Result<(), FsError> {
        let r = self.fs.rename(from, to);
        self.after(Op::Rename, r)
    }
    fn remove(&mut self, name: &str) -> Result<(), FsError> {
        let r = self.fs.remove(name);
        self.after(Op::Remove, r)
    }
}

/// DR-15: one Observe is accumulated, then the commit's publication unwinds after an effective
/// `root.next` sync (control: the candidate never replaces the root), after an effective rename
/// (either root can be selected), and after the effective final directory sync (only the
/// candidate can be selected). The poisoned coordinator recovers with both flags set and the
/// accumulator alive; settle selects the root, and the next commit's durable counter includes
/// the observation exactly once.
#[test]
fn an_unwinding_publication_folds_observe_counts_once() {
    // (call after which publication unwinds, whether the candidate root is selected)
    let cases = [
        (Op::Sync, false),
        (Op::Rename, true),
        (Op::Rename, false),
        (Op::SyncDir, true),
    ];
    for a in accounts() {
        for (op, candidate) in cases {
            let fs = FaultFs::new(21);
            fs.put("state.lock", b"");
            fs.put(ROOT, &sealed(&a));
            let unwind = UnwindFs::new(fs.clone());
            let views =
                MemoryAccount::open(unwind.clone(), Keys::created(), Seq(100), NS, a.profile)
                    .unwrap();
            let i = views.len() - 1;
            let v = &views[i];
            v.barrier().unwrap();
            v.transact(None, |_, _| Ok(Decision::Observe((), ONE)))
                .unwrap();
            let old = fs.get(ROOT).unwrap();
            unwind.arm(op);
            let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                v.transact(None, raise(None))
            }));
            assert!(unwound.is_err(), "{op:?}");
            match op {
                Op::Sync => {
                    assert_eq!(fs.get(ROOT).unwrap(), old);
                    assert!(fs.get(NEXT).is_some());
                }
                Op::Rename => {
                    assert_ne!(fs.get(ROOT).unwrap(), old);
                    assert_eq!(fs.durable(ROOT).unwrap(), old);
                }
                _ => {
                    assert_ne!(fs.get(ROOT).unwrap(), old);
                    assert_eq!(fs.durable(ROOT), fs.get(ROOT));
                }
            }
            // Poison recovery: both flags set, the accumulator is still there.
            assert!(!v.settled().unwrap());
            assert_eq!(v.counts().unwrap(), ONE);
            if !candidate {
                // Select the durable predecessor in this process; a reboot would release the
                // live lease and discard the accumulator under test (SOL-06).
                let predecessor = fs.durable(ROOT).unwrap();
                assert_eq!(predecessor, old);
                fs.put(ROOT, &predecessor);
            }
            v.barrier().unwrap();
            assert!(v.settled().unwrap());
            assert!(fs.get(NEXT).is_none());
            let selected = stored(&fs, a.profile).views[i].state.clone();
            let want = if candidate { (1, 1) } else { (0, 0) };
            assert_eq!(
                (selected.revision, selected.counters.q_repeats),
                want,
                "{op:?} candidate {candidate}"
            );
            assert_eq!(v.counts().unwrap().q_repeats, u64::from(!candidate));
            v.transact(None, raise(None)).unwrap();
            let after = stored(&fs, a.profile).views[i].state.clone();
            assert_eq!(
                (after.revision, after.counters.q_repeats),
                (want.0 + 1, 1),
                "{op:?} candidate {candidate}"
            );
            assert_eq!(v.counts().unwrap(), Counts::default());
            assert_eq!(fs.durable(ROOT), fs.get(ROOT));
        }
    }
}

/// DR-16: an entry that is not a private regular file named `state.lock`, then
/// `lifecycle.lock`, makes Create refuse after its listing, before the guard, any nonce draw or
/// key creation. Root, guard, key state and the whole directory, live and durable, are
/// unchanged.
#[test]
fn create_refuses_an_unsafe_lock_entry_before_any_effect() {
    for a in accounts() {
        for unsafe_lock in ["state.lock", "lifecycle.lock"] {
            let fs = FaultFs::new(31);
            super::lock_files(&fs);
            fs.plant_other(unsafe_lock);
            let before = image(&fs);
            let keys = Keys::default();
            let mut random = Seq(5);
            let r = create(&mut fs.clone(), &mut keys.clone(), &mut random, &NS, &a);
            assert_eq!(r.err(), Some(Error::Rejected), "{unsafe_lock}");
            let ops: Vec<Op> = fs.trace().iter().map(|c| c.op).collect();
            assert_eq!(ops, vec![Op::List], "{unsafe_lock}");
            assert_eq!(random.0, 5, "no nonce draw");
            {
                let k = keys.0.lock().unwrap();
                assert_eq!((k.lifecycle, k.created), (0, false));
            }
            assert!(fs.get(ROOT).is_none() && fs.get(NEXT).is_none());
            assert!(fs.get(GUARD).is_none() && fs.durable(GUARD).is_none());
            assert_eq!(image(&fs), before);
            assert!(image(&fs)
                .entries
                .contains(&(unsafe_lock.to_string(), EntryKind::Other)));
        }
    }
}

/// SOL-03: under an existing root with an authenticated unsupported S (and, alike, a bound
/// future outer header), a missing and then an unsafe `state.lock` make Open refuse
/// structurally (8) at the lock probe: no lock call, no root read, and the live and durable
/// names, root bytes and key state are unchanged.
#[test]
fn open_refuses_a_missing_or_unsafe_lock_before_locking() {
    for a in accounts() {
        for bytes in incompatible(&a) {
            for unsafe_lock in [false, true] {
                let fs = FaultFs::new(41);
                fs.put(ROOT, &bytes);
                if unsafe_lock {
                    fs.plant_other("state.lock");
                }
                let before = image(&fs);
                let keys = Keys::created();
                let r = MemoryAccount::open(fs.clone(), keys.clone(), Seq(0), NS, a.profile);
                assert_eq!(r.err(), Some(Error::Rejected), "unsafe {unsafe_lock}");
                let ops: Vec<(Op, String)> =
                    fs.trace().into_iter().map(|c| (c.op, c.name)).collect();
                assert_eq!(ops, vec![(Op::Size, "state.lock".to_string())]);
                assert_eq!(image(&fs), before);
                assert_eq!(fs.get(ROOT).unwrap(), bytes);
                assert!(fs.get("state.lock").is_none());
                let k = keys.0.lock().unwrap();
                assert_eq!((k.lifecycle, k.created), (0, true));
            }
        }
    }
}

/// SF2-ASTRA-01: over a valid account with a private, unheld `state.lock`, StorageFull at the last
/// of the `expected` calls of Open is an operational failure (7), not 13. Those calls are all Open
/// made: no root read and no sync. Nothing changed, no key was used, and Open then succeeds.
fn a_full_disk_at_the_lock(expected: &[Op]) {
    for a in accounts() {
        let fs = FaultFs::new(61);
        fs.put("state.lock", b"");
        fs.put(ROOT, &sealed(&a));
        let keys = Keys::created();
        let before = image(&fs);
        let start = fs.calls();
        let last = start + expected.len() as u64 - 1;
        fs.fail_at(last, FsError::StorageFull, Effect::None);
        let r = MemoryAccount::open(fs.clone(), keys.clone(), Seq(0), NS, a.profile);
        assert_eq!(r.err(), Some(Error::Unavailable));
        let trace = fs.trace();
        let calls = trace.iter().filter(|c| c.index >= start);
        assert!(calls.clone().all(|c| c.name == "state.lock"));
        assert_eq!(calls.map(|c| c.op).collect::<Vec<_>>(), expected);
        assert_eq!(image(&fs), before);
        assert_eq!(keys.0.lock().unwrap().lifecycle, 0);
        fs.clear_plan();
        assert_eq!(independent(&fs, &keys, NS, a.profile), None);
    }
}

/// SF2-ASTRA-01, at the size probe.
#[test]
fn a_full_disk_at_the_lock_probe_is_unavailable() {
    a_full_disk_at_the_lock(&[Op::Size]);
}

/// SF2-ASTRA-01, at the lock acquisition.
#[test]
fn a_full_disk_at_the_lock_acquisition_is_unavailable() {
    a_full_disk_at_the_lock(&[Op::Size, Op::Lock]);
}

/// SOL-03 (L5 part of DR-03): with a durable private `state.lock` and durable supported A, an
/// incompatible B (supported outer over unsupported S, or a bound future outer) replaces A by
/// an unconfirmed rename. On one fork Open refuses with 18 using only size, read and one lock
/// call (no sync, directory sync, rename or unlink), keeps A as the durable selection and
/// releases the lock, which is reacquired at once. Identical drop-unsynced and keep-all reboot
/// cuts on that fork and an untouched fork give identical directories, A after the drop and
/// B after the keep, and a later Open classifies both forks alike.
#[test]
fn a_refusing_open_leaves_reboot_outcomes_unchanged() {
    for a in accounts() {
        let supported = sealed(&a);
        for b in incompatible(&a) {
            let base = FaultFs::new(51);
            base.put("state.lock", b"");
            base.put(ROOT, &supported);
            let mut writer = base.clone();
            writer.create(NEXT, &b).unwrap();
            writer.sync(NEXT).unwrap();
            writer.rename(NEXT, ROOT).unwrap();
            assert_eq!(base.get(ROOT).unwrap(), b);
            assert_eq!(base.durable(ROOT).unwrap(), supported);
            let opened = base.fork();
            let untouched = base.fork();
            let keys = Keys::created();
            let from = opened.calls() as usize;
            let r = MemoryAccount::open(opened.clone(), keys.clone(), Seq(0), NS, a.profile);
            assert_eq!(r.err(), Some(Error::FormatResetRequired));
            let ops: Vec<Op> = opened.trace()[from..].iter().map(|c| c.op).collect();
            assert!(
                ops.iter()
                    .all(|op| matches!(op, Op::Size | Op::Read | Op::Lock)),
                "{ops:?}"
            );
            assert_eq!(ops.iter().filter(|op| **op == Op::Lock).count(), 1);
            assert_eq!(opened.durable(ROOT).unwrap(), supported);
            assert_eq!(keys.0.lock().unwrap().lifecycle, 0);
            // The refusing Open released its temporary guard on the existing lock file.
            drop(opened.lock("state.lock").unwrap());
            assert_eq!(image(&opened), image(&untouched));
            for crash in [Crash::Drop, Crash::Keep] {
                let (x, y) = (opened.fork(), untouched.fork());
                x.reboot(crash);
                y.reboot(crash);
                assert_eq!(image(&x), image(&y), "{crash:?}");
                let selected = if crash == Crash::Drop { &supported } else { &b };
                assert_eq!(x.get(ROOT).as_ref(), Some(selected), "{crash:?}");
                assert_eq!(x.get("state.lock"), Some(Vec::new()));
                let want = (crash == Crash::Keep).then_some(Error::FormatResetRequired);
                assert_eq!(independent(&x, &keys, NS, a.profile), want, "{crash:?}");
                assert_eq!(independent(&y, &keys, NS, a.profile), want, "{crash:?}");
            }
        }
    }
}

/// SOL-06: with one Observe accumulated and the commit's publication uncertain, independent
/// Opens (same and wrong namespace) are refused (7) before and after settle while the original
/// owner is live, whether settle selects the predecessor or the candidate; the refusals leave
/// the owner's flags and accumulator intact. The retry folds the observation exactly once, and
/// after the final release a reopen succeeds on the committed root.
#[test]
fn independent_opens_are_refused_throughout_reconciliation() {
    for a in accounts() {
        for candidate in [true, false] {
            let (fs, keys, views) = install(&a);
            let i = views.len() - 1;
            let v = &views[i];
            v.barrier().unwrap();
            v.transact(None, |_, _| Ok(Decision::Observe((), ONE)))
                .unwrap();
            // load (size, header, body), then create, sync, rename, sync_dir.
            fs.fail_at(fs.calls() + 6, FsError::Io, Effect::None);
            assert_eq!(
                v.transact(None, raise(None)).err(),
                Some(TxError::PublicationUnknown)
            );
            if !candidate {
                let predecessor = fs.durable(ROOT).unwrap();
                fs.put(ROOT, &predecessor);
            }
            for namespace in [NS, [9; 32]] {
                assert_eq!(
                    independent(&fs, &keys, namespace, a.profile),
                    Some(Error::Unavailable)
                );
            }
            assert!(!v.settled().unwrap());
            assert_eq!(v.counts().unwrap(), ONE);
            v.barrier().unwrap();
            for namespace in [NS, [9; 32]] {
                assert_eq!(
                    independent(&fs, &keys, namespace, a.profile),
                    Some(Error::Unavailable)
                );
            }
            assert!(v.settled().unwrap());
            let selected = stored(&fs, a.profile).views[i].state.clone();
            let want = if candidate { (1, 1) } else { (0, 0) };
            assert_eq!((selected.revision, selected.counters.q_repeats), want);
            assert_eq!(v.counts().unwrap().q_repeats, u64::from(!candidate));
            v.transact(None, raise(None)).unwrap();
            let committed = stored(&fs, a.profile).views[i].state.clone();
            assert_eq!(
                (committed.revision, committed.counters.q_repeats),
                (want.0 + 1, 1),
                "candidate {candidate}"
            );
            assert_eq!(fs.durable(ROOT), fs.get(ROOT));
            drop(views);
            let reopened =
                MemoryAccount::open(fs.clone(), keys.clone(), Seq(400), NS, a.profile).unwrap();
            let state = reopened[i].load().unwrap();
            assert_eq!(
                (state.revision, state.core.floor),
                (committed.revision, committed.core.floor)
            );
            reopened[i].barrier().unwrap();
            assert_eq!(reopened[i].counts().unwrap(), Counts::default());
        }
    }
}
