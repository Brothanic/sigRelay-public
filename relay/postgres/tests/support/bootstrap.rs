//! Real-login scaffold; later chunks add the whole round to this fixture.
use super::*;

#[test]
fn maintenance_login_bootstrap_inventory_and_observation() {
    let c = support::Cluster::new();
    let mut m = c.store("postgres", support::fixed());
    m.initialize().unwrap();
    let mut sql = c.sql("postgres");
    assert!(sql
        .query_one("SELECT to_regnamespace('relay_stage') IS NULL", &[])
        .unwrap()
        .get::<_, bool>(0));
    assert!(sql.query_one("SELECT count(*)=1 AND bool_and(datname='postgres' AND NOT datistemplate AND datallowconn) FROM pg_database", &[]).unwrap().get::<_,bool>(0));
    let mut maintenance = postgres::Config::new()
        .host_path(&c.socket)
        .port(c.port)
        .user("relay_maintenance")
        .dbname("postgres")
        .connect(postgres::NoTls)
        .unwrap();
    assert!(maintenance.query_one("SELECT current_user=session_user AND current_user='relay_maintenance' AND current_setting('temp_file_limit')='0'", &[]).unwrap().get::<_,bool>(0));
    let mut serving = c.serving_sql("postgres");
    serving
        .batch_execute("BEGIN; SELECT pg_current_xact_id()")
        .unwrap();
    // pg_stat_activity masks state from an ordinary maintenance caller.
    assert!(maintenance
        .query_one(
            "SELECT bool_and(state IS NULL) FROM pg_stat_activity WHERE usename='relay_serving'",
            &[]
        )
        .unwrap()
        .get::<_, bool>(0));
    let rows = maintenance
        .query(
            "SELECT * FROM public.relay_backend_horizons() WHERE role='relay_serving'",
            &[],
        )
        .unwrap();
    assert!(rows.len() == 1);
    assert!(rows[0].get::<_, Option<String>>("state").is_some());
    assert!(rows[0].get::<_, bool>("in_xact"));
    assert!(maintenance.query_one("SELECT bool_and(backend_xid IS NOT NULL) FROM public.relay_backend_horizons() WHERE role='relay_serving'", &[]).unwrap().get::<_,bool>(0));
    assert!(serving
        .query("SELECT * FROM public.relay_backend_horizons()", &[])
        .is_err());
    serving.batch_execute("ROLLBACK").unwrap();
    assert!(maintenance
        .query_one("SELECT (pg_stat_file('PG_VERSION')).size > 0", &[])
        .unwrap()
        .get::<_, bool>(0));
    maintenance.batch_execute("DO $$ BEGIN PERFORM pg_current_xact_id(); COMMIT; PERFORM pg_current_xact_id(); COMMIT; END $$").unwrap();
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so this superuser inspection session is closed first (Strict refuses it by design, catalog design 3.5).
    drop(sql);
    Maintenance::default().startup(&mut m).unwrap();
    Maintenance::default().startup(&mut m).unwrap();
    let mut sql = c.sql("postgres");
    // relay_maint holds exactly the C4a holding tables, metadata pairs and map keys; startup creates nothing.
    assert!(sql.query_one("SELECT array_agg(relname::text ORDER BY relname)=ARRAY['h_bootstrap_releases','h_devices','h_directions','h_entitlements','h_replay','map_a','map_a_pkey','map_b','map_b_pkey','round_a','round_b'] FROM pg_class WHERE relnamespace='relay_maint'::regnamespace", &[]).unwrap().get::<_,bool>(0));
    assert!(serving
        .batch_execute("CREATE TABLE relay_maint.denied(i int)")
        .is_err());
    serving
        .query("SELECT * FROM relay.bootstrap_releases LIMIT 0", &[])
        .unwrap();
    for sql in [
        "INSERT INTO relay.bootstrap_releases SELECT * FROM relay.bootstrap_releases WHERE false",
        "UPDATE relay.bootstrap_releases SET seq0=seq0 WHERE false",
        "DELETE FROM relay.bootstrap_releases WHERE false",
        "SELECT * FROM relay_maint.h_bootstrap_releases LIMIT 0",
    ] {
        let err = serving.batch_execute(sql).unwrap_err();
        assert_eq!(
            err.code(),
            Some(&postgres::error::SqlState::INSUFFICIENT_PRIVILEGE)
        );
    }
}

