//! Crash and failure injection at every write, sync, rename and delete point of an append, a
//! rollover, a seal, the `j` window and cleanup (§1.10, §1.11, §1.14, §7). The root is not in
//! C4: a test holds it. It may name the old head until every touched file is synced, and from
//! then on either head (the rename comes after those syncs).
use super::*;
use crate::fs::model::Effect;
use crate::fs::FsError;

const MODES: [(Crash, u64); 5] = [
    (Crash::Drop, 0),
    (Crash::Keep, 0),
    (Crash::Random, 1),
    (Crash::Random, 2),
    (Crash::Random, 3),
];
const ERRORS: [FsError; 3] = [FsError::Io, FsError::StorageFull, FsError::Unavailable];
const EFFECTS: [Effect; 3] = [Effect::None, Effect::Torn, Effect::Full];

/// One mutation under test: from `head`, write and sync; returns the new head.
type Step = fn(&Log, &mut FaultFs, &Head) -> Result<Head, Error>;
/// The write of a step, before its sync: it records what it touched in the tracker.
type Write = fn(&Log, &mut FaultFs, &Head, &mut Touched) -> Result<Head, Error>;
/// Checks a recovered log after settle.
type Check = fn(&Log, &mut FaultFs, &Head);

fn nonces() -> Nonces {
    Nonces(1 << 40)
}

/// The mutation points of `step` from `base`, relative to its first call, and its result.
fn dry_run(log: &Log, base: &FaultFs, head: &Head, step: Step) -> (Vec<u64>, u64, Head) {
    let mut f = base.fork();
    let start = f.calls();
    let next = step(log, &mut f, head).unwrap();
    let points = f
        .mutation_points()
        .into_iter()
        .filter(|p| *p >= start)
        .map(|p| p - start);
    (points.collect(), f.calls() - start, next)
}

/// Settle must succeed with `head`, leave only named files of this log, and keep it usable.
fn recovers(log: &Log, fs: &mut FaultFs, head: &Head, check: Check) {
    settle(log, fs, head).unwrap();
    let named = log.named(head).unwrap().collect::<Vec<_>>();
    for name in fs.names() {
        assert!(named.contains(&name), "orphan {name} survived settle");
    }
    check(log, fs, head);
}

/// Power cut after every mutation point (and before the first call), in every crash mode, then
/// a second power cut at every mutation point of the settle that follows.
fn every_crash(log: &Log, base: &FaultFs, old: &Head, step: Step, check: Check) {
    let (points, total, new) = dry_run(log, base, old, step);
    assert!(!points.is_empty());
    let cuts = std::iter::once(None).chain(points.iter().map(|p| Some(*p)));
    for cut in cuts {
        for (mode, seed) in MODES {
            let mut f = base.fork();
            f.reseed(seed);
            match cut {
                None => f.power_off(),
                Some(p) => f.power_off_after(f.calls() + p),
            }
            let done = step(log, &mut f, old).is_ok();
            assert_eq!(done, cut == Some(total - 1), "cut {cut:?}");
            f.reboot(mode);
            let mut heads = vec![old.clone()];
            if done {
                heads.push(new.clone());
            }
            for head in &heads {
                recovers(log, &mut f.fork(), head, check);
                second_crash(log, &f, head, mode, check);
            }
        }
    }
}

/// A power cut at every mutation point of settle itself, then settle again.
fn second_crash(log: &Log, crashed: &FaultFs, head: &Head, mode: Crash, check: Check) {
    let mut probe = crashed.fork();
    let start = probe.calls();
    settle(log, &mut probe, head).unwrap();
    let points: Vec<u64> = probe
        .mutation_points()
        .into_iter()
        .filter(|p| *p >= start)
        .collect();
    for p in points {
        let mut f = crashed.fork();
        f.power_off_after(p);
        assert!(settle(log, &mut f, head).is_err() || f.calls() == p + 1);
        f.reboot(mode);
        recovers(log, &mut f, head, check);
    }
}

/// Write, then sync what was touched.
fn synced(log: &Log, fs: &mut FaultFs, head: &Head, write: Write) -> Result<Head, Error> {
    let mut t = Touched::default();
    let next = write(log, fs, head, &mut t)?;
    t.sync(fs)?;
    Ok(next)
}

/// The tracker a failed write returns must cover what it changed (ST-ASTRA-01): every file
/// whose live bytes differ from `base`, and a directory sync for every new name. A non-empty
/// tracker is what sets the account's settle requirement. Returns the violations.
fn uncovered(t: &Touched, base: &FaultFs, f: &FaultFs, at: &str) -> Vec<String> {
    let mut missed = Vec::new();
    for name in f.names() {
        let before = base.get(&name);
        if f.get(&name) != before && !t.files().any(|n| n == name) {
            missed.push(format!("{at}: {name} changed untracked"));
        }
        if before.is_none() && !t.created_any() {
            missed.push(format!("{at}: {name} created untracked"));
        }
    }
    missed
}

