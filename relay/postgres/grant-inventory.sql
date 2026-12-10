-- Compare explicit ACLs with initdb's baseline, plus only our bootstrap grants.
-- Expand ACLs into rows so ordering and equivalent GRANT syntax do not matter.
WITH all_objects AS (
 SELECT 'pg_proc'::regclass AS classid,p.oid AS objid,0 AS subid,coalesce(p.proacl,acldefault('f',p.proowner)) AS acl,
        coalesce(i.initprivs,acldefault('f',p.proowner)) AS baseline,
        n.nspname IN ('public','relay','relay_maint') AS product_function
 FROM pg_proc p JOIN pg_namespace n ON n.oid=p.pronamespace
 LEFT JOIN pg_init_privs i ON i.classoid='pg_proc'::regclass AND i.objoid=p.oid AND i.objsubid=0 AND i.privtype='i'
 UNION ALL
 SELECT 'pg_class'::regclass,c.oid,0,coalesce(c.relacl,acldefault(CASE WHEN c.relkind='S' THEN 's'::"char" ELSE 'r'::"char" END,c.relowner)),coalesce(i.initprivs,acldefault(CASE WHEN c.relkind='S' THEN 's'::"char" ELSE 'r'::"char" END,c.relowner)),false
 FROM pg_class c
 LEFT JOIN pg_init_privs i ON i.classoid='pg_class'::regclass AND i.objoid=c.oid AND i.objsubid=0 AND i.privtype='i'
 UNION ALL
 SELECT 'pg_class'::regclass,a.attrelid,a.attnum,coalesce(a.attacl,'{}'::aclitem[]),coalesce(i.initprivs,'{}'::aclitem[]),false
 FROM pg_attribute a
 LEFT JOIN pg_init_privs i ON i.classoid='pg_class'::regclass AND i.objoid=a.attrelid AND i.objsubid=a.attnum AND i.privtype='i'
 WHERE a.attnum>0 AND NOT a.attisdropped
 -- META042-C1-N1: namespace, database, type and language ACLs against the same baseline.
 UNION ALL
 SELECT 'pg_namespace'::regclass,n.oid,0,coalesce(n.nspacl,acldefault('n',n.nspowner)),coalesce(i.initprivs,acldefault('n',n.nspowner)),false
 FROM pg_namespace n
 LEFT JOIN pg_init_privs i ON i.classoid='pg_namespace'::regclass AND i.objoid=n.oid AND i.objsubid=0 AND i.privtype='i'
 UNION ALL
 SELECT 'pg_database'::regclass,d.oid,0,coalesce(d.datacl,acldefault('d',d.datdba)),acldefault('d',d.datdba),false
 FROM pg_database d
 UNION ALL
 SELECT 'pg_type'::regclass,t.oid,0,coalesce(t.typacl,acldefault('T',t.typowner)),coalesce(i.initprivs,acldefault('T',t.typowner)),false
 FROM pg_type t
 LEFT JOIN pg_init_privs i ON i.classoid='pg_type'::regclass AND i.objoid=t.oid AND i.objsubid=0 AND i.privtype='i'
 UNION ALL
 SELECT 'pg_language'::regclass,l.oid,0,coalesce(l.lanacl,acldefault('l',l.lanowner)),coalesce(i.initprivs,acldefault('l',l.lanowner)),false
 FROM pg_language l
 LEFT JOIN pg_init_privs i ON i.classoid='pg_language'::regclass AND i.objoid=l.oid AND i.objsubid=0 AND i.privtype='i'
), objects AS (
 -- An object whose ACL equals its baseline adds nothing beyond the baseline (product functions excepted, whose
 -- PUBLIC default is refused); skipping them keeps this in memory at the pool's catalog size.
 SELECT * FROM all_objects o WHERE o.acl IS DISTINCT FROM o.baseline OR o.product_function
), actual AS (
 SELECT o.classid,o.objid,o.subid,a.grantee,a.privilege_type,a.is_grantable
 FROM objects o CROSS JOIN LATERAL aclexplode(CASE WHEN cardinality(o.acl)>0 THEN o.acl END) a
), expected AS (
 SELECT o.classid,o.objid,o.subid,a.grantee,a.privilege_type,a.is_grantable
 FROM objects o CROSS JOIN LATERAL aclexplode(CASE WHEN cardinality(o.baseline)>0 THEN o.baseline END) a
 WHERE NOT (o.product_function AND a.grantee=0)
 UNION ALL
 SELECT 'pg_proc'::regclass,p.oid,0,'relay_maintenance'::regrole,'EXECUTE',false
 FROM pg_proc p WHERE p.oid IN ('pg_switch_wal()'::regprocedure,'pg_ls_dir(text)'::regprocedure,'pg_stat_file(text)'::regprocedure)
 UNION ALL
 SELECT 'pg_proc'::regclass,p.oid,0,r.oid,'EXECUTE',false
 FROM pg_proc p JOIN pg_namespace n ON n.oid=p.pronamespace CROSS JOIN pg_roles r
 WHERE (n.nspname='public' AND p.proname IN ('relay_passwords_present','relay_preload') AND r.rolname IN ('relay_serving','relay_maintenance'))
 OR (n.nspname='public' AND p.proname IN ('relay_backend_horizons','relay_heap_row_pages') AND r.rolname='relay_maintenance')
 OR (n.nspname='relay' AND p.proname='schema_bad' AND r.rolname='relay_serving')
 UNION ALL
 -- initdb loads information_schema after it records pg_init_privs. These
 -- pinned-engine objects (below FirstNormalObjectId) grant PUBLIC SELECT.
 SELECT 'pg_class'::regclass,c.oid,0,0::oid,'SELECT',false
 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
 WHERE n.nspname='information_schema' AND c.oid<16384 AND c.relkind IN ('r','v')
 UNION ALL
 SELECT 'pg_class'::regclass,'pg_statistic'::regclass,0,'relay_maintenance'::regrole,'SELECT',false
 UNION ALL
 SELECT 'pg_namespace'::regclass,'public'::regnamespace,0,'relay_maintenance'::regrole,'CREATE',false
 UNION ALL
 SELECT 'pg_namespace'::regclass,n.oid,0,'relay_serving'::regrole,'USAGE',false FROM pg_namespace n WHERE n.nspname='relay'
 UNION ALL
 SELECT 'pg_database'::regclass,d.oid,0,'relay_maintenance'::regrole,'CREATE',false FROM pg_database d WHERE d.datname='postgres'
 UNION ALL
 -- Like its relations (below), initdb grants PUBLIC USAGE on information_schema after recording pg_init_privs.
 SELECT 'pg_namespace'::regclass,n.oid,0,0::oid,'USAGE',false FROM pg_namespace n WHERE n.nspname='information_schema' AND n.oid<16384
 UNION ALL
 SELECT 'pg_class'::regclass,c.oid,0,'relay_serving'::regrole,v.privilege,false
 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
 -- The table-level reads cover enrollment and grant_id; no column-specific write is expected for either.
 CROSS JOIN (VALUES ('SELECT'),('INSERT'),('DELETE')) v(privilege)
 WHERE n.nspname='relay' AND
 ((v.privilege='SELECT' AND c.relname IN ('directions','devices','entitlements','replay','bootstrap_releases'))
 OR (v.privilege='INSERT' AND c.relname='replay')
 OR (v.privilege='DELETE' AND c.relname='replay')
 -- META-042 C4b: every slot carries SELECT and INSERT from its CREATE (default privileges, design 3.1).
 OR (v.privilege IN ('SELECT','INSERT') AND c.relkind='r' AND c.relname ~ '^custody_s(0|[1-9][0-9]*)$'))
 UNION ALL
 SELECT 'pg_class'::regclass,c.oid,a.attnum,'relay_serving'::regrole,'UPDATE',false
 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace JOIN pg_attribute a ON a.attrelid=c.oid
 WHERE n.nspname='relay' AND ((c.relname='directions' AND a.attname IN ('seq','ordinal'))
 OR (c.relname='entitlements' AND a.attname IN ('cursor_seq','cursor_ordinal')))
)
SELECT EXISTS(SELECT * FROM actual EXCEPT SELECT * FROM expected)
