//! STORE-FIX-2 regressions for the trie (DR-09, DR-11): an opened internal page bounds every
//! child reference, selected or not, before the walk continues; an insert refuses, before any
//! write, a head whose live bytes cannot cover the header and the pages the insert frees, or
//! whose entry count the live storage cannot hold.
use super::super::format::Page;
use super::super::read::Reader;
use super::super::write::Sink;
use super::*;

const KIDX: [u8; 32] = [0x74; 32];
/// The stored entry's key (nibble 0 is 1) and the probe's (nibble 0 is 3, an empty slot).
const STORED: [u8; 16] = [0x1a; 16];
const PROBE: [u8; 16] = [0x3c; 16];

/// Insert `batch` on a fork of `fs`: the result, the tracker and the fork.
fn insert_on(
    trie: &Trie<'_>,
    fs: &FaultFs,
    head: &Head,
    ranges: &Ranges,
    batch: &[Insert<'_>],
    targets: &Table,
) -> (Result<Head, Error>, Touched, FaultFs) {
    let mut f = fs.fork();
    let mut touched = Touched::default();
    let r = {
        let mut io = Io {
            fs: &mut f,
            random: &mut Counter(900),
            touched: &mut touched,
        };
        trie.insert(&mut io, head, ranges, batch, targets)
    };
    (r, touched, f)
}

/// The stored and probe identities, keyed by [`STORED`] and [`PROBE`].
fn parent_keys() -> (KeyTable, Vec<u8>, Vec<u8>) {
    let stored = ident(Domain::Jnk, 1);
    let probe = ident(Domain::Jnk, 2);
    let mut keys = KeyTable::default();
    keys.0.insert((Domain::Jnk.tag(), stored.clone()), STORED);
    keys.0.insert((Domain::Jnk.tag(), probe.clone()), PROBE);
    (keys, stored, probe)
}

/// Generation 0, written through the trie's own sink: a depth-1 leaf holding the stored entry
/// (index 1), and an authenticated root internal page referencing it from slot 1, plus `extra`
/// in slot 7 when given. Slot 3, the probe's, is empty.
fn parent(trie: &Trie<'_>, extra: Option<Ref>) -> (FaultFs, Head) {
    let mut fs = FaultFs::new(81);
    let mut random = Counter(0);
    let mut touched = Touched::default();
    let head = {
        let mut io = Io {
            fs: &mut fs,
            random: &mut random,
            touched: &mut touched,
        };
        let mut sink = Sink::create(&mut io, trie, 0).unwrap();
        let entry = Entry::new(STORED, Domain::Jnk, 1).unwrap();
        let child = sink.page(trie, &Page::Leaf(vec![entry]), 1).unwrap();
        let mut children = [None; 16];
        children[1] = Some(child);
        children[7] = extra;
        let root = sink
            .page(trie, &Page::Internal(Box::new(children)), 0)
            .unwrap();
        sink.flush().unwrap();
        Head {
            generation: 0,
            committed_length: sink.cursor,
            live_bytes: sink.cursor,
            entries: 1,
            dangling_bound: 0,
            root_offset: root.offset,
            root_length: root.length,
            root_digest: root.digest,
        }
    };
    touched.sync(&mut fs).unwrap();
    assert!(head.validate().is_ok());
    (fs, head)
}

/// DR-11: every reference of an opened internal page is bounds-checked against the
/// generation's committed extent, not only the selected one. A root whose unselected slot 7
/// holds a reference before the header, with an invalid frame length, whose checked end
/// overflows, or that ends past the committed length, refuses a lookup and an insert through
/// the empty slot 3 after reading the root alone: no sibling read, no invented absence, no
/// mutation. With slot 7 empty the same lookup is a verified miss and the insert succeeds.
#[test]
fn an_invalid_unselected_reference_refuses_lookup_and_insert() {
    let (keys, stored, probe) = parent_keys();
    let ctx = context(2);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &KIDX,
        keys: &keys,
    };
    let ranges = wide();
    let mut targets = Table::default();
    targets.set(Domain::Jnk, 1, &stored, true, true);
    let batch = [Insert {
        domain: Domain::Jnk,
        identity: &probe,
        index: 2,
    }];
    // Control: every reference in bounds.
    let (fs, head) = parent(&trie, None);
    let before = reads(&fs);
    let miss = trie.find(&fs, &head, &ranges, Domain::Jnk, &probe, &targets);
    assert_eq!(miss, Ok(None));
    assert_eq!(reads(&fs) - before, 1, "the root alone");
    let (next, _, f) = insert_on(&trie, &fs, &head, &ranges, &batch, &targets);
    let next = next.unwrap();
    assert_eq!(next.entries, 2);
    let hit = trie
        .find(&f, &next, &ranges, Domain::Jnk, &stored, &targets)
        .unwrap();
    assert_eq!(hit.map(|h| h.index), Some(1));
    let asked = targets.reads.borrow().len();
    let header = HEADER_LEN as u64;
    let bad = |offset: u64, length: u32| Ref {
        offset,
        length,
        digest: [0; 32],
    };
    let cases = [
        ("before the header", bad(header - 1, 60)),
        ("L below the smallest page", bad(header, 43)),
        ("L above the largest page", bad(header, 3_117)),
        ("checked end overflow", bad(u64::MAX - 8, 60)),
        ("past the committed end", bad(1 << 30, 60)),
    ];
    for (what, extra) in cases {
        let (fs, head) = parent(&trie, Some(extra));
        let files_before = files(&fs);
        let mutations = fs.mutation_points();
        let before = reads(&fs);
        let r = trie.find(&fs, &head, &ranges, Domain::Jnk, &probe, &targets);
        assert_eq!(r, Err(Error::Corrupt), "{what}: lookup");
        assert_eq!(reads(&fs) - before, 1, "{what}: lookup read a sibling");
        let (r, touched, f) = insert_on(&trie, &fs, &head, &ranges, &batch, &targets);
        assert_eq!(r, Err(Error::Corrupt), "{what}: insert");
        assert_eq!(reads(&f) - before, 2, "{what}: insert read a sibling");
        assert!(touched.is_empty(), "{what}");
        assert_eq!(f.mutation_points(), mutations, "{what}");
        assert_eq!(files(&f), files_before, "{what}");
    }
    assert_eq!(targets.reads.borrow().len(), asked, "no target was read");
}

