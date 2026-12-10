//! Keep the ephemeral address owned while checking listener shutdown.
use std::{
    io::ErrorKind,
    net::{SocketAddr, TcpListener, TcpStream},
    time::Duration,
};

pub struct PortGuard {
    _client: TcpStream,
    _accepted: TcpStream,
}

// Keep transient regression listeners out of concurrent subprocess startup.
// A child must not extend a listener's lifetime past the test's explicit drop.
pub fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|error| error.into_inner())
}

impl PortGuard {
    pub fn new(listener: &TcpListener) -> Self {
        let address = listener.local_addr().unwrap();
        let client = TcpStream::connect_timeout(&address, Duration::from_secs(1)).unwrap();
        let (accepted, peer) = listener.accept().unwrap();
        assert_eq!(peer, client.local_addr().unwrap(), "unexpected guard peer");
        Self {
            _client: client,
            _accepted: accepted,
        }
    }

    // Reserve with port zero before a subprocess binds this assigned address.
    // Its SO_REUSEADDR listener may use the port; automatic port-zero
    // allocation skips it while both established sockets stay alive.
    pub fn reserve() -> (Self, SocketAddr) {
        let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        (Self::new(&listener), address)
    }

    pub fn assert_closed(&self, address: SocketAddr) {
        // An established connection holds the local port after the listening
        // socket closes. Without it, another parallel fixture can bind port 0,
        // reuse our address and make a correct shutdown look like a leak.
        // The guard is not a listener: a leaked listener still accepts a new
        // connection, and timeouts/resource errors do not count as refusal.
        probe_closed(address, TcpStream::connect_timeout);
    }
}

// A SYN that races the listener's close can be reset instead of refused, so a
// reset gets one fresh socket within the same one-second budget. Only a
// refusal passes; an accepted probe, a second reset, a timeout or a resource
// error fails. The caller's guard stays alive throughout.
fn probe_closed(
    address: SocketAddr,
    mut connect: impl FnMut(&SocketAddr, Duration) -> std::io::Result<TcpStream>,
) {
    let deadline = std::time::Instant::now() + Duration::from_secs(1);
    for attempt in 1..=2 {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        assert!(
            !remaining.is_zero(),
            "listener probe {address} exhausted its budget"
        );
        match connect(&address, remaining) {
            Err(e) if e.kind() == ErrorKind::ConnectionRefused => return,
            Err(e) if e.kind() == ErrorKind::ConnectionReset && attempt == 1 => continue,
            Err(e) => panic!("listener probe {address}, attempt {attempt}: {e}"),
            Ok(_) => panic!("listener {address} accepted probe {attempt}"),
        }
    }
}

#[test]
fn closed_listener_refuses_while_guard_prevents_port_reuse() {
    let _serial = serial();
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let guard = PortGuard::new(&listener);
    drop(listener);
    // Cover more than the macOS ephemeral range, including allocator wrap.
    // SO_REUSEADDR can allow an explicit bind to an established port; parallel
    // fixtures use port 0, whose allocator skips the guard's occupied port.
    for _ in 0..32_768 {
        let other = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
        assert_ne!(other.local_addr().unwrap(), address);
    }
    guard.assert_closed(address);
}

#[test]
fn leaked_listener_fails_shutdown_check() {
    let _serial = serial();
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let guard = PortGuard::new(&listener);
    let leaked = listener.try_clone().unwrap();
    drop(listener);
    assert!(std::panic::catch_unwind(|| guard.assert_closed(address)).is_err());
    // Drain the successful negative-control probe before closing the listener.
    leaked.set_nonblocking(true).unwrap();
    drop(leaked.accept().unwrap());
    drop(leaked);
    guard.assert_closed(address);
}

#[test]
fn unexpected_peer_is_rejected() {
    let _serial = serial();
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let other = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    assert!(std::panic::catch_unwind(|| PortGuard::new(&listener)).is_err());
    drop(other);
}

