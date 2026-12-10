#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
use super::*;
use rustls::{
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName},
    ClientConfig, ClientConnection, RootCertStore,
};
use sigrelay_crypto::{
    login::client::{open_challenge, LoginSigner},
    XWingSecret,
};
use sigrelay_relay_interface::{
    object,
    storage::{Input, Storage},
    Response, MESSAGES,
};
use sigrelay_wire::SelectedWireProfile as P;
use std::{
    process::{Command, Stdio},
    sync::{Arc, OnceLock},
};

impl Connection {
    fn exchange(
        &mut self,
        request: Request<'_>,
        clock: u64,
        devices: &impl Devices,
        storage: &mut impl Storage,
    ) -> Result<Response, Error> {
        let mut grant = None;
        let bytes = self.respond(&request, &|| Ok(clock), devices, storage, &mut grant)?;
        let response = Response::decode(&request, bytes)?;
        response.check_page_authority(&request, |first| {
            self.check_page_authority(&request, first, grant, devices, storage)
        })
    }
}

struct Device {
    key: XWingSecret,
    signer: LoginSigner,
}
impl Device {
    fn new() -> Self {
        Self {
            key: XWingSecret::from_seed(Zeroizing::new([7; 32])),
            signer: LoginSigner::from_seed(Zeroizing::new([8; 64])).unwrap(),
        }
    }
}
impl Devices for Device {
    fn current(&self, device: [u8; 32]) -> Result<(Principal, SharePin, AuthPin), Error> {
        if device != [1; 32] {
            return Err(Error::Rejected);
        }
        // U3c makes SharePin construction private. Bind this synthetic generation-2
        // fixture through a real A.12 certificate; no generation-1 authority claim.
        use sigrelay_crypto::login::rotation;
        let previous = AuthPin::proto_fixture_generation_one(
            device,
            [6; 32],
            self.signer.public_key(),
            boundary(),
        )
        .unwrap();
        let mut core = P::TUPLE.to_vec();
        core.extend(device);
        core.extend(1u64.to_be_bytes());
        core.extend(2u64.to_be_bytes());
        core.extend(2u64.to_be_bytes());
        core.extend([3; 32]);
        core.extend(self.key.public_key().unwrap());
        core.extend([5; 32]);
        core.extend(self.signer.public_key());
        core.extend(0u64.to_be_bytes());
        core.extend(1u16.to_be_bytes());
        let cert = rotation::signing::certificate(
            &core,
            &self.signer,
            &self.signer,
            &previous,
            boundary(),
        )
        .unwrap();
        let (share, auth) = rotation::verify(&cert, &previous, 1, boundary()).unwrap();
        Ok((
            Principal {
                account: [2; 32],
                device,
                generation: 2,
                enrollment: [0; 16],
            },
            share,
            auth,
        ))
    }
    fn login_current(
        &self,
        device: [u8; 32],
        deadline: LoginDeadline,
    ) -> Result<DeviceKeys, Error> {
        deadline.check()?;
        self.current(device)
    }
    /// Unit-test hook that accepts the fixture device on the reference route.
    fn admit(&self, p: Principal, route: [u8; 32]) -> Result<(), Error> {
        if p.device != [1; 32] || route != sigrelay_relay_conformance::reference::ROUTE {
            return Err(Error::Rejected);
        }
        Ok(())
    }
}
struct Store(usize);
impl Storage for Store {
    fn execute(&mut self, _: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
        self.0 += 1;
        Ok(Vec::new())
    }
}
fn configs() -> (
    Arc<rustls::ServerConfig>,
    Arc<ClientConfig>,
    CertificateDer<'static>,
) {
    static CONFIG: OnceLock<(
        Arc<rustls::ServerConfig>,
        Arc<ClientConfig>,
        CertificateDer<'static>,
    )> = OnceLock::new();
    CONFIG
        .get_or_init(|| make_configs(&[&rustls::version::TLS13]))
        .clone()
}
fn make_configs(
    versions: &[&'static rustls::SupportedProtocolVersion],
) -> (
    Arc<rustls::ServerConfig>,
    Arc<ClientConfig>,
    CertificateDer<'static>,
) {
    static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    // Generated synthetic TLS identity only. Never reads host credentials.
    let dir = std::env::temp_dir().join(format!(
        "sigrelay-u4-tls-{}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).unwrap();
    let status = Command::new("openssl")
        .current_dir(&dir)
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            "key.pem",
            "-out",
            "cert.pem",
            "-days",
            "1",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=DNS:localhost",
            "-addext",
            "basicConstraints=critical,CA:FALSE",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
    assert!(Command::new("openssl")
        .current_dir(&dir)
        .args(["x509", "-in", "cert.pem", "-outform", "DER", "-out", "cert.der"])
        .status()
        .unwrap()
        .success());
    assert!(Command::new("openssl")
        .current_dir(&dir)
        .args([
            "pkcs8", "-topk8", "-nocrypt", "-in", "key.pem", "-outform", "DER", "-out", "key.der"
        ])
        .status()
        .unwrap()
        .success());
    let cert = CertificateDer::from(std::fs::read(dir.join("cert.der")).unwrap());
    let key = Zeroizing::new(std::fs::read(dir.join("key.der")).unwrap());
    let server = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_protocol_versions(versions)
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(
        vec![cert.clone()],
        PrivatePkcs8KeyDer::from(key.to_vec()).into(),
    )
    .unwrap();
    let server = if versions.len() == 1 && versions[0] == &rustls::version::TLS13 {
        tls::server(
            vec![cert.clone()],
            PrivatePkcs8KeyDer::from(key.to_vec()).into(),
        )
        .unwrap()
    } else {
        Arc::new(server)
    };
    let mut roots = RootCertStore::empty();
    roots.add(cert.clone()).unwrap();
    let client =
        ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_protocol_versions(versions)
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
    std::fs::remove_dir_all(dir).unwrap();
    (server, Arc::new(client), cert)
}
fn pair() -> (Connection, ClientConnection) {
    pair_with(sigrelay_relay_conformance::limits::unmetered())
}
/// A connection served under `limits`, the ledger its fixture process shares across accepts.
fn pair_with(limits: Arc<Ledger>) -> (Connection, ClientConnection) {
    let (server, client, _) = configs();
    let mut server = Connection::new(ServerConnection::new(server).unwrap(), limits);
    let mut client =
        ClientConnection::new(client, ServerName::try_from("localhost").unwrap()).unwrap();
    for _ in 0..10 {
        let mut buf = Vec::new();
        client.write_tls(&mut buf).unwrap();
        server.tls.read_tls(&mut std::io::Cursor::new(buf)).unwrap();
        server.tls.process_new_packets().unwrap();
        let mut buf = Vec::new();
        server.tls.write_tls(&mut buf).unwrap();
        client.read_tls(&mut std::io::Cursor::new(buf)).unwrap();
        client.process_new_packets().unwrap();
        if !server.tls.is_handshaking() && !client.is_handshaking() {
            return (server, client);
        }
    }
    panic!("handshake did not finish")
}
fn request(op: Operation, entry: &[u8]) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(container(Kind::RelayRequest, [9; 32], op as u16, &[entry]).unwrap())
}
fn challenge_request(device: [u8; 32]) -> Zeroizing<Vec<u8>> {
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend(device);
    request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap())
}
fn challenge(server: &mut Connection, d: &Device, store: &mut Store) -> Vec<u8> {
    let r = challenge_request([1; 32]);
    let response = server
        .exchange(Request::decode(MESSAGES, &r).unwrap(), 100, d, store)
        .unwrap();
    response.as_bytes()[96..].to_vec()
}
fn proof(challenge: &[u8], d: &Device, client: &ClientConnection) -> Zeroizing<Vec<u8>> {
    let (_, share, auth) = d.current([1; 32]).unwrap();
    let exporter = client
        .export_keying_material(
            Zeroizing::new([0; 32]),
            b"EXPORTER-Channel-Binding",
            Some(&[]),
        )
        .unwrap();
    open_challenge(challenge, &share, &d.key, 101, boundary())
        .unwrap()
        .proof(&d.signer, &auth, &exporter, 101, boundary())
        .unwrap()
}
fn login(s: &mut Connection, d: &Device, store: &mut Store, p: &[u8], clock: u64) -> bool {
    let r = request(Operation::Login, p);
    let response = s
        .exchange(Request::decode(MESSAGES, &r).unwrap(), clock, d, store)
        .unwrap();
    response.as_bytes().get(88..90) == Some(&0x9200u16.to_be_bytes())
}
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn actual_tls_exporter_single_use_expiry_wrong_connection_and_memory_lifetime() {
    let d = Device::new();
    let mut store = Store(0);
    let (mut s, c) = pair();
    let export = c
        .export_keying_material(
            Zeroizing::new([0; 32]),
            b"EXPORTER-Channel-Binding",
            Some(&[]),
        )
        .unwrap();
    assert!({
        use subtle::ConstantTimeEq;
        bool::from(export.as_ref().ct_eq(s.exporter().unwrap().as_ref()))
    });
    let p = proof(&challenge(&mut s, &d, &mut store), &d, &c);
    assert!(login(&mut s, &d, &mut store, &p, 102));
    assert!(s.session.is_some());
    assert!(!login(&mut s, &d, &mut store, &p, 103));
    s.disconnect();
    assert!(s.session.is_none() && s.pending.is_none());
    drop(s);
    let (mut other, other_client) = pair();
    assert!(!login(&mut other, &d, &mut store, &p, 104));
    let own = proof(&challenge(&mut other, &d, &mut store), &d, &other_client);
    assert!(!login(&mut other, &d, &mut store, &p, 104));
    assert!(!login(&mut other, &d, &mut store, &own, 105)); // wrong proof consumes challenge
    let own = proof(&challenge(&mut other, &d, &mut store), &d, &other_client);
    assert!(!login(&mut other, &d, &mut store, &own, 60_101));
    let (mut third, third_client) = pair();
    let ch = challenge(&mut third, &d, &mut store);
    let wrong = proof(&ch, &d, &other_client);
    assert!(!login(&mut third, &d, &mut store, &wrong, 102));
    let ch = challenge(&mut third, &d, &mut store);
    let correct = proof(&ch, &d, &third_client);
    assert!(login(&mut third, &d, &mut store, &correct, 60_100));
    assert!(store.0 == 0);
}

#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn successful_issuance_supersedes_the_pending_challenge_on_the_same_connection() {
    let device = Device::new();
    let mut store = Store(0);
    let (mut server, client) = pair();
    let old = proof(
        &challenge(&mut server, &device, &mut store),
        &device,
        &client,
    );
    let current = proof(
        &challenge(&mut server, &device, &mut store),
        &device,
        &client,
    );
    assert!(
        !login(&mut server, &device, &mut store, &old, 102),
        "the newer issuance displaced the earlier challenge"
    );
    assert!(server.session.is_none());
    assert!(
        !login(&mut server, &device, &mut store, &current, 103),
        "the stale proof consumed the pending challenge"
    );
    let fresh = proof(
        &challenge(&mut server, &device, &mut store),
        &device,
        &client,
    );
    assert!(login(&mut server, &device, &mut store, &fresh, 104));
}

