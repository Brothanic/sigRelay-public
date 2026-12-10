//! Lookups over real `e`/`y` (§1.5, freeze §3): exact liveness, the running payload maximum,
//! append refusals before any write, true key collisions and the `j` range (amendment 1).
use super::*;
use crate::trie::{Domain, Insert, Ranges, Status, Targets};

#[test]
fn processed_and_replay_only_frames_read_back() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let a = records(1, 1, 5 * DAY);
    let heads = dir.processed(&log, &ReceiveHeads::default(), &a);
    let lone = pair_record(2, 6 * DAY);
    let heads = dir.replay(&log, &heads, &lone);
    assert_eq!((heads.e.n, heads.y.entries), (2, 4));
    let r = log.records(&dir.fs, &heads, &EMPTY);
    assert!(same_logical(
        &r.logical(&a.0.logical_id).unwrap().unwrap(),
        &a.0
    ));
    assert!(r.logical(&id(9)).unwrap().is_none());
    assert!(r.replay_used(&a.1.key_id, &a.1.attempt_id).unwrap());
    assert!(r.replay_used(&lone.key_id, &lone.attempt_id).unwrap());
    assert!(!r.replay_used(&a.1.key_id, &lone.attempt_id).unwrap());
    let payload = r.payload(&a.0.payload_id).unwrap();
    assert_eq!(payload, Some((0x8000, digest(1))));
    assert!(r.payload(&id(77)).unwrap().is_none());
    drop(r);
    // Neither component leaves the heads unchanged without I/O.
    let calls = dir.fs.calls();
    assert_eq!(dir.stage(&log, &heads, &EMPTY, None, None).unwrap(), heads);
    assert_eq!(dir.fs.calls(), calls);
    // An empty y is a miss with no I/O.
    let none = ReceiveHeads::default();
    assert!(log
        .records(&dir.fs, &none, &EMPTY)
        .logical(&id(1))
        .unwrap()
        .is_none());
    assert_eq!(dir.fs.calls(), calls);
}

/// Live iff floor <= horizon(deadline), with the pre-transition floor of construction; an
/// expired identity can be recorded again and replaces its entry.
#[test]
fn liveness_is_exact_at_the_horizon() {
    let (view, mut dir) = (View::new(), Dir::new());
    let a = records(1, 1, 5 * DAY);
    let heads = dir.processed(&view.at(0), &ReceiveHeads::default(), &a);
    let at = |floor| {
        let log = view.at(floor);
        let r = log.records(&dir.fs, &heads, &EMPTY);
        let logical = r.logical(&a.0.logical_id).unwrap().is_some();
        let pair = r.replay_used(&a.1.key_id, &a.1.attempt_id).unwrap();
        let payload = r.payload(&a.0.payload_id).unwrap().is_some();
        [logical, pair, payload]
    };
    assert_eq!(at(5 * DAY + HORIZON), [true; 3]);
    assert_eq!(at(past(5 * DAY)), [false; 3]);
    // Recorded again once expired: replaced in place, entries unchanged.
    let later = view.at(past(5 * DAY));
    let again = records(1, 1, 40 * DAY);
    let next = dir.processed(&later, &heads, &again);
    assert_eq!((next.e.n, next.y.entries), (2, 3));
    let r = later.records(&dir.fs, &next, &EMPTY);
    assert_eq!(r.logical(&id(1)).unwrap().unwrap().deadline, 40 * DAY);
}

#[test]
fn refusals_come_before_any_write() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let a = records(1, 1, 5 * DAY);
    let heads = dir.processed(&log, &ReceiveHeads::default(), &a);
    let before = (dir.mutations(), dir.fs.get(E_FILE), dir.fs.get(Y_FILE));
    let invalid_log = Err(Error::Log(log::Error::Invalid));
    let invalid_trie = Err(Error::Trie(trie::Error::Invalid));
    // A logical record alone (no-migration) and invalid records: no I/O at all.
    let calls = dir.fs.calls();
    let b = records(2, 2, 5 * DAY);
    assert_eq!(
        dir.stage(&log, &heads, &EMPTY, Some(&b.0), None),
        invalid_log
    );
    let mut zero = b.clone();
    zero.0.payload_id = [0; 32];
    assert_eq!(
        dir.stage(&log, &heads, &EMPTY, Some(&zero.0), Some(&zero.1)),
        invalid_log
    );
    let mut overflow = b.1.clone();
    overflow.deadline = u64::MAX;
    assert_eq!(
        dir.stage(&log, &heads, &EMPTY, None, Some(&overflow)),
        invalid_log
    );
    assert_eq!(dir.fs.calls(), calls);
    // A live logical id, a live pair, a live payload with another digest: refused after the
    // reads, before the first write.
    let mut same_id = records(2, 2, 5 * DAY);
    same_id.0.logical_id = a.0.logical_id;
    let mut same_pair = records(3, 3, 5 * DAY);
    same_pair.1 = a.1.clone();
    let mut other_digest = records(4, 1, 5 * DAY);
    other_digest.0.payload_digest = digest(99);
    for (l, r) in [&same_id, &same_pair, &other_digest] {
        assert_eq!(
            dir.stage(&log, &heads, &EMPTY, Some(l), Some(r)),
            invalid_trie
        );
    }
    assert_eq!(
        dir.stage(&log, &heads, &EMPTY, None, Some(&a.1)),
        invalid_trie
    );
    assert_eq!(
        before,
        (dir.mutations(), dir.fs.get(E_FILE), dir.fs.get(Y_FILE))
    );
}

