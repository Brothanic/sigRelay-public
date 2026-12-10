//! D4-opus-04: whole-phase deadlines, so a byte-trickling peer cannot hold a host slot (TLS handshake, the time
//! before LOGIN, one request, one answer). These cases shorten `Connection::windows`; `endings` checks the production
//! LOGIN window.
use super::*;
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    time::{Duration, Instant},
};

const TICK: Duration = Duration::from_millis(50);
/// Scheduling margin for a loaded gate host.
const MARGIN: Duration = Duration::from_millis(2_500);

use super::endings::{client_hello, tls_client, Idle, Served};
/// One served connection; the thread returns `serve`'s result and its elapsed time since accept.
fn serve_one(windows: http::Windows) -> (SocketAddr, Served) {
    serve_with(windows, Device::new())
}
/// `serve_one` with another device lookup.
fn serve_with(
    windows: http::Windows,
    devices: impl Devices + Send + 'static,
) -> (SocketAddr, Served) {
    serve_with_clock(windows, devices, || 101)
}
fn serve_with_clock(
    windows: http::Windows,
    devices: impl Devices + Send + 'static,
    clock: impl Fn() -> u64 + Send + 'static,
) -> (SocketAddr, Served) {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let (config, _, _) = configs();
    let join = std::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        let start = Instant::now();
        let mut c = Connection::new(
            ServerConnection::new(config).unwrap(),
            sigrelay_relay_conformance::limits::unmetered(),
        );
        c.windows = windows;
        let result = c.serve(socket, clock, &devices, &mut Store(0), &mut Idle);
        (result, start.elapsed())
    });
    (address, join)
}
pub(super) fn windows(login: u64, request: u64) -> http::Windows {
    http::Windows {
        login: Duration::from_millis(login),
        request: Duration::from_millis(request),
        response: Duration::from_secs(5),
        ..http::WINDOWS
    }
}
/// Send `bytes` one at a time, one per tick, until the server ends or `limit` passes; returns how many were sent.
fn trickle(io: &mut impl Write, bytes: &[u8], server: &Served, limit: Duration) -> usize {
    let start = Instant::now();
    for (sent, byte) in bytes.iter().enumerate() {
        if server.is_finished() || start.elapsed() > limit {
            return sent;
        }
        if io.write_all(&[*byte]).and_then(|()| io.flush()).is_err() {
            return sent;
        }
        std::thread::sleep(TICK);
    }
    bytes.len()
}
fn assert_cut(server: Served, window: Duration, what: &str) {
    let (result, elapsed) = server.join().unwrap();
    assert!(result.is_err(), "{what}: the edge ended the connection");
    assert!(
        elapsed >= window && elapsed < window + MARGIN,
        "{what}: cut after {elapsed:?}, window {window:?}"
    );
}

#[test]
fn a_trickled_tls_handshake_is_cut_at_the_login_window() {
    let (address, server) = serve_one(windows(500, 30_000));
    let mut socket = TcpStream::connect(address).unwrap();
    let hello = client_hello();
    // About 15 s of handshake bytes at one per tick, each read well inside the 60 s stall bound.
    let sent = trickle(&mut socket, &hello, &server, Duration::from_secs(10));
    assert!(sent < hello.len(), "the ClientHello never completed");
    assert_cut(server, Duration::from_millis(500), "handshake");
}

#[test]
fn a_connection_without_login_is_cut_at_the_login_window_idle_or_trickling() {
    // Idle after the handshake.
    let (address, server) = serve_one(windows(700, 30_000));
    let mut tls = tls_client(address);
    // The read returns when the edge ends the connection (with close_notify, or an error).
    let _ = tls.read(&mut [0; 1]);
    assert_cut(server, Duration::from_millis(700), "idle without LOGIN");
    // A request header trickled after the handshake.
    let (address, server) = serve_one(windows(700, 30_000));
    let mut tls = tls_client(address);
    let header = b"POST /srbe HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/srbe\r\n";
    let sent = trickle(&mut tls, header, &server, Duration::from_secs(10));
    assert!(sent < header.len());
    assert_cut(server, Duration::from_millis(700), "trickled header");
}

