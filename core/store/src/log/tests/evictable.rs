//! `e` seals and eviction, and the hard-capped `j` window (§1.4, §7 "Receive records" and
//! "Quarantine").
use super::*;
use sigrelay_protocol::messaging::HORIZON;
use std::cell::Cell;

const LIMIT: u32 = 1 << 20;

/// Appends a receive frame with `len` plaintext bytes; `y_written` answers 7 per record.
fn receive(
    log: &Log,
    fs: &mut FaultFs,
    rng: &mut Nonces,
    head: &Head,
    len: usize,
    deadline: u64,
) -> Head {
    let mut t = Touched::default();
    let p = plaintext(head.n, len);
    let frame = ReceiveFrame {
        plaintext: &p,
        deadline,
    };
    let y = |_: &FaultFs, _: u64, records: u32| Ok(7 * records);
    let next = log.append_receive(fs, rng, head, frame, y, &mut t).unwrap();
    t.sync(fs).unwrap();
    next
}

/// Fills the tail so that exactly the seal's 73 bytes remain, with frames of 45..=248 bytes.
fn fill_to_reservation(log: &Log, fs: &mut FaultFs, rng: &mut Nonces, mut head: Head) -> Head {
    loop {
        let left = LIMIT - 73 - head.tail_length;
        let size = match left {
            0 => return head,
            45..=248 => left,
            249..=292 => left - 45,
            _ => 248,
        };
        let before = head.tail_segment;
        head = receive(log, fs, rng, &head, size as usize - 44, 5_000 + head.n % 97);
        assert_eq!(
            head.tail_segment, before,
            "frames that fit with the reservation stay"
        );
    }
}

#[test]
fn seals_reserve_their_space_and_record_the_segment() {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(1);
    let mut rng = Nonces(0);
    let head = receive(&log, &mut fs, &mut rng, &Head::default(), 204, 9_000);
    assert_eq!((head.aux1, head.tail_segment), (9_000, 0));
    let head = receive(&log, &mut fs, &mut rng, &head, 1, 8_000);
    assert_eq!(head.aux1, 9_000, "running maximum");
    let head = fill_to_reservation(&log, &mut fs, &mut rng, head);
    assert_eq!(head.tail_length, LIMIT - 73);
    let asked = Cell::new(None);
    let mut t = Touched::default();
    let frame = ReceiveFrame {
        plaintext: b"rolls",
        deadline: 123,
    };
    // The counter can read the sealed records through the handle it is given (C10's scan).
    let y = |fs: &FaultFs, first: u64, records: u32| {
        let r = log.read(fs, &head, first).unwrap().unwrap();
        assert_eq!(r.segment, 0);
        asked.set(Some((first, records)));
        Ok(41)
    };
    let next = log
        .append_receive(&mut fs, &mut rng, &head, frame, y, &mut t)
        .unwrap();
    t.sync(&mut fs).unwrap();
    assert_eq!(asked.get(), Some((0, head.n as u32)));
    assert_eq!((next.n, next.tail_segment, next.aux1), (head.n + 2, 1, 123));
    assert_eq!(
        fs.get("v2-e-00000000.seg").unwrap().len() as u32,
        LIMIT,
        "the seal fills it"
    );
    let seal = log.read(&fs, &next, head.n).unwrap().unwrap();
    let seal = Seal::decode(&seal.plaintext).unwrap();
    let max = (0..head.n)
        .map(|i| 5_000 + i % 97)
        .max()
        .unwrap()
        .max(9_000);
    let want = Seal {
        segment: 0,
        first_index: 0,
        records: head.n as u32,
        max_deadline: max,
        y_written: 41,
    };
    assert_eq!(seal, want);
    let data = log.read(&fs, &next, head.n + 1).unwrap().unwrap();
    assert_eq!(
        (data.segment, data.offset, data.plaintext.as_slice()),
        (1, 120, &b"rolls"[..])
    );
    // The second segment's seal finds its first index through the meta search.
    let full = fill_to_reservation(&log, &mut fs, &mut rng, next.clone());
    let after = receive(&log, &mut fs, &mut rng, &full, 3, 1);
    let second = log.read(&fs, &after, full.n).unwrap().unwrap();
    let second = Seal::decode(&second.plaintext).unwrap();
    assert_eq!((second.segment, second.first_index), (1, head.n + 1));
    assert_eq!(second.records as u64, full.n - head.n - 1);
    assert_eq!(second.y_written, 7 * second.records);
    settle(&log, &mut fs, &after).unwrap();
    for bad in [&[][..], &[0; 205][..]] {
        let frame = ReceiveFrame {
            plaintext: bad,
            deadline: 0,
        };
        let y = |_: &FaultFs, _: u64, _: u32| Ok(0);
        let r = log.append_receive(&mut fs, &mut rng, &after, frame, y, &mut Touched::default());
        assert_eq!(r.err(), Some(Error::Invalid));
    }
}

