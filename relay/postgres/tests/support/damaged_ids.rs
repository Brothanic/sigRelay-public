//! MD4: a stored enrollment or grant ID of the wrong length. No column constraint prevents one, so the readers must
//! refuse it. The damaged values keep the original bytes as a prefix where they can, so a reader that cuts or pads
//! to 16 bytes is caught. Device and grant are freshly enrolled: their IDs are random, never the zero fixture ID.
use super::*;
use crate::control_regressions::assert_admitted;
use sigrelay_relay_conformance::multi_device::{fixture, Currency};
use sigrelay_relay_edge::http::{Events, Wake};
use std::time::Duration;

const REJECTED: [u8; 4] = [0x92, 0x04, 0, 0];
/// Another device of the sender's account.
const SIBLING: [u8; 32] = [92; 32];

/// Replaces the device's fixed fixture IDs by random ones.
fn enroll_again(f: &F) {
    let mut control = f.control();
    control.device_removed(P_DEVICE).unwrap();
    let device = Device {
        device: P_DEVICE,
        account: P_ACCOUNT,
        generation: 2,
        enrolled_after: 0,
    };
    control.enroll(QUEUE, &device).unwrap();
}

/// A freshly enrolled device with one admitted message.
fn enrolled() -> (F, Port) {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    enroll_again(&f);
    let mut port = f.port();
    assert_admitted(&suite::submit(&mut port, 1), 1, 1);
    (f, port)
}

fn store_id(f: &F, table: &str, column: &str, value: &[u8]) {
    let sql = format!("UPDATE relay.{table} SET {column}=$2 WHERE device=$1");
    let changed = f
        .cluster
        .sql(&f.db)
        .execute(&sql, &[&&P_DEVICE[..], &value])
        .unwrap();
    assert_eq!(changed, 1);
}

fn grant_id(f: &F) -> AuthorityId {
    f.cluster
        .sql(&f.db)
        .query_one(
            "SELECT grant_id FROM relay.entitlements WHERE device=$1 AND queue=$2",
            &[&&P_DEVICE[..], &&QUEUE[..]],
        )
        .unwrap()
        .get::<_, &[u8]>(0)
        .try_into()
        .unwrap()
}

/// Empty, one byte short, one byte long, twice as long.
fn wrong_lengths(id: &AuthorityId) -> [Vec<u8>; 4] {
    [
        Vec::new(),
        id[..15].to_vec(),
        [&id[..], &[0]].concat(),
        [&id[..], &id[..]].concat(),
    ]
}

/// The rows of every mutable table, and the number of messages in custody.
fn state(f: &F) -> (Vec<Option<String>>, i64) {
    let mut sql = f.cluster.sql(&f.db);
    let tables = sigrelay_relay_postgres::REWRITE
        .iter()
        .map(|t| {
            let query = format!("SELECT string_agg(x::text,'' ORDER BY x::text) FROM relay.{t} x");
            sql.query_one(&query, &[]).unwrap().get(0)
        })
        .collect();
    (tables, support::custody_count(&mut sql))
}

/// The version of the device's entitlement row, which every committed write to the row changes.
fn entitlement_version(f: &F) -> String {
    f.cluster
        .sql(&f.db)
        .query_one(
            "SELECT xmin::text FROM relay.entitlements WHERE device=$1 AND queue=$2",
            &[&&P_DEVICE[..], &&QUEUE[..]],
        )
        .unwrap()
        .get(0)
}

fn refused_push(port: &mut Port) -> Vec<u8> {
    let bytes = suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let stream = port
        .subscribe(Request::decode(MESSAGES, &bytes).unwrap())
        .unwrap();
    let refused = port.next_page(stream).unwrap().unwrap();
    refused.as_bytes()[88..].to_vec()
}

