//! Round-3 regressions (independent reviewer, review-impl-b-r2.md): IMPLB-ASTRA-05 and its class. A view
//! outside 0..=2 is refused at every entry point (create by first insert, bulk load and
//! compaction; write; settle check and trim; open; the name helpers) with no file system call,
//! no `Targets` callback and no nonce drawn, while views 0, 1 and 2 keep their encodings.
//! The same audit found malformed live ranges and an invalid head reaching durable effects.
//! Red on b702d23e: the same checks against that API, impl-b/scripts/red/r3-red.patch.
use super::super::crypt::{page_digest, seal};
use super::super::format::Page;
use super::*;
use crate::fs::model::FaultFs;
use sha2::{Digest, Sha384};
use std::collections::BTreeMap;

const KFP: [u8; 32] = [0x51; 32];
const KIDX: [u8; 32] = [0x52; 32];
/// Junk entries 0..N form the one root leaf of every fixture generation.
const N: u64 = 3;

fn junk(i: u64) -> Vec<u8> {
    ident(Domain::Jnk, i)
}

fn ids() -> Vec<Vec<u8>> {
    (0..N + 2).map(junk).collect()
}

fn batch(ids: &[Vec<u8>], from: u64, to: u64) -> Vec<Insert<'_>> {
    (from..to)
        .map(|i| Insert {
            domain: Domain::Jnk,
            identity: &ids[i as usize],
            index: i,
        })
        .collect()
}

fn ranges() -> Ranges {
    Ranges {
        j: Live { first: 0, n: 8 },
        ..Ranges::default()
    }
}

fn table() -> Table {
    let mut t = Table::default();
    for i in 0..8 {
        t.set(Domain::Jnk, i, &junk(i), true, true);
    }
    t
}

fn y_trie<'a>(context: &'a FileContext, keys: &'a HmacKeys<'a>) -> Trie<'a> {
    Trie {
        kind: Kind::Y,
        context,
        page_key: &KIDX,
        keys,
    }
}

fn entries(keys: &HmacKeys<'_>) -> Vec<Entry> {
    let mut out: Vec<Entry> = (0..N)
        .map(|i| Entry::new(keys.key(Domain::Jnk, &junk(i)).unwrap(), Domain::Jnk, i).unwrap())
        .collect();
    out.sort();
    out
}

/// A complete one-leaf `y` generation 0 of `view`, built here byte by byte as another build
/// or a tampered directory could have left it: the common header with `view` at byte 114, a
/// root leaf of junk entries 0..N sealed under that header with nonce 0, and its digest.
fn foreign(view: u8) -> (String, Vec<u8>, Head) {
    let c = CONTEXT;
    let mut file = b"SRV2IDX\0".to_vec();
    file.extend(1u16.to_be_bytes());
    file.extend(c.tuple);
    file.extend(c.environment);
    file.extend(c.namespace);
    file.extend(c.incarnation);
    file.extend([view, b'y']);
    file.extend(0u32.to_be_bytes());
    assert_eq!(file.len(), HEADER_LEN);
    let plain = Page::Leaf(entries(&HmacKeys(&KFP))).encode(0).unwrap();
    let frame = seal(&KIDX, &file, 120, [0; 24], &plain).unwrap();
    let mut h = Sha384::new();
    h.update(b"SRV2PAGE");
    h.update([b'y', view]);
    h.update(0u32.to_be_bytes());
    h.update(120u64.to_be_bytes());
    h.update(&frame);
    let digest: [u8; 32] = h.finalize()[..32].try_into().unwrap();
    file.extend(&frame);
    let end = file.len() as u64;
    let head = Head {
        generation: 0,
        committed_length: end,
        live_bytes: end,
        entries: N,
        dangling_bound: 0,
        root_offset: 120,
        root_length: (frame.len() - 4) as u32,
        root_digest: digest,
    };
    (format!("v{view}-y-00000000.idx"), file, head)
}

/// A directory holding only the view-3 fixture generation (placed outside the call count).
fn planted(extra: usize) -> (FaultFs, Head) {
    let (name, mut file, head) = foreign(3);
    file.resize(file.len() + extra, 0xa5);
    let fs = FaultFs::new(50);
    fs.put(&name, &file);
    (fs, head)
}

/// What every entry point must do with a view-3 trie: `Invalid`, and nothing else happened.
fn refused<T: std::fmt::Debug>(
    what: &str,
    fs: &FaultFs,
    before: &BTreeMap<String, Vec<u8>>,
    targets: &Table,
    random: &Counter,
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
    assert!(
        targets.reads.borrow().is_empty(),
        "{what}: no candidate read"
    );
    assert_eq!(random.0, 0, "{what}: no nonce drawn");
}

