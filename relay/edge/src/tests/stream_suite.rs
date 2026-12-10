use super::*;
use sigrelay_native::transport::Transport;
use sigrelay_relay_conformance::{
    reference::*,
    suite::{self, Fixture},
};
use sigrelay_relay_interface::{storage::Read, RelayPort, StreamId};
use std::{
    sync::{Mutex, TryLockError},
    time::Duration,
};
// Event delivery gets load margin but must beat the 30 s liveness heartbeat.
const WAKE_BOUND: Duration = Duration::from_secs(5);

pub(super) struct Shared {
    memory: Arc<Mutex<Memory>>,
    fetches: Arc<std::sync::atomic::AtomicUsize>,
    after_page: Option<fn(&mut Memory)>,
}
impl Storage for Shared {
    fn check_page_authority(
        &mut self,
        mut r: Read,
        grant: Option<AuthorityId>,
        first: Option<u64>,
    ) -> Result<(), Error> {
        r.principal.account = ACCOUNT;
        r.principal.device = DEVICE;
        self.memory
            .lock()
            .unwrap()
            .check_page_authority(r, grant, first)
    }

    fn read_page(
        &mut self,
        mut r: Read,
        grant: &mut Option<AuthorityId>,
    ) -> Result<Vec<Vec<u8>>, Error> {
        r.principal.account = ACCOUNT;
        r.principal.device = DEVICE;
        self.fetches
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut memory = self.memory.lock().unwrap();
        let result = memory.read_page(r, grant);
        if let Some(change) = self
            .after_page
            .take_if(|_| result.as_ref().is_ok_and(|entries| entries.len() > 1))
        {
            change(&mut memory);
        }
        result
    }

