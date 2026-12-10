//! RWO-SOL-03: a test-only relay on a private Unix socket in front of a cluster's socket. It forwards every message both
//! ways until armed; then it forwards the next simple-query `COMMIT` to the server, keeps the server's reply to that
//! `COMMIT` until its ReadyForQuery shows the COMMIT finished, and drops the client connection without delivering it.
//! Replies the client is still owed for requests it pipelined ahead of the `COMMIT` are delivered first. The server
//! really committed; only the acknowledgement is lost. Peer authentication is unchanged: the relay runs as the same OS
//! user. A recording relay ([`AckProxy::recording`]) also notes the statements and how the server answered them.
use std::io::{Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// Every relayed read and write is bounded (RWO-SOL-08): a stuck peer ends its link instead of the test.
const IO_BOUND: Duration = Duration::from_secs(30);

/// A recording link also outlives a statement at the server's own limits (30 s, 60 s for a transaction).
const RECORD_BOUND: Duration = Duration::from_secs(120);

/// What a recording link carried. A request is noted before it is forwarded, and a reply before it is delivered, so
/// the list is in order. Bind values and all other messages are left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// A statement's text (parsed, or sent as a simple query).
    Sent(String),
    /// A row of 8-byte integers (any other row is empty here).
    Row(Vec<i64>),
    /// A finished statement's tag.
    Done(String),
    /// An error's SQLSTATE.
    Failed(String),
    /// A point the test noted itself ([`AckProxy::noter`]).
    At(&'static str),
}
type Steps = Arc<Mutex<Vec<Step>>>;

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A client message: the statement text of a Parse (after its name) or a Query.
fn note_request(steps: &Option<Steps>, kind: u8, body: &[u8]) {
    let Some(steps) = steps else {
        return;
    };
    let mut strings = body.split(|b| *b == 0);
    let statement = match kind {
        b'P' => strings.nth(1),
        b'Q' => strings.next(),
        _ => None,
    };
    if let Some(statement) = statement {
        steps.lock().unwrap().push(Step::Sent(text(statement)));
    }
}

/// A complete server message.
fn note_reply(steps: &Option<Steps>, message: &[u8]) {
    let Some(steps) = steps else {
        return;
    };
    let body = &message[5..];
    let step = match message[0] {
        b'D' => Step::Row(integers(body).unwrap_or_default()),
        b'C' => Step::Done(text(body.strip_suffix(&[0]).unwrap_or(body))),
        b'E' => {
            let mut fields = body.split(|b| *b == 0);
            let code = fields.find_map(|f| f.strip_prefix(b"C"));
            Step::Failed(text(code.unwrap_or_default()))
        }
        _ => return,
    };
    steps.lock().unwrap().push(step);
}

/// A row whose columns are all 8-byte integers.
fn integers(body: &[u8]) -> Option<Vec<i64>> {
    let (count, mut rest) = body.split_at_checked(2)?;
    let mut values = Vec::new();
    for _ in 0..u16::from_be_bytes(count.try_into().ok()?) {
        let (length, value) = rest.split_at_checked(4)?;
        if length != 8u32.to_be_bytes() {
            return None;
        }
        let (value, after) = value.split_at_checked(8)?;
        values.push(i64::from_be_bytes(value.try_into().ok()?));
        rest = after;
    }
    Some(values)
}

pub(super) struct AckProxy {
    dir: PathBuf,
    socket: PathBuf,
    armed: Arc<AtomicBool>,
    withheld: Arc<AtomicBool>,
    steps: Option<Steps>,
    stop: Arc<AtomicBool>,
    accept: Option<JoinHandle<()>>,
}

impl AckProxy {
    pub(super) fn start(c: &super::support::Cluster) -> AckProxy {
        AckProxy::bounded(&c.socket, c.port, IO_BOUND, None)
    }
    /// A proxy that notes every step of its links, in order.
    pub(super) fn recording(c: &super::support::Cluster) -> AckProxy {
        AckProxy::bounded(&c.socket, c.port, RECORD_BOUND, Some(Steps::default()))
    }
    /// Every step so far (none unless recording).
    pub(super) fn steps(&self) -> Vec<Step> {
        let steps = self.steps.as_ref();
        steps.map_or_else(Vec::new, |s| s.lock().unwrap().clone())
    }
    /// Notes a point between the steps. The session's own thread calls it, so every reply it has read is noted before.
    pub(super) fn noter(&self) -> Box<dyn Fn(&'static str)> {
        let steps = self.steps.clone();
        Box::new(move |point| {
            if let Some(steps) = &steps {
                steps.lock().unwrap().push(Step::At(point));
            }
        })
    }
    /// A proxy for the server socket `.s.PGSQL.<port>` in `upstream`, with `bound` on every relayed read and write.
    fn bounded(upstream: &Path, port: u16, bound: Duration, steps: Option<Steps>) -> AckProxy {
        // A Unix socket path is at most 104 bytes on macOS: a short directory in the host temp dir, owner-only from
        // its creation like the cluster's own socket directory (RWO-SOL-08).
        let dir = private_dir("sr-ack");
        let name = format!(".s.PGSQL.{port}");
        let socket = dir.join(&name);
        let upstream = upstream.join(&name);
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let armed = Arc::new(AtomicBool::new(false));
        let withheld = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let (a, w, s) = (armed.clone(), withheld.clone(), stop.clone());
        let noted = steps.clone();
        let accept = std::thread::spawn(move || {
            let mut links: Vec<(Ends, JoinHandle<()>)> = Vec::new();
            while !s.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((client, _)) => {
                        let Some(ends) = open(client, &upstream, bound) else {
                            continue;
                        };
                        let Ok(kept) = ends.try_clone() else {
                            ends.close();
                            continue;
                        };
                        let (a, w, n) = (a.clone(), w.clone(), noted.clone());
                        links.push((kept, std::thread::spawn(move || link(ends, a, w, n))));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5))
                    }
                    Err(_) => break,
                }
                // Reap ended links as they finish (their pumps already shut both ends down).
                let (done, live): (Vec<_>, Vec<_>) =
                    links.into_iter().partition(|(_, h)| h.is_finished());
                links = live;
                for (_, handle) in done {
                    let _ = handle.join();
                }
            }
            // Shut every remaining link down and reap it, whether it ended cleanly or not.
            for (ends, handle) in links {
                ends.close();
                let _ = handle.join();
            }
        });
        AckProxy {
            dir,
            socket,
            armed,
            withheld,
            steps,
            stop,
            accept: Some(accept),
        }
    }
    /// The socket directory to connect through (the port is the cluster's).
    pub(super) fn dir(&self) -> &Path {
        &self.dir
    }
    /// Withhold the reply to the next `COMMIT` and drop that connection.
    pub(super) fn arm(&self) {
        self.armed.store(true, Ordering::SeqCst);
    }
    /// The server finished a `COMMIT` whose reply was withheld: the withheld reply is exactly that `COMMIT`'s, a
    /// CommandComplete `COMMIT` and then ReadyForQuery idle (a failed or rolled-back `COMMIT` leaves this false).
    pub(super) fn withheld(&self) -> bool {
        self.withheld.load(Ordering::SeqCst)
    }
}

