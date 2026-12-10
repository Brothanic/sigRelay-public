//! STORE-FIX-2 regressions for the log layer (DR-01, 05, 08, 10, SOL-01, SF2-OPUS-01): settle's
//! authenticated tail end and first receive record, the carried MMR peaks an append consumes,
//! and the verified junk eviction read set. Every refusal leaves the files, the tracker and the
//! nonce source untouched.
use super::*;
use crate::fs::model::Op;
use std::cell::Cell;
use std::collections::BTreeMap;

const LIMIT: u32 = 1 << 20;
const HISTORY_SEGMENT: &str = "v0-h-00000000.seg";
const HISTORY_META: &str = "v0-h.meta";
const RECEIVE_META: &str = "v2-e.meta";
const JUNK_META: &str = "v1-j.meta";

/// Every file of the directory, by name.
fn files(fs: &FaultFs) -> BTreeMap<String, Vec<u8>> {
    fs.names()
        .into_iter()
        .map(|n| {
            let data = fs.get(&n).unwrap();
            (n, data)
        })
        .collect()
}

/// No call since `start` could have changed the directory.
fn unmutated_since(fs: &FaultFs, start: u64) -> bool {
    fs.mutation_points().iter().all(|p| *p < start)
}

/// Reads of segment files (frame reads) since `start`.
fn frame_reads_since(fs: &FaultFs, start: u64) -> usize {
    let trace = fs.trace();
    let reads = trace
        .iter()
        .filter(|c| c.index >= start && c.op == Op::Read);
    reads.filter(|c| c.name.ends_with(".seg")).count()
}

/// The byte offset of meta position `position`.
fn meta_offset(position: u64) -> usize {
    (META_HEADER + META_ENTRY * position) as usize
}

/// Appends and syncs one receive frame of `size` admitted bytes (`size - 44` plaintext bytes).
fn receive(log: &Log, fs: &mut FaultFs, rng: &mut Nonces, head: &Head, size: u32) -> Head {
    let p = plaintext(head.n, size as usize - 44);
    let frame = ReceiveFrame {
        plaintext: &p,
        deadline: 1_000 + head.n,
    };
    let y = |_: &FaultFs, _: u64, records: u32| Ok(records);
    let mut t = Touched::default();
    let next = log.append_receive(fs, rng, head, frame, y, &mut t).unwrap();
    t.sync(fs).unwrap();
    next
}

/// Bytes left in a receive tail before the seal reservation.
fn room(head: &Head) -> u32 {
    LIMIT - SEAL_FRAME - head.tail_length
}

/// A `j` log of `frames` largest frames (31 per segment), committed one by one; the segments
/// the window leaves behind are deleted after each commit, as cleanup does.
fn largest_junk(frames: u64) -> (Log, FaultFs, Head) {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(23);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    for i in 0..frames {
        let mut t = Touched::default();
        let p = plaintext(i, 32_790);
        let (next, _) = log
            .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
            .unwrap();
        t.sync(&mut fs).unwrap();
        for name in log.obsolete(&head, &next).unwrap() {
            fs.remove(&name).unwrap();
        }
        fs.sync_dir().unwrap();
        head = next;
    }
    (log, fs, head)
}

/// DR-01: settle step 3 authenticates the final leaf and requires its exact end. One history
/// record of 100 plaintext bytes ends at 264 (120 + 4 + 140). Heads declaring 263, or 265 over a
/// segment that physically holds a 265th byte, are refused at prefix verification: no
/// truncate, no sync, and the segment and meta bytes unchanged.
#[test]
fn settle_refuses_a_tail_length_other_than_the_authenticated_end() {
    let (log, fs, _, head, _) = history(&[100]);
    assert_eq!(head.tail_length, 264);
    for declared in [263u32, 265] {
        let mut f = fs.fork();
        if declared == 265 {
            let mut bytes = f.get(HISTORY_SEGMENT).unwrap();
            bytes.push(0x5a);
            f.put(HISTORY_SEGMENT, &bytes);
            assert_eq!(f.size(HISTORY_SEGMENT).unwrap(), 265);
        }
        let wrong = Head {
            tail_length: declared,
            ..head.clone()
        };
        assert!(wrong.validate(Kind::History).is_ok(), "{declared}");
        let before = files(&f);
        let start = f.calls();
        assert_eq!(
            log.check_prefixes(&f, &wrong),
            Err(Error::Corrupt),
            "{declared}"
        );
        assert_eq!(
            settle(&log, &mut f, &wrong),
            Err(Error::Corrupt),
            "{declared}"
        );
        assert!(unmutated_since(&f, start), "{declared}: a mutating call");
        let trace = f.trace();
        let trimmed = trace
            .iter()
            .any(|c| c.index >= start && matches!(c.op, Op::Truncate | Op::Sync));
        assert!(!trimmed, "{declared}: truncate or sync");
        assert_eq!(files(&f), before, "{declared}: bytes changed");
    }
}