/// Fails without `v.enrollment=$5` in `AUTHORIZE` (relay/postgres/src/sql/registry.rs) or in submit-direction.sql,
/// and without the exact length in `authority_id` (relay/postgres/src/lib.rs), which `bind_enrollment` reads through.
#[test]
fn an_enrollment_of_the_wrong_length_is_refused_everywhere_and_changes_nothing() {
    let (f, mut port) = enrolled();
    let principal = port.principal;
    let fetch = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let high = suite::request(Operation::HighWater, &[&suite::reference(0x9601, QUEUE)]);
    for damaged in wrong_lengths(&principal.enrollment) {
        let mut subscriber = f.port();
        store_id(&f, "devices", "enrollment", &damaged);
        let before = state(&f);
        // A replay of the admitted message, then a new one.
        for send in [1, 2] {
            assert_eq!(suite::submit(&mut port, send)[88..], REJECTED);
        }
        assert_eq!(suite::exchange(&mut port, &fetch)[88..], REJECTED);
        assert_eq!(suite::exchange(&mut port, &high)[88..], REJECTED);
        assert_eq!(suite::cursor(&mut port, 1, 1)[88..], REJECTED);
        assert_eq!(refused_push(&mut subscriber), REJECTED);
        let bound = port.store.bind_enrollment(principal);
        assert!(matches!(bound, Err(Error::Rejected)));
        assert!(state(&f) == before, "a refusal changed state");

        // Control: the original ID, on the same session.
        store_id(&f, "devices", "enrollment", &principal.enrollment);
        assert!(port.store.bind_enrollment(principal) == Ok(principal));
        assert_admitted(&suite::submit(&mut port, 1), 1, 1);
        let page = suite::exchange(&mut port, &fetch);
        assert_eq!(suite::entries(&page).len(), 3);
        assert_eq!(suite::high_water(&mut port), [2, 1, 0, 0, 1]);
    }
    assert_admitted(&suite::submit(&mut port, 2), 2, 2);
    assert_eq!(suite::cursor(&mut port, 1, 1)[88..90], [0x92, 0]);
}

/// Fails without `octet_length(e.grant_id)=16` in submit-direction.sql (a replay, a new send) or in `AUTHORIZE`
/// (relay/postgres/src/sql/registry.rs: HIGH_WATER, CURSOR). The page reads have a second guard, the exact length in
/// `authority_id` (relay/postgres/src/lib.rs) with the comparison to the pinned grant, so their assertions here fail
/// only without both.
#[test]
fn a_grant_id_of_the_wrong_length_is_refused_everywhere_and_changes_nothing() {
    let (f, mut port) = enrolled();
    let grant = grant_id(&f);
    let read = Read {
        principal: port.principal,
        queue: QUEUE,
        after: 0,
        limit: 1,
    };
    let fetch = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let high = suite::request(Operation::HighWater, &[&suite::reference(0x9601, QUEUE)]);
    for damaged in wrong_lengths(&grant) {
        let mut subscriber = f.port();
        store_id(&f, "entitlements", "grant_id", &damaged);
        let version = entitlement_version(&f);
        let before = state(&f);
        // A replay of the admitted message, then a new one.
        for send in [1, 2] {
            assert_eq!(suite::submit(&mut port, send)[88..], REJECTED);
        }
        assert_eq!(suite::exchange(&mut port, &high)[88..], REJECTED);
        // The cursor is still at 0, so this would advance it.
        assert_eq!(suite::cursor(&mut port, 1, 1)[88..], REJECTED);
        assert_eq!(suite::exchange(&mut port, &fetch)[88..], REJECTED);
        assert_eq!(refused_push(&mut subscriber), REJECTED);
        // A page prepared under the intact grant is not published either.
        let published = port.store.check_page_authority(read, Some(grant), None);
        assert_eq!(published, Err(Error::Rejected));
        let mut selected = None;
        let selection = port.store.read_page(read, &mut selected);
        assert!(selection == Err(Error::Rejected));
        assert!(selected.is_none(), "a refused read pinned a grant");
        assert!(state(&f) == before, "a refusal changed state");
        // A write of the same values leaves the state equal, but not the version.
        assert!(entitlement_version(&f) == version, "the row was written");

        // Control: the original ID, on the same session.
        store_id(&f, "entitlements", "grant_id", &grant);
        let page = suite::exchange(&mut port, &fetch);
        assert_eq!(suite::entries(&page).len(), 3);
        let published = port.store.check_page_authority(read, Some(grant), None);
        assert_eq!(published, Ok(()));
        assert_admitted(&suite::submit(&mut port, 1), 1, 1);
        assert_eq!(suite::high_water(&mut port), [2, 1, 0, 0, 1]);
    }
    assert_admitted(&suite::submit(&mut port, 2), 2, 2);
    assert_eq!(suite::cursor(&mut port, 1, 1)[88..90], [0x92, 0]);
    assert_eq!(suite::high_water(&mut port), [3, 2, 1, 1, 1]);
}

