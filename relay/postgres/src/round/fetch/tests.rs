#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic fetch fixtures, an in-memory store and assertions"
)]
//! Fetch fixtures over an in-memory custody model. Admission semantics follow the adapter: the direction row's
//! `seq + 1` is taken inside the admission transaction, so an aborted admission's sequence is reused by the next
//! one; the index is widened before COMMIT.
use super::*;
use crate::round::parts::{split, PartRow};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{mpsc, RwLock};

const W: i64 = crate::WINDOW_MS;
const S: i64 = 1_000;
const Q: Queue = [7; 32];
const P0_MENU: [i64; 6] = [
    1_200 * S,
    86_400 * S,
    3 * 86_400 * S,
    7 * 86_400 * S,
    14 * 86_400 * S,
    30 * 86_400 * S,
];
const T0: i64 = 1_800_000_000 * S;

#[derive(Clone)]
struct Row {
    queue: Queue,
    live: bool,
    part: PartRow,
}

#[derive(Default)]
struct Store {
    slots: BTreeMap<u32, Vec<Row>>,
    seq: BTreeMap<Queue, i64>,
    window_end: BTreeMap<u32, i64>,
    map: BTreeMap<(usize, i64), u32>,
    free: BTreeSet<u32>,
}

fn envelope(seq: i64, len: usize) -> Vec<u8> {
    (0..len)
        .map(|i| ((seq as usize).wrapping_mul(31).wrapping_add(i) % 251) as u8)
        .collect()
}

impl Store {
    fn slot_for(&mut self, class: usize, w: i64) -> u32 {
        let next = self.window_end.len() as u32;
        let slot = *self.map.entry((class, w)).or_insert(next);
        self.window_end.insert(slot, (w + 1) * W);
        slot
    }
    /// One admission at relay time `t` in class `class`; returns `(slot, seq, expires)`.
    fn admit(
        &mut self,
        index: &Mutex<Index>,
        q: Queue,
        class: usize,
        t: i64,
        len: usize,
        commit: bool,
    ) -> (u32, i64, i64) {
        let r = P0_MENU[class];
        let slot = self.slot_for(class, (t + r) / W);
        let seq = self.seq.get(&q).copied().unwrap_or(0) + 1;
        index.lock().unwrap().widen(q, slot, seq);
        self.put(q, slot, seq, t, t + r, len, commit);
        (slot, seq, t + r)
    }
    #[allow(clippy::too_many_arguments, reason = "fixture row builder")]
    fn put(
        &mut self,
        q: Queue,
        slot: u32,
        seq: i64,
        t: i64,
        expires: i64,
        len: usize,
        commit: bool,
    ) {
        let env = envelope(seq, len);
        let parts = split(&env).unwrap();
        let n = parts.len() as i16;
        let rows = self.slots.entry(slot).or_default();
        for (i, c) in parts.iter().enumerate() {
            rows.push(Row {
                queue: q,
                live: commit,
                part: PartRow {
                    seq,
                    part: i as i16,
                    nparts: n,
                    ordinal: seq,
                    admitted: t,
                    expires,
                    chunk: c.to_vec(),
                },
            });
        }
        if commit {
            self.seq.insert(q, seq);
        }
        self.window_end.entry(slot).or_insert(i64::MAX);
    }
    fn view(&self) -> impl Fn(u32) -> Option<SlotView> + '_ {
        |slot| {
            Some(SlotView {
                free: self.free.contains(&slot),
                window_end: *self.window_end.get(&slot)?,
            })
        }
    }
    fn snapshot<'a>(&self, q: Queue) -> Snap<'a> {
        let mut rows: BTreeMap<u32, Vec<PartRow>> = BTreeMap::new();
        for (slot, rs) in &self.slots {
            let mut v: Vec<PartRow> = rs
                .iter()
                .filter(|r| r.live && r.queue == q)
                .map(|r| r.part.clone())
                .collect();
            v.sort_by_key(|p| (p.seq, p.part));
            rows.insert(*slot, v);
        }
        Snap {
            rows,
            s_snap: self.seq.get(&q).copied().unwrap_or(0),
            hook: None,
            probes: 0,
        }
    }
    /// A frontier move under the exclusive gate: copy visible rows `from → to`, re-key, then canonicalize `from`.
    fn move_slot(&mut self, index: &Mutex<Index>, from: u32, to: u32) {
        let live: Vec<Row> = self
            .slots
            .remove(&from)
            .unwrap_or_default()
            .into_iter()
            .filter(|r| r.live)
            .collect();
        self.slots.insert(to, live);
        let end = self.window_end[&from];
        self.window_end.insert(to, end);
        self.free.insert(from);
        index.lock().unwrap().rekey(from, to);
        index.lock().unwrap().drop_slot(from);
    }
}

