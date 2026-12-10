use super::*;
use std::net::{Ipv4Addr, Shutdown, TcpListener};
use std::time::Duration;
fn edge() -> (ChildGuard, BufReader<std::process::ChildStdout>, u16) {
    let mut child = ChildGuard(
        Process::new(std::env::var_os("SR_SESSION_EDGE").unwrap())
            .arg(std::env::var_os("SR_SESSION_SOCKET").unwrap())
            .arg(std::env::var_os("SR_SESSION_PGPORT").unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut output = BufReader::new(child.0.stdout.take().unwrap());
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    let port = line
        .strip_prefix("BOUND_READY ")
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    (child, output, port)
}
fn tls_setup(input: &mut impl Write) {
    let root = PathBuf::from(std::env::var_os("SR_SESSION_TLS").unwrap());
    blob(input, &fs::read(root.join("leaf.der")).unwrap());
    let key = Zeroizing::new(fs::read(root.join("leaf-key.der")).unwrap());
    blob(input, &key);
}
fn refused(port: u16) {
    assert!(std::net::TcpStream::connect_timeout(
        &(Ipv4Addr::LOCALHOST, port).into(),
        Duration::from_millis(100)
    )
    .is_err());
}
#[test]
#[ignore = "requires separately built edge and TLS fixture; session integration gate"]
fn bad_setup_never_serves() {
    let p = network::public(&generate(setup()).unwrap())
        .unwrap()
        .encode()
        .unwrap();
    let q = network::public(&generate(peer_setup()).unwrap())
        .unwrap()
        .encode()
        .unwrap();
    for case in 0..5 {
        let (mut child, mut output, port) = edge();
        let input = child.0.stdin.as_mut().unwrap();
        tls_setup(input);
        match case {
            0 => {
                blob(input, b"bad record");
            }
            1 => {
                blob(input, &p);
                blob(input, &q);
                blob(input, &q);
            }
            2 => {
                blob(input, &p);
                blob(input, &q);
                input.write_all(b"WRONG\n").unwrap();
            }
            3 => {
                blob(input, &q);
                blob(input, &p);
                input.write_all(b"SERVE\n").unwrap();
            }
            _ => {
                blob(input, &p);
                blob(input, &p);
                input.write_all(b"SERVE\n").unwrap();
            }
        }
        child.0.stdin.take();
        let mut remaining = String::new();
        output.read_to_string(&mut remaining).unwrap();
        assert!(!remaining.contains("SERVING_READY"));
        assert!(!child.0.wait().unwrap().success());
        refused(port);
    }
}
#[test]
#[ignore = "requires fresh owned PostgreSQL namespace; session integration gate"]
fn live_connection_cap_reports_without_stop() {
    let (mut child, mut output, port) = edge();
    let input = child.0.stdin.as_mut().unwrap();
    tls_setup(input);
    network::public(&generate(setup()).unwrap())
        .unwrap()
        .write(input)
        .unwrap();
    network::public(&generate(peer_setup()).unwrap())
        .unwrap()
        .write(input)
        .unwrap();
    input.write_all(b"SERVE\n").unwrap();
    input.flush().unwrap();
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    assert!(line == "SERVING_READY\n");
    let sockets: Vec<_> = (0..5)
        .map(|_| std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap())
        .collect();
    // Keep stdin open: fatal server termination must interrupt the control wait.
    let started = std::time::Instant::now();
    line.clear();
    assert!(output.read_line(&mut line).unwrap() == 0);
    assert!(!child.0.wait().unwrap().success());
    assert!(started.elapsed() < Duration::from_secs(10));
    drop(sockets);
    refused(port);
}
#[test]
#[ignore = "requires generated TLS fixture; session integration gate"]
fn real_dropped_socket_reconnects_at_next_login() {
    use crate::host::Port;
    use sigrelay_relay_interface::{container, object, Operation, RelayPort, Request, MESSAGES};
    use sigrelay_wire::{codec::Kind, SelectedWireProfile as P};
    let root = PathBuf::from(std::env::var_os("SR_SESSION_TLS").unwrap());
    let tls = sigrelay_relay_edge_for_test(&root);
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let (closed_tx, closed_rx) = std::sync::mpsc::sync_channel(1);
    let (done_tx, done_rx) = std::sync::mpsc::sync_channel(1);
    let server = std::thread::spawn(move || {
        for attempt in 0..2 {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            socket
                .set_write_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut connection = rustls::ServerConnection::new(tls.clone()).unwrap();
            while connection.is_handshaking() {
                connection.complete_io(&mut socket).unwrap();
            }
            if attempt == 0 {
                socket.shutdown(Shutdown::Both).unwrap();
                closed_tx.send(()).unwrap();
            } else {
                done_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            }
        }
    });
    let ca = fs::read(root.join("ca.der")).unwrap();
    let mut port = Deferred::new(address, ca.into()).unwrap();
    port.connect_for_login().unwrap();
    closed_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let mut body = P::TUPLE.to_vec();
    body.extend(0x9607u16.to_be_bytes());
    body.extend([1; 32]);
    let device = object(Kind::Ref, &body).unwrap();
    let bytes = container(
        Kind::RelayRequest,
        [1; 32],
        Operation::LoginChallenge as u16,
        &[&device],
    )
    .unwrap();
    assert!(port
        .exchange(Request::decode(MESSAGES, &bytes).unwrap())
        .is_err());
    assert!(port.exporter().is_err());
    // No explicit Reconnect: the Login hook must make a new, valid TLS connection.
    port.connect_for_login().unwrap();
    assert!(port.exporter().is_ok());
    done_tx.send(()).unwrap();
    port.disconnect();
    server.join().unwrap();
    assert!(std::net::TcpStream::connect_timeout(&address, Duration::from_millis(100)).is_err());
}
fn sigrelay_relay_edge_for_test(root: &std::path::Path) -> Arc<rustls::ServerConfig> {
    let cert = rustls::pki_types::CertificateDer::from(fs::read(root.join("leaf.der")).unwrap());
    let key_bytes = Zeroizing::new(fs::read(root.join("leaf-key.der")).unwrap());
    let key = rustls::pki_types::PrivatePkcs8KeyDer::from(key_bytes.as_slice());
    let signing = rustls::crypto::ring::sign::any_supported_type(&key.into()).unwrap();
    let certified = rustls::sign::CertifiedKey::new(vec![cert], signing);
    certified.keys_match().unwrap();
    Arc::new(
        rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(rustls::sign::SingleCertAndKey::from(certified))),
    )
}
#[test]
#[ignore = "requires generated TLS fixture; session integration gate"]
fn bound_factory_opens_against_closed_port_and_rejects_trust_changes() {
    let root = Directory::new();
    let tls = PathBuf::from(std::env::var_os("SR_SESSION_TLS").unwrap());
    let ca = fs::read(tls.join("ca.der")).unwrap();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let mut s = setup();
    s.association.config = network::config_digest(address, &ca).unwrap();
    let account = NetworkAccount::create(&root.0, Keys::default(), s).unwrap();
    let peer = network::public(&generate(peer_setup()).unwrap()).unwrap();
    account.initialize_public_peer(0, &peer).unwrap();
    let (sender, receiver) = account.views();
    let a = account.load_bundle().unwrap().authority;
    let wrong = fs::read(tls.join("wrong.der")).unwrap();
    assert!(network::open(
        &a,
        sender,
        receiver,
        Deferred::new(address, wrong.into()).unwrap()
    )
    .is_err());
    let mut host = account.host(address, ca.clone().into()).unwrap();
    assert!(host.execute(Command::Status).unwrap()[60] & 1 == 0);
    assert!(host.execute(Command::Login).is_err());
    assert!(account
        .host(address, fs::read(tls.join("wrong.der")).unwrap().into())
        .is_err());
    assert!(network::config_digest((Ipv4Addr::UNSPECIFIED, 1).into(), &ca).is_err());
    assert!(network::config_digest((Ipv4Addr::LOCALHOST, 0).into(), &ca).is_err());
    host.close();
    refused(address.port());
}

#[test]
#[ignore = "requires separately built peer and TLS fixture; session integration gate"]
fn peer_command_failure_reports_zero_then_exits() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let tls = PathBuf::from(std::env::var_os("SR_SESSION_TLS").unwrap());
    let a = generate(setup()).unwrap();
    let mut peer = ChildGuard(
        Process::new(std::env::var_os("SR_SESSION_PEER").unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let input = peer.0.stdin.as_mut().unwrap();
    input.write_all(&port.to_be_bytes()).unwrap();
    blob(input, &fs::read(tls.join("ca.der")).unwrap());
    blob(input, &network::descriptor(&a.incoming).encode().unwrap());
    blob(input, &network::descriptor(&a.outgoing).encode().unwrap());
    input.flush().unwrap();
    assert!(Record::read(peer.0.stdout.as_mut().unwrap()).is_ok());
    let input = peer.0.stdin.as_mut().unwrap();
    network::public(&a).unwrap().write(input).unwrap();
    input.write_all(&[3]).unwrap(); // Fetch before Login fails, without a socket.
    input.flush().unwrap();
    let mut reply = [9; 3];
    peer.0
        .stdout
        .as_mut()
        .unwrap()
        .read_exact(&mut reply)
        .unwrap();
    assert!(reply == [0, 0, 0]);
    let mut trailing = Vec::new();
    peer.0
        .stdout
        .as_mut()
        .unwrap()
        .read_to_end(&mut trailing)
        .unwrap();
    assert!(trailing.is_empty());
    assert!(!peer.0.wait().unwrap().success());
    refused(port);
}
