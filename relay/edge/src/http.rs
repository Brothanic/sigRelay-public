//! Single-connection HTTPS service. Listener ownership/concurrency belongs to the
//! host; this function never binds outside loopback or starts a background task.
use crate::{
    clock::{LoginDeadline, LoginStart, RelayTime},
    Connection, Devices,
};
use sigrelay_relay_interface::{http as framing, storage::Storage, *};
use sigrelay_wire::codec::Kind;
use std::{
    io::{self, Read, Write},
    net::TcpStream,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;
/// Whole-phase deadlines on the elapsed clock (D4-opus-04), so a peer that trickles bytes cannot
/// hold a host slot: the per-call socket timeouts below bound only one stalled read or write.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Windows {
    /// The host's accept instant (`Connection::accepted_at`; without one, the start of `serve`)
    /// to completed LOGIN and its reply, TLS handshake included: the 60 s challenge lifetime and
    /// client attempt budget of V2-RELAY-010. A connection without a session ends at it.
    pub(crate) login: Duration,
    /// An issued challenge's local lifetime, before the inclusive wire tick.
    /// Tests can shorten this while leaving the accept window and wire expiry intact.
    pub(crate) challenge: Duration,
    /// One complete request, counted from the end of the previous answer: the former 60 s idle
    /// read bound, now also covering a request that arrives byte by byte.
    pub(crate) request: Duration,
    /// One complete answer or stream page (at most 2 MiB), against a reader draining slowly.
    pub(crate) response: Duration,
}
pub(crate) const WINDOWS: Windows = Windows {
    login: Duration::from_secs(60),
    challenge: crate::CHALLENGE_WINDOW,
    request: Duration::from_secs(60),
    response: Duration::from_secs(60),
};
/// A silent peer: one read waits at most this long (also within a phase).
const READ_STALL: Duration = Duration::from_secs(60);
/// Recheck the suspend-aware deadline after at most this much awake read wait.
const LOGIN_READ_POLL: Duration = Duration::from_secs(5);
/// Slow-consumer disconnect: a stalled write is cut off after 5 s.
const WRITE_STALL: Duration = Duration::from_secs(5);
/// Socket I/O against an absolute deadline: each call's OS timeout is the time left, capped at the
/// stall bound, and a call at or past the deadline fails at once (TLS I/O included).
pub(crate) struct Timed<'a> {
    socket: &'a TcpStream,
    deadline: Instant,
    login: Option<LoginDeadline>,
}
impl<'a> Timed<'a> {
    pub(crate) fn new(socket: &'a TcpStream, deadline: Instant) -> Self {
        Self {
            socket,
            deadline,
            login: None,
        }
    }
    fn with_login(mut self, deadline: Option<LoginDeadline>) -> Self {
        self.login = deadline;
        self
    }
    fn left(&self, stall: Duration) -> io::Result<Duration> {
        let left = self
            .deadline
            .saturating_duration_since(Instant::now())
            .min(stall);
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        match self.login {
            Some(by) => by
                .remaining()
                .map(|remaining| left.min(remaining))
                .map_err(|_| io::ErrorKind::TimedOut.into()),
            None => Ok(left),
        }
    }
}
impl Read for Timed<'_> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        loop {
            let left = self.left(READ_STALL)?;
            let poll = self.login.is_some() && left > LOGIN_READ_POLL;
            let wait = if poll { LOGIN_READ_POLL } else { left };
            self.socket.set_read_timeout(Some(wait))?;
            match self.socket.read(b) {
                Err(e)
                    if poll
                        && matches!(
                            e.kind(),
                            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                        ) => {}
                result => {
                    let n = result?;
                    if self.login.is_some() {
                        // A read can succeed after resume with an expired elapsed deadline.
                        // Keep late TLS input out of the protocol.
                        self.left(READ_STALL)?;
                    }
                    return Ok(n);
                }
            }
        }
    }
}
impl Write for Timed<'_> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.socket
            .set_write_timeout(Some(self.left(WRITE_STALL)?))?;
        self.socket.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.socket.flush()
    }
}
fn within(window: Duration) -> Result<Instant, Error> {
    Instant::now().checked_add(window).ok_or(Error::Rejected)
}
/// Host event source: wake on append, generation/removal or shutdown, including
/// empty-queue removal. Latch events before FETCH so append-before-wait cannot
/// lose a wakeup. MUST return within max_wait and distinguish events from
/// timeouts. The edge checks peer closure at every wake.
pub trait Events {
    fn wait(&mut self, max_wait: Duration) -> Result<Wake, Error>;
    /// An idle subscription fetches again at least this often (thirty seconds
    /// bounds idle storage traffic) but pushes only a page with entries, never a
    /// liveness page (V2-RELAY-039). Peer closure is checked every 100 ms.
    fn liveness_interval(&self) -> Duration {
        Duration::from_secs(30)
    }
}
/// B6-opus-02: consecutive empty pages with `more` the stream drains without waiting (the store's progress lemma
/// keeps the real number far lower: each capped page tightens up to its cap of stale entries).
pub(crate) const EMPTY_MORE_PAGES: u32 = 16;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    Event,
    Timeout,
    Shutdown,
}
/// One chunk of the subscription response body: a push or the terminal refusal.
fn write_chunk(io: &mut impl Write, bytes: &[u8]) -> Result<(), Error> {
    write!(io, "{:x}\r\n", bytes.len()).map_err(|_| Error::Disconnected)?;
    io.write_all(bytes)
        .and_then(|_| io.write_all(b"\r\n"))
        .and_then(|_| io.flush())
        .map_err(|_| Error::Disconnected)
}
fn read_request(io: &mut impl Read) -> Result<(bool, Zeroizing<Vec<u8>>), Error> {
    let start = framing::line(io)?;
    let streaming = match start.as_str() {
        "POST /srbe HTTP/1.1\r\n" => false,
        "POST /stream HTTP/1.1\r\n" => true,
        _ => return Err(Error::Rejected),
    };
    // headers() checks the start line too, so chain our consumed public line back.
    let mut combined = std::io::Cursor::new(start.into_bytes()).chain(io);
    let n = framing::headers(
        &mut combined,
        if streaming {
            "POST /stream HTTP/1.1\r\n"
        } else {
            "POST /srbe HTTP/1.1\r\n"
        },
    )?;
    // headers caps n at MAX_CONTAINER. A partial LOGIN body can already contain proof secrets.
    // This guard wipes our copy. Decrypted bytes buffered separately by rustls are outside that guarantee.
    let mut body = Zeroizing::new(vec![0; n]);
    combined
        .read_exact(body.as_mut_slice())
        .map_err(|_| Error::Disconnected)?;
    Ok((streaming, body))
}
impl Connection {
    pub fn serve(
        &mut self,
        mut socket: TcpStream,
        clock: impl Fn() -> u64,
        devices: &impl Devices,
        store: &mut impl Storage,
        events: &mut impl Events,
    ) -> Result<(), Error> {
        if !socket
            .local_addr()
            .map_err(|_| Error::Disconnected)?
            .ip()
            .is_loopback()
        {
            return Err(Error::Rejected);
        }
        socket
            .set_nonblocking(false)
            .map_err(|_| Error::Disconnected)?;
        // A cut-off client must reconnect + LOGIN and resume its committed cursor. The LOGIN window counts from the
        // host's accept instant when the host gives one (`Connection::accepted_at`), else from here.
        if self.login_by.is_none() {
            self.accepted_at(LoginStart::now()?)?;
        }
        let login_by = self.login_by.ok_or(Error::Rejected)?;
        login_by.check()?;
        let relay_time = RelayTime::start(clock())?;
        let clock = || relay_time.now();
        let mut io = Timed::new(&socket, within(self.windows.login)?).with_login(Some(login_by));
        while self.tls.is_handshaking() {
            self.tls.complete_io(&mut io).map_err(|_| Error::Rejected)?;
        }
        let result = self.serve_requests(&mut socket, login_by, &clock, devices, store, events);
        // RWO-SOL-07: records still queued mean an answer did not leave before its deadline; flushing
        // them now would send it late. Such a connection is dropped with nothing more written.
        let unsent = self.tls.wants_write();
        self.disconnect();
        // D4-opus-06: after a clean end, send the queued close_notify, so an orderly end differs from
        // a truncation. Bounded and best effort: the connection is over either way.
        if unsent {
            return result;
        }
        if let Ok(by) = within(WRITE_STALL) {
            let mut io = Timed::new(&socket, by);
            while self.tls.wants_write() {
                if self.tls.write_tls(&mut io).is_err() {
                    break;
                }
            }
        }
        result
    }
    fn serve_requests(
        &mut self,
        socket: &mut TcpStream,
        login_by: LoginDeadline,
        clock: &impl Fn() -> Result<u64, Error>,
        devices: &impl Devices,
        store: &mut impl Storage,
        events: &mut impl Events,
    ) -> Result<(), Error> {
        loop {
            // Before LOGIN every read and every answer, LOGIN's own reply included, ends with the LOGIN window
            // (RWO-SOL-04); `execute` also refuses to create a session at or after it.
            let cap = self.session.is_none().then_some(login_by);
            // V2-META-010: an unused challenge expires during both an idle wait and a partial request.
            // Keep the cap through all framing, including an incomplete TLS record or HTTP body.
            let read_cap = self.pending_cap(cap);
            let mut io = Timed::new(socket, within(self.windows.request)?).with_login(read_cap);
            let (streaming, bytes) =
                read_request(&mut rustls::Stream::new(&mut self.tls, &mut io))?;
            // Rustls may have completed framing from buffered plaintext.
            if read_cap.is_some() {
                io.left(READ_STALL).map_err(|_| Error::Disconnected)?;
            }
            let request = match Request::decode(MESSAGES, &bytes) {
                Ok(r) => r,
                Err(_) => {
                    // V2-RELAY-022: refusals answer with the same request_id,
                    // REJECTED and no entries; never dispatch unsupported ops.
                    // Only recover an ID from a complete, recognizable A.15 frame.
                    // Entry codecs for unsupported operations may be absent.
                    if bytes.len() < 92
                        || bytes.get(..12) != Some(b"SRB1\0\x01\x81\x20\x81\x20\x80\0")
                        || u32::from_be_bytes(array(&bytes, 12)?) as usize
                            != bytes.len().checked_sub(16).ok_or(Error::Rejected)?
                    {
                        return Err(Error::Rejected);
                    }
                    let response = container(Kind::RelayResponse, array(&bytes, 56)?, 0x9204, &[])?;
                    let mut io =
                        Timed::new(socket, within(self.windows.response)?).with_login(read_cap);
                    framing::write_message(
                        &mut rustls::Stream::new(&mut self.tls, &mut io),
                        "HTTP/1.1 200 OK",
                        &response,
                    )?;
                    continue;
                }
            };
            if streaming && request.operation != Operation::Subscribe {
                return Err(Error::Rejected);
            }
            if !streaming {
                let mut grant = None;
                let response = if request.operation == Operation::Subscribe {
                    // V2-RELAY-034/039: SUBSCRIBE delivers pushes on a live stream.
                    let bytes = container(Kind::RelayResponse, request.id, 0x9204, &[])?;
                    Response::decode(&request, bytes)?
                } else {
                    self.fetch_wait(&request, clock, devices, store, events, socket, &mut grant)?
                };
                let response = response.check_page_authority(&request, |first| {
                    self.check_page_authority(&request, first, grant, devices, store)
                })?;
                // A successful replacement owns the slot now. A refusal that
                // left the previous challenge live keeps its earlier cutoff.
                let mut io = Timed::new(socket, within(self.windows.response)?)
                    .with_login(self.pending_cap(cap));
                framing::write_message(
                    &mut rustls::Stream::new(&mut self.tls, &mut io),
                    "HTTP/1.1 200 OK",
                    response.as_bytes(),
                )?;
                continue;
            }
            return self.serve_stream(socket, bytes, read_cap, clock, devices, store, events);
        }
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "one private step of serve_requests"
    )]
    fn serve_stream(
        &mut self,
        socket: &mut TcpStream,
        mut bytes: Zeroizing<Vec<u8>>,
        cap: Option<LoginDeadline>,
        clock: &impl Fn() -> Result<u64, Error>,
        devices: &impl Devices,
        store: &mut impl Storage,
        events: &mut impl Events,
    ) -> Result<(), Error> {
        let response_window = self.windows.response;
        let mut timed = Timed::new(socket, within(response_window)?).with_login(cap);
        let io = &mut rustls::Stream::new(&mut self.tls, &mut timed);
        io.write_all(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Type: application/srbe\r\n\r\n").map_err(|_|Error::Disconnected)?;
        let interval = events.liveness_interval().max(Duration::from_millis(100));
        let mut grant = None;
        let mut empty_more = 0u32;
        loop {
            // V2-RELAY-039 (A6b): a push always carries at least one entry. A successful selection without entries
            // (the first read of an idle queue, a liveness or tick wake) is classified before any SUBSCRIBE response
            // exists and is not pushed (RELAY-A6B, F2-opus-01). After a page the next selection starts above its
            // validated last sequence, a terminal marker's included.
            let push = Push::select(&mut bytes, |request| {
                self.respond(request, clock, devices, store, &mut grant)
            })?;
            let request = Request::decode(MESSAGES, &bytes)?;
            let push = push.check_authority(&request, |first| {
                self.check_page_authority(&request, first, grant, devices, store)
            })?;
            // Each page is one answer with its own window.
            let mut timed = Timed::new(socket, within(response_window)?).with_login(cap);
            let io = &mut rustls::Stream::new(&mut self.tls, &mut timed);
            let (idle, more) = match push {
                Push::Idle { more } => (true, more),
                Push::Page { response, more, .. } => {
                    write_chunk(io, response.as_bytes())?;
                    (false, more)
                }
                Push::End(response) => {
                    write_chunk(io, response.as_bytes())?;
                    io.write_all(b"0\r\n\r\n")
                        .and_then(|_| io.flush())
                        .map_err(|_| Error::Disconnected)?;
                    return Ok(());
                }
            };
            // A full page may have more retained rows: drain without waiting. B6-opus-02: a capped page can be empty
            // with `more` set while the store tightens stale entries, and draining on is how it progresses; after
            // `EMPTY_MORE_PAGES` such pages in a row the stream waits once, so a progress failure costs latency
            // instead of a busy loop over the store.
            empty_more = if more && idle {
                empty_more.saturating_add(1)
            } else {
                0
            };
            let drain = more && empty_more <= EMPTY_MORE_PAGES;
            if !drain {
                empty_more = 0;
            }
            if !drain && !self.wait_stream(socket, events, interval)? {
                let mut timed = Timed::new(socket, within(response_window)?).with_login(cap);
                let io = &mut rustls::Stream::new(&mut self.tls, &mut timed);
                io.write_all(b"0\r\n\r\n")
                    .and_then(|_| io.flush())
                    .map_err(|_| Error::Disconnected)?;
                return Ok(());
            }
            self.check_peer(socket)?;
        }
    }
    fn wait_stream(
        &mut self,
        socket: &mut TcpStream,
        events: &mut impl Events,
        interval: Duration,
    ) -> Result<bool, Error> {
        let deadline = std::time::Instant::now()
            .checked_add(interval)
            .ok_or(Error::Rejected)?;
        loop {
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            let wake = events.wait(remaining.min(Duration::from_millis(100)))?;
            if wake == Wake::Shutdown {
                return Ok(false);
            }
            self.check_peer(socket)?;
            if wake == Wake::Event || std::time::Instant::now() >= deadline {
                return Ok(true);
            }
        }
    }
    fn check_peer(&mut self, socket: &mut TcpStream) -> Result<(), Error> {
        socket
            .set_nonblocking(true)
            .map_err(|_| Error::Disconnected)?;
        let result = match self.tls.read_tls(socket) {
            Ok(0) => Err(Error::Disconnected),
            Ok(_) => {
                let state = self
                    .tls
                    .process_new_packets()
                    .map_err(|_| Error::Disconnected)?;
                if state.peer_has_closed() || state.plaintext_bytes_to_read() > 0 {
                    Err(Error::Disconnected)
                } else {
                    Ok(())
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(()),
            Err(_) => Err(Error::Disconnected),
        };
        socket
            .set_nonblocking(false)
            .map_err(|_| Error::Disconnected)?;
        result
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "one private step of serve_requests"
    )]
    fn fetch_wait(
        &mut self,
        request: &Request<'_>,
        clock: &impl Fn() -> Result<u64, Error>,
        devices: &impl Devices,
        store: &mut impl Storage,
        events: &mut impl Events,
        socket: &mut TcpStream,
        grant: &mut Option<super::AuthorityId>,
    ) -> Result<Response, Error> {
        let wait = if request.operation == Operation::Fetch {
            let entries = request.entries()?;
            u32::from_be_bytes(array(
                entries.first().ok_or(Error::Rejected)?.core().body(),
                50,
            )?)
            .min(MAX_WAIT_MS)
        } else {
            0
        };
        let deadline = std::time::Instant::now()
            .checked_add(Duration::from_millis(wait.into()))
            .ok_or(Error::Rejected)?;
        loop {
            let response = Response::decode(
                request,
                self.respond(request, clock, devices, store, grant)?,
            )?;
            let empty = response.as_bytes().get(88..92) == Some(&[0x92, 0, 0, 1]);
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if !empty || remaining.is_zero() {
                return Ok(response);
            }
            if events.wait(remaining.min(Duration::from_millis(100)))? == Wake::Shutdown {
                return Ok(response);
            }
            self.check_peer(socket)?;
            if std::time::Instant::now() >= deadline {
                return Ok(response);
            }
        }
    }
}
