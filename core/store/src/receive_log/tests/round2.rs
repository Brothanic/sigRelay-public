//! Round-2 regressions (independent review): an inconsistent index entry is Corrupt, never a
//! miss (L3-ASTRA-01); the per-key cap refuses before the first write, and a failure after
//! the append is recovered by settle (L3-ASTRA-02). STORE-FIX-2 DR-09 moved the `y` planning
//! reads before the append, so the recovery contract is tested in its two phases.
use super::*;
use crate::fs::model::Effect;
use crate::fs::FsError;
use crate::trie::{Domain, Insert, Ranges, Status, Targets};

/// A Targets that must never be asked: fresh keys have no candidates.
struct NoTargets;
impl Targets<FaultFs> for NoTargets {
    fn same(
        &self,
        _: &FaultFs,
        _: Domain,
        _: u64,
        _: &[u8],
    ) -> Result<Option<Status>, trie::Error> {
        Err(trie::Error::Invalid)
    }
}

/// Plant raw `y` entries (as a corrupted or misbuilt index would hold them) and sync.
fn plant(view: &View, dir: &mut Dir, heads: &ReceiveHeads, entries: &[Insert<'_>]) -> ReceiveHeads {
    let ranges = Ranges::from_heads(&EMPTY, &EMPTY, &heads.e, &EMPTY).unwrap();
    let mut touched = Touched::default();
    let mut io = Io {
        fs: &mut dir.fs,
        random: &mut dir.rng,
        touched: &mut touched,
    };
    let y = view
        .trie()
        .insert(&mut io, &heads.y, &ranges, entries, &NoTargets)
        .unwrap();
    touched.sync(&mut dir.fs).unwrap();
    ReceiveHeads {
        e: heads.e.clone(),
        y,
    }
}

/// L3-ASTRA-01: an authenticated entry whose key the target's actual identity does not
/// derive is an inconsistent index: Corrupt for every lookup and for staging, never absent.
#[test]
fn a_misindexed_entry_is_corrupt_not_absent() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    // Frame 0: replay-only for pair B. Frame 1: Processed for logical 2 on payload 2.
    let heads = dir.replay(&log, &ReceiveHeads::default(), &pair_record(1, 5 * DAY));
    let heads = dir.processed(&log, &heads, &records(2, 2, 5 * DAY));
    // Entries for identities A that point at those frames.
    let a = records(9, 9, 5 * DAY);
    let a_pair = pair(&a.1);
    let heads = plant(
        &view,
        &mut dir,
        &heads,
        &[
            Insert {
                domain: Domain::Rpl,
                identity: &a_pair,
                index: 0,
            },
            Insert {
                domain: Domain::Lid,
                identity: &a.0.logical_id,
                index: 1,
            },
            Insert {
                domain: Domain::Lpl,
                identity: &a.0.payload_id,
                index: 1,
            },
        ],
    );
    let r = log.records(&dir.fs, &heads, &EMPTY);
    assert_eq!(
        r.replay_used(&a.1.key_id, &a.1.attempt_id),
        Err(Fault::Corrupt)
    );
    assert_eq!(r.logical(&a.0.logical_id).err(), Some(Fault::Corrupt));
    assert_eq!(r.payload(&a.0.payload_id).err(), Some(Fault::Corrupt));
    // The genuine identities still read back.
    assert!(r.replay_used(&id(2_000_001), &id(3_000_001)).unwrap());
    assert!(r.logical(&id(2)).unwrap().is_some());
    drop(r);
    // Staging A's records reaches the same entries in its preflight: refused, no write.
    let mutations = dir.mutations();
    let staged = dir.stage(&log, &heads, &EMPTY, Some(&a.0), Some(&a.1));
    assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)));
    let staged = dir.stage(&log, &heads, &EMPTY, None, Some(&a.1));
    assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)));
    assert_eq!(dir.mutations(), mutations);
}

/// Every `rpl` identity derives one key: a forced 128-bit collision class.
struct OneRplKey;
impl KeyFn for OneRplKey {
    fn key(&self, domain: Domain, identity: &[u8]) -> Result<[u8; 16], trie::Error> {
        match domain {
            Domain::Rpl => HmacKeys(&FP).key(domain, &[0x77; 64]),
            _ => HmacKeys(&FP).key(domain, identity),
        }
    }
}

