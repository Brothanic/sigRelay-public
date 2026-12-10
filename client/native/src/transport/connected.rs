//! Only the connected byte stream changes; rustls and framing stay shared.
use sigrelay_relay_interface::Error;
use std::{
    io::{self, Read, Write},
    net::{Shutdown, SocketAddr, TcpStream},
    time::Duration,
};
/// A read that has started may wait this long for its next bytes.
pub(super) const READ: Duration = Duration::from_secs(60);
pub(super) enum Connected {
    Tcp(TcpStream),
    #[cfg(unix)]
    #[allow(dead_code)] // Android production; UNIX stream tests run on the Mac.
    Unix(std::os::unix::net::UnixStream),
}
impl Connected {
    pub(super) fn tcp(a: &SocketAddr) -> Result<Self, Error> {
        let s = TcpStream::connect_timeout(a, Duration::from_secs(5))
            .map_err(|_| Error::Disconnected)?;
        Ok(Self::Tcp(s))
    }
    pub(super) fn deadlines(&self) -> io::Result<()> {
        self.read_timeout(READ)?;
        match self {
            Self::Tcp(s) => s.set_write_timeout(Some(Duration::from_secs(5))),
            #[cfg(unix)]
            Self::Unix(s) => s.set_write_timeout(Some(Duration::from_secs(5))),
        }
    }
    /// A nonzero read deadline; `deadlines` restores [`READ`].
    pub(super) fn read_timeout(&self, wait: Duration) -> io::Result<()> {
        match self {
            Self::Tcp(s) => s.set_read_timeout(Some(wait)),
            #[cfg(unix)]
            Self::Unix(s) => s.set_read_timeout(Some(wait)),
        }
    }
    pub(super) fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        match self {
            Self::Tcp(s) => s.shutdown(how),
            #[cfg(unix)]
            Self::Unix(s) => s.shutdown(how),
        }
    }
}
impl Read for Connected {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(s) => s.read(b),
            #[cfg(unix)]
            Self::Unix(s) => s.read(b),
        }
    }
}
impl Write for Connected {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(s) => s.write(b),
            #[cfg(unix)]
            Self::Unix(s) => s.write(b),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Tcp(s) => s.flush(),
            #[cfg(unix)]
            Self::Unix(s) => s.flush(),
        }
    }
}
