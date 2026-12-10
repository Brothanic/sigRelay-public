//! QUOTA-1 (V2-META-012, V2-RELAY-013/022): the login rate limit is charged per presented DeviceRef before any
//! lookup, shared by every connection of a relay process, and refused with outer TRY_LATER and no entries.
//! QUOTA-2: the route limit over the same real edge and TLS, refused with inner TRY_LATER inside OK.
//! PROTO only: login is disabled outside it (V2-GATE-007), before any charge.
use super::{
    stream_suite::{backend, Live},
    tls_fixture::{Backend, F},
    *,
};
use sigrelay_relay_conformance::{
    limits::{ledger, route_limited, ManualClock},
    suite::{self, Fixture},
};
use sigrelay_relay_interface::{
    rate::{Policy, Window},
    RelayPort,
};
use std::{
    cell::Cell,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    time::Duration,
};

/// The service policy with the login ceiling lowered to `limit` per 60 s.
fn login_limit(limit: u32) -> Policy {
    let mut policy = Policy::service();
    policy.login.windows = vec![Window {
        width_ms: 60_000,
        limit,
    }];
    policy
}
/// Counts I2 lookups, to show a throttled challenge makes none.
struct Counted(Device, Cell<usize>);
impl Devices for Counted {
    fn current(&self, device: [u8; 32]) -> Result<(Principal, SharePin, AuthPin), Error> {
        self.1.set(self.1.get() + 1);
        self.0.current(device)
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        deadline.check()?;
        self.current(device)
    }
    fn admit(&self, p: Principal, r: [u8; 32]) -> Result<(), Error> {
        self.0.admit(p, r)
    }
}
/// Status and entry count of a LOGIN_CHALLENGE for `device`, answered at relay wall clock `clock`.
fn ask(s: &mut Connection, d: &impl Devices, device: [u8; 32], clock: u64) -> (u16, u16) {
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend(device);
    let r = request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap());
    let mut store = Store(0);
    let response = s
        .exchange(Request::decode(MESSAGES, &r).unwrap(), clock, d, &mut store)
        .unwrap();
    assert_eq!(store.0, 0, "login never reaches storage");
    let bytes = response.as_bytes();
    (
        u16::from_be_bytes([bytes[88], bytes[89]]),
        u16::from_be_bytes([bytes[90], bytes[91]]),
    )
}
const ISSUED: (u16, u16) = (0x9200, 1);
const TRY_LATER: (u16, u16) = (0x9203, 0);
const REJECTED: (u16, u16) = (0x9204, 0);

#[test]
fn login_challenge_is_charged_per_presented_ref_before_any_lookup() {
    let clock = ManualClock::default();
    let (mut s, _c) = pair_with(ledger(login_limit(2), &clock));
    let d = Counted(Device::new(), Cell::new(0));
    assert_eq!(ask(&mut s, &d, [1; 32], 100), ISSUED);
    assert_eq!(ask(&mut s, &d, [1; 32], 100), ISSUED);
    assert_eq!(d.1.get(), 2);
    assert_eq!(ask(&mut s, &d, [1; 32], 100), TRY_LATER);
    assert_eq!(d.1.get(), 2, "no lookup for a throttled attempt");
    // An unknown ref is charged too, before the lookup that misses (V2-RELAY-013). The prototype still answers a
    // miss with REJECTED; the A6 decoy answer is a separate lane.
    assert_eq!(ask(&mut s, &d, [9; 32], 100), REJECTED);
    assert_eq!(ask(&mut s, &d, [9; 32], 100), REJECTED);
    assert_eq!(d.1.get(), 4);
    assert_eq!(ask(&mut s, &d, [9; 32], 100), TRY_LATER);
    assert_eq!(d.1.get(), 4);
}

#[test]
fn login_limit_is_shared_by_connections_and_reconnects_and_cleared_by_a_restart() {
    let clock = ManualClock::default();
    let limits = ledger(login_limit(2), &clock);
    let d = Device::new();
    let (mut a, _) = pair_with(limits.clone());
    let (mut b, _) = pair_with(limits.clone());
    assert_eq!(ask(&mut a, &d, [1; 32], 100), ISSUED);
    assert_eq!(ask(&mut b, &d, [1; 32], 100), ISSUED);
    let (mut c, _) = pair_with(limits.clone());
    assert_eq!(ask(&mut c, &d, [1; 32], 100), TRY_LATER);
    // A disconnect and a fresh TLS connection keep the count.
    a.disconnect();
    drop(a);
    let (mut again, _) = pair_with(limits.clone());
    assert_eq!(ask(&mut again, &d, [1; 32], 100), TRY_LATER);
    // A relay process restart builds a new, empty ledger (memory only, V2-META-010).
    let (mut restarted, _) = pair_with(ledger(login_limit(2), &clock));
    assert_eq!(ask(&mut restarted, &d, [1; 32], 100), ISSUED);
}