/// L3-ASTRA-02: sixteen distinct identities may share one key; a seventeenth is refused
/// before the first write. Expired sharers still in `e`'s live range stay in the leaf and
/// count; re-recording an expired sharer's own identity replaces its entry and fits.
#[test]
fn the_per_key_cap_refuses_before_any_write() {
    let (view, mut dir) = (View::with_keys(Box::new(OneRplKey)), Dir::new());
    let log = view.at(0);
    let mut heads = ReceiveHeads::default();
    // One short-lived sharer, then fifteen long-lived ones.
    heads = dir.replay(&log, &heads, &pair_record(0, 2 * DAY));
    for n in 1..16 {
        heads = dir.replay(&log, &heads, &pair_record(n, 40 * DAY));
    }
    assert_eq!(heads.y.entries, 16);
    let seventeenth = pair_record(16, 40 * DAY);
    let later = view.at(past(2 * DAY));
    for at in [&log, &later] {
        let mutations = dir.mutations();
        let files = (
            dir.fs.get(E_FILE),
            dir.fs.get(Y_FILE),
            dir.fs.get("v2-e.meta"),
        );
        let refused = dir.stage(at, &heads, &EMPTY, None, Some(&seventeenth));
        assert_eq!(refused, Err(Error::Trie(trie::Error::Invalid)));
        assert_eq!(dir.mutations(), mutations);
        assert_eq!(
            files,
            (
                dir.fs.get(E_FILE),
                dir.fs.get(Y_FILE),
                dir.fs.get("v2-e.meta")
            )
        );
    }
    // The expired sharer's own pair recorded again replaces its entry: still 16, accepted.
    let again = pair_record(0, 40 * DAY);
    let next = dir
        .stage(&later, &heads, &EMPTY, None, Some(&again))
        .unwrap();
    assert_eq!(next.y.entries, 16);
    let r = later.records(&dir.fs, &next, &EMPTY);
    assert!(r.replay_used(&again.key_id, &again.attempt_id).unwrap());
    assert!(r.replay_used(&id(2_000_015), &id(3_000_015)).unwrap());
}

/// The three files one populated receive stage changes.
const META: &str = "v2-e.meta";
const STAGED: [&str; 3] = [E_FILE, META, Y_FILE];

/// Three Processed frames on populated heads, and a fourth record that inserts into `y`.
fn populated() -> (View, Dir, ReceiveHeads, (LogicalRecord, ReplayRecord)) {
    let (view, mut dir) = (View::new(), Dir::new());
    let mut heads = ReceiveHeads::default();
    {
        let log = view.at(0);
        for n in 1..=3 {
            heads = dir.processed(&log, &heads, &records(n, n, 5 * DAY));
        }
    }
    (view, dir, heads, records(7, 2, 5 * DAY))
}

/// The trace of a successful stage of `next` on a fork, from the fork's first call.
fn clean_trace(
    log: &ReceiveLog<'_>,
    dir: &Dir,
    heads: &ReceiveHeads,
    next: &(LogicalRecord, ReplayRecord),
) -> Vec<crate::fs::model::Call> {
    let mut fs = dir.fs.fork();
    let start = fs.calls();
    let mut touched = Touched::default();
    let mut io = Io {
        fs: &mut fs,
        random: &mut Counter(50),
        touched: &mut touched,
    };
    log.stage(&mut io, heads, &EMPTY, Some(&next.0), Some(&next.1))
        .unwrap();
    let trace = fs.trace();
    trace.into_iter().filter(|c| c.index >= start).collect()
}

/// Stage `next` on a fork of `dir` with call `at` failing with `effect`.
fn faulted(
    log: &ReceiveLog<'_>,
    dir: &Dir,
    heads: &ReceiveHeads,
    next: &(LogicalRecord, ReplayRecord),
    at: u64,
    effect: Effect,
) -> (FaultFs, Touched, Result<ReceiveHeads, Error>) {
    let mut fs = dir.fs.fork();
    fs.fail_at(at, FsError::Io, effect);
    let mut touched = Touched::default();
    let staged = {
        let mut io = Io {
            fs: &mut fs,
            random: &mut Counter(50),
            touched: &mut touched,
        };
        log.stage(&mut io, heads, &EMPTY, Some(&next.0), Some(&next.1))
    };
    (fs, touched, staged)
}

fn files(fs: &FaultFs) -> Vec<Option<Vec<u8>>> {
    STAGED.iter().map(|name| fs.get(name)).collect()
}

/// STORE-FIX-2 DR-09/SOL-02, first phase: insertion is planned against the published `y`
/// before the first write. A failed read of a `y` page during that planning returns its cause
/// with no mutation call, an empty tracker and the three files byte for byte as committed.
#[test]
fn a_failed_planning_read_of_y_writes_nothing() {
    let (view, dir, heads, next) = populated();
    let log = view.at(0);
    let trace = clean_trace(&log, &dir, &heads, &next);
    let first_write = trace.iter().position(|c| c.op.mutates()).unwrap();
    // The planning read: the last read of the populated generation before the first write.
    let planning = trace[..first_write]
        .iter()
        .rfind(|c| c.op == Op::Read && c.name == Y_FILE)
        .unwrap()
        .index;
    // With planning moved before the append, no y read follows the first write.
    assert!(!trace[first_write..]
        .iter()
        .any(|c| c.op == Op::Read && c.name == Y_FILE));
    let before = files(&dir.fs);
    let (fs, touched, staged) = faulted(&log, &dir, &heads, &next, planning, Effect::None);
    let err = staged.unwrap_err();
    assert_eq!(crate::account::receive_log_fault(&err), Fault::Io);
    assert!(
        touched.is_empty(),
        "{:?}",
        touched.files().collect::<Vec<_>>()
    );
    assert!(fs.mutation_points().iter().all(|i| *i < planning));
    assert_eq!(fs.mutation_points(), dir.fs.mutation_points());
    assert_eq!(files(&fs), before);
    assert_eq!(
        STAGED.map(|name| fs.durable(name)),
        STAGED.map(|name| dir.fs.durable(name))
    );
    // Nothing to settle: the published heads read back and the same stage succeeds.
    let r = log.records(&fs, &heads, &EMPTY);
    assert!(r.logical(&id(3)).unwrap().is_some());
    assert!(r.logical(&id(7)).unwrap().is_none());
    drop(r);
    let mut retry = Dir {
        fs,
        rng: Counter(60),
    };
    let staged = retry
        .stage(&log, &heads, &EMPTY, Some(&next.0), Some(&next.1))
        .unwrap();
    let r = log.records(&retry.fs, &staged, &EMPTY);
    assert!(r.logical(&id(7)).unwrap().is_some());
}

