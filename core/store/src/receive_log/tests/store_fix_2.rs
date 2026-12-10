//! STORE-FIX-2 regressions for the receive-record component (DR-04, DR-07, DR-08, DR-09,
//! DR-12, DR-20, SOL-04): the index invariant of a nonempty `e`, matched deadlines of a
//! Processed frame, carried MMR peaks and the rollover seal maximum before the append, the
//! trie plan's accounting and extent before the first write, and the trie's profile binding.
//! Every refusal of a stage leaves the files, the tracker and the nonce source untouched.
use super::*;
use crate::fs::{Fs, FsError};
use crate::trie::Targets;

const META: &str = "v2-e.meta";

/// A Targets that must never be asked: fresh keys have no candidates.
struct NoTargets;
impl<F: Fs> Targets<F> for NoTargets {
    fn same(&self, _: &F, _: Domain, _: u64, _: &[u8]) -> Result<Option<Status>, trie::Error> {
        Err(trie::Error::Invalid)
    }
}

/// Every file of the directory, by name.
fn snapshot(fs: &FaultFs) -> Vec<(String, Vec<u8>)> {
    fs.names()
        .into_iter()
        .map(|n| {
            let data = fs.get(&n).unwrap();
            (n, data)
        })
        .collect()
}

/// Stage on a fork of `dir`: the result, the tracker, the forked directory and the count of
/// nonces drawn.
fn attempt(
    log: &ReceiveLog<'_>,
    dir: &Dir,
    heads: &ReceiveHeads,
    j: &log::Head,
    logical: Option<&LogicalRecord>,
    replay: Option<&ReplayRecord>,
) -> (Result<ReceiveHeads, Error>, Touched, FaultFs, u64) {
    let mut fs = dir.fs.fork();
    let mut rng = Counter(dir.rng.0);
    let mut touched = Touched::default();
    let staged = {
        let mut io = Io {
            fs: &mut fs,
            random: &mut rng,
            touched: &mut touched,
        };
        log.stage(&mut io, heads, j, logical, replay)
    };
    let drawn = rng.0 - dir.rng.0;
    (staged, touched, fs, drawn)
}

/// A refused stage on a fork of `dir`: no nonce drawn, nothing tracked, no mutating call and
/// every file byte for byte as before.
fn refused_cleanly(dir: &Dir, fs: &FaultFs, touched: &Touched, drawn: u64) {
    assert_eq!(drawn, 0, "no nonce drawn");
    assert!(
        touched.is_empty(),
        "{:?}",
        touched.files().collect::<Vec<_>>()
    );
    assert_eq!(fs.mutation_points(), dir.fs.mutation_points());
    assert_eq!(snapshot(fs), snapshot(&dir.fs));
}

/// Three Processed frames (logical `n` on payload `n`, `n` = 1..=3): nine `y` entries in one
/// root leaf.
fn populated() -> (View, Dir, ReceiveHeads) {
    let (view, mut dir) = (View::new(), Dir::new());
    let mut heads = ReceiveHeads::default();
    {
        let log = view.at(0);
        for n in 1..=3 {
            heads = dir.processed(&log, &heads, &records(n, n, 5 * DAY));
        }
    }
    (view, dir, heads)
}