    fn execute(&mut self, input: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        if let Input::Fetch(r) = input {
            return self.read_page(r, &mut None);
        }
        let (generation, enrollment) = match &input {
            Input::Fetch(r) => (r.principal.generation, r.principal.enrollment),
            Input::Submit(a) => (a.generation, a.enrollment),
            Input::Cursor { principal, .. } | Input::HighWater { principal, .. } => {
                (principal.generation, principal.enrollment)
            }
        };
        let principal = Principal {
            account: ACCOUNT,
            device: DEVICE,
            generation,
            enrollment,
        };
        // The crypto fixture's device/account differ from the storage fixture's
        // public IDs. Translate only fixture identity, never production input.
        let input = match input {
            Input::Fetch(r) => Input::Fetch(Read { principal, ..r }),
            Input::Submit(mut a) => {
                a.account = ACCOUNT;
                a.device = DEVICE;
                Input::Submit(a)
            }
            Input::Cursor {
                queue,
                seq,
                ordinal,
                ..
            } => Input::Cursor {
                principal,
                queue,
                seq,
                ordinal,
            },
            Input::HighWater { queue, .. } => Input::HighWater { principal, queue },
        };
        self.memory.lock().unwrap().execute(input)
    }
}
#[derive(Clone)]
pub(super) struct Live(Arc<Mutex<Memory>>, Option<fn(&mut Memory)>);
impl Live {
    fn binding(memory: &Memory, d: [u8; 32]) -> Result<DeviceKeys, Error> {
        if !memory.enabled {
            return Err(Error::Rejected);
        }
        // Cache the synthetic public binding so clocked exchanges measure the wait,
        // without repeatedly signing and verifying a rotation certificate.
        static BINDING: OnceLock<(Principal, SharePin, AuthPin)> = OnceLock::new();
        let (mut principal, share, auth) = BINDING
            .get_or_init(|| Device::new().current([1; 32]).unwrap())
            .clone();
        if principal.device != d {
            return Err(Error::Rejected);
        }
        principal.generation = memory.generation;
        principal.enrollment = memory.enrollment(DEVICE).ok_or(Error::Rejected)?;
        Ok((principal, share, auth))
    }
}
impl Devices for Live {
    fn current(&self, d: [u8; 32]) -> Result<DeviceKeys, Error> {
        Self::binding(&self.0.lock().unwrap(), d)
    }
    fn login_current(&self, d: [u8; 32], deadline: LoginDeadline) -> Result<DeviceKeys, Error> {
        loop {
            deadline.check()?;
            match self.0.try_lock() {
                Ok(memory) => return Self::binding(&memory, d),
                Err(TryLockError::WouldBlock) => {
                    // Concurrent fixture traffic can briefly hold the store lock.
                    std::thread::sleep(deadline.remaining()?.min(Duration::from_millis(1)));
                }
                Err(TryLockError::Poisoned(_)) => panic!("reference fixture lock poisoned"),
            }
        }
    }
    /// Fixture SUBMIT hook that delegates to the reference store's ingress check.
    fn admit(&self, p: Principal, route: [u8; 32]) -> Result<(), Error> {
        let memory = self.0.lock().unwrap();
        let (fixture, _, _) = Self::binding(&memory, p.device)?;
        if p != fixture {
            return Err(Error::Rejected);
        }
        memory
            .ingress(
                Principal {
                    account: ACCOUNT,
                    device: DEVICE,
                    generation: p.generation,
                    enrollment: p.enrollment,
                },
                route,
            )
            .map(|_| ())
    }
}
use super::tls_fixture::{Backend, F};
impl Backend for Live {
    type Store = Shared;
    fn storage(&self, fetches: Arc<std::sync::atomic::AtomicUsize>) -> Shared {
        Shared {
            memory: self.0.clone(),
            fetches,
            after_page: self.1,
        }
    }
    fn enabled(&self, v: bool) {
        self.0.lock().unwrap().enabled = v;
    }
    fn generation(&self, v: u64) {
        self.0.lock().unwrap().generation = v;
    }
    fn enrolled_after(&self, v: u64) {
        self.0.lock().unwrap().enrolled_after = v;
    }
    fn eligible(&self, v: bool) {
        self.0.lock().unwrap().eligible = v;
    }
    fn currency(&self, v: [u64; 2]) {
        self.0.lock().unwrap().current_indices = v;
    }
    fn clock(&self, v: u64) {
        self.0.lock().unwrap().set_clock(v);
    }
    fn messaging(&self, v: bool) {
        self.0.lock().unwrap().messaging = v;
    }
    fn foreign_route(&self) -> [u8; 32] {
        FOREIGN_ROUTE
    }
}
pub(super) fn backend() -> Live {
    backend_with(Memory::fixture().unwrap())
}
pub(super) fn backend_with(memory: Memory) -> Live {
    Live(Arc::new(Mutex::new(memory)), None)
}
#[path = "../../../conformance/tests/support/signed_bootstrap.rs"]
mod signed_bootstrap;

#[test]
fn signed_bootstrap_memory_through_real_tls_edge() {
    let signed = signed_bootstrap::Signed::new();
    let seeded = Memory::bootstrap_fixture(
        signed.markers.clone(),
        signed.item.clone(),
        signed_bootstrap::RELEASED_AT,
        None,
    )
    .unwrap();
    let peer = Principal {
        enrollment: seeded.enrollment(MIRROR_DEVICE).unwrap(),
        ..signed_bootstrap::reader::peer()
    };
    let memory = Arc::new(Mutex::new(seeded));
    let f = F::new(Live(memory.clone(), None));
    signed_bootstrap::reader::serve(
        || f.port(),
        &signed,
        |envelope| {
            signed_bootstrap::reader::append_from_peer(
                &mut *memory.lock().unwrap(),
                &signed,
                envelope,
                peer,
            )
        },
    );
    // The peer uses the preauthenticated reference port. Removal must end an
    // already-open subscription even though this queue still owns its marker.
    let mut peer = Reference::new(memory.clone(), peer);
    let request = suite::fetch(Operation::Subscribe, MIRROR_QUEUE, 0, 1);
    let stream = peer
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    let first = peer.next_page(stream).unwrap().unwrap();
    assert_eq!(suite::entries(first.as_bytes())[2], signed.markers[1]);
    memory.lock().unwrap().remove_fixture_device(MIRROR_DEVICE);
    let refusal = peer.next_page(stream).unwrap().unwrap();
    assert_eq!(&refusal.as_bytes()[88..92], &[0x92, 0x04, 0, 0]);
    assert!(matches!(peer.next_page(stream), Err(Error::StreamEnded)));
}

