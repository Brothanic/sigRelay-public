//! META042-C4A-SOL-02, an allowlist since C4a round 7. `sql::check` is the runtime admission of a `&str` (exact
//! registry membership); `sql::lint` is the lexer, now the test-time gate over the reviewed texts, whose own fixtures
//! below stay as they were. Fixtures contain banned words on purpose; this file is test code outside the scanned
//! adapter sources.
use super::*;
use sigrelay_relay_postgres::sql::{check, lint, Exec, SqlError, UNREGISTERED};

/// The lexer gate flags `text`.
fn refused(text: &str) -> bool {
    matches!(lint(text), Err(SqlError::Refused(_)))
}

/// Runtime admission refuses `text` as unregistered.
fn unregistered(text: &str) -> bool {
    matches!(check(text), Err(SqlError::Refused(UNREGISTERED)))
}

#[test]
fn comments_are_dropped_and_cannot_hide_or_create_operations() {
    assert!(!refused("SELECT 1 -- CLUSTER relay.devices"));
    assert!(!refused("/* REINDEX TABLE x */ SELECT 1"));
    assert!(!refused(
        "SELECT /* outer /* nested CLUSTER */ still comment */ 1"
    ));
    assert!(refused("SELECT 1; /* note */ CLUSTER relay.devices"));
    assert!(
        !refused("CLU/**/STER relay.devices"),
        "a comment separates two words, neither banned"
    );
    assert!(
        refused("FOR/* x */UPDATE"),
        "a comment separates tokens like whitespace"
    );
    assert!(
        refused("SELECT 1 /* never closed CLUSTER"),
        "an unterminated comment refuses"
    );
}

#[test]
fn quoted_identifiers_and_strings_are_allowed_to_contain_banned_words() {
    assert!(!refused("SELECT \"cluster\", \"FULL\" FROM \"reindex\""));
    assert!(!refused(
        "SELECT 'CLUSTER relay.devices', 'it''s FULL' FROM x"
    ));
    // C4a r7: an `E''` string is flagged by the gate as a form (registered texts use none), whatever it contains.
    assert!(refused("SELECT E'a\\' REINDEX x' FROM y"));
    assert!(!refused(
        "ALTER TABLE relay.devices ALTER COLUMN \"full\" SET STATISTICS 0"
    ));
    assert!(!refused(
        "SELECT current_setting('full_page_writes'), full_page_writes FROM x"
    ));
    assert!(refused("SELECT 'x' FULL"), "a word after a string is code");
    assert!(
        refused("SELECT 'never closed"),
        "an unterminated string refuses"
    );
    assert!(
        refused("SELECT \"never closed"),
        "an unterminated identifier refuses"
    );
}

#[test]
fn keywords_match_in_any_case_and_across_any_whitespace() {
    for text in [
        "ClUsTeR relay.devices",
        "SELECT * FROM x for\n\tno   KEY\r\nupdate",
        "rollback\tto s",
        "create\nunique  index x ON y(z)",
        "VACUUM (fUlL) x",
        "truncate relay.devices",
        "SELECT a InTo x FROM y",
        "alter table x alter column y type int",
        "CREATE TEMP TABLE x AS SELECT 1",
    ] {
        assert!(refused(text), "{text:?}");
    }
}

#[test]
fn allowed_forms_of_restricted_words() {
    for text in [
        "VACUUM (INDEX_CLEANUP ON, TRUNCATE ON) relay.replay",
        "VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) pg_catalog.\"pg_class\"",
        "INSERT INTO relay.devices VALUES($1,$2,$3,true,true,decode(repeat('00',16),'hex'))",
        "SELECT 1 FROM x WHERE a=$1 AND b=$22",
        "CREATE TABLE relay.custody_s1 (seq bigint NOT NULL) WITH (autovacuum_enabled=false)",
        "ALTER TABLE relay.custody_s1 ALTER COLUMN seq SET STATISTICS 0",
    ] {
        assert!(!refused(text), "{text:?}");
    }
    // TRUNCATE ON is only an option inside VACUUM.
    assert!(refused("SELECT 1; TRUNCATE ON x"));
    // C4a r6 F2e: `INTO` is permitted only after INSERT. The r4 allowance for PL/pgSQL `INTO STRICT` existed while
    // function bodies were analysed; bodies are opaque since r5, so outside one it is a SELECT … INTO.
    assert!(refused(
        "SELECT retention INTO STRICT retention_ms FROM relay.directions"
    ));
}

