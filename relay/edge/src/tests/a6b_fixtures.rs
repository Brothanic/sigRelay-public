//! RELAY-A6B fixtures on the real edge. Each bad case has a passing control beside it and names the
//! guard it must fail without.
use super::{
    deadlines::{exchange, windows},
    endings::{tls_client, Idle},
    stream_suite::{backend, backend_with, Live},
    tls_fixture::{Backend, F},
    *,
};
use sigrelay_relay_conformance::{
    limits::{route_limited, ManualClock},
    reference::{Memory, ROUTE},
    suite::{self, Fixture},
};
use sigrelay_relay_interface::http as framing;
use std::{
    cell::Cell,
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc, Mutex,
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};

fn limited(clock: &ManualClock) -> F<Live> {
    F::with_limits(backend(), Duration::from_millis(100), route_limited(clock))
}

/// The stream-suite backend, counting the edge's own live lookups and admission checks. `Live::admit`
/// looks its device up on `Live`, so that nested lookup is not counted here.
#[derive(Clone)]
struct Counting {
    live: Live,
    current: Arc<AtomicUsize>,
    admit: Arc<AtomicUsize>,
}
impl Devices for Counting {
    fn current(&self, device: [u8; 32]) -> Result<DeviceKeys, Error> {
        self.current.fetch_add(1, Ordering::SeqCst);
        self.live.current(device)
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        self.live.login_current(device, deadline)
    }
    fn admit(&self, p: Principal, r: [u8; 32]) -> Result<(), Error> {
        self.admit.fetch_add(1, Ordering::SeqCst);
        self.live.admit(p, r)
    }
}
impl Backend for Counting {
    type Store = <Live as Backend>::Store;
    fn storage(&self, fetches: Arc<AtomicUsize>) -> Self::Store {
        self.live.storage(fetches)
    }
    fn enabled(&self, v: bool) {
        self.live.enabled(v);
    }
    fn generation(&self, v: u64) {
        self.live.generation(v);
    }
    fn enrolled_after(&self, v: u64) {
        self.live.enrolled_after(v);
    }
    fn eligible(&self, v: bool) {
        self.live.eligible(v);
    }
    fn currency(&self, v: [u64; 2]) {
        self.live.currency(v);
    }
    fn clock(&self, v: u64) {
        self.live.clock(v);
    }
    fn messaging(&self, v: bool) {
        self.live.messaging(v);
    }
    fn foreign_route(&self) -> [u8; 32] {
        self.live.foreign_route()
    }
}

#[test]
fn f1_fresh_bad_digest_over_real_tls() {
    let clock = ManualClock::default();
    suite::a6b::fresh_bad_digest(&limited(&clock), &clock);
}

/// F1: the edge refuses a bad digest before either device call. Fails without the digest check in
/// `Connection::execute`: storage would still refuse, but only after both calls.
#[test]
fn f1_a_bad_digest_reaches_neither_current_nor_admit() {
    let current = Arc::new(AtomicUsize::new(0));
    let admit = Arc::new(AtomicUsize::new(0));
    let f = F::new(Counting {
        live: backend(),
        current: Arc::clone(&current),
        admit: Arc::clone(&admit),
    });
    let calls = || (current.load(Ordering::SeqCst), admit.load(Ordering::SeqCst));
    let mut p = f.port();
    assert_eq!(calls(), (0, 0), "LOGIN has its own lookup");
    // Control: an authorized submit makes each call once.
    suite::submit(&mut p, 1);
    assert_eq!(calls(), (1, 1));
    for bad in suite::a6b::bad_digests(&suite::envelope(2)) {
        let route = suite::reference(0x9600, ROUTE);
        let r = suite::request(Operation::Submit, &[&route, &bad]);
        assert_eq!(suite::exchange(&mut p, &r)[88..92], [0x92, 0x04, 0, 0]);
        assert_eq!(calls(), (1, 1), "a bad digest reached a device call");
    }
    let answer = suite::submit(&mut p, 2);
    assert_eq!(answer[88..92], [0x92, 0, 0, 1], "the session is still live");
    assert_eq!(calls(), (2, 2));
}

