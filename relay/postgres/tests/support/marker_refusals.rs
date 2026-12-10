//! MR-SOL-02 and MR-SOL-12: a stored release that does not belong to the two queues it names, or whose times or
//! signed objects do not fit, is refused by FETCH and by startup. The refusal carries no marker and no item.
use super::*;
use sigrelay_relay_postgres::maintenance::OperatorState;
use sigrelay_wire::codec::{Core, Kind};

/// A second relationship of the same two accounts: its own routes, queues, contexts and devices.
const OTHER_QUEUE: [u8; 32] = [33; 32];
const OTHER_MIRROR_QUEUE: [u8; 32] = [34; 32];
const OTHER_MIRROR_CONTEXT: [u8; 32] = [36; 32];
const OTHER_PEER: Principal = Principal {
    account: MIRROR_ACCOUNT,
    device: [38; 32],
    generation: 2,
    enrollment: [0; 16],
};

/// One reciprocal pair between P1's (`recipient` of the forward queue) and P0's accounts.
fn provision_pair(
    store: &mut Store,
    routes: [[u8; 32]; 2],
    queues: [[u8; 32]; 2],
    contexts: [[u8; 32]; 2],
    devices: [[u8; 32]; 2],
) {
    let accounts = [P_ACCOUNT, MIRROR_ACCOUNT];
    let direction = |i: usize| Direction {
        route: routes[i],
        queue: queues[i],
        sender: accounts[1 - i],
        recipient: accounts[i],
        retention_ms: 86_400_000,
        context: contexts[i],
        item: [6; 48],
        key_id: KEY_ID,
        indices: [0; 2],
        direction: [0x8300, 0x8301][i],
    };
    let device = |i: usize| Device {
        device: devices[i],
        account: accounts[i],
        generation: 2,
        enrolled_after: 0,
    };
    store
        .provision_pair((&direction(0), &device(0)), (&direction(1), &device(1)))
        .unwrap();
}

/// Both relationships, with heads at 2 and no release yet.
fn two_relationships() -> F {
    let f = F::with_setup(
        Arc::new(support::Cluster::initialized()),
        0,
        Maintenance::default(),
        |store, _, _| {
            provision(store);
            provision_pair(
                store,
                [[31; 32], [32; 32]],
                [OTHER_QUEUE, OTHER_MIRROR_QUEUE],
                [[35; 32], OTHER_MIRROR_CONTEXT],
                [[37; 32], OTHER_PEER.device],
            );
        },
    );
    f.update("UPDATE relay.directions SET seq=2");
    f
}

/// A row as written by the fixture, whether or not it is valid.
#[derive(Clone)]
struct Row {
    queues: [[u8; 32]; 2],
    seqs: [i64; 2],
    markers: [Vec<u8>; 2],
    item: Vec<u8>,
    released_at: i64,
}

impl Row {
    fn new(signed: &Signed, seqs: [i64; 2], released_at: u64) -> Self {
        Self {
            queues: [QUEUE, MIRROR_QUEUE],
            seqs,
            markers: signed.markers.clone(),
            item: signed.item.clone(),
            released_at: released_at as i64,
        }
    }
    fn insert(&self, sql: &mut postgres::Client) {
        let n = sql
            .execute(
                "INSERT INTO relay.bootstrap_releases VALUES($1,$2,$3,$4,$5,$6,$7,$8,NULL)",
                &[
                    &&self.queues[0][..],
                    &self.seqs[0],
                    &self.markers[0],
                    &&self.queues[1][..],
                    &self.seqs[1],
                    &self.markers[1],
                    &self.item,
                    &self.released_at,
                ],
            )
            .unwrap();
        assert_eq!(n, 1);
    }
    /// Change the signed core, then give both markers its new digest and the item its new final digest. Only the
    /// signature, which the relay does not check, no longer fits.
    fn reissue(&mut self, change: impl FnOnce(&mut [u8])) {
        change(&mut self.item[16..1_524]);
        let core = Core::decode(Kind::ReleaseItemCore, &self.item[16..1_524], boundary()).unwrap();
        let mut framed = [0; 1_536];
        assert_eq!(core.encode_digest_into(&mut framed).unwrap(), framed.len());
        let digest = storage::final_digest(&framed);
        for marker in &mut self.markers {
            marker[68..116].copy_from_slice(&digest);
        }
        self.item = suite::sealed(std::mem::take(&mut self.item));
    }
}