/// Every call of `write` and its sync fails in turn with each error and effect, without a power
/// loss. Before any cleanup, a failed write's tracker covers its effects. Settle with the old
/// head, the authoritative root, then recovers the live directory; there, a retry of the same
/// write commits the same head as an undisturbed run, and a later append still works.
fn every_failure(log: &Log, base: &FaultFs, old: &Head, write: Write, check: Check) {
    let mut probe = base.fork();
    let start = probe.calls();
    let new = synced(log, &mut probe, old, write).unwrap();
    let total = probe.calls() - start;
    let mut missed = Vec::new();
    for k in 0..total {
        for error in ERRORS {
            for effect in EFFECTS {
                let at = format!("call {k} {error:?} {effect:?}");
                let mut f = base.fork();
                f.reseed(k);
                f.fail_at(f.calls() + k, error, effect);
                let mut t = Touched::default();
                match write(log, &mut f, old, &mut t) {
                    Err(_) => missed.extend(uncovered(&t, base, &f, &at)),
                    Ok(_) => assert!(t.sync(&mut f).is_err(), "{at}"),
                }
                settle(log, &mut f, old).unwrap();
                recovers(log, &mut f.fork(), old, check);
                let retried = synced(log, &mut f, old, write).unwrap();
                assert_eq!(retried, new, "{at}: retry");
                check(log, &mut f, &retried);
            }
        }
    }
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}

fn history_write(log: &Log, fs: &mut FaultFs, head: &Head, t: &mut Touched) -> Result<Head, Error> {
    log.append(fs, &mut nonces(), head, b"crash-tested record", t)
}
fn history_step(log: &Log, fs: &mut FaultFs, head: &Head) -> Result<Head, Error> {
    synced(log, fs, head, history_write)
}

/// The base's records are `plaintext(i, 10 + i)`; later ones are the step's.
fn history_check(log: &Log, fs: &mut FaultFs, head: &Head) {
    check_from(log, fs, head, 3);
}
fn fresh_check(log: &Log, fs: &mut FaultFs, head: &Head) {
    check_from(log, fs, head, 0);
}
fn check_from(log: &Log, fs: &mut FaultFs, head: &Head, base: u64) {
    for i in 0..head.n {
        let r = log.read(fs, head, i).unwrap().unwrap();
        let want = if i < base {
            plaintext(i, 10 + i as usize)
        } else {
            b"crash-tested record".to_vec()
        };
        assert_eq!(r.plaintext.as_slice(), want.as_slice());
    }
    let next = commit(log, fs, &mut Nonces(1 << 41), head, b"after recovery");
    let r = log.read(fs, &next, head.n).unwrap().unwrap();
    assert_eq!(r.plaintext.as_slice(), b"after recovery");
}

#[test]
fn history_appends_survive_every_crash_and_failure() {
    let (log, fs, _, head, _) = history(&[10, 11, 12]);
    every_crash(&log, &fs, &head, history_step, history_check);
    // An append to existing files: the segment, then the meta file.
    every_failure(&log, &fs, &head, history_write, history_check);
}

#[test]
fn first_history_append_survives_every_crash_and_failure() {
    // The very first append creates both files and syncs the directory.
    let log = log(0, Kind::History);
    let empty = FaultFs::new(5);
    every_crash(&log, &empty, &Head::default(), history_step, fresh_check);
    every_failure(&log, &empty, &Head::default(), history_write, fresh_check);
}

fn receive_write(log: &Log, fs: &mut FaultFs, head: &Head, t: &mut Touched) -> Result<Head, Error> {
    let frame = ReceiveFrame {
        plaintext: &[1; 204],
        deadline: 77,
    };
    let y = |_: &FaultFs, _: u64, records: u32| Ok(records.saturating_mul(2));
    log.append_receive(fs, &mut nonces(), head, frame, y, t)
}
fn receive_step(log: &Log, fs: &mut FaultFs, head: &Head) -> Result<Head, Error> {
    synced(log, fs, head, receive_write)
}

/// At least the 23-byte junk record minimum.
const AGAIN: &[u8] = b"again, after the recovery";

