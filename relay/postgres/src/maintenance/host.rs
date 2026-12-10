//! Host clocks and relay time (accepted design 2.1: `E`, `β`, `W`, `T`; catalog design 3.3, 3.6 R1b).
//!
//! META042 CLOCK. `E` and `β` come from `sigrelay-relay-hostclock` (decision CLOCK-D1): Linux `CLOCK_BOOTTIME` and
//! `boot_id`, macOS `CLOCK_MONOTONIC` and `kern.bootsessionuuid`. `E` counts suspend and compares across processes
//! within one boot. Any other platform, or any host clock failure, fails closed: no reading, so no round, no relay
//! time and no serving permit (decision CLOCK-D2; maintenance enters `OperatorState::HostClock`).
//!
//! Relay time is the high-water clock over the durable baseline. A read takes the baseline's lock, reads `E` under it
//! and returns `T = T_b + (E − E_b)`. Only maintenance installs a baseline, after it is durable: the R1b startup write
//! and the final record transaction. Nothing reads `T` before R1b's install.
//!
//! Labelled test sources (`test-hooks` builds only; decision CLOCK-D3, T2): a [`TestHost`] substitutes the host
//! source and keeps the production baseline, install and read path; a test relay clock (`Source::Override`) returns
//! the test's injected value for every read of `T`, as the caller-injected clock did before CLOCK.
use crate::round::clock::{Boot, Reading, Stamp};
use sigrelay_relay_interface::Error;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
#[cfg(feature = "test-hooks")]
use std::sync::Arc;
use std::sync::{OnceLock, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Where `E`, `β` and `W` come from.
#[derive(Clone)]
pub(crate) enum Source {
    /// The host: `sigrelay-relay-hostclock` and `SystemTime`.
    Real,
    /// Labelled test host (`test-hooks`): the production relay-time path over substituted readings.
    #[cfg(feature = "test-hooks")]
    Test(Arc<TestHost>),
    /// Labelled test relay clock (`test-hooks`): every read of `T` returns the injected value, and `E`, `β`, `W` and
    /// the bootstrap record are exactly the pre-CLOCK ones (C5a interpretations 1 and 14): `E` a process `Instant`
    /// since a process epoch, `β` random per process, `W` the system clock, and `initialize` writing `cov = hw =
    /// (0, zero boot, T, T)`. Only the existing tests that drive relay time directly use it (CLOCK-D3 T2(a)).
    #[cfg(feature = "test-hooks")]
    Override(crate::Clock),
}

/// The host's boot identity, cached only after a successful read.
fn real_boot() -> Result<Boot, Error> {
    static BOOT: OnceLock<Boot> = OnceLock::new();
    cached_boot(&BOOT, sigrelay_relay_hostclock::boot_id)
}

fn cached_boot<E>(
    cache: &OnceLock<Boot>,
    load: impl FnOnce() -> Result<[u8; 16], E>,
) -> Result<Boot, Error> {
    if let Some(&boot) = cache.get() {
        return Ok(boot);
    }
    let boot = Boot(load().map_err(|_| Error::Rejected)?);
    Ok(*cache.get_or_init(|| boot))
}

/// Pair W with the earlier E to avoid extending lifetimes. Bound the skew in that pair even if a
/// suspend or scheduling pause separates the primitive reads.
fn sample(
    mut elapsed: impl FnMut() -> Result<i64, Error>,
    mut boot: impl FnMut() -> Result<Boot, Error>,
    mut wall: impl FnMut() -> Result<i64, Error>,
) -> Result<Reading, Error> {
    const MAX_SPAN_MS: i64 = 50;
    for _ in 0..3 {
        let e_ms = elapsed()?;
        let boot = boot()?;
        let w_ms = wall()?;
        if elapsed()?
            .checked_sub(e_ms)
            .is_some_and(|span| (0..=MAX_SPAN_MS).contains(&span))
        {
            return Ok(Reading { e_ms, boot, w_ms });
        }
    }
    Err(Error::Rejected)
}

fn wall_ms() -> Result<i64, Error> {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Rejected)?;
    i64::try_from(d.as_millis()).map_err(|_| Error::Rejected)
}

impl Source {
    fn reading(&self) -> Result<Reading, Error> {
        match self {
            Source::Real => sample(
                || sigrelay_relay_hostclock::elapsed_ms().map_err(|_| Error::Rejected),
                real_boot,
                wall_ms,
            ),
            #[cfg(feature = "test-hooks")]
            Source::Test(host) => host.reading(),
            #[cfg(feature = "test-hooks")]
            Source::Override(_) => legacy::reading(),
        }
    }
}

