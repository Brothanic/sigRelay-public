//! META042 C4b engine tests (catalog design 3.3, 3.7, 3.10; 6.2's C4b obligation): serving from the pool, the merge
//! fetch's adversarial cases, expiry canonicalization, the startup rebuild, the map pair, and L binding in service
//! (online tripwire, per-round raw check). The capacity cases are in `capacity.rs`; wire equality in `wire.rs`.
//! Every cluster is a clone of the verified template; maintenance runs with a labelled test configuration where a
//! case needs one (a many-class menu, a small `S_max`, a fetch cap).
use super::*;
use sigrelay_relay_postgres::custody::{Config, Hook, Stage};

pub(super) const W: i64 = 600_000;
pub(super) const DAY: i64 = 86_400_000;
pub(super) const T0: u64 = 1_000_000;

pub(super) fn id(kind: u8, i: u16) -> [u8; 32] {
    let mut v = [0u8; 32];
    v[0] = kind;
    v[1..3].copy_from_slice(&i.to_be_bytes());
    v
}

/// A template clone with maintenance started under `config`, and `queues` directions (queue `i` read by device `i`)
/// of `retention`, provisioned through the attached maintenance session (menu-checked).
pub(super) struct H {
    pub c: support::Cluster,
    pub clock: Arc<AtomicU64>,
    pub m: Maintenance,
    pub owner: Option<Store>,
    pub tx: Sender,
}

/// Admissions from any thread: fresh envelopes (unique logical ids) at the shared relay clock, under the fixture's
/// one rate ledger (unmetered unless a test replaces it).
#[derive(Clone)]
pub(super) struct Sender {
    clock: Arc<AtomicU64>,
    nonce: Arc<AtomicU64>,
    pub limits: Arc<sigrelay_relay_interface::rate::Ledger>,
}

impl Sender {
    /// One admission of a fresh envelope of `bucket` into queue `q`: `Ok(seq)`, or the refusal.
    pub fn submit(&self, store: &mut Store, q: u16, bucket: usize) -> Result<i64, Error> {
        self.submit_with(store, q, bucket, &[])
    }
    /// `submit` with a canary over the start of the ciphertext (C5a physical cases).
    pub fn submit_with(
        &self,
        store: &mut Store,
        q: u16,
        bucket: usize,
        canary: &[u8],
    ) -> Result<i64, Error> {
        let nonce = self.nonce.fetch_add(1, Ordering::SeqCst) as u32;
        let now = self.clock.load(Ordering::SeqCst);
        let env = super::wire::envelope_with(nonce, bucket, now + 50_000, canary);
        let r = store.execute(Input::Submit(Admission {
            account: id(3, q),
            device: id(4, q),
            generation: 2,
            enrollment: [0; 16],
            route: id(1, q),
            envelope: &env,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&self.limits, id(1, q)),
        }))?;
        // The capacity refusal is SubmitResultCore TRY_LATER inside OK (V2-RELAY-022; D4-opus-01): reported here as the
        // retryable `Disconnected` the cases count.
        if r[0][24..26] == 0x9203u16.to_be_bytes() {
            return Err(Error::Disconnected);
        }
        if r[0][24..26] != 0x9201u16.to_be_bytes() {
            return Err(Error::Rejected);
        }
        Ok(i64::from_be_bytes(r[0][28..36].try_into().unwrap()))
    }
}

fn clock_fn(clock: &Arc<AtomicU64>) -> sigrelay_relay_postgres::Clock {
    let c = clock.clone();
    Arc::new(move || c.load(Ordering::SeqCst))
}