#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn newest_issuance_authenticates_once_after_supersession() {
    let device = Device::new();
    let mut store = Store(0);
    let (mut server, client) = pair();
    let old = proof(
        &challenge(&mut server, &device, &mut store),
        &device,
        &client,
    );
    let current = proof(
        &challenge(&mut server, &device, &mut store),
        &device,
        &client,
    );
    assert!(login(&mut server, &device, &mut store, &current, 102));
    assert!(!login(&mut server, &device, &mut store, &current, 103));
    assert!(!login(&mut server, &device, &mut store, &old, 104));
}

#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn refused_issuance_preserves_the_pending_challenge() {
    let device = Device::new();
    let mut store = Store(0);
    let (mut server, client) = pair();
    let pending = proof(
        &challenge(&mut server, &device, &mut store),
        &device,
        &client,
    );
    let missing = challenge_request([2; 32]);
    let result = server
        .exchange(
            Request::decode(MESSAGES, &missing).unwrap(),
            101,
            &device,
            &mut store,
        )
        .unwrap();
    assert!(result.as_bytes().get(88..90) == Some(&0x9204u16.to_be_bytes()));
    assert!(login(&mut server, &device, &mut store, &pending, 102));
    assert!(!login(&mut server, &device, &mut store, &pending, 103));
}