#[test]
fn inventory_refuses_extra_database_isolation_role_and_helper_changes() {
    let c = support::Cluster::new();
    let mut store = c.store("postgres", support::fixed());
    store.initialize().unwrap();
    let mut sql = c.sql("postgres");
    for (change, undo) in [
        (
            "SET default_transaction_isolation='serializable'",
            "RESET default_transaction_isolation",
        ),
        ("CREATE ROLE unexpected", "DROP ROLE unexpected"),
        (
            "ALTER ROLE relay_maintenance SET temp_file_limit='1MB'",
            "ALTER ROLE relay_maintenance SET temp_file_limit=0",
        ),
        (
            "GRANT pg_read_all_stats TO relay_maintenance",
            "REVOKE pg_read_all_stats FROM relay_maintenance",
        ),
        (
            "GRANT EXECUTE ON FUNCTION public.relay_backend_horizons() TO PUBLIC",
            "REVOKE EXECUTE ON FUNCTION public.relay_backend_horizons() FROM PUBLIC",
        ),
        (
            "CREATE FUNCTION public.unexpected() RETURNS int LANGUAGE sql AS 'SELECT 1'",
            "DROP FUNCTION public.unexpected()",
        ),
    ] {
        sql.batch_execute(change).unwrap();
        assert!(sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).is_err());
        sql.batch_execute(undo).unwrap();
    }
    assert!(
        store.initialize().is_err(),
        "existing state cannot be reset"
    );
}

#[test]
fn schema_refuses_hidden_write_paths_and_unlogged_relations() {
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    let mut sql = c.sql("postgres");
    for (change, undo) in [
        (
            "CREATE UNLOGGED TABLE relay.unexpected(i int)",
            "DROP TABLE relay.unexpected",
        ),
        (
            "CREATE RULE hidden AS ON INSERT TO relay.devices DO ALSO DELETE FROM relay.replay",
            "DROP RULE hidden ON relay.devices",
        ),
        (
            "CREATE POLICY hidden ON relay.devices USING (true)",
            "DROP POLICY hidden ON relay.devices",
        ),
        (
            "ALTER TABLE relay.devices ADD FOREIGN KEY(account) REFERENCES relay.directions(route)",
            "ALTER TABLE relay.devices DROP CONSTRAINT devices_account_fkey",
        ),
        (
            "CREATE INDEX hidden ON relay.devices ((length(account)))",
            "DROP INDEX relay.hidden",
        ),
    ] {
        sql.batch_execute(change).unwrap();
        assert!(store.assert_schema().is_err());
        sql.batch_execute(undo).unwrap();
        store.assert_schema().unwrap();
    }
}

