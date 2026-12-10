//! Closed U3 operation subset. Operations whose object codecs are not implemented
//! yet reject, rather than accepting arbitrary structurally valid entries.
use super::{cursor::*, Boundary, FetchPage, Kind, Object};
use crate::Error;
pub(super) fn request(op: u16, entries: &[u8], count: u16, b: Boundary<'_>) -> Result<(), Error> {
    let mut c = Cursor(entries);
    let expected: &[Kind] = match op {
        0x9100 => &[Kind::Ref],
        0x9101 => &[Kind::LoginProof],
        0x9102 => &[Kind::Ref, Kind::MessageEnvelope],
        0x9103 | 0x9104 | 0x9109 | 0x9110 | 0x9113 => &[Kind::Fetch],
        0x9105 => &[Kind::Cursor],
        0x9106 | 0x910e | 0x9114 => &[Kind::Ref],
        0x910c => &[Kind::Settings],
        0x910d => &[Kind::SinkFlag],
        _ => return Err(BAD),
    };
    require(usize::from(count) == expected.len())?;
    for expected_kind in expected {
        let object = Object::decode_inner(c.bytes(32768)?, b, false)?;
        require(object.core.kind == *expected_kind)?;
        if *expected_kind == Kind::Ref {
            let mut r = Cursor(object.core.body);
            r.take(8)?;
            let expected_ref = match op {
                0x9100 => 0x9607,
                0x9102 => 0x9600,
                0x9106 => 0x9601,
                0x910e => 0x9605,
                0x9114 => 0x9604,
                _ => return Err(BAD),
            };
            require(r.u16()? == expected_ref)?;
        }
    }
    c.finish()
}
pub(super) fn response(op: u16, kinds: &[Kind]) -> Result<(), Error> {
    let expected: &[Kind] = match op {
        0x9100 => &[Kind::LoginChallenge],
        0x9101 | 0x9105 | 0x910c | 0x910d => &[],
        0x9102 => &[Kind::SubmitResult],
        0x9106 => &[Kind::HighWater],
        0x9114 => &[Kind::RouteAssignment],
        0x910e => &[Kind::InvitationCapability, Kind::RequestSealTarget],
        _ => return Err(BAD),
    };
    require(kinds == expected)
}

pub(super) fn fetch_response(op: u16, page: FetchPage<'_>) -> Result<(), Error> {
    match op {
        0x9103 => Ok(()),
        0x9104 => require(page.count() > 0),
        // MAILBOX_FETCH, REQUEST_FETCH and BOOTSTRAP_FETCH need their own
        // response decoders. Established-message pages cannot answer them.
        _ => Err(BAD),
    }
}
