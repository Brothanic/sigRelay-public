//! META-042 C4a engine tests on the pool (catalog design 3.1, 3.2, 3.6, 3.9, 6.3): construction (a), the exact
//! start states, raw L after bootstrap and after stress passes, the padding-removed refusal, and (binding from C4b)
//! every part of L and the final inventory.
use super::*;
use sigrelay_relay_postgres::{
    maintenance::{assert_settings, verify_bootstrap},
    pool::{Report, PAD_LEN},
};

const SLOT: &str =
    "c.relnamespace='relay'::regnamespace AND c.relkind='r' AND c.relname ~ '^custody_s[0-9]+$'";
const POOL: &str = "c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace)";
const TABLES: &str = "relay.devices, relay.directions, relay.entitlements, relay.replay, relay.bootstrap_releases, relay_maint.h_devices, relay_maint.h_directions, relay_maint.h_entitlements, relay_maint.h_replay, relay_maint.h_bootstrap_releases";

fn yes(sql: &mut postgres::Client, query: &str) -> bool {
    sql.query_one(query, &[]).unwrap().get(0)
}

/// A real bootstrap: the construction (a), stress and refusal engine tests exercise `initialize` itself.
fn initialized() -> (support::Cluster, Store) {
    let c = support::Cluster::new();
    let mut store = c.store("postgres", support::fixed());
    store.initialize().unwrap();
    (c, store)
}

/// A verified template copy, for tests that start from the bootstrapped state without observing `initialize`.
fn cloned() -> (support::Cluster, Store) {
    let c = support::Cluster::initialized();
    let store = c.store("postgres", support::fixed());
    (c, store)
}

fn startup(store: &mut Store) -> Result<Option<Report>, Error> {
    let mut m = Maintenance::default();
    m.startup(store)?;
    Ok(m.layout_report())
}

/// R1a alone (read-only: settings, inventory, schema, pairs, record, map, L), without a round. META042 C5a: every
/// startup runs a round, which rebuilds both pairs (moving their authority) and requires the exact after-TRUNCATE
/// in-place values; an undo that re-creates an index or rewrites a table restores the inventory but not those
/// values, so the reversible inventory cases are judged by R1a, which is where they are refused.
fn verify_r1a(store: &mut Store) -> Result<Report, Error> {
    sigrelay_relay_postgres::maintenance::verify_bootstrap(store)
}

fn slots(sql: &mut postgres::Client) -> i64 {
    let q = format!("SELECT count(*) FROM pg_class c WHERE {SLOT}");
    sql.query_one(&q, &[]).unwrap().get(0)
}