// LOGIN-A6 (V2-WIRE-015): the relay serves the 1,352-octet schema-0x8001 challenge;
// the device rebuilds the share key selectors from its own pin, so none is sent.
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn served_challenge_is_the_a6_object_without_share_key_selectors() {
    let d = Device::new();
    let mut store = Store(0);
    let (mut s, c) = pair();
    let ch = challenge(&mut s, &d, &mut store);
    let (_, share, _) = d.current([1; 32]).unwrap();
    assert_eq!(ch.len(), 1352);
    assert!(ch[..16] == *b"SRB1\x00\x01\x81\x12\x81\x12\x80\x01\x00\x00\x05\x38");
    assert!(!ch.windows(32).any(|w| w == share.key_id));
    let p = proof(&ch, &d, &c);
    assert!(login(&mut s, &d, &mut store, &p, 102));
}
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn a_completed_request_retires_an_unused_challenge_only_after_expiry() {
    let d = Device::new();
    let mut store = Store(0);
    let (mut s, _) = pair();
    challenge(&mut s, &d, &mut store);
    let mut reference = P::TUPLE.to_vec();
    reference.extend(0x9601u16.to_be_bytes());
    reference.extend([4; 32]);
    let read = request(
        Operation::HighWater,
        &object(Kind::Ref, &reference).unwrap(),
    );
    for (time, kept) in [(60_100, true), (60_101, false)] {
        let response = s
            .exchange(
                Request::decode(MESSAGES, &read).unwrap(),
                time,
                &d,
                &mut store,
            )
            .unwrap();
        assert!(response.as_bytes().get(88..90) == Some(&0x9204u16.to_be_bytes()));
        assert_eq!(s.pending.is_some(), kept);
    }
    assert_eq!(store.0, 0);
}
/// RWO-SOL-07: the session guard itself, without timing: a valid proof checked at or after the
/// LOGIN window is refused and installs no session.
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn a_valid_proof_at_the_login_window_installs_no_session() {
    let d = Device::new();
    let mut store = Store(0);
    let (mut s, c) = pair();
    let p = proof(&challenge(&mut s, &d, &mut store), &d, &c);
    s.login_by = Some(LoginStart::now().unwrap().deadline(Duration::ZERO).unwrap());
    assert!(!login(&mut s, &d, &mut store, &p, 102));
    assert!(s.session.is_none());
    assert!(s.pending.is_none(), "the challenge is consumed");
}
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn native_https_login_stream_and_disconnect() {
    use sigrelay_native::transport::Transport;
    use sigrelay_relay_interface::{RelayPort, LIVE_STREAM};
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let (server_config, _, cert) = configs();
    struct Pages;
    impl Storage for Pages {
        fn execute(&mut self, i: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
            match i {
                Input::Fetch(r) => {
                    let mut b = P::TUPLE.to_vec();
                    b.extend(r.queue);
                    b.extend(0u64.to_be_bytes());
                    b.extend(0u16.to_be_bytes());
                    b.extend(1u16.to_be_bytes());
                    Ok(vec![object(Kind::PageHeader, &b)?])
                }
                _ => Ok(Vec::new()),
            }
        }
    }
    struct End;
    impl http::Events for End {
        fn wait(&mut self, _: std::time::Duration) -> Result<http::Wake, Error> {
            Ok(http::Wake::Shutdown)
        }
    }
    let server = std::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        let mut connection = Connection::new(
            ServerConnection::new(server_config).unwrap(),
            sigrelay_relay_conformance::limits::unmetered(),
        );
        let result = connection.serve(socket, || 102, &Device::new(), &mut Pages, &mut End);
        assert!(result.is_ok());
        assert!(connection.session.is_none() && connection.pending.is_none());
    });
    let mut client =
        Transport::new(address, ServerName::try_from("localhost").unwrap(), cert).unwrap();
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend([1; 32]);
    let r = request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap());
    let response = client
        .exchange(Request::decode(MESSAGES, &r).unwrap())
        .unwrap();
    let d = Device::new();
    let (_, share, auth) = d.current([1; 32]).unwrap();
    let proof = open_challenge(&response.as_bytes()[96..], &share, &d.key, 103, boundary())
        .unwrap()
        .proof(
            &d.signer,
            &auth,
            &client.exporter().unwrap(),
            103,
            boundary(),
        )
        .unwrap();
    let r = request(Operation::Login, &proof);
    let response = client
        .exchange(Request::decode(MESSAGES, &r).unwrap())
        .unwrap();
    assert!(response.as_bytes().get(88..90) == Some(&0x9200u16.to_be_bytes()));
    let mut b = P::TUPLE.to_vec();
    b.extend([4; 32]);
    b.extend(0u64.to_be_bytes());
    b.extend(64u16.to_be_bytes());
    b.extend(0u32.to_be_bytes());
    let r = request(Operation::Subscribe, &object(Kind::Fetch, &b).unwrap());
    assert!(Request::decode(LIVE_STREAM, &r).is_err());
    let id = client
        .subscribe(Request::decode(MESSAGES, &r).unwrap())
        .unwrap();
    // The empty page is not pushed (V2-RELAY-039, RELAY-A6B); shutdown then ends the stream.
    // Each idle poll is bounded, and the polling has its own deadline: a stream left open fails here.
    let start = std::time::Instant::now();
    let ended = loop {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(5),
            "shutdown ended the stream"
        );
        match client.next_page(id) {
            Ok(None) => {}
            other => break other,
        }
    };
    assert!(matches!(ended, Err(Error::StreamEnded)));
    client.cancel(id);
    assert!(client.next_page(id).is_err());
    server.join().unwrap();
}