#[cfg(feature = "v2-dev-2-proto")]
pub(super) fn exchange(
    tls: &mut rustls::StreamOwned<ClientConnection, TcpStream>,
    r: &[u8],
) -> Vec<u8> {
    use sigrelay_relay_interface::http as framing;
    framing::write_message(tls, "POST /srbe HTTP/1.1", r).unwrap();
    let n = framing::headers(tls, "HTTP/1.1 200 OK\r\n").unwrap();
    framing::read_body(tls, n).unwrap()
}

#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn an_in_window_login_survives_wall_clock_steps() {
    use std::sync::atomic::{AtomicU64, Ordering};

    // Both samples lie outside the challenge's wire window on an unanchored clock.
    for stepped_ms in [1, 200_000] {
        let wall = Arc::new(AtomicU64::new(100_000));
        let source = wall.clone();
        let (address, server) =
            serve_with_clock(windows(30_000, 30_000), Device::new(), move || {
                source.load(Ordering::SeqCst)
            });
        let mut tls = tls_client(address);
        let challenge = exchange(&mut tls, &challenge_request([1; 32]));
        assert_eq!(challenge[88..90], 0x9200u16.to_be_bytes());
        wall.store(stepped_ms, Ordering::SeqCst);
        let p = proof(&challenge[96..], &Device::new(), &tls.conn);
        let answer = exchange(&mut tls, &request(Operation::Login, &p));
        assert_eq!(answer[88..90], 0x9200u16.to_be_bytes());
        drop(tls);
        let _ = server.join().unwrap();
    }
}

/// After LOGIN the login window no longer applies; each request has its own window from the previous answer.
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn a_trickled_request_after_login_is_cut_at_the_request_window() {
    let (address, server) = serve_one(windows(30_000, 800));
    let mut tls = tls_client(address);
    let d = Device::new();
    let challenge = exchange(&mut tls, &challenge_request([1; 32]));
    let p = proof(&challenge[96..], &d, &tls.conn);
    let ok = exchange(&mut tls, &request(Operation::Login, &p));
    assert_eq!(ok[88..90], 0x9200u16.to_be_bytes(), "logged in");
    let answered = Instant::now();
    let header = b"POST /srbe HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/srbe\r\n";
    let sent = trickle(&mut tls, header, &server, Duration::from_secs(10));
    assert!(sent < header.len());
    let (result, _) = server.join().unwrap();
    let cut = answered.elapsed();
    assert!(result.is_err());
    // The window starts as the edge finishes its answer, just before the client has read it.
    assert!(
        cut >= Duration::from_millis(600) && cut < Duration::from_millis(800) + MARGIN,
        "request cut {cut:?} after the LOGIN answer"
    );
}

/// The write side: a reader that never drains cannot hold a write past its deadline.
#[test]
fn a_timed_write_ends_at_its_deadline() {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let writer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (_reader, _) = listener.accept().unwrap();
    let start = Instant::now();
    let deadline = start + Duration::from_millis(400);
    let mut io = http::Timed::new(&writer, deadline);
    let chunk = vec![0u8; 1 << 16];
    let error = loop {
        if let Err(e) = io.write_all(&chunk) {
            break e;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "never blocked");
    };
    assert!(matches!(
        error.kind(),
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
    ));
    assert!(start.elapsed() < Duration::from_millis(400) + MARGIN);
    // Past the deadline every call fails at once.
    while Instant::now() <= deadline {
        std::thread::sleep(TICK);
    }
    assert_eq!(
        io.write(&chunk).unwrap_err().kind(),
        std::io::ErrorKind::TimedOut
    );
}