#[test]
fn memory_expires_both_mirrors_only_after_the_complete_i7_horizon() {
    use signed_bootstrap::{reader, Signed, END, RELEASED_AT};
    let signed = Signed::new();
    for end in [None, Some(END)] {
        let mut m = Memory::bootstrap_fixture(
            signed.markers.clone(),
            signed.item.clone(),
            RELEASED_AT,
            end,
        )
        .unwrap();
        let main = Principal {
            account: ACCOUNT,
            device: DEVICE,
            generation: 2,
            enrollment: m.enrollment(DEVICE).unwrap(),
        };
        let peer = Principal {
            enrollment: m.enrollment(MIRROR_DEVICE).unwrap(),
            ..reader::peer()
        };
        for now in [END, END + 1] {
            m.set_clock(now);
            let recipients = [(main, QUEUE), (peer, MIRROR_QUEUE)];
            for (i, (principal, queue)) in recipients.into_iter().enumerate() {
                let page = m
                    .execute(Input::Fetch(Read {
                        principal,
                        queue,
                        after: 0,
                        limit: 1,
                    }))
                    .unwrap();
                if end.is_none() || now == END {
                    assert_eq!(page[2], signed.markers[i]);
                    assert_eq!(page[3], signed.item);
                } else {
                    assert_eq!(page.len(), 1);
                }
            }
        }
    }
}

/// The next push within `bound`: `next_page` may return `None` (a bounded idle poll) first.
fn push_within(p: &mut Transport, s: StreamId, bound: Duration) -> Option<Response> {
    let start = std::time::Instant::now();
    while start.elapsed() < bound {
        if let Some(page) = p.next_page(s).unwrap() {
            return Some(page);
        }
    }
    None
}

#[test]
fn tls_writer_rechecks_entitlement_after_memory_returns_a_page() {
    use signed_bootstrap::{reader, Signed, RELEASED_AT};
    let signed = Signed::new();
    let envelope = signed.envelope(1, "prepared page", 0x8700);
    for (change, accepted) in [
        (
            (|m: &mut Memory| m.enrolled_after = 1) as fn(&mut Memory),
            true,
        ),
        (|m: &mut Memory| m.enrolled_after = 2, false),
        (|m: &mut Memory| m.remove_fixture_device(DEVICE), false),
    ] {
        for op in [Operation::Fetch, Operation::Subscribe] {
            let mut memory = Memory::bootstrap_fixture(
                signed.markers.clone(),
                signed.item.clone(),
                RELEASED_AT,
                None,
            )
            .unwrap();
            let peer = Principal {
                enrollment: memory.enrollment(MIRROR_DEVICE).unwrap(),
                ..reader::peer()
            };
            reader::append_from_peer(&mut memory, &signed, &envelope, peer);
            // Change authority after Memory has prepared position 2. Floor
            // changes leave the device binding live.
            let f = F::new(Live(Arc::new(Mutex::new(memory)), Some(change)));
            let mut p = f.port();
            let bytes = suite::fetch(op, QUEUE, 1, 64);
            let request = Request::decode(MESSAGES, &bytes).unwrap();
            let (response, stream) = if op == Operation::Fetch {
                (p.exchange(request).unwrap(), None)
            } else {
                let stream = p.subscribe(request).unwrap();
                (
                    push_within(&mut p, stream, WAKE_BOUND).unwrap(),
                    Some(stream),
                )
            };
            let raw = response.as_bytes();
            if accepted {
                assert_eq!(reader::page(raw, op).last_seq(), Some(2));
            } else {
                assert_eq!(&raw[88..92], &[0x92, 0x04, 0, 0]);
                assert!(suite::entries(raw).is_empty());
                if let Some(stream) = stream {
                    assert!(matches!(p.next_page(stream), Err(Error::StreamEnded)));
                }
            }
        }
    }
}

