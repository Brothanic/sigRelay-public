//! Round-2 regressions from the independent review of C3a and C4 (private review record review-impl-a.md). Each test
//! failed on 2f4888f8 and passes after its fix; the red runs are kept in the lane's logs.
use super::*;
use crate::fs::model::{Effect, Op};
use crate::fs::FsError;
use std::cell::Cell;

/// The index of the `nth` (from 0) call of `op` on `name` while `run` executes on a fork of `fs`,
/// or `None` when the current implementation makes no such call.
fn call_of(
    fs: &FaultFs,
    op: Op,
    name: &str,
    nth: usize,
    run: impl FnOnce(&mut FaultFs),
) -> Option<u64> {
    let mut f = fs.fork();
    let start = f.calls();
    run(&mut f);
    let calls = f
        .trace()
        .into_iter()
        .filter(|c| c.index >= start && c.op == op && c.name == name);
    calls.map(|c| c.index).nth(nth)
}

/// A `j` log of `frames` largest frames (31 per segment), committed one by one.
fn junk_segments(frames: u64) -> (Log, FaultFs, Head) {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(11);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    for i in 0..frames {
        let mut t = Touched::default();
        let p = plaintext(i, 32_790);
        head = log
            .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
            .unwrap()
            .0;
        t.sync(&mut fs).unwrap();
    }
    (log, fs, head)
}

fn no_mutation_since(fs: &FaultFs, start: u64) -> bool {
    fs.mutation_points().iter().all(|p| *p < start)
}

/// SI-A-ASTRA-01: a short sealed segment hidden by an in-range, understated meta entry.
#[test]
fn settle_refuses_a_short_sealed_segment_with_understated_metadata() {
    let (log, fs, head) = junk_segments(70);
    assert_eq!((head.first_live_segment, head.tail_segment), (0, 2));
    // Leaf 30 ends segment 0. Drop its frame from the file and point its entry at offset 120.
    let segment = fs.get("v1-j-00000000.seg").unwrap();
    let cut = segment.len() - 32_834;
    let mut f = fs.fork();
    f.put("v1-j-00000000.seg", &segment[..cut]);
    let mut meta = f.get("v1-j.meta").unwrap();
    let at = 128 + 48 * mmr::size(30).unwrap() as usize + 36;
    meta[at..at + 4].copy_from_slice(&120u32.to_be_bytes());
    f.put("v1-j.meta", &meta);
    let start = f.calls();
    assert_eq!(settle(&log, &mut f, &head), Err(Error::Corrupt));
    assert!(no_mutation_since(&f, start), "refused before any mutation");
    assert_eq!(f.get("v1-j-00000000.seg").unwrap().len(), cut);
}

/// SI-A-ASTRA-01: a sealed segment never legitimately grows after its seal or last frame.
#[test]
fn settle_refuses_bytes_after_a_sealed_segment_end() {
    let (log, fs, head) = junk_segments(70);
    let mut f = fs.fork();
    let mut segment = f.get("v1-j-00000001.seg").unwrap();
    segment.extend_from_slice(&[7; 100]);
    f.put("v1-j-00000001.seg", &segment);
    let start = f.calls();
    assert_eq!(settle(&log, &mut f, &head), Err(Error::Corrupt));
    assert!(no_mutation_since(&f, start));
    assert_eq!(
        f.get("v1-j-00000001.seg").unwrap(),
        segment,
        "nothing trimmed"
    );
}

/// SI-A-ASTRA-02: a rollover with two live segments and a search boundary shifted by a forged
/// segment field must not write an authentic seal with a wrong first index.
#[test]
fn rollover_verifies_the_tail_boundary_before_writing() {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(12);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    while head.tail_segment < 1 || head.tail_length + 248 + 73 <= 1 << 20 {
        let mut t = Touched::default();
        let p = plaintext(head.n, 204);
        let frame = ReceiveFrame {
            plaintext: &p,
            deadline: 1_000 + head.n,
        };
        let y = |_: &FaultFs, _: u64, _: u32| Ok(0);
        head = log
            .append_receive(&mut fs, &mut rng, &head, frame, y, &mut t)
            .unwrap();
        t.sync(&mut fs).unwrap();
    }
    assert_eq!((head.first_live_segment, head.tail_segment), (0, 1));
    // All but the last ten leaves of segment 1 claim segment 0. A sealed segment's bounds accept
    // each, and the search for segment 0's end moves past its seal.
    let seal = log.last_leaf_of(&fs, &head, 0).unwrap();
    let mut f = fs.fork();
    let mut meta = f.get("v2-e.meta").unwrap();
    for leaf in seal + 1..head.n - 10 {
        let at = 128 + 48 * mmr::size(leaf).unwrap() as usize + 32;
        meta[at..at + 4].copy_from_slice(&0u32.to_be_bytes());
    }
    f.put("v2-e.meta", &meta);
    let shifted = log.last_leaf_of(&f, &head, 0).unwrap();
    assert!(shifted > seal, "the shifted boundary");
    let asked = Cell::new(false);
    let start = f.calls();
    let frame = ReceiveFrame {
        plaintext: &[1; 204],
        deadline: 5,
    };
    let y = |_: &FaultFs, _: u64, _: u32| {
        asked.set(true);
        Ok(0)
    };
    let mut t = Touched::default();
    let r = log.append_receive(&mut f, &mut Nonces(1 << 40), &head, frame, y, &mut t);
    assert_eq!(r.err(), Some(Error::Corrupt));
    assert!(!asked.get(), "the counter is not asked");
    assert!(no_mutation_since(&f, start), "neither frame is written");
}

