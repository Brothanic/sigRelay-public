#![deny(unsafe_op_in_unsafe_fn)]
//! META042 CLOCK (decision CLOCK-D1): the host clock source of the relay's clock contract (accepted design 2.1).
//!
//! - `E`, [`elapsed_ms`]: a monotonic clock that keeps counting while the host is suspended, comparable across
//!   processes within one boot. Linux `CLOCK_BOOTTIME`; macOS `CLOCK_MONOTONIC`, which counts sleep. (Rust's
//!   `Instant` uses `CLOCK_MONOTONIC` on Linux and `CLOCK_UPTIME_RAW` on macOS; both stop during suspend.)
//! - `β`, [`boot_id`]: the host's boot identity. Linux `/proc/sys/kernel/random/boot_id`, read as a file; macOS
//!   `sysctlbyname("kern.bootsessionuuid")`.
//!
//! This crate holds the relay's only `unsafe` code: two `clock_gettime` calls and one `sysctlbyname` call. Every other
//! target returns [`Error::Unsupported`], and the relay then fails closed (decision CLOCK-D2). There is no fallback.

/// A host clock failure. Fixed values only: no OS text, path or number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// This target has no supported suspend-counting clock or boot identity (decision CLOCK-D2).
    Unsupported,
    /// The clock call failed or returned a value out of range.
    Clock,
    /// The boot identity could not be read, or is not a well-formed non-nil UUID.
    BootId,
}

/// `E` in milliseconds since the host booted, counting suspend.
pub fn elapsed_ms() -> Result<i64, Error> {
    let (secs, nanos) = sys::elapsed()?;
    to_ms(secs, nanos)
}

/// `β`: the 16 bytes of this boot's identity (never all zero, which the relay reserves for "no boot observed").
pub fn boot_id() -> Result<[u8; 16], Error> {
    parse_uuid(&sys::boot_text()?)
}

/// A `timespec` reading in whole milliseconds.
fn to_ms(secs: i64, nanos: i64) -> Result<i64, Error> {
    if secs < 0 || !(0..1_000_000_000).contains(&nanos) {
        return Err(Error::Clock);
    }
    secs.checked_mul(1_000)
        .and_then(|ms| ms.checked_add(nanos.checked_div(1_000_000)?))
        .ok_or(Error::Clock)
}

/// Parse a hyphenated UUID (`8-4-4-4-12` hex digits, either case), with at most one trailing newline.
fn parse_uuid(text: &[u8]) -> Result<[u8; 16], Error> {
    let text = text.strip_suffix(b"\n").unwrap_or(text);
    if text.len() != 36 {
        return Err(Error::BootId);
    }
    let mut nibbles = Vec::with_capacity(32);
    for (i, &b) in text.iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return Err(Error::BootId);
            }
            continue;
        }
        let digit = char::from(b).to_digit(16).ok_or(Error::BootId)?;
        nibbles.push(u8::try_from(digit).map_err(|_| Error::BootId)?);
    }
    let mut out = [0u8; 16];
    if nibbles.len() != 32 {
        return Err(Error::BootId);
    }
    for (o, pair) in out.iter_mut().zip(nibbles.chunks_exact(2)) {
        let [hi, lo] = *pair else {
            return Err(Error::BootId);
        };
        *o = hi.checked_mul(16).ok_or(Error::BootId)? | lo;
    }
    if out == [0u8; 16] {
        return Err(Error::BootId);
    }
    Ok(out)
}

/// One `clock_gettime` reading as (seconds, nanoseconds).
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn clock(id: libc::clockid_t) -> Result<(i64, i64), Error> {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `ts` is a live, aligned, writable `timespec` owned by this frame for the whole call. clock_gettime
    // writes only that struct and keeps no pointer to it. `id` is a clock constant this target's libc defines.
    let rc = unsafe { libc::clock_gettime(id, &mut ts) };
    if rc != 0 {
        return Err(Error::Clock);
    }
    Ok((ts.tv_sec, ts.tv_nsec))
}

#[cfg(target_os = "linux")]
mod sys {
    use super::Error;
    use std::io::Read;

    pub(super) fn elapsed() -> Result<(i64, i64), Error> {
        super::clock(libc::CLOCK_BOOTTIME)
    }

    /// The boot id file holds 36 characters and a newline; at most 64 bytes are read.
    pub(super) fn boot_text() -> Result<Vec<u8>, Error> {
        let file =
            std::fs::File::open("/proc/sys/kernel/random/boot_id").map_err(|_| Error::BootId)?;
        let mut out = Vec::with_capacity(64);
        file.take(64)
            .read_to_end(&mut out)
            .map_err(|_| Error::BootId)?;
        Ok(out)
    }
}

#[cfg(target_os = "macos")]
mod sys {
    use super::Error;

    pub(super) fn elapsed() -> Result<(i64, i64), Error> {
        super::clock(libc::CLOCK_MONOTONIC)
    }

    /// `kern.bootsessionuuid`: a NUL-terminated UUID string (37 bytes) in a 64-byte buffer.
    pub(super) fn boot_text() -> Result<Vec<u8>, Error> {
        const NAME: &[u8] = b"kern.bootsessionuuid\0";
        let mut buf = [0u8; 64];
        let mut len: libc::size_t = buf.len();
        // SAFETY: NAME is a static NUL-terminated C string. `buf` is a live writable buffer of `len` bytes, and `len`
        // is a live `size_t` holding that capacity. sysctlbyname writes at most `len` bytes into `buf`, stores the
        // length written in `len`, and keeps neither pointer. A null `newp` with `newlen` 0 makes the call read-only.
        let rc = unsafe {
            libc::sysctlbyname(
                NAME.as_ptr().cast(),
                buf.as_mut_ptr().cast(),
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc != 0 {
            return Err(Error::BootId);
        }
        let got = buf.get(..len).ok_or(Error::BootId)?;
        Ok(got.strip_suffix(&[0]).unwrap_or(got).to_vec())
    }
}

/// Every other target: no suspend-counting clock or boot identity is provided (decision CLOCK-D2: fail closed).
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod sys {
    use super::Error;

    pub(super) fn elapsed() -> Result<(i64, i64), Error> {
        Err(Error::Unsupported)
    }

    pub(super) fn boot_text() -> Result<Vec<u8>, Error> {
        Err(Error::Unsupported)
    }
}

#[cfg(test)]
mod tests;
