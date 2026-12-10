//! The live stream's producer loop over raw TLS bytes, so the assertions do not depend on what a client hides:
//! B6-opus-02, the bound on consecutive empty pages that ask for another fetch (`more`), and RU2-SOL-01, the selection
//! after a push that ends in a release marker.
use super::endings::tls_client;
use super::*;
use sigrelay_relay_interface::{http as framing, storage::Read};
use sigrelay_wire::codec::{Boundary, Core};
use std::{
    io::Read as _,
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
};

const HEAD: &[u8] =
    b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Type: application/srbe\r\n\r\n";
const LAST_CHUNK: &[u8] = b"0\r\n\r\n";

fn header(queue: [u8; 32], first_seq: u64, count: u16, more: bool) -> Vec<u8> {
    let mut b = P::TUPLE.to_vec();
    b.extend(queue);
    b.extend(first_seq.to_be_bytes());
    b.extend(count.to_be_bytes());
    b.extend(if more { 2u16 } else { 1u16 }.to_be_bytes());
    object(Kind::PageHeader, &b).unwrap()
}
fn meta(seq: u64, ordinal: Option<u64>) -> Vec<u8> {
    let mut b = P::TUPLE.to_vec();
    b.extend(seq.to_be_bytes());
    match ordinal {
        Some(value) => {
            b.extend(2u16.to_be_bytes());
            b.extend(value.to_be_bytes());
        }
        None => b.extend(1u16.to_be_bytes()),
    }
    b.extend(100u64.to_be_bytes());
    let context = Boundary {
        next_entry_is_envelope: ordinal.is_some(),
        ..boundary()
    };
    let core = Core::decode(Kind::SequencedEntry, &b, context).unwrap();
    let mut out = vec![0; b.len() + 16];
    core.encode_into(&mut out).unwrap();
    out
}
fn vector(name: &str) -> Vec<u8> {
    let rows = include_str!("../../../../test-vectors/codecs/objects.tsv");
    let hex = rows
        .lines()
        .find_map(|line| {
            let c: Vec<_> = line.split('\t').collect();
            (c[0] == name && c[1] == P::NAME && c[2] == "ACCEPT").then_some(c[3])
        })
        .unwrap();
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2).unwrap(), 16).unwrap())
        .collect()
}
fn exchange(tls: &mut rustls::StreamOwned<ClientConnection, TcpStream>, r: &[u8]) -> Vec<u8> {
    framing::write_message(tls, "POST /srbe HTTP/1.1", r).unwrap();
    let n = framing::headers(tls, "HTTP/1.1 200 OK\r\n").unwrap();
    framing::read_body(tls, n).unwrap()
}
/// Serve one connection, log in, subscribe after `after` with maximum `limit`, and return every plaintext byte of the
/// stream response. The client reads to the edge's close_notify; its socket read timeout bounds a silent stream.
fn stream_bytes(
    mut store: impl Storage + Send + 'static,
    mut events: impl http::Events + Send + 'static,
    after: u64,
    limit: u16,
) -> Vec<u8> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let (config, _, _) = configs();
    let server = std::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        let mut connection = Connection::new(
            ServerConnection::new(config).unwrap(),
            sigrelay_relay_conformance::limits::unmetered(),
        );
        connection.serve(socket, || 101, &Device::new(), &mut store, &mut events)
    });
    let mut tls = tls_client(address);
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend([1; 32]);
    let challenge = exchange(
        &mut tls,
        &request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap()),
    );
    let p = proof(&challenge[96..], &Device::new(), &tls.conn);
    let ok = exchange(&mut tls, &request(Operation::Login, &p));
    assert_eq!(ok[88..90], 0x9200u16.to_be_bytes(), "logged in");
    let mut b = P::TUPLE.to_vec();
    b.extend([4; 32]);
    b.extend(after.to_be_bytes());
    b.extend(limit.to_be_bytes());
    b.extend(0u32.to_be_bytes());
    let r = request(Operation::Subscribe, &object(Kind::Fetch, &b).unwrap());
    framing::write_message(&mut tls, "POST /stream HTTP/1.1", &r).unwrap();
    let mut out = Vec::new();
    tls.read_to_end(&mut out).unwrap();
    assert!(server.join().unwrap().is_ok());
    out
}

