#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic ledger fixtures and assertions"
)]
use super::*;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};

#[derive(Clone, Default)]
struct Manual(Arc<AtomicU64>, Arc<AtomicBool>);
impl Manual {
    fn at(&self, ms: u64) -> &Self {
        self.0.store(ms, Ordering::SeqCst);
        self
    }
    fn fail(&self, failed: bool) {
        self.1.store(failed, Ordering::SeqCst);
    }
}
impl Elapsed for Manual {
    fn elapsed_ms(&self) -> Option<u64> {
        (!self.1.load(Ordering::SeqCst)).then(|| self.0.load(Ordering::SeqCst))
    }
}
fn window(width_ms: u64, limit: u32) -> Window {
    Window { width_ms, limit }
}
fn limits(windows: Vec<Window>, max_keys: usize, max_debits: usize) -> Limits {
    Limits {
        windows,
        max_keys,
        max_debits,
    }
}
/// Injected lower ceilings: route 3 per 60 s and 5 per 3,600 s, account 2 per 60 s, login 2 per 60 s, at most
/// `keys` keys and 1,000 debits each.
fn small(keys: usize) -> Policy {
    Policy {
        route: limits(vec![window(60_000, 3), window(3_600_000, 5)], keys, 1_000),
        account: limits(vec![window(60_000, 2)], keys, 1_000),
        login: limits(vec![window(60_000, 2)], keys, 1_000),
    }
}
fn ledger(policy: Policy) -> (Ledger, Manual) {
    let clock = Manual::default();
    (Ledger::new(policy, Box::new(clock.clone())).unwrap(), clock)
}
/// Keys and debits held by the login table, read without charging.
fn held(l: &Ledger) -> (usize, usize) {
    let t = l.login.lock().unwrap();
    (t.keys.len() + t.pending.len(), t.debits)
}
/// Allocated timestamp slots of a table, checked against the bound `2 * debits + 4 * keys`.
fn slots(t: &Mutex<Table>) -> usize {
    let t = t.lock().unwrap();
    let lists = || t.keys.values().chain(t.pending.values());
    let total: usize = lists().map(VecDeque::capacity).sum();
    for times in lists() {
        assert!(
            times.capacity() <= 2 * times.len() + 4,
            "one list over its slot bound"
        );
    }
    assert!(
        total <= 2 * t.debits + 4 * (t.keys.len() + t.pending.len()),
        "table over its slot bound"
    );
    total
}
const A: [u8; 32] = [0xA; 32];
const B: [u8; 32] = [0xB; 32];

#[test]
fn service_policy_pins_the_signed_ceilings() {
    let p = Policy::service();
    assert_eq!(
        p.route.windows,
        [window(60_000, 120), window(3_600_000, 3_000)]
    );
    assert_eq!(
        p.account.windows,
        [window(60_000, 20), window(3_600_000, 100)]
    );
    assert_eq!(p.login.windows, [window(60_000, 6)]);
    assert_eq!(
        [p.route.max_keys, p.account.max_keys, p.login.max_keys],
        [16_384, 16_384, 65_536]
    );
    assert_eq!(
        [p.route.max_debits, p.account.max_debits, p.login.max_debits],
        [1_048_576, 1_048_576, 6 * 65_536]
    );
    assert!(Ledger::new(p, Box::new(Manual::default())).is_ok());
}

#[test]
fn the_minute_window_is_exact_at_its_boundary() {
    let (l, clock) = ledger(small(8));
    for t in 0..3 {
        clock.at(t);
        assert_eq!(l.charge(Keyspace::Route, A), Ok(()), "debit {t} of 3");
    }
    clock.at(3);
    assert_eq!(l.charge(Keyspace::Route, A), Err(Refused::Limit));
    // The debit at 0 counts through 59,999 and ages out at exactly 60,000.
    clock.at(59_999);
    assert_eq!(l.charge(Keyspace::Route, A), Err(Refused::Limit));
    clock.at(60_000);
    assert_eq!(l.charge(Keyspace::Route, A), Ok(()));
    assert_eq!(l.charge(Keyspace::Route, A), Err(Refused::Limit));
    clock.at(60_001);
    assert_eq!(l.charge(Keyspace::Route, A), Ok(()));
}

