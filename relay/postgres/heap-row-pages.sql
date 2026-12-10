-- Bootstrap-superuser owned (META-042 catalog design 3.1). Reads only the recorded heap-row pages of pg_class's
-- current file (the page rows of the map pair) and returns only page header fields and the raw line-pointer
-- array, never tuple bytes. No caller-selected relation, page, path or SQL. Little-endian page layout.
CREATE FUNCTION public.relay_heap_row_pages()
RETURNS TABLE(blkno integer, pd_lower integer, pd_upper integer, pd_special integer, pd_pagesize_version integer, pd_prune_xid bigint, line_pointers bytea)
LANGUAGE plpgsql SECURITY DEFINER SET search_path=pg_catalog,pg_temp AS $f$
DECLARE
 path text := pg_relation_filepath('pg_catalog.pg_class'::regclass);
 page bytea;
BEGIN
 FOR blkno IN SELECT DISTINCT m.id FROM (SELECT a.kind, a.id FROM relay_maint.map_a a UNION ALL SELECT b.kind, b.id FROM relay_maint.map_b b) m WHERE m.kind = 2 ORDER BY 1 LOOP
  IF blkno < 0 OR blkno >= 131072 THEN
   RAISE EXCEPTION 'heap-row page outside the first segment';
  END IF;
  page := pg_read_binary_file(path, blkno::bigint * 8192, 8192, false);
  IF length(page) <> 8192 THEN
   RAISE EXCEPTION 'short heap-row page';
  END IF;
  pd_lower := get_byte(page, 12) | (get_byte(page, 13) << 8);
  pd_upper := get_byte(page, 14) | (get_byte(page, 15) << 8);
  pd_special := get_byte(page, 16) | (get_byte(page, 17) << 8);
  pd_pagesize_version := get_byte(page, 18) | (get_byte(page, 19) << 8);
  pd_prune_xid := get_byte(page, 20)::bigint | (get_byte(page, 21)::bigint << 8) | (get_byte(page, 22)::bigint << 16) | (get_byte(page, 23)::bigint << 24);
  IF pd_lower < 24 OR pd_lower > pd_upper OR pd_upper > pd_special OR pd_special > 8192 OR (pd_lower - 24) % 4 <> 0 THEN
   RAISE EXCEPTION 'heap-row page header out of range';
  END IF;
  line_pointers := substring(page FROM 25 FOR pd_lower - 24);
  RETURN NEXT;
 END LOOP;
END $f$;
REVOKE ALL ON FUNCTION public.relay_heap_row_pages() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.relay_heap_row_pages() TO relay_maintenance;