#[test]
fn a_throttled_challenge_issues_nothing_and_leaves_a_pending_one() {
    let clock = ManualClock::default();
    let limits = ledger(login_limit(1), &clock);
    let d = Device::new();
    let mut store = Store(0);
    let (mut s, c) = pair_with(limits.clone());
    let issued = challenge(&mut s, &d, &mut store);
    // TRY_LATER changes no state (V2-RELAY-022): the earlier challenge stays pending and completes.
    assert_eq!(ask(&mut s, &d, [1; 32], 100), TRY_LATER);
    let p = proof(&issued, &d, &c);
    assert!(login(&mut s, &d, &mut store, &p, 102));
    // On a connection whose only challenge was throttled, LOGIN finds no pending challenge.
    let (mut t, _) = pair_with(limits);
    assert_eq!(ask(&mut t, &d, [1; 32], 100), TRY_LATER);
    assert!(t.pending.is_none());
    assert!(!login(&mut t, &d, &mut store, &p, 102));
    assert!(t.session.is_none());
    assert_eq!(store.0, 0);
}

#[test]
fn login_window_slides_on_the_elapsed_clock_only() {
    let clock = ManualClock::default();
    clock.set(5_000);
    let (mut s, _) = pair_with(ledger(login_limit(2), &clock));
    let d = Device::new();
    assert_eq!(ask(&mut s, &d, [1; 32], 100), ISSUED);
    assert_eq!(ask(&mut s, &d, [1; 32], 100), ISSUED);
    // The relay wall clock a day ahead does not age the debits.
    assert_eq!(ask(&mut s, &d, [1; 32], 86_400_100), TRY_LATER);
    clock.set(64_999);
    assert_eq!(ask(&mut s, &d, [1; 32], 100), TRY_LATER);
    clock.set(65_000);
    assert_eq!(ask(&mut s, &d, [1; 32], 100), ISSUED);
    // A failed elapsed clock fails closed with the same refusal.
    clock.set(200_000);
    clock.fail(true);
    assert_eq!(ask(&mut s, &d, [1; 32], 100), TRY_LATER);
    clock.fail(false);
    assert_eq!(ask(&mut s, &d, [1; 32], 100), ISSUED);
}

/// The stream-suite backend with an enrollment switch: while `enrolled` is false the presented ref has no device
/// record, so the I2 lookup misses as for a never-assigned or removed ref.
#[derive(Clone)]
struct Enrolling(Live, Arc<AtomicBool>);
impl Devices for Enrolling {
    fn current(&self, device: [u8; 32]) -> Result<(Principal, SharePin, AuthPin), Error> {
        if !self.1.load(Ordering::SeqCst) {
            return Err(Error::Rejected);
        }
        self.0.current(device)
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        if !self.1.load(Ordering::SeqCst) {
            return Err(Error::Rejected);
        }
        self.0.login_current(device, deadline)
    }
    fn admit(&self, p: Principal, r: [u8; 32]) -> Result<(), Error> {
        self.0.admit(p, r)
    }
}
impl Backend for Enrolling {
    type Store = <Live as Backend>::Store;
    fn storage(&self, fetches: Arc<AtomicUsize>) -> Self::Store {
        self.0.storage(fetches)
    }
    fn enabled(&self, v: bool) {
        self.0.enabled(v);
    }
    fn generation(&self, v: u64) {
        self.0.generation(v);
    }
    fn enrolled_after(&self, v: u64) {
        self.0.enrolled_after(v);
    }
    fn eligible(&self, v: bool) {
        self.0.eligible(v);
    }
    fn currency(&self, v: [u64; 2]) {
        self.0.currency(v);
    }
    fn clock(&self, v: u64) {
        self.0.clock(v);
    }
    fn messaging(&self, v: bool) {
        self.0.messaging(v);
    }
    fn foreign_route(&self) -> [u8; 32] {
        self.0.foreign_route()
    }
}
/// Status and entry count of a LOGIN_CHALLENGE for the fixture ref over a fresh real TLS connection.
fn attempt<B: Backend>(f: &F<B>) -> (u16, u16) {
    let mut p = f.transport();
    let r = suite::request(
        Operation::LoginChallenge,
        &[&suite::reference(0x9607, [1; 32])],
    );
    let response = p.exchange(Request::decode(MESSAGES, &r).unwrap()).unwrap();
    let bytes = response.as_bytes();
    (
        u16::from_be_bytes([bytes[88], bytes[89]]),
        u16::from_be_bytes([bytes[90], bytes[91]]),
    )
}