/// Two committed history records and one more appended and synced, but not committed.
fn synced_suffix() -> (Log, FaultFs, Head) {
    let (log, mut fs, mut rng, head, _) = history(&[10, 20]);
    let mut t = Touched::default();
    log.append(&mut fs, &mut rng, &head, b"uncommitted, synced", &mut t)
        .unwrap();
    t.sync(&mut fs).unwrap();
    (log, fs, head)
}

/// SI-A-ASTRA-03: a trim that failed after taking effect, then succeeded on retry, must have made
/// the shorter tail and meta durable.
#[test]
fn a_retried_trim_makes_the_shorter_files_durable() {
    for name in ["v0-h-00000000.seg", "v0-h.meta"] {
        for (op, effect) in [(Op::Truncate, Effect::Full), (Op::Sync, Effect::None)] {
            let (log, fs, head) = synced_suffix();
            let committed = if name.ends_with(".seg") {
                u64::from(head.tail_length)
            } else {
                meta_len(head.n).unwrap()
            };
            let run = |f: &mut FaultFs| settle(&log, f, &head).unwrap();
            let k = call_of(&fs, op, name, 0, run).unwrap();
            let mut f = fs.fork();
            f.fail_at(k, FsError::Io, effect);
            assert!(settle(&log, &mut f, &head).is_err(), "{name} {op:?}");
            settle(&log, &mut f, &head).unwrap();
            f.reboot(Crash::Drop);
            let durable = f.get(name).unwrap().len() as u64;
            assert_eq!(durable, committed, "{name} {op:?}");
        }
    }
}

/// SI-A-ASTRA-04: the junk record minimum (67 admitted bytes) is enforced.
#[test]
fn junk_frames_below_the_record_minimum_are_refused() {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(13);
    let mut rng = Nonces(0);
    let mut t = Touched::default();
    let r = log.append_junk(&mut fs, &mut rng, &Head::default(), &[0; 22], &mut t);
    assert_eq!(r.err(), Some(Error::Invalid));
    assert!(fs.names().is_empty() && t.is_empty());
    let (head, _) = log
        .append_junk(&mut fs, &mut rng, &Head::default(), &[0; 23], &mut t)
        .unwrap();
    assert_eq!(head.tail_length, 120 + 67);
}

/// SI-A-ASTRA-04: the worst case, a full window of minimum frames followed by a largest frame,
/// evicts 491 frames and does 492 verified reads.
#[test]
fn one_junk_append_does_at_most_492_verified_reads() {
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
    assert_eq!((head.aux1, head.first_live_index), (JUNK_WINDOW, 0));
    let start = fs.calls();
    let mut t = Touched::default();
    let p = plaintext(9_999, 32_790);
    let (next, evicted) = log
        .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
        .unwrap();
    assert_eq!(evicted, 491);
    assert_eq!(next.aux1 - next.aux2, JUNK_WINDOW - 63);
    let trace = fs.trace();
    let frame_reads = trace
        .iter()
        .filter(|c| c.index >= start && c.op == Op::Read);
    let frame_reads = frame_reads.filter(|c| c.name.ends_with(".seg")).count();
    assert_eq!(frame_reads, 492);
}

/// SI-A-ASTRA-05: an injected error on the probe of an absent next segment is not absence.
#[test]
fn an_io_error_probing_the_absent_next_segment_is_not_absence() {
    let (log, fs, _, head, _) = history(&[10, 20]);
    let run = |f: &mut FaultFs| log.tripwire(f, &head).unwrap();
    let k = call_of(&fs, Op::Size, "v0-h-00000001.seg", 0, run).unwrap();
    let f = fs.fork();
    f.fail_at(k, FsError::Io, Effect::None);
    assert_eq!(log.tripwire(&f, &head), Err(Error::Fs(FsError::Io)));
}