struct Snap<'a> {
    rows: BTreeMap<u32, Vec<PartRow>>,
    s_snap: i64,
    hook: Option<Box<dyn FnMut() + 'a>>,
    probes: usize,
}

impl Snapshot for Snap<'_> {
    fn s_snap(&mut self) -> Result<i64, Fault> {
        Ok(self.s_snap)
    }
    fn probe(
        &mut self,
        slots: &[u32],
        after: i64,
        t: i64,
        per_slot: usize,
    ) -> Result<Vec<Probe>, Fault> {
        self.probes += 1;
        Ok(slots
            .iter()
            .map(|&slot| {
                let rows = self.rows.get(&slot).cloned().unwrap_or_default();
                let seqs = rows
                    .iter()
                    .filter(|p| p.part == 0 && p.seq > after && p.expires >= t)
                    .map(|p| p.seq)
                    .take(per_slot)
                    .collect();
                let lo = rows.iter().map(|p| p.seq).min();
                let hi = rows.iter().map(|p| p.seq).max();
                Probe {
                    slot,
                    seqs,
                    visible: lo.zip(hi),
                }
            })
            .collect())
    }
    fn parts(&mut self, ids: &[(i64, u32)]) -> Result<Vec<PartRow>, Fault> {
        if let Some(h) = self.hook.as_mut() {
            h();
        }
        let mut out = Vec::new();
        for &(seq, slot) in ids {
            out.extend(
                self.rows
                    .get(&slot)
                    .into_iter()
                    .flatten()
                    .filter(|p| p.seq == seq)
                    .cloned(),
            );
        }
        Ok(out)
    }
}

fn req(after: i64, t: i64, limit: usize, cap: usize) -> Request {
    Request {
        queue: Q,
        after,
        t,
        limit,
        cap,
    }
}

/// One page as the client sees it: at most `limit` messages and `more`.
fn page(store: &Store, index: &Mutex<Index>, r: &Request) -> (Vec<i64>, bool) {
    let mut snap = store.snapshot(Q);
    let f = fetch((), index, r, store.view(), &mut snap).unwrap();
    for m in &f.messages {
        assert_eq!(m.envelope, envelope(m.seq, m.envelope.len()));
    }
    let shown: Vec<i64> = f.messages.iter().take(r.limit).map(|m| m.seq).collect();
    (shown, f.messages.len() > r.limit)
}

#[derive(Debug)]
struct Drain {
    got: Vec<i64>,
    calls: usize,
    max_empty: usize,
    terminated: bool,
}