/// Polls at least once and until the edge has run `fetches` storage fetches, each poll asserting that no chunk
/// arrived. An entry-less push would fail the poll: the transport refuses it (V2-RELAY-039).
fn idle_until(f: &F<Live>, p: &mut Transport, s: StreamId, fetches: usize) {
    let start = std::time::Instant::now();
    loop {
        assert!(p.next_page(s).unwrap().is_none());
        if f.fetches.load(std::sync::atomic::Ordering::SeqCst) >= fetches {
            return;
        }
        assert!(start.elapsed() < WAKE_BOUND, "no internal liveness wake");
    }
}
#[test]
fn shared_full_suite_over_real_edge_native_loopback() {
    suite::run(|| F::new(backend()));
}

#[test]
fn unary_subscribe_is_refused_before_selection() {
    let f = F::new(backend());
    let mut p = f.port();
    suite::submit(&mut p, 1);

    let subscribe = suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let request = Request::decode(MESSAGES, &subscribe).unwrap();
    let refusal = container(Kind::RelayResponse, request.id, 0x9204, &[]).unwrap();
    let response = p.exchange(request).unwrap();
    assert_eq!(f.fetches.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert!(response.as_bytes() == refusal);

    let fetch = suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let page = suite::exchange(&mut p, &fetch);
    assert_eq!(suite::entries(&page).len(), 3);
    assert_eq!(f.fetches.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn cancelled_idle_subscription_releases_authority_without_append() {
    let f = F::with_interval(backend(), Duration::from_secs(30));
    let mut p = f.port();
    let r = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
    let s = p.subscribe(Request::decode(MESSAGES, &r).unwrap()).unwrap();
    idle_until(&f, &mut p, s, 1);
    p.cancel(s);
    // F::drop joins every serving thread: an unbounded idle wait would hang.
    let start = std::time::Instant::now();
    drop(f);
    assert!(start.elapsed() < Duration::from_secs(1));
}
#[test]
fn fetch_does_not_exchange_again_after_its_deadline() {
    let f = F::new(backend());
    let mut p = f.port();
    let mut r = suite::fetch(Operation::Fetch, QUEUE, 0, 64);
    // Shorter than the edge's 100 ms polling interval, so the first wait reaches the deadline.
    let wait_ms = 90u32;
    r[162..166].copy_from_slice(&wait_ms.to_be_bytes());
    let start = std::time::Instant::now();
    let response = suite::exchange(&mut p, &r);
    assert_eq!(suite::entries(&response).len(), 1, "empty page header");
    assert!(start.elapsed() >= Duration::from_millis(u64::from(wait_ms)));
    assert!(start.elapsed() < Duration::from_secs(1));
    assert_eq!(f.waits.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(f.fetches.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn fetch_wait_bound_and_unsupported_response() {
    let f = F::new(backend());
    let mut p = f.port();
    let mut r = suite::fetch(Operation::Fetch, QUEUE, 0, 64);
    r[162..166].copy_from_slice(&60_000u32.to_be_bytes());
    let start = std::time::Instant::now();
    suite::exchange(&mut p, &r);
    assert!(start.elapsed() >= Duration::from_millis(950));
    assert!(start.elapsed() < Duration::from_secs(3));
    p.disconnect();
    // Use raw HTTPS because RelayPort deliberately cannot construct unsupported operations.
    let (_, config, _) = configs();
    let sock = std::net::TcpStream::connect(f.address).unwrap();
    let mut io = rustls::StreamOwned::new(
        ClientConnection::new(config, ServerName::try_from("localhost").unwrap()).unwrap(),
        sock,
    );
    let mut expected = None;
    for op in 0x9107u16..=0x9115 {
        let mut r = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
        r[88..90].copy_from_slice(&op.to_be_bytes());
        sigrelay_relay_interface::http::write_message(&mut io, "POST /srbe HTTP/1.1", &r).unwrap();
        let n = sigrelay_relay_interface::http::headers(&mut io, "HTTP/1.1 200 OK\r\n").unwrap();
        let response = sigrelay_relay_interface::http::read_body(&mut io, n).unwrap();
        assert!(response == container(Kind::RelayResponse, [9; 32], 0x9204, &[]).unwrap());
        if let Some(e) = &expected {
            assert!(*e == response);
        }
        expected = Some(response);
    }
    drop(io);
}

/// V2-RELAY-039 (RELAY-A6B, F2-opus-01): an idle subscription keeps its internal liveness wakes (each one fetches
/// again) but pushes nothing, neither an initial empty snapshot nor a liveness page; removal still ends it promptly.
#[test]
fn idle_stream_fetches_at_liveness_without_pushing_but_removal_wakes_promptly() {
    let f = F::with_interval(backend(), Duration::from_millis(200));
    let mut p = f.port();
    let r = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
    let s = p.subscribe(Request::decode(MESSAGES, &r).unwrap()).unwrap();
    idle_until(&f, &mut p, s, 1);
    let start = std::time::Instant::now();
    // The first fetch and three liveness wakes, none of them pushed.
    idle_until(&f, &mut p, s, 4);
    assert!(start.elapsed() >= Duration::from_millis(400));
    p.cancel(s);
    drop(f);

    let f = F::with_interval(backend(), Duration::from_secs(30));
    let mut p = f.port();
    let s = p.subscribe(Request::decode(MESSAGES, &r).unwrap()).unwrap();
    idle_until(&f, &mut p, s, 1);
    f.enabled(false);
    let start = std::time::Instant::now();
    let refusal = push_within(&mut p, s, WAKE_BOUND);
    assert!(start.elapsed() < WAKE_BOUND);
    assert!(refusal.unwrap().as_bytes()[88..90] == 0x9204u16.to_be_bytes());
    assert!(matches!(p.next_page(s), Err(Error::StreamEnded)));
}

#[test]
fn append_and_generation_change_wake_without_heartbeat() {
    let f = F::with_interval(backend(), Duration::from_secs(30));
    let mut receiver = f.port();
    let mut sender = f.port();
    let r = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
    let stream = receiver
        .subscribe(Request::decode(MESSAGES, &r).unwrap())
        .unwrap();
    idle_until(&f, &mut receiver, stream, 1);
    suite::submit(&mut sender, 1);
    let start = std::time::Instant::now();
    let page = push_within(&mut receiver, stream, WAKE_BOUND).unwrap();
    assert!(start.elapsed() < WAKE_BOUND);
    assert!(suite::entries(page.as_bytes()).len() == 3);
    f.generation(3);
    let start = std::time::Instant::now();
    let refusal = push_within(&mut receiver, stream, WAKE_BOUND).unwrap();
    assert!(start.elapsed() < WAKE_BOUND);
    assert!(refusal.as_bytes()[88..90] == 0x9204u16.to_be_bytes());
    assert!(matches!(
        receiver.next_page(stream),
        Err(Error::StreamEnded)
    ));
    receiver.disconnect();
    sender.disconnect();
    // Drop joins the loopback listener and every connection worker.
    drop(f);
}

#[test]
fn append_and_generation_change_wake_every_subscriber() {
    let f = F::with_interval(backend(), Duration::from_secs(30));
    let r = suite::fetch(Operation::Subscribe, QUEUE, 0, 64);
    let mut receivers = Vec::new();
    for subscribed in 1..=3 {
        let mut p = f.port();
        let stream = p.subscribe(Request::decode(MESSAGES, &r).unwrap()).unwrap();
        idle_until(&f, &mut p, stream, subscribed);
        receivers.push((p, stream));
    }
    let mut sender = f.port();
    suite::submit(&mut sender, 1);
    let start = std::time::Instant::now();
    let pages: Vec<_> = receivers
        .iter_mut()
        .map(|(p, stream)| push_within(p, *stream, WAKE_BOUND).unwrap())
        .collect();
    assert!(start.elapsed() < WAKE_BOUND);
    for page in pages {
        assert!(suite::entries(page.as_bytes()).len() == 3);
    }
    f.generation(3);
    let start = std::time::Instant::now();
    let refusals: Vec<_> = receivers
        .iter_mut()
        .map(|(p, stream)| push_within(p, *stream, WAKE_BOUND).unwrap())
        .collect();
    assert!(start.elapsed() < WAKE_BOUND);
    for refusal in refusals {
        assert!(refusal.as_bytes()[88..90] == 0x9204u16.to_be_bytes());
    }
    for (p, stream) in &mut receivers {
        assert!(matches!(p.next_page(*stream), Err(Error::StreamEnded)));
        p.disconnect();
    }
    sender.disconnect();
    drop(f);
}