/// MR-SOL-11: readiness needs the serving role's SELECT on the release table and exactly its ten CHECKs, validated and
/// enforced. Each change is refused alone, and its undo is accepted again.
#[test]
fn readiness_refuses_a_missing_release_grant_or_an_altered_release_check() {
    const TABLE: &str = "relay.bootstrap_releases";
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    let mut sql = c.sql("postgres");
    let checks: Vec<(String, String)> = sql
        .query(
            "SELECT quote_ident(conname), pg_get_constraintdef(oid) FROM pg_constraint \
             WHERE conrelid='relay.bootstrap_releases'::regclass AND contype='c'",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect();
    assert_eq!(checks.len(), 10);
    let mut cases = vec![(
        format!("REVOKE SELECT ON {TABLE} FROM relay_serving"),
        format!("GRANT SELECT ON {TABLE} TO relay_serving"),
    )];
    for (name, check) in &checks {
        let drop = format!("ALTER TABLE {TABLE} DROP CONSTRAINT {name}");
        let add = format!("ALTER TABLE {TABLE} ADD CONSTRAINT {name} {check}");
        // Gone, present but not validated, present but not enforced, and present with another condition.
        cases.push((drop.clone(), add.clone()));
        cases.push((
            format!("{drop}; {add} NOT VALID"),
            format!("ALTER TABLE {TABLE} VALIDATE CONSTRAINT {name}"),
        ));
        for weaker in [
            format!("{add} NOT ENFORCED"),
            format!("ALTER TABLE {TABLE} ADD CONSTRAINT {name} CHECK (true)"),
        ] {
            cases.push((format!("{drop}; {weaker}"), format!("{drop}; {add}")));
        }
    }
    // One CHECK more than expected.
    cases.push((
        format!("ALTER TABLE {TABLE} ADD CONSTRAINT extra CHECK (seq0 > 1)"),
        format!("ALTER TABLE {TABLE} DROP CONSTRAINT extra"),
    ));
    let ready =
        |store: &mut Store| sigrelay_relay_postgres::maintenance::verify_bootstrap(store).is_ok();
    assert!(ready(&mut store));
    for (change, undo) in &cases {
        sql.batch_execute(change).unwrap();
        assert!(!ready(&mut store), "{change}");
        sql.batch_execute(undo).unwrap();
        assert!(ready(&mut store), "{undo}");
    }
    // A missing grant, a missing CHECK and an altered one are refused on a fresh clone too, without the catalog changes
    // above.
    drop((sql, store, c));
    for (change, undo) in [&cases[0], &cases[1], &cases[4]] {
        let c = support::Cluster::initialized();
        let mut store = c.store("postgres", support::fixed());
        c.sql("postgres").batch_execute(change).unwrap();
        assert!(!ready(&mut store), "{change}");
        c.sql("postgres").batch_execute(undo).unwrap();
        assert!(ready(&mut store), "{undo}");
    }
}

#[test]
fn inventory_refuses_extra_database() {
    let c = support::Cluster::new();
    let mut sql = c.sql("postgres");
    sql.batch_execute("CREATE DATABASE unexpected TEMPLATE postgres")
        .unwrap();
    assert!(Store::connect(&c.socket, c.port, "postgres", "relay_maintenance").is_err());
    sql.batch_execute("DROP DATABASE unexpected").unwrap();
}

#[test]
fn startup_refuses_subtransactions_and_multixact_history() {
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    let mut a = c.sql("postgres");
    let b = c.sql("postgres");
    a.batch_execute(
        "BEGIN; SAVEPOINT unsupported; INSERT INTO relay.devices VALUES('a','a',1,true,true,decode(repeat('00',16),'hex'))",
    )
    .unwrap();
    assert!(Maintenance::default().startup(&mut store).is_err());
    a.batch_execute("ROLLBACK").unwrap();
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so the two superuser sessions are closed before each successful or history-refused startup, so the refusals below come from the history checks and never from the block's backend check (Strict refuses it by design, catalog design 3.5).
    drop((a, b));
    Maintenance::default().startup(&mut store).unwrap();
    let (mut a, mut b) = (c.sql("postgres"), c.sql("postgres"));
    a.batch_execute(
        "INSERT INTO relay.devices VALUES('a','a',1,true,true,decode(repeat('00',16),'hex'))",
    )
    .unwrap();
    a.batch_execute("BEGIN; SELECT * FROM relay.devices FOR KEY SHARE")
        .unwrap();
    b.batch_execute("BEGIN; SELECT * FROM relay.devices FOR KEY SHARE")
        .unwrap();
    b.batch_execute("COMMIT").unwrap();
    a.batch_execute("COMMIT").unwrap();
    drop((a, b));
    assert!(Maintenance::default().startup(&mut store).is_err());
}

#[test]
fn maintenance_login_can_cancel_and_terminate_serving_backend() {
    let c = support::Cluster::new();
    let mut maintenance = postgres::Config::new()
        .host_path(&c.socket)
        .port(c.port)
        .user("relay_maintenance")
        .dbname("postgres")
        .connect(postgres::NoTls)
        .unwrap();
    let mut serving = c.serving_sql("postgres");
    let pid: i32 = serving
        .query_one("SELECT pg_backend_pid()", &[])
        .unwrap()
        .get(0);
    let worker = std::thread::spawn(move || {
        assert!(serving.batch_execute("SELECT pg_sleep(10)").is_err());
        serving.batch_execute("SELECT 1").unwrap();
        serving
    });
    let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let active:bool=maintenance.query_one("SELECT EXISTS(SELECT 1 FROM public.relay_backend_horizons() WHERE pid=$1 AND state='active')", &[&pid]).unwrap().get(0);
        if active {
            break;
        }
        assert!(
            std::time::Instant::now() < until,
            "serving query did not start"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(maintenance
        .query_one("SELECT pg_cancel_backend($1)", &[&pid])
        .unwrap()
        .get::<_, bool>(0));
    let mut serving = worker.join().unwrap();
    assert!(maintenance
        .query_one("SELECT pg_terminate_backend($1,1000)", &[&pid])
        .unwrap()
        .get::<_, bool>(0));
    assert!(serving.batch_execute("SELECT 1").is_err());
}

#[test]
fn inventory_refuses_extra_function_table_and_column_grants() {
    let c = support::Cluster::initialized();
    let _store = c.store("postgres", support::fixed());
    let mut sql = c.sql("postgres");
    for grantee in [
        "PUBLIC",
        "relay_serving",
        "relay_maintenance",
        "pg_maintain",
    ] {
        for function in [
            "pg_read_binary_file(text)",
            "lo_export(oid,text)",
            "lo_import(text)",
            "pg_stat_file(text,boolean)",
        ] {
            sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).unwrap();
            sql.batch_execute(&format!(
                "GRANT EXECUTE ON FUNCTION {function} TO {grantee}"
            ))
            .unwrap();
            assert!(sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).is_err());
            assert!(Store::connect(&c.socket, c.port, "postgres", "relay_maintenance").is_err());
            sql.batch_execute(&format!(
                "REVOKE EXECUTE ON FUNCTION {function} FROM {grantee}"
            ))
            .unwrap();
            sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).unwrap();
        }
    }
    for (change, undo) in [
        (
            "GRANT SELECT ON pg_authid TO PUBLIC",
            "REVOKE SELECT ON pg_authid FROM PUBLIC",
        ),
        (
            "GRANT SELECT ON pg_authid TO relay_maintenance",
            "REVOKE SELECT ON pg_authid FROM relay_maintenance",
        ),
        (
            "GRANT SELECT(rolpassword) ON pg_authid TO relay_serving",
            "REVOKE SELECT(rolpassword) ON pg_authid FROM relay_serving",
        ),
        (
            "GRANT UPDATE ON relay.devices TO relay_serving",
            "REVOKE UPDATE ON relay.devices FROM relay_serving",
        ),
        (
            "GRANT UPDATE(sender) ON relay.directions TO relay_serving",
            "REVOKE UPDATE(sender) ON relay.directions FROM relay_serving",
        ),
        (
            "GRANT EXECUTE ON FUNCTION pg_stat_file(text) TO relay_maintenance WITH GRANT OPTION",
            "REVOKE GRANT OPTION FOR EXECUTE ON FUNCTION pg_stat_file(text) FROM relay_maintenance",
        ),
    ] {
        sql.batch_execute(change).unwrap();
        assert!(sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).is_err());
        sql.batch_execute(undo).unwrap();
        sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).unwrap();
    }
}

