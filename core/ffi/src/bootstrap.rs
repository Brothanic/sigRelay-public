//! No foreign key material. Platform bootstrap owns one issued host at a time.
use crate::{host, AbiStatus as E};
use std::sync::{Mutex, OnceLock, TryLockError};
pub trait Factory: Send {
    fn provision(&mut self, create: bool) -> Result<Box<dyn host::Host>, E>;
    fn reset(&mut self) -> Result<(), E>;
}
#[derive(Default)]
struct OwnedFactory {
    factory: Option<Box<dyn Factory>>,
    handle: Option<u64>,
}
impl OwnedFactory {
    fn close(&mut self) -> Result<(), E> {
        if let Some(id) = self.handle {
            match host::close(id) {
                Ok(()) | Err(E::InvalidHandle) => self.handle = None,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}
fn factory() -> &'static Mutex<OwnedFactory> {
    static FACTORY: OnceLock<Mutex<OwnedFactory>> = OnceLock::new();
    FACTORY.get_or_init(|| Mutex::new(OwnedFactory::default()))
}
pub fn install(value: impl Factory + 'static) -> Result<(), E> {
    let mut f = factory().lock().map_err(|_| E::InternalFailure)?;
    // A new engine retires the old engine's host, retaining native configuration.
    f.close()?;
    if f.factory.is_none() {
        f.factory = Some(Box::new(value));
    }
    Ok(())
}
pub(crate) fn run(action: u64) -> Result<zeroize::Zeroizing<Vec<u8>>, E> {
    if action > 2 {
        return Err(E::InvalidCanonicalInput);
    }
    let mut f = factory().try_lock().map_err(|e| match e {
        TryLockError::WouldBlock => E::Busy,
        TryLockError::Poisoned(_) => E::InternalFailure,
    })?;
    f.close()?;
    let implementation = f.factory.as_mut().ok_or(E::Unsupported)?;
    let id = match action {
        0 | 1 => host::register_with(|| implementation.provision(action == 1))?,
        2 => {
            implementation.reset()?;
            0
        }
        _ => return Err(E::InvalidCanonicalInput),
    };
    f.handle = (id != 0).then_some(id);
    Ok(zeroize::Zeroizing::new(id.to_le_bytes().to_vec()))
}