/// Only these rows.
fn write(f: &F, rows: &[&Row]) {
    let mut sql = f.cluster.sql(&f.db);
    sql.batch_execute("DELETE FROM relay.bootstrap_releases")
        .unwrap();
    for row in rows {
        row.insert(&mut sql);
    }
}

/// FETCH on `queue` by its entitled device, through the store.
fn read(f: &F, principal: Principal, queue: [u8; 32]) -> Result<Vec<Vec<u8>>, Error> {
    read_with(&mut f.store(), principal, queue)
}

fn read_with(
    store: &mut Store,
    principal: Principal,
    queue: [u8; 32],
) -> Result<Vec<Vec<u8>>, Error> {
    store.execute(Input::Fetch(Read {
        principal,
        queue,
        after: 0,
        limit: 64,
    }))
}

/// The entitled device of P1's forward queue.
fn receiver() -> Principal {
    Principal {
        account: P_ACCOUNT,
        device: P_DEVICE,
        generation: 2,
        enrollment: [0; 16],
    }
}

/// P1's FETCH is refused with nothing disclosed. The store itself must refuse first: the port also decodes the page, and
/// that decoding can refuse a page that the store should never have built. Then the port's whole answer is TRY_LATER
/// with no entry.
fn expect_refused(f: &F, store: &mut Store, what: &str) {
    assert!(
        read_with(store, receiver(), QUEUE).err() == Some(Error::Disconnected),
        "the store served {what}"
    );
    let raw = suite::exchange(&mut f.port(), &suite::fetch(Operation::Fetch, QUEUE, 0, 64));
    assert!(
        raw.len() == 92 && raw[88..92] == [0x92, 0x03, 0, 0],
        "the port answered with {what}"
    );
}

/// P1's FETCH returns exactly these releases, with their companions.
fn serves(f: &F, rows: &[&Row]) -> bool {
    let raw = suite::exchange(&mut f.port(), &suite::fetch(Operation::Fetch, QUEUE, 0, 64));
    if raw[88..90] != [0x92, 0] {
        return false;
    }
    let page = reader::page(&raw, Operation::Fetch);
    usize::from(page.count()) == rows.len()
        && page.positions().zip(rows).all(|(pos, row)| {
            pos.is_ok_and(|p| {
                p.object == row.markers[0].as_slice() && p.companion == Some(row.item.as_slice())
            })
        })
}

/// A new maintenance process's startup at relay time `now`. A refusal keeps serving closed and names the inventory.
fn starts(cluster: &support::Cluster, now: u64) -> bool {
    let mut m = Maintenance::default();
    let mut owner = cluster.store("postgres", Arc::new(move || now));
    let started = m.startup(&mut owner).is_ok();
    assert_eq!(m.gate().is_open(), started);
    let refused = (!started).then_some(OperatorState::Inventory);
    assert!(m.operator_state() == refused, "refused for another reason");
    started
}

