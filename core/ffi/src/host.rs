//! Safe, owned native-host seam. No wire/crypto policy lives in the C adapter.
use crate::AbiStatus;
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, OnceLock},
};
use zeroize::Zeroizing;
pub const EVENT_VERSION: u16 = 2;
pub const EVENT_CAPACITY: usize = 64 + 16384;
#[derive(Clone, Copy)]
pub enum Command<'a> {
    Login,
    Send(&'a str),
    Retry(&'a [u8; 32]),
    Refresh(&'a [u8; 32]),
    AcknowledgeExpired(&'a [u8; 32]),
    Fetch,
    Subscribe,
    Next,
    HighWater,
    Status,
    Cancel,
    Reconnect,
    Invitation(&'a [u8]),
    History(u64),
    Pending(u64),
}
/// Constructed with trusted native configuration, never with foreign pointers.
/// Implementations must return at most EVENT_CAPACITY bytes and never log secrets.
pub trait Host: Send {
    fn execute(&mut self, command: Command<'_>) -> Result<Zeroizing<Vec<u8>>, AbiStatus>;
    fn close(&mut self);
}
type Shared = Arc<Mutex<Option<Box<dyn Host>>>>;
#[derive(Default)]
struct Registry {
    serial: u64,
    hosts: BTreeMap<u64, Shared>,
}
fn registry() -> &'static Mutex<Registry> {
    static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Registry::default()))
}
/// U8's Rust bootstrap supplies the platform/TLS/provisioning configuration.
/// No C caller may import an unchecked private key or assert trusted admission.
pub fn register(host: impl Host + 'static) -> Result<u64, AbiStatus> {
    register_with(|| Ok(Box::new(host)))
}

struct Reservation {
    id: u64,
    cell: Shared,
    published: bool,
}
impl Reservation {
    fn reserve() -> Result<Self, AbiStatus> {
        let mut r = registry().lock().map_err(|_| AbiStatus::InternalFailure)?;
        if r.hosts.len() >= 64 {
            return Err(AbiStatus::Busy);
        }
        let id = r.serial.checked_add(1).ok_or(AbiStatus::InternalFailure)?;
        r.serial = id;
        let cell = Arc::new(Mutex::new(None));
        r.hosts.insert(id, cell.clone());
        Ok(Self {
            id,
            cell,
            published: false,
        })
    }

    fn publish(mut self, host: Box<dyn Host>) -> Result<u64, AbiStatus> {
        *self.cell.lock().map_err(|_| AbiStatus::InternalFailure)? = Some(host);
        self.published = true;
        Ok(self.id)
    }
}
impl Drop for Reservation {
    fn drop(&mut self) {
        if !self.published {
            if let Ok(mut r) = registry().lock() {
                r.hosts.remove(&self.id);
            }
        }
    }
}

pub(crate) fn register_with(
    provision: impl FnOnce() -> Result<Box<dyn Host>, AbiStatus>,
) -> Result<u64, AbiStatus> {
    let slot = Reservation::reserve()?;
    slot.publish(provision()?)
}
pub(crate) fn execute(handle: u64, command: Command<'_>) -> Result<Zeroizing<Vec<u8>>, AbiStatus> {
    let host = registry()
        .lock()
        .map_err(|_| AbiStatus::InternalFailure)?
        .hosts
        .get(&handle)
        .cloned()
        .ok_or(AbiStatus::InvalidHandle)?;
    let mut host = host.try_lock().map_err(|e| match e {
        std::sync::TryLockError::WouldBlock => AbiStatus::Busy,
        std::sync::TryLockError::Poisoned(_) => AbiStatus::InternalFailure,
    })?;
    host.as_mut()
        .ok_or(AbiStatus::InvalidHandle)?
        .execute(command)
}
pub(crate) fn close(handle: u64) -> Result<(), AbiStatus> {
    let mut r = registry().lock().map_err(|_| AbiStatus::InternalFailure)?;
    let cell = r
        .hosts
        .get(&handle)
        .cloned()
        .ok_or(AbiStatus::InvalidHandle)?;
    let mut guard = match cell.try_lock() {
        Ok(guard) => guard,
        Err(std::sync::TryLockError::WouldBlock) => return Err(AbiStatus::Busy),
        Err(std::sync::TryLockError::Poisoned(guard)) => guard.into_inner(),
    };
    let mut host = guard.take().ok_or(AbiStatus::InvalidHandle)?;
    r.hosts.remove(&handle);
    drop(guard);
    drop(r);
    host.close();
    Ok(())
}
