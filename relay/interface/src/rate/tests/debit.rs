//! QUOTA-2: the provisional route debit. A `SUBMIT` reserves its unit before volume and custody, returns it when
//! the admission is refused or rolled back before COMMIT, and keeps it once COMMIT was attempted.
use super::*;

/// Keys holding debits, and the debits, in the route table, read without charging. A key left empty stays in the
/// table until the next sweep pass removes it, so only keys that hold debits are counted, in either map.
fn route(l: &Ledger) -> (usize, usize) {
    let t = l.route.lock().unwrap();
    let held = t
        .keys
        .values()
        .chain(t.pending.values())
        .filter(|times| !times.is_empty())
        .count();
    (held, t.debits)
}

#[test]
fn a_returned_debit_frees_both_windows() {
    let (l, clock) = ledger(small(8));
    clock.at(1_000);
    for _ in 0..10 {
        drop(RouteQuota::new(&l, A).reserve().unwrap());
    }
    assert_eq!(route(&l), (0, 0));
    // Ten returned units left the 3 per 60 s and the 5 per 3,600 s untouched.
    for _ in 0..3 {
        RouteQuota::new(&l, A).reserve().unwrap().keep();
    }
    assert!(matches!(
        RouteQuota::new(&l, A).reserve(),
        Err(Refused::Limit)
    ));
    clock.at(61_000);
    for _ in 0..2 {
        RouteQuota::new(&l, A).reserve().unwrap().keep();
    }
    assert!(matches!(
        RouteQuota::new(&l, A).reserve(),
        Err(Refused::Limit)
    ));
    assert_eq!(route(&l), (1, 5));
}

#[test]
fn a_kept_debit_counts_like_a_charge_and_ages_out_exactly() {
    let (l, clock) = ledger(small(8));
    clock.at(500);
    let quota = RouteQuota::new(&l, A);
    quota.reserve().unwrap().keep();
    l.charge(Keyspace::Route, A).unwrap();
    quota.reserve().unwrap().keep();
    assert!(matches!(quota.reserve(), Err(Refused::Limit)));
    clock.at(60_499);
    assert!(matches!(quota.reserve(), Err(Refused::Limit)));
    clock.at(60_500);
    assert!(quota.reserve().is_ok());
}

#[test]
fn a_return_needs_no_clock_and_takes_back_only_its_own_unit() {
    let (l, clock) = ledger(small(8));
    clock.at(7);
    let quota = RouteQuota::new(&l, A);
    quota.reserve().unwrap().keep();
    // A second unit in the same millisecond, still provisional when the clock fails.
    let pending = quota.reserve().unwrap();
    clock.fail(true);
    drop(pending);
    assert_eq!(route(&l), (1, 1), "one unit returned, the kept one stays");
    clock.fail(false);
    quota.reserve().unwrap().keep();
    quota.reserve().unwrap().keep();
    assert!(matches!(quota.reserve(), Err(Refused::Limit)));
}

#[test]
fn a_debit_returned_after_it_aged_out_changes_nothing() {
    let (l, clock) = ledger(small(8));
    clock.at(0);
    let late = RouteQuota::new(&l, A).reserve().unwrap();
    // An hour later a charge on another key sweeps the table: the provisional unit has aged out.
    clock.at(3_600_000);
    l.charge(Keyspace::Route, B).unwrap();
    assert_eq!(route(&l), (1, 1));
    drop(late);
    assert_eq!(route(&l), (1, 1));
    // A newer unit of the same key at a different time is not the one returned.
    let old = RouteQuota::new(&l, B).reserve().unwrap();
    clock.at(3_600_001);
    RouteQuota::new(&l, B).reserve().unwrap().keep();
    drop(old);
    assert_eq!(route(&l), (1, 2));
}

#[test]
fn the_route_handle_charges_only_its_route() {
    let (l, clock) = ledger(small(8));
    clock.at(9);
    let quota = RouteQuota::new(&l, A);
    for _ in 0..3 {
        quota.reserve().unwrap().keep();
    }
    assert_eq!(route(&l), (1, 3));
    assert_eq!(held(&l), (0, 0));
    assert_eq!(l.account.lock().unwrap().debits, 0);
    assert!(RouteQuota::new(&l, B).reserve().is_ok());
}

/// V2-META-030: neither handle can be printed. This fails to compile if either implements `Debug`.
#[test]
fn route_handles_are_not_debug() {
    trait AmbiguousIfDebug<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfDebug<()> for T {}
    impl<T: ?Sized + std::fmt::Debug> AmbiguousIfDebug<u8> for T {}
    <RouteQuota<'static> as AmbiguousIfDebug<_>>::check();
    <Debit<'static> as AmbiguousIfDebug<_>>::check();
}
