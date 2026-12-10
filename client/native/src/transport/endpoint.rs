//! Canonical U10 endpoint bytes shared by trust hashing and connection setup.
use sigrelay_relay_interface::Error;
use std::net::{Ipv4Addr, SocketAddr};

#[derive(Clone)]
pub struct SessionEndpoint(Kind);
#[derive(Clone)]
enum Kind {
    Tcp(SocketAddr),
    #[cfg(feature = "proto-network-app")]
    Abstract(String),
}
impl SessionEndpoint {
    pub fn tcp(address: SocketAddr) -> Result<Self, Error> {
        if address.ip() != Ipv4Addr::LOCALHOST || address.port() == 0 {
            return Err(Error::Rejected);
        }
        Ok(Self(Kind::Tcp(address)))
    }
    #[cfg(feature = "proto-network-app")]
    pub fn android_abstract(name: &str) -> Result<Self, Error> {
        if name.len() != 39
            || !name.starts_with("sr-u10-")
            || !name
                .as_bytes()
                .get(7..)
                .ok_or(Error::Rejected)?
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
        {
            return Err(Error::Rejected);
        }
        Ok(Self(Kind::Abstract(name.to_owned())))
    }
    /// Kind tag and exact canonical bytes; lengths use u32 big endian in v2.
    #[cfg(feature = "proto-network")]
    pub(crate) fn canonical(&self) -> (u8, Vec<u8>) {
        match &self.0 {
            Kind::Tcp(a) => {
                let mut b = vec![127, 0, 0, 1];
                b.extend(a.port().to_be_bytes());
                (1, b)
            }
            #[cfg(feature = "proto-network-app")]
            Kind::Abstract(n) => (2, n.as_bytes().to_vec()),
        }
    }
    pub(super) fn connect(&self) -> Result<super::connected::Connected, Error> {
        match &self.0 {
            Kind::Tcp(a) => super::connected::Connected::tcp(a),
            #[cfg(feature = "proto-network-app")]
            Kind::Abstract(n) => {
                #[cfg(target_os = "android")]
                {
                    super::android::connect(n).map(super::connected::Connected::Unix)
                }
                #[cfg(not(target_os = "android"))]
                {
                    let _ = n;
                    Err(Error::Rejected)
                }
            }
        }
    }
}
