//! C9B-D1: opt-in, bounded numeric observations on the executing test thread only.
//! No callback, lock, SQL, connection, identifier or allocation while recording.
use crate::blocks::{BackendCheck, Offence};
use sigrelay_relay_interface::Error;
use std::cell::RefCell;

/// Record tags: pause microseconds; completed gap (budget, used); cap (before budget, used, after budget);
/// current tail (budget, used); successful fetch (candidates, probed);
/// successful reader wait from the first exclusive hold or request it met until admission (microseconds);
/// refused block (optional positioned index, error class, optional backend offence).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Pause(u64),
    Gap(Option<u64>, u64),
    Cap(Option<u64>, u64, u64),
    Tail(u64, u64),
    Fetch(u64, u64),
    ReadHoldWait(u64),
    BlockRefused(Option<u64>, Error, Option<Offence>),
}
#[derive(Default)]
struct Log {
    enabled: bool,
    events: Vec<Event>,
    lost: u64,
}
thread_local! {
    static LOG: RefCell<Log> = const { RefCell::new(Log { enabled: false, events: Vec::new(), lost: 0 }) };
}
/// Allocate outside a hold, before the measured operation. Full logs fail the harness through `lost`.
pub fn start(capacity: usize) {
    LOG.with(|log| {
        *log.borrow_mut() = Log {
            enabled: true,
            events: Vec::with_capacity(capacity),
            lost: 0,
        }
    });
}
/// Stop and drain outside a hold. No silent truncation.
pub fn finish() -> (Vec<Event>, u64) {
    LOG.with(|log| {
        let old = std::mem::take(&mut *log.borrow_mut());
        (old.events, old.lost)
    })
}
pub(crate) fn record(event: Event) {
    LOG.with(|log| {
        let mut log = log.borrow_mut();
        if log.enabled {
            if log.events.len() < log.events.capacity() {
                log.events.push(event);
            } else {
                log.lost = log.lost.saturating_add(1);
            }
        }
    });
}

/// Called after the hold releases, with both layers of the result: gate/backend refusal and block operation failure.
pub(crate) fn block_outcome<T>(
    index: Option<u64>,
    outcome: &Result<Result<T, Error>, Error>,
    alignment: &Result<(), Error>,
    alarms: u32,
    check: BackendCheck,
) {
    let error = match outcome {
        Err(error) | Ok(Err(error)) => Some(*error),
        Ok(Ok(_)) => alignment
            .as_ref()
            .err()
            .copied()
            .or_else(|| (alarms > 0).then_some(Error::Rejected)),
    };
    if let Some(error) = error {
        let offence = match check {
            BackendCheck::Refused(offence) => Some(offence),
            _ => None,
        };
        record(Event::BlockRefused(index, error, offence));
    }
}

#[cfg(test)]
mod tests;

impl crate::Store {
    /// Fixed initial binding for independent low-level storage fixtures.
    /// Enrollment after startup still uses the normal fresh-identity writer.
    pub fn use_fixed_fixture_enrollment(&mut self) {
        self.fixture_enrollment = Some([0; 16]);
    }
}
