//! Round-2 review regressions (independent reviewer, review-impl-b.md). IMPLB-ASTRA-01..03 are red on
//! 4564fb55 (the same checks against the round-1 API: impl-b/scripts/red/review-red.patch);
//! IMPLB-ASTRA-04 is an API change, exercised against impl A's real log reads.
use super::*;
use crate::fs::model::{Crash, Effect, FaultFs, Op};
use crate::log::{Error as LogError, Head as LogHead, Kind as LogKind, Log, Scope};
use zeroize::Zeroizing;

const KFP: [u8; 32] = [0x71; 32];
const KIDX: [u8; 32] = [0x72; 32];

fn junk(i: u64) -> Vec<u8> {
    ident(Domain::Jnk, i)
}

fn table(n: u64) -> Table {
    let mut t = Table::default();
    for i in 0..n {
        t.set(Domain::Jnk, i, &junk(i), true, true);
    }
    t
}

fn ranges(n: u64) -> Ranges {
    Ranges {
        j: Live { first: 0, n },
        ..Ranges::default()
    }
}

/// A committed trie of junk entries 0..n on `fs` (continuing `head`), through the commit path.
fn committed(trie: &Trie<'_>, fs: &mut FaultFs, n: u64, head: &Head, targets: &Table) -> Head {
    let ids: Vec<Vec<u8>> = (0..n).map(junk).collect();
    let start = head.entries;
    let batch: Vec<Insert<'_>> = ids
        .iter()
        .enumerate()
        .skip(usize::try_from(start).unwrap())
        .map(|(i, id)| Insert {
            domain: Domain::Jnk,
            identity: id,
            index: i as u64,
        })
        .collect();
    commit(fs, &mut Counter(start * 10), |io| {
        trie.insert(io, head, &ranges(n), &batch, targets)
    })
    .unwrap()
}

/// IMPLB-ASTRA-01: a committed file of the right length whose stored header differs from the
/// canonical one (version, incarnation, generation) is Corrupt at settle, and nothing changes.
/// Orphan recovery of an interrupted create (a torn header in G+1) still works.
#[test]
fn astra01_settle_refuses_a_damaged_generation_header() {
    let ctx = context(1);
    let keys = HmacKeys(&KFP);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &KIDX,
        keys: &keys,
    };
    let targets = table(8);
    let mut fs = FaultFs::new(31);
    let head = committed(&trie, &mut fs, 3, &Head::default(), &targets);
    let name = trie.file_name(0).unwrap();
    for offset in [9usize, 100, 119] {
        let mut f = fs.fork();
        assert!(f.corrupt(&name, offset, 0x01));
        let before = files(&f);
        assert_eq!(
            settle(&trie, &mut f, &head),
            Err(Error::Corrupt),
            "header byte {offset}"
        );
        assert_eq!(files(&f), before, "header byte {offset}: nothing changed");
    }
    // An interrupted create of G1: a torn header under a name the root does not name.
    let header = generation_header(&ctx, Kind::Y, 1).unwrap();
    fs.put(&trie.file_name(1).unwrap(), &header[..37]);
    settle(&trie, &mut fs, &head).unwrap();
    assert_eq!(fs.names(), [name]);
}

/// IMPLB-ASTRA-02: an interrupted trim, retried successfully in the same process, leaves the
/// committed length durable: inspected after a synced-only reboot, before any further settle.
fn retried_trim(op: Op, effect: Effect) {
    let ctx = context(1);
    let keys = HmacKeys(&KFP);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &KIDX,
        keys: &keys,
    };
    let targets = table(8);
    let name = trie.file_name(0).unwrap();
    let mut base = FaultFs::new(32);
    let old = committed(&trie, &mut base, 3, &Head::default(), &targets);
    // A later commit's pages, synced, whose root was never published: a durable suffix.
    let _lost = committed(&trie, &mut base, 6, &old, &targets);
    assert!(base.durable(&name).unwrap().len() as u64 > old.committed_length);
    let mut probe = base.fork();
    let start = probe.calls();
    settle(&trie, &mut probe, &old).unwrap();
    let at = probe
        .trace()
        .into_iter()
        .find(|c| c.index >= start && c.op == op && c.name == name)
        .unwrap()
        .index;
    let mut f = base.fork();
    f.fail_at(at, FsError::Io, effect);
    assert!(settle(&trie, &mut f, &old).is_err(), "{op:?} fails");
    settle(&trie, &mut f, &old).unwrap();
    f.reboot(Crash::Drop);
    assert_eq!(
        f.get(&name).unwrap().len() as u64,
        old.committed_length,
        "{op:?} {effect:?}: the retried settle made the committed length durable"
    );
}