/// Inserts raw `y` entries (as a misbuilt index would hold them) into an empty `y` over `e`,
/// and syncs.
fn plant(view: &View, dir: &mut Dir, e: &log::Head, entries: &[Insert<'_>]) -> ReceiveHeads {
    let ranges = Ranges::from_heads(&EMPTY, &EMPTY, e, &EMPTY).unwrap();
    let mut touched = Touched::default();
    let y = {
        let mut io = Io {
            fs: &mut dir.fs,
            random: &mut dir.rng,
            touched: &mut touched,
        };
        view.trie()
            .insert(
                &mut io,
                &trie::Head::default(),
                &ranges,
                entries,
                &NoTargets,
            )
            .unwrap()
    };
    touched.sync(&mut dir.fs).unwrap();
    ReceiveHeads { e: e.clone(), y }
}

/// Appends replay-only frames of `deadline` straight to `e` (no `y` entries), as
/// `evict::fill_tail` does, while two more and the seal still fit: a Processed frame then
/// rolls over, a replay-only one still fits.
fn fill(
    log: &ReceiveLog<'_>,
    dir: &mut Dir,
    head: &log::Head,
    deadline: u64,
    from: u64,
) -> log::Head {
    let mut head = head.clone();
    let mut n = 0;
    while head.tail_length + 118 + 118 + log::SEAL_FRAME <= LogKind::Receive.segment_limit() {
        let frame = Frame {
            logical: None,
            replay: pair_record(from + n, deadline),
        }
        .encode();
        let receive = log::ReceiveFrame {
            plaintext: &frame,
            deadline,
        };
        let no_seal = |_: &FaultFs, _: u64, _: u32| Err(log::Error::Invalid);
        let mut touched = Touched::default();
        head = log
            .e
            .append_receive(
                &mut dir.fs,
                &mut dir.rng,
                &head,
                receive,
                no_seal,
                &mut touched,
            )
            .unwrap();
        touched.sync(&mut dir.fs).unwrap();
        n += 1;
    }
    head
}

/// DR-04: a nonempty `e` with an empty index (the empty head, or a generation whose head
/// counts zero entries) is an inconsistency. Every protocol lookup is `Corrupt`, and staging
/// refuses before any file system call, including the no-op input.
#[test]
fn an_empty_index_under_a_nonempty_receive_log_is_corrupt() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let lone = pair_record(1, 5 * DAY);
    let heads = dir.replay(&log, &ReceiveHeads::default(), &lone);
    assert_eq!((heads.e.n, heads.y.entries), (1, 1));
    let fresh = records(2, 2, 5 * DAY);
    for y in [
        trie::Head::default(),
        trie::Head {
            entries: 0,
            ..heads.y
        },
    ] {
        assert!(y.validate().is_ok());
        let bad = ReceiveHeads {
            e: heads.e.clone(),
            y,
        };
        let calls = dir.fs.calls();
        let r = log.records(&dir.fs, &bad, &EMPTY);
        assert_eq!(
            r.replay_used(&lone.key_id, &lone.attempt_id),
            Err(Fault::Corrupt)
        );
        assert_eq!(r.logical(&id(1)).err(), Some(Fault::Corrupt));
        assert_eq!(r.payload(&id(1_000_001)).err(), Some(Fault::Corrupt));
        drop(r);
        assert_eq!(dir.fs.calls(), calls, "lookups make no call");
        let inputs = [
            (None, None),
            (None, Some(&fresh.1)),
            (Some(&fresh.0), Some(&fresh.1)),
        ];
        for (logical, replay) in inputs {
            let (staged, touched, fs, drawn) = attempt(&log, &dir, &bad, &EMPTY, logical, replay);
            assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)));
            assert_eq!(fs.calls(), dir.fs.calls(), "staging makes no call");
            refused_cleanly(&dir, &fs, &touched, drawn);
        }
    }
}

/// DR-04 control: junk alone may populate the index. An empty `e` with a genuine junk-only
/// `y` reads as misses, a no-op stage returns the heads, and a replay stages normally.
#[test]
fn an_empty_receive_log_with_a_junk_only_index_is_valid() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let mut touched = Touched::default();
    let (j, _) = j_log()
        .append_junk(
            &mut dir.fs,
            &mut dir.rng,
            &log::Head::default(),
            &[0x5a; 23],
            &mut touched,
        )
        .unwrap();
    touched.sync(&mut dir.fs).unwrap();
    let ranges = Ranges::from_heads(&EMPTY, &EMPTY, &EMPTY, &j).unwrap();
    let junk = [0x6b; 48];
    let mut touched = Touched::default();
    let y = {
        let mut io = Io {
            fs: &mut dir.fs,
            random: &mut dir.rng,
            touched: &mut touched,
        };
        let entry = Insert {
            domain: Domain::Jnk,
            identity: &junk,
            index: 0,
        };
        view.trie()
            .insert(
                &mut io,
                &trie::Head::default(),
                &ranges,
                &[entry],
                &NoTargets,
            )
            .unwrap()
    };
    touched.sync(&mut dir.fs).unwrap();
    let heads = ReceiveHeads {
        e: log::Head::default(),
        y,
    };
    assert_eq!((heads.e.n, heads.y.entries), (0, 1));
    let replay = pair_record(1, 5 * DAY);
    {
        let r = log.records(&dir.fs, &heads, &j);
        assert_eq!(r.replay_used(&replay.key_id, &replay.attempt_id), Ok(false));
        assert!(r.logical(&id(1)).unwrap().is_none());
        assert!(r.payload(&id(1_000_001)).unwrap().is_none());
    }
    assert_eq!(dir.stage(&log, &heads, &j, None, None).unwrap(), heads);
    let next = dir.stage(&log, &heads, &j, None, Some(&replay)).unwrap();
    assert_eq!((next.e.n, next.y.entries), (1, 2));
    let r = log.records(&dir.fs, &next, &j);
    assert_eq!(r.replay_used(&replay.key_id, &replay.attempt_id), Ok(true));
}