/// Samples the live records (all of them would be slow in debug builds), then appends.
fn sampled_check(log: &Log, fs: &mut FaultFs, head: &Head) {
    let first = head.first_live_index;
    let last = head.n.saturating_sub(3);
    for i in [first, first + 1, last, last + 1, last + 2] {
        if i < head.n {
            assert!(log.read(fs, head, i).unwrap().is_some(), "record {i}");
        }
    }
    let mut t = Touched::default();
    let next = match log.scope().kind {
        Kind::Receive => {
            let frame = ReceiveFrame {
                plaintext: AGAIN,
                deadline: 1,
            };
            let y = |_: &FaultFs, _: u64, _: u32| Ok(0);
            log.append_receive(fs, &mut Nonces(1 << 41), head, frame, y, &mut t)
        }
        _ => log
            .append_junk(fs, &mut Nonces(1 << 41), head, AGAIN, &mut t)
            .map(|r| r.0),
    };
    let next = next.unwrap();
    t.sync(fs).unwrap();
    let r = log.read(fs, &next, next.n - 1).unwrap().unwrap();
    assert_eq!(r.plaintext.as_slice(), AGAIN);
}

/// An `e` log whose next 204-byte frame no longer fits with the seal reservation.
fn full_receive_log() -> (Log, FaultFs, Head) {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(6);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    while head.n == 0 || head.tail_length + 248 + 73 <= 1 << 20 {
        let mut t = Touched::default();
        let frame = ReceiveFrame {
            plaintext: &plaintext(head.n, 204),
            deadline: 1000 + head.n,
        };
        let y = |_: &FaultFs, _: u64, _: u32| Ok(0);
        head = log
            .append_receive(&mut fs, &mut rng, &head, frame, y, &mut t)
            .unwrap();
        t.sync(&mut fs).unwrap();
    }
    assert_eq!(head.tail_segment, 0);
    (log, fs, head)
}

#[test]
fn receive_seal_and_rollover_survive_every_crash_and_failure() {
    let (log, fs, head) = full_receive_log();
    let (_, _, next) = dry_run(&log, &fs, &head, receive_step);
    assert_eq!(
        (next.tail_segment, next.n),
        (1, head.n + 2),
        "the step seals and rolls over"
    );
    every_crash(&log, &fs, &head, receive_step, sampled_check);
    every_failure(&log, &fs, &head, receive_write, sampled_check);
}

/// SF-ASTRA-01: a rollover needs two record slots, the seal and the frame. An accepted `e` head
/// with one slot left (`n = MAX_RECORDS - 1`, a tail with no room for the frame and its seal
/// reservation) is Invalid before any file system call or nonce draw, with an empty tracker. With
/// two slots left the same head shape passes admission and goes on to authenticate the tail (here
/// against an empty directory, so Corrupt after reading).
#[test]
fn receive_rollover_admits_both_records_first() {
    let log = log(2, Kind::Receive);
    let at = |n: u64| Head {
        n,
        tail_segment: 5,
        tail_length: (1 << 20) - SEAL_FRAME,
        first_live_segment: 5,
        first_live_index: n - 1,
        aux1: 1000,
        aux2: 0,
        peaks: vec![[7; 32]; n.count_ones() as usize],
    };
    let frame = ReceiveFrame {
        plaintext: &[1; 204],
        deadline: 77,
    };
    for (n, admitted) in [(MAX_RECORDS - 1, false), (MAX_RECORDS - 2, true)] {
        let head = at(n);
        head.validate(Kind::Receive).unwrap();
        let mut fs = FaultFs::new(9);
        let calls = fs.calls();
        let mut draws = Nonces(1 << 43);
        let mut asked = false;
        let y = |_: &FaultFs, _: u64, _: u32| {
            asked = true;
            Ok(0)
        };
        let mut t = Touched::default();
        let result = log.append_receive(&mut fs, &mut draws, &head, frame, y, &mut t);
        let want = if admitted {
            Error::Corrupt
        } else {
            Error::Invalid
        };
        assert_eq!(result.err(), Some(want), "receive rollover at n = {n}");
        assert_eq!(fs.calls() > calls, admitted, "file system calls at n = {n}");
        assert!(!asked, "no y_written callback at n = {n}");
        assert_eq!(draws.0, 1 << 43, "no nonce drawn at n = {n}");
        assert!(t.is_empty(), "empty tracker at n = {n}");
        assert!(fs.names().is_empty(), "no file at n = {n}");
    }
}

/// A `j` log whose next largest frame both moves the window and rolls the tail over.
fn full_junk_log() -> (Log, FaultFs, Head) {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(7);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    loop {
        let room = (1u32 << 20) - head.tail_length;
        let live = head.aux1 - head.aux2;
        if head.n > 0 && room < 32_834 && live + 32_834 > JUNK_WINDOW {
            break;
        }
        let mut t = Touched::default();
        let p = plaintext(head.n, 32_790);
        head = log
            .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
            .unwrap()
            .0;
        t.sync(&mut fs).unwrap();
    }
    (log, fs, head)
}

