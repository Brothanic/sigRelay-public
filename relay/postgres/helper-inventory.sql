SELECT n.nspname,p.proname,p.prosrc,p.prosecdef,p.proconfig,
 p.proowner=CASE WHEN n.nspname='public' THEN (SELECT datdba FROM pg_database WHERE datname='postgres') ELSE 'relay_maintenance'::regrole END,
 EXISTS(SELECT 1 FROM aclexplode(coalesce(p.proacl,acldefault('f',p.proowner))) a WHERE a.grantee=0 AND a.privilege_type='EXECUTE'),
 pg_get_function_identity_arguments(p.oid),coalesce(pg_get_function_result(p.oid),''), p.prokind IN ('f','p') AND NOT p.proleakproof AND NOT p.proisstrict AND p.pronargdefaults=0, has_function_privilege('relay_maintenance',p.oid,'EXECUTE'), has_function_privilege('relay_serving',p.oid,'EXECUTE'), (SELECT lanname FROM pg_language WHERE oid=p.prolang), p.prokind::text FROM pg_proc p JOIN pg_namespace n ON n.oid=p.pronamespace
 WHERE n.nspname IN ('public','relay','relay_maint')
