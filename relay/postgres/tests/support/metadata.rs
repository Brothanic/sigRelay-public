//! Transaction-metadata WAL retirement; shared with a short SQL smoke test.
pub fn position(sql: &mut postgres::Client) -> i64 {
    sql.query_one("SELECT (pg_current_wal_lsn() - '0/0'::pg_lsn)::bigint", &[])
        .unwrap_or_else(|_| panic!("WAL position failed (details suppressed)"))
        .get(0)
}
pub fn oldest(sql: &mut postgres::Client) -> i64 {
    sql.query_one("SELECT min((('x'||substring(name,9,8))::bit(32)::bigint*256 + ('x'||substring(name,17,8))::bit(32)::bigint)*16777216) FROM pg_ls_waldir() WHERE name ~ '^[0-9A-F]{24}$'", &[])
        .unwrap_or_else(|_| panic!("WAL inventory failed (details suppressed)"))
        .get(0)
}
