//! TLS 1.3 only. No session resumption/early data; every reconnect needs LOGIN.
use rustls::{
    pki_types::{CertificateDer, PrivateKeyDer},
    ServerConfig,
};
use sigrelay_relay_interface::Error;
use std::sync::Arc;
pub fn server(
    certificates: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'_>,
) -> Result<Arc<ServerConfig>, Error> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    // Parse the borrowed DER before the owning Zeroizing buffer is dropped.
    // Keep the same certificate/key consistency check as with_single_cert.
    let signing =
        rustls::crypto::ring::sign::any_supported_type(&key).map_err(|_| Error::Rejected)?;
    let certified = rustls::sign::CertifiedKey::new(certificates, signing);
    match certified.keys_match() {
        Ok(()) | Err(rustls::Error::InconsistentKeys(rustls::InconsistentKeys::Unknown)) => (),
        Err(_) => return Err(Error::Rejected),
    }
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|_| Error::Rejected)?
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(rustls::sign::SingleCertAndKey::from(certified)));
    config.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
    config.send_tls13_tickets = 0;
    config.max_early_data_size = 0;
    Ok(Arc::new(config))
}