impl Drop for AckProxy {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(accept) = self.accept.take() {
            let _ = accept.join();
        }
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_dir(&self.dir);
    }
}

/// A new owner-only directory under the host temp dir, named `<prefix>-<pid>-<serial>`.
fn private_dir(prefix: &str) -> PathBuf {
    static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let serial = SERIAL.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{serial}", std::process::id()));
    std::fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    dir
}

/// The two sockets of one relayed connection.
struct Ends {
    client: UnixStream,
    server: UnixStream,
}
impl Ends {
    fn try_clone(&self) -> std::io::Result<Ends> {
        Ok(Ends {
            client: self.client.try_clone()?,
            server: self.server.try_clone()?,
        })
    }
    /// Shut both sockets down for every clone (RWO-SOL-08): each pump and the caller's own read or write on the
    /// client socket end at once, whichever side ended the link and however.
    fn close(&self) {
        let _ = self.client.shutdown(Shutdown::Both);
        let _ = self.server.shutdown(Shutdown::Both);
    }
}

/// Connect an accepted client upstream with `bound` on both sockets; a failure closes the client.
fn open(client: UnixStream, upstream: &Path, bound: Duration) -> Option<Ends> {
    let server = match UnixStream::connect(upstream) {
        Ok(server) => server,
        Err(_) => {
            let _ = client.shutdown(Shutdown::Both);
            return None;
        }
    };
    let ends = Ends { client, server };
    let set = |s: &UnixStream| -> std::io::Result<()> {
        s.set_nonblocking(false)?;
        s.set_read_timeout(Some(bound))?;
        s.set_write_timeout(Some(bound))
    };
    if set(&ends.client).and_then(|()| set(&ends.server)).is_err() {
        ends.close();
        return None;
    }
    Some(ends)
}

/// One client connection: client-to-server messages are parsed only to find the armed `COMMIT` and number its
/// ReadyForQuery. Either pump's end (EOF, an error, a timeout, the withheld reply) closes both sockets, and the response
/// pump is always joined.
fn link(ends: Ends, armed: Arc<AtomicBool>, withheld: Arc<AtomicBool>, steps: Option<Steps>) {
    // The armed COMMIT's ReadyForQuery number on this connection, 0 until it is armed (see `request`).
    let swallow = Arc::new(AtomicU64::new(0));
    let Ok(back) = ends.try_clone() else {
        ends.close();
        return;
    };
    let pump = {
        let (swallow, steps) = (swallow.clone(), steps.clone());
        std::thread::spawn(move || {
            respond(&back, &swallow, &withheld, &steps);
            back.close();
        })
    };
    request(&ends, &armed, &swallow, &steps);
    ends.close();
    let _ = pump.join();
}