#[test]
fn the_hour_window_is_exact_at_its_boundary() {
    let (l, clock) = ledger(small(8));
    // Five debits spread so the 60 s window never binds.
    for t in [0, 1, 2, 120_000, 120_001] {
        clock.at(t);
        assert_eq!(l.charge(Keyspace::Route, A), Ok(()), "debit at {t}");
    }
    clock.at(240_000);
    assert_eq!(l.charge(Keyspace::Route, A), Err(Refused::Limit));
    // Just before expiry the hour is full; at t + 3,600,000 each debit ages out, one millisecond at a time.
    clock.at(3_599_999);
    assert_eq!(l.charge(Keyspace::Route, A), Err(Refused::Limit));
    clock.at(3_600_000);
    assert_eq!(
        l.charge(Keyspace::Route, A),
        Ok(()),
        "the debit at 0 aged out"
    );
    assert_eq!(l.charge(Keyspace::Route, A), Err(Refused::Limit));
    clock.at(3_600_001);
    assert_eq!(
        l.charge(Keyspace::Route, A),
        Ok(()),
        "the debit at 1 aged out"
    );
    clock.at(3_600_002);
    assert_eq!(
        l.charge(Keyspace::Route, A),
        Ok(()),
        "the debit at 2 aged out"
    );
    clock.at(3_600_003);
    assert_eq!(l.charge(Keyspace::Route, A), Err(Refused::Limit));
}

#[test]
fn the_signed_request_ceilings_free_the_hour_exactly() {
    // Review example (QUOTA-01): five groups of 20 at 0, 60, 120, 180 and 240 s fill the hour of 100.
    let (l, clock) = ledger(Policy::service());
    for group in 0..5u64 {
        clock.at(group * 60_000);
        for _ in 0..20 {
            assert_eq!(l.charge(Keyspace::Account, A), Ok(()));
        }
        assert_eq!(l.charge(Keyspace::Account, A), Err(Refused::Limit));
    }
    clock.at(300_000);
    assert_eq!(
        l.charge(Keyspace::Account, A),
        Err(Refused::Limit),
        "hour full"
    );
    clock.at(3_599_999);
    assert_eq!(l.charge(Keyspace::Account, A), Err(Refused::Limit));
    // At 3,600 s only 80 remain in the hour and the minute is empty: 20 more are admitted, and no more.
    clock.at(3_600_000);
    for _ in 0..20 {
        assert_eq!(l.charge(Keyspace::Account, A), Ok(()));
    }
    assert_eq!(l.charge(Keyspace::Account, A), Err(Refused::Limit));
}

#[test]
fn every_attempt_matches_an_exact_sliding_window_model() {
    let windows = [window(1_000, 4), window(10_000, 12)];
    let policy = Policy {
        route: limits(windows.to_vec(), 4, 1_000),
        ..small(4)
    };
    let (l, clock) = ledger(policy);
    let (mut t, mut seed, mut admitted) = (0u64, 7u64, Vec::new());
    for _ in 0..3_000 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        t += (seed >> 33) % 400;
        clock.at(t);
        let expected = windows.iter().all(|w| {
            let inside = admitted.iter().filter(|a| **a + w.width_ms > t).count();
            inside < w.limit as usize
        });
        let got = l.charge(Keyspace::Route, A);
        assert_eq!(got.is_ok(), expected, "attempt at {t}");
        slots(&l.route);
        if expected {
            admitted.push(t);
        }
    }
    assert!(admitted.len() > 100, "the windows slide");
}

