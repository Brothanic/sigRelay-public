//! A failure at every file system call of a commit's trie writes (insert into an empty
//! trie, a splitting insert, compaction, bulk load), with no, torn or full effect:
//! the operation is refused, the committed generation still reads, and after settle a
//! retry yields exactly the bytes and head of a run that never failed.
use super::*;
use crate::fs::model::Effect;

pub(super) struct Fixture {
    pub ctx: FileContext,
    pub keys: [u8; 32],
    pub kidx: [u8; 32],
    pub targets: Table,
    pub ranges: Ranges,
    pub ids: Vec<(Vec<u8>, u64)>,
}

impl Fixture {
    pub fn new() -> Self {
        let mut targets = Table::default();
        let ids: Vec<(Vec<u8>, u64)> = (0..300).map(|i| (ident(Domain::Jnk, i), i)).collect();
        for (id, i) in &ids {
            targets.set(Domain::Jnk, *i, id, true, true);
        }
        let ranges = Ranges {
            j: Live { first: 0, n: 400 },
            ..Ranges::default()
        };
        Self {
            ctx: context(1),
            keys: [6; 32],
            kidx: [7; 32],
            targets,
            ranges,
            ids,
        }
    }

    pub fn batch(&self, from: usize, to: usize) -> Vec<Insert<'_>> {
        self.ids[from..to]
            .iter()
            .map(|(id, n)| Insert {
                domain: Domain::Jnk,
                identity: id,
                index: *n,
            })
            .collect()
    }
}

pub(super) type Op<'a> = dyn Fn(&Trie<'_>, &mut Io<'_, FaultFs>, &Head) -> Result<Head, Error> + 'a;

/// One case: the committed state before, the head naming it, the entries it holds.
pub(super) struct Case<'a> {
    pub name: &'static str,
    pub base: FaultFs,
    pub head: Head,
    pub present: &'a [(Vec<u8>, u64)],
    pub ranges: Ranges,
    pub op: Box<Op<'a>>,
}

pub(super) fn with_trie<T>(f: &Fixture, run: impl FnOnce(&Trie<'_>) -> T) -> T {
    let keys = HmacKeys(&f.keys);
    let trie = Trie {
        kind: Kind::Y,
        context: &f.ctx,
        page_key: &f.kidx,
        keys: &keys,
    };
    run(&trie)
}

/// The four cases, each from a durable (synced) committed state.
pub(super) fn cases(f: &Fixture) -> Vec<Case<'_>> {
    with_trie(f, |trie| {
        let mut base = FaultFs::new(11);
        let mut random = Counter::default();
        let batch = f.batch(0, 120);
        let head = commit(&mut base, &mut random, |io| {
            trie.insert(io, &Head::default(), &f.ranges, &batch, &f.targets)
        })
        .unwrap();
        let evicted = Ranges {
            j: Live { first: 50, n: 400 },
            ..f.ranges
        };
        let mut dead = head;
        dead.add_dangling(50);
        let entries: Vec<Entry> = f
            .ids
            .iter()
            .map(|(id, n)| Entry::new(trie.key(Domain::Jnk, id).unwrap(), Domain::Jnk, *n).unwrap())
            .collect();
        vec![
            Case {
                name: "first insert",
                base: FaultFs::new(12),
                head: Head::default(),
                present: &[],
                ranges: f.ranges,
                op: Box::new(move |t: &Trie<'_>, io: &mut Io<'_, FaultFs>, h: &Head| {
                    t.insert(io, h, &f.ranges, &f.batch(0, 3), &f.targets)
                }),
            },
            Case {
                name: "splitting insert",
                base: base.fork(),
                head,
                present: &f.ids[..120],
                ranges: f.ranges,
                op: Box::new(move |t: &Trie<'_>, io: &mut Io<'_, FaultFs>, h: &Head| {
                    t.insert(io, h, &f.ranges, &f.batch(120, 140), &f.targets)
                }),
            },
            Case {
                name: "compaction",
                base: base.fork(),
                head: dead,
                present: &f.ids[50..120],
                ranges: evicted,
                op: Box::new(move |t: &Trie<'_>, io: &mut Io<'_, FaultFs>, h: &Head| {
                    t.compact(io, h, &evicted)
                }),
            },
            Case {
                name: "bulk load",
                base: FaultFs::new(13),
                head: Head::default(),
                present: &[],
                ranges: f.ranges,
                op: Box::new(move |t: &Trie<'_>, io: &mut Io<'_, FaultFs>, _: &Head| {
                    t.bulk_load(io, &f.ranges, entries.clone())
                }),
            },
        ]
    })
}

