//! MD4: a device lookup that fails on a live TLS session, as a real PostgreSQL connection refusal. `Live::current`
//! opens a new `relay_serving` connection per lookup; a role connection limit of zero refuses it (53300) and leaves
//! connected sessions alone, so only the lookup is out. An outage is TRY_LATER without entries (V2-RELAY-022), and
//! the session stays: clearing it would turn a short outage into a lost login. These tests fail if
//! `Connection::check_current` (relay/edge/src/lib.rs) clears the session or answers REJECTED for any error other
//! than REJECTED, or passes the request on without its check.
use super::*;
use crate::control_regressions::assert_admitted;

const TRY_LATER: [u8; 4] = [0x92, 0x03, 0, 0];
const REJECTED: [u8; 4] = [0x92, 0x04, 0, 0];

fn set_lookups(t: &T, available: bool) {
    let limit = if available { -1 } else { 0 };
    let sql = format!("ALTER ROLE relay_serving CONNECTION LIMIT {limit}");
    t.f.update(&sql);
    let probe = t.f.cluster.try_serving_sql(&t.f.db);
    assert_eq!(probe.is_ok(), available, "the lookup's own connection");
}

/// One admitted message, read back once: the session, the store and the lookup all work.
fn live() -> (T, Transport, Port, Vec<u8>, Vec<u8>) {
    let t = T::new(Arc::new(support::Cluster::initialized()), 0);
    let mut session = t.port();
    // A second, already connected storage session without the device lookup.
    let direct = t.f.port();
    assert_admitted(&suite::submit(&mut session, 1), 1, 1);
    let request = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let page = suite::exchange(&mut session, &request);
    assert_eq!(suite::entries(&page).len(), 3);
    (t, session, direct, request, page)
}

#[test]
fn a_failed_device_lookup_answers_submit_try_later_and_keeps_the_session() {
    let (t, mut session, mut direct, _, _) = live();
    set_lookups(&t, false);
    // A new send, then a replay of the admitted one.
    for send in [2, 1] {
        assert_eq!(suite::submit(&mut session, send)[88..], TRY_LATER);
    }
    // Control: storage serves, and nothing was admitted.
    assert_eq!(suite::high_water(&mut direct), [2, 1, 0, 0, 1]);
    set_lookups(&t, true);
    // The same send on the same connection, without a new LOGIN.
    assert_admitted(&suite::submit(&mut session, 2), 2, 2);
    // Control: a definite refusal of the device is REJECTED, not TRY_LATER.
    t.enabled(false);
    assert_eq!(suite::submit(&mut session, 3)[88..], REJECTED);
}

#[test]
fn a_failed_device_lookup_answers_fetch_try_later_and_keeps_the_session() {
    let (t, mut session, mut direct, request, page) = live();
    set_lookups(&t, false);
    for _ in 0..2 {
        assert_eq!(suite::exchange(&mut session, &request)[88..], TRY_LATER);
    }
    // Control: storage serves.
    assert_eq!(suite::high_water(&mut direct), [2, 1, 0, 0, 1]);
    set_lookups(&t, true);
    assert!(suite::exchange(&mut session, &request) == page);
    t.enabled(false);
    assert_eq!(suite::exchange(&mut session, &request)[88..], REJECTED);
}

/// FETCH looks the device up twice. Here the lookup before the selection succeeds and the one before publication
/// fails, so a prepared page must not leave: `Connection::check_page_authority` (relay/edge/src/lib.rs).
#[test]
fn a_lookup_that_fails_after_the_selection_publishes_no_page() {
    let (t, session, mut direct, request, page) = live();
    let mut holder = t.f.cluster.sql(&t.f.db);
    let mut lock = holder.transaction().unwrap();
    lock.batch_execute("LOCK TABLE relay.entitlements IN ACCESS EXCLUSIVE MODE")
        .unwrap();
    let bytes = request.clone();
    let reader = std::thread::spawn(move || {
        let mut session = session;
        (suite::exchange(&mut session, &bytes), session)
    });
    // The first lookup is over once the storage session waits for the held table.
    crate::write_outcomes::lock_waiter(&mut t.f.cluster.sql(&t.f.db));
    set_lookups(&t, false);
    lock.commit().unwrap();
    let (refused, mut session) = reader.join().unwrap();
    assert_eq!(refused[88..], TRY_LATER);
    assert_eq!(suite::high_water(&mut direct), [2, 1, 0, 0, 1]);
    set_lookups(&t, true);
    assert!(suite::exchange(&mut session, &request) == page);
}