/// DR-07: one Processed envelope has one deadline. Unequal, nonoverflowing logical and replay
/// deadlines, in either order, are a write-free Invalid before any file system call, on empty
/// and on populated heads. Equal deadlines are admitted.
#[test]
fn unequal_deadlines_are_refused_on_admission_before_any_io() {
    let (view, populated_dir, full) = populated();
    let log = view.at(0);
    for (heads, dir) in [(ReceiveHeads::default(), Dir::new()), (full, populated_dir)] {
        for logical in [4 * DAY, 6 * DAY] {
            let (mut l, r) = records(9, 9, 5 * DAY);
            l.deadline = logical;
            let (staged, touched, fs, drawn) =
                attempt(&log, &dir, &heads, &EMPTY, Some(&l), Some(&r));
            assert_eq!(staged, Err(Error::Log(log::Error::Invalid)), "{logical}");
            assert_eq!(fs.calls(), dir.fs.calls(), "no file system call");
            refused_cleanly(&dir, &fs, &touched, drawn);
        }
        let (l, r) = records(9, 9, 5 * DAY);
        let (staged, ..) = attempt(&log, &dir, &heads, &EMPTY, Some(&l), Some(&r));
        assert_eq!(staged.unwrap().e.n, heads.e.n + 1);
    }
}

/// Appends `frame` to an empty `e` as one authenticated record, bypassing staging's checks,
/// and plants its `lid`, `lpl` and `rpl` entries.
fn stored(view: &View, dir: &mut Dir, frame: &Frame) -> ReceiveHeads {
    let e = {
        let log = view.at(0);
        let plaintext = frame.encode();
        let receive = log::ReceiveFrame {
            plaintext: &plaintext,
            deadline: frame.deadline(),
        };
        let no_seal = |_: &FaultFs, _: u64, _: u32| Err(log::Error::Invalid);
        let mut touched = Touched::default();
        let e = log
            .e
            .append_receive(
                &mut dir.fs,
                &mut dir.rng,
                &log::Head::default(),
                receive,
                no_seal,
                &mut touched,
            )
            .unwrap();
        touched.sync(&mut dir.fs).unwrap();
        e
    };
    let (l, _) = frame.logical.as_ref().unwrap();
    let rpl = pair(&frame.replay);
    let entries = [
        Insert {
            domain: Domain::Lid,
            identity: &l.logical_id,
            index: 0,
        },
        Insert {
            domain: Domain::Lpl,
            identity: &l.payload_id,
            index: 0,
        },
        Insert {
            domain: Domain::Rpl,
            identity: &rpl,
            index: 0,
        },
    ];
    plant(view, dir, &e, &entries)
}

/// DR-07: an authenticated, correctly indexed Processed frame whose logical and replay
/// deadlines differ (either larger) is Corrupt on decode, for every lookup, and for a stage
/// whose preflight reaches it, before any write. Equal deadlines with a payload maximum above
/// them decode and read back.
#[test]
fn a_stored_frame_with_unequal_deadlines_is_corrupt() {
    let cases = [
        (6 * DAY, 5 * DAY, true),
        (5 * DAY, 6 * DAY, true),
        (5 * DAY, 5 * DAY, false),
    ];
    for (logical, replay, corrupt) in cases {
        let what = format!("logical {logical}, replay {replay}");
        let (view, mut dir) = (View::new(), Dir::new());
        let (mut l, r) = records(1, 1, replay);
        l.deadline = logical;
        let payload_max = logical.max(replay) + DAY;
        let frame = Frame {
            logical: Some((l.clone(), payload_max)),
            replay: r.clone(),
        };
        let decoded = Frame::decode(&frame.encode());
        assert_eq!(decoded.is_err(), corrupt, "{what}");
        let heads = stored(&view, &mut dir, &frame);
        let log = view.at(0);
        let lookups = log.records(&dir.fs, &heads, &EMPTY);
        if corrupt {
            assert_eq!(decoded.err(), Some(log::Error::Corrupt), "{what}");
            assert_eq!(lookups.logical(&l.logical_id).err(), Some(Fault::Corrupt));
            assert_eq!(
                lookups.replay_used(&r.key_id, &r.attempt_id),
                Err(Fault::Corrupt)
            );
            assert_eq!(lookups.payload(&l.payload_id).err(), Some(Fault::Corrupt));
            drop(lookups);
            let (staged, touched, fs, drawn) = attempt(&log, &dir, &heads, &EMPTY, None, Some(&r));
            assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)), "{what}");
            refused_cleanly(&dir, &fs, &touched, drawn);
        } else {
            let found = lookups.logical(&l.logical_id).unwrap().unwrap();
            assert!(same_logical(&found, &l));
            assert_eq!(lookups.replay_used(&r.key_id, &r.attempt_id), Ok(true));
            assert_eq!(
                lookups.payload(&l.payload_id).unwrap(),
                Some((0x8000, digest(1)))
            );
        }
    }
}

