#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic log fixtures"
)]
use super::*;
use crate::fs::model::{Crash, FaultFs};
use crate::fs::Fs;
use sha2::{Digest, Sha384};

mod crash;
mod evictable;
mod review;
mod scope;
mod store_fix_2;
mod vectors;

pub(super) const NAMESPACE: [u8; 32] = [8; 32];
pub(super) const INCARNATION: [u8; 32] = [1; 32];
pub(super) const KEY: [u8; 32] = [0x42; 32];

/// Nonce k is the first bytes of SHA-384("SRV2TESTNONCE" ‖ u64 k), as in spec/vectors/store_log.py.
pub(super) struct Nonces(pub(super) u64);
impl Random for Nonces {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), crate::Error> {
        let d = Sha384::new()
            .chain_update(b"SRV2TESTNONCE")
            .chain_update(self.0.to_be_bytes())
            .finalize();
        bytes.copy_from_slice(&d[..bytes.len()]);
        self.0 += 1;
        Ok(())
    }
}

pub(super) fn log(view: u8, kind: Kind) -> Log {
    Log::new(
        Scope::new(NAMESPACE, INCARNATION, view, kind).unwrap(),
        Zeroizing::new(KEY),
    )
}
pub(super) fn plaintext(i: u64, len: usize) -> Vec<u8> {
    (0..len)
        .map(|k| ((31 * i as usize + 7 * k + 1) % 256) as u8)
        .collect()
}

/// One committed append: write, then sync what it touched.
pub(super) fn commit(
    log: &Log,
    fs: &mut FaultFs,
    rng: &mut Nonces,
    head: &Head,
    plain: &[u8],
) -> Head {
    let mut t = Touched::default();
    let next = log.append(fs, rng, head, plain, &mut t).unwrap();
    t.sync(fs).unwrap();
    next
}

/// Settle steps 3-5 for one log, with the sweep of its orphans.
pub(super) fn settle(log: &Log, fs: &mut FaultFs, head: &Head) -> Result<(), Error> {
    log.check_prefixes(fs, head)?;
    log.tripwire(fs, head)?;
    log.trim(fs, head)?;
    for entry in fs.list()? {
        if let Some(file) = parse_name(&entry.name) {
            if log.is_orphan(head, &file)? {
                fs.remove(&entry.name)?;
            }
        }
    }
    fs.sync_dir()?;
    Ok(())
}

/// Every live record reads back verified as `expected[i]`.
pub(super) fn verify(log: &Log, fs: &FaultFs, head: &Head, expected: &[Vec<u8>]) {
    assert_eq!(head.n, expected.len() as u64);
    for i in head.first_live_index..head.n {
        let r = log.read(fs, head, i).unwrap().unwrap();
        assert_eq!(
            r.plaintext.as_slice(),
            expected[i as usize].as_slice(),
            "record {i}"
        );
    }
    assert!(log.read(fs, head, head.n).unwrap().is_none());
}

/// A history log of `sizes.len()` committed records.
pub(super) fn history(sizes: &[usize]) -> (Log, FaultFs, Nonces, Head, Vec<Vec<u8>>) {
    let log = log(0, Kind::History);
    let mut fs = FaultFs::new(1);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let mut all = Vec::new();
    for (i, n) in sizes.iter().enumerate() {
        let p = plaintext(i as u64, *n);
        head = commit(&log, &mut fs, &mut rng, &head, &p);
        all.push(p);
    }
    (log, fs, rng, head, all)
}