#[cfg(not(feature = "v2-dev-2-proto"))]
#[test]
fn g7_disables_login_challenge_outside_proto() {
    let (mut server, _) = pair();
    let d = Device::new();
    let mut store = Store(0);
    let mut b = P::TUPLE.to_vec();
    b.extend(0x9607u16.to_be_bytes());
    b.extend([1; 32]);
    let r = request(Operation::LoginChallenge, &object(Kind::Ref, &b).unwrap());
    let response = server
        .exchange(Request::decode(MESSAGES, &r).unwrap(), 100, &d, &mut store)
        .unwrap();
    assert!(response.as_bytes().get(88..90) == Some(&0x9204u16.to_be_bytes()));
    assert!(server.pending.is_none() && server.session.is_none() && store.0 == 0);
}
/// D4-opus-01 (V2-RELAY-021/022): a storage refusal becomes one generic container status with no
/// entries, `REJECTED` for a refusal and `TRY_LATER` for an outage; a write whose outcome is unknown
/// (`storage::NO_ANSWER`, written as its variant) gets no answer, which ends the connection.
#[test]
fn storage_refusals_answer_rejected_try_later_or_nothing() {
    use sigrelay_relay_conformance::{reference::ROUTE, suite};
    struct Refusing(Error);
    impl Storage for Refusing {
        fn execute(&mut self, _: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
            Err(self.0)
        }
    }
    let d = Device::new();
    let submit = suite::request(
        Operation::Submit,
        &[&suite::reference(0x9600, ROUTE), &suite::envelope(1)],
    );
    for (error, answer) in [
        (Error::Rejected, Some(0x9204u16)),
        (Error::Disconnected, Some(0x9203)),
        (Error::Backpressure, Some(0x9203)),
        (Error::StreamEnded, None),
    ] {
        let (mut s, _) = pair();
        s.session = Some(Principal {
            account: [2; 32],
            device: [1; 32],
            generation: 2,
            enrollment: [0; 16],
        });
        let response = s.exchange(
            Request::decode(MESSAGES, &submit).unwrap(),
            100,
            &d,
            &mut Refusing(error),
        );
        match answer {
            Some(status) => {
                let bytes = response.unwrap().as_bytes().to_vec();
                assert_eq!(bytes[88..90], status.to_be_bytes(), "{error:?}");
                assert_eq!(bytes[90..92], [0, 0], "no entries");
            }
            None => assert!(response.is_err(), "unknown outcome answered"),
        }
    }
}
/// The edge propagates a fixture SUBMIT hook's rejection without calling storage.
/// When the hook accepts, the request reaches the storage spy.
#[test]
fn edge_propagates_fixture_submit_hook_rejection() {
    use sigrelay_relay_conformance::{
        reference::{FOREIGN_ROUTE, ROUTE},
        suite,
    };
    /// Admits anything: ADMITTED at seq 1, ordinal 1.
    struct Spy(usize);
    impl Storage for Spy {
        fn execute(&mut self, _: Input<'_>) -> Result<Vec<Vec<u8>>, Error> {
            self.0 += 1;
            let mut b = P::TUPLE.to_vec();
            b.extend(0x9201u16.to_be_bytes());
            for _ in 0..2 {
                b.extend(2u16.to_be_bytes());
                b.extend(1u64.to_be_bytes());
            }
            b.extend(1u16.to_be_bytes());
            Ok(vec![object(Kind::SubmitResult, &b)?])
        }
    }
    /// A fixture with a SUBMIT hook that always rejects.
    struct RejectSubmit(Device);
    impl Devices for RejectSubmit {
        fn current(&self, d: [u8; 32]) -> Result<(Principal, SharePin, AuthPin), Error> {
            self.0.current(d)
        }
        fn login_current(&self, d: [u8; 32], deadline: LoginDeadline) -> Result<DeviceKeys, Error> {
            self.0.login_current(d, deadline)
        }
        fn admit(&self, _: Principal, _: [u8; 32]) -> Result<(), Error> {
            Err(Error::Rejected)
        }
    }
    /// The container status and how often storage was called.
    fn submit(devices: &impl Devices, route: [u8; 32]) -> ([u8; 4], usize) {
        let (mut s, _) = pair();
        s.session = Some(Principal {
            account: [2; 32],
            device: [1; 32],
            generation: 2,
            enrollment: [0; 16],
        });
        let mut spy = Spy(0);
        let r = suite::request(
            Operation::Submit,
            &[&suite::reference(0x9600, route), &suite::envelope(1)],
        );
        let request = Request::decode(MESSAGES, &r).unwrap();
        let response = s.exchange(request, 100, devices, &mut spy).unwrap();
        (response.as_bytes()[88..92].try_into().unwrap(), spy.0)
    }
    let rejected = ([0x92, 0x04, 0, 0], 0);
    assert_eq!(
        submit(&Device::new(), FOREIGN_ROUTE),
        rejected,
        "foreign route"
    );
    assert_eq!(
        submit(&RejectSubmit(Device::new()), ROUTE),
        rejected,
        "rejecting fixture hook"
    );
    assert_eq!(
        submit(&Device::new(), ROUTE),
        ([0x92, 0, 0, 1], 1),
        "accepting fixture hook"
    );
}
#[cfg(feature = "v2-dev-2-proto")]
#[test]
fn failed_native_subscription_forgets_connection() {
    use sigrelay_native::transport::Transport;
    use sigrelay_relay_interface::{http as framing, RelayPort};
    use std::io::Write;
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    let (config, _, cert) = configs();
    let server = std::thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut io = rustls::StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
        let size = framing::headers(&mut io, "POST /stream HTTP/1.1\r\n").unwrap();
        let _ = framing::read_body(&mut io, size).unwrap();
        io.write_all(b"HTTP/1.1 200").unwrap();
        io.flush().unwrap();
    });
    let mut client =
        Transport::new(addr, ServerName::try_from("localhost").unwrap(), cert).unwrap();
    let mut b = P::TUPLE.to_vec();
    b.extend([4; 32]);
    b.extend(0u64.to_be_bytes());
    b.extend(64u16.to_be_bytes());
    b.extend(0u32.to_be_bytes());
    let r = request(Operation::Subscribe, &object(Kind::Fetch, &b).unwrap());
    assert!(client
        .subscribe(Request::decode(MESSAGES, &r).unwrap())
        .is_err());
    assert!(client.exporter().is_err());
    server.join().unwrap();
}

mod tls_versions;

mod deadlines;

mod endings;

#[cfg(feature = "v2-dev-2")]
mod reference_bootstrap;

#[cfg(feature = "v2-dev-2-proto")]
mod rate_limits;

#[cfg(feature = "v2-dev-2-proto")]
mod stream_suite;

#[cfg(feature = "v2-dev-2-proto")]
mod stream_more;

#[cfg(feature = "v2-dev-2-proto")]
mod tls_fixture;

#[cfg(feature = "v2-dev-2-proto")]
mod a6b_fixtures;