#[test]
fn pool_bootstrap_is_canonical_plain_and_holds_l() {
    let (c, mut store) = initialized();
    let mut sql = c.sql("postgres");
    let p = slots(&mut sql);
    assert!(
        (8_040..8_104).contains(&p),
        "P after the last-page fill: {p}"
    );
    let free = format!("SELECT bool_and(relpages=0 AND reltuples=0 AND relallvisible=0 AND relallfrozen=0 AND reltoastrelid=0) FROM pg_class c WHERE {SLOT}");
    assert!(yes(&mut sql, &free), "slot heaps in the exact FREE state");
    assert!(yes(&mut sql, "SELECT bool_and(i.relpages=1 AND i.reltuples=0) AND count(*)=(SELECT count(*) FROM pg_class c WHERE c.relnamespace='relay'::regnamespace AND c.relkind='r' AND c.relname ~ '^custody_s[0-9]+$') FROM pg_class i WHERE i.relnamespace='relay'::regnamespace AND i.relkind='i' AND i.relname ~ '^custody_s[0-9]+_pkey$'"));
    let truncated = format!("SELECT bool_and(c.relpages=0 AND c.reltuples=-1 AND c.relallvisible=0 AND c.relallfrozen=0) AND count(*)=14 FROM pg_class c WHERE {POOL} AND c.relkind='r' AND NOT (c.relname ~ '^custody_s[0-9]+$')");
    assert!(
        yes(&mut sql, &truncated),
        "mutable, holding and pair heaps at the after-TRUNCATE values"
    );
    let indexes = format!("SELECT bool_and(i.relpages=0 AND i.reltuples=-1) AND count(*)=9 FROM pg_index x JOIN pg_class i ON i.oid=x.indexrelid JOIN pg_class c ON c.oid=x.indrelid WHERE {POOL} AND NOT (c.relname ~ '^custody_s[0-9]+$')");
    assert!(yes(&mut sql, &indexes), "their indexes at (0, -1)");
    let plain = format!("SELECT NOT EXISTS(SELECT 1 FROM pg_class c JOIN pg_attribute a ON a.attrelid=c.oid WHERE {POOL} AND c.relkind='r' AND a.attnum>0 AND a.attlen=-1 AND a.attstorage<>'p') AND NOT EXISTS(SELECT 1 FROM pg_class c WHERE {POOL} AND c.reltoastrelid<>0)");
    assert!(
        yes(&mut sql, &plain),
        "every pool relation PLAIN with no TOAST"
    );
    assert!(
        yes(&mut sql, "SELECT to_regclass('relay.custody') IS NULL AND to_regproc('relay.prepare_leaf') IS NULL"),
        "C4b: no legacy custody"
    );
    // C4b: serving's slot privileges were stored at CREATE (default privileges), and no default ACL remains.
    let acl = format!("SELECT bool_and(has_table_privilege('relay_serving', c.oid, 'SELECT') AND has_table_privilege('relay_serving', c.oid, 'INSERT') AND NOT has_table_privilege('relay_serving', c.oid, 'DELETE')) AND NOT EXISTS(SELECT 1 FROM pg_default_acl) FROM pg_class c WHERE {SLOT}");
    assert!(yes(&mut sql, &acl), "slot grants");
    for t in sigrelay_relay_postgres::REWRITE {
        let same = format!("SELECT (SELECT array_agg((attname,atttypid,attstorage,attnotnull)::text ORDER BY attnum) FROM pg_attribute WHERE attrelid='relay.{t}'::regclass AND attnum>0) = (SELECT array_agg((attname,atttypid,attstorage,attnotnull)::text ORDER BY attnum) FROM pg_attribute WHERE attrelid='relay_maint.h_{t}'::regclass AND attnum>0)");
        assert!(yes(&mut sql, &same), "holding table columns equal {t}");
    }
    // The maximum part (8,000-byte chunk, 32-byte queue) fits an unused slot without TOAST; the domains hold.
    sql.batch_execute("BEGIN; INSERT INTO relay.custody_s0 VALUES(1,1,1,1,2,3,decode(repeat('ab',32),'hex'),decode(repeat('cd',8000),'hex')); ROLLBACK").unwrap();
    assert!(sql
        .batch_execute("INSERT INTO relay.custody_s0 VALUES(1,1,1,1,3,3,'\\x00','\\x01')")
        .is_err());
    assert!(sql
        .batch_execute("INSERT INTO relay.custody_s0 VALUES(1,1,1,1,0,4,'\\x00','\\x01')")
        .is_err());
    assert!(sql
        .batch_execute("INSERT INTO relay.custody_s0 VALUES(1,1,1,1,0,1,'\\x00','')")
        .is_err());
    assert!(sql.batch_execute("INSERT INTO relay.custody_s0 VALUES(1,1,1,1,0,1,'\\x00',decode(repeat('00',8001),'hex'))").is_err());
    assert!(yes(&mut sql, "SELECT NOT EXISTS(SELECT 1 FROM relay.custody_s0) AND (SELECT count(*) FROM relay_maint.map_b)=0 AND (SELECT count(*) FROM relay_maint.round_b)=0 AND (SELECT count(*) FROM relay_maint.round_a WHERE gen=1)=1"));
    assert!(yes(&mut sql, "SELECT (SELECT count(*) FROM relay_maint.map_a WHERE gen=1 AND kind=1)=(SELECT count(*) FROM pg_class c WHERE c.relnamespace='relay'::regnamespace AND c.relkind='r' AND c.relname ~ '^custody_s[0-9]+$') AND (SELECT count(*) FROM relay_maint.map_a WHERE kind=0)=1"));
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so this superuser inspection session is closed first (Strict refuses it by design, catalog design 3.5).
    drop(sql);
    // Raw L after bootstrap: every part clean at the first startup.
    assert_eq!(startup(&mut store).unwrap(), Some(Report::default()));
    assert!(c
        .serving_sql("postgres")
        .query("SELECT * FROM public.relay_heap_row_pages()", &[])
        .is_err());
}