#[test]
fn a_refusal_debits_nothing_and_never_extends_the_window() {
    let (l, clock) = ledger(small(8));
    clock.at(100);
    l.charge(Keyspace::Login, A).unwrap();
    l.charge(Keyspace::Login, A).unwrap();
    for t in (101..60_100).step_by(997) {
        clock.at(t);
        assert_eq!(l.charge(Keyspace::Login, A), Err(Refused::Limit));
    }
    clock.at(60_100);
    assert_eq!(l.charge(Keyspace::Login, A), Ok(()));
    assert_eq!(l.charge(Keyspace::Login, A), Ok(()));
    assert_eq!(l.charge(Keyspace::Login, A), Err(Refused::Limit));
    assert_eq!(held(&l), (1, 2));
}

#[test]
fn keys_and_keyspaces_are_independent() {
    let (l, clock) = ledger(small(8));
    clock.at(5);
    for _ in 0..2 {
        l.charge(Keyspace::Login, A).unwrap();
    }
    assert_eq!(l.charge(Keyspace::Login, A), Err(Refused::Limit));
    // The same 32 octets in another keyspace, and another key, have their own counts.
    assert_eq!(l.charge(Keyspace::Login, B), Ok(()));
    assert_eq!(l.charge(Keyspace::Account, A), Ok(()));
    assert_eq!(l.charge(Keyspace::Route, A), Ok(()));
}

#[test]
fn a_full_key_table_refuses_new_keys_and_never_evicts_a_live_debit() {
    let (l, clock) = ledger(small(4));
    clock.at(0);
    // A spray of distinct keys up to the ceiling.
    for k in 0..4u8 {
        assert_eq!(l.charge(Keyspace::Login, [k; 32]), Ok(()));
    }
    for k in 4..100u8 {
        clock.at(u64::from(k));
        assert_eq!(l.charge(Keyspace::Login, [k; 32]), Err(Refused::Full));
    }
    // Keys already held keep their own limit: key 0 has one unit left, and was not evicted.
    assert_eq!(l.charge(Keyspace::Login, [0; 32]), Ok(()));
    assert_eq!(l.charge(Keyspace::Login, [0; 32]), Err(Refused::Limit));
    assert_eq!(held(&l), (4, 5));
    // Other keyspaces have their own table.
    assert_eq!(l.charge(Keyspace::Account, [9; 32]), Ok(()));
    // Once the debits at 0 age out, the next sweep frees their keys; key 0 keeps its debit at 99 until 60,099.
    clock.at(60_098);
    assert_eq!(l.charge(Keyspace::Login, [200; 32]), Ok(()));
    assert_eq!(
        l.charge(Keyspace::Login, [0; 32]),
        Ok(()),
        "only the debit at 99 is live"
    );
    assert_eq!(l.charge(Keyspace::Login, [0; 32]), Err(Refused::Limit));
}

#[test]
fn a_full_debit_budget_refuses_every_key_until_debits_age_out() {
    let policy = Policy {
        login: limits(vec![window(60_000, 5)], 8, 6),
        ..small(8)
    };
    let (l, clock) = ledger(policy);
    clock.at(10);
    for key in [A, A, A, B, B, B] {
        l.charge(Keyspace::Login, key).unwrap();
    }
    assert_eq!(l.charge(Keyspace::Login, A), Err(Refused::Full));
    assert_eq!(l.charge(Keyspace::Login, [3; 32]), Err(Refused::Full));
    assert_eq!(held(&l), (2, 6), "the refused new key left nothing behind");
    clock.at(60_010);
    assert_eq!(l.charge(Keyspace::Login, [3; 32]), Ok(()));
    assert_eq!(held(&l), (1, 1));
}