impl H {
    pub fn new(config: Config, queues: u16, retention: i64) -> H {
        // C5a: every tick is a round (labelled test round period 0), so expiry and moves follow the relay clock.
        H::with_period(
            Config {
                round_ms: 0,
                ..config
            },
            queues,
            retention,
        )
    }
    /// `new` keeping `config`'s round period (the capacity cases: with the product period a tick between rounds runs
    /// only the sweep block, whose re-anchor they observe on a slot that no round moves).
    pub fn with_period(config: Config, queues: u16, retention: i64) -> H {
        Self::with_source(config, queues, retention, None)
    }
    /// C8: select the shared cross-process host before the first startup.
    pub fn with_host(
        config: Config,
        queues: u16,
        retention: i64,
        host: Arc<sigrelay_relay_postgres::maintenance::TestHost>,
    ) -> H {
        Self::with_source(
            Config {
                round_ms: 0,
                ..config
            },
            queues,
            retention,
            Some(host),
        )
    }
    fn with_source(
        config: Config,
        queues: u16,
        retention: i64,
        host: Option<Arc<sigrelay_relay_postgres::maintenance::TestHost>>,
    ) -> H {
        let c = support::Cluster::initialized();
        let clock = Arc::new(AtomicU64::new(T0));
        let mut owner = c.store("postgres", clock_fn(&clock));
        let mut m = Maintenance::with_config(config);
        if let Some(host) = host {
            m.set_test_host(host);
        }
        m.startup(&mut owner).unwrap();
        let dirs: Vec<(Direction, Device)> = (0..queues)
            .map(|i| {
                (
                    Direction {
                        route: id(1, i),
                        queue: id(2, i),
                        sender: id(3, i),
                        recipient: id(3, i),
                        retention_ms: retention as u64,
                        context: [5; 32],
                        item: [6; 48],
                        key_id: [7; 32],
                        indices: [0; 2],
                        direction: 0x8300,
                    },
                    Device {
                        device: id(4, i),
                        account: id(3, i),
                        generation: 2,
                        enrolled_after: 0,
                    },
                )
            })
            .collect();
        let refs: Vec<(&Direction, &Device)> = dirs.iter().map(|(d, v)| (d, v)).collect();
        owner.provision_all(&refs).unwrap();
        let tx = Sender {
            clock: clock.clone(),
            nonce: Arc::new(AtomicU64::new(1)),
            limits: sigrelay_relay_conformance::limits::unmetered(),
        };
        H {
            c,
            clock,
            m,
            owner: Some(owner),
            tx,
        }
    }
    /// One attempt to attach a serving store.
    pub fn try_serving(&self) -> Result<Store, Error> {
        self.c.attached(&self.m, "postgres", clock_fn(&self.clock))
    }
    /// An attached serving store. A just-dropped session's backend may still hold its connection slot for a moment
    /// (a client drop does not await the backend's exit), so a full cluster is retried briefly.
    pub fn serving(&self) -> Store {
        let mut tries = 0;
        loop {
            match self.c.attached(&self.m, "postgres", clock_fn(&self.clock)) {
                Ok(s) => return s,
                Err(e) if tries < 100 => {
                    tries += 1;
                    let _ = e;
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(e) => panic!("attach: {e:?}"),
            }
        }
    }
    pub fn tick(&mut self) -> Result<(), Error> {
        if self.owner.is_none() {
            self.owner = Some(self.c.store("postgres", clock_fn(&self.clock)));
        }
        self.m.tick(self.owner.as_mut().unwrap())
    }
    pub fn startup(&mut self) -> Result<(), Error> {
        if self.owner.is_none() {
            self.owner = Some(self.c.store("postgres", clock_fn(&self.clock)));
        }
        self.m.startup(self.owner.as_mut().unwrap())
    }
    pub fn set_clock(&self, t: u64) {
        self.clock.store(t, Ordering::SeqCst);
    }
    /// A short-lived superuser statement (no foreign client may stay idle across a block, Strict policy).
    pub fn update(&self, sql: &str) {
        self.c.sql("postgres").batch_execute(sql).unwrap();
    }
    pub fn retention(&self, queue: u16, ms: i64) {
        self.c
            .sql("postgres")
            .execute(
                "UPDATE relay.directions SET retention=$2 WHERE route=$1",
                &[&&id(1, queue)[..], &ms],
            )
            .unwrap();
    }
    pub fn submit(&self, store: &mut Store, q: u16, bucket: usize) -> Result<i64, Error> {
        self.tx.submit(store, q, bucket)
    }
    /// CAPMOVE-D2: the charges of a slot's live rows, from their chunk lengths through `capacity::part_charge`
    /// (independent of the startup scan's SQL formula).
    pub fn live_charge(&self, slot: u32) -> u64 {
        let q = format!("SELECT octet_length(chunk) FROM relay.custody_s{slot}");
        self.c
            .sql("postgres")
            .query(&q, &[])
            .unwrap()
            .iter()
            .map(|r| {
                sigrelay_relay_postgres::capacity::part_charge(r.get::<_, i32>(0) as usize).unwrap()
            })
            .sum()
    }
    /// `Φ(s)` measured by SQL: heap main, FSM, VM and the key's main and FSM forks.
    pub fn phi(&self, slot: u32) -> u64 {
        let q = format!("SELECT pg_relation_size('relay.custody_s{slot}','main')+pg_relation_size('relay.custody_s{slot}','fsm')+pg_relation_size('relay.custody_s{slot}','vm')+pg_relation_size('relay.custody_s{slot}_pkey','main')+pg_relation_size('relay.custody_s{slot}_pkey','fsm')");
        let v: i64 = self.c.sql("postgres").query_one(&q, &[]).unwrap().get(0);
        v as u64
    }
}

/// A fetch page: the (seq, envelope) entries and `more`.
pub(super) fn fetch(
    store: &mut Store,
    q: u16,
    after: u64,
    limit: u16,
) -> Result<(Vec<(u64, Vec<u8>)>, bool), Error> {
    let out = store.execute(Input::Fetch(Read {
        principal: Principal {
            account: id(3, q),
            device: id(4, q),
            generation: 2,
            enrollment: [0; 16],
        },
        queue: id(2, q),
        after,
        limit,
    }))?;
    let more = u16::from_be_bytes(out[0][66..68].try_into().unwrap()) == 2;
    let entries = out[1..]
        .chunks(2)
        .map(|p| {
            (
                u64::from_be_bytes(p[0][24..32].try_into().unwrap()),
                p[1].clone(),
            )
        })
        .collect();
    Ok((entries, more))
}

/// Fetch until `more = false` from `after`, following the last returned sequence; returns every entry and the calls.
pub(super) fn drain(
    store: &mut Store,
    q: u16,
    mut after: u64,
    limit: u16,
) -> (Vec<(u64, Vec<u8>)>, usize) {
    let mut all = Vec::new();
    for calls in 1..10_000 {
        let (page, more) = fetch(store, q, after, limit).unwrap();
        if let Some((last, _)) = page.last() {
            after = *last;
        }
        all.extend(page);
        if !more {
            return (all, calls);
        }
    }
    panic!("the drain did not terminate");
}

pub(super) fn hook(f: impl Fn(Stage) -> bool + Send + Sync + 'static) -> Option<Hook> {
    Some(Arc::new(f))
}

#[test]
fn fetch_drains_one_two_and_three_part_messages_at_every_limit() {
    let h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    let mut sent = Vec::new();
    // Every wire size: 1,760, 2,528, 5,600 (one part), 9,696 (two) and 17,888 bytes (three).
    for i in 0..70 {
        let bucket = [0, 4, 3, 1, 2, 4, 3, 3, 4, 0][i % 10];
        sent.push(h.submit(&mut s, 0, bucket).unwrap() as u64);
    }
    let (all, _) = drain(&mut s, 0, 0, 64);
    let reference: Vec<u64> = all.iter().map(|(q, _)| *q).collect();
    assert_eq!(reference, sent);
    for limit in [1, 2, 3, 5, 7, 63, 64] {
        let (again, calls) = drain(&mut s, 0, 0, limit);
        assert_eq!(again, all, "limit {limit}");
        assert!(calls >= all.len().div_ceil(usize::from(limit)));
    }
    // Every envelope is returned byte for byte, whole (sizes are the five wire sizes).
    assert!(all
        .iter()
        .all(|(_, e)| [1_760, 2_528, 5_600, 9_696, 17_888].contains(&e.len())));
}

#[test]
fn aborted_admissions_leave_no_visible_part_and_keep_their_charge() {
    let h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    let (before, _) = h.m.slot_counter(slot).unwrap();
    s.set_admission_hook(hook(|st| matches!(st, Stage::Inserted { .. })));
    for _ in 0..5 {
        assert!(h.submit(&mut s, 0, 4).is_err());
    }
    s.set_admission_hook(None);
    let (after, _) = h.m.slot_counter(slot).unwrap();
    assert_eq!(
        after - before,
        5 * 20_844,
        "aborted three-part charges are never refunded"
    );
    // The aborted attempts had sequence 2; the next committed admission takes it.
    assert_eq!(h.submit(&mut s, 0, 1).unwrap(), 2);
    let (all, _) = drain(&mut s, 0, 0, 64);
    assert_eq!(all.iter().map(|(q, _)| *q).collect::<Vec<_>>(), vec![1, 2]);
    assert_eq!(all[1].1.len(), 2_528);
}

#[test]
fn tampered_parts_are_refused_never_partially_output() {
    // Design 3.10 step 6: missing, inconsistent, wrong-length and `part ≥ nparts` fixtures are the fixed alarm.
    let h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    for _ in 0..6 {
        h.submit(&mut s, 0, 4).unwrap();
    }
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    let t = format!("relay.custody_s{slot}");
    let (good, _) = drain(&mut s, 0, 0, 64);
    assert_eq!(good.len(), 6);
    let unauthorized = s.execute(Input::Fetch(Read {
        principal: Principal {
            account: id(3, 0),
            device: id(4, 0),
            generation: 1,
            enrollment: [0; 16],
        },
        queue: id(2, 0),
        after: 0,
        limit: 1,
    }));
    assert!(matches!(unauthorized, Err(Error::Rejected)));
    assert_eq!(h.m.pool_stats().fetch_alarms, 0);
    for (seq, change) in [
        (2, format!("DELETE FROM {t} WHERE seq=2 AND part=1")),
        (
            3,
            format!("UPDATE {t} SET ordinal=99 WHERE seq=3 AND part=2"),
        ),
        (4, format!("UPDATE {t} SET nparts=2 WHERE seq=4")),
        (
            5,
            format!("UPDATE {t} SET chunk=substring(chunk FROM 2) WHERE seq=5 AND part=0"),
        ),
        (
            6,
            format!("UPDATE {t} SET expires=expires+1 WHERE seq=6 AND part=1"),
        ),
    ] {
        h.update(&change);
        // A page that reaches the tampered message is refused as a whole; an untouched message is still served.
        // (A page of `limit` messages validates its `limit + 1` look-ahead identities too.)
        let before = h.m.pool_stats().fetch_alarms;
        assert!(
            matches!(fetch(&mut s, 0, seq - 1, 1), Err(Error::Rejected)),
            "seq {seq}"
        );
        assert_eq!(h.m.pool_stats().fetch_alarms, before + 1, "seq {seq}");
    }
}

/// A many-class labelled menu (design 3.3: tests inject a short menu, labelled): classes of 10 … 600 minutes,
/// so one tick assigns about six windows per class and one queue can span more than `K_LOCK` slots.
pub(super) fn many_classes(fetch_cap: usize) -> Config {
    Config {
        menu: (1..=60).map(|k| k * W).collect(),
        fetch_cap,
        ..Config::default()
    }
}

/// Spread queue 0 over 60 classes × 6 windows (360 slots), one committed message each; returns the sequences with
/// their expiry.
fn spread(h: &H, s: &mut Store) -> Vec<(i64, i64)> {
    let mut sent = Vec::new();
    for k in 1..=60i64 {
        h.retention(0, k * W);
        for j in 0..6i64 {
            let t = T0 as i64 + j * W;
            h.set_clock(t as u64);
            sent.push((h.submit(s, 0, 0).unwrap(), t + k * W));
        }
    }
    sent
}

/// Leave abort-only bounds for the next sequence in more live slots than the fetch can probe.
fn leave_aborted_bounds(h: &H, s: &mut Store, cap: usize, t: i64) {
    let inserted = Arc::new(std::sync::Mutex::new(std::collections::BTreeSet::new()));
    let observed = inserted.clone();
    s.set_admission_hook(hook(move |stage| {
        if let Stage::Inserted { slot } = stage {
            assert!(observed.lock().unwrap().insert(slot));
            return true;
        }
        false
    }));
    let slots = (1..=60i64)
        .flat_map(|k| (0..6).map(move |j| (k * W, T0 as i64 + j * W)))
        .filter(|(retention, admitted)| retention + admitted >= t)
        .take(cap + 1);
    for (retention, admitted) in slots {
        h.retention(0, retention);
        h.set_clock(admitted as u64);
        assert!(h.submit(s, 0, 2).is_err());
    }
    s.set_admission_hook(None);
    h.set_clock(t as u64);
    assert_eq!(inserted.lock().unwrap().len(), cap + 1);
}

/// Fetch while the new parts and index entry exist but the admission has not committed.
fn admit_during_fetch(h: &H, s: &mut Store, after: u64) -> u64 {
    use std::sync::{mpsc, Mutex};
    use std::time::Duration;

    let (inserted, ready) = mpsc::channel();
    let (release, resume) = mpsc::channel();
    let resume = Mutex::new(resume);
    let mut writer = h.serving();
    writer.set_admission_hook(hook(move |stage| {
        if matches!(stage, Stage::Inserted { .. }) {
            inserted.send(()).unwrap();
            return resume
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10))
                .is_err();
        }
        false
    }));
    let tx = h.tx.clone();
    let writer = std::thread::spawn(move || tx.submit(&mut writer, 0, 0));
    let page = ready
        .recv_timeout(Duration::from_secs(10))
        .map(|()| fetch(s, 0, after, 64));
    let released = release.send(());
    let seq = writer.join().unwrap().unwrap() as u64;
    released.unwrap();
    let (page, more) = page.unwrap().unwrap();
    assert!(
        page.is_empty() && !more,
        "uncommitted admission was visible"
    );
    seq
}

