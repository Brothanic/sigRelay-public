use super::*;
use sigrelay_relay_edge::http::{Events, Wake};
use std::time::Duration;
fn principal() -> Principal {
    Principal {
        account: P_ACCOUNT,
        device: P_DEVICE,
        generation: 2,
        enrollment: [0; 16],
    }
}
fn read(queue: [u8; 32]) -> Input<'static> {
    Input::Fetch(Read {
        principal: principal(),
        queue,
        after: 0,
        limit: 64,
    })
}
#[test]
fn unchanged_cursor_is_acknowledged_without_a_write() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut p = f.port();
    // The logical cursor alone cannot distinguish a no-op from an UPDATE.
    let version = || {
        let row = f
            .cluster
            .sql(&f.db)
            .query_one(
                "SELECT xmin::text, ctid::text FROM relay.entitlements WHERE device=$1 AND queue=$2",
                &[&&P_DEVICE[..], &&QUEUE[..]],
            )
            .unwrap();
        (row.get::<_, String>(0), row.get::<_, String>(1))
    };
    let cursor = |p: &mut Port, seq: u64, ordinal: u64| {
        let mut b = sigrelay_wire::SelectedWireProfile::TUPLE.to_vec();
        b.extend(QUEUE);
        b.extend(seq.to_be_bytes());
        b.extend(ordinal.to_be_bytes());
        let value = object(sigrelay_wire::codec::Kind::Cursor, &b).unwrap();
        let ack = suite::exchange(p, &suite::request(Operation::Cursor, &[&value]));
        assert_eq!(ack[88..90], 0x9200u16.to_be_bytes());
    };
    let initial = version();
    cursor(&mut p, 0, 0);
    assert_eq!(version(), initial);
    suite::submit(&mut p, 1);
    cursor(&mut p, 1, 1);
    let moved = version();
    assert_ne!(moved, initial);
    cursor(&mut p, 1, 1);
    assert_eq!(version(), moved);
    let high = suite::exchange(
        &mut p,
        &suite::request(Operation::HighWater, &[&suite::reference(0x9601, QUEUE)]),
    );
    let high = suite::entries(&high);
    assert_eq!(
        high[0][16 + 56..16 + 72],
        [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1]
    );
}
#[test]
fn statistics_default_refuses_startup_attach_tick_and_a_slot() {
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let mut attached = f.store();
    let mut p = f.port();
    suite::submit(&mut p, 1);
    // Reset a base-table column to NULL/default; must fail before ANALYZE.
    f.update("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS DEFAULT");
    assert!(Maintenance::default()
        .startup(&mut f.store_unchecked())
        .is_err());
    assert!(c.attached(&f.maintenance, &f.db, support::fixed()).is_err());
    let mut owner = f.store_unchecked();
    assert!(Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .tick(&mut owner)
        .is_err());
    assert!(attached.execute(read(QUEUE)).is_err());
    // Cleanup must still rewrite every relation after the schema alarm.
    f.update("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS 0");
    Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .startup(&mut owner)
        .unwrap();
    // C4b: a slot holding data. Serving reads no catalog in an operation (design 3.1); the closed schema refuses
    // the slot at startup and at the next tick, which closes serving.
    let slot = f.maintenance.active_slot(86_400_000, 100).unwrap();
    f.update(&format!(
        "ALTER TABLE relay.custody_s{slot} ALTER COLUMN chunk SET STATISTICS DEFAULT"
    ));
    assert!(Maintenance::default()
        .startup(&mut f.store_unchecked())
        .is_err());
    assert!(Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .tick(&mut owner)
        .is_err());
    let raw = suite::envelope(2);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    assert!(attached
        .execute(Input::Submit(Admission {
            account: P_ACCOUNT,
            device: P_DEVICE,
            generation: 2,
            enrollment: [0; 16],
            route: ROUTE,
            envelope: &raw,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, ROUTE),
        }))
        .is_err());
}
#[test]
fn cleanup_survives_alarm() {
    // Design 6.3 (`regressions.rs:71-80`), re-expressed by META042 C5a against `round_completions()`: an alarmed
    // tick does not skip the due mutable rebuilds (it runs the round although no round is due by the period), nor
    // the expiry canonicalization; the anchor does not advance and serving stays closed.
    let c = Arc::new(support::Cluster::initialized());
    let mut f = F::new(c.clone(), 0);
    let mut p = f.port();
    // The maintenance session reads the fixture's relay clock (expiry is relay-time driven).
    let clock = f.clock.clone();
    let mut owner = c.store(&f.db, Arc::new(move || clock.load(Ordering::SeqCst)));
    suite::submit(&mut p, 1);
    f.clock(1000);
    f.update("UPDATE relay.directions SET retention=259200000"); // another class and window
    suite::submit(&mut p, 2);
    drop(p);
    let before = f.maintenance.round_completions();
    let expired = f.maintenance.pool_stats().expired;
    let rounds = f.maintenance.pool_stats().rounds;
    // The first message's window has ended.
    f.clock(100 + 86_400_000 + 600_000);
    f.update("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS DEFAULT");
    assert!(Arc::get_mut(&mut f.maintenance)
        .unwrap()
        .tick(&mut owner)
        .is_err());
    let after = f.maintenance.round_completions();
    assert!(
        after.iter().zip(before).all(|(a, b)| a > &b),
        "alarm skipped the due mutable rebuilds"
    );
    assert!(
        f.maintenance.pool_stats().expired > expired,
        "alarm skipped expiry canonicalization"
    );
    assert_eq!(
        f.maintenance.pool_stats().rounds,
        rounds,
        "an alarmed tick never advances the anchor"
    );
    assert!(!f.maintenance.healthy());
}
fn foreign(store: &mut Store) {
    store
        .provision(
            &Direction {
                route: [93; 32],
                queue: [91; 32],
                sender: [95; 32],
                recipient: [95; 32],
                retention_ms: 86_400_000,
                context: [5; 32],
                item: [6; 48],
                key_id: [7; 32],
                indices: [0; 2],
                direction: 0x8300,
            },
            &Device {
                device: [96; 32],
                account: [95; 32],
                generation: 2,
                enrolled_after: 0,
            },
        )
        .unwrap();
}
pub(super) fn foreign_submit(store: &mut Store) {
    let raw = suite::envelope(12);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let result = store
        .execute(Input::Submit(Admission {
            account: [95; 32],
            device: [96; 32],
            generation: 2,
            enrollment: [0; 16],
            route: [93; 32],
            envelope: &raw,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, [93; 32]),
        }))
        .unwrap();
    assert!(result[0][24..26] == 0x9201u16.to_be_bytes());
}
pub(super) fn provision_foreign(f: &F) {
    foreign(&mut f.store_unchecked());
}
#[test]
fn queue_scoped_wakes_and_no_wake_on_retry_or_refresh() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c, 0);
    let mut mine = f.store();
    let mut other = f.store();
    foreign(&mut f.store_unchecked());
    let mut wake = mine.events().unwrap();
    mine.execute(read(QUEUE)).unwrap();
    assert!(mine.execute(read([91; 32])).is_err()); // cannot rebind to foreign
    foreign_submit(&mut other);
    assert!(wake.wait(Duration::from_millis(150)).unwrap() == Wake::Timeout);
    let mut p = f.port();
    suite::submit(&mut p, 1);
    assert!(wake.wait(Duration::from_millis(150)).unwrap() == Wake::Event);
    suite::submit(&mut p, 1); // exact replay changes no queue
    f.currency([1; 2]);
    suite::submit(&mut p, 2); // stale currency changes no queue
    assert!(wake.wait(Duration::from_millis(150)).unwrap() == Wake::Timeout);
}
struct Capture;
static LOGGED: AtomicU64 = AtomicU64::new(0);
impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, _: &log::Record<'_>) {
        LOGGED.fetch_add(1, Ordering::SeqCst);
    }
    fn flush(&self) {}
}
#[test]
fn sql_parameter_logging_is_compiled_out_with_an_active_logger() {
    assert!(log::STATIC_MAX_LEVEL == log::LevelFilter::Off);
    log::set_logger(&Capture).unwrap();
    log::set_max_level(log::LevelFilter::Trace);
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c, 0);
    suite::submit(&mut f.port(), 1);
    log::debug!("synthetic guard probe");
    assert!(
        LOGGED.load(Ordering::SeqCst) == 0,
        "SQL logger emitted values"
    );
}