/// One SUBMIT of message `id` on the reverse route of `marker_pages::provision`.
fn send_on_pair(port: &mut Port, id: u8) -> Vec<u8> {
    let currency = Currency {
        context: MIRROR_CONTEXT,
        direction: 0x8301,
        item: [14; 48],
        key_id: [15; 32],
        indices: [0; 2],
    };
    let header = fixture::header(&currency, 2, id);
    let request = fixture::submit_request(FOREIGN_ROUTE, &header).unwrap();
    suite::exchange(port, &request)
}

fn woken(wake: &mut impl Events) -> bool {
    wake.wait(Duration::from_millis(150)).unwrap() == Wake::Event
}

/// The sender's grant is on the queue it reads (QUEUE), and its messages go to the other queue of the pair
/// (MIRROR_QUEUE). Fails without `octet_length(e.grant_id)=16` for the `e.queue=d.mirror_queue` case of
/// submit-direction.sql. Red control: make that condition apply only to the self case
/// (`d.mirror_queue IS NULL AND ...`). The self-route test above still passes then, and this one fails.
#[test]
fn a_sender_grant_of_the_wrong_length_on_a_two_way_pair_is_refused_and_changes_nothing() {
    let f = F::with_setup(
        Arc::new(support::Cluster::initialized()),
        0,
        Maintenance::default(),
        |store, _, _| crate::marker_pages::provision(store),
    );
    enroll_again(&f);
    let sibling = Device {
        device: SIBLING,
        account: P_ACCOUNT,
        generation: 2,
        enrolled_after: 0,
    };
    f.control().enroll(QUEUE, &sibling).unwrap();
    let grant = grant_id(&f);
    let mut receiver = f.store();
    let mut wake = receiver.events().unwrap();
    let principal = receiver
        .bind_enrollment(signed_bootstrap::reader::peer())
        .unwrap();
    let read = Read {
        principal,
        queue: MIRROR_QUEUE,
        after: 0,
        limit: 64,
    };
    assert_eq!(receiver.execute(Input::Fetch(read)).unwrap().len(), 1);
    let mut port = f.port();
    let mut intact = f.port_for(SIBLING);
    let first = send_on_pair(&mut port, 1);
    assert_admitted(&first, 1, 1);
    assert!(woken(&mut wake));
    assert!(send_on_pair(&mut port, 1) == first);
    for (fresh, damaged) in (2u8..).zip(wrong_lengths(&grant)) {
        store_id(&f, "entitlements", "grant_id", &damaged);
        let version = entitlement_version(&f);
        let before = state(&f);
        // A replay of the admitted message, then a new one.
        for id in [1, fresh] {
            assert_eq!(send_on_pair(&mut port, id)[88..], REJECTED);
        }
        assert!(state(&f) == before, "a refusal changed state");
        // A write of the same values leaves the state equal, but not the version.
        assert!(entitlement_version(&f) == version, "the row was written");
        assert!(!woken(&mut wake), "a refusal woke the receiver");
        // Control: the route itself still works for a device whose grant is intact.
        assert!(send_on_pair(&mut intact, 1) == first);

        // Control: the original ID, on the same session. The refused new message is admitted now.
        store_id(&f, "entitlements", "grant_id", &grant);
        assert!(send_on_pair(&mut port, 1) == first);
        let next = u64::from(fresh);
        assert_admitted(&send_on_pair(&mut port, fresh), next, next);
        assert!(woken(&mut wake));
    }
    let page = receiver.execute(Input::Fetch(read)).unwrap();
    // The page header, then an entry and an envelope for each of five messages.
    assert_eq!(page.len(), 11);
}