/// DR-07 control through staging: a Processed record on a payload whose earlier record is
/// live carries that record's later payload maximum above its own equal deadlines.
#[test]
fn a_carried_payload_maximum_above_equal_deadlines_is_valid() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let heads = dir.processed(&log, &ReceiveHeads::default(), &records(1, 7, 10 * DAY));
    let second = records(2, 7, 5 * DAY);
    let heads = dir.processed(&log, &heads, &second);
    assert_eq!(heads.e.aux1, 10 * DAY);
    let record = log.e.read(&dir.fs, &heads.e, 1).unwrap().unwrap();
    let frame = Frame::decode(&record.plaintext).unwrap();
    let (l, max) = frame.logical.as_ref().unwrap();
    assert_eq!(
        (l.deadline, *max, frame.replay.deadline),
        (5 * DAY, 10 * DAY, 5 * DAY)
    );
    let r = log.records(&dir.fs, &heads, &EMPTY);
    assert_eq!(r.logical(&id(2)).unwrap().unwrap().deadline, 5 * DAY);
    assert_eq!(
        r.payload(&second.0.payload_id).unwrap(),
        Some((0x8000, digest(7)))
    );
}

/// DR-08: at n = 3 an expired pair sits in the singleton peak (leaf 2). Staging that pair again
/// reads leaf 2 (verified without position 2) and appends leaf 3, which consumes both old
/// peaks. With only the stored digest at position 2 damaged, the stage is Corrupt before any
/// nonce draw or write, and the old singleton still reads. The intact twin advances to n = 4.
#[test]
fn a_damaged_carried_peak_refuses_the_receive_before_any_write() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let mut heads = ReceiveHeads::default();
    for n in 1..=2 {
        heads = dir.replay(&log, &heads, &pair_record(n, 40 * DAY));
    }
    let short = pair_record(3, 2 * DAY);
    heads = dir.replay(&log, &heads, &short);
    assert_eq!((heads.e.n, heads.y.entries), (3, 3));
    let later = view.at(past(2 * DAY));
    let again = pair_record(3, 40 * DAY);
    let damaged = Dir {
        fs: dir.fs.fork(),
        rng: Counter(dir.rng.0),
    };
    assert!(damaged.fs.corrupt(META, 128 + 2 * 48, 1));
    let (staged, touched, fs, drawn) =
        attempt(&later, &damaged, &heads, &EMPTY, None, Some(&again));
    assert_eq!(staged, Err(Error::Log(log::Error::Corrupt)));
    refused_cleanly(&damaged, &fs, &touched, drawn);
    {
        let r = log.records(&fs, &heads, &EMPTY);
        assert_eq!(r.replay_used(&short.key_id, &short.attempt_id), Ok(true));
        assert_eq!(r.replay_used(&id(2_000_001), &id(3_000_001)), Ok(true));
        let r = later.records(&fs, &heads, &EMPTY);
        assert_eq!(r.replay_used(&short.key_id, &short.attempt_id), Ok(false));
    }
    let next = dir
        .stage(&later, &heads, &EMPTY, None, Some(&again))
        .unwrap();
    assert_eq!((next.e.n, next.y.entries), (4, 3));
    let r = later.records(&dir.fs, &next, &EMPTY);
    assert_eq!(r.replay_used(&again.key_id, &again.attempt_id), Ok(true));
    assert_eq!(r.replay_used(&id(2_000_001), &id(3_000_001)), Ok(true));
}

/// A 48-byte junk identity.
fn junk_id(i: u64) -> [u8; 48] {
    let mut identity = [0x4a; 48];
    identity[40..].copy_from_slice(&i.to_be_bytes());
    identity
}

/// A `y` of 130 junk entries that splits at the root into a full 128-entry leaf under nibble 0
/// and a two-entry leaf under nibble 1, with an empty `e`. The `j` head of 130 records is
/// built directly: staging and lookups never read `j`, only its range.
fn split_y(view: &View, dir: &mut Dir) -> (ReceiveHeads, log::Head) {
    let j = log::Head {
        n: 130,
        tail_segment: 0,
        tail_length: 120 + 130 * 67,
        aux1: 130 * 67,
        peaks: vec![[0; 32]; 2],
        ..log::Head::default()
    };
    let trie = view.trie();
    let wanted = [128, 2];
    let mut buckets: [Vec<[u8; 16]>; 2] = [Vec::new(), Vec::new()];
    let mut i = 0u64;
    while buckets[0].len() < wanted[0] || buckets[1].len() < wanted[1] {
        let key = trie.key(Domain::Jnk, &junk_id(i)).unwrap();
        let b = usize::from(trie::nibble(&key, 0).unwrap());
        if b < 2 && buckets[b].len() < wanted[b] {
            buckets[b].push(key);
        }
        i += 1;
    }
    let entries: Vec<trie::Entry> = buckets
        .iter()
        .flatten()
        .zip(0u64..)
        .map(|(key, index)| trie::Entry::new(*key, Domain::Jnk, index).unwrap())
        .collect();
    let ranges = Ranges::from_heads(&EMPTY, &EMPTY, &EMPTY, &j).unwrap();
    let mut touched = Touched::default();
    let y = {
        let mut io = Io {
            fs: &mut dir.fs,
            random: &mut dir.rng,
            touched: &mut touched,
        };
        trie.bulk_load(&mut io, &ranges, entries).unwrap()
    };
    touched.sync(&mut dir.fs).unwrap();
    let heads = ReceiveHeads {
        e: log::Head::default(),
        y,
    };
    (heads, j)
}