fn drain(
    store: &mut Store,
    index: &Mutex<Index>,
    t: i64,
    limit: usize,
    cap: usize,
    mut between: impl FnMut(&mut Store, usize),
) -> Drain {
    let (mut after, mut got, mut calls, mut empty, mut max_empty) = (0, Vec::new(), 0, 0, 0);
    let terminated = loop {
        if calls >= 5_000 {
            break false;
        }
        between(store, calls);
        let (msgs, more) = page(store, index, &req(after, t, limit, cap));
        calls += 1;
        if let Some(&last) = msgs.last() {
            after = last;
            empty = 0;
        } else {
            empty += 1;
            max_empty = max_empty.max(empty);
        }
        got.extend(msgs);
        if !more {
            break true;
        }
    };
    Drain {
        got,
        calls,
        max_empty,
        terminated,
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// P0 F2 scenario (`p0/p0.py` `case_f2`), ported with the design's rules (V1: upper-bound tightening under the
/// guard; P0's lower-only rule is not reproduced): one queue whose class changes per message, 2,000 admissions
/// every 99 s from `T0 − 55 h` (8% aborted), fetched at `T0 + 600 s`. P0 measured 964 index slots and 1,355
/// qualifying messages with Python's RNG; this port uses its own RNG, so counts differ and the properties are
/// asserted instead: 0 skipped, 0 unexpected, strictly increasing, terminating.
fn f2_store(seed: u64) -> (Store, Mutex<Index>, Vec<i64>, i64) {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    let mut rng = Rng(seed);
    let sizes = [200, 700, 1_500, 4_000, 8_000, 9_000, 16_660];
    let mut t = T0 - 55 * 3_600 * S;
    let t_now = T0 + 600 * S;
    let mut truth = Vec::new();
    for _ in 0..2_000 {
        t += 99 * S;
        let class = rng.below(6) as usize;
        let commit = rng.below(100) >= 8;
        let len = sizes[rng.below(7) as usize];
        let (_, seq, expires) = store.admit(&index, Q, class, t, len, commit);
        if commit && expires >= t_now {
            truth.push(seq);
        }
    }
    (store, index, truth, t_now)
}

#[test]
fn p0_f2_port_drains_at_every_cap() {
    for (limit, cap) in [(64, 256), (64, 16), (5, 8)] {
        let (mut store, index, truth, t_now) = f2_store(0x5eed);
        let slots = index.lock().unwrap().entries(&Q).len();
        assert!(slots > K_LOCK, "more candidates than the lock cap: {slots}");
        let d = drain(&mut store, &index, t_now, limit, cap, |_, _| {});
        assert!(d.terminated, "limit {limit} cap {cap}: {d:?}");
        assert_eq!(
            d.got, truth,
            "limit {limit} cap {cap}: 0 skipped, 0 unexpected, strictly increasing"
        );
        assert_eq!(d.max_empty, 0, "every page makes progress");
    }
}

#[test]
fn p0_f2_port_with_concurrent_admission() {
    let (mut store, index, truth, t_now) = f2_store(0xc0ffee);
    let mut rng = Rng(9);
    let mut extra = Vec::new();
    let ix = &index;
    let d = drain(&mut store, &index, t_now, 64, 256, |s, call| {
        if call < 15 {
            for k in 0..3 {
                let commit = rng.below(100) >= 20;
                let (_, seq, _) = s.admit(
                    ix,
                    Q,
                    rng.below(6) as usize,
                    t_now + (call * 3 + k) as i64 * S,
                    900,
                    commit,
                );
                if commit {
                    extra.push(seq);
                }
            }
        }
    });
    assert!(d.terminated);
    let mut want: Vec<i64> = truth.into_iter().chain(extra).collect();
    want.sort_unstable();
    want.dedup();
    assert_eq!(d.got, want);
}

/// P0's adversarial index: 600 ACTIVE slots with stale entries `[1, 10⁹]` and no rows. Rule 4 plus tightening
/// end the drain (P0 r2: 24 calls); without rule 4 P0 saw an endless empty `more = true` page.
#[test]
fn p0_f2_port_with_600_stale_entries() {
    let (mut store, index, truth, t_now) = f2_store(0xabc);
    for k in 0..600u32 {
        let slot = 10_000 + k;
        store.window_end.insert(slot, t_now + W);
        index.lock().unwrap().widen(Q, slot, 1);
        index.lock().unwrap().widen(Q, slot, 1_000_000_000);
    }
    let d = drain(&mut store, &index, t_now, 64, 256, |_, _| {});
    assert!(d.terminated, "{d:?}");
    assert_eq!(d.got, truth);
    assert_eq!(d.max_empty, 0, "{d:?}");
    let clean = drain(
        &mut f2_store(0xabc).0,
        &f2_store(0xabc).1,
        t_now,
        64,
        256,
        |_, _| {},
    );
    assert_eq!(d.calls, clean.calls, "stale entries cost no extra pages");
}

/// Rule 4 alone: more than `K_LOCK` stale entries from aborted admissions at the end of a queue (every row read)
/// would tie at `λ = after + 1` and repeat an empty capped page; rule 4 drops them because `λ > S_snap`.
#[test]
fn rule4_ends_the_stale_drain_at_the_queue_end() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    store.admit(&index, Q, 1, T0, 100, true);
    for k in 0..300u32 {
        store.window_end.insert(100 + k, T0 + 10 * W);
        index.lock().unwrap().widen(Q, 100 + k, 2 + i64::from(k)); // aborted later admissions
    }
    let entries = index.lock().unwrap().entries(&Q);
    assert!(entries.iter().filter(|(_, e)| e.b > 1).count() > K_LOCK);
    let (msgs, more) = page(&store, &index, &req(0, T0, 64, K_LOCK));
    assert_eq!(msgs, vec![1]);
    assert!(!more);
    let (msgs, more) = page(&store, &index, &req(1, T0, 64, K_LOCK));
    assert!(
        msgs.is_empty() && !more,
        "λ ≥ 2 > S_snap = 1 for every stale entry"
    );
}

/// V1 (design 5.1), round 3 (3.10 progress lemma): more than 256 slots that each hold an aborted admission and only
/// already-read rows all tie at `λ = after + 1`.
fn aborted_ties(store: &mut Store, index: &Mutex<Index>, slots: u32) -> i64 {
    // Each slot gets one committed, already-read message.
    for k in 0..slots {
        let seq = store.seq.get(&Q).copied().unwrap_or(0) + 1;
        store.put(Q, k, seq, T0, T0 + 10 * W, 50, true);
        index.lock().unwrap().widen(Q, k, seq);
        store.window_end.insert(k, T0 + 10 * W);
    }
    let after = store.seq[&Q];
    // An aborted admission in every slot, each taking the same next sequence `after + 1`.
    for k in 0..slots {
        index.lock().unwrap().widen(Q, k, after + 1);
    }
    // The next committed admission (in a slot ordered after all of them) reuses `after + 1`.
    store.put(Q, 9_999, after + 1, T0, T0 + 10 * W, 50, true);
    index.lock().unwrap().widen(Q, 9_999, after + 1);
    store.window_end.insert(9_999, T0 + 10 * W);
    after
}

#[test]
fn first_page_resolves_all_earlier_aborted_ties_and_tightens_bounds() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    let after = aborted_ties(&mut store, &index, 300);
    let (msgs, more) = page(&store, &index, &req(after, T0, 64, K_LOCK));
    assert_eq!(msgs, [after + 1]);
    assert!(!more);
    let ix = index.lock().unwrap();
    assert_eq!(ix.entry(&Q, 0), Some(Entry { a: 1, b: 1 }));
    assert_eq!(ix.entry(&Q, 299), Some(Entry { a: after, b: after }));
}

