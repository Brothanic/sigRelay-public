//! V2-WIRE-017/018. Context-dependent option rules are checked by page/submission validators.
use super::{cursor::*, Boundary, Kind};
use crate::Error;

pub(super) fn validate(
    kind: Kind,
    c: &mut Cursor<'_>,
    boundary: Boundary<'_>,
) -> Result<(), Error> {
    boundary.validate(c.take(8)?)?;
    match kind {
        Kind::ReleaseMarker => {
            c.id()?;
            require(c.u64()? > 0)?;
            c.choice(&[0x9010, 0x9011, 0x9012, 0x9013])?;
            c.choice(&[0x8200, 0x8201])?;
            c.digest()?;
            c.u64()?;
            c.u64()?;
        }
        Kind::Ref => {
            c.choice(&[
                0x9600, 0x9601, 0x9602, 0x9603, 0x9604, 0x9605, 0x9606, 0x9607,
            ])?;
            c.id()?;
        }
        Kind::SubmitResult => {
            let status = c.choice(&[0x9201, 0x9202, 0x9203, 0x9204])?;
            let seq = c.opt_u64()?;
            let ordinal = c.opt_u64()?;
            let marker = c.opt_u64()?;
            require(seq.is_some() == (status == 0x9201))?;
            require(ordinal.is_some() == (status == 0x9201 && boundary.relationship_route))?;
            require(seq.is_none_or(|v| v > 0) && ordinal.is_none_or(|v| v > 0))?;
            validate_submit_marker(status, marker)?;
        }
        Kind::Fetch => {
            c.id()?;
            c.u64()?;
            require((1..=64).contains(&c.u16()?))?;
            require(c.u32()? <= 60000)?;
        }
        Kind::PageHeader => {
            c.id()?;
            c.u64()?;
            require(c.u16()? <= 64)?;
            c.choice(&[1, 2])?;
        }
        Kind::SequencedEntry => {
            require(c.u64()? > 0)?;
            let ordinal = c.opt_u64()?;
            require(ordinal.is_some() == boundary.next_entry_is_envelope)?;
            // A9: the ordered disposition checks the present ordinal's numeric value.
            c.u64()?;
        }
        Kind::Upload => upload(c)?,
        Kind::UploadResult => {
            c.choice(&[0x9200, 0x9205])?;
            c.u64()?;
        }
        Kind::HighWater => {
            c.id()?;
            for _ in 0..5 {
                c.u64()?;
            }
        }
        Kind::Cursor => {
            c.id()?;
            c.u64()?;
            c.u64()?;
        }
        Kind::Settings => {
            c.choice(&[1, 3, 7, 14, 30])?;
        }
        Kind::SinkFlag => {
            c.id()?;
            c.choice(&[0x9710, 0x9711])?;
        }
        Kind::RouteAssignment => {
            c.id()?;
            c.id()?;
        }
        Kind::PskId => {
            c.id()?;
            c.u64()?;
            c.u64()?;
        }
        Kind::KdfInfo => {
            let purpose = c.choice(&[
                0x9400, 0x9401, 0x9402, 0x9403, 0x9404, 0x9405, 0x9406, 0x9407, 0x9408, 0x9409,
                0x940a,
            ])?;
            c.id()?;
            c.u64()?;
            c.u64()?;
            require(
                c.u16()?
                    == if purpose == 0x9407 || purpose == 0x9408 {
                        64
                    } else if purpose == 0x9409 {
                        8
                    } else {
                        32
                    },
            )?;
        }
        _ => return Err(BAD),
    }
    Ok(())
}
fn upload(c: &mut Cursor<'_>) -> Result<(), Error> {
    c.id()?;
    let expected = c.u64()?;
    require(c.u64()? == expected.checked_add(1).ok_or(BAD)?)?;
    let count = c.u16()?;
    require(count <= 128)?;
    for _ in 0..count {
        c.digest()?;
        let mode = c.choice(&[0x9700, 0x9701, 0x9702])?;
        let release = c.opt_u64()?;
        // V2-RELAY-032 / V2-SCHED-020: signed not_before or decoy timer governs
        // SCHEDULED/STOCK. Only IMMEDIATE carries the unsigned requested time.
        require(release.is_some() == (mode == 0x9702))?;
    }
    Ok(())
}

fn validate_submit_marker(status: u16, marker: Option<u64>) -> Result<(), Error> {
    require(marker.is_some() == (status == 0x9202) && marker.is_none_or(|v| v > 0))
}