#[test]
fn login_limit_over_real_tls_spans_listeners_and_device_state() {
    let clock = ManualClock::default();
    let limits = ledger(login_limit(2), &clock);
    let live = backend();
    // Two listeners of one serving process share its ledger.
    let one = F::with_limits(live.clone(), Duration::from_millis(100), limits.clone());
    let two = F::with_limits(live, Duration::from_millis(100), limits);
    let _first = one.port();
    let _second = two.port();
    assert_eq!(attempt(&one), TRY_LATER);
    assert_eq!(attempt(&two), TRY_LATER);
    // Disablement and a generation change neither reset nor re-key the count, and the refusal does not depend
    // on the device's state.
    one.enabled(false);
    assert_eq!(attempt(&one), TRY_LATER);
    one.enabled(true);
    one.generation(3);
    assert_eq!(attempt(&two), TRY_LATER);
    one.generation(2);
    clock.advance(60_000);
    let _third = two.port();
}

#[test]
fn login_limit_over_real_tls_survives_enrollment_removal_and_disablement() {
    let clock = ManualClock::default();
    clock.set(10_000);
    let enrolled = Arc::new(AtomicBool::new(false));
    let f = F::with_limits(
        Enrolling(backend(), enrolled.clone()),
        Duration::from_millis(100),
        ledger(login_limit(2), &clock),
    );
    // A ref with no device record is charged before the lookup that misses (V2-RELAY-013).
    assert_eq!(attempt(&f), REJECTED);
    assert_eq!(attempt(&f), REJECTED);
    assert_eq!(attempt(&f), TRY_LATER);
    // Enrolling that same ref neither resets nor re-keys its count (V2-META-012): each new connection gets the
    // same empty outer TRY_LATER.
    enrolled.store(true, Ordering::SeqCst);
    assert_eq!(attempt(&f), TRY_LATER);
    // Nor do disablement and removal.
    f.enabled(false);
    assert_eq!(attempt(&f), TRY_LATER);
    f.enabled(true);
    enrolled.store(false, Ordering::SeqCst);
    assert_eq!(attempt(&f), TRY_LATER);
    enrolled.store(true, Ordering::SeqCst);
    // Until expiry: refused at 69,999, and the enrolled ref logs in at exactly 70,000.
    clock.set(69_999);
    assert_eq!(attempt(&f), TRY_LATER);
    clock.set(70_000);
    let _logged_in = f.port();
}

/// The outer status and the inner `SubmitResultCore` status of a `SUBMIT` of fixture envelope `id`.
fn send(p: &mut impl RelayPort, id: u8) -> (u16, u16) {
    let bytes = suite::submit(p, id);
    let entries = suite::entries(&bytes);
    (
        u16::from_be_bytes([bytes[88], bytes[89]]),
        u16::from_be_bytes([entries[0][24], entries[0][25]]),
    )
}

#[test]
fn route_limit_over_real_tls_spans_connections_and_listeners() {
    let clock = ManualClock::default();
    let limits = route_limited(&clock);
    let live = backend();
    let one = F::with_limits(live.clone(), Duration::from_millis(100), limits.clone());
    suite::route_limits(&one, &clock);
    // The suite ends at 3,601,000 ms with one unit in the minute. A second listener of the same serving process
    // sees it: two more, then inner TRY_LATER inside OK.
    let two = F::with_limits(live, Duration::from_millis(100), limits);
    let mut p = two.port();
    assert_eq!(send(&mut p, 11), (0x9200, 0x9201));
    assert_eq!(send(&mut p, 12), (0x9200, 0x9201));
    assert_eq!(send(&mut p, 13), (0x9200, 0x9203));
}
