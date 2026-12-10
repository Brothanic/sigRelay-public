//! META042 C4b wire equality (catalog design 3.10 "byte-for-byte wire equality against the current implementation"):
//! one deterministic operation script whose every output is digested into a transcript. The transcript files in
//! `tests/vectors/` were recorded on the partitioned-custody implementation (pre-C4b base dc25427) with
//! `wire::record_the_pre_c4b_transcript` and are compared byte for byte (per output: entry count, total length
//! and a 64-bit FNV-1a digest of the length-prefixed entries).
//!
//! RELAY-A6B (F2-opus-02): the fixture envelopes now carry the real `final_envelope_digest` (the relay refuses any
//! other). Their FETCH lines were re-derived, not re-recorded from this implementation: an independent model of
//! this script, which reproduces every recorded FETCH line exactly with the old constant digest, recomputed them
//! with the real one. Only each envelope's last 48 octets change; every other line is the recording.
//!
//! The script covers every envelope size the wire admits (1, 2 and 3 parts), two queues sharing slots, two
//! retention classes on one queue (overlapping ranges), replays, every page limit cut and a byte-budget cut,
//! cursors and high water, a maintenance tick, and a one-day clock step that expires part of the data.
use super::*;
use sigrelay_wire::{codec::Kind, contexts::MessageHeader};

const ROUTE_B: [u8; 32] = [33; 32];
const QUEUE_B: [u8; 32] = [34; 32];
const ACCOUNT_A: [u8; 32] = [41; 32];
const DEVICE_A: [u8; 32] = [42; 32];
const ACCOUNT_B: [u8; 32] = [43; 32];
const DEVICE_B: [u8; 32] = [44; 32];
const DAY: u64 = 86_400_000;
/// The five ciphertext buckets (codec `messages::envelope`): envelopes of 1,760, 2,528, 5,600, 9,696 (two parts)
/// and 17,888 bytes (three parts).
const BUCKETS: [usize; 5] = [256, 1024, 4096, 8192, 16384];

pub(super) fn envelope(id: u32, bucket: usize, deadline: u64) -> Vec<u8> {
    envelope_with(id, bucket, deadline, &[])
}
/// `envelope` with `canary` written over the start of the ciphertext (META042 C5a physical canary cases).
pub(super) fn envelope_with(id: u32, bucket: usize, deadline: u64, canary: &[u8]) -> Vec<u8> {
    // Identities are never all zero (codec `id`).
    let mut logical = [0xa5u8; 32];
    logical[..4].copy_from_slice(&id.to_be_bytes());
    let h = MessageHeader {
        context: [5; 32],
        direction: 0x8300,
        item: [6; 48],
        slot: 0,
        key_id: [7; 32],
        k_p0: 0,
        k_p1: 0,
        sender_generation: 2,
        logical_id: logical,
        attempt_id: logical,
        deadline,
        bucket: 0x8700 + bucket as u16,
    };
    let mut b = h.encode(boundary()).unwrap().to_vec();
    b.extend((0..1120u32).map(|i| (i.wrapping_mul(7) ^ id) as u8));
    let n = BUCKETS[bucket] + 92;
    b.extend((n as u32).to_be_bytes());
    let at = b.len();
    b.extend((0..n as u32).map(|i| (i.wrapping_mul(31).wrapping_add(id.wrapping_mul(131))) as u8));
    b[at..at + canary.len()].copy_from_slice(canary);
    b.extend([1; 48]); // placeholder; `sealed` writes the digest
    suite::sealed(object(Kind::MessageEnvelope, &b).unwrap())
}

