//! Memory-only CLI/test smoke; never compiled into the Android PROTO app.
use super::*;
use sigrelay_store::{InMemory, Snapshot};
pub fn sender() -> Result<NativeHost<ReferencePort, InMemory>, E> {
    sender_with(|port| port, |store| store)
}

pub(in crate::host) fn sender_with<T: Port, S: Store>(
    wrap_port: impl FnOnce(ReferencePort) -> T,
    wrap_store: impl Fn(InMemory) -> S,
) -> Result<NativeHost<T, S>, E> {
    let fixture = fixture_source::device(100).map_err(local_error)?;
    let private = XWingSecret::generate().map_err(|_| E::Unavailable)?;
    let public = private.public_key().map_err(|_| E::Unavailable)?;
    let config = reference_config(fixture, private, public, Zeroizing::new([9; 32]));
    let memory = Arc::new(Mutex::new(Memory::fixture().map_err(|_| E::Unavailable)?));
    let port = ReferencePort(Reference::new(
        memory,
        Principal {
            account: ACCOUNT,
            device: DEVICE,
            generation: 2,
            enrollment: [0; 16],
        },
    ));
    let store = || {
        InMemory::new(Snapshot::empty([5; 32], 0x8300).map_err(|_| E::Rejected)?)
            .map_err(|_| E::Unavailable)
    };
    let mut h = NativeHost::new(
        wrap_port(port),
        wrap_store(store()?),
        wrap_store(store()?),
        config,
    )?;
    // U4 reference is explicitly pre-authenticated. TLS LOGIN is never faked.
    h.authenticated = true;
    h.clock = || Ok(100);
    Ok(h)
}