#[test]
fn wal_metadata_query_measures_live_segments() {
    let c = support::Cluster::new();
    let mut sql = c.sql("postgres");
    let position = metadata::position(&mut sql);
    let oldest = metadata::oldest(&mut sql);
    assert!(
        oldest > 0 && oldest <= position,
        "invalid WAL segment position"
    );
}

#[test]
fn storage_itself_refuses_stale_generation_for_every_operation() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    f.generation(3);
    let mut store = f.store();
    let principal = Principal {
        account: P_ACCOUNT,
        device: P_DEVICE,
        generation: 2,
        enrollment: [0; 16],
    };
    let envelope = suite::envelope(10);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let operations = || {
        [
            Input::Fetch(Read {
                principal,
                queue: QUEUE,
                after: 0,
                limit: 64,
            }),
            Input::Cursor {
                principal,
                queue: QUEUE,
                seq: 0,
                ordinal: 0,
            },
            Input::HighWater {
                principal,
                queue: QUEUE,
            },
            Input::Submit(Admission {
                account: P_ACCOUNT,
                device: P_DEVICE,
                generation: 2,
                enrollment: [0; 16],
                route: ROUTE,
                envelope: &envelope,
                quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, ROUTE),
            }),
        ]
    };
    for input in operations() {
        assert!(matches!(store.execute(input), Err(Error::Rejected)));
    }
    f.generation(2);
    for input in operations() {
        assert!(store.execute(input).is_ok(), "restored generation refused");
    }
}

