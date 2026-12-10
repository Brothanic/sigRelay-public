#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "in-memory TLS negative tests"
)]
use super::*;
use rustls::{
    pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer, UnixTime},
    ServerConfig, ServerConnection,
};
use std::{io::Cursor, path::Path, time::Duration};
fn read(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(&std::env::var("SIGRELAY_TEST_TLS").unwrap()).join(name)).unwrap()
}
fn client(ca: Vec<u8>, name: &'static str) -> ClientConfig {
    let t = Transport::deferred(
        ([127, 0, 0, 1], 1).into(),
        ServerName::try_from(name).unwrap(),
        CertificateDer::from(ca),
    )
    .unwrap();
    (*t.config).clone()
}
fn handshake_named(config: ClientConfig, name: &'static str) -> Result<(), rustls::Error> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let sc = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(read("leaf.der"))],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(read("leaf-key.der"))),
        )
        .unwrap();
    let mut server = ServerConnection::new(Arc::new(sc)).unwrap();
    let mut client =
        ClientConnection::new(Arc::new(config), ServerName::try_from(name).unwrap()).unwrap();
    for _ in 0..10 {
        let mut b = Vec::new();
        client.write_tls(&mut b).unwrap();
        server.read_tls(&mut Cursor::new(b)).unwrap();
        server.process_new_packets()?;
        let mut b = Vec::new();
        server.write_tls(&mut b).unwrap();
        client.read_tls(&mut Cursor::new(b)).unwrap();
        client.process_new_packets()?;
        if !client.is_handshaking() {
            return Ok(());
        }
    }
    Err(rustls::Error::General("handshake did not finish".into()))
}
fn handshake(config: ClientConfig) -> Result<(), rustls::Error> {
    handshake_named(config, "localhost")
}
#[derive(Debug)]
struct Clock(i64);
impl rustls::time_provider::TimeProvider for Clock {
    fn current_time(&self) -> Option<UnixTime> {
        Some(UnixTime::since_unix_epoch(Duration::from_secs(
            UnixTime::now().as_secs().checked_add_signed(self.0)?,
        )))
    }
}
#[test]
fn network_app_tls_positive() {
    assert!(handshake(client(read("ca.der"), "localhost")).is_ok());
}
#[test]
fn network_app_tls_wrong_ca() {
    assert!(handshake(client(read("wrong-ca.der"), "localhost")).is_err());
}
#[test]
fn network_app_tls_leaf_expired_under_valid_ca() {
    let mut c = client(read("ca.der"), "localhost");
    // Leaf is valid for 24 h, CA for 48 h. Only the leaf has expired.
    c.time_provider = Arc::new(Clock(129600));
    assert!(matches!(
        handshake(c),
        Err(rustls::Error::InvalidCertificate(
            rustls::CertificateError::ExpiredContext { .. } | rustls::CertificateError::Expired
        ))
    ));
}
#[test]
fn network_app_tls_not_yet_valid() {
    let mut c = client(read("ca.der"), "localhost");
    c.time_provider = Arc::new(Clock(-600));
    assert!(matches!(
        handshake(c),
        Err(rustls::Error::InvalidCertificate(
            rustls::CertificateError::NotValidYetContext { .. }
                | rustls::CertificateError::NotValidYet
        ))
    ));
}
#[test]
fn network_app_tls_plaintext() {
    let mut c = ClientConnection::new(
        Arc::new(client(read("ca.der"), "localhost")),
        ServerName::try_from("localhost").unwrap(),
    )
    .unwrap();
    c.read_tls(&mut Cursor::new(b"HTTP/1.1 200 OK\r\n\r\n"))
        .unwrap();
    assert!(c.process_new_packets().is_err());
}
#[test]
fn network_app_tls_wrong_name() {
    // Same verifier, roots, protocol and leaf. Only the verification name changes.
    assert!(handshake_named(client(read("ca.der"), "other.invalid"), "other.invalid").is_err());
}

#[cfg(unix)]
#[test]
fn network_app_tls_unix_stream_matrix() {
    use std::{io::Write, os::unix::net::UnixStream};
    for case in [
        "positive",
        "wrong_ca",
        "wrong_name",
        "expired",
        "future",
        "plaintext",
        "wrong_usage",
    ] {
        let (client_socket, mut server_socket) = UnixStream::pair().unwrap();
        server_socket
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        server_socket
            .set_write_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let ca = read(if case == "wrong_usage" {
            "usage-ca.der"
        } else if case == "wrong_ca" {
            "wrong-ca.der"
        } else {
            "ca.der"
        });
        let name = if case == "wrong_name" {
            "other.invalid"
        } else {
            "localhost"
        };
        let mut c = Transport::deferred(
            ([127, 0, 0, 1], 1).into(),
            ServerName::try_from(name).unwrap(),
            CertificateDer::from(ca),
        )
        .unwrap();
        if matches!(case, "expired" | "future") {
            let mut config = (*c.config).clone();
            config.time_provider = Arc::new(Clock(if case == "expired" { 129600 } else { -600 }));
            c.config = Arc::new(config);
        }
        let leaf = read(if case == "wrong_usage" {
            "usage-leaf.der"
        } else {
            "leaf.der"
        });
        let key = read("leaf-key.der");
        let server = std::thread::spawn(move || {
            if case == "plaintext" {
                let _ = server_socket.write_all(b"HTTP/1.1 200 OK\r\n\r\n");
                return;
            }
            let sc = ServerConfig::builder_with_provider(Arc::new(
                rustls::crypto::ring::default_provider(),
            ))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from(leaf)],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key)),
            )
            .unwrap();
            let mut io =
                StreamOwned::new(ServerConnection::new(Arc::new(sc)).unwrap(), server_socket);
            while io.conn.is_handshaking() {
                if io.conn.complete_io(&mut io.sock).is_err() {
                    return;
                }
            }
            let mut ping = [0; 4];
            if io.read_exact(&mut ping).is_ok() {
                assert!(ping == *b"ping");
                io.write_all(b"pong").unwrap();
                io.flush().unwrap();
            }
        });
        assert!(c.exporter().is_err());
        let result = c.attach(connected::Connected::Unix(client_socket));
        if case == "positive" {
            assert!(result.is_ok());
            assert!(c.exporter().is_ok());
            let io = c.io.as_mut().unwrap();
            io.write_all(b"ping").unwrap();
            io.flush().unwrap();
            let mut pong = [0; 4];
            io.read_exact(&mut pong).unwrap();
            assert!(pong == *b"pong");
            c.disconnect();
            assert!(c.exporter().is_err());
        } else {
            assert!(result.is_err());
            assert!(!c.is_connected());
        }
        server.join().unwrap();
    }
}
