//! Suspend-aware Login clock, in nanoseconds. No wall clock or Instant fallback.
//! Linux/Android CLOCK_BOOTTIME includes suspend; Apple CLOCK_MONOTONIC_RAW is
//! mach_continuous_time in nanoseconds; Windows biased interrupt time includes sleep.
use crate::Error;

#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
pub(crate) fn now() -> Result<u64, Error> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let clock = libc::CLOCK_BOOTTIME;
    #[cfg(target_vendor = "apple")]
    let clock = libc::CLOCK_MONOTONIC_RAW;
    let mut value = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: value is an initialized, writable timespec; no pointer escapes.
    if unsafe { libc::clock_gettime(clock, &mut value) } != 0 {
        return Err(Error::Unavailable);
    }
    let seconds = u64::try_from(value.tv_sec).map_err(|_| Error::Unavailable)?;
    let nanos = u64::try_from(value.tv_nsec).map_err(|_| Error::Unavailable)?;
    if nanos >= 1_000_000_000 {
        return Err(Error::Unavailable);
    }
    seconds
        .checked_mul(1_000_000_000)
        .and_then(|v| v.checked_add(nanos))
        .ok_or(Error::Unavailable)
}

#[cfg(target_os = "windows")]
pub(crate) fn now() -> Result<u64, Error> {
    // MSVC documents Mincore; MinGW supplies this API in its realtime contract.
    #[cfg_attr(target_env = "msvc", link(name = "mincore"))]
    #[cfg_attr(
        not(target_env = "msvc"),
        link(name = "api-ms-win-core-realtime-l1-1-1")
    )]
    extern "system" {
        #[link_name = "QueryInterruptTimePrecise"]
        fn query_interrupt_time_precise(time: *mut u64);
    }
    let mut ticks = 0;
    // SAFETY: Windows writes one u64 to this live, aligned local variable.
    unsafe { query_interrupt_time_precise(&mut ticks) };
    ticks.checked_mul(100).ok_or(Error::Unavailable)
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "android",
    target_vendor = "apple",
    target_os = "windows"
)))]
pub(crate) fn now() -> Result<u64, Error> {
    // No proven suspend-aware source: refuse Login rather than extend a budget.
    Err(Error::Unavailable)
}