#[test]
fn reclaim_empties_an_idle_keyspace_without_a_charge() {
    let (l, clock) = ledger(small(8));
    clock.at(0);
    l.charge(Keyspace::Login, A).unwrap();
    l.charge(Keyspace::Login, B).unwrap();
    clock.at(30_000);
    l.charge(Keyspace::Login, A).unwrap();
    assert_eq!(held(&l), (2, 3));
    // From here on no charge arrives; only the host's reclaim cadence runs. Expired state goes within one sweep
    // interval (SWEEP_MS) of its expiry; live state is never touched.
    clock.at(59_999);
    l.reclaim();
    assert_eq!(held(&l), (2, 3), "every debit is still live");
    clock.at(60_500);
    l.reclaim();
    assert_eq!(held(&l), (2, 3), "the next sweep is due at 60,999");
    clock.at(60_999);
    l.reclaim();
    assert_eq!(held(&l), (1, 1), "B and A's first debit aged out at 60,000");
    // A clock that fails or steps back changes nothing, live or expired.
    clock.fail(true);
    clock.at(500_000);
    l.reclaim();
    assert_eq!(held(&l), (1, 1));
    clock.fail(false);
    clock.at(59_000);
    l.reclaim();
    assert_eq!(held(&l), (1, 1));
    clock.at(89_999);
    l.reclaim();
    assert_eq!(held(&l), (1, 1), "A's debit at 30,000 is live until 90,000");
    clock.at(90_999);
    l.reclaim();
    assert_eq!(held(&l), (0, 0), "nothing of an idle keyspace remains");
}

#[test]
fn reclaim_keeps_live_counts_and_runs_at_most_once_a_second() {
    let (l, clock) = ledger(small(8));
    clock.at(1_000);
    l.charge(Keyspace::Login, A).unwrap();
    clock.at(2_000);
    l.charge(Keyspace::Login, A).unwrap();
    l.charge(Keyspace::Login, B).unwrap();
    clock.at(61_000);
    l.reclaim();
    assert_eq!(held(&l), (2, 2));
    // The sweep at 61,000 is the last one until 62,000.
    clock.at(61_999);
    l.reclaim();
    assert_eq!(held(&l), (2, 2));
    // A's remaining debit still counts: one more unit, then the limit.
    assert_eq!(l.charge(Keyspace::Login, A), Ok(()));
    assert_eq!(l.charge(Keyspace::Login, A), Err(Refused::Limit));
    clock.at(62_000);
    l.reclaim();
    assert_eq!(held(&l), (1, 1), "B left; A keeps its debit at 61,999");
}

#[test]
fn queue_memory_follows_live_debits_after_bursts_and_reclaim() {
    // QUOTA-04: sequential high-water marks across keys that each keep a live debit. Each key bursts to its
    // ceiling once; afterwards only its live debits may hold memory.
    let policy = Policy {
        login: limits(vec![window(60_000, 3_000)], 8, 100_000),
        ..small(8)
    };
    let (l, clock) = ledger(policy);
    let capacity = |k: u8| l.login.lock().unwrap().keys[&[k; 32]].capacity();
    for k in 0..8u8 {
        let base = u64::from(k) * 61_000;
        clock.at(base);
        for _ in 0..2_999 {
            l.charge(Keyspace::Login, [k; 32]).unwrap();
        }
        assert!(capacity(k) >= 2_999, "the burst allocated its peak");
        // Keep-alives 30 s apart: every key bursted so far always holds a live debit.
        clock.at(base + 30_000);
        for j in 0..=k {
            l.charge(Keyspace::Login, [j; 32]).unwrap();
        }
        // The burst ages out at base + 60,000. Reclaim alone, without a charge to this key, compacts its list.
        clock.at(base + 60_000);
        l.reclaim();
        assert_eq!(held(&l).0, usize::from(k) + 1, "no live key was dropped");
        assert_eq!(l.login.lock().unwrap().keys[&[k; 32]].len(), 1);
        assert!(capacity(k) <= 6, "after the burst and reclaim");
        assert!(slots(&l.login) <= 6 * (usize::from(k) + 1));
        for j in 0..=k {
            l.charge(Keyspace::Login, [j; 32]).unwrap();
        }
        slots(&l.login);
    }
    assert_eq!(held(&l).0, 8, "no key was evicted");
}