/// DR-01 control: with the true length 264 and a genuinely interrupted append (a torn frame in
/// the segment, its complete meta entry), settle succeeds and trims only that suffix.
#[test]
fn settle_at_the_authenticated_end_trims_only_the_interrupted_suffix() {
    let (log, mut fs, mut rng, head, all) = history(&[100]);
    let committed = files(&fs);
    let mut t = Touched::default();
    log.append(&mut fs, &mut rng, &head, &plaintext(1, 100), &mut t)
        .unwrap();
    let segment = fs.get(HISTORY_SEGMENT).unwrap();
    assert_eq!(segment.len(), 264 + 144);
    fs.put(HISTORY_SEGMENT, &segment[..264 + 50]);
    assert!(fs.get(HISTORY_META).unwrap().len() > committed[HISTORY_META].len());
    settle(&log, &mut fs, &head).unwrap();
    assert_eq!(
        files(&fs),
        committed,
        "exactly the committed prefixes remain"
    );
    verify(&log, &fs, &head, &all);
}

/// DR-05: a receive head whose first live segment is 0 must start at index 0. Two frames in
/// segment zero with first live index 1 fail the scalar check, before any file system call.
#[test]
fn a_first_receive_segment_zero_with_a_later_first_index_is_refused() {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(26);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    for _ in 0..2 {
        head = receive(&log, &mut fs, &mut rng, &head, 144);
    }
    assert_eq!((head.n, head.tail_segment), (2, 0));
    let bad = Head {
        first_live_index: 1,
        ..head.clone()
    };
    assert_eq!(bad.validate(Kind::Receive), Err(Error::Corrupt));
    let mut f = fs.fork();
    let start = f.calls();
    assert_eq!(log.check_prefixes(&f, &bad), Err(Error::Corrupt));
    assert_eq!(settle(&log, &mut f, &bad), Err(Error::Corrupt));
    assert_eq!(log.read(&f, &bad, 1).err(), Some(Error::Corrupt));
    assert_eq!(f.calls(), start, "refused before any call");
    assert_eq!(files(&f), files(&fs));
}

/// A receive log whose segment 0 is sealed and whose tail segment 1 holds two data frames;
/// also returns the index of segment 1's first frame.
fn sealed_and_two() -> (Log, FaultFs, Head, u64) {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(24);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    while head.tail_segment == 0 {
        head = receive(&log, &mut fs, &mut rng, &head, 248);
    }
    // The rollover wrote segment 0's seal and the first data frame of segment 1.
    let first = head.n - 1;
    head = receive(&log, &mut fs, &mut rng, &head, 248);
    assert_eq!(
        (head.first_live_segment, head.tail_segment, head.n),
        (0, 1, first + 2)
    );
    (log, fs, head, first)
}

