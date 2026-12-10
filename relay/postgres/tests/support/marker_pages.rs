use super::*;
use signed_bootstrap::{reader, Signed, CONTEXT, END, KEY_ID, RELEASED_AT};

/// Only this isolated test's administrative session puts I7 bytes in a fresh store.
/// The first startup checks and rebuilds those bytes before admitting any reader.
pub(super) fn prepared(retain_through: Option<u64>) -> (F, Signed) {
    prepared_with(Maintenance::default(), retain_through)
}

/// The reciprocal pair of this file's fixtures, with one entitled device on each queue.
pub(super) fn provision(store: &mut Store) {
    let forward = Direction {
        route: ROUTE,
        queue: QUEUE,
        sender: MIRROR_ACCOUNT,
        recipient: P_ACCOUNT,
        retention_ms: 86_400_000,
        context: CONTEXT,
        item: [6; 48],
        key_id: KEY_ID,
        indices: [0; 2],
        direction: 0x8300,
    };
    let reverse = Direction {
        route: FOREIGN_ROUTE,
        queue: MIRROR_QUEUE,
        sender: P_ACCOUNT,
        recipient: MIRROR_ACCOUNT,
        retention_ms: 86_400_000,
        context: MIRROR_CONTEXT,
        item: [14; 48],
        key_id: [15; 32],
        indices: [0; 2],
        direction: 0x8301,
    };
    let receiver = Device {
        device: P_DEVICE,
        account: P_ACCOUNT,
        generation: 2,
        enrolled_after: 0,
    };
    let peer = Device {
        device: MIRROR_DEVICE,
        account: MIRROR_ACCOUNT,
        generation: 2,
        enrolled_after: 0,
    };
    store
        .provision_pair((&forward, &receiver), (&reverse, &peer))
        .unwrap();
}

fn prepared_with(maintenance: Maintenance, retain_through: Option<u64>) -> (F, Signed) {
    let signed = Signed::new();
    let setup = |store: &mut Store, c: &support::Cluster, db: &str| {
        provision(store);
        let mut sql = c.sql(db);
        let mut tx = sql.transaction().unwrap();
        tx.query_one("SELECT pg_advisory_xact_lock(684614)", &[])
            .unwrap();
        // P1's published receive key applies to P0 -> P1. Its A.4 in P1 -> P0
        // advances only that sequence. At startup P0 has no receive release.
        assert_eq!(tx.execute(
            "UPDATE relay.directions SET seq=1,item=$2,key_id=$3 WHERE queue=$1 AND seq=0 AND ordinal=0",
            &[&&QUEUE[..], &&signed.digest[..], &&KEY_ID[..]],
        ).unwrap(), 1);
        assert_eq!(
            tx.execute(
                "UPDATE relay.directions SET seq=1,item=''::bytea,key_id=''::bytea
             WHERE queue=$1 AND seq=0 AND ordinal=0",
                &[&&MIRROR_QUEUE[..]],
            )
            .unwrap(),
            1
        );
        insert_pair(&mut tx, &signed, [1, 1], retain_through);
        tx.commit().unwrap();
    };
    let cluster = Arc::new(support::Cluster::initialized());
    let f = F::with_setup(cluster, 0, maintenance, setup);
    (f, signed)
}

/// This isolated fixture can insert a row only for the two heads actually
/// bound by provision_pair. The caller holds the admission lock in this transaction.
pub(super) fn insert_pair(
    tx: &mut postgres::Transaction<'_>,
    signed: &Signed,
    positions: [i64; 2],
    retain_through: Option<u64>,
) {
    let end = retain_through.map(|v| i64::try_from(v).unwrap());
    let n = tx.execute(
        "INSERT INTO relay.bootstrap_releases(queue0,seq0,marker0,queue1,seq1,marker1,item,released_at,retain_through)
         SELECT a.queue,a.seq,$3,b.queue,b.seq,$6,$7,$8,$9
         FROM relay.directions a JOIN relay.directions b ON a.mirror_queue=b.queue AND b.mirror_queue=a.queue
         WHERE a.queue=$1 AND a.seq=$2 AND b.queue=$4 AND b.seq=$5",
        &[
            &&QUEUE[..], &positions[0], &signed.markers[0],
            &&MIRROR_QUEUE[..], &positions[1], &signed.markers[1],
            &signed.item, &(RELEASED_AT as i64), &end,
        ],
    ).unwrap();
    assert_eq!(n, 1);
}