#[test]
fn every_statement_of_a_batch_is_checked() {
    assert!(refused("SELECT 1; SELECT 2; COPY x TO STDOUT"));
    assert!(!refused("SELECT 1;;SELECT 2;"));
    // ALTER TABLE ... TYPE and CREATE TABLE ... AS are statement-scoped.
    assert!(!refused(
        "ALTER TABLE x ALTER COLUMN y SET STATISTICS 0; SELECT format_type(1, NULL), 'TYPE'"
    ));
    assert!(!refused("CREATE TABLE x (a int); SELECT 1 AS a"));
    // C4a r5 F2d: a function definition is refused on its own, wherever it sits in the batch.
    assert!(refused(
        "CREATE TABLE x (a int); CREATE FUNCTION f() RETURNS int LANGUAGE sql AS 'SELECT 1'"
    ));
}

#[test]
fn every_assembly_route_is_refused_at_the_boundary() {
    // the independent reviewer's C4a r3 examples plus the earlier fixtures: whatever builds the text, the check sees the final statement.
    let spaced = concat!("CLUS", "TER relay.devices");
    let leaked: &'static str =
        Box::leak(format!("{}{}", "CLUS", "TER relay.devices").into_boxed_str());
    let formatted = format!("{}{}", "CLUS", "TER relay.devices");
    let included = include_str!("fixtures/cluster-fixture.txt");
    let nine = concat!("C", "", "", "", "", "", "", "", "LUSTER relay.devices");
    let plus = "CLU".to_owned() + "S" + "TER relay.devices";
    let mut pushed = String::from("CLU");
    pushed.push_str("STER relay.devices");
    let (suffix, prefix) = ("TER relay.devices", "CLUS");
    let reordered = format!("{prefix}{suffix}");
    for text in [
        spaced, leaked, &formatted, included, nine, &plus, &pushed, &reordered,
    ] {
        assert!(refused(text), "{text:?}");
        assert!(unregistered(text), "{text:?}");
    }
}

#[test]
fn a_refused_statement_never_reaches_the_server() {
    // On a live clone: the adapter's connection refuses an unregistered text before sending it.
    let c = support::Cluster::initialized();
    let mut raw = c.sql("postgres");
    raw.batch_execute("INSERT INTO relay.devices VALUES('\\x01','\\x01',1,true,true,decode(repeat('00',16),'hex'))")
        .unwrap();
    let q = format!("{}{}", "TRUN", "CATE relay.devices");
    let included = include_str!("fixtures/cluster-fixture.txt");
    {
        let mut db = sigrelay_relay_postgres::sql::Db::borrow(&mut raw);
        assert!(matches!(
            db.run(q.as_str()),
            Err(SqlError::Refused(UNREGISTERED))
        ));
        assert!(matches!(
            db.run(included),
            Err(SqlError::Refused(UNREGISTERED))
        ));
    }
    let n: i64 = raw
        .query_one("SELECT count(*) FROM relay.devices", &[])
        .unwrap()
        .get(0);
    assert_eq!(n, 1, "the refused TRUNCATE did not run");
}