#[test]
fn f4_fresh_wrong_slot_over_real_tls() {
    let clock = ManualClock::default();
    suite::a6b::fresh_wrong_slot(&limited(&clock), &clock);
}

#[test]
fn f6_cursor_pairs_over_real_tls() {
    suite::a6b::cursor_pairs(&F::new(backend()));
    let marker = backend_with(Memory::resume_fixture(3, 2).unwrap());
    suite::a6b::cursor_pairs_below_a_marker(&F::new(marker));
}

/// Room for the OS to round a socket timeout that it stores.
const ROUNDING: Duration = Duration::from_millis(100);
/// Scheduling margin for a loaded gate host, counted from the cutoff itself.
const MARGIN: Duration = Duration::from_millis(2_500);
/// The longest read wait before LOGIN (`http::LOGIN_READ_POLL`).
const POLL: Duration = Duration::from_secs(5);

type Server = JoinHandle<(Result<(), Error>, Instant)>;

/// One served connection, plus a second handle on the server's socket. Both handles share one set of
/// options, so the second one shows the timeout the edge set for its latest read or write.
struct Watched {
    tls: rustls::StreamOwned<ClientConnection, TcpStream>,
    socket: TcpStream,
    /// The LOGIN window starts after `accepted` and before `ready`.
    accepted: Instant,
    ready: Instant,
    server: Server,
}
/// A challenge reply. The edge issued the challenge between the two instants.
struct Issued {
    answer: Vec<u8>,
    earliest: Instant,
    latest: Instant,
}
impl Watched {
    fn serve(windows: http::Windows, devices: impl Devices + Send + 'static) -> Self {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let (config, _, _) = configs();
        let (handle, watched) = mpsc::channel();
        let server = std::thread::spawn(move || {
            let (socket, _) = listener.accept().unwrap();
            let accepted = Instant::now();
            handle
                .send((socket.try_clone().unwrap(), accepted))
                .unwrap();
            let mut c = Connection::new(
                ServerConnection::new(config).unwrap(),
                sigrelay_relay_conformance::limits::unmetered(),
            );
            c.windows = windows;
            let result = c.serve(socket, || 101, &devices, &mut Store(0), &mut Idle);
            let ended = Instant::now();
            assert!(c.session.is_none() && c.pending.is_none());
            (result, ended)
        });
        let tls = tls_client(address);
        let ready = Instant::now();
        let (socket, accepted) = watched.recv().unwrap();
        Self {
            tls,
            socket,
            accepted,
            ready,
            server,
        }
    }
    fn challenge(&mut self) -> Issued {
        let earliest = Instant::now();
        let answer = exchange(&mut self.tls, &challenge_request([1; 32]));
        let latest = Instant::now();
        assert_eq!(answer[88..90], OK);
        Issued {
            answer,
            earliest,
            latest,
        }
    }
    fn login(&mut self, proof: &[u8]) -> Vec<u8> {
        exchange(&mut self.tls, &request(Operation::Login, proof))
    }
    /// LOGIN's whole answer, or the client's error if the edge ends the connection instead.
    fn try_login(&mut self, proof: &[u8]) -> Result<Vec<u8>, Error> {
        let login = request(Operation::Login, proof);
        framing::write_message(&mut self.tls, "POST /srbe HTTP/1.1", &login)?;
        let n = framing::headers(&mut self.tls, "HTTP/1.1 200 OK\r\n")?;
        framing::read_body(&mut self.tls, n)
    }
    fn read_wait(&self) -> Duration {
        self.socket.read_timeout().unwrap().unwrap()
    }
    /// Waits until the edge starts a read that may wait at most `short` (below `POLL`). The client sends
    /// nothing meanwhile. Returns the earliest and latest instant at which that read's deadline can lie.
    fn second_read(&self, short: Duration) -> [Instant; 2] {
        let start = Instant::now();
        let mut first = None;
        loop {
            let sampled = Instant::now();
            let wait = self.read_wait();
            let now = Instant::now();
            assert!(wait <= POLL + ROUNDING, "one read may wait {wait:?}");
            if wait <= short {
                let first: Instant = first.expect("the host was too slow to show the first read");
                return [first + wait, now + wait];
            }
            first = Some(sampled);
            assert!(
                !self.server.is_finished(),
                "the edge ended instead of reading again"
            );
            assert!(start.elapsed() < 2 * POLL, "no second read");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    /// The client leaves and the server thread ends.
    fn finish(self) {
        drop(self.tls);
        drop(self.socket);
        let _ = self.server.join().unwrap();
    }
}
/// The edge ended the connection at its cutoff, which lies between `earliest` and `latest`.
fn assert_cut(server: Server, [earliest, latest]: [Instant; 2], what: &str) {
    let (result, ended) = server.join().unwrap();
    assert!(result.is_err(), "{what}: the edge ended the connection");
    assert!(
        ended >= earliest,
        "{what}: cut {:?} early",
        earliest - ended
    );
    assert!(
        ended < latest + MARGIN,
        "{what}: cut {:?} after the cutoff",
        ended - latest
    );
}
fn sleep_until(at: Instant) {
    std::thread::sleep(at.saturating_duration_since(Instant::now()));
}
const OK: [u8; 2] = 0x9200u16.to_be_bytes();

/// The fixture device, counting login lookups.
struct CountedLogin(Device, Arc<AtomicUsize>);
impl Devices for CountedLogin {
    fn current(&self, device: [u8; 32]) -> Result<DeviceKeys, Error> {
        self.0.current(device)
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        self.1.fetch_add(1, Ordering::SeqCst);
        self.0.login_current(device, deadline)
    }
    fn admit(&self, p: Principal, route: [u8; 32]) -> Result<(), Error> {
        self.0.admit(p, route)
    }
}

// F9, the part that works on real time. These tests cannot make bytes arrive after the cutoff, and
// cannot jump the elapsed clock `E` during a blocked read: that needs a replaceable source behind
// `clock::elapsed_ms`, which does not exist yet.

/// F9: the edge configures every read before LOGIN to wait at most 5 s. This checks the socket option
/// only. Fails without the `LOGIN_READ_POLL` cap in `Timed::read`.
#[test]
fn f9_a_read_before_login_waits_at_most_five_seconds() {
    let mut s = Watched::serve(windows(30_000, 30_000), Device::new());
    let long = |s: &Watched| s.read_wait() > POLL + ROUNDING;
    let issued = s.challenge();
    let p = proof(&issued.answer[96..], &Device::new(), &s.tls.conn);
    // Whether this shows the read before or after the reply, both come before LOGIN.
    assert!(!long(&s), "a read before LOGIN waits longer than 5 s");
    // Control: after LOGIN the read waits for the whole request window, and this handle sees it.
    assert_eq!(s.login(&p)[88..90], OK);
    let start = Instant::now();
    while !long(&s) {
        assert!(start.elapsed() < Duration::from_secs(5), "no long read");
        std::thread::sleep(Duration::from_millis(10));
    }
    s.finish();
}

/// The LOGIN window of the two tests below. Its first read waits `POLL`, so the second one can wait at
/// most the other 4 s. The two reads look different on the socket.
const RECHECK: Duration = Duration::from_secs(9);

/// F9: after a 5 s wait without bytes the edge reads again, and LOGIN still works. Fails if
/// `Timed::read` returns that timeout instead.
#[test]
fn f9_the_recheck_keeps_a_live_challenge() {
    let mut s = Watched::serve(windows(9_000, 30_000), Device::new());
    let issued = s.challenge();
    let p = proof(&issued.answer[96..], &Device::new(), &s.tls.conn);
    s.second_read(RECHECK - POLL + ROUNDING);
    assert_eq!(s.login(&p)[88..90], OK, "LOGIN after one recheck");
    s.finish();
}

/// F9: the second read keeps the first cutoff. A LOGIN whose last bytes never come is cut at the 9 s
/// window, not 5 s after the recheck, and is never looked up. Fails if a recheck renews the deadline.
#[test]
fn f9_the_recheck_never_renews_the_cutoff_of_a_partial_login() {
    for complete in [true, false] {
        let lookups = Arc::new(AtomicUsize::new(0));
        let devices = CountedLogin(Device::new(), Arc::clone(&lookups));
        let mut s = Watched::serve(windows(9_000, 30_000), devices);
        let issued = s.challenge();
        let p = proof(&issued.answer[96..], &Device::new(), &s.tls.conn);
        let mut wire = Zeroizing::new(Vec::<u8>::new());
        let login = request(Operation::Login, &p);
        framing::write_message(&mut *wire, "POST /srbe HTTP/1.1", &login).unwrap();
        let (first, rest) = wire.split_at(wire.len() - 64);
        s.tls.write_all(first).unwrap();
        s.tls.flush().unwrap();
        // The second read, in the middle of the request, still ends at the LOGIN window.
        let [earliest, latest] = s.second_read(RECHECK - POLL + ROUNDING);
        assert!(
            latest + ROUNDING >= s.accepted + RECHECK,
            "a shorter cutoff"
        );
        assert!(
            earliest <= s.ready + RECHECK + Duration::from_millis(500),
            "the recheck moved the cutoff"
        );
        assert_eq!(lookups.load(Ordering::SeqCst), 1, "the challenge's lookup");
        if complete {
            // Control: the last bytes arrive after the recheck and inside the window.
            s.tls.write_all(rest).unwrap();
            s.tls.flush().unwrap();
            let n = framing::headers(&mut s.tls, "HTTP/1.1 200 OK\r\n").unwrap();
            assert_eq!(framing::read_body(&mut s.tls, n).unwrap()[88..90], OK);
            assert_eq!(lookups.load(Ordering::SeqCst), 2);
            s.finish();
        } else {
            let cutoff = [s.accepted + RECHECK, s.ready + RECHECK];
            assert_cut(s.server, cutoff, "partial LOGIN");
            assert_eq!(lookups.load(Ordering::SeqCst), 1, "no LOGIN dispatch");
        }
    }
}

/// F11: the clock reading that `verify_login` takes after the proof passed and before it installs the
/// session. Readings 1 to 3 belong to `check_pending`, the first live check and `Challenge::verify`.
const AFTER_PROOF: usize = 4;
/// One LOGIN through a real TLS pair. `clock` gets the number of each reading and returns the relay
/// time. Returns whether LOGIN was accepted and how many readings it took.
fn login_with_clock(
    s: &mut Connection,
    d: &Device,
    p: &[u8],
    clock: impl Fn(usize) -> u64,
) -> (bool, usize) {
    let readings = Cell::new(0);
    let counted = || -> Result<u64, Error> {
        readings.set(readings.get() + 1);
        Ok(clock(readings.get()))
    };
    let r = request(Operation::Login, p);
    let login = Request::decode(MESSAGES, &r).unwrap();
    let bytes = s
        .respond(&login, &counted, d, &mut Store(0), &mut None)
        .unwrap();
    let response = Response::decode(&login, bytes).unwrap();
    (response.as_bytes()[88..90] == OK, readings.get())
}

/// F11: the cutoff passes after the proof was checked and before the session is installed. Fails
/// without `by.check()` in the last check of `verify_login`.
#[test]
fn f11_a_cutoff_between_proof_and_session_installs_nothing() {
    let d = Device::new();
    let mut store = Store(0);
    // Control: the same LOGIN in time is accepted and reaches the stop.
    let (mut s, c) = pair();
    let p = proof(&challenge(&mut s, &d, &mut store), &d, &c);
    let in_time = login_with_clock(&mut s, &d, &p, |_| 102);
    assert_eq!(in_time, (true, AFTER_PROOF));
    assert!(s.session.is_some());
    // A proof that fails its check never reaches the stop, so the stop lies after the check.
    let (mut s, c) = pair();
    let mut bad = proof(&challenge(&mut s, &d, &mut store), &d, &c);
    *bad.last_mut().unwrap() ^= 1;
    let refused = login_with_clock(&mut s, &d, &bad, |_| 102);
    assert_eq!(refused, (false, AFTER_PROOF - 1));
    // Hold a good proof at the stop until the cutoff has passed. Relay time itself stays in the window.
    let (mut s, c) = pair();
    let p = proof(&challenge(&mut s, &d, &mut store), &d, &c);
    let by = LoginStart::now()
        .unwrap()
        .deadline(Duration::from_secs(5))
        .unwrap();
    s.login_by = Some(by);
    let reached_in_time = Cell::new(false);
    let late = login_with_clock(&mut s, &d, &p, |reading| {
        if reading == AFTER_PROOF {
            reached_in_time.set(by.check().is_ok());
            while by.check().is_ok() {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        102
    });
    assert!(reached_in_time.get(), "the proof passed before the cutoff");
    assert_eq!(late, (false, AFTER_PROOF));
    assert!(s.session.is_none(), "no session after the cutoff");
    assert!(s.pending.is_none(), "the challenge is gone");
    // The used proof stays dead. A fresh challenge works again.
    s.login_by = None;
    assert!(!login(&mut s, &d, &mut store, &p, 103));
    let p = proof(&challenge(&mut s, &d, &mut store), &d, &c);
    assert!(login(&mut s, &d, &mut store, &p, 104));
}

/// F11: the last live check accepts exactly the wire expiry and refuses one millisecond later. Fails
/// without `live_at` in the last check of `verify_login`.
#[test]
fn f11_the_last_check_includes_the_wire_expiry() {
    let d = Device::new();
    let mut store = Store(0);
    // `challenge` issues at relay time 100.
    let expiry = 100 + CHALLENGE_LIFETIME_MS;
    for (last, accepted) in [(expiry, true), (expiry + 1, false)] {
        let (mut s, c) = pair();
        let p = proof(&challenge(&mut s, &d, &mut store), &d, &c);
        // Every earlier reading is the expiry itself.
        let result = login_with_clock(&mut s, &d, &p, |reading| {
            if reading == AFTER_PROOF {
                last
            } else {
                expiry
            }
        });
        assert_eq!(result, (accepted, AFTER_PROOF));
        assert_eq!(s.session.is_some(), accepted);
        assert!(s.pending.is_none(), "the challenge is gone");
    }
}

/// A short challenge window inside long LOGIN and response windows, so only the challenge can end a
/// connection, and a reply without a challenge cutoff always gets the whole 5 s write stall.
fn challenge_window(ms: u64) -> http::Windows {
    http::Windows {
        challenge: Duration::from_millis(ms),
        response: Duration::from_secs(30),
        ..windows(30_000, 30_000)
    }
}

/// F13, the base case: a served challenge ends its connection at its own cutoff, long before the LOGIN
/// window. Fails without `pending_cap` on the read path.
#[test]
fn f13_an_unused_challenge_ends_the_connection_at_its_cutoff() {
    let window = Duration::from_millis(3_000);
    let mut s = Watched::serve(challenge_window(3_000), Device::new());
    let issued = s.challenge();
    let cutoff = [issued.earliest + window, issued.latest + window];
    assert_cut(s.server, cutoff, "unused challenge");
    // Control: a connection without a challenge outlives that time and still logs in.
    let mut s = Watched::serve(challenge_window(3_000), Device::new());
    sleep_until(s.ready + window + Duration::from_millis(300));
    let issued = s.challenge();
    let p = proof(&issued.answer[96..], &Device::new(), &s.tls.conn);
    assert_eq!(s.login(&p)[88..90], OK);
    s.finish();
}

/// F13: the replacement reply is sent under the new 4 s challenge budget, and the new proof works after
/// the old cutoff. The socket's write limit must be what the new challenge has left: more than the old
/// challenge had left, and at most 4 s. A reply without `pending_cap` would have the 5 s write limit.
/// Fails if the reply or the next read keeps the old cutoff, or if the reply has no challenge cutoff.
/// This checks the limit the socket received. It does not stall a real write.
#[test]
fn f13_a_replacement_lives_past_the_old_cutoff() {
    // A served challenge has one more millisecond than its window, because the wire expiry is inclusive.
    let window = Duration::from_millis(4_001);
    let mut s = Watched::serve(challenge_window(4_000), Device::new());
    let old = s.challenge();
    sleep_until(old.latest + Duration::from_millis(2_001));
    let new = s.challenge();
    assert!(new.answer[96..] != old.answer[96..], "a replacement");
    let limit = s.socket.write_timeout().unwrap().unwrap();
    // The 30 s LOGIN window also limits the write. It must still leave more than the 5 s write stall, so that it
    // cannot be what a reply without a challenge cutoff shows.
    assert!(
        new.latest + Duration::from_secs(10) < s.accepted + Duration::from_secs(30),
        "the host was too slow: the LOGIN window may set the limit"
    );
    // The most the old challenge could have left, and the least the new one must have left.
    let old_left = (old.latest + window).saturating_duration_since(new.earliest);
    let new_left = window.saturating_sub(new.latest - new.earliest + ROUNDING);
    println!("f13 reply: limit {limit:?}, old at most {old_left:?}, new at least {new_left:?}");
    assert!(
        new_left > old_left + ROUNDING,
        "the host was too slow to tell the budgets apart"
    );
    assert!(limit >= new_left, "the reply had only {limit:?}");
    assert!(
        limit <= window + ROUNDING,
        "the reply had no challenge cutoff: {limit:?}"
    );
    let p = proof(&new.answer[96..], &Device::new(), &s.tls.conn);
    // The old cutoff lies between these two, and the new one at least `window` after `new.earliest`. An edge that kept
    // the old one has ended by the time LOGIN is sent.
    let cutoff = [old.earliest + window, old.latest + window];
    sleep_until(cutoff[1] + Duration::from_millis(300));
    let ended_first = s.server.is_finished();
    let sent = Instant::now();
    println!(
        "f13 LOGIN: sent {:?} after the old cutoff",
        sent - cutoff[0]
    );
    match s.try_login(&p) {
        Ok(answer) => {
            assert_eq!(answer[88..90], OK, "LOGIN after the old cutoff");
            s.finish();
        }
        Err(e) => {
            let failed = Instant::now();
            drop(s.tls);
            drop(s.socket);
            let (result, ended) = s.server.join().unwrap();
            assert!(
                failed < new.earliest + window,
                "the host was too slow: LOGIN failed after the new cutoff"
            );
            assert!(
                ended_first && result.is_err() && ended >= cutoff[0],
                "LOGIN failed ({e:?}), but not by the old cutoff: {result:?}"
            );
            panic!(
                "no LOGIN answer, cut at the old cutoff: cut {:?} and sent {:?} after it ({e:?})",
                ended - cutoff[0],
                sent - cutoff[0]
            );
        }
    }
}

/// What the replacement's lookup saw.
struct Seen {
    started: Instant,
    /// The time it was given, measured after `started` and before `sampled`.
    left: Duration,
    sampled: Instant,
    ended: Instant,
    /// Its deadline had passed when it ended.
    expired: bool,
}
/// The fixture device whose second login lookup, the replacement's, is refused: at once, or after both
/// `hold_until` and the deadline it was given have passed.
struct RefusedReplacement {
    device: Device,
    lookups: AtomicUsize,
    hold_until: Arc<Mutex<Option<Instant>>>,
    seen: Arc<Mutex<Option<Seen>>>,
}
impl Devices for RefusedReplacement {
    fn current(&self, device: [u8; 32]) -> Result<DeviceKeys, Error> {
        self.device.current(device)
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        if self.lookups.fetch_add(1, Ordering::SeqCst) != 1 {
            return self.device.login_current(device, deadline);
        }
        let started = Instant::now();
        let left = deadline.remaining()?;
        let sampled = Instant::now();
        if let Some(until) = *self.hold_until.lock().unwrap() {
            // Ends by itself if a wrong, long deadline arrives.
            while (Instant::now() < until || deadline.check().is_ok())
                && started.elapsed() < Duration::from_secs(8)
            {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let expired = deadline.check().is_err();
        *self.seen.lock().unwrap() = Some(Seen {
            started,
            left,
            sampled,
            ended: Instant::now(),
            expired,
        });
        Err(Error::Rejected)
    }
    fn admit(&self, p: Principal, route: [u8; 32]) -> Result<(), Error> {
        self.device.admit(p, route)
    }
}

/// F13: a replacement lookup gets only what the old challenge has left. The old challenge is at least
/// 1.5 s old then, so a fresh 4 s budget is too long. If the lookup is refused after the old cutoff, the
/// connection ends without a reply. Fails without the disconnect in `check_pending`, without
/// `pending_cap` on the lookup deadline, or with a fresh budget in its place.
#[test]
fn f13_a_replacement_refused_after_the_old_cutoff_ends_the_connection() {
    // A served challenge has one more millisecond than its window, because the wire expiry is inclusive.
    let window = Duration::from_millis(4_001);
    for late in [false, true] {
        let hold_until = Arc::new(Mutex::new(None));
        let seen = Arc::new(Mutex::new(None));
        let devices = RefusedReplacement {
            device: Device::new(),
            lookups: AtomicUsize::new(0),
            hold_until: Arc::clone(&hold_until),
            seen: Arc::clone(&seen),
        };
        let mut s = Watched::serve(challenge_window(4_000), devices);
        let old = s.challenge();
        let p = proof(&old.answer[96..], &Device::new(), &s.tls.conn);
        // The old cutoff lies between these two.
        let cutoff = [old.earliest + window, old.latest + window];
        let again = challenge_request([1; 32]);
        sleep_until(old.latest + Duration::from_millis(1_500));
        if late {
            *hold_until.lock().unwrap() = Some(cutoff[1]);
            framing::write_message(&mut s.tls, "POST /srbe HTTP/1.1", &again).unwrap();
            // Only the edge's own close_notify is a clean end of stream here.
            let mut rest = Vec::new();
            let end = s.tls.read_to_end(&mut rest);
            assert!(
                rest.is_empty(),
                "{} reply bytes after the cutoff",
                rest.len()
            );
            assert!(end.is_ok(), "clean close expected, got {end:?}");
            assert_cut(s.server, cutoff, "late refusal");
        } else {
            // Control: refused in time, the reply arrives and the old proof still works.
            let answer = exchange(&mut s.tls, &again);
            assert_eq!(answer[88..92], [0x92, 0x04, 0, 0]);
            assert_eq!(s.login(&p)[88..90], OK);
            s.finish();
        }
        let seen = seen
            .lock()
            .unwrap()
            .take()
            .expect("the replacement's lookup");
        // The lookup's deadline lies between these two, wherever the server was paused.
        let deadline = [seen.started + seen.left, seen.sampled + seen.left];
        assert!(
            seen.sampled - seen.started <= ROUNDING,
            "the host was too slow to place the lookup deadline"
        );
        assert!(
            deadline[1] <= cutoff[1] + ROUNDING,
            "the lookup had {:?}, {:?} past the old cutoff",
            seen.left,
            deadline[1] - cutoff[1]
        );
        assert!(
            deadline[0] + ROUNDING >= cutoff[0],
            "the lookup ended {:?} before the old cutoff",
            cutoff[0] - deadline[0]
        );
        // The late lookup crossed the old cutoff, and the control did not.
        assert_eq!(seen.expired, late);
        assert_eq!(seen.ended >= cutoff[1], late);
    }
}
