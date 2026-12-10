SELECT
 EXISTS(SELECT 1 FROM pg_namespace WHERE nspname IN ('relay','relay_maint') AND nspowner <> 'relay_maintenance'::regrole)
 OR has_schema_privilege('relay_serving','relay_maint','USAGE')
 OR has_schema_privilege('relay_serving','relay_maint','CREATE')
 OR has_table_privilege('relay_serving',to_regclass('relay.bootstrap_releases'),'SELECT') IS DISTINCT FROM true
 -- Pin the I7 CHECK expressions as deparsed by the pinned engine. A nullable end
 -- passes the horizon test until every entitled contribution is accounted for.
 OR EXISTS(
  WITH expected(expr) AS (VALUES ('(octet_length(queue0) = 32)'), ('(octet_length(queue1) = 32)'),
   ('(queue0 <> queue1)'), ('(seq0 > 0)'), ('(seq1 > 0)'), ('(octet_length(marker0) = 132)'),
   ('(octet_length(marker1) = 132)'), ('(octet_length(item) = 4949)'), ('(released_at >= 0)'),
   ('(((retain_through - released_at) / 86400000) >= 31)')),
  actual AS (SELECT pg_get_expr(conbin,conrelid) AS expr FROM pg_constraint
   WHERE conrelid=to_regclass('relay.bootstrap_releases') AND contype='c' AND convalidated AND conenforced)
  (TABLE expected EXCEPT ALL TABLE actual) UNION ALL (TABLE actual EXCEPT ALL TABLE expected))
 -- Final inventory (META-042 design 3.9, from C4b): the mutable tables and the pool slots, and in relay_maint
 -- exactly the holding tables, the two metadata pairs and the map pairs' keys. No partitioned or TOAST relation.
 OR EXISTS(SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
   WHERE (n.nspname='relay' AND c.relkind IN ('r','p','t') AND c.relname NOT IN ('devices','directions','entitlements','replay','bootstrap_releases') AND c.relname !~ '^custody_s(0|[1-9][0-9]*)$')
   OR (n.nspname='relay_maint' AND NOT (c.relkind='r' AND c.relname IN ('h_devices','h_directions','h_entitlements','h_replay','h_bootstrap_releases','round_a','round_b','map_a','map_b'))
       AND NOT (c.relkind='i' AND c.relname IN ('map_a_pkey','map_b_pkey'))))
 -- Types: only row and array types of relay relations, and exactly the three fixed domains with their checks.
 OR EXISTS(SELECT 1 FROM pg_type t WHERE t.typnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace) AND NOT (
   (t.typtype='c' AND EXISTS(SELECT 1 FROM pg_class c WHERE c.oid=t.typrelid AND c.reltype=t.oid AND c.relnamespace=t.typnamespace))
   OR (t.typtype='b' AND t.typcategory='A' AND EXISTS(SELECT 1 FROM pg_type e WHERE e.oid=t.typelem AND e.typarray=t.oid AND e.typnamespace=t.typnamespace))
   OR (t.typtype='d' AND t.typnamespace='relay'::regnamespace AND NOT t.typnotnull AND t.typdefaultbin IS NULL AND t.typdefault IS NULL
       AND ((t.typname='part_t' AND t.typbasetype='int2'::regtype) OR (t.typname='nparts_t' AND t.typbasetype='int2'::regtype) OR (t.typname='chunk_t' AND t.typbasetype='bytea'::regtype)))))
 OR (SELECT count(*) FROM pg_type WHERE typtype='d' AND typnamespace='relay'::regnamespace) <> 3
 OR (SELECT count(*) FROM pg_constraint k JOIN pg_type t ON t.oid=k.contypid WHERE t.typnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace)) <> 3
 OR EXISTS(SELECT 1 FROM pg_constraint k JOIN pg_type t ON t.oid=k.contypid WHERE t.typnamespace='relay'::regnamespace AND (k.contype<>'c' OR NOT k.convalidated OR pg_get_constraintdef(k.oid) IS DISTINCT FROM
   CASE t.typname WHEN 'part_t' THEN 'CHECK (((VALUE >= 0) AND (VALUE <= 2)))' WHEN 'nparts_t' THEN 'CHECK (((VALUE >= 1) AND (VALUE <= 3)))'
   WHEN 'chunk_t' THEN 'CHECK (((octet_length(VALUE) >= 1) AND (octet_length(VALUE) <= 8000)))' END))
 -- META042-C4A-SOL-01: every pool table other than the slots exists with exactly its fixed column signature (order,
 -- type, nullability) and exactly its fixed keys, on both sides of each pair whether a side is empty or not.
 OR EXISTS(
  WITH expected(nsp, rel, cols, keys) AS (VALUES
   ('relay','directions','route bytea,queue bytea,sender bytea,recipient bytea,seq bigint,ordinal bigint,retention bigint,eligible boolean,context bytea,item bytea,key_id bytea,k0 bigint,k1 bigint,direction integer,mirror_queue bytea null','directions_pkey p (route);directions_queue_key u (queue)'),
   ('relay','devices','device bytea,account bytea,generation bigint,enabled boolean,messaging boolean,enrollment bytea','devices_pkey p (device)'),
   ('relay','entitlements','device bytea,queue bytea,enrolled bigint,cursor_seq bigint,cursor_ordinal bigint,grant_id bytea','entitlements_pkey p (device,queue)'),
   ('relay','bootstrap_releases','queue0 bytea,seq0 bigint,marker0 bytea,queue1 bytea,seq1 bigint,marker1 bytea,item bytea,released_at bigint,retain_through bigint null','bootstrap_releases_pkey p (queue0,seq0);bootstrap_releases_reverse_key u (queue1,seq1)'),
   ('relay','replay','route bytea,logical bytea,seq bigint,ordinal bigint,deadline bigint,expires bigint','replay_pkey p (route,logical)'),
   ('relay_maint','h_directions','route bytea,queue bytea,sender bytea,recipient bytea,seq bigint,ordinal bigint,retention bigint,eligible boolean,context bytea,item bytea,key_id bytea,k0 bigint,k1 bigint,direction integer,mirror_queue bytea null',''),
   ('relay_maint','h_devices','device bytea,account bytea,generation bigint,enabled boolean,messaging boolean,enrollment bytea',''),
   ('relay_maint','h_entitlements','device bytea,queue bytea,enrolled bigint,cursor_seq bigint,cursor_ordinal bigint,grant_id bytea',''),
   ('relay_maint','h_bootstrap_releases','queue0 bytea,seq0 bigint,marker0 bytea,queue1 bytea,seq1 bigint,marker1 bytea,item bytea,released_at bigint,retain_through bigint null',''),
   ('relay_maint','h_replay','route bytea,logical bytea,seq bigint,ordinal bigint,deadline bigint,expires bigint',''),
   ('relay_maint','round_a','gen bigint,seq bigint,cov_e_ms bigint,cov_boot bytea,cov_w_ms bigint,cov_t_ms bigint,cov_xid_b bigint,hw_e_ms bigint,hw_boot bytea,hw_w_ms bigint,hw_t_ms bigint,missed bigint,missed_seq bigint,clock_anomalies bigint,att_end bigint,exp_cov_t bigint,mrb_table smallint,mrb_phase smallint',''),
   ('relay_maint','round_b','gen bigint,seq bigint,cov_e_ms bigint,cov_boot bytea,cov_w_ms bigint,cov_t_ms bigint,cov_xid_b bigint,hw_e_ms bigint,hw_boot bytea,hw_w_ms bigint,hw_t_ms bigint,missed bigint,missed_seq bigint,clock_anomalies bigint,att_end bigint,exp_cov_t bigint,mrb_table smallint,mrb_phase smallint',''),
   ('relay_maint','map_a','gen bigint,kind smallint,id integer,state smallint,fifo bigint,cls smallint,win bigint,ctid_blk integer,ctid_off smallint,facts bytea','map_a_pkey p (kind,id)'),
   ('relay_maint','map_b','gen bigint,kind smallint,id integer,state smallint,fifo bigint,cls smallint,win bigint,ctid_blk integer,ctid_off smallint,facts bytea','map_b_pkey p (kind,id)')
  ), actual AS (
   SELECT n.nspname::text AS nsp, c.relname::text AS rel,
    (SELECT string_agg(a.attname::text||' '||format_type(a.atttypid,a.atttypmod)||CASE WHEN a.attnotnull THEN '' ELSE ' null' END, ',' ORDER BY a.attnum)
     FROM pg_attribute a WHERE a.attrelid=c.oid AND a.attnum>0 AND NOT a.attisdropped) AS cols,
    coalesce((SELECT string_agg(ic.relname::text||' '||CASE WHEN x.indisprimary THEN 'p' WHEN x.indisunique THEN 'u' ELSE 'i' END||' ('||
      (SELECT string_agg(ka.attname::text, ',' ORDER BY k.ord) FROM unnest(x.indkey::int2[]) WITH ORDINALITY k(num, ord) JOIN pg_attribute ka ON ka.attrelid=x.indrelid AND ka.attnum=k.num)||')', ';' ORDER BY ic.relname)
     FROM pg_index x JOIN pg_class ic ON ic.oid=x.indexrelid WHERE x.indrelid=c.oid), '') AS keys
   FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
   WHERE c.relkind='r' AND n.nspname IN ('relay','relay_maint') AND c.relname !~ '^custody_s(0|[1-9][0-9]*)$'
  )
  SELECT 1 FROM expected e WHERE NOT EXISTS(SELECT 1 FROM actual a WHERE a.nsp=e.nsp AND a.rel=e.rel
    AND a.cols IS NOT DISTINCT FROM e.cols AND a.keys IS NOT DISTINCT FROM e.keys)
  UNION ALL
  SELECT 1 FROM actual a WHERE NOT EXISTS(SELECT 1 FROM expected e WHERE a.nsp=e.nsp AND a.rel=e.rel))
