//! The statement registry (META042 C4a round 7): every fixed statement text the adapter executes, reviewed as a
//! set. `Exec` admits a `&str` only if it equals one of these entries exactly; builder output (`Sql`) is admitted
//! by provenance and the three exceptions only with their markers (`EXCEPTIONS`). No other text can execute.
//! The lexer is a test-time gate over these texts (`sql::tests`), not a runtime parser.

macro_rules! registry {
    ($($(#[$doc:meta])* $name:ident = $text:expr;)*) => {
        $($(#[$doc])* pub(crate) const $name: &str = $text;)*
        /// Every registered statement text, exactly (one entry per const above).
        pub(crate) const REGISTRY: &[&str] = &[$($name),*];
    };
}

registry! {
    /// `src/blocks.rs` `backend_offence_db`
    BACKEND_SAMPLE = "SELECT role IN ('relay_serving','relay_maintenance'), backend_type, state='idle', in_xact, backend_xid IS NOT NULL, backend_xmin IS NOT NULL, pid=pg_backend_pid() FROM public.relay_backend_horizons()";
    /// `src/blocks.rs` `server_start`
    SERVER_START = "SELECT (extract(epoch FROM pg_postmaster_start_time())*1000000)::int8";
    /// `src/blocks.rs` `drain`
    DRAIN_CANCEL = "SELECT pg_cancel_backend(pid) FROM public.relay_backend_horizons() WHERE role='relay_serving' AND in_xact";
    /// `src/blocks.rs` `terminate_stuck_with_db`
    DRAIN_STUCK = "SELECT pid, (extract(epoch FROM backend_start)*1000000)::int8 FROM public.relay_backend_horizons() WHERE role='relay_serving' AND in_xact";
    /// `src/blocks.rs` `signal_incarnation`
    DRAIN_TERMINATE = "SELECT pg_terminate_backend(pid) FROM public.relay_backend_horizons() WHERE pid=$1 AND (extract(epoch FROM backend_start)*1000000)::int8=$2";
    /// `src/blocks.rs` `drain_startup`: a signal is asynchronous; wait for the exact incarnations to exit.
    DRAIN_PRESENT = "SELECT EXISTS (SELECT 1 FROM public.relay_backend_horizons() WHERE (pid, (extract(epoch FROM backend_start)*1000000)::int8) IN (SELECT * FROM unnest($1::int4[], $2::int8[])))";
    /// `src/control.rs` `device_control_gated`, `src/lib.rs` `dispatch`, `src/maintenance.rs` `sweep`, `src/messages.rs` `prepare_partition`
    ADVISORY_LOCK = "SELECT pg_advisory_xact_lock(684614)";
    /// `src/control.rs` `device_control_gated`
    CONTROL_GENERATION = "UPDATE relay.devices SET generation=$2 WHERE device=$1 AND generation <= $2";
    /// `src/control.rs` `device_control_gated`
    CONTROL_DELETE_ENTITLEMENTS = "DELETE FROM relay.entitlements WHERE device=$1";
    /// `src/control.rs` `device_control_gated`
    CONTROL_DELETE_DEVICE = "DELETE FROM relay.devices WHERE device=$1";
    /// `src/inventory.rs` `?`
    SCAN_WORK_MEM = "SET LOCAL work_mem = '32MB'";
    /// `src/custody/canon.rs` `tr` (CANON-128): the guarded REINDEX builds serially, never with parallel
    /// participants, whose tuplesorts always spill a temporary tape that `temp_file_limit = 0` refuses.
    SERIAL_INDEX_BUILD = "SET LOCAL max_parallel_maintenance_workers = 0";
    /// `src/inventory.rs` `cluster`
    INVENTORY = include_str!("../../inventory.sql");
    /// `src/inventory.rs` `cluster`
    GRANT_INVENTORY = include_str!("../../grant-inventory.sql");
    /// `src/inventory.rs` `cluster`
    RELAY_NAMESPACE_EXISTS = "SELECT to_regnamespace('relay') IS NOT NULL";
    /// `src/inventory.rs` `helpers`
    HELPER_INVENTORY = include_str!("../../helper-inventory.sql");
    /// `src/inventory.rs` `startup`
    SCHEMA_INVENTORY = include_str!("../../schema-inventory.sql");
    /// `src/inventory.rs` `startup`, `src/maintenance.rs` `orphans_db`, `src/pool.rs` `read_pages`
    CHECKPOINT = "CHECKPOINT";
    /// `src/inventory.rs` `startup`
    ENGINE_INVENTORY = include_str!("../../engine-inventory.sql");
    /// `src/lib.rs` `?`
    SCHEMA = include_str!("../../schema.sql");
    /// `src/lib.rs` `close_confirmed`
    BACKEND_PID = "SELECT pg_backend_pid()";
    /// `src/lib.rs` `close_confirmed`
    BACKEND_EXISTS = "SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE pid=$1)";
    /// `src/lib.rs` `provision_inner`
    INSERT_DIRECTION = "INSERT INTO relay.directions VALUES($1,$2,$3,$4,0,0,$5,true,$6,$7,$8,$9,$10,$11,$12)";
    /// `src/lib.rs` `provision_inner`, `src/lib.rs` `enroll_inner`
    INSERT_DEVICE = "INSERT INTO relay.devices VALUES($1,$2,$3,true,true,COALESCE($4,pg_catalog.uuid_send(pg_catalog.gen_random_uuid())))";
    /// `src/lib.rs` `provision_inner`, `src/lib.rs` `enroll_inner`
    INSERT_ENTITLEMENT = "INSERT INTO relay.entitlements VALUES($1,$2,$3,$4,$5,pg_catalog.uuid_send(pg_catalog.gen_random_uuid()))";
    /// `src/lib.rs` `enroll_inner`
    ENROLL_FLOOR = "SELECT recipient,seq,ordinal FROM relay.directions WHERE queue=$1";
    /// `src/lib.rs` `dispatch`
    DISPATCH_CURSOR = "UPDATE relay.entitlements SET cursor_seq=$3,cursor_ordinal=$4 WHERE device=$1 AND queue=$2";
    /// `src/lib.rs` `configure`
    CONFIGURE_COLUMNS = "SELECT attname,attlen FROM pg_attribute WHERE attrelid=$1::text::regclass AND attnum>0 AND NOT attisdropped";
    /// `src/lib.rs` `bind_enrollment`
    ENROLLMENT = "SELECT enrollment FROM relay.devices WHERE device=$1 AND account=$2 AND generation=$3 AND enabled";
    /// `src/lib.rs` `authorize`
    AUTHORIZE = "SELECT d.*,e.enrolled,e.cursor_seq,e.cursor_ordinal,e.grant_id FROM relay.directions d JOIN relay.entitlements e USING(queue) JOIN relay.devices v USING(device) WHERE d.queue=$1 AND v.device=$2 AND v.account=$3 AND d.recipient=$3 AND v.generation=$4 AND v.enrollment=$5 AND v.enabled AND v.messaging AND pg_catalog.octet_length(e.grant_id)=16";
    /// `src/maintenance.rs` `admit`
    ADMIT_BACKEND = "SELECT pid, (extract(epoch FROM backend_start)*1000000)::int8 FROM pg_stat_activity WHERE pid=pg_backend_pid()";
    /// `src/maintenance.rs` `capacity`
    CAPACITY = "SELECT pg_total_relation_size($1::text::regclass)";
    /// `src/maintenance.rs` `sweep`, `src/maintenance/attempt.rs` `verify` (WAL retirement)
    SWITCH_WAL = "SELECT pg_switch_wal()";
    /// `src/maintenance.rs` `assert_settings_db`
    SETTING = "SELECT CASE WHEN $1 = 'shared_preload_libraries' THEN public.relay_preload() ELSE current_setting($1) END";
    /// `src/maintenance.rs` `assert_settings_db`
    SETTINGS_FORBIDDEN_STATE = "SELECT public.relay_passwords_present() OR EXISTS(SELECT 1 FROM pg_replication_slots) OR EXISTS(SELECT 1 FROM pg_tablespace WHERE spcname NOT IN ('pg_default','pg_global'))";
    /// `src/maintenance.rs` `assert_schema`
    SCHEMA_BAD = "SELECT relay.schema_bad() OR has_database_privilege('relay_serving', current_database(), 'TEMPORARY') OR EXISTS(SELECT 1 FROM pg_auth_members WHERE member='relay_serving'::regrole)";
    /// `src/maintenance.rs` `sweep`
    SWEEP_REPLAY = "DELETE FROM relay.replay WHERE expires < $1";
    /// `src/maintenance/record.rs`: replay phase 4 on resume, with the round cut as the common cutoff.
    REPLAY_RECOVERY_COPY = "INSERT INTO relay.replay SELECT * FROM relay_maint.h_replay WHERE expires >= $1";
    /// The destination count and the eligible holding row count, in the same phase transaction.
    REPLAY_RECOVERY_COUNTS = "SELECT (SELECT count(*) FROM relay.replay),(SELECT count(*) FROM relay_maint.h_replay WHERE expires >= $1)";
    /// One I7 lifetime for both markers and their companion.
    SWEEP_BOOTSTRAPS = "DELETE FROM relay.bootstrap_releases WHERE retain_through < $1";
    /// Recovery uses the round cutoff for both the copy and the independent source count.
    BOOTSTRAP_RECOVERY_COPY = "INSERT INTO relay.bootstrap_releases SELECT * FROM relay_maint.h_bootstrap_releases WHERE retain_through IS NULL OR retain_through >= $1";
    BOOTSTRAP_RECOVERY_COUNTS = "SELECT (SELECT count(*) FROM relay.bootstrap_releases),(SELECT count(*) FROM relay_maint.h_bootstrap_releases WHERE retain_through IS NULL OR retain_through >= $1)";
    FETCH_BOOTSTRAPS = include_str!("../../fetch-bootstraps.sql");
    SCAN_BOOTSTRAPS = include_str!("../../scan-bootstraps.sql");
    /// `src/maintenance.rs` `inventory`
    ORPHAN_FILES = "WITH paths AS (SELECT pg_relation_filepath(oid) p FROM pg_class WHERE relkind IN ('r','i','t','m','S')), dirs AS (SELECT 'base/'||oid AS d FROM pg_database WHERE datname=current_database() UNION ALL SELECT 'global'), files AS (SELECT d,pg_ls_dir(d) f FROM dirs) SELECT count(*) FROM files WHERE f ~ '^[0-9]+(_(fsm|vm|init))?([.][0-9]+)?$' AND NOT EXISTS(SELECT 1 FROM paths WHERE p=d||'/'||substring(f FROM '^[0-9]+'))";
    /// `src/messages.rs` `submit`
    SUBMIT_DIRECTION = include_str!("../../submit-direction.sql");
    /// `src/messages.rs` `submit`
    SUBMIT_REPLAY_LIVE = "SELECT seq,ordinal FROM relay.replay WHERE route=$1 AND logical=$2 AND expires >= $3";
    /// `src/messages.rs` `submit`
    SUBMIT_REPLAY_EXPIRED = "DELETE FROM relay.replay WHERE route=$1 AND logical=$2 AND expires < $3";
    /// `src/messages.rs` `submit`
    INSERT_REPLAY = "INSERT INTO relay.replay VALUES($1,$2,$3,$4,$5,$6)";
    /// `src/messages.rs` `submit`
    SUBMIT_ADVANCE = "UPDATE relay.directions SET seq=$2,ordinal=$3 WHERE route=$1";
    /// `src/pool/startup.rs` `?`
    PAIR_LOCK = "LOCK TABLE relay_maint.round_a, relay_maint.round_b, relay_maint.map_a, relay_maint.map_b IN SHARE ROW EXCLUSIVE MODE";
    /// `src/pool/startup.rs` `next_xid`
    NEXT_XID = "SELECT pg_snapshot_xmax(pg_current_snapshot())::text::int8";
    /// `src/pool/startup.rs` `write_initial`
    INITIAL_ROUND = "INSERT INTO relay_maint.round_a VALUES(1,0,$1,$2,$3,$4,$5,$1,$2,$3,$4,0,-1,0,$6,$7,0,0)";
    /// `src/pool/startup.rs` `write_initial`
    INITIAL_MAP_SLOTS = "INSERT INTO relay_maint.map_a SELECT 1,1,u.s,0,u.s,0,0,u.b,u.o,''::bytea FROM unnest($1::int4[],$2::int4[],$3::int2[]) u(s,b,o)";
    /// `src/pool/startup.rs` `write_initial`
    INITIAL_MAP_PAGES = "INSERT INTO relay_maint.map_a SELECT 1,2,u.b,0,0,0,0,0,0,''::bytea FROM unnest($1::int4[]) u(b)";
    /// `src/pool/startup.rs` `write_initial`
    INITIAL_MAP_HEADER = "INSERT INTO relay_maint.map_a VALUES(1,0,0,0,0,0,0,0,0,''::bytea)";
    /// `src/pool/startup.rs` `record_facts`
    FACTS_PAGES = "UPDATE relay_maint.map_a m SET facts=u.f FROM unnest($1::int4[],$2::bytea[]) u(b,f) WHERE m.gen=1 AND m.kind=2 AND m.id=u.b";
    /// `src/pool/startup.rs` `record_facts`
    FACTS_HEADER = "UPDATE relay_maint.map_a SET facts=$1 WHERE gen=1 AND kind=0 AND id=0";
    /// `src/pool/startup.rs` `counts`
    COUNT_ROUND_A = "SELECT count(*),coalesce(min(gen),0),coalesce(max(gen),0) FROM relay_maint.round_a";
    /// `src/pool/startup.rs` `counts`
    COUNT_ROUND_B = "SELECT count(*),coalesce(min(gen),0),coalesce(max(gen),0) FROM relay_maint.round_b";
    /// `src/pool/startup.rs` `counts`
    COUNT_MAP_A = "SELECT count(*),coalesce(min(gen),0),coalesce(max(gen),0) FROM relay_maint.map_a";
    /// `src/pool/startup.rs` `counts`
    COUNT_MAP_B = "SELECT count(*),coalesce(min(gen),0),coalesce(max(gen),0) FROM relay_maint.map_b";
    /// `src/pool/startup.rs` `read_record`
    RECORD_B = "SELECT seq,cov_e_ms,cov_w_ms,cov_t_ms,cov_boot,cov_xid_b,hw_e_ms,hw_w_ms,hw_t_ms,hw_boot,missed,missed_seq,clock_anomalies,att_end,exp_cov_t,mrb_table,mrb_phase FROM relay_maint.round_b WHERE gen=$1";
    /// `src/pool/startup.rs` `read_record`
    RECORD_A = "SELECT seq,cov_e_ms,cov_w_ms,cov_t_ms,cov_boot,cov_xid_b,hw_e_ms,hw_w_ms,hw_t_ms,hw_boot,missed,missed_seq,clock_anomalies,att_end,exp_cov_t,mrb_table,mrb_phase FROM relay_maint.round_a WHERE gen=$1";
    /// `src/pool/startup.rs` `read_map`
    MAP_B = "SELECT kind,id,state,fifo,cls,win,ctid_blk,ctid_off,facts FROM relay_maint.map_b WHERE gen=$1";
    /// `src/pool/startup.rs` `read_map`
    MAP_A = "SELECT kind,id,state,fifo,cls,win,ctid_blk,ctid_off,facts FROM relay_maint.map_a WHERE gen=$1";
    /// `src/pool/startup.rs` `validate`
    POOL_INVENTORY = include_str!("../../pool-inventory.sql");
    /// `src/pool/startup.rs` `validate`
    POOL_EXTRA_SLOT = "SELECT EXISTS(SELECT 1 FROM pg_class WHERE relnamespace='relay'::regnamespace AND relkind='r' AND relname ~ '^custody_s(0|[1-9][0-9]*)$' AND xmax <> '0'::xid)";
    /// `src/pool.rs` `slot_ctids`
    SLOT_CTIDS = "SELECT relname::text,(ctid::text::point)[0]::int4,(ctid::text::point)[1]::int4 FROM pg_class \
             WHERE relnamespace='relay'::regnamespace AND relkind='r' AND relname ~ '^custody_s(0|[1-9][0-9]*)$'";
    /// `src/pool.rs` `catalog_vacuum`
    CATALOG_NAMES = "SELECT relname::text FROM pg_class WHERE relnamespace='pg_catalog'::regnamespace AND relkind='r' ORDER BY oid";
    /// `src/pool.rs` `catalog_vacuum` (META042 C5b): the `information_schema` tables, frozen with the catalogs so that
    /// every relfrozenxid reaches the attempt's B (accepted 2.4 step 7)
    INFO_SCHEMA_NAMES = "SELECT relname::text FROM pg_class WHERE relnamespace='information_schema'::regnamespace AND relkind='r' ORDER BY oid";
    /// `src/pool.rs` `catalog_vacuum`
    DATABASE_STATS = "VACUUM (ONLY_DATABASE_STATS)";
    /// `src/pool.rs` `rows_on`
    ROWS_ON = "SELECT (ctid::text::point)[0]::int4,(ctid::text::point)[1]::int4,oid::int8,\
             relnamespace='relay'::regnamespace AND relkind='r' AND relname ~ '^custody_s(0|[1-9][0-9]*)$',\
             xmax::text::int8 FROM pg_class WHERE (ctid::text::point)[0]::int4 = ANY($1)";
    /// `src/pool.rs` `read_pages`
    HEAP_ROW_PAGES = "SELECT * FROM public.relay_heap_row_pages()";
    /// `src/pool.rs` `min_later`
    MIN_LATER = "SELECT min(pg_column_size(c.*)) FROM pg_class c WHERE c.relnamespace IN ('relay'::regnamespace,'relay_maint'::regnamespace) \
             AND NOT (c.relkind='r' AND c.relname ~ '^custody_s(0|[1-9][0-9]*)$')";
    /// `src/pool.rs` `row_lengths_match`
    SLOT_ROW_LENGTHS = "SELECT min(pg_column_size(c.*)),max(pg_column_size(c.*)) FROM pg_class c \
             WHERE c.relnamespace='relay'::regnamespace AND c.relkind='r' AND c.relname ~ '^custody_s(0|[1-9][0-9]*)$'";
    /// `src/custody.rs` `observe` (R2 FREE validation, Tr's index row, the post-check; `src/custody/map.rs`
    /// `move_window` (T1's FREE-head check) and `rebuild` (Q2's exact-FREE check of each assigned slot))
    SLOT_STATE = "SELECT u.s,pg_relation_size(h.oid),pg_relation_size(i.oid),h.relpages,h.reltuples,h.relallvisible,h.relallfrozen,i.relpages,i.reltuples \
             FROM unnest($1::int4[]) u(s) JOIN pg_class h ON h.relnamespace='relay'::regnamespace AND h.relkind='r' AND h.relname='custody_s'||u.s \
             JOIN pg_class i ON i.relnamespace='relay'::regnamespace AND i.relkind='i' AND i.relname='custody_s'||u.s||'_pkey'";
    /// `src/custody.rs` `phi`: the physical allocation of each slot (heap main, FSM, VM; key main, FSM); also
    /// `src/custody/map.rs` `move_window`, for the destination inside T1 before COMMIT (FIX-A)
    SLOT_PHI = "SELECT u.s,pg_relation_size(h.oid,'main')+pg_relation_size(h.oid,'fsm')+pg_relation_size(h.oid,'vm')+pg_relation_size(i.oid,'main')+pg_relation_size(i.oid,'fsm') \
             FROM unnest($1::int4[]) u(s) JOIN pg_class h ON h.relnamespace='relay'::regnamespace AND h.relkind='r' AND h.relname='custody_s'||u.s \
             JOIN pg_class i ON i.relnamespace='relay'::regnamespace AND i.relkind='i' AND i.relname='custody_s'||u.s||'_pkey'";
    /// `src/maintenance.rs` `catalog_vacuum`: the per-block catalog VACUUM and the failure epilogue (design 3.5)
    PG_CLASS_VACUUM = "VACUUM (INDEX_CLEANUP ON, TRUNCATE OFF, PARALLEL 0) pg_catalog.pg_class";
    /// `src/custody/guarded.rs` `truncate`: the in-place values of a table and its indexes
    REL_STATS = "SELECT c.relkind::text,c.relpages,c.reltuples,c.relallvisible,c.relallfrozen FROM pg_class c \
             WHERE c.oid=$1::text::regclass OR c.oid IN (SELECT x.indexrelid FROM pg_index x WHERE x.indrelid=$1::text::regclass)";
    /// `src/custody/map.rs` `check_release` (Td): the slot's durable role on the authoritative table `map_a`, refused
    /// when `map_b` holds a header at this or a newer generation (a stale older table left for Q3 is accepted)
    MAP_SLOT_A = "SELECT state,fifo,cls,win FROM relay_maint.map_a WHERE gen=$1 AND kind=1 AND id=$2 \
             AND NOT EXISTS (SELECT 1 FROM relay_maint.map_b WHERE kind=0 AND gen >= $1)";
    /// `src/custody/map.rs` `check_release` (Td): as `MAP_SLOT_A`, with `map_b` authoritative
    MAP_SLOT_B = "SELECT state,fifo,cls,win FROM relay_maint.map_b WHERE gen=$1 AND kind=1 AND id=$2 \
             AND NOT EXISTS (SELECT 1 FROM relay_maint.map_a WHERE kind=0 AND gen >= $1)";
    /// `src/custody/map.rs` `release` (Tm), only while the row still has the role Td verified (`$4`)
    MAP_FREE_A = "UPDATE relay_maint.map_a SET state=0,fifo=$3,cls=0,win=0 WHERE gen=$1 AND kind=1 AND id=$2 AND state=$4";
    /// `src/custody/map.rs` `release` (Tm), only while the row still has the role Td verified (`$4`)
    MAP_FREE_B = "UPDATE relay_maint.map_b SET state=0,fifo=$3,cls=0,win=0 WHERE gen=$1 AND kind=1 AND id=$2 AND state=$4";
    /// `src/custody/map.rs` `rebuild` (Q2 with the round's assignments)
    MAP_COPY_A_TO_B = "INSERT INTO relay_maint.map_b SELECT m.gen+1,m.kind,m.id,CASE WHEN u.id IS NULL THEN m.state ELSE 1 END,CASE WHEN u.id IS NULL THEN m.fifo ELSE 0 END,\
             coalesce(u.cls,m.cls),coalesce(u.win,m.win),m.ctid_blk,m.ctid_off,m.facts FROM relay_maint.map_a m \
             LEFT JOIN unnest($2::int4[],$3::int2[],$4::int8[]) u(id,cls,win) ON m.kind=1 AND m.state=0 AND m.id=u.id WHERE m.gen=$1";
    /// `src/custody/map.rs` `rebuild` (Q2 with the round's assignments)
    MAP_COPY_B_TO_A = "INSERT INTO relay_maint.map_a SELECT m.gen+1,m.kind,m.id,CASE WHEN u.id IS NULL THEN m.state ELSE 1 END,CASE WHEN u.id IS NULL THEN m.fifo ELSE 0 END,\
             coalesce(u.cls,m.cls),coalesce(u.win,m.win),m.ctid_blk,m.ctid_off,m.facts FROM relay_maint.map_b m \
             LEFT JOIN unnest($2::int4[],$3::int2[],$4::int8[]) u(id,cls,win) ON m.kind=1 AND m.state=0 AND m.id=u.id WHERE m.gen=$1";
    /// `src/custody/map.rs` `rebuild`: every assignment landed in the new generation
    MAP_ASSIGNED_A = "SELECT count(*) FROM relay_maint.map_a m JOIN unnest($2::int4[],$3::int2[],$4::int8[]) u(id,cls,win) \
             ON m.kind=1 AND m.id=u.id AND m.state=1 AND m.fifo=0 AND m.cls=u.cls AND m.win=u.win WHERE m.gen=$1";
    /// `src/custody/map.rs` `rebuild`: every assignment landed in the new generation
    MAP_ASSIGNED_B = "SELECT count(*) FROM relay_maint.map_b m JOIN unnest($2::int4[],$3::int2[],$4::int8[]) u(id,cls,win) \
             ON m.kind=1 AND m.id=u.id AND m.state=1 AND m.fifo=0 AND m.cls=u.cls AND m.win=u.win WHERE m.gen=$1";
    /// `src/custody/map.rs` `move_window` (a move's T1): FREE head `$2` becomes ACTIVE and the old slot `$3` RETIRING for (`$4`, `$5`)
    MAP_MOVE_A = "UPDATE relay_maint.map_a SET state=CASE WHEN id=$2 THEN 1 ELSE 2 END,fifo=0,cls=$4,win=$5 WHERE gen=$1 AND kind=1 AND ((id=$2 AND state=0) OR (id=$3 AND state=1 AND cls=$4 AND win=$5))";
    /// `src/custody/map.rs` `move_window` (a move's T1)
    MAP_MOVE_B = "UPDATE relay_maint.map_b SET state=CASE WHEN id=$2 THEN 1 ELSE 2 END,fifo=0,cls=$4,win=$5 WHERE gen=$1 AND kind=1 AND ((id=$2 AND state=0) OR (id=$3 AND state=1 AND cls=$4 AND win=$5))";
    /// `src/maintenance/record.rs` `phase`: the mutable-rebuild marker, in the same transaction as the phase (design 3.6)
    RECORD_MARKER_A = "UPDATE relay_maint.round_a SET mrb_table=$2,mrb_phase=$3 WHERE gen=$1";
    /// `src/maintenance/record.rs` `phase`
    RECORD_MARKER_B = "UPDATE relay_maint.round_b SET mrb_table=$2,mrb_phase=$3 WHERE gen=$1";
    /// `src/maintenance/record.rs` `rebuild` (Q2 of the record pair, design 3.6)
    RECORD_COPY_A_TO_B = "INSERT INTO relay_maint.round_b SELECT gen+1,seq,cov_e_ms,cov_boot,cov_w_ms,cov_t_ms,cov_xid_b,hw_e_ms,hw_boot,hw_w_ms,hw_t_ms,missed,missed_seq,clock_anomalies,att_end,exp_cov_t,mrb_table,mrb_phase FROM relay_maint.round_a WHERE gen=$1";
    /// `src/maintenance/record.rs` `rebuild`
    RECORD_COPY_B_TO_A = "INSERT INTO relay_maint.round_a SELECT gen+1,seq,cov_e_ms,cov_boot,cov_w_ms,cov_t_ms,cov_xid_b,hw_e_ms,hw_boot,hw_w_ms,hw_t_ms,missed,missed_seq,clock_anomalies,att_end,exp_cov_t,mrb_table,mrb_phase FROM relay_maint.round_b WHERE gen=$1";
    /// `src/maintenance/record.rs` `final_tx`: the final record transaction (accepted 2.1 rule 2; design 3.3 `exp_cov_t`)
    RECORD_FINAL_A = "UPDATE relay_maint.round_a SET seq=seq+1,cov_e_ms=$3,cov_boot=$4,cov_w_ms=$5,cov_t_ms=$6,hw_e_ms=$7,hw_boot=$8,hw_w_ms=$9,hw_t_ms=$10,missed=$11,missed_seq=$12,clock_anomalies=clock_anomalies+$13,exp_cov_t=$14,cov_xid_b=$15 WHERE gen=$1 AND seq=$2 AND mrb_table=0 AND mrb_phase=0";
    /// `src/maintenance/record.rs` `final_tx`
    RECORD_FINAL_B = "UPDATE relay_maint.round_b SET seq=seq+1,cov_e_ms=$3,cov_boot=$4,cov_w_ms=$5,cov_t_ms=$6,hw_e_ms=$7,hw_boot=$8,hw_w_ms=$9,hw_t_ms=$10,missed=$11,missed_seq=$12,clock_anomalies=clock_anomalies+$13,exp_cov_t=$14,cov_xid_b=$15 WHERE gen=$1 AND seq=$2 AND mrb_table=0 AND mrb_phase=0";
    /// `src/maintenance/record.rs` `miss`: the miss write (accepted 2.1 rule 1), once per anchor
    RECORD_MISS_A = "UPDATE relay_maint.round_a SET missed=missed+1,missed_seq=seq WHERE gen=$1 AND seq=$2 AND missed_seq<>seq";
    /// `src/maintenance/record.rs` `miss`
    RECORD_MISS_B = "UPDATE relay_maint.round_b SET missed=missed+1,missed_seq=seq WHERE gen=$1 AND seq=$2 AND missed_seq<>seq";
    /// `src/maintenance/record.rs` `baseline`: the R1b startup relay-time baseline write (accepted 2.1; design 3.6
    /// step 2), including any clock anomaly and only ever raising `hw_t_ms` (META042 CLOCK)
    RECORD_BASELINE_A = "UPDATE relay_maint.round_a SET hw_e_ms=$2,hw_boot=$3,hw_w_ms=$4,hw_t_ms=$5,clock_anomalies=clock_anomalies+$6 WHERE gen=$1 AND hw_t_ms<=$5";
    /// `src/maintenance/record.rs` `baseline`
    RECORD_BASELINE_B = "UPDATE relay_maint.round_b SET hw_e_ms=$2,hw_boot=$3,hw_w_ms=$4,hw_t_ms=$5,clock_anomalies=clock_anomalies+$6 WHERE gen=$1 AND hw_t_ms<=$5";
    /// `src/sql.rs` `Db::transaction` (META042 C5b): a positioned block transaction's forced XID, its first statement
    /// (design 3.3 "each listed transaction is forced to assign exactly one XID"; 3.4 check 4)
    FORCE_XID = "SELECT pg_current_xact_id()::text::int8";
    /// `src/maintenance/xids.rs` `reserve`: the segment reservation `att_end := S + 2²⁰` (design 3.4 step 4)
    RECORD_RESERVE_A = "UPDATE relay_maint.round_a SET att_end=$2 WHERE gen=$1 AND att_end<$2";
    /// `src/maintenance/xids.rs` `reserve`
    RECORD_RESERVE_B = "UPDATE relay_maint.round_b SET att_end=$2 WHERE gen=$1 AND att_end<$2";
    /// `src/maintenance/xids.rs` `observe`: every relation's frozen xid (accepted 2.4 step 7, 2.5; the 3.5 age stop)
    XID_RELATIONS = "SELECT relkind::text,relfrozenxid::text::int8 FROM pg_class";
    /// `src/maintenance/xids.rs` `observe`
    XID_DATABASES = "SELECT datfrozenxid::text::int8 FROM pg_database";
    /// `src/maintenance/xids.rs` `observe`
    XID_CONTROL = "SELECT oldest_xid::text::int8 FROM pg_control_checkpoint()";
    /// `src/maintenance/xids.rs` `observe`: the pg_xact file names (step 7 segment condition)
    XID_FILES = "SELECT f FROM pg_ls_dir('pg_xact') f";
    /// `src/maintenance/attempt.rs` `verify`: the WAL cutoff segment, recorded after the round's last freeze (accepted 2.4 step 8)
    WAL_CUTOFF = "SELECT pg_walfile_name(pg_current_wal_lsn())";
    /// `src/maintenance/attempt.rs` `verify`: the oldest segment left in `pg_wal` after retirement
    WAL_OLDEST = "SELECT min(f) FROM pg_ls_dir('pg_wal') f WHERE f ~ '^[0-9A-F]{24}$'";
}

/// Test builds only (`test-hooks`, C4B-SOL-02): whether a refused admission's transaction has an XID. Admitted by
/// `sql::check` only in a `test-hooks` build; production builds contain neither this text nor its admission.
#[cfg(feature = "test-hooks")]
pub(crate) const XACT_ASSIGNED: &str = "SELECT pg_current_xact_id_if_assigned() IS NOT NULL";

/// The guarded TRUNCATE (Rule V, design 3.2) of a mutable, holding or pair table, run only after its precondition
/// under its own lock (`custody::guarded::truncate`); exception `GuardedTruncate` (C4b for the map pair, C5a for the
/// mutable-rebuild phases and the record pair; each pending a manager decision). The third field is the number of
/// indexes the precondition reads (exactly).
pub(crate) const GUARDED_TRUNCATE: [(&str, &str, usize); 14] = [
    ("relay.devices", "TRUNCATE relay.devices", 1),
    ("relay.directions", "TRUNCATE relay.directions", 2),
    ("relay.entitlements", "TRUNCATE relay.entitlements", 1),
    ("relay.replay", "TRUNCATE relay.replay", 1),
    ("relay_maint.h_devices", "TRUNCATE relay_maint.h_devices", 0),
    (
        "relay_maint.h_directions",
        "TRUNCATE relay_maint.h_directions",
        0,
    ),
    (
        "relay_maint.h_entitlements",
        "TRUNCATE relay_maint.h_entitlements",
        0,
    ),
    ("relay_maint.h_replay", "TRUNCATE relay_maint.h_replay", 0),
    ("relay_maint.round_a", "TRUNCATE relay_maint.round_a", 0),
    ("relay_maint.round_b", "TRUNCATE relay_maint.round_b", 0),
    ("relay_maint.map_a", "TRUNCATE relay_maint.map_a", 1),
    ("relay_maint.map_b", "TRUNCATE relay_maint.map_b", 1),
    (
        "relay.bootstrap_releases",
        "TRUNCATE relay.bootstrap_releases",
        2,
    ),
    (
        "relay_maint.h_bootstrap_releases",
        "TRUNCATE relay_maint.h_bootstrap_releases",
        0,
    ),
];

/// The guarded REINDEX of a slot (Rule V, design 3.2; canonicalization's Tr) is `REINDEX TABLE relay.custody_s<i>`,
/// rendered per slot by `sql::guarded_reindex`; exception `GuardedReindex` (C4b, pending a manager decision).
pub(crate) const GUARDED_REINDEX_PREFIX: &str = "REINDEX TABLE relay.custody_s";

/// META042 C5b (pending decision C5B-D3): `CALL relay.relay_burn(<target>, <cap>)`, the fixed maintenance-owned XID
/// burn procedure of `roles.sql` with two integer literals, rendered by `sql::burn_call`; exception `Burn`. A
/// server-side loop burns about 2²⁰ XIDs in about a second (P0); the client-side batch `sql::burn` takes about 8 s.
pub(crate) const BURN_CALL_PREFIX: &str = "CALL relay.relay_burn(";

/// The bootstrap TRUNCATE (design 3.1 step 4); exception `BootstrapTruncate`.
pub(crate) const BOOTSTRAP_TRUNCATE: &str = "TRUNCATE relay.devices, relay.directions, relay.entitlements, relay.replay, relay.bootstrap_releases, relay_maint.h_devices, relay_maint.h_directions, relay_maint.h_entitlements, relay_maint.h_replay, relay_maint.h_bootstrap_releases, relay_maint.round_a, relay_maint.round_b, relay_maint.map_a, relay_maint.map_b";

/// `roles.sql`: the REVOKE of TEMPORARY (a `DO` block), the maintenance-owned helper `relay.schema_bad()` and
/// today's grants; exception `BootstrapRoles`.
pub(crate) const BOOTSTRAP_ROLES: &str = include_str!("../../roles.sql");