#[test]
fn inventory_refuses_unexpected_catalog_objects() {
    let c = support::Cluster::initialized();
    let _store = c.store("postgres", support::fixed());
    let mut sql = c.sql("postgres");
    for (change, undo) in [
        ("CREATE TYPE public.unexpected AS ENUM ('x')", "DROP TYPE public.unexpected"),
        ("CREATE DOMAIN public.unexpected AS int", "DROP DOMAIN public.unexpected"),
        ("CREATE COLLATION public.unexpected FROM pg_catalog.\"C\"", "DROP COLLATION public.unexpected"),
        ("CREATE OPERATOR public.=== (LEFTARG=int,RIGHTARG=int,FUNCTION=int4eq)", "DROP OPERATOR public.=== (int,int)"),
        ("SELECT lo_create(12345)", "SELECT lo_unlink(12345)"),
        ("CREATE FOREIGN DATA WRAPPER unexpected NO HANDLER", "DROP FOREIGN DATA WRAPPER unexpected"),
        ("CREATE FOREIGN DATA WRAPPER unexpected NO HANDLER; CREATE SERVER unexpected FOREIGN DATA WRAPPER unexpected", "DROP SERVER unexpected; DROP FOREIGN DATA WRAPPER unexpected"),
        ("CREATE FOREIGN DATA WRAPPER unexpected NO HANDLER; CREATE SERVER unexpected FOREIGN DATA WRAPPER unexpected; CREATE USER MAPPING FOR relay_serving SERVER unexpected", "DROP USER MAPPING FOR relay_serving SERVER unexpected; DROP SERVER unexpected; DROP FOREIGN DATA WRAPPER unexpected"),
        ("CREATE FUNCTION pg_catalog.unexpected_event() RETURNS event_trigger LANGUAGE plpgsql AS 'BEGIN END'; CREATE EVENT TRIGGER unexpected ON ddl_command_start EXECUTE FUNCTION pg_catalog.unexpected_event()", "DROP EVENT TRIGGER unexpected; DROP FUNCTION pg_catalog.unexpected_event()"),
    ] {
        sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).unwrap();
        sql.batch_execute(change).unwrap();
        assert!(sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).is_err());
        assert!(Store::connect(&c.socket,c.port,"postgres","relay_maintenance").is_err());
        sql.batch_execute(undo).unwrap();
        sigrelay_relay_postgres::maintenance::assert_settings(&mut sql).unwrap();
    }
}
