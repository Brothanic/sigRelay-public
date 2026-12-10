//! Fixed bootstrap/public bindings used by locally provisioned PROTO fixtures.
use super::{cursor::*, Boundary, Kind};
use crate::Error;

pub(super) fn validate(kind: Kind, c: &mut Cursor<'_>, b: Boundary<'_>) -> Result<(), Error> {
    b.validate(c.take(8)?)?;
    match kind {
        Kind::PreludeSeed => {
            c.id()?;
            c.id()?;
        }
        Kind::Prelude => {
            c.id()?;
            c.id()?;
            c.digest()?;
            c.digest()?;
        }
        Kind::BootstrapInstance => instance(c)?,
        Kind::ReplyPublicKey => {
            c.id()?;
            c.id()?;
            c.initial()?;
            c.take(1216)?;
            c.id()?;
        }
        Kind::PublicKeyMaterial => {
            let material = c.choice(&[0x8a00, 0x8a01])?;
            c.id()?;
            c.generation()?;
            let expected = if material == 0x8a00 { 1216 } else { 1988 };
            require(c.u32()? == expected)?;
            if material == 0x8a00 {
                c.take(1216)?;
            } else {
                c.hpk()?;
            }
        }
        Kind::ResponderSeed => {
            c.id()?;
            c.id()?;
            c.id()?;
            c.id()?;
            c.initial()?;
            c.hpk()?;
            c.id()?;
            c.id()?;
            c.initial()?;
            c.hpk()?;
            require(c.u16()? == 0x8101)?;
            c.id()?;
            c.initial()?;
            c.take(1216)?;
            c.id()?;
        }
        Kind::BootstrapContributionPlaintext => {
            c.id()?;
            c.choice(&[0x8200, 0x8201])?;
            c.take(32)?;
        }
        Kind::BootstrapContributionHeader => {
            c.id()?;
            c.choice(&[0x8200, 0x8201])?;
            c.id()?;
            c.id()?;
        }
        // A.22: interval, then the item index (at most J_max, V2-SCHED-028).
        Kind::ContributionPlaintext => {
            c.id()?;
            c.u64()?;
            c.index()?;
            c.take(32)?;
        }
        // A.22: interval, index (at most J_max), then the separate target_side_slot.
        Kind::ContributionHeader => {
            c.id()?;
            c.choice(&[0x8200, 0x8201])?;
            c.u64()?;
            c.index()?;
            c.u64()?;
            c.id()?;
            c.id()?;
        }
        Kind::ReleaseItemCore | Kind::ReleaseItem => {
            bootstrap_item(c)?;
            if kind == Kind::ReleaseItem {
                c.signature()?;
                c.digest()?;
            }
        }
        _ => return Err(BAD),
    }
    Ok(())
}
fn instance(c: &mut Cursor<'_>) -> Result<(), Error> {
    c.id()?;
    let p0 = c.choice(&[0x8100, 0x8101])?;
    let n0 = c.nonzero(32)?;
    let d0 = c.nonzero(48)?;
    let p1 = c.choice(&[0x8100, 0x8101])?;
    let n1 = c.nonzero(32)?;
    let d1 = c.nonzero(48)?;
    require(p0 != p1 && n0 != n1 && d0 != d1)?;
    require(n0.iter().chain(d0).cmp(n1.iter().chain(d1)).is_lt())?;
    c.digest()?;
    c.digest()?;
    Ok(())
}
fn bootstrap_item(c: &mut Cursor<'_>) -> Result<(), Error> {
    // U2 supports the fixed bootstrap item needed by PROTO, not schedule execution.
    c.id()?;
    c.choice(&[0x8200, 0x8201])?;
    require(c.u16()? == 0x9000)?;
    require(c.u64()? == 0 && c.u64()? == 0)?;
    c.u64()?;
    require(!c.opt()?)?;
    c.generation()?;
    c.id()?;
    c.take(1216)?;
    for _ in 0..3 {
        c.digest()?;
    }
    require(!c.opt()? && !c.opt()? && !c.opt()?)?;
    c.id()?;
    Ok(())
}