#[path = "marker_bounds.rs"]
mod bounds;
#[path = "marker_refusals.rs"]
mod refusals;

pub(super) fn mirror_at(store: &mut Store, now: u64) -> Vec<Vec<u8>> {
    store.set_test_clock(Arc::new(move || now));
    store
        .execute(Input::Fetch(Read {
            principal: reader::peer(),
            queue: MIRROR_QUEUE,
            after: 0,
            limit: 1,
        }))
        .unwrap()
}

#[test]
fn signed_bootstrap_postgres_survives_rebuild_and_expires_as_one_record() {
    let (f, signed) = prepared(Some(END));
    let sibling = Device {
        device: [92; 32],
        account: P_ACCOUNT,
        generation: 2,
        enrolled_after: 1,
    };
    f.control().enroll(QUEUE, &sibling).unwrap();
    let mut late = f.port_for(sibling.device);
    assert_eq!(suite::high_water(&mut late), [2, 0, 1, 0, 0]);
    let fetch = suite::fetch(Operation::Fetch, QUEUE, 0, 64);
    let before = suite::exchange(&mut late, &fetch);
    assert_eq!(reader::page(&before, Operation::Fetch).count(), 0);
    let subscribe = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
    let stream = late
        .subscribe(Request::decode(MESSAGES, &subscribe).unwrap())
        .unwrap();
    assert!(late.next_page(stream).unwrap().is_none());
    reader::serve(
        || f.port(),
        &signed,
        |envelope| reader::append_from_peer(&mut f.store(), &signed, envelope, reader::peer()),
    );
    let push = late.next_page(stream).unwrap().unwrap();
    let page = reader::page(push.as_bytes(), Operation::Subscribe);
    assert_eq!(
        (page.count(), page.first_seq(), page.last_seq()),
        (1, Some(2), Some(2))
    );
    let mut rewind = f.port_for(sibling.device);
    let raw = suite::exchange(&mut rewind, &fetch);
    let page = reader::page(&raw, Operation::Fetch);
    assert_eq!((page.count(), page.first_seq()), (1, Some(2)));
    assert_eq!(suite::high_water(&mut rewind), [3, 1, 1, 0, 1]);
    f.control().device_removed(sibling.device).unwrap();
    let refusal = late.next_page(stream).unwrap().unwrap();
    assert_eq!(&refusal.as_bytes()[88..92], &[0x92, 0x04, 0, 0]);
    assert!(matches!(late.next_page(stream), Err(Error::StreamEnded)));
    drop((late, rewind));
    let mut store = f.store();
    let at = mirror_at(&mut store, END);
    assert_eq!(at[2], signed.markers[1]);
    assert_eq!(at[3], signed.item);
    assert!(matches!(
        store.execute(Input::Fetch(Read {
            principal: Principal {
                generation: 1,
                ..reader::peer()
            },
            queue: MIRROR_QUEUE,
            after: 0,
            limit: 1,
        })),
        Err(Error::Rejected)
    ));
    assert_eq!(
        mirror_at(&mut store, END + 1).len(),
        1,
        "logical expiry before sweep"
    );
    drop(store);
    let cluster = Arc::clone(&f.cluster);
    drop(f);
    let mut maint = Maintenance::default();
    let mut admin = cluster.store("postgres", Arc::new(|| END + 1));
    maint.startup(&mut admin).unwrap();
    let mut sql = cluster.sql("postgres");
    let remaining: i64 = sql.query_one(
        "SELECT (SELECT count(*) FROM relay.bootstrap_releases)+(SELECT count(*) FROM relay_maint.h_bootstrap_releases)",
        &[],
    ).unwrap().get(0);
    assert_eq!(remaining, 0);
    let cursor = sql
        .query_one(
            "SELECT cursor_seq,cursor_ordinal FROM relay.entitlements WHERE device=$1 AND queue=$2",
            &[&&P_DEVICE[..], &&QUEUE[..]],
        )
        .unwrap();
    assert_eq!((cursor.get::<_, i64>(0), cursor.get::<_, i64>(1)), (2, 1));
    for (queue, head, ordinal) in [(QUEUE, 2i64, 1i64), (MIRROR_QUEUE, 1, 0)] {
        let row = sql
            .query_one(
                "SELECT seq,ordinal FROM relay.directions WHERE queue=$1",
                &[&&queue[..]],
            )
            .unwrap();
        assert_eq!(
            (row.get::<_, i64>(0), row.get::<_, i64>(1)),
            (head, ordinal)
        );
    }
}
