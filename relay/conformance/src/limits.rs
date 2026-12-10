//! Rate ledgers for fixtures (V2-META-012). Tests of the ceilings inject their own policy and a [`ManualClock`];
//! suites about other behaviour share one [`unmetered`] ledger per fixture, as a serving process would.
use sigrelay_relay_interface::rate::{Elapsed, Ledger, Policy, Window};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};

/// An elapsed clock the test sets by hand; it reads `None` while failed.
#[derive(Clone, Default)]
pub struct ManualClock {
    now: Arc<AtomicU64>,
    failed: Arc<AtomicBool>,
}
impl ManualClock {
    pub fn set(&self, ms: u64) {
        self.now.store(ms, Ordering::SeqCst);
    }
    pub fn advance(&self, ms: u64) {
        let now = self.now.load(Ordering::SeqCst);
        self.now.store(now.saturating_add(ms), Ordering::SeqCst);
    }
    pub fn fail(&self, failed: bool) {
        self.failed.store(failed, Ordering::SeqCst);
    }
}
impl Elapsed for ManualClock {
    fn elapsed_ms(&self) -> Option<u64> {
        (!self.failed.load(Ordering::SeqCst)).then(|| self.now.load(Ordering::SeqCst))
    }
}

/// A ledger over `policy` on `clock`.
pub fn ledger(policy: Policy, clock: &ManualClock) -> Arc<Ledger> {
    Arc::new(Ledger::new(policy, Box::new(clock.clone())).unwrap_or_else(|_| panic_policy()))
}

/// The service windows with every ceiling lifted, on a clock that stands still, so a suite may log one fixture
/// device in as often as it needs. The service ceilings themselves are tested in relay/edge and relay/interface.
pub fn unmetered() -> Arc<Ledger> {
    let mut policy = Policy::service();
    for limits in [&mut policy.route, &mut policy.account, &mut policy.login] {
        for window in &mut limits.windows {
            window.limit = u32::MAX;
        }
    }
    ledger(policy, &ManualClock::default())
}

/// Route ceilings of [`route_limited`]: 3 per 60 s and 5 per 3,600 s.
pub const ROUTE_MINUTE: u32 = 3;
pub const ROUTE_HOUR: u32 = 5;

/// The service windows on `clock` with the route ceilings lowered to [`ROUTE_MINUTE`] per 60 s and [`ROUTE_HOUR`]
/// per 3,600 s, and the login and account ceilings lifted, for [`crate::suite::route_limits`].
pub fn route_limited(clock: &ManualClock) -> Arc<Ledger> {
    let mut policy = Policy::service();
    policy.route.windows = vec![
        Window {
            width_ms: 60_000,
            limit: ROUTE_MINUTE,
        },
        Window {
            width_ms: 3_600_000,
            limit: ROUTE_HOUR,
        },
    ];
    for limits in [&mut policy.account, &mut policy.login] {
        for window in &mut limits.windows {
            window.limit = u32::MAX;
        }
    }
    ledger(policy, clock)
}

#[allow(clippy::panic, reason = "fixture setup with a fixed, valid policy")]
fn panic_policy() -> ! {
    panic!("fixture rate policy is invalid")
}