/// 128 keys under nibble 0 and two under nibble 1, so the root splits into a full 128-entry
/// leaf and a two-entry leaf; and a probe whose key also starts with nibble 0.
fn split_fixture() -> (KeyTable, Vec<Entry>, Vec<u8>) {
    let mut keys = KeyTable::default();
    let mut entries = Vec::new();
    for i in 0..130u64 {
        let mut key = [0u8; 16];
        if i < 128 {
            key[0] = (i % 16) as u8;
            key[1] = (i / 16) as u8;
        } else {
            key[0] = 0x10 | (i - 128) as u8;
        }
        keys.0
            .insert((Domain::Jnk.tag(), ident(Domain::Jnk, i)), key);
        entries.push(Entry::new(key, Domain::Jnk, i).unwrap());
    }
    let probe = ident(Domain::Jnk, 500);
    let mut key = [0u8; 16];
    key[..3].copy_from_slice(&[0x0f, 0xff, 0x01]);
    keys.0.insert((Domain::Jnk.tag(), probe.clone()), key);
    (keys, entries, probe)
}

/// DR-09: an insert under nibble 0 frees the root and the full leaf. A head whose live bytes
/// are one below the header plus those pages, while still covering the root, is refused before
/// any write: empty tracker, no mutating call, unchanged file. At the exact boundary (retaining
/// just the header) and with the true live bytes the insert succeeds. An entry count the live
/// storage cannot hold is refused before any call.
#[test]
fn freed_pages_beyond_the_live_bytes_are_refused_before_any_write() {
    let (keys, entries, probe) = split_fixture();
    let ctx = context(2);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &KIDX,
        keys: &keys,
    };
    let ranges = wide();
    let targets = Table::default();
    let mut fs = FaultFs::new(71);
    let head = commit(&mut fs, &mut Counter(0), |io| {
        trie.bulk_load(io, &ranges, entries)
    })
    .unwrap();
    assert_eq!(
        (head.entries, head.live_bytes),
        (130, head.committed_length)
    );
    let probe_key = trie.key(Domain::Jnk, &probe).unwrap();
    let root = head.root().unwrap();
    let freed = {
        let reader = Reader::new(&trie, &fs, &head, &ranges).unwrap();
        let child = match reader.load(&root, 0, &probe_key).unwrap() {
            Page::Internal(children) => children[0],
            Page::Leaf(_) => None,
        };
        root.size().unwrap() + child.unwrap().size().unwrap()
    };
    assert_eq!(freed, (4 + 132) + (4 + 3_116), "the root and the full leaf");
    let batch = [Insert {
        domain: Domain::Jnk,
        identity: &probe,
        index: 130,
    }];
    let header = HEADER_LEN as u64;
    let short = Head {
        live_bytes: header + freed - 1,
        ..head
    };
    assert!(short.validate().is_ok(), "still covers the root");
    let (r, touched, f) = insert_on(&trie, &fs, &short, &ranges, &batch, &targets);
    assert_eq!(r, Err(Error::Corrupt));
    assert!(touched.is_empty());
    assert_eq!(f.mutation_points(), fs.mutation_points());
    assert_eq!(files(&f), files(&fs));
    for live in [header + freed, head.live_bytes] {
        let at = Head {
            live_bytes: live,
            ..head
        };
        let (r, _, _) = insert_on(&trie, &fs, &at, &ranges, &batch, &targets);
        let next = r.unwrap();
        let written = next.committed_length - head.committed_length;
        assert_eq!(next.entries, 131, "live {live}");
        assert_eq!(next.live_bytes, live - freed + written, "live {live}");
    }
    let crowded = Head {
        entries: (head.live_bytes - header) / 24 + 1,
        ..head
    };
    assert_eq!(crowded.validate(), Err(Error::Corrupt));
    let calls = fs.calls();
    let (r, touched, f) = insert_on(&trie, &fs, &crowded, &ranges, &batch, &targets);
    assert_eq!(r, Err(Error::Corrupt));
    assert!(touched.is_empty());
    assert_eq!(f.calls(), calls, "refused before any call");
    let miss = trie.find(&fs, &crowded, &ranges, Domain::Jnk, &probe, &targets);
    assert_eq!(miss, Err(Error::Corrupt));
    assert_eq!(fs.calls(), calls);
}