/// RWO-SOL-04: a LOGIN proof that arrives inside the LOGIN window but whose check ends after it creates no
/// session, and nothing is answered after the window (neither OK nor a late refusal).
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn a_login_checked_after_the_window_creates_no_session() {
    use sigrelay_relay_interface::http as framing;
    use std::sync::atomic::{AtomicUsize, Ordering};
    /// The fixture device whose second lookup, LOGIN's, ends after the 800 ms window.
    struct SlowLogin(Device, AtomicUsize);
    impl Devices for SlowLogin {
        fn current(&self, d: [u8; 32]) -> Result<(Principal, SharePin, AuthPin), Error> {
            if self.1.fetch_add(1, Ordering::SeqCst) == 1 {
                std::thread::sleep(Duration::from_millis(1_200));
            }
            self.0.current(d)
        }
        fn login_current(&self, d: [u8; 32], _: LoginDeadline) -> Result<DeviceKeys, Error> {
            // This existing control deliberately returns a result after the budget.
            self.current(d)
        }
        fn admit(&self, p: Principal, route: [u8; 32]) -> Result<(), Error> {
            self.0.admit(p, route)
        }
    }
    let slow = SlowLogin(Device::new(), AtomicUsize::new(0));
    let (address, server) = serve_with(windows(800, 30_000), slow);
    let mut tls = tls_client(address);
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend([1; 32]);
    let r = request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap());
    framing::write_message(&mut tls, "POST /srbe HTTP/1.1", &r).unwrap();
    let n = framing::headers(&mut tls, "HTTP/1.1 200 OK\r\n").unwrap();
    let challenge = framing::read_body(&mut tls, n).unwrap();
    let p = proof(&challenge[96..], &Device::new(), &tls.conn);
    let sent = Instant::now();
    let login = request(Operation::Login, &p);
    framing::write_message(&mut tls, "POST /srbe HTTP/1.1", &login).unwrap();
    let answer = framing::headers(&mut tls, "HTTP/1.1 200 OK\r\n");
    assert!(answer.is_err(), "the late LOGIN was answered");
    assert!(
        sent.elapsed() >= Duration::from_millis(1_000),
        "the LOGIN check ran past the window"
    );
    assert!(server.join().unwrap().0.is_err());
}

/// RWO-SOL-07: an answer whose deadline passes before its bytes leave is not sent at all. Here the
/// LOGIN window ends while the challenge lookup runs, so the challenge reply's TLS records stay
/// queued when its capped write fails; teardown drops them rather than flushing them late. With the
/// former uncapped teardown flush the client read reply bytes after the window (15 in the round-3
/// red run: the receipt shows that prefix, not that the whole reply arrived).
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn a_reply_past_its_deadline_is_dropped_at_teardown() {
    use sigrelay_relay_interface::http as framing;
    /// The fixture device whose lookups end after the 800 ms window.
    struct SlowLookup(Device);
    impl Devices for SlowLookup {
        fn current(&self, d: [u8; 32]) -> Result<(Principal, SharePin, AuthPin), Error> {
            std::thread::sleep(Duration::from_millis(1_200));
            self.0.current(d)
        }
        fn login_current(&self, d: [u8; 32], _: LoginDeadline) -> Result<DeviceKeys, Error> {
            self.current(d)
        }
        fn admit(&self, p: Principal, route: [u8; 32]) -> Result<(), Error> {
            self.0.admit(p, route)
        }
    }
    let (address, server) = serve_with(windows(800, 30_000), SlowLookup(Device::new()));
    let mut tls = tls_client(address);
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend([1; 32]);
    let r = request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap());
    framing::write_message(&mut tls, "POST /srbe HTTP/1.1", &r).unwrap();
    // Every byte the edge sends after the request: none may arrive.
    let mut rest = Vec::new();
    let _ = tls.read_to_end(&mut rest);
    assert!(
        rest.is_empty(),
        "{} reply bytes left after the window",
        rest.len()
    );
    assert!(server.join().unwrap().0.is_err());
}
