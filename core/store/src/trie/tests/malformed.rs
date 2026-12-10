//! §1.13 bounds and format checks: malformed pages, references and heads are
//! `Corrupt`, never absent, and bounds are checked before any read.
use super::super::format::Page;
use super::*;

fn leaf(depth: u8, entries: &[([u8; 16], u8, u64)]) -> Vec<u8> {
    let mut out = vec![0, depth];
    out.extend((entries.len() as u16).to_be_bytes());
    for (key, tag, index) in entries {
        out.extend(
            Entry {
                key: *key,
                tag: *tag,
                index: *index,
            }
            .encode(),
        );
    }
    out
}

fn decode(plain: &[u8], depth: u8, path: [u8; 16], kind: Kind) -> Result<Page, Error> {
    let mut ranges = wide();
    ranges.e.n = 100;
    Page::decode(plain, depth, &path, kind, &ranges)
}

#[test]
fn malformed_pages_reject() {
    let k = [0x42; 16];
    let ok = leaf(1, &[(k, 3, 1), (k, 3, 2)]);
    assert!(decode(&ok, 1, k, Kind::Y).is_ok());
    let cases: Vec<(Vec<u8>, u8, [u8; 16], Kind)> = vec![
        (ok.clone(), 2, k, Kind::Y),                       // depth mismatch
        (ok.clone(), 1, k, Kind::X),                       // y tags in an x trie
        (ok.clone(), 1, [0x52; 16], Kind::Y),              // prefix not shared
        (leaf(1, &[(k, 3, 2), (k, 3, 1)]), 1, k, Kind::Y), // unsorted
        (leaf(1, &[(k, 3, 1), (k, 3, 1)]), 1, k, Kind::Y), // duplicate
        (leaf(1, &[(k, 9, 1)]), 1, k, Kind::Y),            // unknown tag
        (leaf(1, &[(k, 3, 100)]), 1, k, Kind::Y),          // index ≥ n
        (leaf(1, &[]), 1, k, Kind::Y),                     // empty non-root leaf
        ([&ok[..], &[0]].concat(), 1, k, Kind::Y),         // trailing byte
        (ok[..ok.len() - 1].to_vec(), 1, k, Kind::Y),      // truncated
        (vec![2, 1, 0, 0], 1, k, Kind::Y),                 // unknown page type
        (vec![1, 3, 0, 0], 3, k, Kind::Y),                 // empty bitmap
        ([&[1, 32, 0, 1][..], &[0; 44]].concat(), 32, k, Kind::Y), // internal at 32
        ([&[1, 3, 0, 3][..], &[0; 44]].concat(), 3, k, Kind::Y), // bitmap vs length
    ];
    for (i, (plain, depth, path, kind)) in cases.iter().enumerate() {
        assert!(decode(plain, *depth, *path, *kind).is_err(), "case {i}");
    }
    // Capacity: 129 entries at depth 1, 17 at the terminal depth, 17 of one key anywhere.
    let many: Vec<_> = (0..129u64)
        .map(|i| {
            (
                [0x40, i as u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                3,
                1,
            )
        })
        .collect();
    assert!(decode(&leaf(1, &many[..128]), 1, [0x40; 16], Kind::Y).is_ok());
    assert!(decode(&leaf(1, &many), 1, [0x40; 16], Kind::Y).is_err());
    let same: Vec<_> = (0..17u64).map(|i| (k, 3, i)).collect();
    assert!(decode(&leaf(32, &same[..16]), 32, k, Kind::Y).is_ok());
    assert!(decode(&leaf(32, &same), 32, k, Kind::Y).is_err());
    assert!(decode(&leaf(0, &same), 0, k, Kind::Y).is_err());
}

#[test]
fn malformed_heads_reject() {
    assert!(Head::decode(&[0; HEAD_LEN]).is_ok());
    assert!(Head::decode(&[0; HEAD_LEN - 1]).is_err());
    let good = Head {
        generation: 1,
        committed_length: 500,
        live_bytes: 300,
        entries: 4,
        dangling_bound: 0,
        root_offset: 400,
        root_length: 96,
        root_digest: [5; 32],
    };
    assert!(good.validate().is_ok());
    let bad = [
        Head {
            generation: 1,
            ..Head::default()
        },
        Head {
            root_digest: [1; 32],
            ..Head::default()
        },
        Head {
            root_offset: 119,
            ..good
        },
        Head {
            root_length: 43,
            ..good
        },
        Head {
            root_length: 3117,
            ..good
        },
        Head {
            committed_length: 499,
            ..good
        },
        Head {
            live_bytes: 501,
            ..good
        },
        Head {
            live_bytes: 219,
            ..good
        },
        Head {
            root_offset: u64::MAX,
            ..good
        },
    ];
    for (i, h) in bad.iter().enumerate() {
        assert!(h.validate().is_err(), "case {i}");
        assert!(Head::decode(&h.encode()).is_err(), "decode {i}");
    }
}

/// A reference out of bounds is refused before any read; an unreadable branch is
/// `Corrupt`, never absent.
#[test]
fn bad_references_reject_before_reading() {
    let ctx = context(2);
    let keys = HmacKeys(&[9; 32]);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &[8; 32],
        keys: &keys,
    };
    let mut store = FaultFs::new(3);
    let mut random = Counter::default();
    let mut targets = Table::default();
    let ranges = wide();
    let id = ident(Domain::Lid, 1);
    targets.set(Domain::Lid, 1, &id, true, true);
    let batch = [Insert {
        domain: Domain::Lid,
        identity: &id,
        index: 1,
    }];
    let head = commit(&mut store, &mut random, |io| {
        trie.insert(io, &Head::default(), &ranges, &batch, &targets)
    })
    .unwrap();
    let variants = [
        Head {
            root_digest: [0; 32],
            ..head
        },
        Head {
            root_offset: head.root_offset + 1,
            ..head
        },
        Head {
            generation: 1,
            ..head
        },
        Head {
            root_length: head.root_length + 1,
            committed_length: head.committed_length + 1,
            ..head
        },
    ];
    for (i, h) in variants.iter().enumerate() {
        let r = trie.find(&store, h, &ranges, Domain::Lid, &id, &targets);
        assert_eq!(r, Err(Error::Corrupt), "variant {i}");
    }
    let before = reads(&store);
    let r = super::super::format::Ref {
        offset: 100,
        length: 60,
        digest: [0; 32],
    };
    let reader = super::super::read::Reader::new(&trie, &store, &head, &ranges).unwrap();
    assert!(reader.load(&r, 0, &[0; 16]).is_err());
    let r = super::super::format::Ref {
        offset: head.committed_length,
        length: 60,
        digest: [0; 32],
    };
    assert!(reader.load(&r, 0, &[0; 16]).is_err());
    assert_eq!(
        reads(&store),
        before,
        "no read for an out-of-bounds reference"
    );
    // A lookup in the wrong domain for the trie, or with the wrong key-data length.
    let pid = ident(Domain::Pid, 1);
    let r = trie.find(&store, &head, &ranges, Domain::Pid, &pid, &targets);
    assert_eq!(r, Err(Error::Invalid));
    let r = trie.find(&store, &head, &ranges, Domain::Lid, &id[..31], &targets);
    assert_eq!(r, Err(Error::Invalid));
    // A missing generation file is Corrupt; an I/O failure of a read stays an I/O error.
    let name = trie.file_name(0).unwrap();
    let gone = store.fork();
    gone.delete(&name);
    let r = trie.find(&gone, &head, &ranges, Domain::Lid, &id, &targets);
    assert_eq!(r, Err(Error::Corrupt));
    store.fail_at(store.calls(), FsError::Io, crate::fs::model::Effect::None);
    let r = trie.find(&store, &head, &ranges, Domain::Lid, &id, &targets);
    assert_eq!(r, Err(Error::Fs(FsError::Io)));
}