/// SI-A-ASTRA-06: every committed header byte is checked; a torn uncommitted file stays an
/// orphan that settle removes.
#[test]
fn settle_checks_every_committed_header_byte_exactly() {
    let (log, fs, head) = junk_segments(40);
    assert_eq!(head.tail_segment, 1);
    let cases = [
        ("v1-j-00000000.seg", 0),   // magic
        ("v1-j-00000000.seg", 9),   // version
        ("v1-j-00000000.seg", 82),  // incarnation
        ("v1-j-00000000.seg", 114), // view
        ("v1-j-00000000.seg", 115), // kind
        ("v1-j-00000000.seg", 119), // segment number
        ("v1-j-00000001.seg", 50),  // namespace, in the tail
        ("v1-j.meta", 9),           // meta version
        ("v1-j.meta", 127),         // meta reserved byte
    ];
    for (name, at) in cases {
        let mut f = fs.fork();
        assert!(f.corrupt(name, at, 1));
        let start = f.calls();
        assert_eq!(
            settle(&log, &mut f, &head),
            Err(Error::Corrupt),
            "{name} byte {at}"
        );
        assert!(no_mutation_since(&f, start));
    }
    let mut f = fs.fork();
    f.put(
        "v1-j-00000002.seg",
        &log.scope().segment_header(2).unwrap()[..50],
    );
    settle(&log, &mut f, &head).unwrap();
    assert!(f.get("v1-j-00000002.seg").is_none());
}

/// SI-A-ASTRA-08: once the tail alone exceeds the limit, a later I/O error cannot mask the
/// rollback; across a rollover the next segment is read only within the remaining budget.
#[test]
fn an_established_rollback_is_not_masked_by_a_later_error() {
    let (log, mut fs, mut rng, head, _) = history(&[10, 20]);
    let one = commit(&log, &mut fs, &mut rng, &head, b"one");
    commit(&log, &mut fs, &mut rng, &one, b"two");
    fs.put("v0-h-00000001.seg", b"a file the probe would read");
    let run = |f: &mut FaultFs| {
        let _ = log.tripwire(f, &head);
    };
    let f = fs.fork();
    if let Some(k) = call_of(&fs, Op::Size, "v0-h-00000001.seg", 0, run) {
        f.fail_at(k, FsError::Io, Effect::None);
    }
    assert_eq!(
        log.tripwire(&f, &head),
        Err(Error::Rollback),
        "entirely in the tail"
    );
    // One frame fills the tail, three more go into the next segment.
    let (log, fs, head) = junk_segments(30);
    let mut f = fs.fork();
    let mut rng = Nonces(1 << 40);
    let mut next = head.clone();
    for i in 0..4 {
        next = commit_junk(&log, &mut f, &mut rng, &next, i);
    }
    assert_eq!(next.tail_segment, head.tail_segment + 1);
    let run = |g: &mut FaultFs| {
        let _ = log.tripwire(g, &head);
    };
    // The second frame of the next segment: its prefix read is that file's third read.
    if let Some(k) = call_of(&f, Op::Read, "v1-j-00000001.seg", 2, run) {
        f.fail_at(k, FsError::Io, Effect::None);
    }
    assert_eq!(
        log.tripwire(&f, &head),
        Err(Error::Rollback),
        "across a rollover"
    );
}

fn commit_junk(log: &Log, fs: &mut FaultFs, rng: &mut Nonces, head: &Head, i: u64) -> Head {
    let mut t = Touched::default();
    let p = plaintext(i, 32_790);
    let next = log.append_junk(fs, rng, head, &p, &mut t).unwrap().0;
    t.sync(fs).unwrap();
    next
}

/// Design question 6: impossible segment ranges and a tail past its seal reservation.
#[test]
fn heads_refuse_impossible_segment_ranges() {
    let (_, _, _, h, _) = history(&[10, 20, 30]);
    let past = Head {
        tail_segment: 3,
        ..h.clone()
    };
    assert!(past.validate(Kind::History).is_err(), "tail_segment < n");
    let e = Head {
        first_live_segment: 2,
        first_live_index: 1,
        tail_segment: 2,
        ..h.clone()
    };
    assert!(
        e.validate(Kind::Receive).is_err(),
        "first_live_segment <= first_live_index"
    );
    let e = Head {
        tail_length: (1 << 20) - 72,
        ..h.clone()
    };
    assert!(e.validate(Kind::Receive).is_err(), "the seal reservation");
    let ok = Head {
        tail_length: (1 << 20) - 73,
        ..h.clone()
    };
    assert!(ok.validate(Kind::Receive).is_ok());
    let j = Head {
        tail_length: 120 + 66,
        ..h.clone()
    };
    assert!(j.validate(Kind::Junk).is_err(), "the smallest junk frame");
}