#[test]
fn layout_l_survives_reindex_and_truncate_stress_passes() {
    let (c, mut store) = initialized();
    // R1a only (C4b): a startup's tick would rebuild the map pair and move its authority to map_b, which the
    // stress below truncates.
    assert_eq!(verify_bootstrap(&mut store).unwrap(), Report::default());
    let p = slots(&mut c.sql("postgres"));
    for _pass in 0..2 {
        let mut sql = c.sql("postgres");
        let mut start = 0;
        while start < p {
            let end = (start + 400).min(p);
            let reindex: String = (start..end)
                .map(|i| format!("REINDEX TABLE relay.custody_s{i};"))
                .collect();
            sql.batch_execute(&reindex).unwrap();
            sql.batch_execute(&format!(
                "TRUNCATE {TABLES}, relay_maint.round_b, relay_maint.map_b"
            ))
            .unwrap();
            sql.batch_execute("VACUUM (INDEX_CLEANUP ON, TRUNCATE OFF) pg_catalog.pg_class")
                .unwrap();
            start = end;
        }
        // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
        // so this superuser inspection session is closed first (Strict refuses it by design, catalog design 3.5).
        drop(sql);
        // Slot index rows were versioned 8,000 times each pass; no tuple reached a heap-row page. (R1a only: the
        // REINDEXed FREE slots now hold (0, -1), which R2 would canonicalize or refuse, design 3.6.)
        assert_eq!(verify_bootstrap(&mut store).unwrap(), Report::default());
    }
}

#[test]
fn bootstrap_refuses_without_the_last_page_fill_and_startup_refuses_the_remnant() {
    let c = support::Cluster::new();
    let mut store = c.store("postgres", support::fixed());
    assert!(store.initialize_fixture(PAD_LEN, false).is_err());
    let mut sql = c.sql("postgres");
    assert!(
        yes(
            &mut sql,
            "SELECT count(*)=0 FROM relay_maint.map_a WHERE kind=0 AND length(facts)>0"
        ),
        "no complete bootstrap facts"
    );
    assert!(startup(&mut store).is_err());
    assert!(
        store.initialize().is_err(),
        "a partial bootstrap is never resumed"
    );
}

#[test]
fn bootstrap_refuses_a_dead_slot_row_before_the_catalog_vacuum() {
    // FRESH-C4A-03 (design 5.1): raw L right after CREATE. The fixture re-sets slot 0's reloption, leaving its old
    // pg_class row version dead on a slot page; the bootstrap's catalog VACUUM would remove it, so only the
    // pre-vacuum observation can tell this construction from construction (a). It refuses before step 4.
    let c = support::Cluster::new();
    let mut store = c.store("postgres", support::fixed());
    assert!(store.initialize_fixture_dead_row().is_err());
    let mut sql = c.sql("postgres");
    // Step 4 never ran: the bootstrap TRUNCATE (which precedes the catalog VACUUM) would have given relay.devices a
    // new relfilenode; the observation's page rows were rolled back and no record or facts exist.
    assert!(yes(
        &mut sql,
        "SELECT pg_relation_filenode('relay.devices') = 'relay.devices'::regclass::oid"
    ));
    assert!(yes(&mut sql, "SELECT count(*)=0 FROM relay_maint.map_a"));
    assert!(yes(&mut sql, "SELECT count(*)=0 FROM relay_maint.round_a"));
    assert!(startup(&mut store).is_err());
    assert!(store.initialize().is_err(), "never resumed");
    // Control: a completed bootstrap did run step 4.
    let (c, _store) = cloned();
    let mut sql = c.sql("postgres");
    assert!(yes(
        &mut sql,
        "SELECT pg_relation_filenode('relay.devices') <> 'relay.devices'::regclass::oid"
    ));
}

#[test]
fn bootstrap_without_padding_is_refused_by_the_closed_schema() {
    let c = support::Cluster::new();
    let mut store = c.store("postgres", support::fixed());
    assert!(store.initialize_fixture(0, true).is_err());
    assert!(startup(&mut store).is_err());
}

#[test]
fn versioned_slot_heap_row_refuses_startup() {
    let (c, mut store) = cloned();
    assert_eq!(startup(&mut store).unwrap(), Some(Report::default()));
    // Defect 6's mechanism: a slot TRUNCATE versions the slot heap row (new relfilenode), then a catalog VACUUM.
    let mut sql = c.sql("postgres");
    sql.batch_execute("TRUNCATE relay.custody_s9").unwrap();
    sql.batch_execute("VACUUM (INDEX_CLEANUP ON, TRUNCATE OFF) pg_catalog.pg_class")
        .unwrap();
    assert!(startup(&mut store).is_err());
}

