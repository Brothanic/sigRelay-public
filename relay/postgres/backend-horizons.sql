-- Bootstrap-superuser owned; no caller-selected roles, SQL or query text.
-- Rows: every backend of this database, relay sessions, and the cluster-wide
-- autovacuum and logical-replication processes (catalog design r3 3.5).
-- (pid, backend_start) identifies one backend incarnation: a reused pid normally
-- has a different backend_start, except after a wall-clock rollback.
CREATE FUNCTION public.relay_backend_horizons()
RETURNS TABLE(pid integer, role name, backend_type text, state text, in_xact boolean, backend_xid xid, backend_xmin xid, backend_start timestamptz)
LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $f$
BEGIN
 PERFORM pg_stat_clear_snapshot();
 IF EXISTS (SELECT 1 FROM pg_stat_activity a
            WHERE a.pid IS NULL OR a.backend_type IS NULL OR a.backend_start IS NULL
               OR (a.usename IN ('relay_serving','relay_maintenance') AND a.state IS NULL)) THEN
  RAISE EXCEPTION 'backend observation unavailable';
 END IF;
 RETURN QUERY SELECT a.pid,a.usename,a.backend_type,a.state,a.xact_start IS NOT NULL,a.backend_xid,a.backend_xmin,a.backend_start
 FROM pg_stat_activity a
 WHERE a.datname = current_database()
    OR a.usename IN ('relay_serving','relay_maintenance')
    OR a.backend_type LIKE 'autovacuum%'
    OR a.backend_type LIKE 'logical replication%';
END $f$;
REVOKE ALL ON FUNCTION public.relay_backend_horizons() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.relay_backend_horizons() TO relay_maintenance;