#[test]
fn serving_role_has_no_ddl_or_maintenance_authority() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let c = &f.cluster;
    let mut sql = postgres::Config::new()
        .host_path(&c.socket)
        .port(c.port)
        .user("relay_serving")
        .dbname(&f.db)
        .connect(postgres::NoTls)
        .unwrap();
    let elevated: bool = sql.query_one("SELECT rolsuper OR rolcreaterole OR rolcreatedb OR rolreplication FROM pg_roles WHERE rolname=current_user", &[]).unwrap().get(0);
    assert!(!elevated);
    for command in [
        "CREATE TABLE relay.forbidden(x int)",
        "CREATE TEMP TABLE forbidden(x int)",
        "ALTER TABLE relay.devices ADD COLUMN forbidden int",
        "SELECT pg_switch_wal()",
        "CHECKPOINT",
        "SELECT * FROM pg_authid",
        "SET ROLE relay_maintenance",
        "UPDATE relay.devices SET generation=3",
        // C4b: serving may only insert into and read slots.
        "DELETE FROM relay.custody_s0",
        "UPDATE relay.custody_s0 SET seq=1",
        "TRUNCATE relay.custody_s0",
        "REINDEX TABLE relay.custody_s0",
        "SELECT * FROM relay_maint.map_a",
    ] {
        assert!(
            sql.batch_execute(command).is_err(),
            "serving role gained forbidden authority"
        );
    }
    assert!(suite::entries(&suite::submit(&mut f.port(), 1)).len() == 1);
}