#[test]
fn foreign_tuples_on_heap_row_pages_refuse_startup_from_c4b() {
    let (c, mut store) = cloned();
    let mut sql = c.sql("postgres");
    // An initdb row that shares a heap-row page: versioning it leaves a dead and a new tuple beside the slot rows.
    let rows = sql.query("SELECT oid::regclass::text FROM pg_class WHERE oid < 16384 AND oid <> 'pg_statistic'::regclass AND relkind IN ('r','v') AND (ctid::text::point)[0]::int4 IN (SELECT id FROM relay_maint.map_a WHERE kind=2) ORDER BY oid DESC LIMIT 1", &[]).unwrap();
    let Some(row) = rows.first() else {
        // No shared page in this layout: a foreign relation's rows on a heap-row page instead (below).
        drop(sql);
        return foreign_relation(&c, &mut store);
    };
    let name: String = row.get(0);
    sql.batch_execute(&format!("GRANT SELECT ON {name} TO relay_maintenance; REVOKE SELECT ON {name} FROM relay_maintenance")).unwrap();
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so this superuser inspection session is closed first (Strict refuses it by design, catalog design 3.5).
    drop(sql);
    // Design 6.3: from C4b everything in 3.1 is binding; a changed heap-row page refuses R1a.
    assert!(startup(&mut store).is_err());
}

/// An unpadded relation created outside the pool can land on a heap-row page only if one has room; the closed
/// schema refuses it in `relay` anyway, so it is created in `public` by the superuser (the round-4 hazard's shape).
fn foreign_relation(c: &support::Cluster, store: &mut Store) {
    let mut sql = c.sql("postgres");
    let creates: String = (0..40)
        .map(|k| format!("CREATE TABLE public.f{k} (i int);"))
        .collect();
    sql.batch_execute(&creates).unwrap();
    let landed: bool = sql.query_one("SELECT EXISTS(SELECT 1 FROM pg_class WHERE relname ~ '^f[0-9]+$' AND (ctid::text::point)[0]::int4 IN (SELECT id FROM relay_maint.map_a WHERE kind=2))", &[]).unwrap().get(0);
    drop(sql);
    if landed {
        assert!(
            startup(store).is_err(),
            "a foreign tuple on a heap-row page"
        );
    } else {
        // The residual rule held: nothing fits a heap-row page, so startup still passes.
        assert!(startup(store).is_ok());
    }
}

