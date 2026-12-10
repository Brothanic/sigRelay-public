//! Value-free keepalive and transaction continuity checks for the pre-crash scan.
use std::{path::Path, time::Duration};

pub fn id(sql: &mut postgres::Client) -> String {
    sql.query_one("SELECT pg_current_xact_id_if_assigned()::text", &[])
        .unwrap_or_else(|_| panic!("in-flight transaction ended before crash"))
        .get::<_, Option<String>>(0)
        .unwrap_or_else(|| panic!("in-flight transaction changed before crash"))
}

pub fn assert_same(sql: &mut postgres::Client, expected: &str) {
    assert!(
        id(sql) == expected,
        "in-flight transaction changed before crash"
    );
}

pub fn scan(
    sql: &mut postgres::Client,
    expected: &str,
    folder: &Path,
    tokens: &[Vec<u8>],
) -> Vec<usize> {
    // Each short SELECT resets the 30s idle timer without changing the transaction.
    // The qualified configuration also imposes a 60s TOTAL transaction timeout:
    // keepalive cannot extend that bound. Keep BEGIN as late as the proof permits.
    poll_scan(
        || super::scanner::scan(folder, tokens),
        || assert_same(sql, expected),
    )
}

fn poll_scan<T: Send>(scan: impl FnOnce() -> T + Send, mut probe: impl FnMut()) -> T {
    std::thread::scope(|scope| {
        let scan = scope.spawn(scan);
        while !scan.is_finished() {
            probe();
            std::thread::sleep(Duration::from_millis(250));
        }
        let hits = scan
            .join()
            .unwrap_or_else(|_| panic!("residual scan failed"));
        probe();
        hits
    })
}

#[test]
fn unchanged_transaction_is_accepted() {
    let c = super::support::Cluster::new();
    let mut sql = c.sql("postgres");
    sql.batch_execute("BEGIN; SELECT pg_current_xact_id()")
        .unwrap_or_else(|_| panic!("transaction setup failed"));
    let expected = id(&mut sql);
    assert_same(&mut sql, &expected);
}

#[test]
#[should_panic(expected = "in-flight transaction changed before crash")]
fn committed_transaction_without_assigned_xid_is_rejected() {
    let c = super::support::Cluster::new();
    let mut sql = c.sql("postgres");
    sql.batch_execute("BEGIN; SELECT pg_current_xact_id()")
        .unwrap_or_else(|_| panic!("transaction setup failed"));
    let expected = id(&mut sql);
    sql.batch_execute("COMMIT")
        .unwrap_or_else(|_| panic!("transaction setup failed"));
    assert_same(&mut sql, &expected);
}

#[test]
#[should_panic(expected = "in-flight transaction changed before crash")]
fn replacement_transaction_is_rejected() {
    let c = super::support::Cluster::new();
    let mut sql = c.sql("postgres");
    sql.batch_execute("BEGIN; SELECT pg_current_xact_id()")
        .unwrap_or_else(|_| panic!("transaction setup failed"));
    let expected = id(&mut sql);
    sql.batch_execute("ROLLBACK; BEGIN; SELECT pg_current_xact_id()")
        .unwrap_or_else(|_| panic!("transaction setup failed"));
    assert_same(&mut sql, &expected);
}

#[test]
fn scan_polls_until_worker_finishes_and_probes_after_join() {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut probes = 0;
    let result = poll_scan(
        move || {
            rx.recv_timeout(Duration::from_secs(5)).unwrap();
            7
        },
        || {
            probes += 1;
            let _ = tx.send(());
        },
    );
    assert!(result == 7);
    assert!(probes >= 2, "missing in-loop or final continuity probe");
}