#[test]
fn crash_during_uncommitted_truncate_and_reindex_recovers_without_erasing_data() {
    // Design 3.8: a crash leaves only 0-byte heaps or empty B-tree metapages of an uncommitted TRUNCATE or REINDEX,
    // which the unchanged recovery accepts.
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut sql = c.sql(&f.db);
    sql.batch_execute("BEGIN; TRUNCATE relay_maint.h_devices; REINDEX TABLE relay.custody_s8000; SELECT pg_switch_wal(); CHECKPOINT").unwrap();
    c.control("stop");
    drop(sql);
    c.control("restart");
    let receipt = std::fs::read_to_string(c.folder.join("empty-orphans.json")).unwrap();
    let removed: u64 = receipt
        .split(':')
        .nth(1)
        .unwrap()
        .trim()
        .trim_end_matches('}')
        .parse()
        .unwrap();
    assert!(removed >= 1, "recovery removed no files");
    let mut owner = c.store(&f.db, support::fixed());
    Maintenance::default().startup(&mut owner).unwrap();
}

#[test]
fn crash_orphan_with_data_stays_refused_and_preserved() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut sql = c.sql(&f.db);
    // An uncommitted TRUNCATE whose new file was already filled (never the supported path: fills follow a
    // committed TRUNCATE, design 3.8) is a data-bearing orphan.
    sql.batch_execute("BEGIN; TRUNCATE relay_maint.h_devices; INSERT INTO relay_maint.h_devices VALUES(decode('01','hex'),decode('02','hex'),1,true,true,decode(repeat('00',16),'hex')); SELECT pg_switch_wal(); CHECKPOINT").unwrap();
    c.control("stop");
    drop(sql);
    let serial = support::listener::serial();
    let result = std::process::Command::new("python3")
        .args([
            concat!(env!("CARGO_MANIFEST_DIR"), "/cluster.py"),
            "restart",
        ])
        .arg(&c.folder)
        .output()
        .unwrap();
    drop(serial);
    assert!(!result.status.success(), "data-bearing orphan was erased");
    let candidates: Vec<String> = std::fs::read_to_string(c.folder.join("orphan-candidates.json"))
        .unwrap()
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|v| v.trim().trim_matches('"').to_owned())
        .collect();
    assert!(!candidates.is_empty());
    for name in candidates {
        assert!(
            c.folder.join("data").join(name).exists(),
            "orphan set partially erased"
        );
    }
    c.port_guard
        .assert_closed((std::net::Ipv4Addr::LOCALHOST, c.port).into());
}

#[test]
fn temporary_catalog_shadow_cannot_blind_schema_bad() {
    // `prepare_leaf` is gone with C4b; the remaining definer helper reached by serving is `schema_bad()`.
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut sql = f.cluster.sql(&f.db);
    sql.batch_execute("ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS 5")
        .unwrap();
    // Bootstrap can create a shadow even though serving cannot create temp tables. Let the definer read it so a
    // vulnerable helper would silently see no column.
    sql.batch_execute("CREATE TEMP TABLE pg_attribute (attname name, attlen smallint, attrelid oid, attnum smallint, attisdropped boolean, attstattarget smallint, attstorage \"char\"); GRANT SELECT ON pg_temp.pg_attribute TO relay_maintenance; SET ROLE relay_serving").unwrap();
    let bad: bool = sql
        .query_one("SELECT relay.schema_bad()", &[])
        .unwrap()
        .get(0);
    assert!(bad, "temporary shadow blinded the closed schema");
    sql.batch_execute("RESET ROLE; ALTER TABLE relay.devices ALTER COLUMN device SET STATISTICS 0")
        .unwrap();
}

#[test]
fn temp_privilege_refuses_nonowned_database_and_revokes_startup() {
    let c = Arc::new(support::Cluster::new());
    c.sql("postgres")
        .batch_execute("CREATE DATABASE nonowned TEMPLATE postgres")
        .unwrap();
    assert!(Store::connect(&c.socket, c.port, "nonowned", "relay_maintenance").is_err());
    assert!(Store::connect(&c.socket, c.port, "postgres", "relay_maintenance").is_err());
}

#[test]
fn serving_cannot_use_control_and_failed_control_does_not_wake() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut store = f.store();
    let mut wake = store.events().unwrap();
    store.execute(read(QUEUE)).unwrap();
    assert!(store.generation_changed(P_DEVICE, 3).is_err());
    assert!(store.device_removed(P_DEVICE).is_err());
    assert!(f.control().generation_changed([99; 32], 3).is_err());
    assert!(wake.wait(Duration::from_millis(100)).unwrap() == Wake::Timeout);
    assert!(store.execute(read(QUEUE)).is_ok());
}