/// DR-05: a later first live segment whose first live index names its second frame passes the
/// scalar check but fails the authenticated first-leaf check of prefix verification, before
/// any trim or sweep: the old segment 0 is not removed. Naming the segment's real first frame
/// is accepted.
#[test]
fn a_first_receive_index_inside_its_segment_is_refused_before_trim_or_sweep() {
    let (log, fs, head, first) = sealed_and_two();
    let r = log.read(&fs, &head, first).unwrap().unwrap();
    assert_eq!((r.segment, r.offset), (1, SEGMENT_HEADER));
    let bad = Head {
        first_live_segment: 1,
        first_live_index: first + 1,
        ..head.clone()
    };
    assert!(bad.validate(Kind::Receive).is_ok());
    let mut f = fs.fork();
    let before = files(&f);
    let start = f.calls();
    assert_eq!(log.check_prefixes(&f, &bad), Err(Error::Corrupt));
    assert_eq!(settle(&log, &mut f, &bad), Err(Error::Corrupt));
    assert!(unmutated_since(&f, start));
    assert!(f.get("v2-e-00000000.seg").is_some(), "nothing swept");
    assert_eq!(files(&f), before);
    // The real first frame of segment 1 is a legal first live record.
    let good = Head {
        first_live_segment: 1,
        first_live_index: first,
        ..head.clone()
    };
    assert_eq!(log.check_prefixes(&fs, &good), Ok(()));
    assert!(log.read(&fs, &good, first + 1).unwrap().is_some());
}

/// DR-05 control: in `j` the window legitimately starts inside its first segment. 258 largest
/// frames evict three, so frame 3 at offset 120 + 3 × 32,834 of segment 0 is the first live
/// record; settle accepts the head and every live record reads verified.
#[test]
fn a_partial_first_junk_segment_stays_readable() {
    let (log, mut fs, head) = largest_junk(258);
    assert_eq!((head.first_live_segment, head.first_live_index), (0, 3));
    assert_eq!(log.check_prefixes(&fs, &head), Ok(()));
    settle(&log, &mut fs, &head).unwrap();
    let first = log.read(&fs, &head, 3).unwrap().unwrap();
    assert_eq!(
        (first.segment, first.offset),
        (0, SEGMENT_HEADER + 3 * 32_834)
    );
    assert!(log.read(&fs, &head, 2).unwrap().is_none());
    for i in 3..head.n {
        let r = log.read(&fs, &head, i).unwrap().unwrap();
        assert_eq!(
            r.plaintext.as_slice(),
            plaintext(i, 32_790).as_slice(),
            "{i}"
        );
    }
}

/// DR-08: the advance from n = 3 to 4 consumes both old peaks, so the stored digest of the
/// two-leaf peak (position 2) becomes a proof sibling. With only that digest damaged, no read
/// under the old head consults it (the singleton leaf 2 still reads), and the append is Corrupt
/// before any nonce draw, tracker entry or mutation. The intact twin advances.
#[test]
fn a_receive_append_verifies_the_peaks_it_consumes() {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(22);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let mut all = Vec::new();
    for _ in 0..3 {
        all.push(plaintext(head.n, 100));
        head = receive(&log, &mut fs, &mut rng, &head, 144);
    }
    assert_eq!((head.n, mmr::size(2).unwrap() - 1), (3, 2));
    let damaged = fs.fork();
    assert!(damaged.corrupt(RECEIVE_META, meta_offset(2), 1));
    verify(&log, &damaged, &head, &all);
    let incoming = plaintext(3, 100);
    let mut f = damaged.fork();
    let before = files(&f);
    let start = f.calls();
    let mut nonces = Nonces(1 << 40);
    let mut t = Touched::default();
    let frame = ReceiveFrame {
        plaintext: &incoming,
        deadline: 7,
    };
    let y = |_: &FaultFs, _: u64, _: u32| Ok(0);
    let r = log.append_receive(&mut f, &mut nonces, &head, frame, y, &mut t);
    assert_eq!(r.err(), Some(Error::Corrupt));
    assert_eq!(nonces.0, 1 << 40, "no nonce drawn");
    assert!(t.is_empty());
    assert!(unmutated_since(&f, start));
    assert_eq!(files(&f), before);
    verify(&log, &f, &head, &all);
    // The intact twin.
    let next = receive(&log, &mut fs, &mut Nonces(1 << 40), &head, 144);
    all.push(incoming);
    verify(&log, &fs, &next, &all);
}