#[test]
fn a_release_crossed_between_two_relationships_of_the_same_accounts_is_refused() {
    // The forward half belongs to one relationship and the reverse half to the other. Accounts, direction tags,
    // contexts, positions and digests all fit, so only the provisioned pairing of the two queues can refuse it.
    let f = two_relationships();
    let own = Row::new(&Signed::new(), [1, 1], RELEASED_AT);
    let mut crossed = own.clone();
    crossed.queues[1] = OTHER_MIRROR_QUEUE;
    crossed.markers[1][24..56].copy_from_slice(&OTHER_MIRROR_CONTEXT);
    write(&f, &[&crossed]);
    expect_refused(&f, &mut f.store(), "a crossed release");
    // The other relationship's device has no entitlement to this release.
    assert_eq!(
        read(&f, OTHER_PEER, OTHER_MIRROR_QUEUE).err(),
        Some(Error::Disconnected)
    );
    // Queues that the row does not name still answer, with no entry.
    assert_eq!(read(&f, reader::peer(), MIRROR_QUEUE).unwrap().len(), 1);
    let cluster = Arc::clone(&f.cluster);
    assert!(!starts(&cluster, 100));
    // Control: the same release on its own two queues is served and starts.
    let f = two_relationships();
    write(&f, &[&own]);
    assert!(serves(&f, &[&own]));
    let mirror = read(&f, reader::peer(), MIRROR_QUEUE).unwrap();
    assert!(mirror[2] == own.markers[1] && mirror[3] == own.item);
    let cluster = Arc::clone(&f.cluster);
    assert!(starts(&cluster, 100));
}