#[test]
fn dollar_strings_are_exact_opaque_values_and_unmatched_delimiters_refuse() {
    // F2b: the independent reviewer's example: inside $tag$ the -- is string content; the TRUNCATE after the close is code.
    assert!(refused("SELECT $tag$ -- $tag$; TRUNCATE relay.devices;"));
    assert!(
        refused("SELECT $tag$ unclosed"),
        "an unterminated dollar string refuses"
    );
    assert!(refused("SELECT $ 1"), "a lone $ refuses");
    assert!(
        refused("SELECT $a$ x $b$; TRUNCATE relay.devices"),
        "only the identical tag closes"
    );
    assert!(
        !refused("SELECT $a$ x $b$ TRUNCATE y $b$ z $a$"),
        "a different inner tag is string content"
    );
    assert!(!refused(
        "SELECT $o$ CLUSTER $i$ REINDEX $i$ FULL $o$, $$TRUNCATE$$"
    ));
    assert!(
        refused("SELECT $q$ ' $q$; TRUNCATE relay.devices"),
        "a quote inside cannot swallow the close"
    );
    assert!(
        refused("SELECT $q$ /* $q$; TRUNCATE relay.devices"),
        "a comment opener inside is content"
    );
    assert!(refused("SELECT $q$ \" $q$; TRUNCATE relay.devices"));
    // Identifiers continue with $, so a$b$ is one identifier, not a delimiter.
    assert!(!refused("SELECT a$b$ FROM t"));
    assert!(refused("SELECT a$b$c FROM t; TRUNCATE relay.devices"));
    assert!(!refused("SELECT $1, $22 FROM t WHERE a = $3"));
}

#[test]
fn line_comments_end_at_lf_or_cr_and_every_scanner_space_separates() {
    // F2c: the independent reviewer's CR example, a CRLF variant and an LF control.
    assert!(refused("SELECT 1 -- ignored\r; TRUNCATE relay.devices;"));
    assert!(refused("SELECT 1 -- ignored\r\n; TRUNCATE relay.devices;"));
    assert!(refused("SELECT 1 -- ignored\n; TRUNCATE relay.devices;"));
    assert!(!refused("SELECT 1 -- TRUNCATE relay.devices"));
    // Form feed and vertical tab are scanner whitespace.
    assert!(refused("SELECT * FROM x FOR\x0bUPDATE"));
    assert!(refused("SELECT * FROM x FOR\x0cNO\x0bKEY UPDATE"));
    assert!(refused("\x0bCLUSTER\x0crelay.devices"));
    // Nested block comments close only at their own depth.
    assert!(!refused("SELECT /* a /* b */ TRUNCATE */ 1"));
    assert!(refused(
        "SELECT /* a /* b */ c */ 1; TRUNCATE relay.devices"
    ));
    assert!(refused("SELECT /* a /* b */ never closed"));
}

#[test]
fn procedural_code_is_refused_at_the_boundary() {
    // F2d: the independent reviewer's examples (dynamic EXECUTE in DO, a quoted function body, a statement prefix inside DO) and the
    // encoded-body forms; procedural code is refused, not analysed.
    for text in [
        "DO $$ BEGIN EXECUTE 'TRUNCATE relay.devices'; END $$;",
        "CREATE FUNCTION relay_maint.bad() RETURNS void LANGUAGE sql AS 'TRUNCATE relay.devices'; SELECT relay_maint.bad();",
        "DO $$ BEGIN ALTER TABLE relay.devices ALTER COLUMN generation TYPE numeric; END $$;",
        "CREATE FUNCTION f() RETURNS void LANGUAGE sql AS E'TRUNC\\101TE relay.devices'",
        "CREATE FUNCTION f() RETURNS void LANGUAGE sql AS U&'TRUNC\\0041TE relay.devices'",
        "create or replace procedure p() language plpgsql as $b$ begin perform 1; end $b$",
        "CREATE OR REPLACE FUNCTION f() RETURNS int AS 'SELECT 1' LANGUAGE sql",
        "CREATE FUNCTION f() RETURNS int BEGIN ATOMIC SELECT 1; END",
        "CALL p()",
        "EXECUTE prepared_statement(1)",
        "PREPARE p AS SELECT 1",
        "PREPARE p AS DELETE FROM relay.devices",
        "do language plpgsql $$ begin null; end $$",
    ] {
        assert!(refused(text), "{text:?}");
    }
    // Privileges and calls of existing functions through SELECT are not procedural code.
    assert!(!refused(
        "GRANT EXECUTE ON FUNCTION relay.schema_bad() TO relay_serving"
    ));
    assert!(!refused("SELECT relay.prepare_leaf($1,$2,$3,$4)"));
    assert!(!refused("SELECT lanname FROM pg_language"));
}

