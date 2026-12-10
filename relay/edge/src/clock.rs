//! Hostclock `E` (META042 CLOCK, decision CLOCK-D1) counts suspension.
//! Rate windows and Login deadlines fail closed if this clock is unavailable.
use sigrelay_relay_interface::{rate::Elapsed, Error};
use std::time::{Duration, Instant};

pub struct HostElapsed;
impl Elapsed for HostElapsed {
    fn elapsed_ms(&self) -> Option<u64> {
        elapsed_ms().ok()
    }
}

fn elapsed_ms() -> Result<u64, Error> {
    let ms = sigrelay_relay_hostclock::elapsed_ms().map_err(|_| Error::Disconnected)?;
    u64::try_from(ms).map_err(|_| Error::Disconnected)
}

/// Elapsed clock readings captured at TCP accept, before attaching storage.
pub struct LoginStart {
    instant: Instant,
    elapsed_ms: u64,
}

impl LoginStart {
    pub fn now() -> Result<Self, Error> {
        let elapsed_ms = elapsed_ms()?;
        Ok(Self {
            instant: Instant::now(),
            elapsed_ms,
        })
    }

    pub(crate) fn deadline(self, window: Duration) -> Result<LoginDeadline, Error> {
        let instant = self.instant.checked_add(window).ok_or(Error::Rejected)?;
        // E is truncated to milliseconds. Instant enforces the finer cutoff
        // while awake. Allow a tick on E so rounding cannot expire it early.
        let ms =
            u64::try_from(window.as_nanos().div_ceil(1_000_000)).map_err(|_| Error::Rejected)?;
        let elapsed_by = self
            .elapsed_ms
            .checked_add(ms)
            .and_then(|by| by.checked_add(1))
            .ok_or(Error::Rejected)?;
        Ok(LoginDeadline {
            instant,
            elapsed_by,
        })
    }
}

/// An absolute deadline that covers the whole Login lookup, including any
/// waits in its backend. Every step draws from the same deadline.
#[derive(Clone, Copy)]
pub struct LoginDeadline {
    instant: Instant,
    elapsed_by: u64,
}

impl LoginDeadline {
    pub fn remaining(self) -> Result<Duration, Error> {
        let left = self.instant.saturating_duration_since(Instant::now());
        let elapsed = Duration::from_millis(self.elapsed_by.saturating_sub(elapsed_ms()?));
        let left = left.min(elapsed);
        if left.is_zero() {
            return Err(Error::Disconnected);
        }
        Ok(left)
    }

    pub fn check(self) -> Result<(), Error> {
        self.remaining().map(|_| ())
    }

    pub(crate) fn min(self, other: Self) -> Self {
        Self {
            instant: self.instant.min(other.instant),
            elapsed_by: self.elapsed_by.min(other.elapsed_by),
        }
    }
}

/// Use one epoch value for this TLS connection. Wire issuance and verification
/// advance from it on E, so a wall-clock step cannot extend or revive a slot.
pub(crate) struct RelayTime {
    wall_ms: u64,
    started_ms: u64,
}

impl RelayTime {
    pub(crate) fn start(wall_ms: u64) -> Result<Self, Error> {
        if wall_ms == u64::MAX {
            return Err(Error::Disconnected);
        }
        Ok(Self {
            wall_ms,
            started_ms: elapsed_ms()?,
        })
    }

    pub(crate) fn now(&self) -> Result<u64, Error> {
        elapsed_ms()?
            .checked_sub(self.started_ms)
            .and_then(|age| self.wall_ms.checked_add(age))
            .ok_or(Error::Disconnected)
    }
}