/// The pre-CLOCK process clocks, kept only for the labelled test relay clock (`test-hooks`).
#[cfg(feature = "test-hooks")]
mod legacy {
    use super::*;
    use std::time::Instant;
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    static BOOT: OnceLock<Boot> = OnceLock::new();

    /// 16 random bytes per process (never all zero).
    fn boot() -> Boot {
        *BOOT.get_or_init(|| {
            use std::hash::{BuildHasher, Hasher};
            let mut out = [0u8; 16];
            for (i, half) in out.chunks_mut(8).enumerate() {
                let mut h = std::collections::hash_map::RandomState::new().build_hasher();
                h.write_u32(std::process::id());
                h.write_usize(i);
                h.write_u128(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_nanos())
                        .unwrap_or(0),
                );
                half.copy_from_slice(&h.finish().to_le_bytes());
            }
            if out == [0u8; 16] {
                out[0] = 1;
            }
            Boot(out)
        })
    }

    pub(super) fn reading() -> Result<Reading, Error> {
        let e = EPOCH.get_or_init(Instant::now).elapsed();
        Ok(Reading {
            e_ms: i64::try_from(e.as_millis()).map_err(|_| Error::Rejected)?,
            boot: boot(),
            w_ms: wall_ms()?,
        })
    }
}

/// One process's clocks: the host source, the labelled `E` advance, and the installed relay-time baseline. Shared by
/// maintenance and the serving permit.
pub(crate) struct Clocks {
    source: RwLock<Source>,
    /// The labelled elapsed-clock advance (0 unless a `test-hooks` build sets it).
    skew_ms: AtomicI64,
    /// The installed baseline (`T_b`, `E_b`, `β`), or none before R1b installs one.
    baseline: RwLock<Option<Stamp>>,
    /// A host clock reading failed (decision CLOCK-D2): maintenance enters the operator state.
    failed: AtomicBool,
}

impl Default for Clocks {
    fn default() -> Self {
        Clocks {
            source: RwLock::new(Source::Real),
            skew_ms: AtomicI64::new(0),
            baseline: RwLock::new(None),
            failed: AtomicBool::new(false),
        }
    }
}

impl Clocks {
    /// One reading of `E`, `β` and `W` (`E` with the labelled advance). CLOCK-SOL-01: a failed reading latches the
    /// failure, so every later reading (relay time, the permit, maintenance) fails too until a startup resets it,
    /// even after the host clock has recovered.
    pub(crate) fn reading(&self) -> Result<Reading, Error> {
        self.refuse_failed()?;
        let source = self.source.read().map_err(|_| Error::Rejected)?.clone();
        let r = source.reading().inspect_err(|_| {
            self.failed.store(true, Ordering::SeqCst);
        })?;
        let e_ms = r
            .e_ms
            .checked_add(self.skew_ms.load(Ordering::SeqCst))
            .ok_or(Error::Rejected)?;
        Ok(Reading { e_ms, ..r })
    }

    /// The latched host clock failure refuses (CLOCK-SOL-01).
    fn refuse_failed(&self) -> Result<(), Error> {
        if self.failed.load(Ordering::SeqCst) {
            return Err(Error::Rejected);
        }
        Ok(())
    }

    /// Whether a host clock reading has failed since the last startup.
    pub(crate) fn host_failed(&self) -> bool {
        self.failed.load(Ordering::SeqCst)
    }

    /// R0: discard the installed baseline (nothing reads `T` until R1b installs the durable one) and the failure flag.
    pub(crate) fn reset(&self) -> Result<(), Error> {
        *self.baseline.write().map_err(|_| Error::Rejected)? = None;
        self.failed.store(false, Ordering::SeqCst);
        Ok(())
    }

    /// The labelled test relay clock, if one is the source.
    fn overridden(&self) -> Result<Option<crate::Clock>, Error> {
        match &*self.source.read().map_err(|_| Error::Rejected)? {
            #[cfg(feature = "test-hooks")]
            Source::Override(clock) => Ok(Some(clock.clone())),
            _ => Ok(None),
        }
    }

    /// Whether relay time is the labelled test relay clock (then `T_max` is not a proven bound, as before CLOCK).
    pub(crate) fn is_overridden(&self) -> Result<bool, Error> {
        Ok(self.overridden()?.is_some())
    }

