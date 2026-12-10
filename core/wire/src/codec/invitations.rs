//! Retained W cores 1 and 2 have no construction tuple inside their bodies.
use super::{cursor::*, Boundary, Kind};
use crate::Error;
pub(super) fn validate(kind: Kind, c: &mut Cursor<'_>, b: Boundary<'_>) -> Result<(), Error> {
    match kind {
        Kind::RequestSealTarget => {
            c.id()?;
            c.id()?;
            c.initial()?;
            c.take(1216)?;
            c.id()?;
        }
        Kind::InvitationCapability => {
            b.with_environment(c.take(32)?)?;
            c.id()?;
            c.digest()?;
            c.id()?;
            c.initial()?;
            c.hpk()?;
            let issued = c.u64()?;
            let expires = c.u64()?;
            require(
                expires > issued && expires.checked_sub(issued).is_some_and(|v| v <= 604800000),
            )?;
            // V2-REG-001: retained SingleActiveAttempt = 0x8600, registry.rs
            // at 9eaf508^:110; confirmed by M8-023 seam-map 2026-07-30:400.
            require(c.u16()? == 0x8600)?;
            c.id()?;
        }
        _ => return Err(BAD),
    }
    Ok(())
}