#[test]
fn safe_prefix_never_emits_out_of_order() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    // Slot 0 holds 1 and 1000; slot 1 holds 2 (design 3.10 test list).
    store.put(Q, 0, 1, T0, T0 + 10 * W, 10, true);
    store.put(Q, 1, 2, T0, T0 + 10 * W, 10, true);
    store.put(Q, 0, 1_000, T0, T0 + 10 * W, 10, true);
    for (slot, seq) in [(0, 1), (0, 1_000), (1, 2)] {
        index.lock().unwrap().widen(Q, slot, seq);
    }
    // V2-RELAY-039 requires the longest eligible prefix. The cap allows
    // one slot per probe, so the first probe's 1000 must wait for slot 1.
    let mut snap = store.snapshot(Q);
    let f = fetch((), &index, &req(0, T0, 64, 1), store.view(), &mut snap).unwrap();
    assert_eq!(f.probed, 2);
    assert_eq!(snap.probes, 2, "one slot in each batch");
    let seqs: Vec<_> = f.messages.iter().map(|message| message.seq).collect();
    assert_eq!(seqs, [1, 2, 1_000]);

    // The request limit still cuts the page. Resume at the same lock cap.
    assert_eq!(page(&store, &index, &req(0, T0, 1, 1)), (vec![1], true));
    assert_eq!(
        page(&store, &index, &req(1, T0, 64, 1)),
        (vec![2, 1_000], false)
    );
    assert_eq!(
        page(&store, &index, &req(1_000, T0, 64, 1)),
        (vec![], false)
    );
}

