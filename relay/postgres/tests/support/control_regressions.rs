use super::*;
use sigrelay_relay_edge::http::{Events, Wake};
use std::time::Duration;

#[test]
fn noninherited_role_membership_refuses_startup_attach_and_tick() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut owner = f.store_unchecked();
    let mut m = Maintenance::default();
    m.startup(&mut owner).unwrap();
    let mut attached = c.attached(&m, &f.db, support::fixed()).unwrap();
    c.sql(&f.db).batch_execute("CREATE ROLE temp_holder; GRANT TEMPORARY ON DATABASE postgres TO temp_holder; GRANT temp_holder TO relay_serving WITH INHERIT FALSE, SET TRUE").unwrap();
    let mut serving = c.serving_sql(&f.db);
    let effective: bool = serving
        .query_one(
            "SELECT has_database_privilege(current_user, current_database(), 'TEMPORARY')",
            &[],
        )
        .unwrap()
        .get(0);
    assert!(!effective);
    serving
        .batch_execute("SET ROLE temp_holder; CREATE TEMP TABLE allowed(x int); RESET ROLE")
        .unwrap();
    assert!(Maintenance::default().startup(&mut owner).is_err());
    assert!(m.attach(&mut attached).is_err());
    assert!(m.tick(&mut owner).is_err());
    assert!(!m.healthy());
    // C4b: the temporary table's pg_class rows are unpadded; if one landed on a heap-row page, binding L keeps
    // startup refused after the cleanup (an operator state, design 3.1); otherwise startup passes again.
    let landed: bool = c.sql(&f.db).query_one("SELECT EXISTS(SELECT 1 FROM pg_class WHERE relpersistence='t' AND (ctid::text::point)[0]::int4 IN (SELECT id FROM relay_maint.map_a WHERE kind=2 UNION SELECT id FROM relay_maint.map_b WHERE kind=2))", &[]).unwrap().get(0);
    c.sql(&f.db)
        .batch_execute("REVOKE temp_holder FROM relay_serving; DROP OWNED BY temp_holder; DROP ROLE temp_holder")
        .unwrap();
    assert_eq!(m.startup(&mut owner).is_ok(), !landed);
}

#[test]
fn removal_deletes_only_device_metadata_retains_custody_replay_and_retries() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut owner = f.control();
    let sibling = [92; 32];
    owner
        .enroll(
            QUEUE,
            &Device {
                device: sibling,
                account: P_ACCOUNT,
                generation: 2,
                enrolled_after: 0,
            },
        )
        .unwrap();
    let mut store = f.store();
    let mut wake = store.events().unwrap();
    let principal = Principal {
        account: P_ACCOUNT,
        device: P_DEVICE,
        generation: 2,
        enrollment: [0; 16],
    };
    let sibling_principal = store
        .bind_enrollment(Principal {
            device: sibling,
            ..principal
        })
        .unwrap();
    store
        .execute(Input::Fetch(Read {
            principal,
            queue: QUEUE,
            after: 0,
            limit: 64,
        }))
        .unwrap();
    let receipt = suite::submit(&mut f.port(), 1);
    assert_admitted(&receipt, 1, 1);
    assert!(wake.wait(Duration::from_secs(1)).unwrap() == Wake::Event);
    store
        .execute(Input::Cursor {
            principal,
            queue: QUEUE,
            seq: 1,
            ordinal: 1,
        })
        .unwrap();
    owner.device_removed(P_DEVICE).unwrap();
    assert!(wake.wait(Duration::from_secs(1)).unwrap() == Wake::Event);
    let mut sql = c.sql(&f.db);
    let clean: bool = sql.query_one("SELECT NOT EXISTS(SELECT 1 FROM relay.devices WHERE device=$1) AND NOT EXISTS(SELECT 1 FROM relay.entitlements WHERE device=$1) AND (SELECT count(*) FROM relay.devices)=1 AND (SELECT count(*) FROM relay.entitlements)=1 AND (SELECT count(*) FROM relay.replay)=1", &[&&P_DEVICE[..]]).unwrap().get(0);
    assert!(clean);
    assert_eq!(support::custody_count(&mut sql), 1, "custody retained");
    assert!(matches!(
        store.execute(Input::HighWater {
            principal,
            queue: QUEUE
        }),
        Err(Error::Rejected)
    ));
    owner.device_removed(P_DEVICE).unwrap();
    assert!(wake.wait(Duration::from_secs(1)).unwrap() == Wake::Event);
    // Sibling can still fetch custody and retry the exact admission.
    let page = store
        .execute(Input::Fetch(Read {
            principal: sibling_principal,
            queue: QUEUE,
            after: 0,
            limit: 64,
        }))
        .unwrap();
    assert!(page.len() == 3);
    let mut remaining = f.port_for(sibling);
    assert!(suite::submit(&mut remaining, 1) == receipt);
    let refused = suite::submit(&mut f.port(), 1);
    assert_eq!(array::<2>(&refused, 88).unwrap(), 0x9204u16.to_be_bytes());
    assert!(suite::entries(&refused).is_empty());
    assert_eq!(support::custody_count(&mut sql), 1);
    assert_eq!(high_water(&mut remaining), [2, 1, 0, 0, 1]);
}