#[test]
fn final_inventory_refuses_pool_changes() {
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so each change uses its own short-lived superuser session (Strict refuses it by design, catalog design 3.5).
    let (c, mut store) = cloned();
    let pad = " ".repeat(128);
    let schema = [
        (
            "ALTER TABLE relay.devices SET (fillfactor=100)".to_owned(),
            format!("ALTER TABLE relay.devices SET (fillfactor='{pad}100')"),
        ),
        (
            "ALTER INDEX relay.devices_pkey SET (fillfactor=90)".to_owned(),
            format!("ALTER INDEX relay.devices_pkey SET (fillfactor='{pad}90')"),
        ),
        (
            "ALTER TABLE relay.custody_s1 ALTER COLUMN chunk SET STATISTICS 5".to_owned(),
            "ALTER TABLE relay.custody_s1 ALTER COLUMN chunk SET STATISTICS 0".to_owned(),
        ),
        (
            "ALTER TABLE relay_maint.map_b ALTER COLUMN gen SET STATISTICS 5".to_owned(),
            "ALTER TABLE relay_maint.map_b ALTER COLUMN gen SET STATISTICS 0".to_owned(),
        ),
        (
            "SET ROLE relay_maintenance; CREATE TABLE relay_maint.extra (i int); RESET ROLE"
                .to_owned(),
            "DROP TABLE relay_maint.extra".to_owned(),
        ),
        (
            "SET ROLE relay_maintenance; CREATE TABLE relay.custody_w5 (i int); RESET ROLE"
                .to_owned(),
            "DROP TABLE relay.custody_w5".to_owned(),
        ),
        // C4b: the legacy custody identities are gone from the inventory.
        (
            "SET ROLE relay_maintenance; CREATE TABLE relay.custody (queue bytea STORAGE PLAIN NOT NULL) WITH (autovacuum_enabled=false); ALTER TABLE relay.custody ALTER COLUMN queue SET STATISTICS 0; RESET ROLE"
                .to_owned(),
            "DROP TABLE relay.custody".to_owned(),
        ),
        (
            "SET ROLE relay_maintenance; CREATE TABLE relay.p (i int) PARTITION BY RANGE(i); RESET ROLE".to_owned(),
            "DROP TABLE relay.p".to_owned(),
        ),
    ];
    for (change, undo) in &schema {
        c.sql("postgres").batch_execute(change).unwrap();
        assert!(store.assert_schema().is_err(), "{change}");
        c.sql("postgres").batch_execute(undo).unwrap();
        store.assert_schema().unwrap();
    }
    // C4b: an unpadded relation created above can leave a dead tuple on a heap-row page, which binding L refuses
    // (an operator state); the R1a cases therefore start from a fresh clone.
    drop((store, c));
    let (c, mut store) = cloned();
    let r1a = [
        (
            "SET ROLE relay_maintenance; CREATE DOMAIN relay.extra AS int; RESET ROLE",
            "DROP DOMAIN relay.extra",
        ),
        (
            "ALTER DOMAIN relay.part_t DROP CONSTRAINT part_t_check",
            "ALTER DOMAIN relay.part_t ADD CONSTRAINT part_t_check CHECK (VALUE BETWEEN 0 AND 2)",
        ),
        (
            "UPDATE relay_maint.map_a SET state=2 WHERE kind=1 AND id=8000",
            "UPDATE relay_maint.map_a SET state=0 WHERE kind=1 AND id=8000",
        ),
        (
            "UPDATE relay_maint.map_a SET id=-1 WHERE kind=1 AND id=0",
            "UPDATE relay_maint.map_a SET id=0 WHERE kind=1 AND id=-1",
        ),
        (
            "UPDATE relay_maint.round_a SET missed_seq=5",
            "UPDATE relay_maint.round_a SET missed_seq=-1",
        ),
        (
            "UPDATE relay_maint.round_a SET mrb_table=1",
            "UPDATE relay_maint.round_a SET mrb_table=0",
        ),
        (
            "INSERT INTO relay_maint.round_b SELECT * FROM relay_maint.round_a",
            "DELETE FROM relay_maint.round_b",
        ),
        (
            "INSERT INTO relay_maint.map_b SELECT * FROM relay_maint.map_a WHERE kind=0",
            "DELETE FROM relay_maint.map_b",
        ),
    ];
    assert!(startup(&mut store).is_ok());
    // C4b: the first startup's map rebuild moved the map's authority; aim the map cases at the current tables.
    let b_auth: bool = c
        .sql("postgres")
        .query_one("SELECT EXISTS(SELECT 1 FROM relay_maint.map_b)", &[])
        .unwrap()
        .get(0);
    let (auth, other) = if b_auth {
        ("map_b", "map_a")
    } else {
        ("map_a", "map_b")
    };
    // C5a: every round also rebuilds the record pair; aim the record cases at its current tables too.
    let r_b_auth: bool = c
        .sql("postgres")
        .query_one("SELECT EXISTS(SELECT 1 FROM relay_maint.round_b)", &[])
        .unwrap()
        .get(0);
    let (r_auth, r_other) = if r_b_auth {
        ("round_b", "round_a")
    } else {
        ("round_a", "round_b")
    };
    let aim = |s: &str| {
        s.replace("map_a", "@A@")
            .replace("map_b", "@B@")
            .replace("@A@", auth)
            .replace("@B@", other)
            .replace("round_a", "@RA@")
            .replace("round_b", "@RB@")
            .replace("@RA@", r_auth)
            .replace("@RB@", r_other)
    };
    for (change, undo) in r1a {
        let (change, undo) = (aim(change), aim(undo));
        let (change, undo) = (change.as_str(), undo.as_str());
        c.sql("postgres").batch_execute(change).unwrap();
        assert!(verify_r1a(&mut store).is_err(), "{change}");
        c.sql("postgres").batch_execute(undo).unwrap();
        assert!(verify_r1a(&mut store).is_ok(), "{undo}");
    }
}