#[test]
fn merge_stops_once_enough_identities_precede_the_next_bound() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    // 200 slots with disjoint ascending ranges of 10 messages each.
    let mut seq = 0;
    for slot in 0..200u32 {
        for _ in 0..10 {
            seq += 1;
            store.put(Q, slot, seq, T0, T0 + 10 * W, 10, true);
            index.lock().unwrap().widen(Q, slot, seq);
        }
    }
    let mut snap = store.snapshot(Q);
    let f = fetch((), &index, &req(0, T0, 5, K_LOCK), store.view(), &mut snap).unwrap();
    assert_eq!(
        snap.probes, 1,
        "one batch of 64 covers 6 identities below the next λ"
    );
    assert_eq!(
        f.messages.iter().map(|m| m.seq).collect::<Vec<_>>(),
        (1..=6).collect::<Vec<_>>()
    );
}

#[test]
fn candidate_rules() {
    let view = |slot: u32| match slot {
        0..=3 => Some(SlotView {
            free: false,
            window_end: 1_000,
        }),
        4 => Some(SlotView {
            free: true,
            window_end: 1_000,
        }),
        5 => Some(SlotView {
            free: false,
            window_end: 500,
        }),
        _ => None,
    };
    let e = |a, b| Entry { a, b };
    let entries = [
        (0, e(1, 9)),
        (1, e(3, 4)),
        (2, e(1, 2)),
        (3, e(20, 30)),
        (4, e(1, 9)),
        (5, e(1, 9)),
    ];
    let c = candidates(&entries, 2, 600, 10, view).unwrap();
    assert_eq!(
        c,
        vec![
            Candidate { lambda: 3, slot: 0 }, // λ = max(1, after + 1)
            Candidate { lambda: 3, slot: 1 },
            // slot 2: b ≤ after; slot 3: rule 4 (λ = 20 > S_snap); slot 4: FREE; slot 5: window ended (rule 3)
        ]
    );
    assert_eq!(
        candidates(&[(9, e(1, 9))], 0, 0, 10, view),
        Err(Fault::Fetch)
    );
}

#[test]
fn tightening_rules() {
    let mut ix = Index::default();
    let set = |ix: &mut Index, slot, a, b| {
        ix.widen(Q, slot, a);
        ix.widen(Q, slot, b);
    };
    set(&mut ix, 0, 1, 8); // b ≤ S_snap, visible (3, 5): upper and lower tightened
    set(&mut ix, 1, 1, 8); // b ≤ S_snap, nothing visible: removed
    set(&mut ix, 2, 1, 11); // b > S_snap, visible (4, 9): a raised, b kept
    set(&mut ix, 3, 1, 11); // b > S_snap, nothing visible: a := S_snap + 1, b kept
    set(&mut ix, 4, 2, 6); // not probed: untouched
    let probed = [
        (0, Some((3, 5))),
        (1, None),
        (2, Some((4, 9))),
        (3, None),
        (77, None),
    ];
    ix.tighten(&Q, &probed, 10).unwrap();
    assert_eq!(ix.entry(&Q, 0), Some(Entry { a: 3, b: 5 }));
    assert_eq!(ix.entry(&Q, 1), None);
    assert_eq!(ix.entry(&Q, 2), Some(Entry { a: 4, b: 11 }));
    assert_eq!(ix.entry(&Q, 3), Some(Entry { a: 11, b: 11 }));
    assert_eq!(ix.entry(&Q, 4), Some(Entry { a: 2, b: 6 }));
}