#[test]
fn astra02_truncate_error_then_retry() {
    retried_trim(Op::Truncate, Effect::Full);
}

#[test]
fn astra02_sync_error_then_retry() {
    retried_trim(Op::Sync, Effect::None);
}

/// IMPLB-ASTRA-03: 2^56 - 1 is the largest index; 2^56 is Invalid at construction, and a
/// bulk load of an entry holding it is Invalid with no writes, never encoded as index 0.
#[test]
fn astra03_bulk_index_limit() {
    let ctx = context(1);
    let keys = HmacKeys(&KFP);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &KIDX,
        keys: &keys,
    };
    let wide = ranges((1u64 << 56) + 1);
    let id = junk(1);
    let key = trie.key(Domain::Jnk, &id).unwrap();
    let top = (1u64 << 56) - 1;
    let mut fs = FaultFs::new(33);
    let entry = Entry::new(key, Domain::Jnk, top).unwrap();
    assert_eq!(entry.index(), top);
    let head = commit(&mut fs, &mut Counter(0), |io| {
        trie.bulk_load(io, &wide, vec![entry])
    })
    .unwrap();
    let mut targets = Table::default();
    targets.set(Domain::Jnk, top, &id, true, true);
    let hit = trie
        .find(&fs, &head, &wide, Domain::Jnk, &id, &targets)
        .unwrap();
    assert_eq!(hit.map(|h| h.index), Some(top));
    assert_eq!(
        Entry::new(key, Domain::Jnk, 1u64 << 56),
        Err(Error::Invalid)
    );
    // An entry built inside the module bypasses the constructor: bulk load still refuses it
    // before creating anything.
    let mut fs = FaultFs::new(34);
    let raw = Entry {
        key,
        tag: Domain::Jnk.tag(),
        index: 1u64 << 56,
    };
    let r = commit(&mut fs, &mut Counter(0), |io| {
        trie.bulk_load(io, &wide, vec![raw])
    });
    assert_eq!(r, Err(Error::Invalid));
    assert!(fs.names().is_empty(), "no writes");
    assert!(fs.mutation_points().is_empty(), "no write, sync or rename");
    // The insert path refuses it as well.
    let insert = [Insert {
        domain: Domain::Jnk,
        identity: &id,
        index: 1u64 << 56,
    }];
    let r = commit(&mut fs, &mut Counter(0), |io| {
        trie.insert(io, &Head::default(), &wide, &insert, &targets)
    });
    assert_eq!(r, Err(Error::Invalid));
    assert!(fs.mutation_points().is_empty());
}

/// Verified `h` reads through the directory handle the trie operation passes (IMPLB-ASTRA-04).
/// History record v1: `u8(1)` ‖ payload id(32) ‖ ...
struct LogTargets<'l> {
    log: &'l Log,
    head: &'l LogHead,
}
impl<F: Fs> Targets<F> for LogTargets<'_> {
    fn same(
        &self,
        fs: &F,
        domain: Domain,
        index: u64,
        identity: &[u8],
    ) -> Result<Option<Status>, Error> {
        if domain != Domain::Pid {
            return Err(Error::Invalid);
        }
        let record = self
            .log
            .read(fs, self.head, index)
            .map_err(|e| match e {
                LogError::Corrupt | LogError::Rollback => Error::Corrupt,
                LogError::Invalid => Error::Invalid,
                LogError::Fs(e) => Error::Fs(e),
                LogError::Random => Error::Random,
            })?
            .ok_or(Error::Corrupt)?;
        let id = record.plaintext.get(1..33).ok_or(Error::Corrupt)?;
        let live = Status {
            live: true,
            consistent: true,
        };
        Ok((id == identity).then_some(live))
    }
}