fn fnv(entries: &[Vec<u8>]) -> (usize, u64) {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut total = 0;
    for e in entries {
        total += e.len();
        for b in (e.len() as u64).to_be_bytes().iter().chain(e.iter()) {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    (total, h)
}

struct Script {
    lines: Vec<String>,
    clock: Arc<AtomicU64>,
}
impl Script {
    fn record(&mut self, label: &str, result: Result<Vec<Vec<u8>>, Error>) {
        let line = match result {
            Ok(v) => {
                let (total, h) = fnv(&v);
                format!("{label} ok {} {total} {h:016x}", v.len())
            }
            Err(e) => format!("{label} err {e:?}"),
        };
        self.lines.push(line);
    }
    fn now(&self) -> u64 {
        self.clock.load(Ordering::SeqCst)
    }
    fn advance(&self, ms: u64) {
        self.clock.fetch_add(ms, Ordering::SeqCst);
    }
}

fn principal(account: [u8; 32], device: [u8; 32]) -> Principal {
    Principal {
        account,
        device,
        generation: 2,
        enrollment: [0; 16],
    }
}

fn sweep(s: &mut Script, store: &mut Store, phase: &str, afters: &[u64], limits: &[u16]) {
    for (queue, p, name) in [
        (QUEUE, principal(ACCOUNT_A, DEVICE_A), "a"),
        (QUEUE_B, principal(ACCOUNT_B, DEVICE_B), "b"),
    ] {
        for &after in afters {
            for &limit in limits {
                let r = store.execute(Input::Fetch(Read {
                    principal: p,
                    queue,
                    after,
                    limit,
                }));
                s.record(
                    &format!("{phase} fetch {name} after={after} limit={limit}"),
                    r,
                );
            }
        }
        let r = store.execute(Input::HighWater {
            principal: p,
            queue,
        });
        s.record(&format!("{phase} high {name}"), r);
    }
}

fn retention(c: &support::Cluster, route: [u8; 32], ms: u64) {
    // A short-lived superuser session: no foreign client may be idle in the database during a block (Strict).
    c.sql("postgres")
        .execute(
            "UPDATE relay.directions SET retention=$2 WHERE route=$1",
            &[&&route[..], &(ms as i64)],
        )
        .unwrap();
}

fn submit(s: &mut Script, store: &mut Store, i: u32, route: [u8; 32], bucket: usize) {
    let deadline = s.now() + 50_000;
    let env = envelope(i, bucket, deadline);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let r = store.execute(Input::Submit(Admission {
        account: if route == ROUTE { ACCOUNT_A } else { ACCOUNT_B },
        device: if route == ROUTE { DEVICE_A } else { DEVICE_B },
        generation: 2,
        enrollment: [0; 16],
        route,
        envelope: &env,
        quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, route),
    }));
    s.record(&format!("submit {i} bucket={bucket}"), r);
}

/// The script. Every output becomes one transcript line.
fn transcript() -> Vec<String> {
    let c = support::Cluster::initialized();
    let clock = Arc::new(AtomicU64::new(100));
    let app = clock.clone();
    let mut owner = c.store("postgres", Arc::new(move || app.load(Ordering::SeqCst)));
    let direction = |route, queue, recipient| Direction {
        route,
        queue,
        sender: recipient,
        recipient,
        retention_ms: DAY,
        context: [5; 32],
        item: [6; 48],
        key_id: [7; 32],
        indices: [0; 2],
        direction: 0x8300,
    };
    let device = |device, account| Device {
        device,
        account,
        generation: 2,
        enrolled_after: 0,
    };
    let (da, db) = (
        direction(ROUTE, QUEUE, ACCOUNT_A),
        direction(ROUTE_B, QUEUE_B, ACCOUNT_B),
    );
    let (va, vb) = (device(DEVICE_A, ACCOUNT_A), device(DEVICE_B, ACCOUNT_B));
    owner.provision_all(&[(&da, &va), (&db, &vb)]).unwrap();
    // C5a: a labelled round period of 0, so each tick is a round, as each tick was in the recorded implementation.
    let mut m = Maintenance::with_config(sigrelay_relay_postgres::custody::Config {
        round_ms: 0,
        ..Default::default()
    });
    m.startup(&mut owner).unwrap();
    let app = clock.clone();
    let mut store = c
        .attached(&m, "postgres", Arc::new(move || app.load(Ordering::SeqCst)))
        .unwrap();
    let mut s = Script {
        lines: Vec::new(),
        clock,
    };
    const PATTERN: [usize; 8] = [0, 4, 3, 1, 2, 4, 0, 3];
    for i in 0..120u32 {
        if i == 60 {
            retention(&c, ROUTE, 3 * DAY);
        }
        if i == 90 {
            retention(&c, ROUTE, DAY);
        }
        s.advance(1000);
        let route = if i % 3 == 2 { ROUTE_B } else { ROUTE };
        submit(&mut s, &mut store, i, route, PATTERN[i as usize % 8]);
    }
    // Replays return the original identity.
    for i in [5u32, 61, 119] {
        let route = if i % 3 == 2 { ROUTE_B } else { ROUTE };
        submit(&mut s, &mut store, i, route, PATTERN[i as usize % 8]);
    }
    // 70 maximum envelopes: a page of 64 is cut by the 1 MiB byte budget.
    for i in 120..190u32 {
        s.advance(500);
        submit(&mut s, &mut store, i, ROUTE, 4);
    }
    let afters = [
        0, 1, 2, 3, 5, 8, 13, 21, 34, 55, 79, 80, 81, 120, 150, 189, 190, 400,
    ];
    let limits = [1, 2, 3, 4, 7, 16, 63, 64];
    sweep(&mut s, &mut store, "p1", &afters, &limits);
    let cursor = store.execute(Input::Cursor {
        principal: principal(ACCOUNT_A, DEVICE_A),
        queue: QUEUE,
        seq: 10,
        ordinal: 10,
    });
    s.record("cursor a 10", cursor);
    sweep(&mut s, &mut store, "p2", &[0, 10, 11], &[1, 64]);
    drop(store);
    m.tick(&mut owner).unwrap();
    let app = s.clock.clone();
    let mut store = c
        .attached(&m, "postgres", Arc::new(move || app.load(Ordering::SeqCst)))
        .unwrap();
    sweep(&mut s, &mut store, "p3", &[0, 34, 120], &[3, 64]);
    // One day later: the 1-day class admitted in the first 45 s has expired; the 3-day class has not.
    drop(store);
    s.clock.store(100 + DAY + 45_500, Ordering::SeqCst);
    m.tick(&mut owner).unwrap();
    let app = s.clock.clone();
    let mut store = c
        .attached(&m, "postgres", Arc::new(move || app.load(Ordering::SeqCst)))
        .unwrap();
    sweep(&mut s, &mut store, "p4", &afters, &[1, 5, 64]);
    for i in 190..200u32 {
        s.advance(1000);
        let route = if i % 2 == 0 { ROUTE } else { ROUTE_B };
        submit(&mut s, &mut store, i, route, PATTERN[i as usize % 8]);
    }
    sweep(
        &mut s,
        &mut store,
        "p5",
        &[0, 100, 189, 190, 195],
        &[1, 2, 64],
    );
    s.lines
}

fn vector_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/vectors")
        .join(format!("wire-{}.txt", support::PROFILE))
}

#[test]
#[ignore = "records the transcript; run once on the pre-C4b implementation"]
fn record_the_pre_c4b_transcript() {
    let mut text = transcript().join("\n");
    text.push('\n');
    std::fs::create_dir_all(vector_path().parent().unwrap()).unwrap();
    std::fs::write(vector_path(), text).unwrap();
}

#[test]
fn wire_output_equals_the_pre_c4b_transcript() {
    let expected = std::fs::read_to_string(vector_path()).unwrap();
    let expected: Vec<&str> = expected.lines().collect();
    let got = transcript();
    assert_eq!(got.len(), expected.len(), "transcript length");
    for (g, e) in got.iter().zip(&expected) {
        assert_eq!(g, e);
    }
}