/// V1: a widening that lands between the snapshot and the tightening is never undone: the entry's current `b`
/// (above `S_snap`) decides, so the in-flight message is found by the next fetch and an entry with no visible
/// row is kept rather than removed.
#[test]
fn concurrent_widening_survives_tightening() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    for seq in 1..=3 {
        store.put(Q, 0, seq, T0, T0 + 10 * W, 10, true);
        index.lock().unwrap().widen(Q, 0, seq);
    }
    index.lock().unwrap().widen(Q, 1, 2); // slot 1: an aborted admission, no visible row
    store.window_end.insert(1, T0 + 10 * W);
    let mut snap = store.snapshot(Q);
    assert_eq!(snap.s_snap, 3);
    let ix = &index;
    snap.hook = Some(Box::new(move || {
        // Admission of seq 4 into slot 0 and an attempt at seq 4 into slot 1, both before COMMIT.
        ix.lock().unwrap().widen(Q, 0, 4);
        ix.lock().unwrap().widen(Q, 1, 4);
    }));
    let f = fetch((), &index, &req(0, T0, 64, K_LOCK), store.view(), &mut snap).unwrap();
    assert_eq!(f.messages.len(), 3);
    assert_eq!(
        index.lock().unwrap().entry(&Q, 0),
        Some(Entry { a: 1, b: 4 })
    );
    assert_eq!(
        index.lock().unwrap().entry(&Q, 1),
        Some(Entry { a: 4, b: 4 })
    );
    // The admission commits; the next fetch finds it.
    store.put(Q, 0, 4, T0, T0 + 10 * W, 10, true);
    let (msgs, more) = page(&store, &index, &req(3, T0, 64, K_LOCK));
    assert_eq!(msgs, vec![4]);
    assert!(!more);
}

/// V1: the read guard is held until tightening ends: a move (exclusive gate) attempted while the fetch runs is
/// blocked, the guard is released only after the tightened entry is in the index, and the move's re-key then
/// applies to the tightened entry.
#[test]
fn move_is_blocked_until_tightening_ends() {
    struct Guard<'a> {
        _read: std::sync::RwLockReadGuard<'a, ()>,
        index: &'a Mutex<Index>,
        at_release: &'a Mutex<Option<Entry>>,
    }
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            *self.at_release.lock().unwrap() = self.index.lock().unwrap().entry(&Q, 0);
        }
    }
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    for seq in 1..=3 {
        store.put(Q, 0, seq, T0, T0 + 10 * W, 10, true);
    }
    index.lock().unwrap().widen(Q, 0, 1);
    index.lock().unwrap().widen(Q, 0, 2);
    index.lock().unwrap().widen(Q, 0, 3);
    index.lock().unwrap().widen(Q, 0, 9); // stale upper bound from an aborted admission (S_snap ≥ 9 below)
    store.seq.insert(Q, 9);
    let gate = RwLock::new(());
    let at_release = Mutex::new(None);
    let (reached, wait_reached) = mpsc::channel();
    let (go, wait_go) = mpsc::channel::<()>();
    std::thread::scope(|scope| {
        let (store_ref, index_ref, gate_ref, rel) = (&store, &index, &gate, &at_release);
        let h = scope.spawn(move || {
            let guard = Guard {
                _read: gate_ref.read().unwrap(),
                index: index_ref,
                at_release: rel,
            };
            let mut snap = store_ref.snapshot(Q);
            snap.hook = Some(Box::new(move || {
                reached.send(()).unwrap();
                wait_go.recv().unwrap();
            }));
            fetch(
                guard,
                index_ref,
                &req(0, T0, 64, K_LOCK),
                store_ref.view(),
                &mut snap,
            )
            .unwrap()
        });
        wait_reached.recv().unwrap();
        assert!(
            gate.try_write().is_err(),
            "the move must wait for the fetch's read guard"
        );
        go.send(()).unwrap();
        let f = h.join().unwrap();
        assert_eq!(f.messages.len(), 3);
    });
    assert_eq!(
        *at_release.lock().unwrap(),
        Some(Entry { a: 1, b: 3 }),
        "tightened before release"
    );
    let _exclusive = gate.write().unwrap();
    store.move_slot(&index, 0, 5);
    assert_eq!(
        index.lock().unwrap().entry(&Q, 5),
        Some(Entry { a: 1, b: 3 })
    );
    assert_eq!(index.lock().unwrap().entry(&Q, 0), None);
    drop(_exclusive);
    let (msgs, _) = page(&store, &index, &req(1, T0, 64, K_LOCK));
    assert_eq!(msgs, vec![2, 3]);
}