/// Every fetch answers an empty page with `more` (a capped fetch that only tightened stale entries), until the 200th,
/// which answers a plain empty page (so the stream also ends without the bound).
struct Capped(Arc<AtomicUsize>);
impl Storage for Capped {
    fn execute(&mut self, i: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        match i {
            Input::Fetch(r) => {
                let n = self.0.fetch_add(1, Ordering::SeqCst) + 1;
                Ok(vec![header(r.queue, 0, 0, n < 200)])
            }
            _ => Ok(Vec::new()),
        }
    }
}

/// The first wait records the fetches before it and ends the stream.
struct FirstWait {
    fetches: Arc<AtomicUsize>,
    at: Arc<AtomicUsize>,
}
impl http::Events for FirstWait {
    fn wait(&mut self, _: std::time::Duration) -> Result<http::Wake, Error> {
        let n = self.fetches.load(Ordering::SeqCst);
        let _ = self
            .at
            .compare_exchange(0, n, Ordering::SeqCst, Ordering::SeqCst);
        Ok(http::Wake::Shutdown)
    }
}

#[test]
fn a_stream_waits_after_a_bounded_run_of_empty_pages_with_more() {
    let (fetches, at) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let events = FirstWait {
        fetches: fetches.clone(),
        at: at.clone(),
    };
    let bytes = stream_bytes(Capped(fetches.clone()), events, 0, 64);
    // Not one chunk for the empty pages: the response is its head and the terminating chunk.
    assert_eq!(bytes, [HEAD, LAST_CHUNK].concat());
    // The first `EMPTY_MORE_PAGES` empty pages drain at once; the next one waits (before the fix: none of 199).
    let limit = usize::try_from(crate::http::EMPTY_MORE_PAGES).unwrap();
    assert_eq!(
        at.load(Ordering::SeqCst),
        limit + 1,
        "fetches before the first wait"
    );
    assert_eq!(
        fetches.load(Ordering::SeqCst),
        limit + 1,
        "and none after it"
    );
}

/// A queue with a release marker at 2 (and its companion) and an envelope at 3, served one position at a time
/// strictly above the requested bound. It records each bound, and gives up after a few selections so that a
/// producer that never moves past the marker fails instead of looping.
struct MarkerThenEnvelope(Arc<Mutex<Vec<u64>>>);
fn marker_page(queue: [u8; 32]) -> Vec<Vec<u8>> {
    let mut marker = vector("release_marker");
    marker[56..64].copy_from_slice(&2u64.to_be_bytes());
    vec![
        header(queue, 2, 1, true),
        meta(2, None),
        marker,
        vector("bootstrap_release"),
    ]
}
fn envelope_page(queue: [u8; 32]) -> Vec<Vec<u8>> {
    vec![
        header(queue, 3, 1, false),
        meta(3, Some(2)),
        vector("envelope_256"),
    ]
}
impl Storage for MarkerThenEnvelope {
    fn execute(&mut self, i: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        let Input::Fetch(Read {
            queue,
            after,
            limit,
            ..
        }) = i
        else {
            return Ok(Vec::new());
        };
        assert_eq!(limit, 1);
        let mut asked = self.0.lock().unwrap();
        asked.push(after);
        Ok(match after {
            _ if asked.len() > 4 => vec![header(queue, 0, 0, false)],
            0 | 1 => marker_page(queue),
            2 => envelope_page(queue),
            _ => vec![header(queue, 0, 0, false)],
        })
    }
}
struct End;
impl http::Events for End {
    fn wait(&mut self, _: std::time::Duration) -> Result<http::Wake, Error> {
        Ok(http::Wake::Shutdown)
    }
}

/// RU2-SOL-01: over the real serving loop, the selection after a push that ends in a marker and its companion starts
/// strictly above the marker. Scripted storage only: no backend on this base serves markers, so this does not
/// replace the marker run on the reference and PostgreSQL relays.
#[test]
fn the_selection_after_a_push_ending_in_a_marker_starts_above_it() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let bytes = stream_bytes(MarkerThenEnvelope(asked.clone()), End, 1, 1);
    assert_eq!(*asked.lock().unwrap(), [1, 2]);
    // Both pushes answer the subscription's own request ID, and the companion bytes are exact.
    let mut expected = HEAD.to_vec();
    for entries in [marker_page([4; 32]), envelope_page([4; 32])] {
        let refs: Vec<&[u8]> = entries.iter().map(Vec::as_slice).collect();
        let page = container(Kind::RelayResponse, [9; 32], 0x9200, &refs).unwrap();
        expected.extend(format!("{:x}\r\n", page.len()).into_bytes());
        expected.extend(page);
        expected.extend(b"\r\n");
    }
    expected.extend(LAST_CHUNK);
    assert!(bytes == expected);
}