/// Server to client until either side ends, message by message. Every request the client sent before the armed
/// `COMMIT` ends its reply with one ReadyForQuery, and the client may have pipelined some of them right ahead of the
/// `COMMIT` without reading their replies (tokio-postgres sends Close and Sync for a dropped statement that way). So
/// the `COMMIT`'s reply is the one that ends with ReadyForQuery number `swallow`: every earlier message is delivered,
/// and that reply is kept until its ReadyForQuery, recorded as withheld if it is a finished `COMMIT`, and not delivered.
fn respond(ends: &Ends, swallow: &AtomicU64, withheld: &AtomicBool, steps: &Option<Steps>) {
    let (mut from, mut to) = (&ends.server, &ends.client);
    let mut pending = Vec::new();
    let mut held = Vec::new();
    let mut ready = 0u64;
    let mut b = [0u8; 8192];
    loop {
        let n = match from.read(&mut b) {
            Ok(0) | Err(_) => return,
            Ok(n) => n,
        };
        pending.extend_from_slice(&b[..n]);
        let (mut at, mut deliver) = (0, Vec::new());
        while let Some(end) = message_end(&pending[at..]).map(|n| at + n) {
            let message = &pending[at..end];
            note_reply(steps, message);
            let commit = swallow.load(Ordering::SeqCst);
            if commit != 0 && ready + 1 == commit {
                held.extend_from_slice(message);
                if message[0] == b'Z' {
                    // What the client was owed before the COMMIT, then nothing more.
                    let _ = to.write_all(&deliver);
                    withheld.store(finished_commit(&held), Ordering::SeqCst);
                    return;
                }
            } else {
                deliver.extend_from_slice(message);
                if message[0] == b'Z' {
                    ready += 1;
                }
            }
            at = end;
        }
        pending.drain(..at);
        if !deliver.is_empty() && to.write_all(&deliver).is_err() {
            return;
        }
        // A malformed length (below its own four bytes) ends the link (RWO-SOL-08).
        if pending.len() >= 5 && u32::from_be_bytes(pending[1..5].try_into().unwrap()) < 4 {
            return;
        }
    }
}

/// Client to server until either side ends, setting `swallow` to the armed `COMMIT`'s ReadyForQuery number. The startup
/// message has no type byte and is answered with one ReadyForQuery, as is every simple query (`Q`) and Sync (`S`);
/// every later message is a type byte and a length that counts itself.
fn request(ends: &Ends, armed: &AtomicBool, swallow: &AtomicU64, steps: &Option<Steps>) {
    let (mut client, mut server) = (&ends.client, &ends.server);
    let mut length = [0u8; 4];
    if client.read_exact(&mut length).is_err() {
        return;
    }
    let Some(n) = (u32::from_be_bytes(length) as usize).checked_sub(4) else {
        return;
    };
    let mut body = vec![0u8; n];
    if client.read_exact(&mut body).is_err()
        || server.write_all(&length).is_err()
        || server.write_all(&body).is_err()
    {
        return;
    }
    let mut ready = 1u64;
    loop {
        let mut head = [0u8; 5];
        if client.read_exact(&mut head).is_err() {
            return;
        }
        let Some(n) = (u32::from_be_bytes(head[1..5].try_into().unwrap()) as usize).checked_sub(4)
        else {
            return;
        };
        let mut body = vec![0u8; n];
        if client.read_exact(&mut body).is_err() {
            return;
        }
        note_request(steps, head[0], &body);
        if matches!(head[0], b'Q' | b'S') {
            ready += 1;
        }
        if head[0] == b'Q' && body == b"COMMIT\0" && armed.swap(false, Ordering::SeqCst) {
            swallow.store(ready, Ordering::SeqCst);
        }
        if server.write_all(&head).is_err() || server.write_all(&body).is_err() {
            return;
        }
    }
}

/// The length of the complete backend message at the start of `bytes` (type byte and self-counting length), if any.
fn message_end(bytes: &[u8]) -> Option<usize> {
    let n = u32::from_be_bytes(bytes.get(1..5)?.try_into().ok()?) as usize;
    let end = n.checked_add(1)?;
    (n >= 4 && bytes.len() >= end).then_some(end)
}

/// Whether `held`, one complete reply, is a finished `COMMIT`: a CommandComplete `COMMIT`, then ReadyForQuery idle.
fn finished_commit(held: &[u8]) -> bool {
    let (mut at, mut completed) = (0, false);
    while let Some(end) = message_end(&held[at..]).map(|n| at + n) {
        match (held[at], &held[at + 5..end]) {
            (b'C', b"COMMIT\0") => completed = true,
            (b'Z', status) => return completed && status == b"I",
            _ => {}
        }
        at = end;
    }
    false
}