#[test]
fn astra05_create_by_first_insert() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let (ids, targets, mut random) = (ids(), table(), Counter(0));
    let mut fs = FaultFs::new(51);
    let before = files(&fs);
    let r = commit(&mut fs, &mut random, |io| {
        trie.insert(
            io,
            &Head::default(),
            &ranges(),
            &batch(&ids, 0, N),
            &targets,
        )
    });
    refused("first insert", &fs, &before, &targets, &random, r);
}

#[test]
fn astra05_create_by_bulk_load() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let (targets, mut random) = (table(), Counter(0));
    let mut fs = FaultFs::new(52);
    let before = files(&fs);
    let r = commit(&mut fs, &mut random, |io| {
        trie.bulk_load(io, &ranges(), entries(&keys))
    });
    refused("bulk load", &fs, &before, &targets, &random, r);
}

#[test]
fn astra05_create_by_compaction() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let (targets, mut random) = (table(), Counter(0));
    let (mut fs, head) = planted(0);
    let before = files(&fs);
    let r = commit(&mut fs, &mut random, |io| {
        trie.compact(io, &head, &ranges())
    });
    refused("compaction", &fs, &before, &targets, &random, r);
}

#[test]
fn astra05_write_to_an_existing_generation() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let (ids, targets, mut random) = (ids(), table(), Counter(0));
    let (mut fs, head) = planted(0);
    let before = files(&fs);
    let r = commit(&mut fs, &mut random, |io| {
        trie.insert(io, &head, &ranges(), &batch(&ids, N, N + 2), &targets)
    });
    refused("insert", &fs, &before, &targets, &random, r);
}

#[test]
fn astra05_settle_check() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let (fs, head) = planted(0);
    let before = files(&fs);
    let r = trie.check_prefix(&fs, &head);
    refused("check_prefix", &fs, &before, &table(), &Counter(0), r);
}

#[test]
fn astra05_settle_trim() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    // A suffix past the committed length, which a trim would cut and sync.
    let (mut fs, head) = planted(100);
    let before = files(&fs);
    let r = trie.trim(&mut fs, &head);
    refused("trim", &fs, &before, &table(), &Counter(0), r);
}

#[test]
fn astra05_open() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let targets = table();
    let (fs, head) = planted(0);
    let before = files(&fs);
    for (what, head) in [("find", head), ("find on an empty head", Head::default())] {
        let r = trie.find(&fs, &head, &ranges(), Domain::Jnk, &junk(1), &targets);
        refused(what, &fs, &before, &targets, &Counter(0), r);
    }
}