/// An exhausted request visits every candidate in independent bounded probes.
/// Caps above `K_LOCK` are refused before any probe.
#[test]
fn fetch_probes_each_candidate_at_most_once_in_bounded_batches() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    for k in 0..600u32 {
        store.window_end.insert(k, T0 + 10 * W);
        index.lock().unwrap().widen(Q, k, 1); // aborted admissions: entries without visible rows
    }
    store.seq.insert(Q, 5);
    let mut snap = store.snapshot(Q);
    let f = fetch((), &index, &req(0, T0, 64, K_LOCK), store.view(), &mut snap).unwrap();
    assert_eq!(f.probed, 600);
    assert_eq!(snap.probes, 600usize.div_ceil(BATCH));
    assert!(f.messages.is_empty());
    for cap in [K_LOCK + 1, 600] {
        let mut snap = store.snapshot(Q);
        let r = fetch((), &index, &req(0, T0, 64, cap), store.view(), &mut snap);
        assert_eq!(r, Err(Fault::Fetch), "cap {cap}");
        assert_eq!(snap.probes, 0);
    }
}

#[test]
fn first_page_resolves_tied_slots_independently_for_each_cursor() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    for (slot, seq) in [(0, 1), (1, 2), (0, 3), (1, 4)] {
        store.put(Q, slot, seq, T0, T0 + 10 * W, 10, true);
        store.window_end.insert(slot, T0 + 10 * W);
        index.lock().unwrap().widen(Q, slot, seq);
    }

    let read = req(2, T0, 64, 1);
    // Both bounds for A are 3. B interleaves a different cursor before
    // every A read, including the first one.
    for _ in 0..3 {
        assert_eq!(page(&store, &index, &req(0, T0, 1, 1)), (vec![1], true));
        let mut snap = store.snapshot(Q);
        let f = fetch((), &index, &read, store.view(), &mut snap).unwrap();
        assert_eq!(f.probed, 2);
        assert_eq!(snap.probes, 2, "one slot in each batch");
        let seqs: Vec<_> = f.messages.iter().map(|message| message.seq).collect();
        assert_eq!(seqs, [3, 4]);
    }
    let (seqs, more) = page(&store, &index, &req(3, T0, 64, 1));
    assert_eq!(seqs, [4]);
    assert!(!more);
}

#[test]
fn the_page_uses_its_own_cursor_and_time() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    for (slot, seq) in [(0, 1), (1, 2), (0, 3), (1, 4)] {
        let expires = if seq == 3 { T0 } else { T0 + 10 * W };
        store.put(Q, slot, seq, T0, expires, 10, true);
        store.window_end.insert(slot, T0 + 10 * W);
        index.lock().unwrap().widen(Q, slot, seq);
    }

    // At T0 + 1 and after 2, the first slot has no eligible rows.
    let (seqs, more) = page(&store, &index, &req(2, T0 + 1, 64, 1));
    assert_eq!(seqs, [4]);
    assert!(!more);
    let (seqs, more) = page(&store, &index, &req(2, T0, 64, 1));
    assert_eq!(seqs, [3, 4]);
    assert!(!more);
    let (seqs, more) = page(&store, &index, &req(0, T0 + 1, 64, 1));
    assert_eq!(seqs, [1, 2, 4]);
    assert!(!more);
}

#[test]
fn index_maintenance() {
    let mut ix = Index::rebuild([(Q, 3, 5, 9), (Q, 4, 1, 1), ([1; 32], 3, 2, 2)]).unwrap();
    assert_eq!(ix.entry(&Q, 3), Some(Entry { a: 5, b: 9 }));
    assert_eq!(Index::rebuild([(Q, 3, 9, 5)]), Err(Fault::Fetch));
    ix.widen(Q, 3, 12);
    ix.widen(Q, 3, 2);
    assert_eq!(ix.entry(&Q, 3), Some(Entry { a: 2, b: 12 }));
    ix.rekey(3, 8);
    assert_eq!(ix.entry(&Q, 3), None);
    assert_eq!(ix.entry(&Q, 8), Some(Entry { a: 2, b: 12 }));
    assert_eq!(ix.entry(&[1; 32], 8), Some(Entry { a: 2, b: 2 }));
    ix.drop_slot(8);
    assert_eq!(ix.entries(&Q), vec![(4, Entry { a: 1, b: 1 })]);
    assert!(ix.entries(&[1; 32]).is_empty());
}