/// DR-09: the insert of a pair whose key starts with nibble 0 frees the root (4 + 132 bytes)
/// and the full leaf (4 + 3,116). Live bytes one below header plus those pages, while still
/// covering the root, refuse the stage before the `e` append with the tracker and every file
/// unchanged. At the exact boundary and with the true live bytes the stage succeeds. An entry
/// count the live storage cannot hold is Corrupt before any call, for staging and lookups.
#[test]
fn freed_pages_beyond_the_live_bytes_refuse_the_stage_before_any_write() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let (heads, j) = split_y(&view, &mut dir);
    let y = heads.y;
    assert_eq!(
        (y.entries, y.root_length, y.live_bytes),
        (130, 132, y.committed_length)
    );
    let replay = (1..)
        .map(|n| pair_record(n, 40 * DAY))
        .find(|r| {
            let key = view.trie().key(Domain::Rpl, &pair(r)).unwrap();
            trie::nibble(&key, 0).unwrap() == 0
        })
        .unwrap();
    let header = trie::HEADER_LEN as u64;
    let freed = (4 + u64::from(y.root_length)) + (4 + 3_116);
    let with_live = |live_bytes: u64| ReceiveHeads {
        e: heads.e.clone(),
        y: trie::Head { live_bytes, ..y },
    };
    let short = with_live(header + freed - 1);
    assert!(short.y.validate().is_ok(), "still covers the root");
    let (staged, touched, fs, drawn) = attempt(&log, &dir, &short, &j, None, Some(&replay));
    assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)));
    refused_cleanly(&dir, &fs, &touched, drawn);
    for live in [header + freed, y.live_bytes] {
        let (staged, ..) = attempt(&log, &dir, &with_live(live), &j, None, Some(&replay));
        let next = staged.unwrap();
        assert_eq!((next.e.n, next.y.entries), (1, 131), "live {live}");
        let written = next.y.committed_length - y.committed_length;
        assert_eq!(next.y.live_bytes, live - freed + written, "live {live}");
    }
    let crowded = ReceiveHeads {
        e: heads.e.clone(),
        y: trie::Head {
            entries: (y.live_bytes - header) / 24 + 1,
            ..y
        },
    };
    assert_eq!(crowded.y.validate(), Err(trie::Error::Corrupt));
    let (staged, touched, fs, drawn) = attempt(&log, &dir, &crowded, &j, None, Some(&replay));
    assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)));
    assert_eq!(fs.calls(), dir.fs.calls(), "no file system call");
    refused_cleanly(&dir, &fs, &touched, drawn);
    let r = log.records(&dir.fs, &crowded, &j);
    assert_eq!(
        r.replay_used(&replay.key_id, &replay.attempt_id),
        Err(Fault::Corrupt)
    );
}

/// A `y` trie of this account and view with the given tuple and environment.
fn y_trie<'a>(context: &'a FileContext, keys: &'a dyn KeyFn) -> Trie<'a> {
    Trie {
        kind: trie::Kind::Y,
        context,
        page_key: &PAGE,
        keys,
    }
}

/// DR-12: the trie's tuple and environment are bound to the compiled profile. Changing only the
/// tuple, then only the environment, of an otherwise matching pair is Invalid at construction,
/// which takes no directory and no nonce source.
#[test]
fn construction_refuses_a_trie_of_another_tuple_or_environment() {
    let keys = HmacKeys(&FP);
    let context = |tuple, environment| {
        FileContext::new(tuple, environment, NAMESPACE, INCARNATION, VIEW).unwrap()
    };
    let mut tuple = crate::P::TUPLE;
    tuple[7] ^= 1;
    let mut environment = crate::P::ENVIRONMENT_ID;
    environment[0] ^= 1;
    let matching = context(crate::P::TUPLE, crate::P::ENVIRONMENT_ID);
    assert!(ReceiveLog::new(e_log(), y_trie(&matching, &keys), 0).is_ok());
    let other_tuple = context(tuple, crate::P::ENVIRONMENT_ID);
    let other_environment = context(crate::P::TUPLE, environment);
    for (what, other) in [("tuple", &other_tuple), ("environment", &other_environment)] {
        let refused = ReceiveLog::new(e_log(), y_trie(other, &keys), 0).err();
        assert_eq!(refused, Some(Error::Log(log::Error::Invalid)), "{what}");
    }
}