#[test]
fn kinds_headers_and_names_are_frozen() {
    let letters: Vec<u8> = Kind::ALL.iter().map(|k| k.letter()).collect();
    assert_eq!(letters, b"hqej");
    assert_eq!(Kind::History.max_len(), 16_463);
    assert_eq!(Kind::Junk.max_len(), 32_830);
    assert_eq!(Kind::Receive.max_len(), 244);
    assert_eq!(Kind::Receive.segment_limit(), 1 << 20);
    assert_eq!(Kind::Quarantine.segment_limit(), 64 << 20);
    assert_eq!(
        (Kind::Receive.per_commit(), Kind::Junk.per_commit()),
        (2, 1)
    );
    let s = Scope::new(NAMESPACE, INCARNATION, 2, Kind::Receive).unwrap();
    let h = s.segment_header(0x0102_0304).unwrap();
    assert_eq!(h.len(), 120);
    assert_eq!(&h[..10], b"SRV2LOG\0\0\x01");
    assert_eq!(&h[10..18], &P::TUPLE);
    assert_eq!(&h[18..50], &P::ENVIRONMENT_ID);
    assert_eq!(&h[50..82], &NAMESPACE);
    assert_eq!(&h[82..114], &INCARNATION);
    assert_eq!(&h[114..], &[2, b'e', 1, 2, 3, 4]);
    let m = s.meta_header().unwrap();
    assert_eq!(
        (m.len(), &m[..8], &m[114..116], &m[116..]),
        (128, &b"SRV2META"[..], &[2, b'e'][..], &[0; 12][..])
    );
    assert!(Scope::new(NAMESPACE, INCARNATION, 3, Kind::Junk).is_err());
    assert_eq!(s.segment_name(0xab).unwrap(), "v2-e-000000ab.seg");
    assert_eq!(s.meta_name().unwrap(), "v2-e.meta");
    for (name, want) in [
        ("v2-e-000000ab.seg", Some((2, Kind::Receive, Some(0xab)))),
        ("v0-h.meta", Some((0, Kind::History, None))),
        ("v1-j-ffffffff.seg", Some((1, Kind::Junk, Some(u32::MAX)))),
        ("v1-q-00000000.seg", Some((1, Kind::Quarantine, Some(0)))),
    ] {
        let got = parse_name(name).map(|f| (f.view, f.kind, f.segment));
        assert_eq!(got, want, "{name}");
        assert!(crate::fs::valid_name(name));
    }
    for bad in [
        "v3-h.meta",
        "v0-x.meta",
        "v0-h-0000000A.seg",
        "v0-h-000000a.seg",
        "v0-h-0000000ga.seg",
        "v0-h-000000001.seg",
        "v0-h-00000000.meta",
        "v0-h.seg",
        "v0-h-00000000.seg ",
        "v0h.meta",
        "v0-h-+0000000.seg",
        "root.enc",
        "v0-h-00000000.segx",
        "",
    ] {
        assert!(parse_name(bad).is_none(), "{bad}");
    }
}

