//! STORE-ACTIVATION L1 regressions on the log side.
//!
//! IMPL-A-SCOPE-VIEW (independent reviewer, review-impl-b-r3.md): a scope view outside 0..=2 is refused at
//! every entry point (append in each kind, read, eviction, settle check, tripwire and trim, the
//! name helpers) and by every encoder (file names, segment and meta headers, frame AAD, leaf
//! digest), with no file system call, no nonce drawn and no file changed, while views 0, 1 and
//! 2 keep their encodings byte for byte.
//!
//! The range rule (§1.2, §1.7): a head that breaks §1.2's decoding rules (a displaced permanent
//! lower bound, a reversed or out-of-range live start, a non-empty empty head) is `Corrupt` at
//! the name helpers, instead of naming fewer files for the settle sweep to delete.
//!
//! Red on 10ece860 (impl B r3 rebased onto main): the same checks against that API, in the
//! lane's `red/l1-red.patch`.
use super::super::frame;
use super::*;
use std::cell::Cell;
use std::collections::BTreeMap;

const PLAIN: &[u8] = b"one history record";

/// A scope of any view. Outside the log module only [`Scope::new`] can build one.
fn raw_scope(view: u8, kind: Kind) -> Scope {
    Scope {
        namespace: NAMESPACE,
        incarnation: INCARNATION,
        view,
        kind,
    }
}

fn raw_log(view: u8, kind: Kind) -> Log {
    Log::new(raw_scope(view, kind), Zeroizing::new(KEY))
}

/// The common header fields (§1.15) with `view` at byte 114.
fn common(magic: &[u8; 8], view: u8, kind: u8) -> Vec<u8> {
    let mut v = magic.to_vec();
    v.extend(1u16.to_be_bytes());
    v.extend(P::TUPLE);
    v.extend(P::ENVIRONMENT_ID);
    v.extend(NAMESPACE);
    v.extend(INCARNATION);
    v.extend([view, kind]);
    v
}

/// A complete one-record `h` log of `view`, built here byte by byte as another build or a
/// tampered directory could have left it: the segment and meta headers with `view` at byte
/// 114, record 0 sealed under that segment header with test nonce 0, and its leaf entry.
fn foreign(view: u8) -> (BTreeMap<String, Vec<u8>>, Head) {
    let mut segment = common(b"SRV2LOG\0", view, b'h');
    segment.extend(0u32.to_be_bytes());
    assert_eq!(segment.len(), 120);
    let len = PLAIN.len() as u32 + 40;
    let mut aad = segment.clone();
    aad.extend(0u64.to_be_bytes());
    aad.extend(120u32.to_be_bytes());
    aad.extend(len.to_be_bytes());
    let mut nonce = [0; 24];
    Nonces(0).fill(&mut nonce).unwrap();
    let bytes = frame::seal(&KEY, &aad, PLAIN, nonce).unwrap();
    let leaf: [u8; 32] = Sha384::new()
        .chain_update(b"SRV2LEAF")
        .chain_update([view, b'h'])
        .chain_update(0u64.to_be_bytes())
        .chain_update(0u32.to_be_bytes())
        .chain_update(120u32.to_be_bytes())
        .chain_update(&bytes)
        .finalize()[..32]
        .try_into()
        .unwrap();
    segment.extend(&bytes);
    let mut meta = common(b"SRV2META", view, b'h');
    meta.extend([0; 12]);
    assert_eq!(meta.len(), 128);
    meta.extend(leaf);
    for v in [0u32, 120, len, 1] {
        meta.extend(v.to_be_bytes());
    }
    let head = Head {
        n: 1,
        tail_length: segment.len() as u32,
        peaks: vec![leaf],
        ..Head::default()
    };
    let files = BTreeMap::from([
        (format!("v{view}-h-00000000.seg"), segment),
        (format!("v{view}-h.meta"), meta),
    ]);
    (files, head)
}

/// A directory holding only the view-3 fixture log (placed outside the call count), with
/// `extra` bytes after its tail segment's committed end.
fn planted(extra: usize) -> (FaultFs, Head) {
    let (files, head) = foreign(3);
    let fs = FaultFs::new(70);
    for (name, mut data) in files {
        if name.ends_with(".seg") {
            data.resize(data.len() + extra, 0xa5);
        }
        fs.put(&name, &data);
    }
    (fs, head)
}

fn files(fs: &FaultFs) -> BTreeMap<String, Vec<u8>> {
    fs.names()
        .into_iter()
        .map(|n| {
            let data = fs.get(&n).unwrap();
            (n, data)
        })
        .collect()
}

/// What every entry point must do with a view-3 log: `Invalid`, and nothing else happened.
fn refused<T: std::fmt::Debug>(
    what: &str,
    fs: &FaultFs,
    before: &BTreeMap<String, Vec<u8>>,
    rng: &Nonces,
    result: Result<T, Error>,
) {
    assert!(matches!(result, Err(Error::Invalid)), "{what}: {result:?}");
    assert_eq!(fs.calls(), 0, "{what}: no file system call");
    assert_eq!(&files(fs), before, "{what}: every file unchanged");
    for (name, data) in before {
        assert_eq!(
            fs.durable(name).as_ref(),
            Some(data),
            "{what}: durable {name}"
        );
    }
    assert_eq!(rng.0, 0, "{what}: no nonce drawn");
}