/// payload_max_deadline is max(this deadline, the live maximum of the previous newest frame),
/// so one descriptor answers for every logical id on the payload.
#[test]
fn the_payload_maximum_runs_through_the_lpl_lookup() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let long = records(1, 1, 10 * DAY);
    let short = records(2, 1, 2 * DAY);
    let heads = dir.processed(&log, &ReceiveHeads::default(), &long);
    let heads = dir.processed(&log, &heads, &short);
    let newest = log.e.read(&dir.fs, &heads.e, 1).unwrap().unwrap();
    let frame = Frame::decode(&newest.plaintext).unwrap();
    assert_eq!(frame.logical.unwrap().1, 10 * DAY);
    // lid 1, lid 2, one lpl, rpl 1, rpl 2.
    assert_eq!(heads.y.entries, 5);
    let at = view.at(past(2 * DAY));
    {
        let r = at.records(&dir.fs, &heads, &EMPTY);
        assert!(r.logical(&id(2)).unwrap().is_none());
        assert!(r.logical(&id(1)).unwrap().is_some());
        assert_eq!(
            r.payload(&long.0.payload_id).unwrap(),
            Some((0x8000, digest(1)))
        );
    }
    let gone = view.at(past(10 * DAY));
    let r = gone.records(&dir.fs, &heads, &EMPTY);
    assert!(r.payload(&long.0.payload_id).unwrap().is_none());
    drop(r);
    // A dead descriptor is replaced without the consistency check and restarts the maximum.
    let mut fresh = records(3, 1, 50 * DAY);
    fresh.0.payload_digest = digest(42);
    let heads = dir.processed(&gone, &heads, &fresh);
    let r = gone.records(&dir.fs, &heads, &EMPTY);
    assert_eq!(
        r.payload(&fresh.0.payload_id).unwrap(),
        Some((0x8000, digest(42)))
    );
}

/// `count` logical ids on one payload keep one `lpl` descriptor, across rollovers when there
/// are enough of them (4,227 Processed frames of 248 admitted bytes fill a segment).
fn many_ids_on_one_payload(count: u64) {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let mut heads = ReceiveHeads::default();
    for n in 0..count {
        heads = dir.processed(&log, &heads, &records(n, 7, 3 * DAY + n));
    }
    let seals = count / 4_227;
    assert_eq!(
        (u64::from(heads.e.tail_segment), heads.e.n),
        (seals, count + seals)
    );
    assert_eq!(heads.y.entries, 2 * count + 1);
    let r = log.records(&dir.fs, &heads, &EMPTY);
    for n in [0, count / 2, count - 1] {
        assert_eq!(r.logical(&id(n)).unwrap().unwrap().deadline, 3 * DAY + n);
    }
    assert!(r.payload(&id(1_000_007)).unwrap().is_some());
    if seals > 0 {
        let seal = log.e.read(&dir.fs, &heads.e, 4_227).unwrap().unwrap();
        let seal = log::Seal::decode(&seal.plaintext).unwrap();
        assert_eq!((seal.records, seal.y_written), (4_227, 3 * 4_227));
        assert_eq!(seal.max_deadline, 3 * DAY + 4_226);
        assert_eq!(
            r.logical(&id(4_227)).unwrap().unwrap().deadline,
            3 * DAY + 4_227
        );
    }
}

#[test]
fn many_logical_ids_share_one_payload_descriptor() {
    many_ids_on_one_payload(500);
}

