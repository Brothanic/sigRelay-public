#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic host integration"
)]
use super::*;
use crate::host::network::{self, Deferred};
use sigrelay_bridge::host::{Command, Host};
use sigrelay_session_public::{Pair, Record};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, Command as Process, Stdio},
};
fn peer_setup() -> Setup {
    let mut s = setup();
    s.association.side = Side::P1;
    std::mem::swap(&mut s.outgoing, &mut s.incoming);
    s.route = [12; 32];
    s.queue = [13; 32];
    s
}
#[test]
fn public_codec_rejects_mutations_and_pair_checks_record_fields() {
    let a = generate(setup()).unwrap();
    let b = generate(peer_setup()).unwrap();
    let p = network::public(&a).unwrap();
    let q = network::public(&b).unwrap();
    let bytes = p.encode().unwrap();
    assert!(Record::decode(&bytes).is_ok());
    for n in 0..bytes.len() {
        assert!(Record::decode(&bytes[..n]).is_err());
    }
    let mut changed = bytes.clone();
    changed.push(0);
    assert!(Record::decode(&changed).is_err());
    assert!(Record::decode(&vec![0; 16385]).is_err());
    // Version, tuple, environment, account, device, capabilities and generation.
    for i in [9, 10, 18, 50, 82, 114, 115, 116, 124] {
        let mut changed = bytes.clone();
        changed[i] ^= 0xff;
        // Nonzero arbitrary account ids are fixture trust input, not ownership proof.
        if i != 50 {
            assert!(Record::decode(&changed).is_err());
        }
    }
    for i in [2300, 6500, 11000] {
        let mut changed = bytes.clone();
        changed[i] ^= 1;
        assert!(Record::decode(&changed).is_err());
    }
    let pair = Pair::new(p, q).unwrap();
    let p = &pair.records()[0];
    assert!(pair.current(p.device).is_ok());
    assert!(pair.current([99; 32]).is_err());
    assert!(pair.admit(p.principal(), p.route).is_ok());
    let mut wrong = p.principal();
    wrong.generation = 3;
    assert!(pair.admit(wrong, p.route).is_err());
    wrong = p.principal();
    wrong.account = [99; 32];
    assert!(pair.admit(wrong, p.route).is_err());
    assert!(pair.admit(p.principal(), pair.records()[1].route).is_err());
    assert!(Pair::new(
        Record::decode(&bytes).unwrap(),
        Record::decode(&bytes).unwrap()
    )
    .is_err());
    assert!(network::check_peer(&a, &pair.records()[1]).is_ok());
    let mut p = network::public(&a).unwrap();
    p.enabled = false;
    assert!(p.encode().is_err());
    let mut p = network::public(&a).unwrap();
    p.messaging = false;
    assert!(p.encode().is_err());
    let mut p = network::public(&a).unwrap();
    p.incoming.direction = 0x8300;
    assert!(network::check_peer(&b, &p).is_err());
}
struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        self.0.stdin.take();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while self.0.try_wait().ok().flatten().is_none() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}
fn blob(w: &mut impl Write, b: &[u8]) {
    w.write_all(&(b.len() as u32).to_be_bytes()).unwrap();
    w.write_all(b).unwrap();
}
fn opcode(peer: &mut ChildGuard, op: u8) -> [u8; 3] {
    let input = peer.0.stdin.as_mut().unwrap();
    input.write_all(&[op]).unwrap();
    input.flush().unwrap();
    let mut reply = [0; 3];
    peer.0
        .stdout
        .as_mut()
        .unwrap()
        .read_exact(&mut reply)
        .unwrap();
    assert!(reply[0] == 1, "peer command completed");
    reply
}
#[derive(Clone, Copy)]
enum SubmitFixture {
    CaptureOnly,
    LoseReply,
    Forward,
}
struct RecordedSubmit {
    port: Deferred,
    mode: SubmitFixture,
    emitted: Arc<Mutex<Vec<Vec<u8>>>>,
}
impl network::sealed::Sealed for RecordedSubmit {}
impl network::SessionPort for RecordedSubmit {
    fn session_config(&self) -> [u8; 32] {
        network::SessionPort::session_config(&self.port)
    }
}
impl crate::host::Port for RecordedSubmit {
    fn connect_for_login(&mut self) -> Result<(), E> {
        crate::host::Port::connect_for_login(&mut self.port)
    }
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        crate::host::Port::exporter(&self.port)
    }
}
impl sigrelay_relay_interface::RelayPort for RecordedSubmit {
    fn exchange(
        &mut self,
        r: sigrelay_relay_interface::Request<'_>,
    ) -> Result<sigrelay_relay_interface::Response, sigrelay_relay_interface::Error> {
        let submit = r.operation == sigrelay_relay_interface::Operation::Submit;
        if submit {
            self.emitted
                .lock()
                .unwrap()
                .push(r.entries()?.get(1).unwrap().as_bytes().to_vec());
        }
        if submit && matches!(self.mode, SubmitFixture::CaptureOnly) {
            return Err(sigrelay_relay_interface::Error::Backpressure);
        }
        let response = self.port.exchange(r)?;
        if submit && matches!(self.mode, SubmitFixture::LoseReply) {
            self.port.disconnect();
            return Err(sigrelay_relay_interface::Error::Disconnected);
        }
        Ok(response)
    }
    fn subscribe(
        &mut self,
        r: sigrelay_relay_interface::Request<'_>,
    ) -> Result<sigrelay_relay_interface::StreamId, sigrelay_relay_interface::Error> {
        self.port.subscribe(r)
    }
    fn next_page(
        &mut self,
        s: sigrelay_relay_interface::StreamId,
    ) -> Result<Option<sigrelay_relay_interface::Response>, sigrelay_relay_interface::Error> {
        self.port.next_page(s)
    }
    fn cancel(&mut self, s: sigrelay_relay_interface::StreamId) {
        self.port.cancel(s);
    }
    fn disconnect(&mut self) {
        self.port.disconnect();
    }
    fn reconnect(&mut self) -> Result<(), sigrelay_relay_interface::Error> {
        self.port.reconnect()
    }
}
/// One edge process with its two public records, a new phone account and its separately built peer, set up but not
/// yet serving. The account's DeviceRef and account id are fresh random values (`generate`), and the edge boot
/// initializes a fresh PostgreSQL namespace, so each test that serves owns an independent pair and its own
/// memory-only login window.
struct Fixture {
    edge: ChildGuard,
    edge_out: BufReader<std::process::ChildStdout>,
    peer: ChildGuard,
    address: std::net::SocketAddr,
    ca: Vec<u8>,
    tls: PathBuf,
    association: Association,
    public_peer: Record,
    frozen: Pair,
}
fn launch(root: &Path, keys: &Keys) -> (Fixture, NetworkAccount<Keys>) {
    let mut s = setup();
    s.certificate_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    let mut edge = ChildGuard(
        Process::new(std::env::var_os("SR_SESSION_EDGE").unwrap())
            .arg(std::env::var_os("SR_SESSION_SOCKET").unwrap())
            .arg(std::env::var_os("SR_SESSION_PGPORT").unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut edge_out = BufReader::new(edge.0.stdout.take().unwrap());
    let mut line = String::new();
    edge_out.read_line(&mut line).unwrap();
    let port: u16 = line
        .strip_prefix("BOUND_READY ")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let address = (std::net::Ipv4Addr::LOCALHOST, port).into();
    let tls = PathBuf::from(std::env::var_os("SR_SESSION_TLS").unwrap());
    let ca = fs::read(tls.join("ca.der")).unwrap();
    s.association.config = network::config_digest(address, &ca).unwrap();
    let association = s.association;
    let account = NetworkAccount::create(root, keys.clone(), s).unwrap();
    let phone = network::public(&account.load_bundle().unwrap().authority).unwrap();
    let mut peer = ChildGuard(
        Process::new(std::env::var_os("SR_SESSION_PEER").unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let pipe = peer.0.stdin.as_mut().unwrap();
    pipe.write_all(&port.to_be_bytes()).unwrap();
    blob(pipe, &ca);
    let a = account.load_bundle().unwrap().authority;
    blob(pipe, &network::descriptor(&a.incoming).encode().unwrap());
    blob(pipe, &network::descriptor(&a.outgoing).encode().unwrap());
    pipe.flush().unwrap();
    let public_peer = Record::read(peer.0.stdout.as_mut().unwrap()).unwrap();
    phone.write(peer.0.stdin.as_mut().unwrap()).unwrap();
    peer.0.stdin.as_mut().unwrap().flush().unwrap();
    network::check_peer(&a, &public_peer).unwrap();
    account.initialize_public_peer(0, &public_peer).unwrap();
    let frozen = Pair::new(
        Record::decode(&phone.encode().unwrap()).unwrap(),
        Record::decode(&public_peer.encode().unwrap()).unwrap(),
    )
    .unwrap();
    let fixture = Fixture {
        edge,
        edge_out,
        peer,
        address,
        ca,
        tls,
        association,
        public_peer,
        frozen,
    };
    (fixture, account)
}
impl Fixture {
    /// TLS chain leaf and key, exactly the two frozen public records, then SERVE.
    fn serve(&mut self) {
        let cert = fs::read(self.tls.join("leaf.der")).unwrap();
        let key = Zeroizing::new(fs::read(self.tls.join("leaf-key.der")).unwrap());
        let input = self.edge.0.stdin.as_mut().unwrap();
        blob(input, &cert);
        blob(input, &key);
        for p in self.frozen.records() {
            p.write(input).unwrap();
        }
        input.write_all(b"SERVE\n").unwrap();
        input.flush().unwrap();
        let mut line = String::new();
        self.edge_out.read_line(&mut line).unwrap();
        assert!(line == "SERVING_READY\n");
    }
    /// The peer exits cleanly, then the edge stops on request.
    fn stop(mut self) {
        self.peer.0.stdin.as_mut().unwrap().write_all(&[0]).unwrap();
        self.peer.0.stdin.take();
        assert!(self.peer.0.wait().unwrap().success());
        self.edge
            .0
            .stdin
            .as_mut()
            .unwrap()
            .write_all(b"STOP\n")
            .unwrap();
        self.edge.0.stdin.take();
        let mut line = String::new();
        self.edge_out.read_line(&mut line).unwrap();
        assert!(line == "STOPPED\n");
        assert!(self.edge.0.wait().unwrap().success());
    }
}
#[test]
#[ignore = "requires owned PostgreSQL cluster and separate built edge/peer; run by session integration gate"]
fn two_process_tls_postgres_restart_and_bidirectional_delivery() {
    let root = Directory::new();
    let keys = Keys::default();
    let (mut f, account) = launch(&root.0, &keys);
    let (address, ca, association) = (f.address, f.ca.clone(), f.association);
    // Open/history/status are available while the reserved edge is not serving.
    let mut host = account.host(address, ca.clone().into()).unwrap();
    assert!(host.execute(Command::Status).unwrap()[60] & 1 == 0);
    assert!(host.execute(Command::Send("blocked before login")).is_err());
    assert!(host.execute(Command::History(0)).is_ok());
    f.serve();
    let wrong_ca = fs::read(f.tls.join("wrong.der")).unwrap();
    assert!(account.host(address, wrong_ca.clone().into()).is_err());
    let foreign_address = (
        std::net::Ipv4Addr::LOCALHOST,
        if address.port() == 65535 {
            1
        } else {
            address.port() + 1
        },
    )
        .into();
    assert!(account.host(foreign_address, ca.clone().into()).is_err());
    // Use an explicitly different fixture config to test TLS independently
    // after the bound factory has already rejected mismatched trust.
    let mut wrong_authority = account.load_bundle().unwrap().authority;
    wrong_authority.config = network::config_digest(address, &wrong_ca).unwrap();
    let (sender, receiver) = account.views();
    let mut wrong = network::open(
        &wrong_authority,
        sender,
        receiver,
        Deferred::new(address, wrong_ca.into()).unwrap(),
    )
    .unwrap();
    assert!(
        wrong.execute(Command::Login).is_err(),
        "wrong CA fails closed"
    );
    assert!(wrong.execute(Command::Status).unwrap()[60] & 1 == 0);
    assert!(wrong.execute(Command::Send("no fallback")).is_err());
    drop(wrong);
    host.execute(Command::Login).unwrap();
    host.execute(Command::Reconnect).unwrap();
    assert!(host.execute(Command::Status).unwrap()[60] & 1 == 0);
    assert!(host
        .execute(Command::Send("reconnect needs login"))
        .is_err());
    host.execute(Command::Login).unwrap();
    opcode(&mut f.peer, 1);
    // A valid interactive session can exceed the old cumulative connection and opcode budgets. Each probe is a
    // fresh TLS connection without Login: one device gets at most 6 login challenges per 60 s (V2-META-012).
    for _ in 0..66 {
        let mut probe = account.host(address, ca.clone().into()).unwrap();
        probe.execute(Command::Reconnect).unwrap();
        probe.close();
    }
    for _ in 0..4100 {
        assert!(opcode(&mut f.peer, 3)[1] == 0);
    }
    // Reopen the same protected files with a fresh host. The sender-exit rounds run on their own pair
    // (`pending_restart`), so this phone presents 5 login challenges in all and the peer 1.
    drop((host, account));
    let account = NetworkAccount::open(&root.0, keys.clone(), association).unwrap();
    let mut host = account.host(address, ca.clone().into()).unwrap();
    host.execute(Command::Login).unwrap();
    assert!(opcode(&mut f.peer, 2)[2] == 1);
    let reply = host.execute(Command::Fetch).unwrap();
    assert!(reply[2] == 3 && reply[4] == 6);
    assert!(sigrelay_crypto::messaging::payload_equal(
        &reply[64..],
        b"synthetic peer message"
    ));
    assert!(host.execute(Command::Fetch).unwrap()[2] == 5);
    // Queue and route ownership are checked independently of successful Login.
    let mut foreign = account.load_bundle().unwrap().authority;
    foreign.queue = f.public_peer.queue;
    foreign.route = f.public_peer.route;
    let (sender, receiver) = account.views();
    let mut unauthorized = network::open(
        &foreign,
        sender,
        receiver,
        Deferred::new(address, ca.clone().into()).unwrap(),
    )
    .unwrap();
    unauthorized.execute(Command::Login).unwrap();
    assert!(unauthorized.execute(Command::Fetch).is_err());
    assert!(
        unauthorized
            .execute(Command::Send("foreign route"))
            .unwrap()[4]
            == 5
    );
    unauthorized.close();
    drop(unauthorized);
    host.close();
    drop(host);
    drop(account);
    // Persisted authority, incoming history/cursor and outgoing view survive Open.
    let account = NetworkAccount::open(&root.0, keys.clone(), association).unwrap();
    let bundle = account.load_bundle().unwrap();
    assert!(bundle.incoming.history.len() == 1);
    assert!(bundle.incoming.cursor.seq == 1);
    let (sender, receiver) = account.views();
    let mut host = network::open(
        &bundle.authority,
        sender,
        receiver,
        Deferred::new(address, ca.into()).unwrap(),
    )
    .unwrap();
    assert!(host.execute(Command::Status).unwrap()[60] & 1 == 0);
    assert!(host.execute(Command::Fetch).is_err());
    host.execute(Command::Login).unwrap();
    assert!(host.execute(Command::Fetch).unwrap()[2] == 5);
    assert!(opcode(&mut f.peer, 2)[2] == 1);
    assert!(host.execute(Command::Fetch).unwrap()[2] == 3);
    assert!(host.execute(Command::Send("phone after reopen")).unwrap()[4] == 2);
    assert!(opcode(&mut f.peer, 3)[1] == 1);
    assert!(account.load_bundle().unwrap().incoming.history.len() == 2);
    workload::exercise(&mut f.peer, &mut host);
    f.stop();
    assert!(
        host.execute(Command::Reconnect).is_err(),
        "relay loss is an error"
    );
    assert!(host.execute(Command::Status).unwrap()[60] & 1 == 0);
    assert!(host.execute(Command::History(0)).unwrap()[2] == 3);
    host.close();
    drop(host);
    drop(account);
    assert!(
        std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_millis(100))
            .is_err()
    );
}

mod failures;
mod pending_restart;
mod rejections;

mod workload;