/// A rollover on `heads` with `aux1` understated and overstated by one: Corrupt before either
/// write, with the files, tracker and nonce source unchanged.
fn wrong_seal_maxima_refuse(
    log: &ReceiveLog<'_>,
    dir: &Dir,
    heads: &ReceiveHeads,
    next: &(LogicalRecord, ReplayRecord),
) {
    let truth = heads.e.aux1;
    for aux1 in [truth - 1, truth + 1] {
        let wrong = ReceiveHeads {
            e: log::Head {
                aux1,
                ..heads.e.clone()
            },
            y: heads.y,
        };
        let (staged, touched, fs, drawn) =
            attempt(log, dir, &wrong, &EMPTY, Some(&next.0), Some(&next.1));
        assert_eq!(
            staged,
            Err(Error::Log(log::Error::Corrupt)),
            "aux1 {aux1}, true {truth}"
        );
        refused_cleanly(dir, &fs, &touched, drawn);
    }
}

/// DR-20: segment 0 holds a live replay of deadline D among replays of an earlier deadline, so
/// its true maximum is D. With aux1 one below and one above D the rollover is Corrupt before
/// either write. With aux1 = D the seal records D, and at the floor D + HORIZON (above the
/// understated horizon, at the true one) the segment is kept and the live replay is found.
#[test]
fn a_seal_maximum_that_misstates_a_live_replay_is_refused() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let deadline = 40 * DAY;
    let live = pair_record(1, deadline);
    let mut heads = dir.replay(&log, &ReceiveHeads::default(), &live);
    heads.e = fill(&log, &mut dir, &heads.e, 2 * DAY, 100);
    assert_eq!((heads.e.tail_segment, heads.e.aux1), (0, deadline));
    let rollover = records(9, 9, 40 * DAY);
    wrong_seal_maxima_refuse(&log, &dir, &heads, &rollover);
    let next = dir.processed(&log, &heads, &rollover);
    assert_eq!((next.e.n, next.e.tail_segment), (heads.e.n + 2, 1));
    let seal = log.e.read(&dir.fs, &next.e, heads.e.n).unwrap().unwrap();
    let count = u32::try_from(heads.e.n).unwrap();
    let want = log::Seal {
        segment: 0,
        first_index: 0,
        records: count,
        max_deadline: deadline,
        y_written: count,
    };
    assert_eq!(log::Seal::decode(&seal.plaintext).unwrap(), want);
    let between = view.at(deadline + HORIZON);
    assert_eq!(between.evict(&dir.fs, &next).unwrap(), next);
    let r = between.records(&dir.fs, &next, &EMPTY);
    assert_eq!(r.replay_used(&live.key_id, &live.attempt_id), Ok(true));
    drop(r);
    let beyond = view.at(past(deadline));
    let evicted = beyond.evict(&dir.fs, &next).unwrap();
    assert_eq!(evicted.e.first_live_segment, 1);
    let r = beyond.records(&dir.fs, &evicted, &EMPTY);
    assert_eq!(r.replay_used(&live.key_id, &live.attempt_id), Ok(false));
}

/// DR-20: a Processed frame in segment 1 carries, from a live record of its payload in sealed
/// segment 0, a payload maximum M above its own deadlines and every other deadline of the
/// segment, so the segment's true maximum is M. With aux1 one below and one above M the
/// rollover is Corrupt before either write. With aux1 = M the seal records M, and at the floor
/// M + HORIZON both segments are kept and the payload is found through the carried maximum,
/// while the frame's own logical record has expired.
#[test]
fn a_seal_maximum_that_misstates_a_carried_payload_maximum_is_refused() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let (max, own) = (40 * DAY, 10 * DAY);
    let mut heads = dir.processed(&log, &ReceiveHeads::default(), &records(1, 7, max));
    heads.e = fill(&log, &mut dir, &heads.e, 2 * DAY, 100);
    let carrier = records(2, 7, own);
    heads = dir.processed(&log, &heads, &carrier);
    assert_eq!((heads.e.tail_segment, heads.e.aux1), (1, max));
    let first = heads.e.n - 1;
    let record = log.e.read(&dir.fs, &heads.e, first).unwrap().unwrap();
    assert_eq!((record.segment, record.offset), (1, log::SEGMENT_HEADER));
    let frame = Frame::decode(&record.plaintext).unwrap();
    let (l, payload_max) = frame.logical.as_ref().unwrap();
    assert_eq!(
        (l.deadline, frame.replay.deadline, *payload_max),
        (own, own, max)
    );
    heads.e = fill(&log, &mut dir, &heads.e, 2 * DAY, 200_000);
    assert_eq!((heads.e.tail_segment, heads.e.aux1), (1, max));
    let rollover = records(3, 3, 40 * DAY);
    wrong_seal_maxima_refuse(&log, &dir, &heads, &rollover);
    let next = dir.processed(&log, &heads, &rollover);
    assert_eq!((next.e.n, next.e.tail_segment), (heads.e.n + 2, 2));
    let seal = log.e.read(&dir.fs, &next.e, heads.e.n).unwrap().unwrap();
    let seal = log::Seal::decode(&seal.plaintext).unwrap();
    let count = u32::try_from(heads.e.n - first).unwrap();
    assert_eq!(
        (
            seal.segment,
            seal.first_index,
            seal.records,
            seal.max_deadline
        ),
        (1, first, count, max)
    );
    assert_eq!(seal.y_written, count + 2);
    let between = view.at(max + HORIZON);
    assert_eq!(between.evict(&dir.fs, &next).unwrap(), next);
    let r = between.records(&dir.fs, &next, &EMPTY);
    assert_eq!(
        r.payload(&carrier.0.payload_id).unwrap(),
        Some((0x8000, digest(7)))
    );
    assert!(r.logical(&carrier.0.logical_id).unwrap().is_none());
    drop(r);
    let beyond = view.at(past(max));
    let evicted = beyond.evict(&dir.fs, &next).unwrap();
    assert_eq!(evicted.e.first_live_segment, 2);
}

