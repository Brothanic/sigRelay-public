//! Compiled session distribution trust. No runtime trust inputs or reference fallback.
use crate::lifecycle::network::{Association, NetworkAccount, Setup};
use crate::platform_keys::PlatformKeys;
use crate::transport::endpoint::SessionEndpoint;
use rustls::pki_types::CertificateDer;
use sha2::{Digest, Sha256};
use sigrelay_bridge::{
    bootstrap::Factory,
    host::{Command, Host},
    AbiStatus as E,
};
use sigrelay_session_public::{Descriptor as PublicDescriptor, Record};
use sigrelay_store::network_authority::{Descriptor, Phase, Side};
use sigrelay_wire::SelectedWireProfile as P;
use std::path::PathBuf;
mod export;

pub struct Config {
    setup: Setup,
    peer: Record,
    ca: CertificateDer<'static>,
    endpoint: SessionEndpoint,
}
impl Config {
    pub fn compiled() -> Result<Self, E> {
        Self::decode(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/network-config.bin"
        )))
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, E> {
        if bytes.len() > 32768 {
            return Err(E::Rejected);
        }
        let mut r = Reader(bytes);
        if r.take(10)? != b"SRNETCFG\0\x02"
            || r.take(8)? != P::TUPLE
            || r.take(32)? != P::ENVIRONMENT_ID
            || r.take(9)? != b"localhost"
        {
            return Err(E::Rejected);
        }
        let kind = r.take(1)?;
        let endpoint_bytes = r.block(64)?;
        let endpoint = match kind {
            [1] if endpoint_bytes.len() == 6
                && endpoint_bytes.get(..4) == Some(&[127, 0, 0, 1]) =>
            {
                let port = u16::from_be_bytes(
                    endpoint_bytes
                        .get(4..6)
                        .ok_or(E::Rejected)?
                        .try_into()
                        .map_err(|_| E::Rejected)?,
                );
                SessionEndpoint::tcp(([127, 0, 0, 1], port).into())
            }
            [2] => SessionEndpoint::android_abstract(
                std::str::from_utf8(endpoint_bytes).map_err(|_| E::Rejected)?,
            ),
            _ => return Err(E::Rejected),
        }
        .map_err(|_| E::Rejected)?;
        let session_token: [u8; 32] = r.array()?;
        if session_token.iter().all(|b| *b == 0) {
            return Err(E::Rejected);
        }
        let certificate_at = u64::from_be_bytes(r.array()?);
        let incoming = descriptor(PublicDescriptor::decode(r.take(116)?).map_err(|_| E::Rejected)?);
        let route = r.array()?;
        let queue = r.array()?;
        let peer = Record::decode(r.block(16384)?).map_err(|_| E::Rejected)?;
        let ca = CertificateDer::from(r.block(4096)?.to_vec());
        let setup = Setup {
            association: Association {
                // The local session association binds the entire versioned public
                // config, including its fresh token, descriptors and frozen peer.
                // Port trust uses the shared SessionPort digest independently.
                session: Sha256::digest(bytes).into(),
                config: crate::host::network::endpoint_digest(&endpoint, ca.as_ref())?,
                side: Side::P0,
            },
            outgoing: descriptor(peer.incoming.clone()),
            incoming,
            route,
            queue,
            certificate_at,
        };
        if !r.0.is_empty()
            || setup.outgoing.direction != 0x8300
            || setup.incoming.direction != 0x8301
            || route == peer.route
            || queue == peer.queue
        {
            return Err(E::Rejected);
        }
        // Validate the normal TLS verifier before Create can write any local state.
        let mut roots = rustls::RootCertStore::empty();
        roots.add(ca.clone()).map_err(|_| E::Rejected)?;
        Ok(Self {
            setup,
            peer,
            ca,
            endpoint,
        })
    }
}
fn descriptor(d: PublicDescriptor) -> Descriptor {
    Descriptor {
        context: d.context,
        direction: d.direction,
        item: d.item,
        key_id: d.key_id,
        slot: d.slot,
    }
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], E> {
        let (a, b) = self.0.split_at_checked(n).ok_or(E::Rejected)?;
        self.0 = b;
        Ok(a)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], E> {
        self.take(N)?.try_into().map_err(|_| E::Rejected)
    }
    fn block(&mut self, max: usize) -> Result<&'a [u8], E> {
        let n = usize::try_from(u32::from_be_bytes(self.array()?)).map_err(|_| E::Rejected)?;
        if n == 0 || n > max {
            return Err(E::Rejected);
        }
        self.take(n)
    }
}
pub struct Provisioner<K> {
    pub no_backup: PathBuf,
    pub keys: K,
}
impl<K: PlatformKeys + Clone + Send + Sync + 'static> Factory for Provisioner<K> {
    fn provision(&mut self, create: bool) -> Result<Box<dyn Host>, E> {
        let started = std::time::Instant::now();
        let c = Config::compiled()?;
        let account = if create {
            NetworkAccount::create(&self.no_backup, self.keys.clone(), c.setup)?
        } else {
            NetworkAccount::open(&self.no_backup, self.keys.clone(), c.setup.association)?
        };
        if account.load_bundle()?.authority.phase == Phase::Local {
            // Only public data crosses this boundary. No Dart/public-record ABI.
            account.initialize_public_peer(account.load_bundle()?.revision, &c.peer)?;
        }
        if create {
            export::write(
                &self.no_backup,
                &account.public_record()?.encode().map_err(|_| E::Rejected)?,
            )?;
        }
        Ok(Box::new(NetworkHost {
            host: crate::benchmark::Phone::new(
                account.host_endpoint(c.endpoint, c.ca)?,
                crate::benchmark::micros(started)?,
            ),
            export: self.no_backup.clone(),
        }))
    }
    fn reset(&mut self) -> Result<(), E> {
        NetworkAccount::reset(&self.no_backup, &mut self.keys)?;
        export::remove(&self.no_backup)
    }
}
#[cfg(test)]
mod tests;

struct NetworkHost<H> {
    host: H,
    export: PathBuf,
}
impl<H: crate::benchmark::Observed> Host for NetworkHost<H> {
    fn execute(&mut self, command: Command<'_>) -> Result<zeroize::Zeroizing<Vec<u8>>, E> {
        let result = (|| {
            let mut event = self.host.execute(command)?;
            let flags = event.get_mut(60..64).ok_or(E::InternalFailure)?;
            let value = u32::from_le_bytes(flags.try_into().map_err(|_| E::InternalFailure)?) | 8;
            flags.copy_from_slice(&value.to_le_bytes());
            Ok(event)
        })();
        match result {
            Err(error) if matches!(command, Command::Login) => {
                crate::host::login_diagnostic::event(
                    self.host
                        .login_failure_stage()
                        .unwrap_or(crate::login::stage::WRAPPER_ERROR),
                    error,
                )
            }
            other => other,
        }
    }
    fn close(&mut self) {
        self.host.close();
        let _ = export::remove(&self.export);
    }
}