/// SF2-OPUS-01 over one permanent log. At n = 3 only the stored digest of the two-leaf peak
/// (position 2) is damaged: no proof under the old head uses it, so every record still reads and
/// settle passes. The append to n = 4 makes it a proof sibling, so it is Corrupt before any nonce
/// draw, tracker entry or mutation. The undamaged twin reaches n = 4, settles and reads back.
fn a_permanent_append_verifies_the_peaks_it_consumes(kind: Kind, meta: &str) {
    let log = log(0, kind);
    let mut fs = FaultFs::new(27);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let mut all = Vec::new();
    for i in 0..3 {
        let p = plaintext(i, 100);
        head = commit(&log, &mut fs, &mut rng, &head, &p);
        all.push(p);
    }
    assert_eq!((head.n, mmr::size(2).unwrap() - 1), (3, 2));
    let mut f = fs.fork();
    assert!(f.corrupt(meta, meta_offset(2), 1));
    verify(&log, &f, &head, &all);
    settle(&log, &mut f.fork(), &head).unwrap();
    let incoming = plaintext(3, 100);
    let before = files(&f);
    let start = f.calls();
    let mut nonces = Nonces(1 << 40);
    let mut t = Touched::default();
    let r = log.append(&mut f, &mut nonces, &head, &incoming, &mut t);
    assert_eq!(r.err(), Some(Error::Corrupt));
    assert_eq!(nonces.0, 1 << 40, "no nonce drawn");
    assert!(t.is_empty());
    assert!(unmutated_since(&f, start));
    assert_eq!(files(&f), before);
    verify(&log, &f, &head, &all);
    // The undamaged twin.
    let next = commit(&log, &mut fs, &mut Nonces(1 << 40), &head, &incoming);
    all.push(incoming);
    assert_eq!(next.n, 4);
    settle(&log, &mut fs, &next).unwrap();
    verify(&log, &fs, &next, &all);
}

/// SF2-OPUS-01, history.
#[test]
fn a_history_append_verifies_the_peaks_it_consumes() {
    a_permanent_append_verifies_the_peaks_it_consumes(Kind::History, HISTORY_META);
}

/// SF2-OPUS-01, quarantine.
#[test]
fn a_quarantine_append_verifies_the_peaks_it_consumes() {
    a_permanent_append_verifies_the_peaks_it_consumes(Kind::Quarantine, "v0-q.meta");
}

/// SF2-OPUS-01 control: a full permanent log is Invalid before the carried peaks are read. (The
/// head is built directly over an empty directory, so any read would be Corrupt instead.)
#[test]
fn a_full_permanent_log_is_invalid_before_any_read() {
    for kind in [Kind::History, Kind::Quarantine] {
        let log = log(0, kind);
        let mut fs = FaultFs::new(28);
        let head = Head {
            n: MAX_RECORDS,
            tail_length: 4_096,
            peaks: vec![[0; 32]],
            ..Head::default()
        };
        assert!(head.validate(kind).is_ok());
        let mut nonces = Nonces(0);
        let mut t = Touched::default();
        let r = log.append(&mut fs, &mut nonces, &head, b"one more", &mut t);
        assert_eq!(r.err(), Some(Error::Invalid));
        assert_eq!((fs.calls(), nonces.0), (0, 0));
        assert!(t.is_empty());
    }
}

/// A receive log whose tail has 150 bytes left before the seal reservation, at a leaf count
/// n = 2 (mod 8): a smallest frame still fits, a largest one rolls over.
fn short_of_rollover() -> (Log, FaultFs, Head) {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(25);
    let mut rng = Nonces(0);
    let mut head = receive(&log, &mut fs, &mut rng, &Head::default(), 248);
    while room(&head) >= 2_248 {
        head = receive(&log, &mut fs, &mut rng, &head, 248);
    }
    // 2,000 <= room < 2,248: spread room - 150 over 9..=16 frames of 116..=234 bytes.
    let mut k = 9u64;
    while (head.n + k) % 8 != 2 {
        k += 1;
    }
    let k = k as u32;
    let total = room(&head) - 150;
    for i in 0..k {
        let size = total / k + u32::from(i < total % k);
        head = receive(&log, &mut fs, &mut rng, &head, size);
    }
    assert_eq!((room(&head), head.n % 8, head.tail_segment), (150, 2, 0));
    (log, fs, head)
}