type Change = (&'static str, fn(&mut Row));

/// Each change breaks one binding and leaves every other one intact.
const CHANGES: [Change; 12] = [
    ("the markers' profile", |r| {
        for m in &mut r.markers {
            m[17] ^= 1;
        }
    }),
    ("the forward marker's context", |r| r.markers[0][24] ^= 1),
    ("the reverse marker's position", |r| r.markers[1][63] ^= 2),
    ("the markers' kind", |r| {
        for m in &mut r.markers {
            m[64..66].copy_from_slice(&0x9011u16.to_be_bytes());
        }
    }),
    ("the markers' publishing side", |r| {
        for m in &mut r.markers {
            m[66..68].copy_from_slice(&0x8200u16.to_be_bytes());
        }
    }),
    ("the reverse marker's item digest", |r| {
        r.markers[1][68] ^= 1
    }),
    ("the markers' event", |r| {
        for m in &mut r.markers {
            m[123] = 1;
        }
    }),
    ("the stored publication time", |r| r.released_at += 1),
    ("the companion's final digest", |r| r.item[4_948] ^= 1),
    ("the companion's core", |r| {
        r.item[600] ^= 1;
        r.item = suite::sealed(std::mem::take(&mut r.item));
    }),
    ("the companion's context", |r| {
        r.reissue(|core| core[8..40].copy_from_slice(&MIRROR_CONTEXT));
    }),
    // MR-SOL-12: the signed not-before lies after the publication.
    ("the companion's not-before", |r| {
        r.reissue(|core| core[60..68].copy_from_slice(&(RELEASED_AT + 1).to_be_bytes()));
    }),
];

/// Later than every publication time below, so that no case is refused as unpublished.
const LATER: u64 = 200;

#[test]
fn fetch_refuses_every_changed_release_binding() {
    let f = two_relationships();
    f.clock(LATER);
    let mut store = f.store();
    let own = Row::new(&Signed::new(), [1, 1], RELEASED_AT);
    for (what, change) in CHANGES {
        let mut row = own.clone();
        change(&mut row);
        write(&f, &[&row]);
        expect_refused(&f, &mut store, &format!("{what} changed"));
    }
    write(&f, &[&own]);
    assert!(serves(&f, &[&own]), "control: the unchanged row");
    // The same for the queue rows it names.
    for (what, change, undo) in [
        (
            "a reverse head below the marker",
            "UPDATE relay.directions SET seq=0 WHERE queue=$1",
            "UPDATE relay.directions SET seq=2 WHERE queue=$1",
        ),
        (
            "no pairing on the reverse queue",
            "UPDATE relay.directions SET mirror_queue=NULL WHERE queue=$1",
            "UPDATE relay.directions SET mirror_queue=decode(repeat('04',32),'hex') WHERE queue=$1",
        ),
        (
            "another direction tag on the reverse queue",
            "UPDATE relay.directions SET direction=33536 WHERE queue=$1",
            "UPDATE relay.directions SET direction=33537 WHERE queue=$1",
        ),
    ] {
        let run = |statement: &str| {
            let mut sql = f.cluster.sql(&f.db);
            assert_eq!(sql.execute(statement, &[&&MIRROR_QUEUE[..]]).unwrap(), 1);
        };
        run(change);
        expect_refused(&f, &mut store, what);
        run(undo);
        assert!(serves(&f, &[&own]), "control after {what}");
    }
}

#[test]
fn startup_refuses_every_changed_release_binding() {
    let f = two_relationships();
    let own = Row::new(&Signed::new(), [1, 1], RELEASED_AT);
    for (what, change) in CHANGES {
        let mut row = own.clone();
        change(&mut row);
        write(&f, &[&row]);
        assert!(!starts(&f.cluster, LATER), "started with {what} changed");
    }
    write(&f, &[&own]);
    assert!(starts(&f.cluster, LATER), "control: the unchanged row");
}

#[test]
fn two_releases_of_one_publisher_are_refused() {
    let f = two_relationships();
    let first = Row::new(
        &Signed::other_side([1, 1], RELEASED_AT),
        [1, 1],
        RELEASED_AT,
    );
    let again = Row::new(
        &Signed::other_side([2, 2], RELEASED_AT),
        [2, 2],
        RELEASED_AT,
    );
    write(&f, &[&first, &again]);
    expect_refused(&f, &mut f.store(), "a repeated publisher");
    assert!(!starts(&f.cluster, 100));
    // Control: the second one by the other publisher.
    let f = two_relationships();
    let own = Row::new(&Signed::new(), [1, 1], RELEASED_AT);
    write(&f, &[&own, &again]);
    assert!(serves(&f, &[&own, &again]));
    assert!(starts(&f.cluster, 100));
}

#[test]
fn a_third_release_behind_two_valid_ones_is_refused() {
    // The first two rows are a valid page by themselves. A read that stops after two rows would serve them and never see
    // the third, so neither the row count nor the publishers could refuse it.
    let f = two_relationships();
    f.update("UPDATE relay.directions SET seq=3");
    let own = Row::new(&Signed::new(), [1, 1], RELEASED_AT);
    let other = Row::new(
        &Signed::other_side([2, 2], RELEASED_AT),
        [2, 2],
        RELEASED_AT,
    );
    let third = Row::new(
        &Signed::other_side([3, 3], RELEASED_AT),
        [3, 3],
        RELEASED_AT,
    );
    write(&f, &[&own, &other]);
    assert!(serves(&f, &[&own, &other]), "control: the first two");
    write(&f, &[&own, &other, &third]);
    expect_refused(&f, &mut f.store(), "a third release");
    assert_eq!(
        read(&f, reader::peer(), MIRROR_QUEUE).err(),
        Some(Error::Disconnected),
        "the reverse queue"
    );
    assert!(!starts(&f.cluster, 100));
}

/// P1's FETCH page holds exactly these positions.
fn expect_positions(f: &F, expected: &[(u64, Kind)]) {
    let raw = suite::exchange(&mut f.port(), &suite::fetch(Operation::Fetch, QUEUE, 0, 64));
    let page = reader::page(&raw, Operation::Fetch);
    let found: Vec<_> = page
        .positions()
        .map(|p| p.unwrap())
        .map(|p| (p.seq, p.kind))
        .collect();
    assert!(found == expected, "the positions of the page");
}

#[test]
fn a_release_at_the_position_of_a_message_is_refused() {
    // A message is at position 2. Either one alone there is valid. A page with only one of the two would look complete,
    // and its sequences would still increase, so only the store can refuse it.
    let (f, signed) = prepared(None);
    let envelope = signed.envelope(1, "at position 2", 0x8700);
    let admitted = reader::submit_from_peer(&mut f.store(), &envelope, reader::peer());
    assert_eq!(admitted, 2);
    f.update("UPDATE relay.directions SET seq=3");
    let own = Row::new(&signed, [1, 1], RELEASED_AT);
    let at = |seq: u64| {
        let other = Signed::other_side([seq, 2], RELEASED_AT);
        Row::new(&other, [seq as i64, 2], RELEASED_AT)
    };
    let (apart, shared) = (at(3), at(2));
    let expected = [
        (1, Kind::ReleaseMarker),
        (2, Kind::MessageEnvelope),
        (3, Kind::ReleaseMarker),
    ];
    write(&f, &[&own, &apart]);
    expect_positions(&f, &expected);
    write(&f, &[&own, &shared]);
    expect_refused(
        &f,
        &mut f.store(),
        "a position shared by a message and a release",
    );
    // The same row is valid on the reverse queue, which has no message.
    let mirror = read(&f, reader::peer(), MIRROR_QUEUE).unwrap();
    assert!(mirror[2] == own.markers[1] && mirror[5] == shared.markers[1]);
    write(&f, &[&own, &apart]);
    expect_positions(&f, &expected);
}

#[test]
fn startup_finds_a_repeated_publisher_across_its_batch_boundary() {
    // 31 other relationships sort before this one, so its two rows are the 32nd and the 33rd: the last of the first
    // batch and the first of the next.
    let id = |kind: u8, i: u8| {
        let mut v = [kind; 32];
        v[31] = i;
        v
    };
    let first = Row::new(
        &Signed::other_side([1, 1], RELEASED_AT),
        [1, 1],
        RELEASED_AT,
    );
    let again = Row::new(
        &Signed::other_side([2, 2], RELEASED_AT),
        [2, 2],
        RELEASED_AT,
    );
    let fillers: Vec<Row> = (1..=31u8)
        .map(|i| {
            let mut row = first.clone();
            row.queues = [id(2, i), id(60, i)];
            row.markers[0][24..56].copy_from_slice(&id(61, i));
            row.markers[1][24..56].copy_from_slice(&id(62, i));
            row.reissue(|core| core[8..40].copy_from_slice(&id(62, i)));
            row
        })
        .collect();
    let f = F::with_setup(
        Arc::new(support::Cluster::initialized()),
        0,
        Maintenance::default(),
        |store, _, _| {
            provision(store);
            for i in 1..=31 {
                provision_pair(
                    store,
                    [id(63, i), id(64, i)],
                    [id(2, i), id(60, i)],
                    [id(61, i), id(62, i)],
                    [id(65, i), id(66, i)],
                );
            }
        },
    );
    f.update("UPDATE relay.directions SET seq=2");
    let mut rows: Vec<&Row> = fillers.iter().collect();
    rows.push(&first);
    write(&f, &rows);
    assert!(starts(&f.cluster, 100), "control: 32 valid rows");
    rows.push(&again);
    write(&f, &rows);
    assert!(!starts(&f.cluster, 100));
}

#[test]
fn a_release_published_in_the_future_is_refused_until_its_time() {
    // MR-SOL-12: everything in the row says 101, and relay time is 100.
    let at = RELEASED_AT + 1;
    let future = Row::new(&Signed::other_side([1, 1], at), [1, 1], at);
    let f = two_relationships();
    write(&f, &[&future]);
    expect_refused(&f, &mut f.store(), "a future release");
    assert_eq!(
        read(&f, reader::peer(), MIRROR_QUEUE).err(),
        Some(Error::Disconnected)
    );
    // Control: at its own millisecond it is served. The same boundary holds at startup.
    f.clock(at);
    assert!(serves(&f, &[&future]));
    assert!(!starts(&f.cluster, RELEASED_AT));
    assert!(starts(&f.cluster, at));
}