/// The fault model, except that `size` of one file reports a declared extent, as a sparse
/// file of that length would.
struct Sparse {
    fs: FaultFs,
    name: &'static str,
    size: u64,
}
impl Fs for Sparse {
    type Lock = crate::fs::model::Held;
    fn lock(&self, name: &str) -> Result<Self::Lock, FsError> {
        self.fs.lock(name)
    }
    fn list(&self) -> Result<Vec<crate::fs::Entry>, FsError> {
        self.fs.list()
    }
    fn size(&self, name: &str) -> Result<u64, FsError> {
        if name == self.name {
            Ok(self.size)
        } else {
            self.fs.size(name)
        }
    }
    fn read_at(&self, name: &str, offset: u64, buf: &mut [u8]) -> Result<(), FsError> {
        self.fs.read_at(name, offset, buf)
    }
    fn create(&mut self, name: &str, data: &[u8]) -> Result<(), FsError> {
        self.fs.create(name, data)
    }
    fn append(&mut self, name: &str, offset: u64, data: &[u8]) -> Result<(), FsError> {
        self.fs.append(name, offset, data)
    }
    fn truncate(&mut self, name: &str, len: u64) -> Result<(), FsError> {
        self.fs.truncate(name, len)
    }
    fn sync(&mut self, name: &str) -> Result<(), FsError> {
        self.fs.sync(name)
    }
    fn sync_dir(&mut self) -> Result<(), FsError> {
        self.fs.sync_dir()
    }
    fn rename(&mut self, from: &str, to: &str) -> Result<(), FsError> {
        self.fs.rename(from, to)
    }
    fn remove(&mut self, name: &str) -> Result<(), FsError> {
        self.fs.remove(name)
    }
}

/// SOL-04: authentic, reachable `y` pages under a head whose committed length is u64::MAX, or
/// a modest stale offset past the file's end, are Corrupt before the `e` append: zero `e`,
/// meta and `y` mutations and an empty tracker. With the extent reported by a sparse file of
/// the declared length near u64::MAX, the plan's output end overflows: Corrupt, equally
/// write-free.
#[test]
fn a_y_extent_other_than_the_file_is_corrupt_before_any_write() {
    let (view, dir, heads) = populated();
    let log = view.at(0);
    let next = records(7, 7, 5 * DAY);
    let real = dir.fs.get(Y_FILE).unwrap().len() as u64;
    assert_eq!(real, heads.y.committed_length);
    let at = |committed_length: u64| ReceiveHeads {
        e: heads.e.clone(),
        y: trie::Head {
            committed_length,
            ..heads.y
        },
    };
    for declared in [u64::MAX, real + 64] {
        let stale = at(declared);
        assert!(stale.y.validate().is_ok());
        let (staged, touched, fs, drawn) =
            attempt(&log, &dir, &stale, &EMPTY, Some(&next.0), Some(&next.1));
        assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)), "{declared}");
        refused_cleanly(&dir, &fs, &touched, drawn);
    }
    let declared = u64::MAX - 10;
    let sparse_heads = at(declared);
    let mut sparse = Sparse {
        fs: dir.fs.fork(),
        name: Y_FILE,
        size: declared,
    };
    let mut rng = Counter(dir.rng.0);
    let mut touched = Touched::default();
    let staged = {
        let mut io = Io {
            fs: &mut sparse,
            random: &mut rng,
            touched: &mut touched,
        };
        log.stage(&mut io, &sparse_heads, &EMPTY, Some(&next.0), Some(&next.1))
    };
    assert_eq!(staged, Err(Error::Trie(trie::Error::Corrupt)));
    refused_cleanly(&dir, &sparse.fs, &touched, rng.0 - dir.rng.0);
}