#[test]
fn heads_encode_in_field_order_and_decode_strictly() {
    let (_, _, _, head, _) = history(&[5, 6, 7]);
    let mut out = Vec::new();
    head.encode(Kind::History, &mut out).unwrap();
    assert_eq!(out.len(), 16 + 2 * 32);
    assert_eq!(&out[..8], &3u64.to_be_bytes());
    assert_eq!(&out[16..48], &head.peaks[0]);
    let mut input = &out[..];
    assert_eq!(Head::decode(Kind::History, &mut input).unwrap(), head);
    assert!(input.is_empty());
    let mut longer = out.clone();
    longer.extend_from_slice(b"rest");
    let mut input = &longer[..];
    Head::decode(Kind::History, &mut input).unwrap();
    assert_eq!(input, b"rest");
    for n in 0..out.len() {
        let mut input = &out[..n];
        assert!(
            Head::decode(Kind::History, &mut input).is_err(),
            "prefix {n}"
        );
        assert_eq!(input.len(), n, "a failed decode consumes nothing");
    }
    let evictable = Head {
        n: 3,
        tail_segment: 2,
        tail_length: 500,
        first_live_segment: 1,
        first_live_index: 1,
        aux1: 9_000_000,
        aux2: 1_000_000,
        peaks: head.peaks.clone(),
    };
    let mut out = Vec::new();
    evictable.encode(Kind::Junk, &mut out).unwrap();
    assert_eq!(out.len(), 44 + 64);
    assert_eq!(&out[16..20], &1u32.to_be_bytes());
    assert_eq!(&out[28..36], &9_000_000u64.to_be_bytes());
    assert_eq!(Head::decode(Kind::Junk, &mut &out[..]).unwrap(), evictable);
    assert!(Head::decode(Kind::History, &mut &out[..]).is_err() || out.len() != 16 + 64);
    let empty = Head::default();
    let mut out = Vec::new();
    empty.encode(Kind::Receive, &mut out).unwrap();
    assert_eq!(out, vec![0; 44]);
    let bad = [
        (
            Kind::History,
            Head {
                peaks: vec![],
                ..head.clone()
            },
        ),
        (
            Kind::History,
            Head {
                aux1: 1,
                ..head.clone()
            },
        ),
        (
            Kind::History,
            Head {
                first_live_index: 1,
                ..head.clone()
            },
        ),
        (
            Kind::History,
            Head {
                tail_length: 164,
                ..head.clone()
            },
        ),
        (
            Kind::History,
            Head {
                tail_length: (64 << 20) + 1,
                ..head.clone()
            },
        ),
        (
            Kind::Receive,
            Head {
                aux2: 1,
                ..evictable.clone()
            },
        ),
        (
            Kind::Receive,
            Head {
                first_live_index: 3,
                ..evictable.clone()
            },
        ),
        (
            Kind::Receive,
            Head {
                first_live_segment: 3,
                ..evictable.clone()
            },
        ),
        (
            Kind::Junk,
            Head {
                aux1: 9_388_609,
                ..evictable.clone()
            },
        ),
        (
            Kind::Junk,
            Head {
                aux2: 9_000_001,
                ..evictable.clone()
            },
        ),
        (
            Kind::Junk,
            Head {
                aux1: 1,
                ..Head::default()
            },
        ),
        (
            Kind::Junk,
            Head {
                n: MAX_RECORDS + 1,
                ..Head::default()
            },
        ),
    ];
    for (i, (kind, h)) in bad.iter().enumerate() {
        assert!(h.validate(*kind).is_err(), "case {i}");
        assert_eq!(
            h.encode(*kind, &mut Vec::new()),
            Err(Error::Invalid),
            "case {i}"
        );
    }
    assert!(Head {
        aux1: 9_388_608,
        ..evictable.clone()
    }
    .validate(Kind::Junk)
    .is_ok());
}

#[test]
fn the_smallest_committed_tail_is_one_minimal_frame() {
    let (_, _, _, head, _) = history(&[1]);
    assert_eq!(head.tail_length, 165);
    assert!(head.validate(Kind::History).is_ok());
    let shorter = Head {
        tail_length: 164,
        ..head.clone()
    };
    assert!(shorter.validate(Kind::History).is_err());
}

#[test]
fn appends_read_back_verified_at_every_size_and_index() {
    let sizes: Vec<usize> = (0..300)
        .map(|i| 1 + (i * 977) % 16_423)
        .chain([16_423])
        .collect();
    let (log, fs, _, head, all) = history(&sizes);
    verify(&log, &fs, &head, &all);
    let seg = fs.get("v0-h-00000000.seg").unwrap();
    let total: usize = sizes.iter().map(|n| n + 44).sum();
    assert_eq!(seg.len(), 120 + total);
    assert_eq!(head.tail_length as usize, seg.len());
    assert_eq!(
        fs.get("v0-h.meta").unwrap().len() as u64,
        meta_len(head.n).unwrap()
    );
    let r = log.read(&fs, &head, 7).unwrap().unwrap();
    assert_eq!((r.index, r.segment, r.len as usize), (7, 0, sizes[7] + 40));
    assert_eq!(
        r.offset as usize,
        120 + sizes[..7].iter().map(|n| n + 44).sum::<usize>()
    );
    let mut rng = Nonces(0);
    let mut fs2 = fs.clone();
    for bad in [&[][..], &vec![0; 16_424][..]] {
        assert_eq!(
            log.append(&mut fs2, &mut rng, &head, bad, &mut Touched::default())
                .err(),
            Some(Error::Invalid)
        );
    }
    let e = self::log(0, Kind::Receive);
    assert_eq!(
        e.append(
            &mut fs2,
            &mut rng,
            &Head::default(),
            b"x",
            &mut Touched::default()
        )
        .err(),
        Some(Error::Invalid)
    );
}