pub(super) fn assert_admitted(response: &[u8], seq: u64, ordinal: u64) {
    assert_eq!(array::<2>(response, 88).unwrap(), 0x9200u16.to_be_bytes());
    let entries = suite::entries(response);
    assert_eq!(entries.len(), 1);
    let result = &entries[0];
    assert_eq!(array::<2>(result, 24).unwrap(), 0x9201u16.to_be_bytes());
    assert_eq!(u64::from_be_bytes(array(result, 28).unwrap()), seq);
    assert_eq!(u64::from_be_bytes(array(result, 38).unwrap()), ordinal);
}

pub(super) fn high_water(port: &mut Port) -> [u64; 5] {
    let request = suite::request(Operation::HighWater, &[&suite::reference(0x9601, QUEUE)]);
    let response = suite::exchange(port, &request);
    assert_eq!(array::<2>(&response, 88).unwrap(), 0x9200u16.to_be_bytes());
    let entries = suite::entries(&response);
    assert_eq!(entries.len(), 1);
    assert_eq!(array::<32>(&entries[0], 24).unwrap(), QUEUE);
    [56, 64, 72, 80, 88].map(|offset| u64::from_be_bytes(array(&entries[0], offset).unwrap()))
}

#[test]
fn stale_device_cannot_submit_when_a_sibling_has_its_old_generation() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut owner = f.control();
    let sibling = [92; 32];
    owner
        .enroll(
            QUEUE,
            &Device {
                device: sibling,
                account: P_ACCOUNT,
                generation: 2,
                enrolled_after: 0,
            },
        )
        .unwrap();
    let mut stale = f.port();
    let mut remaining = f.port_for(sibling);
    let receipt = suite::submit(&mut stale, 1);
    assert_admitted(&receipt, 1, 1);
    owner.generation_changed(P_DEVICE, 3).unwrap();

    let fresh = suite::submit(&mut stale, 2);
    let retry = suite::submit(&mut stale, 1);
    let mut unknown = f.port_for([93; 32]);
    let request = suite::request(
        Operation::Submit,
        &[&suite::reference(0x9600, [94; 32]), &suite::envelope(2)],
    );
    let refused = suite::exchange(&mut unknown, &request);
    assert_eq!(array::<2>(&refused, 88).unwrap(), 0x9204u16.to_be_bytes());
    assert!(suite::entries(&refused).is_empty());
    assert!(fresh == refused && retry == refused);

    let mut sql = c.sql(&f.db);
    assert_eq!(support::custody_count(&mut sql), 1);
    let replay: i64 = sql
        .query_one("SELECT count(*) FROM relay.replay", &[])
        .unwrap()
        .get(0);
    assert_eq!(replay, 1);
    assert_eq!(high_water(&mut remaining), [2, 1, 0, 0, 1]);
    assert!(suite::submit(&mut remaining, 1) == receipt);
    assert_admitted(&suite::submit(&mut remaining, 2), 2, 2);
}

#[test]
fn enrollment_starts_high_water_at_the_sequence_and_ordinal_floor() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c, 0);
    let mut sender = f.port();
    assert_admitted(&suite::submit(&mut sender, 1), 1, 1);
    assert_admitted(&suite::submit(&mut sender, 2), 2, 2);
    // Model a marker after the envelopes: it advances sequence only.
    f.update("UPDATE relay.directions SET seq=3");

    let device = Device {
        device: [92; 32],
        account: P_ACCOUNT,
        generation: 2,
        enrolled_after: 3,
    };
    f.control().enroll(QUEUE, &device).unwrap();
    let mut sibling = f.port_for(device.device);
    assert_eq!(high_water(&mut sibling), [4, 2, 3, 2, 0]);
    let page = suite::exchange(&mut sibling, &suite::fetch(Operation::Fetch, QUEUE, 0, 64));
    assert_eq!(array::<2>(&page, 88).unwrap(), 0x9200u16.to_be_bytes());
    assert_eq!(suite::entries(&page).len(), 1);

    assert_admitted(&suite::submit(&mut sender, 3), 4, 3);
    assert_eq!(high_water(&mut sibling), [5, 3, 3, 2, 1]);
}

