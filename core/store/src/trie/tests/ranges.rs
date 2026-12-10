//! STORE-ACTIVATION L1: the range rule at the seam between the logs and the tries (§1.7).
//! [`Ranges::from_heads`] builds `[first_live_index, n)` for each of one view's four log heads
//! after checking each head against §1.2's rules for its kind. A permanent head whose lower
//! bound is not 0, or any head with a reversed or out-of-range live start, is `Corrupt`: no
//! ranges are built, so a displaced bound is never normalized away. Literal ranges built inside
//! this module are still refused by [`Ranges::validate`] (entry.rs).
use super::*;
use crate::log::{Head as LogHead, Kind as LogKind, JUNK_WINDOW};

/// A structurally valid head of `kind` for a live range `[first, n)` (`n` > 0 needs
/// `first` < `n`); `peaks` = popcount(`n`).
fn valid(kind: LogKind, first: u64, n: u64) -> LogHead {
    if n == 0 {
        return LogHead::default();
    }
    let (tail_segment, first_live_segment) = match kind {
        LogKind::History | LogKind::Quarantine => (0, 0),
        _ => (2, u32::from(first > 0)),
    };
    let tail_segment = tail_segment.min((n - 1) as u32);
    let head = LogHead {
        n,
        tail_segment,
        tail_length: 1000,
        first_live_segment: first_live_segment.min(tail_segment),
        first_live_index: first,
        aux1: if kind == LogKind::Junk { 700 } else { 0 },
        aux2: if kind == LogKind::Junk { 300 } else { 0 },
        peaks: vec![[0; 32]; n.count_ones() as usize],
    };
    head.validate(kind).unwrap();
    head
}

fn permanent() -> Vec<LogHead> {
    [0, 1, 5, 1 << 40]
        .into_iter()
        .map(|n| valid(LogKind::History, 0, n))
        .collect()
}

fn evictable(kind: LogKind) -> Vec<LogHead> {
    [
        (0, 0),
        (0, 1),
        (0, 9),
        (4, 9),
        (8, 9),
        ((1 << 40) - 1, 1 << 40),
    ]
    .into_iter()
    .map(|(first, n)| valid(kind, first, n))
    .collect()
}

