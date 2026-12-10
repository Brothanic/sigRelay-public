//! Disposable loopback TLS identity; adapted from U6 test configuration.
use rustls::{
    pki_types::{CertificateDer, PrivatePkcs8KeyDer},
    ClientConfig, RootCertStore,
};
use sigrelay_relay_edge::tls;
use std::{
    process::{Command, Stdio},
    sync::{Arc, OnceLock},
};
use zeroize::Zeroizing;
pub fn configs() -> Result<
    (
        Arc<rustls::ServerConfig>,
        Arc<ClientConfig>,
        CertificateDer<'static>,
    ),
    sigrelay_relay_interface::Error,
> {
    static CONFIG: OnceLock<
        Result<
            (
                Arc<rustls::ServerConfig>,
                Arc<ClientConfig>,
                CertificateDer<'static>,
            ),
            sigrelay_relay_interface::Error,
        >,
    > = OnceLock::new();
    CONFIG.get_or_init(make_configs).clone()
}
fn make_configs() -> Result<
    (
        Arc<rustls::ServerConfig>,
        Arc<ClientConfig>,
        CertificateDer<'static>,
    ),
    sigrelay_relay_interface::Error,
> {
    static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    // Generated synthetic TLS identity only. Never reads host credentials.
    let dir = std::env::temp_dir().join(format!(
        "sigrelay-u4-tls-{}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir(&dir).map_err(|_| sigrelay_relay_interface::Error::Rejected)?;
    let _cleanup = TempIdentity(dir.clone());
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
        .map_err(|_| sigrelay_relay_interface::Error::Rejected)?;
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
        .map_err(|_| sigrelay_relay_interface::Error::Rejected)?;
    if !status.success() {
        return Err(sigrelay_relay_interface::Error::Rejected);
    }
    if !Command::new("openssl")
        .current_dir(&dir)
        .args([
            "x509", "-in", "cert.pem", "-outform", "DER", "-out", "cert.der",
        ])
        .status()
        .map_err(|_| sigrelay_relay_interface::Error::Rejected)?
        .success()
    {
        return Err(sigrelay_relay_interface::Error::Rejected);
    }
    if !Command::new("openssl")
        .current_dir(&dir)
        .args([
            "pkcs8", "-topk8", "-nocrypt", "-in", "key.pem", "-outform", "DER", "-out", "key.der",
        ])
        .status()
        .map_err(|_| sigrelay_relay_interface::Error::Rejected)?
        .success()
    {
        return Err(sigrelay_relay_interface::Error::Rejected);
    }
    let cert = CertificateDer::from(
        std::fs::read(dir.join("cert.der"))
            .map_err(|_| sigrelay_relay_interface::Error::Rejected)?,
    );
    let key = Zeroizing::new(
        std::fs::read(dir.join("key.der"))
            .map_err(|_| sigrelay_relay_interface::Error::Rejected)?,
    );
    let server = tls::server(
        vec![cert.clone()],
        PrivatePkcs8KeyDer::from(key.to_vec()).into(),
    )
    .map_err(|_| sigrelay_relay_interface::Error::Rejected)?;
    let mut roots = RootCertStore::empty();
    roots
        .add(cert.clone())
        .map_err(|_| sigrelay_relay_interface::Error::Rejected)?;
    let client =
        ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(|_| sigrelay_relay_interface::Error::Rejected)?
            .with_root_certificates(roots)
            .with_no_client_auth();
    std::fs::remove_dir_all(&dir).map_err(|_| sigrelay_relay_interface::Error::Rejected)?;
    Ok((server, Arc::new(client), cert))
}

struct TempIdentity(std::path::PathBuf);
impl Drop for TempIdentity {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::panic,
        reason = "synthetic setup failure test"
    )]
    use super::*;
    #[test]
    fn setup_unwind_removes_synthetic_identity() {
        let dir = std::env::temp_dir().join(format!("sigrelay-key-guard-{}", std::process::id()));
        let _ = std::panic::catch_unwind(|| {
            std::fs::create_dir(&dir).unwrap();
            let _guard = TempIdentity(dir.clone());
            std::fs::write(dir.join("key.pem"), b"synthetic test marker").unwrap();
            panic!("synthetic setup failure");
        });
        assert!(!dir.exists());
    }
}