#[test]
fn blocked_control_does_not_wake_and_completed_control_invalidates_reads() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut first = f.store();
    let mut second = f.store();
    let mut a = first.events().unwrap();
    let mut b = second.events().unwrap();
    first.execute(read(QUEUE)).unwrap();
    second.execute(read(QUEUE)).unwrap();
    let mut lock = f.cluster.sql(&f.db);
    lock.batch_execute("BEGIN; SELECT pg_advisory_xact_lock(684614)")
        .unwrap();
    let mut control = f.control();
    let (send, receive) = std::sync::mpsc::channel();
    let child = std::thread::spawn(move || {
        send.send(control.generation_changed(P_DEVICE, 3)).unwrap();
    });
    // A blocked mutation cannot publish. The committed state remains old.
    assert!(matches!(
        receive.recv_timeout(Duration::from_millis(200)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    ));
    assert!(a.wait(Duration::from_millis(100)).unwrap() == Wake::Timeout);
    let generation: i64 = lock
        .query_one(
            "SELECT generation FROM relay.devices WHERE device=$1",
            &[&&P_DEVICE[..]],
        )
        .unwrap()
        .get(0);
    assert!(generation == 2);
    lock.batch_execute("COMMIT").unwrap();
    receive
        .recv_timeout(Duration::from_secs(3))
        .unwrap()
        .unwrap();
    child.join().unwrap();
    for wake in [&mut a, &mut b] {
        assert!(wake.wait(Duration::from_secs(3)).unwrap() == Wake::Event);
    }
    // The value-free wake prompts an authoritative read of committed control.
    assert!(matches!(first.execute(read(QUEUE)), Err(Error::Rejected)));
    assert!(matches!(second.execute(read(QUEUE)), Err(Error::Rejected)));
}

#[test]
fn provisioning_batch_rolls_back_both_directions_on_late_failure() {
    let c = Arc::new(support::Cluster::initialized());
    let f = F::new(c.clone(), 0);
    let mut store = f.store_unchecked();
    let direction = Direction {
        route: [71; 32],
        queue: [72; 32],
        sender: [73; 32],
        recipient: [74; 32],
        retention_ms: 86_400_000,
        context: [75; 32],
        item: [76; 48],
        key_id: [77; 32],
        indices: [0, 0],
        direction: 0x8300,
    };
    let device = Device {
        device: [78; 32],
        account: [74; 32],
        generation: 2,
        enrolled_after: 0,
    };
    // The second direction collides after the first direction/device/entitlement
    // inserts. Retrying the first setup must succeed with every table rolled back.
    assert!(store
        .provision_all(&[(&direction, &device), (&direction, &device)])
        .is_err());
    store.provision(&direction, &device).unwrap();
}

#[test]
fn direct_temp_grants_after_startup_refuse_attach_tick_and_revoke_health() {
    for grantee in ["relay_serving", "PUBLIC"] {
        let c = support::Cluster::initialized();
        let mut owner = c.store("postgres", support::fixed());
        let mut maintenance = Maintenance::default();
        maintenance.startup(&mut owner).unwrap();
        assert!(maintenance.healthy());
        let mut serving = c
            .attached(&maintenance, "postgres", support::fixed())
            .unwrap();
        c.sql("postgres")
            .batch_execute(&format!(
                "GRANT TEMPORARY ON DATABASE postgres TO {grantee}"
            ))
            .unwrap();
        assert!(maintenance.attach(&mut serving).is_err());
        assert!(maintenance.tick(&mut owner).is_err());
        assert!(!maintenance.healthy());
    }
}

fn submit_deadline(port: &mut Port, id: u32, deadline: u64) -> Vec<u8> {
    let submit = suite::request(
        Operation::Submit,
        &[
            &suite::reference(0x9600, ROUTE),
            &wire::envelope(id, 0, deadline),
        ],
    );
    suite::exchange(port, &submit)
}

