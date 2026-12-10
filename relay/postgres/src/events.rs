//! Queue-scoped, memory-only wake bridge. Retained FETCH remains authoritative.
use sigrelay_relay_edge::http::{Events, Wake};
use sigrelay_relay_interface::Error;
use std::{
    sync::{Arc, Condvar, Mutex, Weak},
    time::Duration,
};
#[derive(Default)]
struct State {
    queue: Option<[u8; 32]>,
    device: Option<[u8; 32]>,
    epoch: u64,
}
type Signal = (Mutex<State>, Condvar);
#[derive(Clone, Default)]
pub(crate) struct Hub(Arc<Mutex<Vec<Weak<Signal>>>>);
impl Hub {
    pub(crate) fn subscribe(&self) -> Result<Wakeups, Error> {
        let shared = Arc::new((Mutex::new(State::default()), Condvar::new()));
        let mut subscribers = self.0.lock().map_err(|_| Error::Disconnected)?;
        // At most one entry per live Store; no queue history survives disconnect.
        subscribers.retain(|s| s.strong_count() > 0);
        subscribers.push(Arc::downgrade(&shared));
        Ok(Wakeups { shared, seen: 0 })
    }
    pub(crate) fn publish(&self, queue: Option<[u8; 32]>) -> Result<(), Error> {
        self.signal(queue, None)
    }
    pub(crate) fn control(&self, device: [u8; 32]) -> Result<(), Error> {
        self.signal(None, Some(device))
    }
    fn signal(&self, queue: Option<[u8; 32]>, device: Option<[u8; 32]>) -> Result<(), Error> {
        let mut subscribers = self.0.lock().map_err(|_| Error::Disconnected)?;
        subscribers.retain(|s| s.strong_count() > 0);
        for shared in subscribers.iter().filter_map(Weak::upgrade) {
            let mut state = shared.0.lock().map_err(|_| Error::Disconnected)?;
            if state.queue.is_some()
                && (queue.is_none() || state.queue == queue)
                && (device.is_none() || state.device == device)
            {
                state.epoch = state.epoch.wrapping_add(1);
                shared.1.notify_all();
            }
        }
        Ok(())
    }
}
#[derive(Clone)]
pub struct Wakeups {
    shared: Arc<Signal>,
    seen: u64,
}
impl Wakeups {
    /// Whether this source is already bound to exactly this queue and device.
    pub(crate) fn bound_to(&self, queue: [u8; 32], device: [u8; 32]) -> Result<bool, Error> {
        let state = self.shared.0.lock().map_err(|_| Error::Disconnected)?;
        Ok(state.queue == Some(queue) && state.device == Some(device))
    }
    pub(crate) fn bind(&self, queue: [u8; 32], device: [u8; 32]) -> Result<(), Error> {
        let mut state = self.shared.0.lock().map_err(|_| Error::Disconnected)?;
        state.queue = Some(queue);
        state.device = Some(device);
        Ok(())
    }
}
impl Events for Wakeups {
    fn wait(&mut self, max_wait: Duration) -> Result<Wake, Error> {
        let state = self.shared.0.lock().map_err(|_| Error::Disconnected)?;
        let (state, _) = self
            .shared
            .1
            .wait_timeout_while(state, max_wait, |v| v.epoch == self.seen)
            .map_err(|_| Error::Disconnected)?;
        if state.epoch != self.seen {
            self.seen = state.epoch;
            Ok(Wake::Event)
        } else {
            Ok(Wake::Timeout)
        }
    }
}