/// SOL-04: the plan's output end is checked against the declared extent exactly. Rewriting the
/// nine-entry root leaf with three new entries appends one 12-entry leaf frame, 48 + 12 × 24
/// bytes: a sparse generation that ends exactly that far below u64::MAX fits, one byte longer
/// is Corrupt. Planning writes nothing either way.
#[test]
fn the_y_output_end_is_checked_at_the_declared_extent() {
    let (view, dir, heads) = populated();
    let log = view.at(0);
    assert_eq!(heads.y.entries, 9);
    let (l, r) = records(7, 7, 5 * DAY);
    let plaintext = Frame {
        logical: Some((l.clone(), l.deadline)),
        replay: r.clone(),
    }
    .encode();
    let index = log.e.receive_index(&heads.e, &plaintext).unwrap();
    assert_eq!(index, heads.e.n);
    let rpl = pair(&r);
    let batch = [
        Insert {
            domain: Domain::Lid,
            identity: &l.logical_id,
            index,
        },
        Insert {
            domain: Domain::Lpl,
            identity: &l.payload_id,
            index,
        },
        Insert {
            domain: Domain::Rpl,
            identity: &rpl,
            index,
        },
    ];
    let stored = Ranges::from_heads(&EMPTY, &EMPTY, &heads.e, &EMPTY).unwrap();
    let admitted = stored.with_receive_end(index + 1);
    let targets = Lookups::new(&log, &heads.e, Some((l.schema, l.payload_digest)));
    let appended = 4 + 40 + 4 + 12 * 24;
    for (declared, fits) in [
        (u64::MAX - appended, true),
        (u64::MAX - appended + 1, false),
    ] {
        let sparse = Sparse {
            fs: dir.fs.fork(),
            name: Y_FILE,
            size: declared,
        };
        let y = trie::Head {
            committed_length: declared,
            ..heads.y
        };
        let planned = trie::plan_insert(&log.y, &sparse, &y, &stored, &admitted, &batch, &targets);
        if fits {
            assert!(planned.is_ok(), "{:?}", planned.err());
        } else {
            assert_eq!(planned.err(), Some(trie::Error::Corrupt));
        }
        assert_eq!(sparse.fs.mutation_points(), dir.fs.mutation_points());
    }
}

/// SOL-04: index prediction shares the append's placement. At MAX_RECORDS − 1 records with a
/// full tail, the rollover would need two slots, so the stage is the wrapped Log(Invalid)
/// before any `y` insertion or write. (The `e` head is built directly; its peaks are never
/// consulted on this path.) With room in the tail the frame takes the last slot, and the stage
/// gets past index prediction to the append's own check of those fabricated peaks.
#[test]
fn a_rollover_past_the_last_record_slot_is_invalid_before_any_write() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let limit = LogKind::Receive.segment_limit();
    let n = log::MAX_RECORDS - 1;
    let full = log::Head {
        n,
        tail_segment: 5,
        tail_length: limit - log::SEAL_FRAME,
        first_live_segment: 5,
        first_live_index: n - 1,
        aux1: 5 * DAY,
        aux2: 0,
        peaks: vec![[0; 32]; n.count_ones() as usize],
    };
    assert!(full.validate(LogKind::Receive).is_ok());
    // One real `y` entry in e's live range, under a key the staged pair does not share.
    let other = id(77);
    let entry = Insert {
        domain: Domain::Lid,
        identity: &other,
        index: n - 1,
    };
    let planted = plant(&view, &mut dir, &full, &[entry]);
    let replay = pair_record(1, 5 * DAY);
    let plaintext = Frame {
        logical: None,
        replay: replay.clone(),
    }
    .encode();
    assert_eq!(
        log.e.receive_index(&full, &plaintext),
        Err(log::Error::Invalid)
    );
    let (staged, touched, fs, drawn) = attempt(&log, &dir, &planted, &EMPTY, None, Some(&replay));
    assert_eq!(staged, Err(Error::Log(log::Error::Invalid)));
    refused_cleanly(&dir, &fs, &touched, drawn);
    let roomy = log::Head {
        tail_length: limit - log::SEAL_FRAME - 118,
        ..full
    };
    assert_eq!(log.e.receive_index(&roomy, &plaintext), Ok(n));
    let roomy = ReceiveHeads {
        e: roomy,
        y: planted.y,
    };
    let (staged, touched, fs, drawn) = attempt(&log, &dir, &roomy, &EMPTY, None, Some(&replay));
    assert_eq!(staged, Err(Error::Log(log::Error::Corrupt)));
    refused_cleanly(&dir, &fs, &touched, drawn);
}
