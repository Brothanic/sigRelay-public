use rustls::{
    pki_types::{CertificateDer, PrivatePkcs8KeyDer},
    ClientConfig, RootCertStore,
};
use sigrelay_crypto::login::{AuthPin, SharePin};
use sigrelay_crypto::{login::client::LoginSigner, XWingSecret};
use sigrelay_relay_edge::{clock::LoginDeadline, tls, DeviceKeys, Devices};
use sigrelay_relay_interface::boundary;
use sigrelay_relay_interface::storage::Principal;
use sigrelay_relay_interface::Error;
use sigrelay_wire::SelectedWireProfile as P;
use std::{
    process::{Command, Stdio},
    sync::{Arc, OnceLock},
};
use zeroize::Zeroizing;
pub struct Device {
    pub key: XWingSecret,
    pub signer: LoginSigner,
}
impl Device {
    pub fn new() -> Self {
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
    /// Binding source only (`edge_suite::Live` serves and checks admission from live SQL); it
    /// admits nothing.
    fn admit(&self, _: Principal, _: [u8; 32]) -> Result<(), Error> {
        Err(Error::Rejected)
    }
}
pub fn configs() -> (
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