/// Plan L3: 10,000 logical ids on one payload, through two rollovers.
#[test]
#[ignore = "long: 10,000 staged receive frames"]
fn ten_thousand_logical_ids_share_one_payload_descriptor() {
    many_ids_on_one_payload(10_000);
}

/// Keys that collide for chosen identities: a true 128-bit collision.
struct Colliding;
impl KeyFn for Colliding {
    fn key(&self, domain: Domain, identity: &[u8]) -> Result<[u8; 16], trie::Error> {
        let identity = match (domain, identity.get(24..32)) {
            (Domain::Lid, Some(n)) if [2u64, 3].iter().any(|k| n == k.to_be_bytes()) => &id(1)[..],
            _ => identity,
        };
        HmacKeys(&FP).key(domain, identity)
    }
}

/// A colliding entry with a different verified identity is a candidate miss, never a hit
/// and never a fault.
#[test]
fn a_true_key_collision_is_a_miss() {
    let (view, mut dir) = (View::with_keys(Box::new(Colliding)), Dir::new());
    let log = view.at(0);
    let one = records(1, 1, 5 * DAY);
    let two = records(2, 2, 5 * DAY);
    let heads = dir.processed(&log, &ReceiveHeads::default(), &one);
    let heads = dir.processed(&log, &heads, &two);
    let r = log.records(&dir.fs, &heads, &EMPTY);
    assert!(same_logical(&r.logical(&id(1)).unwrap().unwrap(), &one.0));
    assert!(same_logical(&r.logical(&id(2)).unwrap().unwrap(), &two.0));
    assert!(r.logical(&id(3)).unwrap().is_none());
    // The protocol classifies the colliding envelope normally.
    let three = records(3, 3, 5 * DAY);
    let (h, c, a) = envelope(&three, 1);
    let plan = receive(&core(0, 0), &r, &h, &c, a, DAY, equal).unwrap();
    assert_eq!(plan.outcome, Outcome::Processed);
}

/// A Targets that must never be asked: a fresh `jnk` key has no candidates.
struct NoTargets;
impl Targets<FaultFs> for NoTargets {
    fn same(
        &self,
        _: &FaultFs,
        _: Domain,
        _: u64,
        _: &[u8],
    ) -> Result<Option<Status>, trie::Error> {
        Err(trie::Error::Invalid)
    }
}

/// Amendment 1: `y` pages hold `jnk` entries checked against `j`'s live range, so reads and
/// staging need the `j` head. With an empty `j` the same page is refused as corrupt (the
/// red control of the seam).
#[test]
fn y_reads_and_writes_need_the_j_range() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let a = records(1, 1, 5 * DAY);
    let heads = dir.processed(&log, &ReceiveHeads::default(), &a);
    // One junk frame in j and its jnk entry in the same (root) leaf of y.
    let mut touched = Touched::default();
    let (j, _) = j_log()
        .append_junk(&mut dir.fs, &mut dir.rng, &EMPTY, &[0x77; 40], &mut touched)
        .unwrap();
    let ranges = Ranges::from_heads(&EMPTY, &EMPTY, &heads.e, &j).unwrap();
    let junk = [Insert {
        domain: Domain::Jnk,
        identity: &[0x99; 48],
        index: 0,
    }];
    let mut io = Io {
        fs: &mut dir.fs,
        random: &mut dir.rng,
        touched: &mut touched,
    };
    let y = view
        .trie()
        .insert(&mut io, &heads.y, &ranges, &junk, &NoTargets)
        .unwrap();
    touched.sync(&mut dir.fs).unwrap();
    let heads = ReceiveHeads { e: heads.e, y };
    assert_eq!(heads.y.entries, 4);

    let r = log.records(&dir.fs, &heads, &j);
    assert!(r.logical(&id(1)).unwrap().is_some());
    let red = log.records(&dir.fs, &heads, &EMPTY);
    assert_eq!(red.logical(&id(1)).err(), Some(Fault::Corrupt));

    drop((r, red));
    let b = records(2, 2, 5 * DAY);
    let mutations = dir.mutations();
    let refused = dir.stage(&log, &heads, &EMPTY, Some(&b.0), Some(&b.1));
    assert_eq!(refused, Err(Error::Trie(trie::Error::Corrupt)));
    assert_eq!(dir.mutations(), mutations);
    let next = dir.stage(&log, &heads, &j, Some(&b.0), Some(&b.1)).unwrap();
    assert_eq!(next.y.entries, 7, "the jnk entry survives the leaf rewrite");
    assert!(log
        .records(&dir.fs, &next, &j)
        .logical(&id(2))
        .unwrap()
        .is_some());
}