    /// A read of relay time: `T = T_b + (E − E_b)`, with `E` read under the baseline's lock. Refused before an
    /// install, or when `E` is from another boot or before the baseline.
    pub(crate) fn relay_time(&self) -> Result<i64, Error> {
        self.refuse_failed()?;
        if let Some(clock) = self.overridden()? {
            return i64::try_from(clock()).map_err(|_| Error::Rejected);
        }
        let guard = self.baseline.read().map_err(|_| Error::Rejected)?;
        let b = guard.ok_or(Error::Disconnected)?;
        let now = self.reading()?;
        at(&b, now)
    }

    /// Relay time at reading `now` (maintenance's cut and `E_verify`, read under the exclusive gate).
    pub(crate) fn relay_time_at(&self, now: Reading) -> Result<i64, Error> {
        self.refuse_failed()?;
        if let Some(clock) = self.overridden()? {
            return i64::try_from(clock()).map_err(|_| Error::Rejected);
        }
        let guard = self.baseline.read().map_err(|_| Error::Rejected)?;
        at(&guard.ok_or(Error::Disconnected)?, now)
    }

    /// The installed baseline.
    pub(crate) fn baseline(&self) -> Result<Stamp, Error> {
        self.baseline
            .read()
            .map_err(|_| Error::Rejected)?
            .ok_or(Error::Disconnected)
    }

    /// Install a baseline that is already durable (accepted 2.1: the R1b startup write or the final transaction).
    pub(crate) fn install(&self, baseline: Stamp) -> Result<(), Error> {
        *self.baseline.write().map_err(|_| Error::Rejected)? = Some(baseline);
        Ok(())
    }

    /// Whether `E` is still before `end` in boot `boot` (the serving permit). A failed reading is not.
    pub(crate) fn before(&self, boot: Boot, end_e_ms: i64) -> bool {
        self.reading()
            .is_ok_and(|now| now.boot == boot && now.e_ms < end_e_ms)
    }

    /// Labelled test fixture: advance `E` by `ms`.
    #[cfg(feature = "test-hooks")]
    pub(crate) fn advance(&self, ms: i64) {
        let _ = self
            .skew_ms
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |v| {
                Some(v.saturating_add(ms))
            });
    }

    /// Labelled test fixture: substitute the source (at startup, before anything reads).
    #[cfg(feature = "test-hooks")]
    pub(crate) fn set_source(&self, source: Source) -> Result<(), Error> {
        *self.source.write().map_err(|_| Error::Rejected)? = source;
        Ok(())
    }
}

/// `T = T_b + (E − E_b)` in the baseline's boot; another boot or an earlier `E` fails closed.
fn at(b: &Stamp, now: Reading) -> Result<i64, Error> {
    if now.boot != b.boot {
        return Err(Error::Disconnected);
    }
    b.relay_time(now.e_ms).map_err(|_| Error::Rejected)
}

/// The bootstrap record's anchor and baseline (`initialize` on an unattached store; CLOCK item 5): a host reading
/// with `T = W`, so the first startup in the same boot uses the same-boot rule and counts no miss.
pub(crate) fn bootstrap_stamp(source: &Source) -> Result<Stamp, Error> {
    #[cfg(feature = "test-hooks")]
    if let Source::Override(clock) = source {
        // The pre-CLOCK record (C5a interpretation 14), for the labelled test relay clock only.
        let t = i64::try_from(clock()).map_err(|_| Error::Rejected)?;
        return Ok(Stamp {
            e_ms: 0,
            boot: Boot([0; 16]),
            w_ms: t,
            t_ms: t,
        });
    }
    let r = source.reading()?;
    Ok(Stamp {
        e_ms: r.e_ms,
        boot: r.boot,
        w_ms: r.w_ms,
        t_ms: r.w_ms,
    })
}

/// Labelled test host (`test-hooks` builds only; decision CLOCK-D3, T2(b)): substitutes `E`, `β` and `W` and keeps
/// the production relay-time path (baseline, high-water step, install after durable, reads). A [`TestHost::new`]
/// host advances only when the test says so, so a suspend is an `E` and `W` advance with no process time passing; a
/// [`TestHost::running`] host also advances both with the process's real time (the Long residual's engine timers).
#[cfg(feature = "test-hooks")]
pub struct TestHost {
    e_ms: AtomicI64,
    w_ms: AtomicI64,
    /// For a running host: the instant its readings started to follow real time.
    origin: Option<std::time::Instant>,
    stall_ms: AtomicI64,
    boot: std::sync::Mutex<[u8; 16]>,
    /// Every reading fails (an unsupported platform or a failed host clock, decision CLOCK-D2).
    failing: AtomicBool,
}