const VIEWS: [u8; 4] = [3, 4, 0x30, 255];

#[test]
fn scope_view_create_by_first_append() {
    for view in VIEWS {
        for kind in [Kind::History, Kind::Quarantine] {
            let log = raw_log(view, kind);
            let (mut fs, mut rng) = (FaultFs::new(71), Nonces(0));
            let before = files(&fs);
            let mut t = Touched::default();
            let r = log.append(&mut fs, &mut rng, &Head::default(), PLAIN, &mut t);
            refused(&format!("append v{view} {kind:?}"), &fs, &before, &rng, r);
        }
        let log = raw_log(view, Kind::Receive);
        let (mut fs, mut rng) = (FaultFs::new(72), Nonces(0));
        let before = files(&fs);
        let frame = ReceiveFrame {
            plaintext: &[7; 50],
            deadline: 1,
        };
        let mut t = Touched::default();
        let asked = Cell::new(false);
        let r = log.append_receive(
            &mut fs,
            &mut rng,
            &Head::default(),
            frame,
            |_, _, _| {
                asked.set(true);
                Ok(0)
            },
            &mut t,
        );
        refused(&format!("append_receive v{view}"), &fs, &before, &rng, r);
        assert!(!asked.get(), "append_receive v{view}: y_written not asked");
        let log = raw_log(view, Kind::Junk);
        let (mut fs, mut rng) = (FaultFs::new(73), Nonces(0));
        let before = files(&fs);
        let mut t = Touched::default();
        let r = log.append_junk(&mut fs, &mut rng, &Head::default(), &[9; 30], &mut t);
        refused(&format!("append_junk v{view}"), &fs, &before, &rng, r);
    }
}

#[test]
fn scope_view_append_to_an_existing_log() {
    let log = raw_log(3, Kind::History);
    let (mut fs, head) = planted(0);
    let (before, mut rng) = (files(&fs), Nonces(0));
    let mut t = Touched::default();
    let r = log.append(&mut fs, &mut rng, &head, PLAIN, &mut t);
    refused("append", &fs, &before, &rng, r);
}

#[test]
fn scope_view_read() {
    let log = raw_log(3, Kind::History);
    let (fs, head) = planted(0);
    let before = files(&fs);
    for index in [0, 1] {
        let r = log.read(&fs, &head, index).map(|r| r.map(|r| r.index));
        refused(&format!("read {index}"), &fs, &before, &Nonces(0), r);
    }
}

#[test]
fn scope_view_eviction() {
    let log = raw_log(3, Kind::Receive);
    let fs = FaultFs::new(74);
    let r = log.evict_receive(&fs, &Head::default(), u64::MAX);
    refused("evict_receive", &fs, &BTreeMap::new(), &Nonces(0), r);
}

#[test]
fn scope_view_settle_check_tripwire_and_trim() {
    let log = raw_log(3, Kind::History);
    // A suffix past the committed length, which a trim would cut and sync.
    let (mut fs, head) = planted(100);
    let before = files(&fs);
    let r = log.check_prefixes(&fs, &head);
    refused("check_prefixes", &fs, &before, &Nonces(0), r);
    let r = log.tripwire(&fs, &head);
    refused("tripwire", &fs, &before, &Nonces(0), r);
    let r = log.trim(&mut fs, &head);
    refused("trim", &fs, &before, &Nonces(0), r);
}

#[test]
fn scope_view_names_headers_aad_and_digests() {
    let (files, head) = foreign(3);
    let segment = &files["v3-h-00000000.seg"];
    let frame_bytes = &segment[120..];
    for view in VIEWS {
        let scope = raw_scope(view, Kind::History);
        assert_eq!(scope.segment_name(0), Err(Error::Invalid), "v{view}");
        assert_eq!(scope.meta_name(), Err(Error::Invalid), "v{view}");
        assert_eq!(scope.segment_header(0), Err(Error::Invalid), "v{view}");
        assert_eq!(scope.meta_header(), Err(Error::Invalid), "v{view}");
        assert_eq!(
            frame::aad(&scope, 0, 0, 120, 58),
            Err(Error::Invalid),
            "v{view}"
        );
        assert_eq!(
            mmr::leaf(&scope, 0, 0, 120, frame_bytes),
            Err(Error::Invalid),
            "v{view}"
        );
        let log = raw_log(view, Kind::History);
        let file = LogFile {
            view: 0,
            kind: Kind::History,
            segment: Some(1),
        };
        assert_eq!(log.named(&head).err(), Some(Error::Invalid), "v{view}");
        assert_eq!(
            log.named(&Head::default()).err(),
            Some(Error::Invalid),
            "v{view}"
        );
        assert_eq!(
            log.obsolete(&head, &Head::default()).err(),
            Some(Error::Invalid),
            "v{view}"
        );
        assert_eq!(log.is_orphan(&head, &file), Err(Error::Invalid), "v{view}");
        // Outside the module a scope of another view cannot exist.
        for kind in Kind::ALL {
            let r = Scope::new(NAMESPACE, INCARNATION, view, kind);
            assert_eq!(r, Err(Error::Invalid), "v{view} {kind:?}");
        }
    }
}

