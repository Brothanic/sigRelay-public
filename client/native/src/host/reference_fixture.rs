//! Synthetic reference adapter, not login or real-engine integration evidence.
use super::*;
#[cfg(feature = "proto-fixtures")]
use crate::fixtures as fixture_source;
#[cfg(not(feature = "proto-fixtures"))]
use crate::tests::fixture_source;
use sigrelay_relay_conformance::reference::{Memory, Reference, ACCOUNT, DEVICE, QUEUE, ROUTE};
use sigrelay_relay_interface::storage::Principal;
use std::sync::{Arc, Mutex};
pub struct ReferencePort(pub Reference);
impl Port for ReferencePort {
    fn exporter(&self) -> Result<Zeroizing<[u8; 32]>, E> {
        Err(E::Unsupported)
    }
}
impl RelayPort for ReferencePort {
    fn exchange(&mut self, r: Request<'_>) -> Result<Response, sigrelay_relay_interface::Error> {
        self.0.exchange(r)
    }
    fn subscribe(&mut self, r: Request<'_>) -> Result<StreamId, sigrelay_relay_interface::Error> {
        self.0.subscribe(r)
    }
    fn next_page(
        &mut self,
        s: StreamId,
    ) -> Result<Option<Response>, sigrelay_relay_interface::Error> {
        self.0.next_page(s)
    }
    fn cancel(&mut self, s: StreamId) {
        self.0.cancel(s);
    }
    fn disconnect(&mut self) {
        self.0.disconnect();
    }
    fn reconnect(&mut self) -> Result<(), sigrelay_relay_interface::Error> {
        self.0.reconnect()
    }
}
fn direction(public: [u8; 1216], secret: Zeroizing<[u8; 32]>) -> Direction {
    Direction {
        context: [5; 32],
        direction: 0x8300,
        item: [6; 48],
        key_id: [7; 32],
        slot: 0,
        public,
        a: DirectionSecret::from_bytes(secret),
        indices: [0, 0],
        sender_generation: 2,
    }
}
pub(super) fn fixed_key_policy(admitted_at: u64, recipient_side: u16) -> Admission {
    Admission {
        position: Position { seq: 0, ordinal: 0 },
        admitted_at,
        retention_days: 1,
        required_k: [0, 0],
        sender_generation: 2,
        key_release_index: 0,
        recipient_side,
        terminal_seq: None,
        entitled: true,
        removed: false,
    }
}

pub(super) fn reference_config(
    fixture: fixture_source::DeviceFixture,
    private: XWingSecret,
    public: [u8; 1216],
    secret: Zeroizing<[u8; 32]>,
) -> Config {
    Config {
        identity: Identity {
            share: fixture.public.share,
            private: fixture.share_private,
            auth: fixture.public.auth,
            signer: fixture.signer,
        },
        outgoing: direction(public, secret.clone()),
        incoming: Incoming {
            direction: direction(public, secret),
            private,
            policy: fixed_key_policy(100, 0x8201),
        },
        route: ROUTE,
        queue: QUEUE,
    }
}

#[cfg(any(test, feature = "proto-cli"))]
pub mod memory;

/// Protected synthetic account. Reference relay has no durable custody or LOGIN.
/// Resume counters only; this does not restore relay rows or pending deliveries.
#[cfg(feature = "proto-app")]
pub fn protected<S: Store + Send>(
    sender: S,
    receiver: S,
    material: &sigrelay_store::development::DevelopmentAuthority,
) -> Result<impl Host, E> {
    let fixture = fixture_source::restore(100, material).map_err(local_error)?;
    let private = XWingSecret::from_seed(Zeroizing::new(
        material
            .0
            .get(160..192)
            .ok_or(E::Rejected)?
            .try_into()
            .map_err(|_| E::Rejected)?,
    ));
    let public = private.public_key().map_err(|_| E::Rejected)?;
    let secret = Zeroizing::new(
        <[u8; 32]>::try_from(material.0.get(192..224).ok_or(E::Rejected)?)
            .map_err(|_| E::Rejected)?,
    );
    let config = reference_config(fixture, private, public, secret);
    let position = receiver
        .load()
        .map_err(crate::lifecycle::status)?
        .receiver
        .processed;
    let port = ReferencePort(Reference::new(
        Arc::new(Mutex::new(
            Memory::resume_fixture(position.seq, position.ordinal).map_err(|_| E::Unavailable)?,
        )),
        Principal {
            account: ACCOUNT,
            device: DEVICE,
            generation: 2,
            enrollment: [0; 16],
        },
    ));
    let mut host = NativeHost::new(port, sender, receiver, config)?;
    host.authenticated = true;
    host.clock = || Ok(100);
    Ok(Partial(host))
}
#[cfg(feature = "proto-app")]
struct Partial<T: Port, S: Store>(NativeHost<T, S>);
#[cfg(feature = "proto-app")]
impl<T: Port, S: Store + Send> Host for Partial<T, S> {
    fn execute(&mut self, c: Command<'_>) -> Result<Zeroizing<Vec<u8>>, E> {
        // No unsupported command may clear/reconnect/change the synthetic host.
        match c {
            Command::Send(_)
            | Command::Fetch
            | Command::Next
            | Command::Retry(_)
            | Command::Refresh(_)
            | Command::AcknowledgeExpired(_)
            | Command::History(_)
            | Command::Pending(_)
            | Command::Status
            | Command::Cancel => self.0.execute(c),
            // Reconnect is a fresh synthetic authentication, never TLS LOGIN.
            Command::Reconnect => {
                self.0.verify_pending()?;
                self.0.clear();
                self.0.port.reconnect().map_err(port_error)?;
                self.0.authenticated = true;
                self.0.execute(Command::Status)
            }
            _ => Err(E::Unsupported),
        }
    }
    fn close(&mut self) {
        self.0.close();
    }
}
