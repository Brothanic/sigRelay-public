//! R1 checks. These inspect only; they never repair unexpected state.
use super::*;

/// Catalog-scale reads (META-042 C4a: the pool adds about 16,000 relations and their files) do not fit the asserted
/// 1 MB `work_mem`, and `temp_file_limit = 0` forbids spilling (no temporary file may hold catalog bytes). The
/// fixed read-only inventory queries therefore run in one transaction with a bounded in-memory allowance.
pub(crate) const SCAN_WORK_MEM: &str = crate::sql::reg::SCAN_WORK_MEM;

pub(crate) fn scan_bool(c: &mut Client, sql: &'static str) -> Result<bool, Error> {
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(SCAN_WORK_MEM).map_err(rejected)?;
    let v: bool = tx.row(sql, &[]).map_err(rejected)?.get(0);
    tx.commit().map_err(rejected)?;
    Ok(v)
}

pub(crate) fn cluster(c: &mut Client) -> Result<(), Error> {
    if scan_bool(c, crate::sql::reg::INVENTORY)? {
        return Err(Error::Rejected);
    }
    if scan_bool(c, crate::sql::reg::GRANT_INVENTORY)? {
        return Err(Error::Rejected);
    }
    let initialized: bool = c
        .row(crate::sql::reg::RELAY_NAMESPACE_EXISTS, &[])
        .map_err(rejected)?
        .get(0);
    helpers(c, initialized)
}

fn body(sql: &str, n: usize) -> Result<&str, Error> {
    sql.split("AS $f$")
        .nth(n)
        .and_then(|s| s.split("$f$").next())
        .ok_or(Error::Rejected)
}

/// Fixed helpers that only maintenance may execute.
const MAINTENANCE_ONLY: [&str; 3] = [
    "relay_backend_horizons",
    "relay_heap_row_pages",
    "relay_burn",
];
/// META042 C5b: the one fixed procedure (the XID burn): SECURITY INVOKER with no SET clause (transaction control
/// forbids both), every name schema-qualified in its source.
const PROCEDURE: &str = "relay_burn";

pub(crate) fn helpers(c: &mut Client, initialized: bool) -> Result<(), Error> {
    let rows = c
        .rows(crate::sql::reg::HELPER_INVENTORY, &[])
        .map_err(rejected)?;
    let expected = if initialized { 6 } else { 4 };
    if rows.len() != expected {
        return Err(Error::Rejected);
    }
    for r in rows {
        let schema: String = r.get(0);
        let name: String = r.get(1);
        let (source,args,result) = match (schema.as_str(),name.as_str()) {
            ("public","relay_passwords_present") => ("SELECT EXISTS(SELECT 1 FROM pg_authid WHERE rolpassword IS NOT NULL)","","boolean"),
            ("public","relay_preload") => ("SELECT current_setting('shared_preload_libraries')","","text"),
            ("public","relay_backend_horizons") => (body(include_str!("../backend-horizons.sql"),1)?,"","TABLE(pid integer, role name, backend_type text, state text, in_xact boolean, backend_xid xid, backend_xmin xid, backend_start timestamp with time zone)"),
            ("public","relay_heap_row_pages") => (body(include_str!("../heap-row-pages.sql"),1)?,"","TABLE(blkno integer, pd_lower integer, pd_upper integer, pd_special integer, pd_pagesize_version integer, pd_prune_xid bigint, line_pointers bytea)"),
            ("relay","schema_bad") if initialized => (body(include_str!("../roles.sql"),1)?,"","boolean"),
            ("relay","relay_burn") if initialized => (body(include_str!("../roles.sql"),2)?,"IN target bigint, IN cap bigint",""),
            _ => return Err(Error::Rejected),
        };
        let procedure = name == PROCEDURE;
        let config: Option<Vec<String>> = r.get(4);
        let expected_config = if procedure {
            None
        } else {
            Some(vec!["search_path=pg_catalog, pg_temp".to_owned()])
        };
        if r.get::<_, String>(2) != source
            || r.get::<_, bool>(3) == procedure
            || r.get::<_, String>(13) != if procedure { "p" } else { "f" }
            || !r.get::<_, bool>(5)
            || r.get::<_, bool>(6)
            || r.get::<_, String>(7) != args
            || r.get::<_, String>(8) != result
            || !r.get::<_, bool>(9)
            || !r.get::<_, bool>(10)
            || r.get::<_, bool>(11) == MAINTENANCE_ONLY.contains(&name.as_str())
            || r.get::<_, String>(12)
                != if MAINTENANCE_ONLY.contains(&name.as_str()) {
                    "plpgsql"
                } else {
                    "sql"
                }
            || config != expected_config
        {
            return Err(Error::Rejected);
        }
    }
    Ok(())
}

pub(crate) fn startup(c: &mut Client) -> Result<(), Error> {
    // Functions may already exist at a normal reconnect, so validate the full set here.
    helpers(c, true)?;
    if scan_bool(c, crate::sql::reg::SCHEMA_INVENTORY)? {
        return Err(Error::Rejected);
    }
    c.run(crate::sql::reg::CHECKPOINT).map_err(rejected)?;
    engine(c)
}

/// The MultiXact and subtransaction inventory against the last checkpoint (accepted 2.7): at startup after R1's
/// checkpoint, and in every round after the WAL retirement's checkpoint (accepted 2.4 step 9; META042 C5a).
pub(crate) fn engine(c: &mut Client) -> Result<(), Error> {
    let bad: bool = c
        .row(crate::sql::reg::ENGINE_INVENTORY, &[])
        .map_err(rejected)?
        .get(0);
    if bad {
        return Err(Error::Rejected);
    }
    Ok(())
}
