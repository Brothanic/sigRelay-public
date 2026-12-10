//! CAPABILITY_FETCH result validation. The host supplies its outstanding request
//! id and imported pointer; transport and relay lifecycle policy are separate.
use sigrelay_crypto::invitation::{self, Pointer, Verified};
use sigrelay_store::boundary;
use sigrelay_wire::codec::{Kind, Object};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FetchError {
    Integrity,
    TryLater,
    Miss,
    Expired,
    Rejected,
}
impl FetchError {
    pub const fn message(self) -> Option<&'static str> {
        match self {
            Self::TryLater => None,
            _ => Some(
                "Invitation not found. It may have expired. Ask the person who shared it to send you a new one.",
            ),
        }
    }
    pub const fn clock_hint(self) -> Option<&'static str> {
        match self {
            Self::Expired => {
                Some("If your phone's date and time are wrong, correct them and try again.")
            }
            _ => None,
        }
    }
}
fn integer<const N: usize>(bytes: &[u8]) -> Result<[u8; N], FetchError> {
    bytes.try_into().map_err(|_| FetchError::Integrity)
}
fn entry<'a>(rest: &mut &'a [u8]) -> Result<&'a [u8], FetchError> {
    let (prefix, bytes) = rest.split_at_checked(4).ok_or(FetchError::Integrity)?;
    let length =
        usize::try_from(u32::from_be_bytes(integer(prefix)?)).map_err(|_| FetchError::Integrity)?;
    let (value, tail) = bytes
        .split_at_checked(length)
        .ok_or(FetchError::Integrity)?;
    *rest = tail;
    Ok(value)
}
pub fn fetched<'a>(
    response: &'a [u8],
    request_id: &[u8; 32],
    pointer: &Pointer,
    clock: u64,
) -> Result<Verified<'a>, FetchError> {
    let b = boundary();
    let object = Object::decode(response, b).map_err(|_| FetchError::Integrity)?;
    if object.core().kind() != Kind::RelayResponse {
        return Err(FetchError::Integrity);
    }
    object
        .validate_response_for(0x910e, b)
        .map_err(|_| FetchError::Integrity)?;
    let body = object.core().body();
    if body.get(40..72) != Some(request_id.as_slice()) {
        return Err(FetchError::Integrity);
    }
    let status = u16::from_be_bytes(integer(body.get(72..74).ok_or(FetchError::Integrity)?)?);
    match status {
        0x9204 => return Err(FetchError::Miss),
        0x9203 => return Err(FetchError::TryLater),
        0x9200 => (),
        _ => return Err(FetchError::Integrity),
    }
    let mut rest = body.get(76..).ok_or(FetchError::Integrity)?;
    let capability = entry(&mut rest)?;
    let target = entry(&mut rest)?;
    if !rest.is_empty() {
        return Err(FetchError::Integrity);
    }
    invitation::verify(capability, target, pointer, clock, b).map_err(|error| match error {
        invitation::VerifyError::Integrity => FetchError::Integrity,
        invitation::VerifyError::Expired => FetchError::Expired,
    })
}