#[test]
fn explain_and_every_statement_wrapper_is_refused() {
    // F2e: the independent reviewer's two measured forms first, then EXPLAIN with any options or inner statement (EXECUTE included).
    for text in [
        "EXPLAIN ANALYZE CREATE TABLE public.probe AS SELECT 1 AS n;",
        "EXPLAIN (ANALYZE true) CREATE TABLE public.probe2 AS SELECT 1 AS n;",
        "EXPLAIN SELECT 1",
        "explain (costs off) select 1",
        "EXPLAIN ANALYZE EXECUTE p",
        "EXPLAIN (ANALYZE, BUFFERS) DELETE FROM relay.devices",
        "EXPLAIN ANALYZE CREATE MATERIALIZED VIEW m AS SELECT 1",
        "SELECT 1; EXPLAIN ANALYZE SELECT 1",
        // CREATE … TABLE … AS, in every prefix form, with or without IF NOT EXISTS, inside CREATE SCHEMA too.
        "CREATE TABLE public.probe AS SELECT 1 AS n",
        "CREATE UNLOGGED TABLE t AS SELECT 1",
        "CREATE GLOBAL TEMPORARY TABLE t AS SELECT 1",
        "CREATE LOCAL TEMP TABLE t AS SELECT 1",
        "CREATE TABLE IF NOT EXISTS t AS SELECT 1",
        "CREATE TABLE t (a) AS EXECUTE p",
        "CREATE SCHEMA s CREATE TABLE t AS SELECT 1",
        "CREATE MATERIALIZED VIEW m AS SELECT * FROM relay.devices",
        // SELECT … INTO, in any position.
        "SELECT * INTO public.copy FROM relay.devices",
        "WITH s AS (SELECT 1 AS a) SELECT a INTO t FROM s",
        "MERGE INTO relay.devices d USING (SELECT 1) s ON false WHEN NOT MATCHED THEN DO NOTHING",
        // Data-modifying WITH queries.
        "WITH d AS (DELETE FROM relay.devices RETURNING 1) SELECT * FROM d",
        "WITH d AS MATERIALIZED (INSERT INTO relay.devices VALUES ('\\x01','\\x01',1,true,true,decode(repeat('00',16),'hex')) RETURNING 1) SELECT 1",
        "WITH d AS NOT MATERIALIZED (UPDATE relay.devices SET active = false RETURNING 1) SELECT 1",
        "WITH a AS (SELECT 1), b AS (MERGE INTO t USING a ON true WHEN MATCHED THEN DELETE) SELECT 1",
        "WITH RECURSIVE w AS (WITH x AS (DELETE FROM t RETURNING 1) SELECT 1) SELECT 1",
        // Rules, triggers and ON CONFLICT actions carry deferred or nested statements; the adapter needs none.
        "CREATE RULE r AS ON INSERT TO relay.devices DO INSTEAD NOTHING",
        "CREATE OR REPLACE RULE r AS ON UPDATE TO t DO ALSO SELECT 1",
        "CREATE TRIGGER g BEFORE INSERT ON relay.devices FOR EACH ROW EXECUTE FUNCTION f()",
        "CREATE TRIGGER g AFTER DELETE ON t FOR EACH STATEMENT EXECUTE PROCEDURE f()",
        "INSERT INTO relay.devices VALUES ('\\x01','\\x01',1,true,true,decode(repeat('00',16),'hex')) ON CONFLICT DO NOTHING",
    ] {
        assert!(refused(text), "{text:?}");
    }
}