fn junk_write(log: &Log, fs: &mut FaultFs, head: &Head, t: &mut Touched) -> Result<Head, Error> {
    let p = [9; 32_790];
    log.append_junk(fs, &mut nonces(), head, &p, t).map(|r| r.0)
}
fn junk_step(log: &Log, fs: &mut FaultFs, head: &Head) -> Result<Head, Error> {
    synced(log, fs, head, junk_write)
}

#[test]
fn junk_window_appends_survive_every_crash_and_failure() {
    let (log, fs, head) = full_junk_log();
    let (_, _, next) = dry_run(&log, &fs, &head, junk_step);
    assert!(
        next.first_live_index > head.first_live_index,
        "the step moves the window"
    );
    assert_eq!(
        next.tail_segment,
        head.tail_segment + 1,
        "the step also rolls over"
    );
    every_crash(&log, &fs, &head, junk_step, sampled_check);
    every_failure(&log, &fs, &head, junk_write, sampled_check);
}

/// Cleanup after a durable root (§1.10 step 7): deleting what only the old head named. A power
/// cut at every delete or directory sync leaves files that the next settle removes.
#[test]
fn cleanup_survives_every_crash() {
    let (log, base, head) = full_junk_log();
    let mut fs = base.fork();
    let mut new = junk_step(&log, &mut fs, &head).unwrap();
    // Push the window past segment 0 so that cleanup has something to delete.
    while new.first_live_segment == 0 {
        new = junk_step(&log, &mut fs, &new).unwrap();
    }
    let obsolete = log.obsolete(&head, &new).unwrap().collect::<Vec<_>>();
    assert_eq!(obsolete, vec!["v1-j-00000000.seg".to_owned()]);
    let start = fs.calls();
    // From a cut before the first delete to a cut after the directory sync.
    for cut in 0..=obsolete.len() as u64 + 1 {
        for (mode, seed) in MODES {
            let mut f = fs.fork();
            f.reseed(seed);
            f.power_off_after(start + cut - 1);
            let _ = obsolete
                .iter()
                .try_for_each(|n| f.remove(n))
                .and_then(|()| f.sync_dir());
            f.reboot(mode);
            recovers(&log, &mut f, &new, sampled_check);
            assert!(f.get("v1-j-00000000.seg").is_none());
        }
    }
}

/// ST-ASTRA-02: the cumulative `j` total is checked before anything is written. A head whose
/// counters sit near the top of the u64 range, with a valid window, passes the validator. The
/// append that lands exactly on `u64::MAX` commits; one byte more is Invalid with no file system
/// call, no nonce drawn, an empty tracker and every file byte unchanged.
#[test]
fn junk_total_overflow_is_write_free() {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(8);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    for i in 0..3 {
        let mut t = Touched::default();
        let p = plaintext(i, 100);
        head = log
            .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
            .unwrap()
            .0;
        t.sync(&mut fs).unwrap();
    }
    let p = plaintext(9, 100);
    // The frame's admitted size: `4 + L`, with `L` = plaintext and 40 bytes of nonce and tag.
    let room = u64::MAX - head.aux1 - (4 + 40 + 100);
    let shifted = |delta: u64| Head {
        aux1: head.aux1 + delta,
        aux2: head.aux2 + delta,
        ..head.clone()
    };

    let over = shifted(room + 1);
    over.validate(Kind::Junk).unwrap();
    let mut f = fs.fork();
    let before: Vec<_> = f.names().into_iter().map(|n| (f.get(&n), n)).collect();
    let calls = f.calls();
    let mut draws = Nonces(1 << 42);
    let mut t = Touched::default();
    let result = log.append_junk(&mut f, &mut draws, &over, &p, &mut t);
    assert_eq!(result.err(), Some(Error::Invalid));
    assert_eq!(f.calls(), calls, "no file system call");
    assert_eq!(draws.0, 1 << 42, "no nonce drawn");
    assert!(t.is_empty());
    let after: Vec<_> = f.names().into_iter().map(|n| (f.get(&n), n)).collect();
    assert_eq!(after, before, "no file byte changed");

    let exact = shifted(room);
    let mut t = Touched::default();
    let (next, evicted) = log
        .append_junk(&mut f, &mut draws, &exact, &p, &mut t)
        .unwrap();
    t.sync(&mut f).unwrap();
    assert_eq!((next.aux1, next.n, evicted), (u64::MAX, 4, 0));
    assert_eq!(draws.0, (1 << 42) + 1);
    let r = log.read(&f, &next, 3).unwrap().unwrap();
    assert_eq!(r.plaintext.as_slice(), p.as_slice());
}