fn submit_result(response: &[u8], status: u16) -> Vec<u8> {
    assert_eq!(array::<2>(response, 88).unwrap(), 0x9200u16.to_be_bytes());
    let result = suite::entries(response);
    assert_eq!(result.len(), 1);
    assert_eq!(array::<2>(&result[0], 24).unwrap(), status.to_be_bytes());
    result.into_iter().next().unwrap()
}

fn admission_state(f: &F) -> (i64, i64, i64, i64) {
    let mut sql = f.cluster.sql(&f.db);
    let row = sql
        .query_one(
            "SELECT seq, ordinal, (SELECT count(*) FROM relay.replay) FROM relay.directions",
            &[],
        )
        .unwrap();
    (
        row.get(0),
        row.get(1),
        row.get(2),
        support::custody_rows(&mut sql, "true"),
    )
}

#[test]
fn far_future_deadlines_are_processed_refusals() {
    use super::control_regressions::assert_admitted;

    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut p = f.port();
    let latest = 100 + 86_700_000;
    assert_admitted(&submit_deadline(&mut p, 1, latest), 1, 1);
    let before = admission_state(&f);
    assert_eq!(before, (1, 1, 1, 1));

    for deadline in [latest + 1, i64::MAX as u64, i64::MAX as u64 + 1, u64::MAX] {
        let result = submit_result(&submit_deadline(&mut p, 2, deadline), 0x9204);
        assert_eq!(result.len(), 32, "deadline refusal has no coordinates");
        assert_eq!(admission_state(&f), before);
    }
}

#[test]
fn static_direction_refuses_stale_submit_without_naming_a_marker() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut p = f.port();

    f.currency([1, 0]);
    let result = submit_result(&suite::submit(&mut p, 3), 0x9204);
    assert_eq!(result.len(), 32, "no marker on the empty stream");
    assert_eq!(admission_state(&f), (0, 0, 0, 0));

    f.currency([0, 0]);
    suite::submit(&mut p, 1);
    suite::submit(&mut p, 2);
    assert_eq!(admission_state(&f), (2, 2, 2, 2));
    f.currency([1, 0]);
    let result = submit_result(&suite::submit(&mut p, 3), 0x9204);
    assert_eq!(result.len(), 32, "the envelope head is not a marker");
    assert_eq!(admission_state(&f), (2, 2, 2, 2));
}

#[test]
fn failed_direction_update_rolls_back_custody_and_replay_without_waking() {
    use super::control_regressions::assert_admitted;

    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    assert_admitted(&suite::submit(&mut f.port(), 1), 1, 1);
    let mut sender = f.store();
    let mut receiver = f.store();
    let mut wake = receiver.events().unwrap();
    receiver.execute(read(QUEUE)).unwrap();
    let slot = f.maintenance.active_slot(86_400_000, 100).unwrap();
    let before = f.maintenance.slot_counter(slot).unwrap().0;

    // The test sequence survives rollback. Advance it only when the final UPDATE
    // sees the preceding replay INSERT in its own transaction.
    f.update(
        "CREATE SEQUENCE public.admission_probe; \
         GRANT USAGE ON SEQUENCE public.admission_probe TO relay_serving; \
         CREATE FUNCTION public.refuse_advance() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN \
             IF EXISTS (SELECT 1 FROM relay.replay WHERE route=NEW.route \
                         AND seq=NEW.seq AND ordinal=NEW.ordinal) THEN \
                 PERFORM nextval('public.admission_probe'); \
             END IF; \
             RAISE EXCEPTION 'synthetic direction update refusal'; \
         END $$; \
         CREATE TRIGGER refuse_advance BEFORE UPDATE ON relay.directions \
         FOR EACH ROW EXECUTE FUNCTION public.refuse_advance()",
    );
    let env = suite::envelope(2);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    assert!(sender
        .execute(Input::Submit(Admission {
            account: P_ACCOUNT,
            device: P_DEVICE,
            generation: 2,
            enrollment: [0; 16],
            route: ROUTE,
            envelope: &env,
            quota: sigrelay_relay_interface::rate::RouteQuota::new(&limits, ROUTE),
        }))
        .is_err());
    let observed: bool = f
        .cluster
        .sql(&f.db)
        .query_one("SELECT is_called FROM public.admission_probe", &[])
        .unwrap()
        .get(0);
    assert!(observed, "the final update saw the pending replay");
    assert_eq!(admission_state(&f), (1, 1, 1, 1));
    assert!(f.maintenance.slot_counter(slot).unwrap().0 > before);
    assert!(wake.wait(Duration::from_millis(100)).unwrap() == Wake::Timeout);

    f.update(
        "DROP TRIGGER refuse_advance ON relay.directions; \
         DROP FUNCTION public.refuse_advance(); DROP SEQUENCE public.admission_probe",
    );
    assert_admitted(&suite::submit(&mut f.port(), 2), 2, 2);
    assert!(wake.wait(Duration::from_millis(100)).unwrap() == Wake::Event);
    assert_eq!(admission_state(&f), (2, 2, 2, 2));
}