/// IMPLB-ASTRA-04: insert and find compare candidates by verified log reads through the same
/// `FaultFs` handle the trie operation holds; a read failure propagates before any write.
#[test]
fn astra04_candidates_are_read_through_the_same_handle() {
    let mut fs = FaultFs::new(41);
    let scope = Scope::new(CONTEXT.namespace, CONTEXT.incarnation, 0, LogKind::History).unwrap();
    let log = Log::new(scope.clone(), Zeroizing::new([0x43; 32]));
    let mut lhead = LogHead::default();
    let pids: Vec<Vec<u8>> = (0..4).map(|i| ident(Domain::Pid, i % 3)).collect();
    let mut nonces = Counter(900);
    for pid in &pids {
        let plaintext = [&[1u8][..], pid, b"public history text"].concat();
        let mut touched = Touched::default();
        lhead = log
            .append(&mut fs, &mut nonces, &lhead, &plaintext, &mut touched)
            .unwrap();
        touched.sync(&mut fs).unwrap();
    }
    let ctx = context(0);
    let keys = HmacKeys(&KFP);
    let trie = Trie {
        kind: Kind::X,
        context: &ctx,
        page_key: &KIDX,
        keys: &keys,
    };
    let ranges = Ranges {
        h: Live { first: 0, n: 4 },
        ..Ranges::default()
    };
    let targets = LogTargets {
        log: &log,
        head: &lhead,
    };
    let batch: Vec<Insert<'_>> = (0..3)
        .map(|i| Insert {
            domain: Domain::Pid,
            identity: &pids[i],
            index: i as u64,
        })
        .collect();
    let head = commit(&mut fs, &mut Counter(0), |io| {
        trie.insert(io, &Head::default(), &ranges, &batch, &targets)
    })
    .unwrap();
    // A lookup reads its candidate through the log.
    let hit = trie
        .find(&fs, &head, &ranges, Domain::Pid, &pids[1], &targets)
        .unwrap();
    assert_eq!(hit.map(|h| h.index), Some(1));
    // Record 3 repeats record 0's payload: the candidate read finds it present.
    let repeat = [Insert {
        domain: Domain::Pid,
        identity: &pids[3],
        index: 3,
    }];
    let before = (files(&fs), fs.mutation_points().len());
    let r = commit(&mut fs, &mut Counter(50), |io| {
        trie.insert(io, &head, &ranges, &repeat, &targets)
    });
    assert_eq!(r, Err(Error::Invalid));
    assert_eq!((files(&fs), fs.mutation_points().len()), before);
    // A failing candidate read (an I/O error on the log's first read) propagates, unwritten.
    let mut probe = fs.fork();
    let start = probe.calls();
    let _ = commit(&mut probe, &mut Counter(50), |io| {
        trie.insert(io, &head, &ranges, &repeat, &targets)
    });
    let segment = scope.segment_name(0).unwrap();
    let meta = scope.meta_name().unwrap();
    let at = probe
        .trace()
        .into_iter()
        .find(|c| c.index >= start && c.op == Op::Read && (c.name == segment || c.name == meta))
        .unwrap()
        .index;
    let mut f = fs.fork();
    f.fail_at(at, FsError::Io, Effect::None);
    let r = commit(&mut f, &mut Counter(50), |io| {
        trie.insert(io, &head, &ranges, &repeat, &targets)
    });
    assert_eq!(r, Err(Error::Fs(FsError::Io)));
    assert_eq!((files(&f), f.mutation_points().len()), before);
    // Corruption of the candidate's frame is Corrupt, again before any write.
    let mut f = fs.fork();
    assert!(f.corrupt(&segment, 150, 0x01));
    let r = commit(&mut f, &mut Counter(50), |io| {
        trie.insert(io, &head, &ranges, &repeat, &targets)
    });
    assert_eq!(r, Err(Error::Corrupt));
    assert_eq!(f.mutation_points().len(), before.1);
}
