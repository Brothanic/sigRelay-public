//! Client-only U10 fixture. A values are synthetic and never part of public setup.
use super::*;
use crate::transport::{endpoint::SessionEndpoint, Transport};
use rustls::pki_types::{CertificateDer, ServerName};
use sigrelay_session_public::{Descriptor as PublicDescriptor, Record};
use sigrelay_store::network_authority::{Descriptor, NetworkAuthority, Phase};
use std::net::SocketAddr;

/// A network port reports the trust/endpoint digest it was constructed with.
/// Wrappers must forward this value; it is never supplied by a UI request.
pub(crate) mod sealed {
    pub trait Sealed {}
}
/// Sealed: only audited crate-owned ports may assert a transport digest.
pub trait SessionPort: Port + sealed::Sealed {
    fn session_config(&self) -> [u8; 32];
}
pub struct Deferred {
    transport: Transport,
    config: [u8; 32],
}
/// Digest for the compiled session trust/endpoint. Session identity and public
/// directions are separately authenticated by the protected authority bundle.
pub fn config_digest(address: SocketAddr, ca: &[u8]) -> Result<[u8; 32], E> {
    endpoint_digest(&SessionEndpoint::tcp(address).map_err(port_error)?, ca)
}
pub fn endpoint_digest(endpoint: &SessionEndpoint, ca: &[u8]) -> Result<[u8; 32], E> {
    use sha2::{Digest, Sha256};
    let (kind, bytes) = endpoint.canonical();
    let mut h = Sha256::new();
    h.update(b"sigRelay U10 session trust v2\0");
    h.update(sigrelay_wire::SelectedWireProfile::TUPLE);
    h.update(sigrelay_wire::SelectedWireProfile::ENVIRONMENT_ID);
    h.update(9u32.to_be_bytes());
    h.update(b"localhost");
    h.update([kind]);
    h.update(
        u32::try_from(bytes.len())
            .map_err(|_| E::Rejected)?
            .to_be_bytes(),
    );
    h.update(bytes);
    h.update(
        u32::try_from(ca.len())
            .map_err(|_| E::Rejected)?
            .to_be_bytes(),
    );
    h.update(ca);
    Ok(h.finalize().into())
}
impl Deferred {
    pub fn bound(
        a: &NetworkAuthority,
        address: SocketAddr,
        ca: CertificateDer<'static>,
    ) -> Result<Self, E> {
        Self::bound_endpoint(a, SessionEndpoint::tcp(address).map_err(port_error)?, ca)
    }
    pub fn bound_endpoint(
        a: &NetworkAuthority,
        endpoint: SessionEndpoint,
        ca: CertificateDer<'static>,
    ) -> Result<Self, E> {
        if a.config != endpoint_digest(&endpoint, ca.as_ref())? {
            return Err(E::Rejected);
        }
        Self::new_endpoint(endpoint, ca)
    }
    pub fn new(address: SocketAddr, ca: CertificateDer<'static>) -> Result<Self, E> {
        Self::new_endpoint(SessionEndpoint::tcp(address).map_err(port_error)?, ca)
    }
    pub fn new_endpoint(endpoint: SessionEndpoint, ca: CertificateDer<'static>) -> Result<Self, E> {
        let config = endpoint_digest(&endpoint, ca.as_ref())?;
        Ok(Self {
            config,
            transport: Transport::deferred_endpoint(
                endpoint,
                ServerName::try_from("localhost").map_err(|_| E::Rejected)?,
                ca,
            )
            .map_err(port_error)?,
        })
    }
}
impl sealed::Sealed for Deferred {}
impl SessionPort for Deferred {
    fn session_config(&self) -> [u8; 32] {
        self.config
    }
}
impl Port for Deferred {
    fn connect_for_login(&mut self) -> Result<(), E> {
        if !self.transport.is_connected() {
            self.reconnect().map_err(port_error)?;
        }
        Ok(())
    }
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        self.transport.exporter().map_err(port_error)
    }
}
impl RelayPort for Deferred {
    fn exchange(&mut self, r: Request<'_>) -> Result<Response, sigrelay_relay_interface::Error> {
        self.transport.exchange(r)
    }
    fn subscribe(&mut self, r: Request<'_>) -> Result<StreamId, sigrelay_relay_interface::Error> {
        self.transport.subscribe(r)
    }
    fn next_page(
        &mut self,
        id: StreamId,
    ) -> Result<Option<Response>, sigrelay_relay_interface::Error> {
        self.transport.next_page(id)
    }
    fn cancel(&mut self, id: StreamId) {
        self.transport.cancel(id);
    }
    fn disconnect(&mut self) {
        self.transport.disconnect();
    }
    fn reconnect(&mut self) -> Result<(), sigrelay_relay_interface::Error> {
        self.transport.reconnect()
    }
}
fn fixture(a: &NetworkAuthority) -> Result<crate::fixtures::DeviceFixture, E> {
    a.validate().map_err(|_| E::Rejected)?;
    let mut m = sigrelay_store::development::DevelopmentAuthority(Zeroizing::new([0; 384]));
    let fields: &[(usize, &[u8])] = &[
        (0, &a.share_seed[..]),
        (32, &a.auth_seed[..]),
        (96, &a.predecessor_seed[..]),
        (224, &a.device),
        (256, &a.share_id),
        (288, &a.auth_id),
        (320, &a.predecessor_id),
        (352, &a.account),
    ];
    for (offset, bytes) in fields {
        let end = offset.checked_add(bytes.len()).ok_or(E::Rejected)?;
        m.0.get_mut(*offset..end)
            .ok_or(E::Rejected)?
            .copy_from_slice(bytes);
    }
    crate::fixtures::restore(a.certificate_at, &m).map_err(local_error)
}
pub fn descriptor(d: &Descriptor) -> PublicDescriptor {
    PublicDescriptor {
        context: d.context,
        direction: d.direction,
        item: d.item,
        key_id: d.key_id,
        slot: d.slot,
    }
}
/// Caller transfers only this value to the edge, never NetworkAuthority.
pub fn public(a: &NetworkAuthority) -> Result<Record, E> {
    let f = fixture(a)?.public;
    Ok(Record {
        account: a.account,
        device: a.device,
        enabled: true,
        messaging: true,
        control: true,
        generation: 2,
        predecessor: f.predecessor,
        certificate: f.rotation_certificate,
        incoming: descriptor(&a.incoming),
        receive_public: XWingSecret::from_seed(a.receive_seed.clone())
            .public_key()
            .map_err(|_| E::Rejected)?,
        route: a.route,
        queue: a.queue,
    })
}
fn direction(d: &Descriptor, public: [u8; 1216]) -> Direction {
    Direction {
        context: d.context,
        direction: d.direction,
        item: d.item,
        key_id: d.key_id,
        slot: d.slot,
        public,
        a: DirectionSecret::from_bytes(Zeroizing::new(
            [if d.direction == 0x8300 { 0xa0 } else { 0xa1 }; 32],
        )),
        indices: [0, 0],
        sender_generation: 2,
    }
}
/// Open is local and unauthenticated. The caller froze the descriptor before any send.
pub fn open<S: Store, T: SessionPort>(
    a: &NetworkAuthority,
    sender: S,
    receiver: S,
    port: T,
) -> Result<NativeHost<T, S>, E> {
    a.validate().map_err(|_| E::Rejected)?;
    if a.phase != Phase::Ready || a.config != port.session_config() {
        return Err(E::Rejected);
    }
    let f = fixture(a)?;
    let private = XWingSecret::from_seed(a.receive_seed.clone());
    let config = Config {
        identity: Identity {
            share: f.public.share,
            auth: f.public.auth,
            private: f.share_private,
            signer: f.signer,
        },
        outgoing: direction(&a.outgoing, a.peer_receive_public.ok_or(E::Rejected)?),
        incoming: Incoming {
            direction: direction(&a.incoming, private.public_key().map_err(|_| E::Rejected)?),
            private,
            policy: reference_fixture::fixed_key_policy(
                0,
                if a.incoming.direction == 0x8300 {
                    0x8201
                } else {
                    0x8200
                },
            ),
        },
        route: a.route,
        queue: a.queue,
    };
    NativeHost::new(port, sender, receiver, config)
}
/// Public peer association is checked before the one-way Local -> Ready transition.
pub fn check_peer(a: &NetworkAuthority, peer: &Record) -> Result<(), E> {
    peer.pins().map_err(port_error)?;
    if descriptor(&a.outgoing) != peer.incoming
        || a.device == peer.device
        || a.account == peer.account
        || a.route == peer.route
        || a.queue == peer.queue
    {
        return Err(E::Rejected);
    }
    if a.peer_receive_public
        .is_some_and(|p| p != peer.receive_public)
    {
        return Err(E::Rejected);
    }
    Ok(())
}
