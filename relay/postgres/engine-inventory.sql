SELECT
 (SELECT next_multixact_id::text <> '1' OR next_multi_offset::text <> '0' FROM pg_control_checkpoint())
 OR EXISTS(SELECT 1 FROM pg_ls_dir('pg_multixact/offsets') f WHERE f <> '0000')
 OR EXISTS(SELECT 1 FROM pg_ls_dir('pg_multixact/members') f WHERE f <> '0000')
 OR EXISTS(SELECT 1 FROM pg_stat_get_backend_idset() b, LATERAL pg_stat_get_backend_subxact(b) s
   WHERE s.subxact_count IS DISTINCT FROM 0 OR s.subxact_overflowed IS DISTINCT FROM false)