/// STORE-FIX-2 DR-09/SOL-02, second phase: a torn append to the populated `y` generation after
/// `e`'s segment and meta appends returns its cause and no heads, with all three names in the
/// tracker. The published heads still read their records and not the incoming one. Settle's
/// trim restores each file to its committed prefix, after which the same stage succeeds.
#[test]
fn a_torn_y_append_after_the_e_append_is_recovered_by_settle() {
    let (view, dir, heads, next) = populated();
    let log = view.at(0);
    let trace = clean_trace(&log, &dir, &heads, &next);
    let append = |name: &str| {
        trace
            .iter()
            .position(|c| c.op == Op::Append && c.name == name)
            .unwrap()
    };
    let (e_at, meta_at, y_at) = (append(E_FILE), append(META), append(Y_FILE));
    assert!(e_at < y_at && meta_at < y_at, "{trace:?}");
    // No create: the generation is the existing one.
    assert!(!trace.iter().any(|c| c.op == Op::Create));
    let committed = files(&dir.fs);
    let old_y = committed[2].as_ref().unwrap().len();
    let full_y = {
        let mut clean = Dir {
            fs: dir.fs.fork(),
            rng: Counter(50),
        };
        clean
            .stage(&log, &heads, &EMPTY, Some(&next.0), Some(&next.1))
            .unwrap();
        clean.fs.get(Y_FILE).unwrap().len()
    };
    // The model picks the torn length from its seed, zero and the whole append included. Take the
    // first seed that leaves part of the append.
    let (mut fs, touched, staged) = (0..64)
        .map(|seed| {
            let fork = Dir {
                fs: dir.fs.fork(),
                rng: Counter(0),
            };
            fork.fs.reseed(seed);
            faulted(&log, &fork, &heads, &next, trace[y_at].index, Effect::Torn)
        })
        .find(|(fs, _, _)| {
            let len = fs.get(Y_FILE).unwrap().len();
            old_y < len && len < full_y
        })
        .unwrap();
    let err = staged.unwrap_err();
    assert_eq!(crate::account::receive_log_fault(&err), Fault::Io);
    let changed: Vec<&str> = touched.files().collect();
    assert_eq!(changed, {
        let mut all = STAGED.to_vec();
        all.sort_unstable();
        all
    });
    assert!(!touched.created_any());
    // e and meta carry the unpublished frame, y a nonempty part of its append.
    for (name, old) in STAGED.iter().zip(&committed) {
        let now = fs.get(name).unwrap();
        let old = old.as_ref().unwrap();
        assert!(now.len() > old.len() && now.starts_with(old), "{name}");
    }
    // The worst case for settle: the unpublished bytes have already reached the disk.
    touched.sync(&mut fs).unwrap();
    let torn = files(&fs);
    assert_eq!(STAGED.map(|name| fs.durable(name)).to_vec(), torn);
    {
        let r = log.records(&fs, &heads, &EMPTY);
        for n in 1..=3 {
            assert!(r.logical(&id(n)).unwrap().is_some());
        }
        assert!(r.logical(&id(7)).unwrap().is_none());
        assert!(!r.replay_used(&next.1.key_id, &next.1.attempt_id).unwrap());
    }
    // Settle trims every named file back to its committed prefix, durably.
    e_log().trim(&mut fs, &heads.e).unwrap();
    view.trie().trim(&mut fs, &heads.y).unwrap();
    assert_eq!(files(&fs), committed);
    assert_eq!(STAGED.map(|name| fs.durable(name)).to_vec(), committed);
    let mut retry = Dir {
        fs,
        rng: Counter(60),
    };
    let staged = retry
        .stage(&log, &heads, &EMPTY, Some(&next.0), Some(&next.1))
        .unwrap();
    let r = log.records(&retry.fs, &staged, &EMPTY);
    assert!(r.logical(&id(7)).unwrap().is_some());
    assert!(r.logical(&id(3)).unwrap().is_some());
}
