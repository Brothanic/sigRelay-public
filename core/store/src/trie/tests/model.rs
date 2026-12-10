//! Randomized check against a plain model of a `y` trie under receive-like traffic:
//! `lid` per record, `lpl` replaced by the newest frame of its payload, `jnk` admitted
//! and re-admitted after eviction, prefix evictions of `e` and `j`, compaction on the
//! §1.7 trigger. Every lookup agrees with the model; evicted frames are never read;
//! `entries` ≥ live entries and `entries − live ≤ dangling_bound` at every step, with
//! equality and a zero bound after compaction. Also reports typical lookup depth.
use super::*;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

#[derive(Default)]
struct Model {
    lid: Vec<(Vec<u8>, u64)>,
    payload_newest: BTreeMap<u64, u64>,
    junk: BTreeMap<u64, u64>,
    e: Live,
    j: Live,
}
impl Model {
    fn live_entries(&self) -> u64 {
        let lid = self.lid.iter().filter(|(_, n)| self.e.contains(*n)).count() as u64;
        let lpl = self
            .payload_newest
            .values()
            .filter(|n| self.e.contains(**n))
            .count() as u64;
        let jnk = self.junk.values().filter(|n| self.j.contains(**n)).count() as u64;
        lid + lpl + jnk
    }
}

struct Sim {
    store: FaultFs,
    random: Counter,
    targets: Table,
    head: Head,
    m: Model,
    rng: Rng,
}

impl Sim {
    fn ranges(&self) -> Ranges {
        Ranges {
            e: self.m.e,
            j: self.m.j,
            ..Ranges::default()
        }
    }

    fn insert(&mut self, trie: &Trie<'_>, batch: &[Insert<'_>]) {
        let ranges = self.ranges();
        let (head, targets) = (&self.head, &self.targets);
        self.head = commit(&mut self.store, &mut self.random, |io| {
            trie.insert(io, head, &ranges, batch, targets)
        })
        .unwrap();
    }

    /// A processed receive: `lid` and the payload's `lpl` on one new `e` record.
    fn receive(&mut self, trie: &Trie<'_>) {
        let n = self.m.e.n;
        let lid = ident(Domain::Lid, n);
        let payload = self.rng.below(40);
        let pay = ident(Domain::Lpl, payload);
        self.m.e.n += 1;
        self.targets.set(Domain::Lid, n, &lid, true, true);
        self.targets.set(Domain::Lpl, n, &pay, true, true);
        let batch = [
            Insert {
                domain: Domain::Lid,
                identity: &lid,
                index: n,
            },
            Insert {
                domain: Domain::Lpl,
                identity: &pay,
                index: n,
            },
        ];
        self.insert(trie, &batch);
        self.m.lid.push((lid, n));
        self.m.payload_newest.insert(payload, n);
    }

    /// New junk, or junk re-admitted after its eviction.
    fn junk(&mut self, trie: &Trie<'_>) {
        let n = self.m.j.n;
        let j = self.m.j;
        let evicted: Vec<u64> = self
            .m
            .junk
            .iter()
            .filter(|(_, i)| !j.contains(**i))
            .map(|(k, _)| *k)
            .collect();
        let which = if evicted.is_empty() || self.rng.below(2) == 0 {
            10_000 + n
        } else {
            evicted[self.rng.below(evicted.len() as u64) as usize]
        };
        let id = ident(Domain::Jnk, which);
        self.m.j.n += 1;
        self.targets.set(Domain::Jnk, n, &id, true, true);
        let batch = [Insert {
            domain: Domain::Jnk,
            identity: &id,
            index: n,
        }];
        self.insert(trie, &batch);
        self.m.junk.insert(which, n);
    }

    /// Prefix eviction; the evicted targets disappear, so reading one would fail.
    fn evict(&mut self, e: bool) {
        let (live, max, per) = if e {
            (self.m.e, 20, 2)
        } else {
            (self.m.j, 10, 1)
        };
        let count = self.rng.below(live.n - live.first + 1).min(max);
        for i in live.first..live.first + count {
            let tags: &[Domain] = if e {
                &[Domain::Lid, Domain::Lpl]
            } else {
                &[Domain::Jnk]
            };
            for d in tags {
                self.targets.rows.remove(&(d.tag(), i));
            }
        }
        if e {
            self.m.e.first += count;
        } else {
            self.m.j.first += count;
        }
        // An e seal's y_written (2 per record), or 1 per evicted junk frame.
        self.head.add_dangling(per * count);
    }

    fn found(&self, trie: &Trie<'_>, domain: Domain, identity: &[u8]) -> Option<u64> {
        let ranges = self.ranges();
        let hit = trie.find(
            &self.store,
            &self.head,
            &ranges,
            domain,
            identity,
            &self.targets,
        );
        hit.unwrap().map(|h| h.index)
    }

    /// One live-or-evicted lookup per domain, against the model.
    fn lookups(&mut self, trie: &Trie<'_>, step: u64) {
        let pick = self.rng.below(self.m.lid.len() as u64) as usize;
        if let Some((id, n)) = self.m.lid.get(pick) {
            let want = self.m.e.contains(*n).then_some(*n);
            assert_eq!(self.found(trie, Domain::Lid, id), want, "step {step}");
        }
        let payload = self.rng.below(40);
        let newest = self.m.payload_newest.get(&payload).copied();
        let want = newest.filter(|n| self.m.e.contains(*n));
        let got = self.found(trie, Domain::Lpl, &ident(Domain::Lpl, payload));
        assert_eq!(got, want, "step {step}");
        let pick = self.rng.below(self.m.junk.len() as u64) as usize;
        if let Some((which, n)) = self.m.junk.iter().nth(pick) {
            let want = self.m.j.contains(*n).then_some(*n);
            let got = self.found(trie, Domain::Jnk, &ident(Domain::Jnk, *which));
            assert_eq!(got, want, "step {step}");
        }
    }
}