#[test]
fn banned_words_count_anywhere_including_inside_wrappers_and_ctes() {
    // F2e: no statement position is privileged; a bare banned word or sequence counts wherever it sits.
    for text in [
        "WITH x AS (SELECT * FROM relay.devices FOR UPDATE) SELECT 1",
        "WITH x AS (SELECT 1) SELECT * FROM x FOR NO KEY UPDATE",
        "SELECT * FROM (SELECT * FROM relay.devices FOR SHARE) s",
        "SELECT 1 WHERE EXISTS (SELECT 1 FROM relay.devices FOR KEY SHARE)",
        "SELECT * FROM a FULL JOIN b ON true",
        "SELECT 1 FROM t WHERE x = 1 CLUSTER",
        "SELECT 1 UNION ALL SELECT 2 REINDEX",
        "SELECT (TRUNCATE relay.devices)",
        "SELECT 1 TRUNCATE relay.devices",
        "WITH c AS (SELECT 1) COPY x TO STDOUT",
        "ROLLBACK; SELECT 1; RELEASE x; ROLLBACK TO s",
        "BEGIN; SAVEPOINT s",
        "SELECT 1, (SELECT 2) AS b; ALTER TABLE x ALTER COLUMN y SET DATA TYPE int",
        "ALTER TABLE IF EXISTS ONLY relay.devices ALTER y TYPE int",
        "ALTER TABLE t SET ACCESS METHOD heap",
        "ALTER TABLE t SET LOGGED",
        "SELECT 1; GRANT SELECT ON t TO r; CREATE INDEX i ON t(a)",
        "SELECT 1 WHERE true LANGUAGE",
        "SELECT 1 DO",
        "SELECT 1 CALL",
        "SELECT x FROM t WHERE y PREPARE",
        "SELECT 1 EXECUTE",
        // A VACUUM TRUNCATE option is only the exact option shape; anything else is the TRUNCATE word.
        "VACUUM (TRUNCATE) relay.replay",
        "VACUUM (TRUNCATE true) relay.replay",
        "VACUUM (INDEX_CLEANUP ON, TRUNCATE ON relay.replay",
        "VACUUM (INDEX_CLEANUP ON) relay.replay, TRUNCATE ON",
    ] {
        assert!(refused(text), "{text:?}");
    }
}

#[test]
fn quoted_and_string_occurrences_and_the_adapters_own_forms_still_pass() {
    // F2e negative control: strings, quoted identifiers, comments and dollar strings are values, never code, and the
    // adapter's real statement shapes (read-only CTEs, reloptions, privileges, VACUUM options, INSERT INTO) pass.
    for text in [
        "SELECT \"explain\", \"do\", \"call\", \"prepare\", \"execute\", \"into\", \"truncate\" FROM \"with\"",
        "SELECT 'EXPLAIN ANALYZE CREATE TABLE public.probe AS SELECT 1 AS n' AS q",
        "SELECT 'WITH d AS (DELETE FROM relay.devices RETURNING 1) SELECT * FROM d'",
        "SELECT $q$ EXPLAIN ANALYZE SELECT * INTO t FROM relay.devices $q$",
        "SELECT 1 -- EXPLAIN ANALYZE CREATE TABLE t AS SELECT 1",
        "SELECT /* WITH d AS (DELETE FROM t) */ 1",
        "SELECT has_function_privilege('relay_maintenance', 'pg_ls_dir(text)', 'EXECUTE')",
        "SELECT relay.prepare_leaf($1,$2,$3,$4)",
        "SELECT lanname, full_page_writes, do_x, explain_y FROM pg_language",
        "WITH all_objects AS (SELECT 1 AS a), paths AS (SELECT 2 AS b) SELECT a, b FROM all_objects, paths",
        "WITH expected(nsp, rel) AS (VALUES ('relay', 'devices')) SELECT * FROM expected",
        "SELECT k.num FROM unnest(ARRAY[1,2]) WITH ORDINALITY k(num, ord)",
        "CREATE TABLE relay.custody_s1 (seq bigint NOT NULL) WITH (autovacuum_enabled=false, fillfactor='100')",
        "GRANT SELECT, INSERT, UPDATE, DELETE ON relay.devices TO relay_serving",
        "GRANT UPDATE (active) ON relay.devices TO relay_serving",
        "GRANT EXECUTE ON FUNCTION relay.schema_bad() TO relay_serving",
        "REVOKE EXECUTE ON FUNCTION relay.schema_bad() FROM PUBLIC",
        "VACUUM (INDEX_CLEANUP ON, TRUNCATE ON) relay.replay",
        "VACUUM (TRUNCATE OFF, FREEZE) pg_catalog.\"pg_class\"",
        "VACUUM (FREEZE, SKIP_DATABASE_STATS) relay.custody_s0, relay.custody_s1",
        "INSERT INTO relay_maint.map_a SELECT 1, 2 FROM (SELECT 1) s",
        "INSERT INTO relay.devices (a, b) VALUES ($1, $2)",
        "DELETE FROM relay.replay WHERE id IN (SELECT id FROM relay.replay LIMIT 1)",
        "UPDATE relay.devices SET active = (SELECT true) WHERE a = $1",
        "ALTER TABLE relay.custody_s1 ALTER COLUMN seq SET STATISTICS 0; SELECT format_type(1, NULL)",
        "CREATE TABLE x (a int REFERENCES y (id) ON DELETE CASCADE ON UPDATE CASCADE)",
    ] {
        assert!(!refused(text), "{text:?}");
    }
}

