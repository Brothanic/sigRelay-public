-- R1a pool inventory (META-042 catalog design 3.1, 3.9): exactly P slot tables custody_s0 .. custody_s(P-1),
-- each with the fixed columns ($2), reloptions, no TOAST, and one padded primary key (queue, seq, part).
WITH s AS (
 SELECT c.oid, c.relname, substring(c.relname FROM 10)::int AS i, c.reloptions, c.reltoastrelid, c.relhasindex
 FROM pg_class c WHERE c.relnamespace='relay'::regnamespace AND c.relkind='r' AND c.relname ~ '^custody_s(0|[1-9][0-9]*)$'
)
SELECT (SELECT count(*) FROM s) <> $1::int8 OR (SELECT max(i) FROM s)::int8 IS DISTINCT FROM $1::int8-1
 OR EXISTS(SELECT 1 FROM s WHERE s.reloptions IS DISTINCT FROM ARRAY['autovacuum_enabled=false'] OR s.reltoastrelid <> 0 OR NOT s.relhasindex
  OR (SELECT string_agg(a.attname||' '||format_type(a.atttypid,a.atttypmod)||' '||a.attstorage::text||' '||a.attnotnull::text, ',' ORDER BY a.attnum)
      FROM pg_attribute a WHERE a.attrelid=s.oid AND a.attnum>0 AND NOT a.attisdropped) IS DISTINCT FROM $2::text
  OR (SELECT count(*) FROM pg_index x WHERE x.indrelid=s.oid) <> 1
  OR NOT EXISTS(SELECT 1 FROM pg_index x JOIN pg_class ic ON ic.oid=x.indexrelid JOIN pg_constraint k ON k.conindid=x.indexrelid
   WHERE x.indrelid=s.oid AND x.indisprimary AND x.indisvalid AND k.contype='p' AND ic.relname=s.relname||'_pkey'
   AND x.indkey::text='7 1 5' AND ic.reloptions=ARRAY['fillfactor='||repeat(' ',$3::int4)||'90']))