/// RWO-SOL-08: a server that stalls during a request ends the link at the bound, and the caller blocked on the reply
/// sees its connection end then, not at the proxy's teardown; dropping the proxy afterwards joins every thread at once.
/// The stalled peer is a Unix socket in its own owner-only directory (the port is only the socket's name).
#[test]
fn a_stalled_server_releases_the_blocked_caller() {
    let upstream = private_dir("sr-stall");
    let name = ".s.PGSQL.1";
    let stalled = UnixListener::bind(upstream.join(name)).unwrap();
    let proxy = AckProxy::bounded(&upstream, 1, Duration::from_millis(200), None);
    let mut caller = UnixStream::connect(proxy.dir().join(name)).unwrap();
    // A protocol 3.0 startup message the peer accepts and never answers.
    caller.write_all(&[0, 0, 0, 8, 0, 3, 0, 0]).unwrap();
    let (peer, _) = stalled.accept().unwrap();
    caller
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    let start = std::time::Instant::now();
    let read = caller.read(&mut [0u8; 1]);
    let waited = start.elapsed();
    assert!(
        matches!(read, Ok(0)),
        "the link closed the caller: {read:?}"
    );
    assert!(
        waited < Duration::from_secs(10),
        "released at the link's bound: {waited:?}"
    );
    let start = std::time::Instant::now();
    drop(proxy);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "the proxy joined promptly"
    );
    drop(peer);
    let _ = std::fs::remove_file(upstream.join(name));
    let _ = std::fs::remove_dir(&upstream);
}

/// RWO-SOL-03 (review of the r4d targeted failure): tokio-postgres pipelines a Close and Sync for a dropped statement
/// right ahead of the `COMMIT` query, so the first ReadyForQuery after the armed `COMMIT` answers the Sync, not the
/// `COMMIT`. The proxy delivers that earlier reply and withholds only the finished `COMMIT`'s. A fake server answers
/// the pipelined requests in order.
#[test]
fn a_reply_pipelined_ahead_of_the_commit_is_delivered() {
    let upstream = private_dir("sr-pipe");
    let name = ".s.PGSQL.1";
    let fake = UnixListener::bind(upstream.join(name)).unwrap();
    let proxy = AckProxy::bounded(&upstream, 1, Duration::from_secs(5), None);
    let mut caller = UnixStream::connect(proxy.dir().join(name)).unwrap();
    caller
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    // A protocol 3.0 startup message, answered with AuthenticationOk and ReadyForQuery idle.
    caller.write_all(&[0, 0, 0, 8, 0, 3, 0, 0]).unwrap();
    let (mut server, _) = fake.accept().unwrap();
    server
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    server.read_exact(&mut [0u8; 8]).unwrap();
    server
        .write_all(&[b'R', 0, 0, 0, 8, 0, 0, 0, 0, b'Z', 0, 0, 0, 5, b'I'])
        .unwrap();
    let mut startup = [0u8; 15];
    caller.read_exact(&mut startup).unwrap();
    proxy.arm();
    // Close (statement "s1") and Sync pipelined ahead of the COMMIT query, as one write.
    let close = [b'C', 0, 0, 0, 8, b'S', b's', b'1', 0];
    let sync = [b'S', 0, 0, 0, 4];
    let commit = [b'Q', 0, 0, 0, 11, b'C', b'O', b'M', b'M', b'I', b'T', 0];
    caller
        .write_all(&[&close[..], &sync, &commit].concat())
        .unwrap();
    server.read_exact(&mut [0u8; 9 + 5 + 12]).unwrap();
    // CloseComplete, ReadyForQuery in a transaction, then the COMMIT's CommandComplete and ReadyForQuery idle.
    let earlier = [b'3', 0, 0, 0, 4, b'Z', 0, 0, 0, 5, b'T'];
    let reply = [
        b'C', 0, 0, 0, 11, b'C', b'O', b'M', b'M', b'I', b'T', 0, b'Z', 0, 0, 0, 5, b'I',
    ];
    server.write_all(&[&earlier[..], &reply].concat()).unwrap();
    let mut got = Vec::new();
    let read = caller.read_to_end(&mut got);
    assert!(read.is_ok(), "the link closed the caller: {read:?}");
    assert_eq!(
        got, earlier,
        "the pipelined reply reached the caller, the COMMIT's did not"
    );
    assert!(proxy.withheld(), "the finished COMMIT's reply was withheld");
    drop(proxy);
    drop(server);
    let _ = std::fs::remove_file(upstream.join(name));
    let _ = std::fs::remove_dir(&upstream);
}