/// Returns the number of compactions.
fn run(steps: u64, seed: u64) -> u64 {
    let ctx = context(2);
    let keys = HmacKeys(&[0x31; 32]);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &[0x32; 32],
        keys: &keys,
    };
    let mut sim = Sim {
        store: FaultFs::new(seed),
        random: Counter::default(),
        targets: Table::default(),
        head: Head::default(),
        m: Model::default(),
        rng: Rng(seed),
    };
    let mut compactions = 0;
    for step in 0..steps {
        match sim.rng.below(10) {
            0..=5 => sim.receive(&trie),
            6 | 7 => sim.junk(&trie),
            8 => sim.evict(true),
            _ => sim.evict(false),
        }
        if sim.head.needs_compaction() {
            let ranges = sim.ranges();
            let old = sim.head;
            sim.head = commit(&mut sim.store, &mut sim.random, |io| {
                trie.compact(io, &old, &ranges)
            })
            .unwrap();
            // Cleanup once the new root is durable: the retired generation goes.
            let retired = trie.obsolete(&old, &sim.head).unwrap().unwrap();
            sim.store.remove(&retired).unwrap();
            assert_eq!(sim.store.names(), [trie.named(&sim.head).unwrap().unwrap()]);
            compactions += 1;
            assert_eq!(sim.head.entries, sim.m.live_entries());
            assert_eq!(sim.head.dangling_bound, 0);
        }
        let live = sim.m.live_entries();
        assert!(sim.head.entries >= live, "step {step}");
        let dead = sim.head.entries - live;
        assert!(
            dead <= sim.head.dangling_bound,
            "step {step}: dangling bound"
        );
        sim.lookups(&trie, step);
    }
    compactions
}

#[test]
fn randomized_model_agrees() {
    let mut compactions = 0;
    for seed in [1, 0x9e37_79b9] {
        compactions += run(400, seed);
    }
    assert!(compactions > 0);
}

#[test]
#[ignore = "long: 20,000 steps"]
fn randomized_model_agrees_long() {
    assert!(run(20_000, 0x5eed) > 0);
}

/// §7: typical depth measured. Pages read per lookup at n entries (bulk loaded); the
/// format bound is 32 internal pages plus a leaf.
fn depth_at(n: u64) -> f64 {
    let ctx = context(0);
    let keys = HmacKeys(&[0x41; 32]);
    let trie = Trie {
        kind: Kind::X,
        context: &ctx,
        page_key: &[0x42; 32],
        keys: &keys,
    };
    let mut store = FaultFs::new(n);
    let mut targets = Table::default();
    let ranges = Ranges {
        h: Live { first: 0, n },
        ..Ranges::default()
    };
    let entries = (0..n)
        .map(|i| {
            Entry::new(
                keys.key(Domain::Pid, &ident(Domain::Pid, i)).unwrap(),
                Domain::Pid,
                i,
            )
            .unwrap()
        })
        .collect();
    let head = commit(&mut store, &mut Counter::default(), |io| {
        trie.bulk_load(io, &ranges, entries)
    })
    .unwrap();
    let probes = 200.min(n);
    let before = reads(&store);
    for i in (0..n)
        .step_by((n / probes).max(1) as usize)
        .take(probes as usize)
    {
        targets.set(Domain::Pid, i, &ident(Domain::Pid, i), true, true);
        let hit = trie
            .find(
                &store,
                &head,
                &ranges,
                Domain::Pid,
                &ident(Domain::Pid, i),
                &targets,
            )
            .unwrap();
        assert_eq!(hit.unwrap().index, i);
    }
    (reads(&store) - before) as f64 / probes as f64
}

#[test]
fn typical_depth() {
    for (n, bound) in [(100u64, 1.0), (10_000, 3.0)] {
        let pages = depth_at(n);
        println!("trie depth: {n} entries, {pages:.2} pages per lookup");
        assert!(pages <= bound, "{n}: {pages}");
    }
}

#[test]
#[ignore = "long: 200,000 entries"]
fn typical_depth_long() {
    let pages = depth_at(200_000);
    println!("trie depth: 200000 entries, {pages:.2} pages per lookup");
    assert!(pages <= 4.0);
}