#[test]
fn every_stored_byte_is_authenticated_never_absent() {
    let (log, fs, _, head, _) = history(&[10, 20, 30, 40, 50]);
    let seg = fs.get("v0-h-00000000.seg").unwrap();
    let meta = fs.get("v0-h.meta").unwrap();
    // Every byte of every committed frame, and every meta byte a read consults: not interior
    // padding, and not the stored digests of the peaks (positions 6 and 7 for n = 5), which
    // reads compare against H instead.
    for offset in 120..seg.len() {
        let f = fs.fork();
        f.corrupt("v0-h-00000000.seg", offset, 0x10);
        let bad = (0..head.n)
            .filter(|i| log.read(&f, &head, *i).is_err())
            .count();
        assert_eq!(bad, 1, "segment byte {offset}");
    }
    for offset in 128..meta.len() {
        let position = (offset - 128) / 48;
        let within = (offset - 128) % 48;
        let interior = ![0, 1, 3, 4, 7].contains(&position);
        if (interior && within >= 32) || ([6, 7].contains(&position) && within < 32) {
            continue;
        }
        let f = fs.fork();
        f.corrupt("v0-h.meta", offset, 0x01);
        assert!(
            (0..head.n).any(|i| log.read(&f, &head, i).is_err()),
            "meta byte {offset}"
        );
        assert!((0..head.n).all(|i| !matches!(log.read(&f, &head, i), Ok(None))));
    }
    let f = fs.fork();
    f.delete("v0-h.meta");
    assert_eq!(log.read(&f, &head, 0).err(), Some(Error::Corrupt));
    let f = fs.fork();
    f.put("v0-h-00000000.seg", &seg[..seg.len() - 1]);
    assert_eq!(log.read(&f, &head, 4).err(), Some(Error::Corrupt));
    let mut wrong = head.clone();
    wrong.peaks[0][0] ^= 1;
    assert_eq!(log.read(&fs, &wrong, 0).err(), Some(Error::Corrupt));
    let other = Log::new(
        Scope::new(NAMESPACE, INCARNATION, 0, Kind::History).unwrap(),
        Zeroizing::new([7; 32]),
    );
    assert_eq!(other.read(&fs, &head, 0).err(), Some(Error::Corrupt));
    let moved = Log::new(
        Scope::new(NAMESPACE, [2; 32], 0, Kind::History).unwrap(),
        Zeroizing::new(KEY),
    );
    assert_eq!(moved.read(&fs, &head, 0).err(), Some(Error::Corrupt));
    let f = fs.fork();
    f.fail_at(
        f.calls(),
        crate::fs::FsError::Io,
        crate::fs::model::Effect::None,
    );
    assert_eq!(
        log.read(&f, &head, 0).err(),
        Some(Error::Fs(crate::fs::FsError::Io))
    );
}