/// DR-08: at n = 2 (mod 8) a rollover's seal leaves the two-leaf peak alone and its second
/// leaf consumes it. With only that peak's stored digest damaged, a one-leaf append still
/// succeeds, but the two-leaf rollover is Corrupt before the seal counter is asked, a nonce is
/// drawn or anything is written. The intact twin rolls over and every boundary record reads.
#[test]
fn a_rollover_verifies_a_peak_consumed_only_by_its_second_leaf() {
    let (log, mut fs, head) = short_of_rollover();
    let position = mmr::size(head.n).unwrap() - 1;
    let damaged = fs.fork();
    assert!(damaged.corrupt(RECEIVE_META, meta_offset(position), 1));
    let big = plaintext(head.n, 204);
    let mut f = damaged.fork();
    let before = files(&f);
    let start = f.calls();
    let mut nonces = Nonces(1 << 40);
    let mut t = Touched::default();
    let asked = Cell::new(false);
    let frame = ReceiveFrame {
        plaintext: &big,
        deadline: 7,
    };
    let y = |_: &FaultFs, _: u64, _: u32| {
        asked.set(true);
        Ok(0)
    };
    let r = log.append_receive(&mut f, &mut nonces, &head, frame, y, &mut t);
    assert_eq!(r.err(), Some(Error::Corrupt));
    assert!(!asked.get(), "the seal counter is not asked");
    assert_eq!(nonces.0, 1 << 40, "no nonce drawn");
    assert!(t.is_empty());
    assert!(unmutated_since(&f, start));
    assert_eq!(files(&f), before);
    // One leaf does not consume that peak: the same damage does not stop it.
    let mut f = damaged.fork();
    let small = plaintext(head.n, 1);
    let one = receive(&log, &mut f, &mut Nonces(1 << 40), &head, 45);
    assert_eq!((one.n, one.tail_segment), (head.n + 1, 0));
    assert_eq!(
        log.read(&f, &one, head.n)
            .unwrap()
            .unwrap()
            .plaintext
            .as_slice(),
        small.as_slice()
    );
    // The intact twin rolls over.
    let mut t = Touched::default();
    let frame = ReceiveFrame {
        plaintext: &big,
        deadline: 7,
    };
    let y = |_: &FaultFs, _: u64, records: u32| Ok(records);
    let next = log
        .append_receive(&mut fs, &mut Nonces(1 << 40), &head, frame, y, &mut t)
        .unwrap();
    t.sync(&mut fs).unwrap();
    assert_eq!((next.n, next.tail_segment), (head.n + 2, 1));
    let seal = log.read(&fs, &next, head.n).unwrap().unwrap();
    let seal = Seal::decode(&seal.plaintext).unwrap();
    assert_eq!((seal.segment, seal.first_index), (0, 0));
    let data = log.read(&fs, &next, head.n + 1).unwrap().unwrap();
    assert_eq!(
        (data.segment, data.offset, data.plaintext.as_slice()),
        (1, SEGMENT_HEADER, big.as_slice())
    );
    for i in [0, head.n - 2, head.n - 1] {
        assert!(log.read(&fs, &next, i).unwrap().is_some(), "{i}");
    }
}

