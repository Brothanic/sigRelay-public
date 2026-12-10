SELECT
 current_database() <> 'postgres'
 OR (SELECT count(*) FROM pg_database) <> 1
 OR EXISTS(SELECT 1 FROM pg_database WHERE datname <> 'postgres' OR NOT datallowconn OR datistemplate OR datconnlimit <> -1 OR datminmxid <> '1'::xid)
 OR EXISTS(SELECT 1 FROM pg_prepared_xacts)
 OR EXISTS(SELECT 1 FROM pg_replication_slots)
 OR EXISTS(SELECT 1 FROM pg_tablespace WHERE spcname NOT IN ('pg_default','pg_global'))
 OR EXISTS(SELECT 1 FROM pg_class WHERE relpersistence='u')
 OR EXISTS(SELECT 1 FROM pg_roles WHERE rolname IN ('relay_serving','relay_maintenance') AND (rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication OR rolbypassrls OR NOT rolcanlogin OR NOT rolinherit))
 OR (SELECT count(*) FROM pg_roles WHERE rolname IN ('relay_serving','relay_maintenance')) <> 2
 OR EXISTS(SELECT 1 FROM pg_roles WHERE rolname !~ '^pg_' AND rolname NOT IN ('relay_serving','relay_maintenance') AND oid <> (SELECT datdba FROM pg_database WHERE datname='postgres'))
 OR NOT EXISTS(SELECT 1 FROM pg_roles WHERE oid=(SELECT datdba FROM pg_database WHERE datname='postgres') AND rolsuper)
 OR EXISTS(SELECT 1 FROM pg_auth_members WHERE member='relay_serving'::regrole OR (member='relay_maintenance'::regrole AND roleid NOT IN ('pg_maintain'::regrole,'pg_checkpoint'::regrole,'pg_signal_backend'::regrole)))
 OR (SELECT count(DISTINCT roleid) FROM pg_auth_members WHERE member='relay_maintenance'::regrole AND inherit_option) <> 3
 OR NOT EXISTS(SELECT 1 FROM pg_roles WHERE rolname='relay_maintenance' AND rolconfig=ARRAY['temp_file_limit=0'])
 OR EXISTS(SELECT 1 FROM pg_db_role_setting WHERE setdatabase <> 0)
 OR NOT has_function_privilege('relay_maintenance','pg_stat_file(text)','EXECUTE')
 OR NOT has_function_privilege('relay_maintenance','pg_ls_dir(text)','EXECUTE')
 OR NOT has_function_privilege('relay_maintenance','pg_switch_wal()','EXECUTE')
 OR pg_has_role('relay_maintenance','pg_read_all_stats','MEMBER')
 OR has_database_privilege('relay_serving','postgres','TEMPORARY')
 OR EXISTS(SELECT 1 FROM pg_extension WHERE extname <> 'plpgsql')
 OR EXISTS(SELECT 1 FROM pg_publication)
 OR EXISTS(SELECT 1 FROM pg_subscription)
 OR EXISTS(SELECT 1 FROM pg_foreign_table)
 OR EXISTS(SELECT 1 FROM pg_namespace WHERE nspname !~ '^pg_' AND nspname NOT IN ('public','information_schema','relay','relay_maint'))
 OR EXISTS(SELECT 1 FROM pg_class WHERE relnamespace='public'::regnamespace)
 OR EXISTS(SELECT 1 FROM pg_roles WHERE rolname='relay_serving' AND rolconfig IS NOT NULL)
 OR has_schema_privilege('relay_serving','public','CREATE')
 OR NOT has_table_privilege('relay_maintenance','pg_statistic','SELECT')
 OR EXISTS(SELECT 1 FROM pg_event_trigger)
 OR EXISTS(SELECT 1 FROM pg_largeobject_metadata)
 OR EXISTS(SELECT 1 FROM pg_foreign_data_wrapper)
 OR EXISTS(SELECT 1 FROM pg_foreign_server)
 OR EXISTS(SELECT 1 FROM pg_user_mappings)
 -- Every namespace-dependent public object must be one of the validated helpers.
 OR EXISTS(SELECT 1 FROM pg_depend d WHERE d.refclassid='pg_namespace'::regclass
   AND d.refobjid='public'::regnamespace AND NOT (d.classid='pg_proc'::regclass AND d.objid IN
     (SELECT oid FROM pg_proc WHERE pronamespace='public'::regnamespace
       AND proname IN ('relay_passwords_present','relay_preload','relay_backend_horizons','relay_heap_row_pages'))))
 -- META042-C1-N1: parameter and default ACLs stay empty, and every object created after initdb
 -- (oid >= FirstNormalObjectId) lies in a namespace the closed-schema checks cover (session temp namespaces are
 -- per-backend and dropped with it; serving has no TEMP).
 OR EXISTS(SELECT 1 FROM pg_parameter_acl WHERE coalesce(cardinality(paracl),0) > 0)
 OR EXISTS(SELECT 1 FROM pg_default_acl)
 OR EXISTS(SELECT 1 FROM pg_namespace WHERE oid >= 16384 AND nspname NOT IN ('relay','relay_maint') AND nspname !~ '^pg_(toast_)?temp_[0-9]+$')
 OR EXISTS(SELECT 1 FROM pg_proc WHERE oid >= 16384 AND pronamespace NOT IN (SELECT oid FROM pg_namespace WHERE nspname IN ('public','relay','relay_maint')))
 OR EXISTS(SELECT 1 FROM pg_type WHERE oid >= 16384 AND typnamespace NOT IN (SELECT oid FROM pg_namespace WHERE nspname IN ('relay','relay_maint')) AND typnamespace NOT IN (SELECT oid FROM pg_namespace WHERE nspname ~ '^pg_(toast_)?temp_[0-9]+$'))
 OR EXISTS(SELECT 1 FROM pg_class c WHERE c.oid >= 16384 AND c.relnamespace NOT IN (SELECT oid FROM pg_namespace WHERE nspname IN ('relay','relay_maint','pg_toast')) AND c.relnamespace NOT IN (SELECT oid FROM pg_namespace WHERE nspname ~ '^pg_(toast_)?temp_[0-9]+$'))
 OR EXISTS(SELECT 1 FROM pg_class c WHERE c.oid >= 16384 AND c.relnamespace='pg_toast'::regnamespace AND NOT EXISTS(SELECT 1 FROM pg_class o
   WHERE o.relnamespace IN (SELECT oid FROM pg_namespace WHERE nspname IN ('relay')) AND (o.reltoastrelid=c.oid OR o.reltoastrelid=(SELECT x.indrelid FROM pg_index x WHERE x.indexrelid=c.oid))))
 OR EXISTS(SELECT 1 FROM pg_constraint k WHERE k.oid >= 16384 AND k.connamespace NOT IN (SELECT oid FROM pg_namespace WHERE nspname IN ('relay','relay_maint')) AND k.connamespace NOT IN (SELECT oid FROM pg_namespace WHERE nspname ~ '^pg_(toast_)?temp_[0-9]+$'))
 OR EXISTS(SELECT 1 FROM pg_attrdef WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_collation WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_operator WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_opclass WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_opfamily WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_am WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_cast WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_conversion WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_language WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_transform WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_ts_config WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_ts_dict WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_ts_parser WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_ts_template WHERE oid >= 16384)
 OR EXISTS(SELECT 1 FROM pg_statistic_ext WHERE oid >= 16384)