/// Two sealed segments and a tail; returns the log, files, head and segment 0's seal index.
fn three_segments() -> (Log, FaultFs, Head, u64) {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(2);
    let mut rng = Nonces(0);
    let mut head = receive(&log, &mut fs, &mut rng, &Head::default(), 204, 1_000);
    head = fill_to_reservation(&log, &mut fs, &mut rng, head);
    let seal = head.n;
    head = receive(&log, &mut fs, &mut rng, &head, 204, 2_000);
    head = fill_to_reservation(&log, &mut fs, &mut rng, head);
    head = receive(&log, &mut fs, &mut rng, &head, 204, 3_000);
    assert_eq!(head.tail_segment, 2);
    (log, fs, head, seal)
}

#[test]
fn eviction_waits_until_the_horizon_is_strictly_below_the_floor() {
    let (log, mut fs, head, seal) = three_segments();
    let max = 5_000 + 96; // fill frames carry 5_000 + i % 97, above the 1_000 of the first
    assert_eq!(
        log.evict_receive(&fs, &head, max + HORIZON),
        Ok(None),
        "equal horizon"
    );
    let (next, y) = log
        .evict_receive(&fs, &head, max + HORIZON + 1)
        .unwrap()
        .unwrap();
    assert_eq!(
        (next.first_live_segment, next.first_live_index),
        (1, seal + 1)
    );
    assert_eq!(y, 7 * seal as u32);
    assert_eq!(next.n, head.n);
    assert!(
        log.read(&fs, &next, seal).unwrap().is_none(),
        "evicted counts as absent"
    );
    assert!(log.read(&fs, &next, 0).unwrap().is_none());
    assert!(log.read(&fs, &next, seal + 1).unwrap().is_some());
    assert_eq!(
        log.obsolete(&head, &next).unwrap().collect::<Vec<_>>(),
        vec!["v2-e-00000000.seg".to_owned()]
    );
    let (last, _) = log.evict_receive(&fs, &next, u64::MAX).unwrap().unwrap();
    assert_eq!(last.first_live_segment, 2);
    assert_eq!(
        log.evict_receive(&fs, &last, u64::MAX),
        Ok(None),
        "the tail is never evicted"
    );
    // Delete after the durable root; settle then accepts the missing old segments.
    for name in log.obsolete(&head, &last).unwrap() {
        fs.remove(&name).unwrap();
    }
    fs.sync_dir().unwrap();
    settle(&log, &mut fs, &last).unwrap();
    assert_eq!(settle(&log, &mut fs.fork(), &head), Err(Error::Corrupt));
}

#[test]
fn an_overflowing_horizon_never_evicts() {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(3);
    let mut rng = Nonces(0);
    let mut head = receive(&log, &mut fs, &mut rng, &Head::default(), 1, u64::MAX - 5);
    head = fill_to_reservation(&log, &mut fs, &mut rng, head);
    head = receive(&log, &mut fs, &mut rng, &head, 1, 0);
    assert_eq!(head.tail_segment, 1);
    assert_eq!(log.evict_receive(&fs, &head, u64::MAX), Ok(None));
}