#[test]
fn inconsistent_probes_are_refused() {
    let c = vec![
        Candidate { lambda: 1, slot: 0 },
        Candidate { lambda: 1, slot: 1 },
    ];
    let probe = |slot, seqs: Vec<i64>, visible| Probe {
        slot,
        seqs,
        visible,
    };
    let run = |probes: Vec<Probe>| {
        Merge::new(c.clone(), 0, 10, 5, 256)
            .unwrap()
            .absorb(&probes)
    };
    assert!(run(vec![
        probe(0, vec![1], Some((1, 1))),
        probe(1, vec![2], Some((2, 2)))
    ])
    .is_ok());
    let bad = [
        vec![probe(0, vec![1], Some((1, 1)))], // missing probe
        vec![probe(1, vec![], None), probe(0, vec![], None)], // wrong order
        vec![probe(0, vec![0], Some((0, 0))), probe(1, vec![], None)], // seq ≤ after
        vec![probe(0, vec![11], Some((11, 11))), probe(1, vec![], None)], // seq > S_snap
        vec![probe(0, vec![2, 2], Some((2, 2))), probe(1, vec![], None)], // not ascending
        vec![probe(0, vec![3], Some((4, 5))), probe(1, vec![], None)], // outside visible bounds
        vec![
            probe(0, vec![3], Some((3, 3))),
            probe(1, vec![3], Some((3, 3))),
        ], // seq in two slots
        vec![probe(0, vec![], Some((1, 12))), probe(1, vec![], None)], // visible above S_snap
    ];
    for probes in bad {
        assert_eq!(run(probes.clone()), Err(Fault::Fetch), "{probes:?}");
    }
    assert_eq!(
        Merge::new(Vec::new(), 0, 0, 0, 1).map(|_| ()),
        Err(Fault::Fetch)
    );
    assert_eq!(
        Merge::new(Vec::new(), 0, 0, 65, 1).map(|_| ()),
        Err(Fault::Fetch)
    );
    assert_eq!(
        Merge::new(Vec::new(), 0, 0, 1, 0).map(|_| ()),
        Err(Fault::Fetch)
    );
    // independent reviewer C2-F2: a cap above K_LOCK is refused; K_LOCK itself is the production cap.
    assert_eq!(
        Merge::new(Vec::new(), 0, 0, 1, K_LOCK + 1).map(|_| ()),
        Err(Fault::Fetch)
    );
    assert!(Merge::new(Vec::new(), 0, 0, 1, K_LOCK).is_ok());
}

/// Validation of fetched parts refuses a partial envelope: an identity whose later part is missing.
#[test]
fn partial_envelope_is_refused() {
    let mut store = Store::default();
    let index = Mutex::new(Index::default());
    store.put(Q, 0, 1, T0, T0 + 10 * W, 9_000, true);
    index.lock().unwrap().widen(Q, 0, 1);
    store
        .slots
        .get_mut(&0)
        .unwrap()
        .retain(|r| r.part.part == 0);
    let mut snap = store.snapshot(Q);
    let r = fetch((), &index, &req(0, T0, 64, K_LOCK), store.view(), &mut snap);
    assert_eq!(r, Err(Fault::Parts));
}

/// Progress lemma (3.10), randomized: monotone relay time, six classes, aborts and expiries. After one tightening
/// pass, every fetch at `K_LOCK` returns at least one message or completes the queue.
#[test]
fn progress_over_tightened_entries() {
    for seed in 1..=8u64 {
        let (mut store, index, truth, t_now) = f2_store(seed * 7_919);
        let first = drain(&mut store, &index, t_now, 64, K_LOCK, |_, _| {});
        assert_eq!(first.got, truth);
        let mut rng = Rng(seed);
        for _ in 0..20 {
            let after = truth
                .get(rng.below(truth.len() as u64) as usize)
                .copied()
                .unwrap_or(0);
            let (msgs, more) = page(
                &store,
                &index,
                &req(after, t_now, 1 + rng.below(64) as usize, K_LOCK),
            );
            assert!(!msgs.is_empty() || !more, "seed {seed} after {after}");
        }
    }
}
