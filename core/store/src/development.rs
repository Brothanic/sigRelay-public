//! V2-STORE-001/002: client-generated PROTO authority, never a wire/enrollment record.
use crate::Error;
use zeroize::Zeroizing;
/// Five seed fields (share, signer, predecessor signer, message, direction), then
/// five random ids (device, share key, auth keyset, predecessor keyset, account).
/// No Debug, Display or equality; secret buffers erase on drop.
pub struct DevelopmentAuthority(pub Zeroizing<[u8; 384]>);
impl DevelopmentAuthority {
    pub fn encode(&self) -> Zeroizing<Vec<u8>> {
        let mut out = Zeroizing::new(b"SRDEVKEY".to_vec());
        out.extend(1u16.to_be_bytes());
        out.extend(self.0.iter());
        out
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != 394 || bytes.get(..10) != Some(b"SRDEVKEY\0\x01") {
            return Err(Error::Rejected);
        }
        Ok(Self(Zeroizing::new(
            bytes
                .get(10..)
                .ok_or(Error::Rejected)?
                .try_into()
                .map_err(|_| Error::Rejected)?,
        )))
    }
}
#[cfg(test)]
mod tests;