/// Every valid head quadruple (here 4 × 4 × 6 × 6 of them) gives the heads' own live ranges,
/// which every trie entry point accepts.
#[test]
fn from_heads_takes_each_heads_live_range() {
    let (hs, qs) = (permanent(), permanent());
    let (es, js) = (evictable(LogKind::Receive), evictable(LogKind::Junk));
    let mut count = 0;
    for h in &hs {
        for q in &qs {
            for e in &es {
                for j in &js {
                    let r = Ranges::from_heads(h, q, e, j).unwrap();
                    let live = |head: &LogHead| Live {
                        first: head.first_live_index,
                        n: head.n,
                    };
                    assert_eq!((r.h, r.q, r.e, r.j), (live(h), live(q), live(e), live(j)));
                    assert_eq!(r.validate(), Ok(()));
                    assert_eq!((r.h.first, r.q.first), (0, 0));
                    for (domain, head) in [
                        (Domain::Pid, h),
                        (Domain::Qdg, q),
                        (Domain::Lid, e),
                        (Domain::Lpl, e),
                        (Domain::Rpl, e),
                        (Domain::Jnk, j),
                    ] {
                        assert_eq!(r.of(domain), live(head));
                    }
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 4 * 4 * 6 * 6);
    let empty = LogHead::default();
    assert_eq!(
        Ranges::from_heads(&empty, &empty, &empty, &empty),
        Ok(Ranges::default())
    );
}

/// Ranges from real heads drive a trie: an `e` range whose start moved past an entry makes
/// that entry dead (find skips it without a candidate read), while the live one is found.
#[test]
fn from_heads_ranges_are_accepted_by_the_trie() {
    let ctx = context(0);
    let keys = HmacKeys(&[0x61; 32]);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &[0x62; 32],
        keys: &keys,
    };
    let ids: Vec<Vec<u8>> = (0..9).map(|i| ident(Domain::Lid, i)).collect();
    let mut targets = Table::default();
    for (i, id) in ids.iter().enumerate() {
        targets.set(Domain::Lid, i as u64, id, true, true);
    }
    let empty = LogHead::default();
    let all = Ranges::from_heads(&empty, &empty, &valid(LogKind::Receive, 0, 9), &empty).unwrap();
    let batch: Vec<Insert<'_>> = (0..9)
        .map(|i| Insert {
            domain: Domain::Lid,
            identity: &ids[i],
            index: i as u64,
        })
        .collect();
    let mut fs = FaultFs::new(80);
    let head = commit(&mut fs, &mut Counter(0), |io| {
        trie.insert(io, &Head::default(), &all, &batch, &targets)
    })
    .unwrap();
    let later = Ranges::from_heads(&empty, &empty, &valid(LogKind::Receive, 4, 9), &empty).unwrap();
    let find = |ranges: &Ranges, i: usize| {
        trie.find(&fs, &head, ranges, Domain::Lid, &ids[i], &targets)
            .unwrap()
            .map(|h| h.index)
    };
    assert_eq!(find(&all, 2), Some(2));
    targets.reads.borrow_mut().clear();
    assert_eq!(find(&later, 2), None, "evicted by the e range");
    assert!(
        targets.reads.borrow().is_empty(),
        "dead entries are not read"
    );
    assert_eq!(find(&later, 6), Some(6));
}

/// A permanent head with a displaced lower bound, or any head breaking §1.2, is `Corrupt`:
/// `from_heads` never normalizes it into an acceptable range.
#[test]
fn from_heads_refuses_heads_that_break_the_range_rule() {
    let empty = LogHead::default();
    let base = valid(LogKind::History, 0, 9);
    let displaced = [
        LogHead {
            first_live_index: 1,
            ..base.clone()
        },
        LogHead {
            first_live_segment: 1,
            tail_segment: 1,
            ..base.clone()
        },
        LogHead {
            first_live_segment: 1,
            first_live_index: 1,
            tail_segment: 1,
            ..base.clone()
        },
    ];
    for bad in &displaced {
        assert_eq!(
            Ranges::from_heads(bad, &empty, &empty, &empty),
            Err(Error::Corrupt),
            "h {bad:?}"
        );
        assert_eq!(
            Ranges::from_heads(&empty, bad, &empty, &empty),
            Err(Error::Corrupt),
            "q {bad:?}"
        );
    }
    for kind in [LogKind::Receive, LogKind::Junk] {
        let ok = valid(kind, 4, 9);
        let broken = [
            // first == n and first > n for a non-empty log.
            LogHead {
                first_live_index: 9,
                ..ok.clone()
            },
            LogHead {
                first_live_index: 12,
                ..ok.clone()
            },
            // The live segment range reversed.
            LogHead {
                first_live_segment: 3,
                ..ok.clone()
            },
            // An empty log with a live start.
            LogHead {
                first_live_index: 1,
                ..LogHead::default()
            },
            // peaks not popcount(n).
            LogHead {
                peaks: vec![],
                ..ok.clone()
            },
        ];
        for bad in &broken {
            assert!(bad.validate(kind).is_err(), "{kind:?} fixture {bad:?}");
            let r = match kind {
                LogKind::Receive => Ranges::from_heads(&empty, &empty, bad, &empty),
                _ => Ranges::from_heads(&empty, &empty, &empty, bad),
            };
            assert_eq!(r, Err(Error::Corrupt), "{kind:?} {bad:?}");
        }
    }
    // A j window over its 8 MiB bound.
    let wide = LogHead {
        aux1: JUNK_WINDOW + 301,
        ..valid(LogKind::Junk, 4, 9)
    };
    assert_eq!(
        Ranges::from_heads(&empty, &empty, &empty, &wide),
        Err(Error::Corrupt)
    );
    // A head is checked for the kind of its position: a valid e head with a live start is not a
    // valid h head.
    let e = valid(LogKind::Receive, 4, 9);
    assert_eq!(
        Ranges::from_heads(&e, &empty, &empty, &empty),
        Err(Error::Corrupt)
    );
}
