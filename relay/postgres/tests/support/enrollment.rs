use super::*;
use crate::control_regressions::assert_admitted;

#[test]
fn replacement_enrollment_refuses_every_request_on_the_old_port() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut old = f.port();
    assert_admitted(&suite::submit(&mut old, 1), 1, 1);
    let device = Device {
        device: P_DEVICE,
        account: P_ACCOUNT,
        generation: 2,
        enrolled_after: 1,
    };
    let mut control = f.control();
    control.device_removed(device.device).unwrap();
    control.enroll(QUEUE, &device).unwrap();
    let mut fresh = f.port();
    assert!(old.principal.enrollment != fresh.principal.enrollment);

    let empty = &[0x92, 0x04, 0, 0];
    for id in [1, 2] {
        assert_eq!(&suite::submit(&mut old, id)[88..], empty);
    }
    let fetch = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let high = suite::request(Operation::HighWater, &[&suite::reference(0x9601, QUEUE)]);
    assert_eq!(&suite::exchange(&mut old, &fetch)[88..], empty);
    assert_eq!(&suite::exchange(&mut old, &high)[88..], empty);
    assert_eq!(&suite::cursor(&mut old, 1, 1)[88..], empty);
    let push = suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let stream = old
        .subscribe(Request::decode(MESSAGES, &push).unwrap())
        .unwrap();
    let refused = old.next_page(stream).unwrap().unwrap();
    assert_eq!(&refused.as_bytes()[88..], empty);

    assert_eq!(suite::high_water(&mut fresh), [2, 1, 1, 1, 0]);
    assert_eq!(
        suite::entries(&suite::exchange(&mut fresh, &fetch)).len(),
        1
    );
    assert_admitted(&suite::submit(&mut fresh, 1), 1, 1);
    assert_admitted(&suite::submit(&mut fresh, 2), 2, 2);
}

fn replace_at_empty_head(f: &F) {
    let mut sql = f.cluster.sql(&f.db);
    let mut tx = sql.transaction().unwrap();
    tx.query_one("SELECT pg_advisory_xact_lock(684614)", &[])
        .unwrap();
    let key: &[&(dyn postgres::types::ToSql + Sync)] = &[&&P_DEVICE[..], &&QUEUE[..]];
    let removed = tx
        .execute(
            "DELETE FROM relay.entitlements WHERE device=$1 AND queue=$2 AND enrolled=0",
            key,
        )
        .unwrap();
    assert_eq!(removed, 1);
    tx.execute(
        "INSERT INTO relay.entitlements VALUES($1,$2,0,0,0,pg_catalog.uuid_send(pg_catalog.gen_random_uuid()))",
        key,
    )
    .unwrap();
    tx.commit().unwrap();
}

/// The grant ID, the floor and the enrollment a page read depends on.
fn grant_floor_enrollment(f: &F) -> (Vec<u8>, i64, Vec<u8>) {
    let row = f
        .cluster
        .sql(&f.db)
        .query_one(
            "SELECT e.grant_id,e.enrolled,v.enrollment FROM relay.entitlements e JOIN relay.devices v USING(device)
             WHERE e.device=$1 AND e.queue=$2",
            &[&&P_DEVICE[..], &&QUEUE[..]],
        )
        .unwrap();
    (row.get(0), row.get(1), row.get(2))
}

/// Only the grant ID changes, from one 16-byte value to another, so the width check in `AUTHORIZE` and the floor
/// check both pass. The refusal comes from the comparison with the pinned grant in `check_page_authority`
/// (relay/postgres/src/lib.rs). Red control: without that comparison the REJECTED assertion fails.
#[test]
fn same_floor_regrant_refuses_a_prepared_empty_fetch() {
    let f = Arc::new(F::new(Arc::new(support::Cluster::initialized()), 0));
    let mut port = f.port();
    let before = grant_floor_enrollment(&f);
    let bytes = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let request = Request::decode(MESSAGES, &bytes).unwrap();
    let old = [0x92, 0, 0, 1];
    assert_eq!(&port.exchange(request).unwrap().as_bytes()[88..92], &old);
    let change = Arc::clone(&f);
    port.after_selection = Some(Box::new(move || replace_at_empty_head(&change)));
    assert_eq!(&suite::exchange(&mut port, &bytes)[88..], &[0x92, 4, 0, 0]);
    let after = grant_floor_enrollment(&f);
    assert_eq!((before.0.len(), after.0.len()), (16, 16));
    assert!(before.0 != after.0, "the grant ID did not change");
    assert!((before.1, before.2) == (after.1, after.2));
    assert_eq!(&suite::exchange(&mut port, &bytes)[88..92], &old);
}

#[test]
fn same_floor_regrant_ends_an_already_idle_subscription() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut port = f.port();
    let bytes = suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let stream = port
        .subscribe(Request::decode(MESSAGES, &bytes).unwrap())
        .unwrap();
    assert!(port.next_page(stream).unwrap().is_none());
    replace_at_empty_head(&f);
    assert_admitted(&suite::submit(&mut f.port(), 1), 1, 1);
    let refused = port.next_page(stream).unwrap().unwrap();
    assert_eq!(&refused.as_bytes()[88..], &[0x92, 4, 0, 0]);
}

#[test]
fn clean_mutable_rebuild_restores_the_original_enrollment_and_grant() {
    use super::custody::{id, DAY, H};
    use sigrelay_relay_postgres::custody::Config;

    let mut h = H::new(Config::default(), 1, DAY);
    let queue = id(2, 0);
    let device = Device {
        device: [92; 32],
        account: id(3, 0),
        generation: 2,
        enrolled_after: 0,
    };
    h.owner.as_mut().unwrap().enroll(queue, &device).unwrap();
    let mut store = h.serving();
    let principal = store
        .bind_enrollment(Principal {
            account: device.account,
            device: device.device,
            generation: device.generation,
            enrollment: [0; 16],
        })
        .unwrap();
    let read = Read {
        principal,
        queue,
        after: 0,
        limit: 1,
    };
    let mut grant = None;
    store.read_page(read, &mut grant).unwrap();
    assert!(grant.is_some());
    let rebuilds = h.m.pool_stats().mutable_rebuilds;
    h.tick().unwrap();
    assert!(h.m.pool_stats().mutable_rebuilds > rebuilds);
    assert!(store.bind_enrollment(principal).unwrap() == principal);
    assert_eq!(store.check_page_authority(read, grant, None), Ok(()));
    assert_eq!(store.read_page(read, &mut grant).unwrap().len(), 1);
}
