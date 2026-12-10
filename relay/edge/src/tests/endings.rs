//! D4-opus-06: the edge ends a connection with a TLS close_notify. D4-opus-04: the production LOGIN window cuts a
//! byte-trickling peer. Both use only the `Connection::new` + `serve` API, so they also run against the base.
use super::*;
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    thread::JoinHandle,
    time::{Duration, Instant},
};

const TICK: Duration = Duration::from_millis(50);
const MARGIN: Duration = Duration::from_millis(2_500);

/// A served connection: `serve`'s result and its elapsed time since accept.
pub(super) type Served = JoinHandle<(Result<(), Error>, Duration)>;
pub(super) struct Idle;
impl http::Events for Idle {
    fn wait(&mut self, max: Duration) -> Result<http::Wake, Error> {
        std::thread::sleep(max);
        Ok(http::Wake::Timeout)
    }
}
pub(super) fn client_hello() -> Vec<u8> {
    let (_, client, _) = configs();
    let mut c = ClientConnection::new(client, ServerName::try_from("localhost").unwrap()).unwrap();
    let mut hello = Vec::new();
    c.write_tls(&mut hello).unwrap();
    hello
}
pub(super) fn tls_client(address: SocketAddr) -> rustls::StreamOwned<ClientConnection, TcpStream> {
    let (_, client, _) = configs();
    let socket = TcpStream::connect(address).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut tls = rustls::StreamOwned::new(
        ClientConnection::new(client, ServerName::try_from("localhost").unwrap()).unwrap(),
        socket,
    );
    while tls.conn.is_handshaking() {
        tls.conn.complete_io(&mut tls.sock).unwrap();
    }
    tls
}
/// One connection served with the production windows; the thread returns `serve`'s result and elapsed time.
fn serve_default() -> (SocketAddr, Served) {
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
        let result = c.serve(socket, || 101, &Device::new(), &mut Store(0), &mut Idle);
        (result, start.elapsed())
    });
    (address, join)
}

/// D4-opus-06: an orderly end carries close_notify, so the client reads a clean end of stream rather than a
/// truncation (rustls reports a bare TCP EOF as `UnexpectedEof`).
#[test]
fn the_edge_sends_close_notify_when_it_ends_a_connection() {
    use sigrelay_relay_interface::http as framing;
    let (address, server) = serve_default();
    let mut tls = tls_client(address);
    // One answered request (a refused challenge for an unknown device), then a malformed start line ends serving.
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend([9; 32]);
    let r = request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap());
    framing::write_message(&mut tls, "POST /srbe HTTP/1.1", &r).unwrap();
    let n = framing::headers(&mut tls, "HTTP/1.1 200 OK\r\n").unwrap();
    let answer = framing::read_body(&mut tls, n).unwrap();
    assert_eq!(answer[88..90], 0x9204u16.to_be_bytes());
    tls.write_all(b"GET / HTTP/1.1\r\n").unwrap();
    tls.flush().unwrap();
    let mut rest = Vec::new();
    let end = tls.read_to_end(&mut rest);
    assert!(end.is_ok(), "clean close expected, got {end:?}");
    assert!(rest.is_empty());
    assert!(server.join().unwrap().0.is_err());
}

/// The production LOGIN window (60 s, V2-RELAY-010) with the base API only: a peer sending one handshake byte
/// every 5 s, far inside the 60 s per-read bound, is cut at 60 s. Slow; run explicitly.
#[test]
#[ignore = "production 60 s window; about 65 s"]
fn production_login_window_cuts_a_trickled_handshake() {
    let (address, server) = serve_default();
    let mut socket = TcpStream::connect(address).unwrap();
    let hello = client_hello();
    let start = Instant::now();
    for byte in &hello {
        if server.is_finished() || start.elapsed() > Duration::from_secs(70) {
            break;
        }
        let _ = socket.write_all(&[*byte]);
        let wake = Instant::now() + Duration::from_secs(5);
        while Instant::now() < wake && !server.is_finished() {
            std::thread::sleep(TICK);
        }
    }
    let finished = server.is_finished();
    drop(socket);
    let (_, elapsed) = server.join().unwrap();
    assert!(finished, "the peer still held the slot at 70 s");
    let window = Duration::from_secs(60);
    assert!(elapsed >= window && elapsed < window + MARGIN);
}