#[test]
fn reserved_port_can_be_handed_to_a_listener_without_masking_a_leak() {
    let _serial = serial();
    let (guard, address) = PortGuard::reserve();
    let server = TcpListener::bind(address).unwrap();
    assert!(std::panic::catch_unwind(|| guard.assert_closed(address)).is_err());
    server.set_nonblocking(true).unwrap();
    drop(server.accept().unwrap());
    drop(server);
    guard.assert_closed(address);
}

// Seeded faults: `kinds[n]` replaces probe n + 1 with that error; past the end,
// probes reach the real address. Returns the panic message, if any, and the
// number of probes made.
fn seeded_probe(address: SocketAddr, kinds: &[ErrorKind]) -> (Option<String>, usize) {
    let mut probes = 0;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        probe_closed(address, |address, timeout| {
            probes += 1;
            match kinds.get(probes - 1) {
                Some(&kind) => Err(kind.into()),
                None => TcpStream::connect_timeout(address, timeout),
            }
        })
    }));
    let message = result
        .err()
        .map(|payload| *payload.downcast::<String>().unwrap());
    (message, probes)
}

// The listener closes on return; the guard keeps its port from reuse.
fn closed_with_guard() -> (PortGuard, SocketAddr) {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    (PortGuard::new(&listener), address)
}

#[test]
fn reset_retry_still_catches_a_leaked_listener() {
    let _serial = serial();
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let guard = PortGuard::new(&listener);
    let leaked = listener.try_clone().unwrap();
    drop(listener);
    let (message, probes) = seeded_probe(address, &[ErrorKind::ConnectionReset]);
    assert_eq!(probes, 2);
    assert_eq!(
        message.as_deref(),
        Some(&*format!("listener {address} accepted probe 2"))
    );
    // The retry reached the leaked listener: its connection is queued there.
    leaked.set_nonblocking(true).unwrap();
    drop(leaked.accept().unwrap());
    drop(leaked);
    guard.assert_closed(address);
}

#[test]
fn reset_then_refusal_passes() {
    let _serial = serial();
    let (guard, address) = closed_with_guard();
    assert_eq!(
        seeded_probe(address, &[ErrorKind::ConnectionReset]),
        (None, 2)
    );
    drop(guard);
}

#[test]
fn second_reset_fails() {
    let _serial = serial();
    let (guard, address) = closed_with_guard();
    let reset = ErrorKind::ConnectionReset;
    let (message, probes) = seeded_probe(address, &[reset, reset, reset]);
    let prefix = format!("listener probe {address}, attempt 2: ");
    assert_eq!(probes, 2);
    assert!(message.unwrap().starts_with(&prefix));
    drop(guard);
}

#[test]
fn timeout_or_resource_error_fails_without_retry() {
    let _serial = serial();
    let (guard, address) = closed_with_guard();
    let reset = ErrorKind::ConnectionReset;
    let cases = [
        (vec![ErrorKind::TimedOut], 1),
        (vec![ErrorKind::OutOfMemory], 1),
        (vec![reset, ErrorKind::TimedOut], 2),
        (vec![reset, ErrorKind::OutOfMemory], 2),
    ];
    for (kinds, attempt) in cases {
        let (message, probes) = seeded_probe(address, &kinds);
        let prefix = format!("listener probe {address}, attempt {attempt}: ");
        assert_eq!(probes, attempt);
        assert!(message.unwrap().starts_with(&prefix));
    }
    drop(guard);
}

#[test]
fn immediate_accept_fails_without_retry() {
    let _serial = serial();
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let guard = PortGuard::new(&listener);
    let (message, probes) = seeded_probe(address, &[]);
    assert_eq!(probes, 1);
    assert_eq!(
        message.as_deref(),
        Some(&*format!("listener {address} accepted probe 1"))
    );
    listener.set_nonblocking(true).unwrap();
    drop(listener.accept().unwrap());
    drop(listener);
    guard.assert_closed(address);
}