#[test]
fn leaf_entries_are_bounded_before_any_further_io() {
    let (log, fs, _, head, _) = history(&[10, 20, 30]);
    // Leaf 2 sits at position 3; its fields start at byte 128 + 3 * 48 + 32.
    let field = 128 + 3 * 48 + 32;
    let cases: [(usize, [u8; 4]); 6] = [
        (field, 1u32.to_be_bytes()),          // segment past the tail
        (field + 4, 100u32.to_be_bytes()),    // offset inside the header
        (field + 4, 400u32.to_be_bytes()),    // frame past tail_length
        (field + 8, 40u32.to_be_bytes()),     // L without plaintext
        (field + 8, 16_464u32.to_be_bytes()), // L above the kind maximum
        (field + 12, 2u32.to_be_bytes()),     // flags
    ];
    for (at, value) in cases {
        let f = fs.fork();
        let mut meta = f.get("v0-h.meta").unwrap();
        meta[at..at + 4].copy_from_slice(&value);
        f.put("v0-h.meta", &meta);
        let before = f.calls();
        assert_eq!(
            log.read(&f, &head, 2).err(),
            Some(Error::Corrupt),
            "byte {at}"
        );
        assert_eq!(
            f.calls() - before,
            1,
            "only the entry was read at byte {at}"
        );
    }
}

#[test]
fn settle_accepts_longer_files_and_refuses_short_ones() {
    let (log, mut fs, mut rng, head, all) = history(&[10, 20]);
    let mut t = Touched::default();
    let longer = log
        .append(&mut fs, &mut rng, &head, b"uncommitted", &mut t)
        .unwrap();
    t.sync(&mut fs).unwrap();
    assert!(longer.n == 3);
    settle(&log, &mut fs, &head).unwrap();
    verify(&log, &fs, &head, &all);
    assert_eq!(
        fs.get("v0-h-00000000.seg").unwrap().len(),
        head.tail_length as usize
    );
    for (name, cut) in [("v0-h-00000000.seg", 1), ("v0-h.meta", 1)] {
        let mut f = fs.fork();
        let bytes = f.get(name).unwrap();
        f.put(name, &bytes[..bytes.len() - cut]);
        assert_eq!(settle(&log, &mut f, &head), Err(Error::Corrupt), "{name}");
        assert_eq!(
            f.get(name).unwrap().len(),
            bytes.len() - cut,
            "nothing trimmed"
        );
        let mut f = fs.fork();
        f.delete(name);
        assert_eq!(
            settle(&log, &mut f, &head),
            Err(Error::Corrupt),
            "{name} missing"
        );
    }
    // An empty log names nothing: its leftover files are orphans.
    let mut f = FaultFs::new(3);
    let mut t = Touched::default();
    log.append(&mut f, &mut Nonces(0), &Head::default(), b"lost", &mut t)
        .unwrap();
    settle(&log, &mut f, &Head::default()).unwrap();
    assert!(f.names().is_empty());
}

#[test]
fn tripwire_bounds_the_uncommitted_suffix() {
    let (log, mut fs, mut rng, head, _) = history(&[10, 20]);
    let one = commit(&log, &mut fs, &mut rng, &head, b"one");
    assert_eq!(log.tripwire(&fs, &head), Ok(()));
    let two = commit(&log, &mut fs, &mut rng, &one, b"two");
    assert_eq!(log.tripwire(&fs, &one), Ok(()));
    assert_eq!(log.tripwire(&fs, &head), Err(Error::Rollback));
    let mut f = fs.fork();
    assert_eq!(settle(&log, &mut f, &head), Err(Error::Rollback));
    assert_eq!(
        f.get("v0-h-00000000.seg"),
        fs.get("v0-h-00000000.seg"),
        "nothing deleted"
    );
    assert_eq!(log.tripwire(&fs, &two), Ok(()));
    // A torn or foreign frame ends the suffix: it is trimmed, never counted.
    let mut f = fs.fork();
    let seg = f.get("v0-h-00000000.seg").unwrap();
    let end_one = one.tail_length as usize;
    f.put("v0-h-00000000.seg", &seg[..end_one + 10]);
    assert_eq!(log.tripwire(&f, &head), Ok(()));
    settle(&log, &mut f, &head).unwrap();
    f.corrupt("v0-h-00000000.seg", 200, 0);
}