/// SH-DES-ASTRA-26 on the fault model: a view with no `e` traffic evicts and re-admits one
/// junk identity 40 times, with a power loss (synced data only) after every commit and a
/// compaction every 10 rounds. Each rewrite drops the dead entry, no evicted frame is
/// read, `entries` stays exactly 1, the bound grows by each eviction and returns to 0.
#[test]
fn dead_junk_across_reopen() {
    let ctx = context(1);
    let keys = HmacKeys(&[0x51; 32]);
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &[0x52; 32],
        keys: &keys,
    };
    let (mut fs, mut random, mut targets) = (FaultFs::new(9), Counter::default(), Table::default());
    let id = ident(Domain::Jnk, 7);
    let mut head = Head::default();
    for k in 0..40u64 {
        let ranges = Ranges {
            j: Live { first: k, n: k + 1 },
            ..Ranges::default()
        };
        if k > 0 {
            targets.rows.remove(&(Domain::Jnk.tag(), k - 1));
            head.add_dangling(1);
            assert_eq!(head.dangling_bound, 1);
        }
        targets.set(Domain::Jnk, k, &id, true, true);
        let batch = [Insert {
            domain: Domain::Jnk,
            identity: &id,
            index: k,
        }];
        head = commit(&mut fs, &mut random, |io| {
            trie.insert(io, &head, &ranges, &batch, &targets)
        })
        .unwrap();
        assert_eq!((head.entries, head.dangling_bound), (1, 0), "round {k}");
        if k % 10 == 9 {
            let old = head;
            head = commit(&mut fs, &mut random, |io| trie.compact(io, &old, &ranges)).unwrap();
            fs.sync_dir().unwrap();
            fs.remove(&trie.obsolete(&old, &head).unwrap().unwrap())
                .unwrap();
            fs.sync_dir().unwrap();
        }
        fs.reboot(crate::fs::model::Crash::Drop);
        let hit = trie
            .find(&fs, &head, &ranges, Domain::Jnk, &id, &targets)
            .unwrap();
        assert_eq!(hit.map(|h| h.index), Some(k));
        let read: Vec<(u8, u64)> = targets.reads.borrow().clone();
        assert!(
            read.iter().all(|(_, i)| *i >= k),
            "round {k}: an evicted frame was read"
        );
        targets.reads.borrow_mut().clear();
    }
    assert_eq!(head.generation, 4);
}

/// The format bound: a lookup through a 31-nibble shared prefix reads 32 internal pages
/// plus the depth-32 terminal leaf, and the 17th entry of a terminal key is refused.
#[test]
fn deepest_lookup_reads_33_pages() {
    let ctx = context(2);
    let mut keys = KeyTable::default();
    let mut targets = Table::default();
    let mut ids = Vec::new();
    for c in 0..16u8 {
        let mut key = [0x3c; 16];
        key[15] = 0x70 | c;
        for m in 0..9u64 {
            let n = u64::from(c) * 16 + m;
            let id = ident(Domain::Lid, n);
            keys.0.insert((Domain::Lid.tag(), id.clone()), key);
            targets.set(Domain::Lid, n, &id, true, true);
            ids.push((id, n));
        }
    }
    // Eight more identities on key 0 (which holds 9): seven fit, the 17th is refused.
    let mut key0 = [0x3c; 16];
    key0[15] = 0x70;
    let more: Vec<(Vec<u8>, u64)> = (500..508).map(|n| (ident(Domain::Lid, n), n)).collect();
    for (id, n) in &more {
        keys.0.insert((Domain::Lid.tag(), id.clone()), key0);
        targets.set(Domain::Lid, *n, id, true, true);
    }
    let trie = Trie {
        kind: Kind::Y,
        context: &ctx,
        page_key: &[0x62; 32],
        keys: &keys,
    };
    let ranges = Ranges {
        e: Live { first: 0, n: 1000 },
        ..Ranges::default()
    };
    let (mut fs, mut random) = (FaultFs::new(4), Counter::default());
    let batch: Vec<Insert<'_>> = ids
        .iter()
        .map(|(id, n)| Insert {
            domain: Domain::Lid,
            identity: id,
            index: *n,
        })
        .collect();
    let head = commit(&mut fs, &mut random, |io| {
        trie.insert(io, &Head::default(), &ranges, &batch, &targets)
    })
    .unwrap();
    let before = reads(&fs);
    let hit = trie
        .find(&fs, &head, &ranges, Domain::Lid, &ids[100].0, &targets)
        .unwrap();
    assert_eq!(hit.map(|h| h.index), Some(ids[100].1));
    assert_eq!(reads(&fs) - before, 33);
    let mut head2 = head;
    for (i, (id, n)) in more.iter().enumerate() {
        let one = [Insert {
            domain: Domain::Lid,
            identity: id,
            index: *n,
        }];
        let r = commit(&mut fs, &mut random, |io| {
            trie.insert(io, &head2, &ranges, &one, &targets)
        });
        if i < 7 {
            head2 = r.unwrap();
        } else {
            assert_eq!(r, Err(Error::Invalid));
        }
    }
    assert_eq!(head2.entries, 144 + 7);
}