#[test]
fn unhealthy_control_is_unapplied_and_attached_store_recovers_without_reattach() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let mut control = f.control();
    let mut maintenance_store = f.store_unchecked();
    f.update("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS DEFAULT");
    assert!(Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .tick(&mut maintenance_store)
        .is_err());
    assert!(matches!(
        control.generation_changed(P_DEVICE, 3),
        Err(Error::Disconnected)
    ));
    assert!(matches!(
        control.device_removed(P_DEVICE),
        Err(Error::Disconnected)
    ));
    let generation: i64 = c
        .sql(&f.db)
        .query_one(
            "SELECT generation FROM relay.devices WHERE device=$1",
            &[&&P_DEVICE[..]],
        )
        .unwrap()
        .get(0);
    assert!(generation == 2);
    let count: i64 = c
        .sql(&f.db)
        .query_one(
            "SELECT count(*) FROM relay.entitlements WHERE device=$1",
            &[&&P_DEVICE[..]],
        )
        .unwrap()
        .get(0);
    assert!(count == 1);
    f.update("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS 0");
    Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .startup(&mut maintenance_store)
        .unwrap();
    control.generation_changed(P_DEVICE, 3).unwrap();
    assert!(matches!(
        control.generation_changed(P_DEVICE, 2),
        Err(Error::Rejected)
    ));
    control.generation_changed(P_DEVICE, 3).unwrap();
    let generation: i64 = c
        .sql(&f.db)
        .query_one(
            "SELECT generation FROM relay.devices WHERE device=$1",
            &[&&P_DEVICE[..]],
        )
        .unwrap()
        .get(0);
    assert!(generation == 3);
    control.device_removed(P_DEVICE).unwrap();
    let remains: bool = c.sql(&f.db).query_one("SELECT EXISTS(SELECT 1 FROM relay.devices WHERE device=$1) OR EXISTS(SELECT 1 FROM relay.entitlements WHERE device=$1)", &[&&P_DEVICE[..]]).unwrap().get(0);
    assert!(!remains);
}

#[test]
fn expired_attached_permit_refuses_controls_without_mutation() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    // META042 C5a: the round deadline (the anchor's cut plus the permit horizon) replaces the 120 s vacuum bound; a
    // labelled 60 s permit and round period, and no tick renews it.
    let mut owner = c.store(&f.db, support::fixed());
    let m = Arc::get_mut(&mut f.maintenance).unwrap();
    *m = Maintenance::with_config(sigrelay_relay_postgres::custody::Config {
        round_ms: 60_000,
        permit_ms: 60_000,
        ..Default::default()
    });
    m.startup(&mut owner).unwrap();
    let started = std::time::Instant::now();
    let mut control = f.control();
    std::thread::sleep(
        (started + Duration::from_millis(60_500))
            .saturating_duration_since(std::time::Instant::now()),
    );
    assert!(!f.maintenance.healthy());
    assert!(matches!(
        control.generation_changed(P_DEVICE, 3),
        Err(Error::Disconnected)
    ));
    assert!(matches!(
        control.device_removed(P_DEVICE),
        Err(Error::Disconnected)
    ));
    let unchanged: bool = c.sql(&f.db).query_one("SELECT (SELECT generation=2 FROM relay.devices WHERE device=$1) AND EXISTS(SELECT 1 FROM relay.entitlements WHERE device=$1)", &[&&P_DEVICE[..]]).unwrap().get(0);
    assert!(unchanged);
}

#[test]
fn failed_device_delete_rolls_back_cursor_deletion_without_waking() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut store = f.store();
    let mut wake = store.events().unwrap();
    store
        .execute(Input::Fetch(Read {
            principal: Principal {
                account: P_ACCOUNT,
                device: P_DEVICE,
                generation: 2,
                enrollment: [0; 16],
            },
            queue: QUEUE,
            after: 0,
            limit: 64,
        }))
        .unwrap();
    let mut control = f.control(); // Attach before deliberately injecting an unsupported trigger.
    f.update("CREATE FUNCTION public.refuse_delete() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'synthetic refusal'; END $$; CREATE TRIGGER refuse_delete BEFORE DELETE ON relay.devices FOR EACH ROW EXECUTE FUNCTION public.refuse_delete()");
    assert!(control.device_removed(P_DEVICE).is_err());
    let intact: bool = c.sql(&f.db).query_one("SELECT EXISTS(SELECT 1 FROM relay.devices WHERE device=$1) AND EXISTS(SELECT 1 FROM relay.entitlements WHERE device=$1)", &[&&P_DEVICE[..]]).unwrap().get(0);
    assert!(intact);
    assert!(wake.wait(Duration::from_millis(100)).unwrap() == Wake::Timeout);
}
