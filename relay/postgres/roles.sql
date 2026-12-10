DO $f$ BEGIN EXECUTE format('REVOKE TEMPORARY ON DATABASE %I FROM PUBLIC, relay_serving', current_database()); END
$f$;
-- Fixed maintenance-owned helpers. No arbitrary SQL, paths or client identity.
CREATE FUNCTION relay.schema_bad() RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog, pg_temp
AS $f$
 WITH rel AS (
  SELECT c.oid, c.relname, c.relkind, c.reltoastrelid, c.reloptions,
   c.relnamespace='relay'::regnamespace AND c.relkind='r' AND c.relname ~ '^custody_s(0|[1-9][0-9]*)$' AS slot
  FROM pg_class c WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace)
 ), idx AS (
  SELECT x.indexrelid, ic.reloptions FROM pg_index x JOIN rel t ON t.oid=x.indrelid JOIN pg_class ic ON ic.oid=x.indexrelid
 )
 SELECT EXISTS(SELECT 1 FROM pg_attribute a JOIN rel c ON c.oid=a.attrelid WHERE c.relkind='r' AND a.attnum>0 AND NOT a.attisdropped AND (a.attstattarget IS DISTINCT FROM 0 OR (a.attlen=-1 AND a.attstorage<>'p')))
 -- Final inventory (META-042 design 3.9, from C4b): every relation is a PLAIN heap with no TOAST and exactly the
 -- recorded (padded) reloptions, or its one padded primary or unique key; nothing is partitioned.
 OR EXISTS(SELECT 1 FROM rel c WHERE c.relkind='r' AND c.reltoastrelid<>0)
 OR EXISTS(SELECT 1 FROM rel c WHERE c.relkind='r' AND c.reloptions IS DISTINCT FROM CASE WHEN c.slot THEN ARRAY['autovacuum_enabled=false'] ELSE ARRAY['autovacuum_enabled=false','fillfactor='||repeat(' ',128)||'100'] END)
 OR EXISTS(SELECT 1 FROM idx WHERE idx.reloptions IS DISTINCT FROM ARRAY['fillfactor='||repeat(' ',128)||'90'])
 OR EXISTS(SELECT 1 FROM pg_statistic s JOIN pg_class c ON c.oid=s.starelid WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace))
 OR EXISTS(SELECT 1 FROM pg_statistic_ext)
 OR EXISTS(SELECT 1 FROM pg_index i JOIN pg_class c ON c.oid=i.indrelid WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace) AND (i.indexprs IS NOT NULL OR i.indpred IS NOT NULL))
 OR EXISTS(SELECT 1 FROM pg_index i JOIN pg_class c ON c.oid=i.indrelid WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace) AND NOT EXISTS(SELECT 1 FROM pg_constraint k WHERE k.conindid=i.indexrelid AND k.conrelid=i.indrelid AND k.contype IN ('p','u')))
 OR EXISTS(SELECT 1 FROM pg_class c WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace) AND (c.relpersistence <> 'p' OR c.relowner <> 'relay_maintenance'::regrole OR c.relkind NOT IN ('r','i') OR c.relrowsecurity OR c.relforcerowsecurity))
 OR EXISTS(SELECT 1 FROM pg_trigger t JOIN pg_class c ON c.oid=t.tgrelid WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace))
 OR EXISTS(SELECT 1 FROM pg_rewrite r JOIN pg_class c ON c.oid=r.ev_class WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace))
 OR EXISTS(SELECT 1 FROM pg_policy p JOIN pg_class c ON c.oid=p.polrelid WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace))
 OR EXISTS(SELECT 1 FROM pg_constraint k JOIN pg_class c ON c.oid=k.conrelid WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace) AND k.contype='f')
$f$;
REVOKE ALL ON FUNCTION relay.schema_bad() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION relay.schema_bad() TO relay_serving;
-- META042 C5b: the fixed XID burn (catalog design 3.4), maintenance-owned and executable by maintenance only. Each
-- iteration is one XID-only top-level transaction; it stops once the observed next XID reaches `target` or after
-- `cap` iterations. No SQL text, relation or role input. Transaction control rules out SECURITY DEFINER and SET
-- clauses, so every name is schema-qualified.
CREATE PROCEDURE relay.relay_burn(target bigint, cap bigint)
LANGUAGE plpgsql
AS $f$
DECLARE
 i bigint := 0;
BEGIN
 WHILE i < cap AND pg_catalog.pg_snapshot_xmax(pg_catalog.pg_current_snapshot())::pg_catalog.text::pg_catalog.int8 < target LOOP
  PERFORM pg_catalog.pg_current_xact_id();
  COMMIT;
  i := i + 1;
 END LOOP;
END
$f$;
REVOKE ALL ON PROCEDURE relay.relay_burn(bigint, bigint) FROM PUBLIC;

GRANT USAGE ON SCHEMA relay TO relay_serving;
-- The existing table reads cover enrollment and grant identity. Neither is writable by serving.
GRANT SELECT ON relay.directions,relay.devices,relay.entitlements,relay.replay,relay.bootstrap_releases TO relay_serving;
GRANT UPDATE(seq,ordinal) ON relay.directions TO relay_serving;
GRANT UPDATE(cursor_seq,cursor_ordinal) ON relay.entitlements TO relay_serving;
GRANT INSERT ON relay.replay TO relay_serving;
GRANT DELETE ON relay.replay TO relay_serving;
