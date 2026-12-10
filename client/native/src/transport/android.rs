//! Android abstract socket and peer UID adapter. AF_UNIX connect completes or
//! fails immediately (including EAGAIN for a full backlog); poll is kept only as
//! a guard for EINPROGRESS, with a five-second deadline.
//! UID 2000 is the required non-root adbd policy, pending S23 app qualification.
//! Never learn/accept a UID from the live socket, and never log credentials.
use sigrelay_relay_interface::Error;
use std::{
    io, mem,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::net::UnixStream,
    },
    time::{Duration, Instant},
};

pub(super) fn connect(name: &str) -> Result<UnixStream, Error> {
    // SAFETY: socket creates a fresh descriptor, transferred exactly once to OwnedFd.
    let raw = unsafe {
        libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            0,
        )
    };
    if raw < 0 {
        return Err(Error::Disconnected);
    }
    // SAFETY: raw is a newly created valid descriptor with exactly one owner.
    let fd = unsafe { OwnedFd::from_raw_fd(raw) };
    // SAFETY: zero is a valid initial sockaddr_un; all fields passed to the kernel
    // are initialized. Length includes the initial NUL and exact name, no padding.
    let mut address: libc::sockaddr_un = unsafe { mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (dst, src) in address.sun_path.iter_mut().skip(1).zip(name.bytes()) {
        *dst = src as libc::c_char;
    }
    let len = mem::offset_of!(libc::sockaddr_un, sun_path)
        .checked_add(1)
        .and_then(|n| n.checked_add(name.len()))
        .ok_or(Error::Rejected)?;
    let len = libc::socklen_t::try_from(len).map_err(|_| Error::Rejected)?;
    // SAFETY: address is initialized and len covers only its exact family/name bytes;
    // the owned descriptor remains live for the call.
    let result = unsafe {
        libc::connect(
            fd.as_raw_fd(),
            (&address as *const libc::sockaddr_un).cast(),
            len,
        )
    };
    if result != 0 {
        if io::Error::last_os_error().raw_os_error() != Some(libc::EINPROGRESS) {
            return Err(Error::Disconnected);
        }
        wait_ready(&fd)?;
    }
    check_peer(&fd)?;
    let stream = UnixStream::from(fd);
    stream
        .set_nonblocking(false)
        .map_err(|_| Error::Disconnected)?;
    Ok(stream)
}
fn wait_ready(fd: &OwnedFd) -> Result<(), Error> {
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(5))
        .ok_or(Error::Disconnected)?;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Error::Disconnected);
        }
        let mut p = libc::pollfd {
            fd: fd.as_raw_fd(),
            events: libc::POLLOUT,
            revents: 0,
        };
        let ms = i32::try_from(left.as_millis().max(1)).map_err(|_| Error::Disconnected)?;
        // SAFETY: p is a valid writable pollfd for one element; fd stays owned.
        let n = unsafe { libc::poll(&mut p, 1, ms) };
        if n < 0 && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
            continue;
        }
        if n <= 0 {
            return Err(Error::Disconnected);
        }
        let mut error: libc::c_int = 0;
        let mut size = mem::size_of_val(&error) as libc::socklen_t;
        // SAFETY: error and size are initialized writable objects of the advertised size;
        // fd remains owned and the kernel cannot write beyond that size.
        let rc = unsafe {
            libc::getsockopt(
                fd.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                (&mut error as *mut libc::c_int).cast(),
                &mut size,
            )
        };
        if rc != 0 || size as usize != mem::size_of_val(&error) || error != 0 {
            return Err(Error::Disconnected);
        }
        break;
    }
    Ok(())
}
fn check_peer(fd: &OwnedFd) -> Result<(), Error> {
    // SAFETY: kernel writes only into a correctly sized initialized ucred.
    let mut peer: libc::ucred = unsafe { mem::zeroed() };
    let mut size = mem::size_of_val(&peer) as libc::socklen_t;
    // SAFETY: peer and size are initialized writable objects of the advertised size;
    // fd remains owned and the returned size is validated below.
    let rc = unsafe {
        libc::getsockopt(
            fd.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&mut peer as *mut libc::ucred).cast(),
            &mut size,
        )
    };
    if rc != 0 || size as usize != mem::size_of_val(&peer) || peer.uid != 2000 {
        return Err(Error::Rejected);
    }
    Ok(())
}
