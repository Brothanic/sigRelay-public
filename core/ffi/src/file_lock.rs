//! Narrow OS adapter in the existing unsafe boundary (V2-STORE-002/003).
//! Used on all Unix targets, including Android where Rust 1.95 std locks fail.
use std::{fs::File, io, os::fd::AsRawFd};

/// An operation-scoped lock. The owned descriptor is not exposed or cloned.
/// Never unlink its inode while any store process can use it.
#[must_use = "keep the guard alive for the entire storage operation"]
pub struct ExclusiveLock(File);

/// Take a nonblocking exclusive flock. Contention is ErrorKind::WouldBlock;
/// other OS errors stay distinguishable without exposing file contents.
/// There is no unsupported/no-lock path.
pub fn try_lock_exclusive(file: File) -> io::Result<ExclusiveLock> {
    // SAFETY: File owns a live fd for this call; flock does not retain a pointer,
    // mutate Rust memory or close the fd. Constant flags request an exclusive,
    // nonblocking lock. No ownership transfer occurs.
    let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if result == 0 {
        Ok(ExclusiveLock(file))
    } else {
        Err(io::Error::last_os_error())
    }
}

impl Drop for ExclusiveLock {
    fn drop(&mut self) {
        // Closing only our fd is insufficient: a concurrent fork may have
        // inherited the open file description until exec closes it. Explicitly
        // unlock that description so a completed operation cannot stay busy.
        loop {
            // SAFETY: the guard still owns this live fd; LOCK_UN only releases
            // the advisory lock, without closing the fd or accessing memory.
            let result = unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_UN) };
            if result == 0 || io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                break;
            }
        }
        // File closes next. Any other unlock failure remains fail-closed if an
        // inherited descriptor survives; Drop cannot report an OS error.
    }
}