/// Control (passes on 10ece860 too): views 0, 1 and 2 are accepted everywhere, and the log the
/// primitive writes is byte for byte the fixture builder's, view byte included.
#[test]
fn scope_views_0_1_2_keep_their_encodings() {
    for view in 0..=MAX_VIEW {
        let log = log(view, Kind::History);
        assert_eq!(log.scope().view(), view);
        assert_eq!(log.scope().kind(), Kind::History);
        assert_eq!(log.scope().namespace(), &NAMESPACE);
        assert_eq!(log.scope().incarnation(), &INCARNATION);
        let mut fs = FaultFs::new(75);
        let head = commit(&log, &mut fs, &mut Nonces(0), &Head::default(), PLAIN);
        let (want, want_head) = foreign(view);
        assert_eq!(head, want_head, "view {view}");
        assert_eq!(files(&fs), want, "view {view}");
        let segment = format!("v{view}-h-00000000.seg");
        assert_eq!(want[&segment][114], view);
        assert_eq!(log.scope().segment_name(0).unwrap(), segment);
        assert_eq!(log.scope().meta_name().unwrap(), format!("v{view}-h.meta"));
        assert_eq!(
            log.scope().segment_header(0).unwrap(),
            want[&segment][..120]
        );
        verify(&log, &fs, &head, &[PLAIN.to_vec()]);
        settle(&log, &mut fs, &head).unwrap();
        assert_eq!(files(&fs), want, "view {view} after settle");
        assert_eq!(log.named(&head).unwrap().count(), 2);
        let other = LogFile {
            view: (view + 1) % (MAX_VIEW + 1),
            kind: Kind::History,
            segment: Some(0),
        };
        assert_eq!(log.is_orphan(&head, &other), Ok(false));
    }
}

/// A head with one field moved off its valid value: `peaks` = popcount(`n`) holds throughout,
/// so only the range fields break §1.2.
fn head(n: u64, tail_segment: u32, first_segment: u32, first_index: u64) -> Head {
    Head {
        n,
        tail_segment,
        tail_length: 1000,
        first_live_segment: first_segment,
        first_live_index: first_index,
        peaks: vec![[0; 32]; n.count_ones() as usize],
        ..Head::default()
    }
}

/// The range rule at the name helpers. Every head here would name fewer files than the log
/// holds (so the settle sweep would delete live files as orphans), or retire files from a head
/// the root cannot hold. Each is `Corrupt`, with no file system call.
#[test]
fn name_helpers_refuse_heads_that_break_the_range_rule() {
    let valid = head(9, 5, 0, 0);
    let mut cases = Vec::new();
    for kind in [Kind::History, Kind::Quarantine] {
        // A permanent log's lower bound is 0: moving either live field is corruption, never
        // normalized (segment 0 would turn into an orphan).
        cases.push((kind, head(9, 5, 1, 1), Some(0)));
        cases.push((kind, head(9, 5, 0, 1), None));
    }
    for kind in [Kind::Receive, Kind::Junk] {
        // first_live_index past n, or at n for a non-empty log.
        cases.push((kind, head(9, 5, 0, 10), None));
        cases.push((kind, head(9, 5, 0, 9), None));
        // A reversed segment range: first_live_segment above the tail.
        cases.push((kind, head(9, 5, 6, 7), Some(5)));
        // An empty log whose other fields are not zero.
        cases.push((kind, head(0, 4, 2, 3), Some(2)));
    }
    cases.push((Kind::History, head(0, 4, 0, 0), Some(0)));
    for (i, (kind, bad, live)) in cases.into_iter().enumerate() {
        let log = log(0, kind);
        let what = format!("case {i} {kind:?} {bad:?}");
        assert!(bad.validate(kind).is_err(), "{what}: fixture");
        let fs = FaultFs::new(76);
        assert_eq!(log.named(&bad).err(), Some(Error::Corrupt), "{what}: named");
        assert_eq!(
            log.obsolete(&bad, &Head::default()).err(),
            Some(Error::Corrupt),
            "{what}: obsolete from"
        );
        assert_eq!(
            log.obsolete(&valid, &bad).err(),
            Some(Error::Corrupt),
            "{what}: obsolete to"
        );
        if let Some(segment) = live {
            let file = LogFile {
                view: 0,
                kind,
                segment: Some(segment),
            };
            assert_eq!(
                log.is_orphan(&bad, &file),
                Err(Error::Corrupt),
                "{what}: is_orphan"
            );
        }
        let meta = LogFile {
            view: 0,
            kind,
            segment: None,
        };
        assert_eq!(
            log.is_orphan(&bad, &meta),
            Err(Error::Corrupt),
            "{what}: is_orphan meta"
        );
        assert_eq!(fs.calls(), 0);
    }
    // The valid head still names its files.
    let log = log(0, Kind::Junk);
    assert_eq!(log.named(&valid).unwrap().count(), 7);
}