#[test]
fn the_reclaimer_thread_cleans_an_idle_ledger_and_ends_with_it() {
    let (l, clock) = ledger(small(8));
    let l = Arc::new(l);
    clock.at(0);
    l.charge(Keyspace::Login, A).unwrap();
    let reclaimer = Ledger::spawn_reclaimer(&l, std::time::Duration::from_millis(5)).unwrap();
    // No charge and no host loop: the thread alone removes the expired state.
    clock.at(61_000);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while held(&l) != (0, 0) {
        assert!(
            std::time::Instant::now() < deadline,
            "reclaimer did not clean up"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // It holds only a weak reference and ends after the ledger is dropped.
    drop(l);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !reclaimer.is_finished() {
        assert!(
            std::time::Instant::now() < deadline,
            "reclaimer outlived its ledger"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    reclaimer.join().unwrap();
}

#[test]
fn clock_failure_or_regression_refuses_without_reset_or_widening() {
    let (l, clock) = ledger(small(8));
    clock.at(1_000);
    l.charge(Keyspace::Login, A).unwrap();
    l.charge(Keyspace::Login, A).unwrap();
    clock.fail(true);
    assert_eq!(l.charge(Keyspace::Login, B), Err(Refused::Clock));
    clock.fail(false);
    // A clock that steps back refuses every key of that table and keeps the counts.
    clock.at(999);
    assert_eq!(l.charge(Keyspace::Login, B), Err(Refused::Clock));
    clock.at(61_000);
    assert_eq!(l.charge(Keyspace::Login, A), Ok(()), "debits aged out");
    assert_eq!(l.charge(Keyspace::Login, A), Ok(()));
    assert_eq!(
        l.charge(Keyspace::Login, A),
        Err(Refused::Limit),
        "nothing reset"
    );
}

#[test]
fn one_ledger_is_shared_by_concurrent_charges() {
    let policy = Policy {
        login: limits(vec![window(60_000, 50)], 8, 1_000),
        ..small(8)
    };
    let (l, clock) = ledger(policy);
    clock.at(7);
    let l = Arc::new(l);
    let admitted = Arc::new(AtomicU64::new(0));
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let (l, admitted) = (l.clone(), admitted.clone());
            std::thread::spawn(move || {
                for _ in 0..20 {
                    if l.charge(Keyspace::Login, A).is_ok() {
                        admitted.fetch_add(1, Ordering::SeqCst);
                    }
                    l.reclaim();
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(admitted.load(Ordering::SeqCst), 50);
}

#[test]
fn a_new_ledger_starts_empty() {
    // Memory only (V2-META-010/012): a relay process restart builds a new ledger, and nothing carries over.
    let (l, clock) = ledger(small(8));
    clock.at(10);
    l.charge(Keyspace::Login, A).unwrap();
    l.charge(Keyspace::Login, A).unwrap();
    assert_eq!(l.charge(Keyspace::Login, A), Err(Refused::Limit));
    drop(l);
    let restarted = Ledger::new(small(8), Box::new(clock.clone())).unwrap();
    assert_eq!(restarted.charge(Keyspace::Login, A), Ok(()));
}

#[test]
fn invalid_policies_are_refused() {
    let bad = [
        limits(vec![], 1, 1),
        limits(vec![window(60_000, 2)], 0, 1),
        limits(vec![window(60_000, 2)], 1, 0),
        limits(vec![window(0, 2)], 1, 1),
        limits(vec![window(60_000, 0)], 1, 1),
    ];
    for login in bad {
        let policy = Policy { login, ..small(1) };
        assert!(Ledger::new(policy, Box::new(Manual::default())).is_err());
    }
}

/// V2-META-030: the counters cannot be printed. This fails to compile if `Ledger` or its table implements `Debug`.
#[test]
fn ledger_types_are_not_debug() {
    trait AmbiguousIfDebug<A> {
        fn check() {}
    }
    impl<T: ?Sized> AmbiguousIfDebug<()> for T {}
    impl<T: ?Sized + std::fmt::Debug> AmbiguousIfDebug<u8> for T {}
    <Ledger as AmbiguousIfDebug<_>>::check();
    <Table as AmbiguousIfDebug<_>>::check();
}

mod debit;
mod memory;