#[test]
fn names_at_the_last_segment_number() {
    let log = log(0, Kind::History);
    let head = Head {
        n: 1u64 << 32,
        tail_segment: u32::MAX,
        tail_length: 300,
        peaks: vec![[0; 32]],
        ..Head::default()
    };
    let mut names = log.named(&head).unwrap();
    assert_eq!(names.next().as_deref(), Some("v0-h.meta"));
    assert_eq!(names.next().as_deref(), Some("v0-h-00000000.seg"));
    assert_eq!(names.next_back().as_deref(), Some("v0-h-ffffffff.seg"));
    let shorter = Head {
        tail_segment: u32::MAX - 1,
        ..head.clone()
    };
    let mut obsolete = log.obsolete(&head, &shorter).unwrap();
    assert_eq!(obsolete.next().as_deref(), Some("v0-h-ffffffff.seg"));
    assert!(obsolete.next().is_none());
}

#[test]
fn orphans_named_and_obsolete_files() {
    let log = log(1, Kind::Junk);
    let head = Head {
        n: 9,
        tail_segment: 5,
        tail_length: 1000,
        first_live_segment: 3,
        first_live_index: 6,
        aux1: 100,
        aux2: 0,
        peaks: vec![[0; 32]; 2],
    };
    assert_eq!(
        log.named(&head).unwrap().collect::<Vec<_>>(),
        vec![
            "v1-j.meta",
            "v1-j-00000003.seg",
            "v1-j-00000004.seg",
            "v1-j-00000005.seg"
        ]
    );
    let file = |s| LogFile {
        view: 1,
        kind: Kind::Junk,
        segment: s,
    };
    for (s, orphan) in [
        (Some(2), true),
        (Some(3), false),
        (Some(5), false),
        (Some(6), true),
        (None, false),
    ] {
        assert_eq!(log.is_orphan(&head, &file(s)), Ok(orphan), "{s:?}");
        assert_eq!(log.is_orphan(&Head::default(), &file(s)), Ok(true));
    }
    assert_eq!(
        log.is_orphan(
            &head,
            &LogFile {
                view: 2,
                kind: Kind::Junk,
                segment: Some(0)
            }
        ),
        Ok(false)
    );
    assert_eq!(
        log.is_orphan(
            &head,
            &LogFile {
                view: 1,
                kind: Kind::Receive,
                segment: Some(0)
            }
        ),
        Ok(false)
    );
    let later = Head {
        first_live_segment: 5,
        tail_segment: 6,
        ..head.clone()
    };
    assert_eq!(
        log.obsolete(&head, &later).unwrap().collect::<Vec<_>>(),
        vec!["v1-j-00000003.seg", "v1-j-00000004.seg"]
    );
    assert!(log.obsolete(&head, &head).unwrap().next().is_none());
}

#[test]
#[ignore = "long: fills a 64 MiB history segment"]
fn permanent_segments_roll_over_at_64_mib() {
    let log = log(0, Kind::Quarantine);
    let mut fs = FaultFs::new(9);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let per = 32_834u32;
    let fit = ((64 << 20) - 120) / per;
    for i in 0..u64::from(fit) + 1 {
        head = commit(&log, &mut fs, &mut rng, &head, &plaintext(i, 32_790));
        if i < u64::from(fit) {
            assert_eq!(head.tail_segment, 0);
        }
    }
    assert_eq!((head.tail_segment, head.tail_length), (1, 120 + per));
    assert_eq!(
        fs.get("v0-q-00000000.seg").unwrap().len() as u32,
        120 + fit * per
    );
    for i in [0, u64::from(fit) - 1, u64::from(fit)] {
        assert_eq!(
            log.read(&fs, &head, i)
                .unwrap()
                .unwrap()
                .plaintext
                .as_slice(),
            plaintext(i, 32_790)
        );
    }
    fs.reboot(Crash::Drop);
    settle(&log, &mut fs, &head).unwrap();
}