#[test]
fn deadline_dominates_replay_horizon_after_one_day_custody() {
    use super::control_regressions::{assert_admitted, high_water};

    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut p = f.port();
    let deadline = 100 + 86_700_000;
    let replay_end = deadline + 300_000;
    let original = submit_deadline(&mut p, 1, deadline);
    assert_admitted(&original, 1, 1);
    let expires: i64 = f
        .cluster
        .sql(&f.db)
        .query_one("SELECT expires FROM relay.replay", &[])
        .unwrap()
        .get(0);
    assert_eq!(expires, replay_end as i64);

    f.clock(100 + 86_400_000 + 1);
    let page = suite::exchange(&mut p, &suite::fetch(Operation::Fetch, QUEUE, 0, 64));
    assert_eq!(array::<2>(&page, 88).unwrap(), 0x9200u16.to_be_bytes());
    assert_eq!(suite::entries(&page).len(), 1);
    assert_eq!(high_water(&mut p), [2, 1, 0, 0, 0]);

    f.clock(replay_end);
    assert!(submit_deadline(&mut p, 1, deadline) == original);
    f.clock(replay_end + 1);
    submit_result(&submit_deadline(&mut p, 1, deadline), 0x9204);
    assert_eq!(admission_state(&f), (1, 1, 1, 1));
}

#[test]
fn cursor_refuses_impossible_pairs_and_preserves_backlog() {
    use super::control_regressions::high_water;
    use sigrelay_wire::{codec::Kind, SelectedWireProfile as P};

    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    let mut p = f.port();
    suite::submit(&mut p, 1);
    suite::submit(&mut p, 2);
    let cursor = |p: &mut Port, seq: u64, ordinal: u64| {
        let mut body = P::TUPLE.to_vec();
        body.extend(QUEUE);
        body.extend(seq.to_be_bytes());
        body.extend(ordinal.to_be_bytes());
        let request = suite::request(Operation::Cursor, &[&object(Kind::Cursor, &body).unwrap()]);
        let response = suite::exchange(p, &request);
        assert!(suite::entries(&response).is_empty());
        u16::from_be_bytes(array(&response, 88).unwrap())
    };
    for (seq, ordinal) in [(1, 2), (1, 0), (0, 1)] {
        assert_eq!(cursor(&mut p, seq, ordinal), 0x9204);
        assert_eq!(high_water(&mut p), [3, 2, 0, 0, 2]);
    }
    for _ in 0..2 {
        assert_eq!(cursor(&mut p, 1, 1), 0x9200);
        assert_eq!(high_water(&mut p), [3, 2, 1, 1, 1]);
    }
    assert_eq!(cursor(&mut p, 1, 2), 0x9204);
    assert_eq!(high_water(&mut p), [3, 2, 1, 1, 1]);
}