#[test]
fn sols_explain_create_table_as_never_reaches_the_server() {
    // F2e live fixture: on a clone, both measured EXPLAIN forms are refused through Db and Tx before anything is
    // sent, and no relation appears. The raw-client control shows PostgreSQL 18.6 does execute this text.
    let c = support::Cluster::initialized();
    let mut raw = c.sql("postgres");
    let forms = [
        (
            "probe",
            "EXPLAIN ANALYZE CREATE TABLE public.probe AS SELECT 1 AS n;",
        ),
        (
            "probe2",
            "EXPLAIN (ANALYZE true) CREATE TABLE public.probe2 AS SELECT 1 AS n;",
        ),
    ];
    let exists = |raw: &mut postgres::Client, name: &str| -> bool {
        raw.query_one("SELECT to_regclass('public.' || $1) IS NOT NULL", &[&name])
            .unwrap()
            .get(0)
    };
    {
        let mut db = sigrelay_relay_postgres::sql::Db::borrow(&mut raw);
        for (_, text) in forms {
            assert!(matches!(db.run(text), Err(SqlError::Refused(UNREGISTERED))));
            assert!(matches!(
                db.exec(text, &[]),
                Err(SqlError::Refused(UNREGISTERED))
            ));
            assert!(matches!(
                db.rows(text, &[]),
                Err(SqlError::Refused(UNREGISTERED))
            ));
            let mut tx = db.transaction().unwrap();
            assert!(matches!(tx.run(text), Err(SqlError::Refused(UNREGISTERED))));
            assert!(matches!(
                tx.maybe(text, &[]),
                Err(SqlError::Refused(UNREGISTERED))
            ));
            tx.commit().unwrap();
        }
    }
    for (name, _) in forms {
        assert!(!exists(&mut raw, name), "{name} was never created");
    }
    raw.batch_execute("EXPLAIN ANALYZE CREATE TABLE public.probe_control AS SELECT 1 AS n")
        .unwrap();
    assert!(
        exists(&mut raw, "probe_control"),
        "control: the server executes EXPLAIN ANALYZE CREATE TABLE AS"
    );
}

fn filenode(raw: &mut postgres::Client, of: &str) -> i64 {
    raw.query_one(of, &[]).unwrap().get(0)
}
const DEVICES_HEAP: &str = "SELECT pg_relation_filenode('relay.devices')::int8";
const DEVICES_KEY: &str =
    "SELECT pg_relation_filenode(indexrelid)::int8 FROM pg_index WHERE indrelid='relay.devices'::regclass";

#[test]
fn fresh_c4a_01_quoted_full_option_never_reaches_the_server() {
    // the independent reviewer's probe: PostgreSQL accepts quoted VACUUM option names, so `VACUUM ("full")` is a real FULL rewrite.
    // Unregistered, it is refused before sending, in every spelling; the relfilenode does not change.
    let c = support::Cluster::initialized();
    let mut raw = c.sql("postgres");
    let before = filenode(&mut raw, DEVICES_HEAP);
    let forms = [
        "VACUUM (\"full\") relay.devices",
        "VACUUM (\"full\", INDEX_CLEANUP ON) relay.devices",
        "VACUUM (U&\"\\0066ull\") relay.devices",
        "VACUUM (U&\"!0066ull\" UESCAPE '!') relay.devices",
    ];
    {
        let mut db = sigrelay_relay_postgres::sql::Db::borrow(&mut raw);
        for text in forms {
            assert!(
                matches!(db.run(text), Err(SqlError::Refused(UNREGISTERED))),
                "{text:?}"
            );
            let mut tx = db.transaction().unwrap();
            assert!(matches!(tx.run(text), Err(SqlError::Refused(UNREGISTERED))));
            tx.commit().unwrap();
        }
    }
    assert_eq!(filenode(&mut raw, DEVICES_HEAP), before, "no rewrite ran");
    // Control: the raw server session executes the quoted form as FULL.
    raw.batch_execute(forms[0]).unwrap();
    assert_ne!(
        filenode(&mut raw, DEVICES_HEAP),
        before,
        "control: quoted \"full\" rewrites"
    );
}

