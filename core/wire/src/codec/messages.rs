//! V2-WIRE-005..008, V2-MSG-020/021. Crypto verification belongs to the caller.
use super::{cursor::*, Boundary};
use crate::Error;

pub(super) fn header(c: &mut Cursor<'_>, boundary: Boundary<'_>) -> Result<usize, Error> {
    boundary.validate(c.take(8)?)?;
    c.id()?;
    c.choice(&[0x8300, 0x8301])?;
    c.digest()?;
    require(c.u16()? <= 3)?;
    c.id()?;
    c.u64()?;
    c.u64()?;
    c.generation()?;
    c.id()?;
    c.id()?;
    c.u64()?;
    require(c.u16()? == 0x8001)?;
    bucket(c.u16()?)
}
pub(super) fn envelope(c: &mut Cursor<'_>, boundary: Boundary<'_>) -> Result<(), Error> {
    let bucket = header(c, boundary)?;
    c.take(1120)?;
    // A.6: 60 body + 16 prefix + 16 AEAD tag.
    let ciphertext = c.bytes(16476)?;
    require(ciphertext.len() == bucket.checked_add(92).ok_or(BAD)?)?;
    c.digest()
}
pub(super) fn content(c: &mut Cursor<'_>, boundary: Boundary<'_>) -> Result<(), Error> {
    boundary.validate(c.take(8)?)?;
    let is_reference = match c.u16()? {
        0x8000 => false,
        0x8001 if cfg!(feature = "v2-dev-2-proto") => true, // V2-LC-005
        _ => return Err(BAD),
    };
    c.id()?;
    c.u64()?;
    let length = usize::try_from(c.u32()?).map_err(|_| BAD)?;
    let size = bucket(c.u16()?)?;
    let padded = c.bytes(16384)?;
    require(padded.len() == size && length > 0 && length <= size)?;
    let minimal = [256, 1024, 4096, 8192, 16384]
        .into_iter()
        .find(|n| *n >= length);
    require(minimal == Some(size))?;
    let (payload, padding) = padded.split_at_checked(length).ok_or(BAD)?;
    require(padding.iter().all(|b| *b == 0))?;
    if is_reference {
        large_content_ref(payload, boundary)
    } else {
        core::str::from_utf8(payload).map_err(|_| Error::InvalidUtf8)?;
        Ok(())
    }
}

// A.6 carries exactly the A.18 body, including its tuple.
fn large_content_ref(payload: &[u8], boundary: Boundary<'_>) -> Result<(), Error> {
    const CHUNK_SIZE: u32 = 65_536;

    let mut c = Cursor(payload);
    boundary.validate(c.take(8)?)?;
    c.choice(&[0x9020, 0x9021, 0x9022])?;
    c.id()?;
    c.take(32)?; // Content key
    c.digest()?;
    let length = c.u64()?;
    require(length > 0)?;
    require(c.u32()? == CHUNK_SIZE)?;
    require(u64::from(c.u32()?) == length.div_ceil(u64::from(CHUNK_SIZE)))?;

    let mut names = c.bytes(127)?.splitn(2, |&octet| octet == b'/');
    let valid_type = names.next().is_some_and(restricted_name);
    let valid_subtype = names.next().is_some_and(restricted_name);
    require(valid_type && valid_subtype)?;
    if c.opt()? {
        core::str::from_utf8(c.bytes(255)?).map_err(|_| Error::InvalidUtf8)?;
    }
    c.finish()
}

// V2-LC-007: lower-case RFC 6838 restricted-name.
fn restricted_name(name: &[u8]) -> bool {
    let Some((&first, rest)) = name.split_first() else {
        return false;
    };
    let alphanumeric = |octet: u8| octet.is_ascii_lowercase() || octet.is_ascii_digit();
    alphanumeric(first)
        && rest
            .iter()
            .all(|&octet| alphanumeric(octet) || b"!#$&-^_.+".contains(&octet))
}