#[test]
fn inventory_refuses_namespace_database_type_language_parameter_and_default_acls() {
    let (c, _store) = cloned();
    let mut sql = c.sql("postgres");
    for (change, undo) in [
        ("GRANT SELECT ON relay_maint.map_a TO relay_serving", "REVOKE SELECT ON relay_maint.map_a FROM relay_serving"),
        ("GRANT CREATE ON SCHEMA relay TO relay_serving", "REVOKE CREATE ON SCHEMA relay FROM relay_serving"),
        ("GRANT USAGE ON SCHEMA public TO relay_serving", "REVOKE USAGE ON SCHEMA public FROM relay_serving"),
        ("GRANT CREATE ON DATABASE postgres TO relay_serving", "REVOKE CREATE ON DATABASE postgres FROM relay_serving"),
        ("GRANT USAGE ON DOMAIN relay.chunk_t TO relay_serving", "REVOKE USAGE ON DOMAIN relay.chunk_t FROM relay_serving"),
        ("GRANT USAGE ON LANGUAGE plpgsql TO relay_serving", "REVOKE USAGE ON LANGUAGE plpgsql FROM relay_serving"),
        ("GRANT SET ON PARAMETER work_mem TO relay_serving", "REVOKE SET ON PARAMETER work_mem FROM relay_serving"),
        ("ALTER DEFAULT PRIVILEGES FOR ROLE relay_maintenance GRANT SELECT ON TABLES TO relay_serving", "ALTER DEFAULT PRIVILEGES FOR ROLE relay_maintenance REVOKE SELECT ON TABLES FROM relay_serving"),
        ("CREATE FUNCTION pg_catalog.unexpected() RETURNS int LANGUAGE sql AS 'SELECT 1'", "DROP FUNCTION pg_catalog.unexpected()"),
        ("SET vacuum_failsafe_age = 1600000001", "RESET vacuum_failsafe_age"),
    ] {
        assert_settings(&mut sql).unwrap();
        sql.batch_execute(change).unwrap();
        assert!(assert_settings(&mut sql).is_err(), "{change}");
        sql.batch_execute(undo).unwrap();
        assert_settings(&mut sql).unwrap();
    }
    // Relay logins can read every catalog the inventory compares.
    for role in ["relay_serving", "relay_maintenance"] {
        Store::connect(&c.socket, c.port, "postgres", role).unwrap();
    }
}

#[test]
fn startup_refuses_missing_or_altered_holding_and_pair_tables() {
    // C4a r7 (Strict policy): no other role's session may be idle in the database while a maintenance block runs,
    // so each change uses its own short-lived superuser session (Strict refuses it by design, catalog design 3.5).
    // META042-C4A-SOL-01: each change passes every check at 1719b96; the exact pool-table inventory refuses it.
    // Reversible changes share one clone (each undo must restore a passing startup); the drop uses its own.
    let pad = " ".repeat(128);
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    assert_eq!(startup(&mut store).unwrap(), Some(Report::default()));
    let cases = [
        (
            "ALTER TABLE relay_maint.h_devices RENAME COLUMN device TO device_id".to_owned(),
            "ALTER TABLE relay_maint.h_devices RENAME COLUMN device_id TO device".to_owned(),
        ),
        (
            "ALTER TABLE relay_maint.h_replay ALTER COLUMN seq DROP NOT NULL".to_owned(),
            "ALTER TABLE relay_maint.h_replay ALTER COLUMN seq SET NOT NULL".to_owned(),
        ),
        (
            "ALTER TABLE relay_maint.round_b ALTER COLUMN seq TYPE integer".to_owned(),
            "ALTER TABLE relay_maint.round_b ALTER COLUMN seq TYPE bigint; ALTER TABLE relay_maint.round_b ALTER COLUMN seq SET STATISTICS 0".to_owned(),
        ),
        (
            "ALTER TABLE relay_maint.map_b DROP CONSTRAINT map_b_pkey".to_owned(),
            format!("ALTER TABLE relay_maint.map_b ADD CONSTRAINT map_b_pkey PRIMARY KEY (kind,id) WITH (fillfactor='{pad}90')"),
        ),
        (
            "ALTER TABLE relay_maint.h_entitlements DROP COLUMN grant_id".to_owned(),
            "ALTER TABLE relay_maint.h_entitlements ADD COLUMN grant_id bytea STORAGE PLAIN NOT NULL; ALTER TABLE relay_maint.h_entitlements ALTER COLUMN grant_id SET STATISTICS 0".to_owned(),
        ),
        (
            "ALTER TABLE relay.devices DROP CONSTRAINT devices_pkey".to_owned(),
            format!("ALTER TABLE relay.devices ADD CONSTRAINT devices_pkey PRIMARY KEY (device) WITH (fillfactor='{pad}90')"),
        ),
    ];
    for (change, undo) in &cases {
        c.sql("postgres").batch_execute(change).unwrap();
        assert!(verify_r1a(&mut store).is_err(), "{change}");
        c.sql("postgres").batch_execute(undo).unwrap();
        assert!(verify_r1a(&mut store).is_ok(), "{undo}");
    }
    drop((store, c));
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    c.sql("postgres")
        .batch_execute("DROP TABLE relay_maint.h_devices")
        .unwrap();
    assert!(startup(&mut store).is_err(), "a missing holding table");
}