/// SOL-01: at 511 largest junk frames the next append merges all nine peaks. Damaging only the
/// stored digest of the 256-leaf peak (meta position 510) leaves the live leaves 256 and 257
/// readable, but one more largest frame is Corrupt with no nonce draw, an empty tracker, no
/// mutating call, no frame read and byte-identical files. The intact twin's 512-leaf successor
/// starts at 257 after exactly two frame reads (the evictee and the first survivor), and 257
/// and 511 read verified.
#[test]
fn a_junk_append_verifies_every_carried_peak_before_writing() {
    let (log, mut fs, head) = largest_junk(511);
    assert_eq!(
        (head.n, head.first_live_index, head.peaks.len()),
        (511, 256, 9)
    );
    let position = mmr::size(256).unwrap() - 1;
    assert_eq!(position, 510);
    let damaged = fs.fork();
    assert!(damaged.corrupt(JUNK_META, meta_offset(position), 1));
    for i in [256, 257, 510] {
        let r = log.read(&damaged, &head, i).unwrap().unwrap();
        assert_eq!(
            r.plaintext.as_slice(),
            plaintext(i, 32_790).as_slice(),
            "{i}"
        );
    }
    let incoming = plaintext(511, 32_790);
    let mut f = damaged.fork();
    drop(damaged);
    let before = files(&f);
    let start = f.calls();
    let mut nonces = Nonces(1 << 40);
    let mut t = Touched::default();
    let r = log.append_junk(&mut f, &mut nonces, &head, &incoming, &mut t);
    assert_eq!(r.err(), Some(Error::Corrupt));
    assert_eq!(nonces.0, 1 << 40, "no nonce drawn");
    assert!(t.is_empty());
    assert!(unmutated_since(&f, start));
    assert_eq!(
        frame_reads_since(&f, start),
        0,
        "refused before the window reads"
    );
    assert_eq!(files(&f), before);
    drop(f);
    // The intact twin.
    let start = fs.calls();
    let mut t = Touched::default();
    let (next, evicted) = log
        .append_junk(&mut fs, &mut Nonces(1 << 40), &head, &incoming, &mut t)
        .unwrap();
    assert_eq!(frame_reads_since(&fs, start), 2);
    t.sync(&mut fs).unwrap();
    assert_eq!(
        (next.n, next.first_live_index, evicted, next.peaks.len()),
        (512, 257, 1, 1)
    );
    assert!(log.read(&fs, &next, 256).unwrap().is_none());
    for (i, want) in [(257, plaintext(257, 32_790)), (511, incoming)] {
        let r = log.read(&fs, &next, i).unwrap().unwrap();
        assert_eq!(r.plaintext.as_slice(), want.as_slice(), "{i}");
    }
}

/// The exact-cap window of `review::one_junk_append_does_at_most_492_verified_reads`: 600
/// smallest frames, 254 largest and one of 8,528 plaintext bytes, 8 MiB admitted in all.
fn exact_window() -> (Log, FaultFs, Head) {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(14);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let mut sizes = vec![23; 600];
    sizes.extend([32_790; 254]);
    sizes.push(8_528);
    for (i, len) in sizes.iter().enumerate() {
        let mut t = Touched::default();
        let p = plaintext(i as u64, *len);
        head = log
            .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
            .unwrap()
            .0;
        t.sync(&mut fs).unwrap();
    }
    (log, fs, head)
}

/// DR-10: a largest frame on the full window evicts records 0..491 and keeps 491 as the first
/// survivor. An unreadable oldest evictee, and separately an unreadable first survivor, make
/// the append Corrupt with no nonce draw, an empty tracker, no mutating call and unchanged
/// segment and meta bytes. The intact window evicts 491 and reads the survivor.
#[test]
fn junk_eviction_verifies_the_oldest_evictee_and_the_first_survivor_first() {
    let (log, mut fs, head) = exact_window();
    assert_eq!(
        (head.aux1, head.aux2, head.first_live_index),
        (JUNK_WINDOW, 0, 0)
    );
    let incoming = plaintext(9_999, 32_790);
    for (what, index) in [("oldest evictee", 0), ("first survivor", 491)] {
        let target = log.read(&fs, &head, index).unwrap().unwrap();
        let name = log.scope().segment_name(target.segment).unwrap();
        let mut f = fs.fork();
        assert!(f.corrupt(&name, target.offset as usize + 8, 1), "{what}");
        let before = files(&f);
        let start = f.calls();
        let mut nonces = Nonces(1 << 40);
        let mut t = Touched::default();
        let r = log.append_junk(&mut f, &mut nonces, &head, &incoming, &mut t);
        assert_eq!(r.err(), Some(Error::Corrupt), "{what}");
        assert_eq!(nonces.0, 1 << 40, "{what}: no nonce drawn");
        assert!(t.is_empty(), "{what}");
        assert!(unmutated_since(&f, start), "{what}");
        assert_eq!(files(&f), before, "{what}");
    }
    let mut t = Touched::default();
    let (next, evicted) = log
        .append_junk(&mut fs, &mut Nonces(1 << 40), &head, &incoming, &mut t)
        .unwrap();
    t.sync(&mut fs).unwrap();
    assert_eq!((evicted, next.first_live_index), (491, 491));
    let survivor = log.read(&fs, &next, 491).unwrap().unwrap();
    assert_eq!(survivor.plaintext.as_slice(), plaintext(491, 23).as_slice());
    assert!(log.read(&fs, &next, 490).unwrap().is_none());
}