#[test]
fn fresh_c4a_02_setting_changes_and_the_hidden_reindex_never_reach_the_server() {
    // the independent reviewer's probe: with standard_conforming_strings off, `'\\'` ends a string elsewhere and hides a REINDEX from
    // any lexer that assumes the setting. Every setting change and the probe text are unregistered: refused before
    // sending, on Db and in a transaction, in separate calls and as set_config; the setting and the key stay put.
    let c = support::Cluster::initialized();
    let mut raw = c.sql("postgres");
    let key = filenode(&mut raw, DEVICES_KEY);
    let probe = "SELECT '\\'; SELECT '; REINDEX TABLE relay.devices; -- '";
    {
        let mut db = sigrelay_relay_postgres::sql::Db::borrow(&mut raw);
        for text in [
            "SET standard_conforming_strings=off",
            "SET SESSION standard_conforming_strings TO off",
            "RESET standard_conforming_strings",
            "SELECT set_config('standard_conforming_strings','off',false)",
            probe,
        ] {
            assert!(
                matches!(db.run(text), Err(SqlError::Refused(UNREGISTERED))),
                "{text:?}"
            );
            assert!(matches!(
                db.rows(text, &[]),
                Err(SqlError::Refused(UNREGISTERED))
            ));
        }
        let mut tx = db.transaction().unwrap();
        for text in [
            "SET LOCAL standard_conforming_strings=off",
            "SELECT set_config('standard_conforming_strings','off',true)",
            probe,
        ] {
            assert!(
                matches!(tx.run(text), Err(SqlError::Refused(UNREGISTERED))),
                "{text:?}"
            );
        }
        tx.commit().unwrap();
        // Normal-setting control: a registered statement runs on the same session.
        let pid: i32 = db.row("SELECT pg_backend_pid()", &[]).unwrap().get(0);
        assert!(pid > 0);
    }
    let setting: String = raw
        .query_one("SHOW standard_conforming_strings", &[])
        .unwrap()
        .get(0);
    assert_eq!(setting, "on");
    assert_eq!(filenode(&mut raw, DEVICES_KEY), key, "no REINDEX ran");
    // Control: on the raw session, the SET followed by the probe text does execute the hidden REINDEX.
    raw.batch_execute("SET standard_conforming_strings=off")
        .unwrap();
    raw.batch_execute(probe).unwrap();
    raw.batch_execute("RESET standard_conforming_strings")
        .unwrap();
    assert_ne!(
        filenode(&mut raw, DEVICES_KEY),
        key,
        "control: the hidden REINDEX runs"
    );
}

#[test]
fn laundered_texts_run_only_if_they_equal_a_registered_statement() {
    // A leaked copy of a registered statement's bytes is that statement; a leaked unregistered text is refused.
    let c = support::Cluster::initialized();
    let mut raw = c.sql("postgres");
    let mut db = sigrelay_relay_postgres::sql::Db::borrow(&mut raw);
    let registered: &'static str =
        Box::leak(format!("{}{}", "SELECT pg_", "backend_pid()").into_boxed_str());
    assert!(db.row(registered, &[]).is_ok());
    let unregistered: &'static str =
        Box::leak(format!("{}{}", "SELECT pg_", "backend_pid() ").into_boxed_str());
    assert!(matches!(
        db.row(unregistered, &[]),
        Err(SqlError::Refused(UNREGISTERED))
    ));
    let dynamic = String::from("SELECT 1");
    assert!(matches!(
        db.run(dynamic.as_str()),
        Err(SqlError::Refused(UNREGISTERED))
    ));
    let unregistered_file = include_str!("../../backend-horizons.sql");
    assert!(matches!(
        db.run(unregistered_file),
        Err(SqlError::Refused(UNREGISTERED))
    ));
}