#[test]
fn eviction_refuses_a_seal_that_does_not_match_the_head() {
    let (log, fs, head, seal) = three_segments();
    for bad in [
        Head {
            first_live_index: 1,
            ..head.clone()
        },
        Head {
            first_live_segment: 1,
            ..head.clone()
        },
    ] {
        assert_eq!(log.evict_receive(&fs, &bad, u64::MAX), Err(Error::Corrupt));
    }
    // A forged segment field moves the search onto a data frame, which is not a seal.
    let f = fs.fork();
    let mut meta = f.get("v2-e.meta").unwrap();
    let pos = 128 + 48 * mmr::size(seal).unwrap() as usize + 32;
    meta[pos..pos + 4].copy_from_slice(&1u32.to_be_bytes());
    f.put("v2-e.meta", &meta);
    assert_eq!(log.evict_receive(&f, &head, u64::MAX), Err(Error::Corrupt));
    assert!(Seal::decode(&[2; 28]).is_err());
    assert!(Seal::decode(&[1; 29]).is_err());
}

#[test]
fn the_junk_window_is_the_newest_complete_suffix_of_8_mib() {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(4);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let mut sizes: Vec<u64> = Vec::new();
    let mut evicted = 0;
    for i in 0..700u64 {
        // Varied sizes, including the smallest (23-byte record) and largest frames.
        let len = match i % 7 {
            0 => 23,
            1 => 32_790,
            _ => (i as usize * 4_099) % (32_790 - 22) + 23,
        };
        let mut t = Touched::default();
        let p = plaintext(i, len);
        let (next, gone) = log
            .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
            .unwrap();
        t.sync(&mut fs).unwrap();
        for name in log.obsolete(&head, &next).unwrap() {
            fs.remove(&name).unwrap();
        }
        fs.sync_dir().unwrap();
        sizes.push(len as u64 + 44);
        evicted += gone;
        head = next;
        let first = head.first_live_index as usize;
        let live: u64 = sizes[first..].iter().sum();
        assert_eq!(head.aux1, sizes.iter().sum::<u64>());
        assert_eq!(head.aux1 - head.aux2, live);
        assert!(live <= JUNK_WINDOW);
        assert!(
            first == 0 || live + sizes[first - 1] > JUNK_WINDOW,
            "longest suffix"
        );
        assert!(head.first_live_index < head.n, "the newest frame stays");
        assert_eq!(evicted, head.first_live_index);
        let oldest = log
            .read(&fs, &head, head.first_live_index)
            .unwrap()
            .unwrap();
        assert_eq!(oldest.segment, head.first_live_segment);
        if head.n == 512 {
            let newest = log.read(&fs, &head, i).unwrap().unwrap();
            assert!(newest.plaintext.as_slice() == p.as_slice());
        }
        let on_disk: u64 = fs.names().iter().map(|n| fs.size(n).unwrap()).sum();
        let segments = on_disk - fs.size("v1-j.meta").unwrap();
        assert!(segments <= JUNK_WINDOW + u64::from(LIMIT) + 120 * 10);
    }
    assert!(evicted > 50);
    assert!(log.read(&fs, &head, 0).unwrap().is_none());
    settle(&log, &mut fs, &head).unwrap();
}

#[test]
fn kinds_refuse_the_other_kinds_operations() {
    let mut fs = FaultFs::new(5);
    let mut rng = Nonces(0);
    let empty = Head::default();
    let mut t = Touched::default();
    let frame = ReceiveFrame {
        plaintext: b"x",
        deadline: 0,
    };
    let y = |_: &FaultFs, _: u64, _: u32| Ok(0);
    let history = super::log(0, Kind::History);
    let r = history.append_receive(&mut fs, &mut rng, &empty, frame, y, &mut t);
    assert_eq!(r.err(), Some(Error::Invalid));
    let r = history.append_junk(&mut fs, &mut rng, &empty, b"x", &mut t);
    assert_eq!(r.err(), Some(Error::Invalid));
    assert_eq!(history.evict_receive(&fs, &empty, 0), Err(Error::Invalid));
    let junk = super::log(1, Kind::Junk);
    assert_eq!(
        junk.append(&mut fs, &mut rng, &empty, b"x", &mut t).err(),
        Some(Error::Invalid)
    );
    assert!(t.is_empty() && fs.names().is_empty(), "nothing was written");
}