#[test]
fn more_than_k_lock_candidates_drain_at_caps_256_16_and_8_with_expired_aborted_and_concurrent_entries(
) {
    let mut h = H::new(many_classes(256), 1, W);
    let mut s = h.serving();
    let mut sent = spread(&h, &mut s);
    drop(s);
    let t = T0 as i64 + 2 * W + W / 2;
    for cap in [256, 16, 8] {
        h.set_clock(t as u64);
        h.m = Maintenance::with_config(many_classes(cap));
        h.startup().unwrap();
        let mut s = h.serving();
        leave_aborted_bounds(&h, &mut s, cap, t);
        let after = sent.last().unwrap().0 as u64;
        // Rule 4: the aborts' lower bound is beyond the snapshot. This also binds the reader's wake
        // source before the writer takes the advisory lock.
        let (page, more) = fetch(&mut s, 0, after, 64).unwrap();
        assert!(page.is_empty() && !more, "cap {cap}: aborted admissions");
        let retention = 60 * W;
        h.retention(0, retention);
        let next = admit_during_fetch(&h, &mut s, after);
        assert_eq!(next, after + 1, "cap {cap}: aborts did not advance seq");
        sent.push((next as i64, t + retention));

        // All cap+1 aborted bounds and the new admission can now be candidates at next.
        // The first page resolves those ties across probe batches.
        let (page, more) = fetch(&mut s, 0, after, 64).unwrap();
        assert!(!more, "cap {cap}: no remaining positions");
        assert_eq!(page.len(), 1, "cap {cap}: expected exactly one admission");
        assert_eq!(page[0].0, next);

        let (got, _) = drain(&mut s, 0, 0, 5);
        let expected: Vec<_> = sent
            .iter()
            .filter(|(_, expires)| *expires >= t)
            .map(|(seq, _)| *seq as u64)
            .collect();
        assert_eq!(
            got.iter().map(|(seq, _)| *seq).collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn stale_aborted_entries_in_more_than_256_slots_drain_and_tighten() {
    // Round 3: more than 256 slots each hold an aborted admission and only already-read rows; with upper-bound
    // tightening the drain terminates. Rule 4: at the end of the queue the stale entries end at once.
    let h = H::new(many_classes(256), 1, W);
    let mut s = h.serving();
    let sent = spread(&h, &mut s);
    let last = sent.last().unwrap().0 as u64;
    // Read everything (at T0 no window has ended).
    h.set_clock(T0);
    let (all, _) = drain(&mut s, 0, 0, 64);
    assert_eq!(all.len(), sent.len());
    // One aborted admission in each of the 360 slots (all at sequence last + 1).
    s.set_admission_hook(hook(|st| matches!(st, Stage::Inserted { .. })));
    for k in 1..=60i64 {
        h.retention(0, k * W);
        for j in 0..6i64 {
            h.set_clock((T0 as i64 + j * W) as u64);
            assert!(h.submit(&mut s, 0, 0).is_err());
        }
    }
    s.set_admission_hook(None);
    // Rule 4: λ = last + 1 > S_snap for every stale entry: one empty, final page.
    let (page, more) = fetch(&mut s, 0, last, 64).unwrap();
    assert!(page.is_empty() && !more);
    // One more committed message makes every stale entry a candidate (λ = S_snap): the drain still terminates,
    // returns exactly that message, and tightening consumes the stale entries at up to 256 per call.
    h.retention(0, W);
    h.set_clock(T0);
    let next = h.submit(&mut s, 0, 0).unwrap() as u64;
    assert_eq!(next, last + 1);
    let (got, calls) = drain(&mut s, 0, last, 64);
    assert_eq!(got.iter().map(|(q, _)| *q).collect::<Vec<_>>(), vec![next]);
    assert!(calls <= 3, "calls {calls}");
    let (page, more) = fetch(&mut s, 0, next, 64).unwrap();
    assert!(page.is_empty() && !more, "tightened");
}

#[test]
fn idle_sweep_keeps_replay_through_the_custody_deadline() {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut store = h.serving();
    h.submit(&mut store, 0, 0).unwrap();
    drop(store);
    let end = T0 + DAY as u64;
    for (time, expected) in [(end, 1i64), (end + 1, 0)] {
        h.set_clock(time);
        h.tick().unwrap();
        let count: i64 =
            h.c.sql("postgres")
                .query_one("SELECT count(*) FROM relay.replay", &[])
                .unwrap()
                .get(0);
        assert_eq!(count, expected);
        let mut store = h.serving();
        let (page, _) = fetch(&mut store, 0, 0, 1).unwrap();
        assert_eq!(page.len(), expected as usize);
    }
}

#[test]
fn expiry_canonicalizes_into_the_exact_free_state_and_the_fifo_tail() {
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    for b in [0, 4, 3] {
        h.submit(&mut s, 0, b).unwrap();
    }
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    assert!(h.phi(slot) > 8_192);
    let before = h.m.pool_stats();
    drop(s);
    // The window ends at (w + 1)·W ≤ n: the next tick canonicalizes it (design 3.3 N4).
    let end = ((T0 as i64 + DAY) / W + 1) * W;
    let fifo_before: i64 = h
        .c
        .sql("postgres")
        .query_one("WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), g AS (SELECT max(gen) g FROM m) SELECT max(fifo) FROM m, g WHERE m.gen=g.g AND kind=1 AND state=0", &[])
        .unwrap()
        .get(0);
    h.set_clock(end as u64);
    h.tick().unwrap();
    let after = h.m.pool_stats();
    // C5a: the round also moves the open frontier windows (each canonicalizes its old slot); one expiry.
    assert_eq!(after.expired, before.expired + 1);
    assert!(after.map_rebuilds > before.map_rebuilds);
    let mut sql = h.c.sql("postgres");
    let row = sql
        .query_one(&format!("SELECT pg_relation_size('relay.custody_s{slot}'), pg_relation_size('relay.custody_s{slot}_pkey'), h.relpages, h.reltuples::float8, h.relallvisible, h.relallfrozen, i.relpages, i.reltuples::float8 FROM pg_class h, pg_class i WHERE h.oid='relay.custody_s{slot}'::regclass AND i.oid='relay.custody_s{slot}_pkey'::regclass"), &[])
        .unwrap();
    assert_eq!((row.get::<_, i64>(0), row.get::<_, i64>(1)), (0, 8_192));
    assert_eq!(
        (
            row.get::<_, i32>(2),
            row.get::<_, f64>(3),
            row.get::<_, i32>(4),
            row.get::<_, i32>(5)
        ),
        (0, 0.0, 0, 0)
    );
    assert_eq!((row.get::<_, i32>(6), row.get::<_, f64>(7)), (1, 0.0));
    // The map row is FREE at the FIFO tail on the authoritative table: above every FREE number before the round
    // (C5a: the same round also returns the moved windows' old slots behind it).
    let (state, fifo): (i16, i64) = {
        let r = sql.query_one(&format!("WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), g AS (SELECT max(gen) g FROM m) SELECT state, fifo FROM m, g WHERE m.gen=g.g AND kind=1 AND id={slot}"), &[]).unwrap();
        (r.get(0), r.get(1))
    };
    assert_eq!(state, 0);
    assert!(fifo > fifo_before, "{fifo} > {fifo_before}");
    drop(sql);
    let mut s = h.serving();
    let (page, more) = fetch(&mut s, 0, 0, 64).unwrap();
    assert!(page.is_empty() && !more);
    assert!(h.m.active_slot(DAY, T0 as i64).is_none());
    // A new admission targets a newly assigned slot.
    h.submit(&mut s, 0, 0).unwrap();
}

#[test]
fn expiry_canonicalizes_a_slot_heap_above_the_parallel_build_threshold() {
    // CANON-128: from a heap of `min_parallel_table_scan_size` (8 MB, 1,024 pages) PostgreSQL plans a parallel
    // REINDEX, whose participants always spill a temporary tape that the maintenance role's `temp_file_limit = 0`
    // refuses; Tr builds serially. 1,100 rows of 4 KiB (one per page) put the heap above it, far below `S_max`.
    let mut h = H::new(Config::default(), 1, DAY);
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    h.owner = None;
    let fill = format!("INSERT INTO relay.custody_s{slot}(seq,ordinal,admitted,expires,part,nparts,queue,chunk) SELECT n,n,$1,$2,0,1,$3::bytea,$4::bytea FROM generate_series(1::int8,1100::int8) n");
    h.c.sql("postgres")
        .execute(
            &fill,
            &[
                &(T0 as i64),
                &(T0 as i64 + DAY),
                &&id(2, 0)[..],
                &vec![0x5au8; 4096],
            ],
        )
        .unwrap();
    let pages: i64 =
        h.c.sql("postgres")
            .query_one(
                &format!("SELECT pg_relation_size('relay.custody_s{slot}')/8192"),
                &[],
            )
            .unwrap()
            .get(0);
    assert!(pages >= 1_100, "heap pages {pages}");
    // The raw fill bypassed admission: a new startup anchors the counter from the measured forks. META042 C5a: the
    // startup round moves the window (it is on the frontier), so the large heap is first canonicalized as the move's
    // old slot, through the same serial Tr; the window's rows now live in the FREE head, whose counter starts at Φ.
    h.m = Maintenance::with_config(Config {
        round_ms: 0,
        ..Config::default()
    });
    let moves = h.m.pool_stats().moves;
    h.startup().unwrap();
    assert!(
        h.m.pool_stats().moves > moves,
        "the startup round moved the window"
    );
    assert_eq!(
        slot_sizes(&h, slot),
        (0, 8_192),
        "the large old slot is canonical"
    );
    let moved = h.m.active_slot(DAY, T0 as i64).unwrap();
    assert_ne!(moved, slot);
    // CAPMOVE-D2: startup anchored the old slot at max(Φ, Σ live charges) = the charges (1,100 · 8,344 bytes),
    // which the move carried; the item-6 freeze's fork pages stay inside the model.
    let (ctr, phi) = (h.m.slot_counter(moved).unwrap().0, h.phi(moved));
    assert_eq!(h.live_charge(moved), 1_100 * 8_344);
    assert_eq!(
        ctr,
        1_100 * 8_344,
        "the move carried the startup charge sum"
    );
    assert!(phi <= ctr + sigrelay_relay_postgres::capacity::S_FIX);
    assert!(
        h.phi(moved) >= 1_100 * 8_192,
        "the moved heap is still above the threshold"
    );
    // Expiry canonicalizes the moved, still large slot through the serial Tr as well.
    let before = h.m.pool_stats().expired;
    h.set_clock((((T0 as i64 + DAY) / W + 1) * W) as u64);
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().expired, before + 1);
    assert_eq!(h.m.pool_stats().capacity_alarms, 0);
    assert_eq!(slot_sizes(&h, moved), (0, 8_192));
}

/// Heap and key bytes of slot `s`.
fn slot_sizes(h: &H, s: u32) -> (i64, i64) {
    let r = h.c.sql("postgres").query_one(&format!("SELECT pg_relation_size('relay.custody_s{s}'), pg_relation_size('relay.custody_s{s}_pkey')"), &[]).unwrap();
    (r.get(0), r.get(1))
}

#[test]
fn canonicalization_reenters_from_a_completed_reindex() {
    // Design 3.7: a crash after Tr leaves the index row at (0, −1); the re-entry runs the whole sequence from Td and
    // the guarded REINDEX accepts exactly {(1, 0), (0, −1)}.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut s = h.serving();
    h.submit(&mut s, 0, 3).unwrap();
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    drop(s);
    // Td then Tr committed, Tv never ran (separate transactions, as the block runs them).
    h.update(&format!("DELETE FROM relay.custody_s{slot}"));
    h.update(&format!(
        "SET ROLE relay_maintenance; REINDEX TABLE relay.custody_s{slot}; RESET ROLE"
    ));
    let stats: (i32, f32) = {
        let r = h.c.sql("postgres").query_one(&format!("SELECT relpages, reltuples FROM pg_class WHERE oid='relay.custody_s{slot}_pkey'::regclass"), &[]).unwrap();
        (r.get(0), r.get(1))
    };
    assert!(stats == (0, -1.0) || stats == (1, 0.0), "{stats:?}");
    h.update("VACUUM (INDEX_CLEANUP ON, TRUNCATE OFF) pg_catalog.pg_class");
    let before = h.m.pool_stats().expired;
    h.set_clock((((T0 as i64 + DAY) / W + 1) * W) as u64);
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().expired, before + 1);
}

#[test]
fn startup_rebuilds_the_index_and_reanchors_from_storage() {
    let mut h = H::new(Config::default(), 2, DAY);
    let mut s = h.serving();
    for i in 0..12 {
        h.submit(&mut s, i % 2, [0, 4][usize::from(i % 3 == 0)])
            .unwrap();
    }
    let (a, _) = drain(&mut s, 0, 0, 64);
    let (b, _) = drain(&mut s, 1, 0, 64);
    drop(s);
    let old = h.m.active_slot(DAY, T0 as i64).unwrap();
    let start = h.phi(old).max(h.live_charge(old));
    let live = h.live_charge(old);
    // A new process: a fresh maintenance (empty index) on the same database.
    h.m = Maintenance::default();
    h.startup().unwrap();
    // C5a: the startup round moved the window (it is on the frontier). CAPMOVE-D2: startup anchored the old slot at
    // max(Φ, Σ live charges), and the move carried it (or the new slot's allocation at T1, if larger).
    let slot = h.m.active_slot(DAY, T0 as i64).unwrap();
    let (ctr, phi) = (h.m.slot_counter(slot).unwrap().0, h.phi(slot));
    assert_eq!(h.live_charge(slot), live, "the move copied every live row");
    assert!(
        ctr >= start && ctr <= start.max(phi),
        "startup ctr = max(Φ, Σ live charges) {start}, carried by the move: {ctr}"
    );
    let mut s = h.serving();
    assert_eq!(drain(&mut s, 0, 0, 64).0, a);
    assert_eq!(drain(&mut s, 1, 0, 64).0, b);
}

#[test]
fn a_versioned_slot_heap_row_trips_the_online_tripwire_into_the_operator_state() {
    // Defect 6's mechanism between blocks: a slot TRUNCATE versions its heap row. The next versioning block's
    // tripwire refuses; maintenance stays in the operator state; startup refuses it too (R1a).
    let mut h = H::new(Config::default(), 1, DAY);
    h.update("TRUNCATE relay.custody_s8030");
    h.set_clock(T0 + 3 * W as u64);
    assert!(
        h.tick().is_err(),
        "the next tick's blocks or raw check refuse"
    );
    assert!(h.tick().is_err(), "operator state");
    assert!(!h.m.healthy());
    // C6: the fixed operator status (design 3.8).
    use sigrelay_relay_postgres::maintenance::OperatorState;
    assert_eq!(h.m.operator_state(), Some(OperatorState::LayoutL));
    assert!(h.startup().is_err());
    assert_eq!(h.m.operator_state(), Some(OperatorState::Inventory));
}

#[test]
fn a_stale_map_pair_is_emptied_by_the_next_rebuild() {
    // Design 3.6: a crash after Q2 leaves the old table at gen − 1; R1a keeps the higher generation and R2 empties
    // the stale table by Q3 (C6; its in-place values are still the after-TRUNCATE ones), before the round's rebuild.
    let mut h = H::new(Config::default(), 1, DAY);
    let mut sql = h.c.sql("postgres");
    let b: bool = sql
        .query_one("SELECT EXISTS(SELECT 1 FROM relay_maint.map_b)", &[])
        .unwrap()
        .get(0);
    let (auth, other) = if b {
        ("map_b", "map_a")
    } else {
        ("map_a", "map_b")
    };
    sql.batch_execute(&format!("INSERT INTO relay_maint.{other} SELECT gen-1,kind,id,state,fifo,cls,win,ctid_blk,ctid_off,facts FROM relay_maint.{auth}")).unwrap();
    drop(sql);
    let before = h.m.pool_stats().map_rebuilds;
    h.m = Maintenance::default();
    h.startup().unwrap();
    assert!(
        before >= 1 && h.m.pool_stats().map_rebuilds >= 1,
        "the first tick rebuilt the stale pair"
    );
    let mut sql = h.c.sql("postgres");
    let rows: (i64, i64) = {
        let r = sql.query_one("SELECT (SELECT count(*) FROM relay_maint.map_a), (SELECT count(*) FROM relay_maint.map_b)", &[]).unwrap();
        (r.get(0), r.get(1))
    };
    assert!(
        rows.0 == 0 || rows.1 == 0,
        "one table empty after the rebuild: {rows:?}"
    );
    drop(sql);
    let mut s = h.serving();
    h.submit(&mut s, 0, 0).unwrap();
}

#[test]
fn a_same_process_q3_failure_keeps_the_rebuild_pending_and_anchors_the_new_slots() {
    // C4B-SOL-03: Q2 commits (authority and the new assignments move), Q3 fails. The next tick at the same cut has
    // no assignment due, yet it rebuilds the stale pair; the new slot was anchored at its measured allocation.
    let mut h = H::new(Config::default(), 1, DAY);
    let before = h.m.pool_stats().map_rebuilds;
    let next = T0 + W as u64;
    h.set_clock(next);
    h.m.fail_next_map_q3();
    assert!(h.tick().is_err(), "Q3 fails");
    let rows = |h: &H| -> (i64, i64) {
        let r = h.c.sql("postgres").query_one("SELECT (SELECT count(*) FROM relay_maint.map_a), (SELECT count(*) FROM relay_maint.map_b)", &[]).unwrap();
        (r.get(0), r.get(1))
    };
    let (a, b) = rows(&h);
    assert!(a > 0 && b > 0, "a stale pair after Q2: {a} {b}");
    assert_eq!(
        h.m.pool_stats().map_rebuilds,
        before,
        "the failed rebuild is not counted"
    );
    // The window newly due at this cut is in service and its counter was anchored even though Q3 failed.
    let slot = h.m.active_slot(DAY, next as i64 + 55 * 60_000).unwrap();
    assert_eq!(h.m.slot_counter(slot).unwrap().0, h.phi(slot));
    // Same cut, nothing new to assign: the pending rebuild still runs and empties the stale table.
    h.tick().unwrap();
    assert_eq!(h.m.pool_stats().map_rebuilds, before + 1);
    let (a, b) = rows(&h);
    assert!(a == 0 || b == 0, "one table empty: {a} {b}");
    let mut s = h.serving();
    h.set_clock(next + 55 * 60_000);
    h.submit(&mut s, 0, 0).unwrap();
}

#[test]
fn a_new_assignment_is_anchored_at_its_allocation_measured_inside_q2() {
    // B1-opus-02: Q2 commits the round's assignments and the in-memory pool follows. Before the fix each new slot's
    // allocation was a separate read after that commit; if it failed on a healthy connection the slot served from
    // counter 0, below its measured Φ (errata A5). The read now runs inside Q2. Here every read of the new slot after
    // Q2 fails (its table is renamed until the block's epilogue; renaming versions its catalog row, so the tripwire
    // then latches LayoutL, which does not matter for the counter).
    use sigrelay_relay_postgres::crash::{set_hook, Act};
    use std::cell::Cell;
    use std::rc::Rc;
    let mut h = H::new(Config::default(), 1, DAY);
    h.set_clock(T0 + W as u64);
    let (socket, port, role) = (h.c.socket.clone(), h.c.port, h.c.role.clone());
    let connect = move || {
        postgres::Config::new()
            .host_path(&socket)
            .port(port)
            .user(&role)
            .dbname("postgres")
            .connect(postgres::NoTls)
            .unwrap()
    };
    let renamed: Rc<Cell<Option<i32>>> = Rc::default();
    let seen = renamed.clone();
    set_hook(Some(Box::new(move |point| {
        if point == "mappair.after_Q2" && seen.get().is_none() {
            // The slot this rebuild assigned to the one-day class (index 0; the menu has five classes, each with a new
            // window): FREE at the old generation, ACTIVE at the new one.
            let mut sql = connect();
            let slot: i32 = sql
                .query_one(
                    "WITH m AS (SELECT * FROM relay_maint.map_a UNION ALL SELECT * FROM relay_maint.map_b), \
                     g AS (SELECT max(gen) g FROM m) SELECT n.id FROM m n, m o, g WHERE n.gen = g.g \
                     AND o.gen = g.g - 1 AND n.kind = 1 AND o.kind = 1 AND n.id = o.id AND n.state = 1 \
                     AND o.state = 0 AND n.cls = 0 ORDER BY n.id LIMIT 1",
                    &[],
                )
                .unwrap()
                .get(0);
            sql.batch_execute(&format!(
                "ALTER TABLE relay.custody_s{slot} RENAME TO post_c8_renamed"
            ))
            .unwrap();
            seen.set(Some(slot));
        } else if point == "block.before_catalog_vacuum" {
            if let Some(slot) = seen.get() {
                let mut sql = connect();
                let back: bool = sql
                    .query_one(
                        "SELECT EXISTS (SELECT 1 FROM pg_class WHERE relname = 'post_c8_renamed')",
                        &[],
                    )
                    .unwrap()
                    .get(0);
                if back {
                    sql.batch_execute(&format!(
                        "ALTER TABLE relay.post_c8_renamed RENAME TO custody_s{slot}"
                    ))
                    .unwrap();
                }
            }
        }
        Act::Go
    })));
    let ticked = h.tick();
    set_hook(None);
    assert!(
        ticked.is_err(),
        "the renamed catalog row trips the tripwire"
    );
    let slot = renamed.get().expect("the round assigned a slot") as u32;
    assert_eq!(
        h.m.active_slot(DAY, T0 as i64 + W + 55 * 60_000),
        Some(slot),
        "the assignment is in service"
    );
    let phi = h.phi(slot);
    assert!(phi >= 8_192);
    assert_eq!(
        h.m.slot_counter(slot).unwrap().0,
        phi,
        "anchored at the allocation measured inside Q2"
    );
}