#[test]
fn parser_relevant_settings_stay_at_their_asserted_values_after_a_maintenance_cycle() {
    // Every registered statement of a round ran on this maintenance session (startup's round and a tick's round with
    // a labelled round period of 0, META042 C5a); the parser-relevant settings asserted at connect still hold.
    let c = support::Cluster::initialized();
    let mut store = c.store("postgres", support::fixed());
    let mut m = Maintenance::with_config(sigrelay_relay_postgres::custody::Config {
        round_ms: 0,
        ..Default::default()
    });
    m.startup(&mut store).unwrap();
    m.tick(&mut store).unwrap();
    assert!(m.pool_stats().rounds >= 2, "both cycles ran a round");
    store.assert_session_settings().unwrap();
    let mut raw = c.sql("postgres");
    sigrelay_relay_postgres::maintenance::assert_settings(&mut raw).unwrap();
    // Negative control: a changed parser setting on a session fails the same assertion.
    raw.batch_execute("SET standard_conforming_strings=off")
        .unwrap();
    assert!(sigrelay_relay_postgres::maintenance::assert_settings(&mut raw).is_err());
}

#[test]
fn the_gate_flags_sols_probe_forms_and_every_setting_change_and_admission_refuses_them() {
    // C4a r7: the test-time gate's new forms (FRESH-C4A-01 and -02 and every way to change a setting), each also
    // refused at runtime because it is unregistered.
    for (text, finding) in [
        ("VACUUM (\"full\") relay.devices", "quoted_option"),
        (
            "VACUUM (\"FULL\", INDEX_CLEANUP ON) relay.devices",
            "quoted_option",
        ),
        (
            "vacuum (freeze, \"full\") relay.custody_s0",
            "quoted_option",
        ),
        ("ANALYZE (\"verbose\") relay.devices", "quoted_option"),
        ("VACUUM (U&\"\\0066ull\") relay.devices", "unicode_escape"),
        ("SELECT U&'\\0041'", "unicode_escape"),
        ("SET standard_conforming_strings=off", "session_setting"),
        (
            "SET SESSION standard_conforming_strings TO off",
            "session_setting",
        ),
        (
            "SELECT 1; SET LOCAL backslash_quote = on",
            "session_setting",
        ),
        (
            "SELECT set_config('standard_conforming_strings','off',false)",
            "session_setting",
        ),
        ("RESET ALL", "session_setting"),
        (
            "ALTER ROLE relay_maintenance SET standard_conforming_strings = off",
            "session_setting",
        ),
        (
            "ALTER DATABASE postgres SET search_path = public",
            "session_setting",
        ),
        (
            "ALTER SYSTEM SET standard_conforming_strings = off",
            "session_setting",
        ),
        ("DISCARD ALL", "session_setting"),
        (
            "SELECT '\\'; SELECT '; REINDEX TABLE relay.devices; -- '",
            "backslash_string",
        ),
        ("SELECT E'\\x01'", "escape_string"),
    ] {
        assert!(
            matches!(lint(text), Err(SqlError::Refused(f)) if f == finding),
            "{text:?}: {:?}",
            lint(text)
        );
        assert!(unregistered(text), "{text:?}");
    }
}

#[test]
fn keyword_named_parts_in_builder_templates_stay_identifiers() {
    // Builder parts are always quoted identifiers at relation or column positions, never in an option list: a part
    // spelled like a keyword is harmless there (the gate passes it), unlike a quoted option.
    use sigrelay_relay_postgres::sql::{catalog_vacuum, statistics_zero};
    let names: Vec<String> = ["pg_class", "full", "truncate", "freeze"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let rendered = [
        catalog_vacuum(&names).unwrap(),
        statistics_zero("relay.devices", "full").unwrap(),
        statistics_zero("relay_maint.map_a", "truncate").unwrap(),
        statistics_zero("relay_maint.h_replay", "select").unwrap(),
    ];
    for sql in &rendered {
        assert!(lint(sql.as_str()).is_ok(), "{:?}", sql.as_str());
    }
    assert!(lint("VACUUM (FREEZE, INDEX_CLEANUP ON, TRUNCATE OFF) pg_catalog.\"full\"").is_ok());
}