#[cfg(feature = "test-hooks")]
impl TestHost {
    /// The boot identity of every test host until [`TestHost::reboot`], and of the labelled test relay clock.
    pub const BOOT: [u8; 16] = [0x7e; 16];

    /// A host in boot [`TestHost::BOOT`] reading `E = e_ms`, `W = w_ms`.
    pub fn new(e_ms: i64, w_ms: i64) -> Arc<TestHost> {
        Self::with_origin(e_ms, w_ms, None)
    }

    /// A host reading `E = e_ms`, `W = w_ms` now, both then advancing with real time.
    pub fn running(e_ms: i64, w_ms: i64) -> Arc<TestHost> {
        Self::with_origin(e_ms, w_ms, Some(std::time::Instant::now()))
    }

    fn with_origin(e_ms: i64, w_ms: i64, origin: Option<std::time::Instant>) -> Arc<TestHost> {
        Arc::new(TestHost {
            e_ms: AtomicI64::new(e_ms),
            w_ms: AtomicI64::new(w_ms),
            origin,
            stall_ms: AtomicI64::new(0),
            boot: std::sync::Mutex::new(Self::BOOT),
            failing: AtomicBool::new(false),
        })
    }

    /// From now on every reading fails (`true`) or succeeds again (`false`).
    pub fn fail(&self, failing: bool) {
        self.failing.store(failing, Ordering::SeqCst);
    }

    /// Time passes (suspended or not): `E` and `W` both advance by `ms`.
    pub fn advance(&self, ms: i64) {
        self.e_ms.fetch_add(ms, Ordering::SeqCst);
        self.w_ms.fetch_add(ms, Ordering::SeqCst);
    }

    /// Simulate a one-shot suspend immediately after the next primitive elapsed sample.
    pub fn stall_after_elapsed(&self, ms: i64) {
        self.stall_ms.store(ms, Ordering::SeqCst);
    }

    /// A wall-clock step to `w_ms` (forward or backward); `E` is unchanged. Relay time adopts it at the next
    /// durable change only.
    pub fn step_wall(&self, w_ms: i64) {
        self.w_ms
            .store(w_ms.saturating_sub(self.elapsed()), Ordering::SeqCst);
    }

    /// A reboot: a new boot identity, `E` restarting at `e_ms`, and the wall clock at `w_ms`.
    pub fn reboot(&self, boot: [u8; 16], e_ms: i64, w_ms: i64) {
        if let Ok(mut b) = self.boot.lock() {
            *b = boot;
        }
        let real = self.elapsed();
        self.e_ms.store(e_ms.saturating_sub(real), Ordering::SeqCst);
        self.w_ms.store(w_ms.saturating_sub(real), Ordering::SeqCst);
    }

    /// The current `W`.
    pub fn wall(&self) -> i64 {
        self.w_ms
            .load(Ordering::SeqCst)
            .saturating_add(self.elapsed())
    }

    /// Real milliseconds since a running host started (0 for a host that advances only on request).
    fn elapsed(&self) -> i64 {
        self.origin
            .map(|o| i64::try_from(o.elapsed().as_millis()).unwrap_or(i64::MAX))
            .unwrap_or(0)
    }

    fn reading(&self) -> Result<Reading, Error> {
        if self.failing.load(Ordering::SeqCst) {
            return Err(Error::Rejected);
        }
        let boot = self.boot.lock().map_err(|_| Error::Rejected)?;
        sample(
            || {
                let e_ms = self
                    .e_ms
                    .load(Ordering::SeqCst)
                    .saturating_add(self.elapsed());
                let stall = self.stall_ms.swap(0, Ordering::SeqCst);
                if stall > 0 {
                    self.advance(stall);
                }
                Ok(e_ms)
            },
            || Ok(Boot(*boot)),
            || Ok(self.wall()),
        )
    }
}

/// Labelled test view (`test-hooks`): a handle that reads relay time as serving does, from any thread (the Long
/// residual's and the twin's load threads take their send deadlines from it).
#[cfg(feature = "test-hooks")]
#[derive(Clone)]
pub struct RelayTime(pub(crate) Arc<Clocks>);

#[cfg(feature = "test-hooks")]
impl RelayTime {
    pub fn read(&self) -> Result<i64, Error> {
        self.0.relay_time()
    }
}

#[cfg(test)]
mod tests;
