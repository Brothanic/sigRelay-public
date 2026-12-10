//! RELAY-A6B fixtures (`suite::a6b`) on the PostgreSQL port. `edge_suite` runs them through real TLS.
use super::*;
use sigrelay_relay_conformance::limits::{route_limited, ManualClock};

fn limited(clock: &ManualClock) -> F {
    let mut f = F::new(Arc::new(support::Cluster::initialized()), 0);
    f.limits = route_limited(clock);
    f
}

#[test]
fn f1_fresh_bad_digest_postgres() {
    let clock = ManualClock::default();
    suite::a6b::fresh_bad_digest(&limited(&clock), &clock);
}

#[test]
fn f4_fresh_wrong_slot_postgres() {
    let clock = ManualClock::default();
    suite::a6b::fresh_wrong_slot(&limited(&clock), &clock);
}

#[test]
fn f6_cursor_pairs_postgres() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    suite::a6b::cursor_pairs(&f);
}
#[test]
fn f6_cursor_pairs_below_a_marker_postgres() {
    let f = F::new(Arc::new(support::Cluster::initialized()), 0);
    f.update("UPDATE relay.directions SET seq=3,ordinal=2");
    suite::a6b::cursor_pairs_below_a_marker(&f);
}