/// Run the case's operation and the commit's syncs on `fs`.
pub(super) fn run(trie: &Trie<'_>, case: &Case<'_>, fs: &mut FaultFs) -> Result<Head, Error> {
    commit(fs, &mut Counter(1000), |io| (case.op)(trie, io, &case.head))
}

/// The committed entries of the case still read under its old head.
pub(super) fn intact(trie: &Trie<'_>, f: &Fixture, case: &Case<'_>, fs: &FaultFs, what: &str) {
    for (id, n) in case.present {
        let hit = trie
            .find(fs, &case.head, &case.ranges, Domain::Jnk, id, &f.targets)
            .unwrap();
        assert_eq!(hit.map(|h| h.index), Some(*n), "{}: {what}", case.name);
    }
}

#[test]
fn failures_refuse_and_retry_exactly() {
    let f = Fixture::new();
    with_trie(&f, |trie| {
        for case in cases(&f) {
            let mut clean = case.base.fork();
            let start = clean.calls();
            let expected = run(trie, &case, &mut clean).unwrap();
            let calls = clean.calls() - start;
            assert!(calls > 0);
            let plans = [
                (FsError::Io, Effect::None),
                (FsError::Io, Effect::Torn),
                (FsError::Io, Effect::Full),
                (FsError::StorageFull, Effect::None),
            ];
            for k in 0..calls {
                for (error, effect) in plans {
                    let what = format!("call {k} {error:?} {effect:?}");
                    let mut fs = case.base.fork();
                    fs.fail_at(start + k, error, effect);
                    assert_eq!(
                        run(trie, &case, &mut fs),
                        Err(Error::Fs(error)),
                        "{}: {what}",
                        case.name
                    );
                    intact(trie, &f, &case, &fs, &what);
                    settle(trie, &mut fs, &case.head).unwrap();
                    assert_eq!(
                        run(trie, &case, &mut fs),
                        Ok(expected),
                        "{}: {what}",
                        case.name
                    );
                    assert_eq!(files(&fs), files(&clean), "{}: {what}", case.name);
                }
            }
        }
    });
}

/// A refused insert (identity rule) writes nothing and draws no nonce; an empty batch
/// is no change at all.
#[test]
fn refusals_write_nothing() {
    let f = Fixture::new();
    with_trie(&f, |trie| {
        let mut fs = FaultFs::new(5);
        let one = f.batch(1, 2);
        let head = commit(&mut fs, &mut Counter(0), |io| {
            trie.insert(io, &Head::default(), &f.ranges, &one, &f.targets)
        })
        .unwrap();
        let before = files(&fs);
        let mutations = fs.mutation_points().len();
        let mut random = Counter(5);
        let again = [Insert {
            domain: Domain::Jnk,
            identity: &f.ids[1].0,
            index: 2,
        }];
        let r = commit(&mut fs, &mut random, |io| {
            trie.insert(io, &head, &f.ranges, &again, &f.targets)
        });
        assert_eq!(r, Err(Error::Invalid));
        assert_eq!(random.0, 5);
        let r = commit(&mut fs, &mut random, |io| {
            trie.insert(io, &head, &f.ranges, &[], &f.targets)
        });
        assert_eq!(r, Ok(head));
        assert_eq!(files(&fs), before);
        assert_eq!(
            fs.mutation_points().len(),
            mutations,
            "no write, sync or rename"
        );
    });
}