#[test]
fn astra05_names_headers_and_digests() {
    let (ctx, keys) = (raw_context(3), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let (_, file, head) = foreign(3);
    assert_eq!(trie.file_name(0), Err(Error::Invalid));
    assert_eq!(trie.named(&head), Err(Error::Invalid));
    assert_eq!(trie.named(&Head::default()), Err(Error::Invalid));
    assert_eq!(trie.obsolete(&head, &Head::default()), Err(Error::Invalid));
    assert_eq!(
        trie.is_orphan("v3-y-00000001.idx", &head),
        Err(Error::Invalid)
    );
    assert_eq!(generation_header(&ctx, Kind::Y, 0), Err(Error::Invalid));
    let frame = &file[120..];
    assert_eq!(
        page_digest(Kind::Y, &ctx, 0, 120, frame),
        Err(Error::Invalid)
    );
    // Outside the module a context of another view cannot exist.
    let c = CONTEXT;
    for view in [3u8, 4, 0x30, 255] {
        let r = FileContext::new(c.tuple, c.environment, c.namespace, c.incarnation, view);
        assert_eq!(r, Err(Error::Invalid), "view {view}");
    }
}

/// Control (passes on b702d23e too): views 0, 1 and 2 are accepted everywhere, and the
/// generation the trie writes is byte for byte the fixture builder's, view byte included.
#[test]
fn views_0_1_2_keep_their_encodings() {
    let keys = HmacKeys(&KFP);
    for view in 0..VIEW_LIMIT {
        let ctx = context(view);
        assert_eq!(ctx.view(), view);
        let trie = y_trie(&ctx, &keys);
        let (ids, targets) = (ids(), table());
        let mut fs = FaultFs::new(60);
        let head = commit(&mut fs, &mut Counter(0), |io| {
            trie.insert(
                io,
                &Head::default(),
                &ranges(),
                &batch(&ids, 0, N),
                &targets,
            )
        })
        .unwrap();
        let (name, file, want) = foreign(view);
        assert_eq!(head, want, "view {view}");
        assert_eq!(files(&fs), BTreeMap::from([(name.clone(), file.clone())]));
        assert_eq!(file[114], view);
        assert_eq!(trie.file_name(0).unwrap(), name);
        trie.check_prefix(&fs, &head).unwrap();
        trie.trim(&mut fs, &head).unwrap();
        for i in 0..N {
            let hit = trie.find(&fs, &head, &ranges(), Domain::Jnk, &junk(i), &targets);
            assert_eq!(hit.unwrap().map(|h| h.index), Some(i), "view {view}");
        }
        let other = format!("v{}-y-00000000.idx", (view + 1) % VIEW_LIMIT);
        assert_eq!(trie.is_orphan(&name, &Head::default()), Ok(true));
        assert_eq!(trie.is_orphan(&other, &Head::default()), Ok(false));
    }
}

/// The same class: malformed live ranges. `first > n` would make compaction drop every live
/// entry as dead, durably; the permanent logs `h` and `q` never start above 0.
#[test]
fn ranges_out_of_order_are_refused_before_io() {
    let (ctx, keys) = (context(0), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let (ids, targets) = (ids(), table());
    let mut fs = FaultFs::new(61);
    let head = commit(&mut fs, &mut Counter(0), |io| {
        trie.insert(
            io,
            &Head::default(),
            &ranges(),
            &batch(&ids, 0, N),
            &targets,
        )
    })
    .unwrap();
    let before = files(&fs);
    let calls = fs.calls();
    let reversed = Ranges {
        j: Live { first: 5, n: 3 },
        ..Ranges::default()
    };
    let r = commit(&mut fs, &mut Counter(10), |io| {
        trie.compact(io, &head, &reversed)
    });
    assert_eq!(r, Err(Error::Invalid), "compaction");
    let r = commit(&mut fs, &mut Counter(10), |io| {
        trie.insert(io, &head, &reversed, &batch(&ids, N, N + 1), &targets)
    });
    assert_eq!(r, Err(Error::Invalid), "insert");
    let r = trie.find(&fs, &head, &reversed, Domain::Jnk, &junk(0), &targets);
    assert_eq!(r, Err(Error::Invalid), "find");
    assert_eq!(fs.calls(), calls, "no file system call");
    assert_eq!(files(&fs), before);
}

#[test]
fn permanent_logs_start_at_zero() {
    let ctx = context(0);
    let keys = HmacKeys(&KFP);
    let trie = Trie {
        kind: Kind::X,
        context: &ctx,
        page_key: &KIDX,
        keys: &keys,
    };
    let pid = ident(Domain::Pid, 1);
    let mut targets = Table::default();
    targets.set(Domain::Pid, 1, &pid, true, true);
    let key = trie.key(Domain::Pid, &pid).unwrap();
    for moved in [
        Ranges {
            h: Live { first: 1, n: 4 },
            ..Ranges::default()
        },
        Ranges {
            q: Live { first: 1, n: 4 },
            h: Live { first: 0, n: 4 },
            ..Ranges::default()
        },
    ] {
        let mut fs = FaultFs::new(62);
        let insert = [Insert {
            domain: Domain::Pid,
            identity: &pid,
            index: 1,
        }];
        let r = commit(&mut fs, &mut Counter(0), |io| {
            trie.insert(io, &Head::default(), &moved, &insert, &targets)
        });
        assert_eq!(r, Err(Error::Invalid), "insert {moved:?}");
        let entry = Entry::new(key, Domain::Pid, 1).unwrap();
        let r = commit(&mut fs, &mut Counter(0), |io| {
            trie.bulk_load(io, &moved, vec![entry])
        });
        assert_eq!(r, Err(Error::Invalid), "bulk load {moved:?}");
        let r = trie.find(&fs, &Head::default(), &moved, Domain::Pid, &pid, &targets);
        assert_eq!(r, Err(Error::Invalid), "find {moved:?}");
        assert_eq!(fs.calls(), 0);
    }
}

/// The same class: a head that is not all zero but has no committed length names nothing
/// under b702d23e, so the settle sweep would delete its generation as an orphan.
#[test]
fn name_helpers_refuse_an_invalid_head() {
    let (ctx, keys) = (context(0), HmacKeys(&KFP));
    let trie = y_trie(&ctx, &keys);
    let bad = Head {
        generation: 5,
        entries: 1,
        ..Head::default()
    };
    assert_eq!(
        trie.is_orphan("v0-y-00000005.idx", &bad),
        Err(Error::Corrupt)
    );
    assert_eq!(trie.named(&bad), Err(Error::Corrupt));
    assert_eq!(trie.obsolete(&bad, &Head::default()), Err(Error::Corrupt));
    assert_eq!(trie.obsolete(&Head::default(), &bad), Err(Error::Corrupt));
}
