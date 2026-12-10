use crate::boxes::Rejected;
use sha2::{Digest as _, Sha384};
use sigrelay_wire::codec::Core;
#[cfg(any(feature = "client", feature = "relay-login"))]
use sigrelay_wire::codec::{Boundary, Kind};
pub(crate) fn digest(core: &Core<'_>) -> Result<[u8; 48], Rejected> {
    let mut frame =
        zeroize::Zeroizing::new(vec![0; core.body().len().checked_add(28).ok_or(Rejected)?]);
    core.encode_digest_into(&mut frame).map_err(|_| Rejected)?;
    Ok(raw_digest(&frame))
}
pub(crate) fn raw_digest(bytes: &[u8]) -> [u8; 48] {
    Sha384::digest(bytes).into()
}
#[cfg(any(feature = "client", feature = "relay-login"))]
pub(crate) fn object(
    kind: Kind,
    body: &[u8],
    b: Boundary<'_>,
) -> Result<zeroize::Zeroizing<Vec<u8>>, Rejected> {
    let core = Core::decode(kind, body, b).map_err(|_| Rejected)?;
    let mut bytes = zeroize::Zeroizing::new(vec![0; body.len().checked_add(16).ok_or(Rejected)?]);
    core.encode_into(&mut bytes).map_err(|_| Rejected)?;
    Ok(bytes)
}
pub(crate) fn equal(a: &[u8], b: &[u8]) -> bool {
    use subtle::ConstantTimeEq;
    bool::from(a.ct_eq(b))
}
