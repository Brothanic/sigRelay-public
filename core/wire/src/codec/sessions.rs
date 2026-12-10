//! V2-WIRE-015. Secret-bearing bodies have no Debug/Display/PartialEq API.
use super::{cursor::*, Boundary, Kind};
use crate::Error;

fn environment(c: &mut Cursor<'_>, boundary: Boundary<'_>) -> Result<(), Error> {
    boundary.with_environment(c.take(32)?)
}
fn challenge_header(c: &mut Cursor<'_>, boundary: Boundary<'_>) -> Result<(), Error> {
    environment(c, boundary)?;
    c.id()?;
    c.id()?;
    c.id()?;
    c.generation()?;
    c.u64()?;
    Ok(())
}
pub(super) fn validate(
    kind: Kind,
    c: &mut Cursor<'_>,
    boundary: Boundary<'_>,
) -> Result<(), Error> {
    boundary.validate(c.take(8)?)?;
    match kind {
        Kind::DeviceRotationCore | Kind::DeviceRotationCert => {
            c.id()?;
            let old = c.u64()?;
            let new = c.u64()?;
            require(old > 0 && old.checked_add(1) == Some(new))?;
            require(c.u64()? == new)?;
            c.id()?;
            c.take(1216)?;
            c.id()?;
            c.hpk()?;
            c.u64()?;
            if c.opt()? {
                c.digest()?;
            }
            if kind == Kind::DeviceRotationCert {
                c.signature()?;
                c.signature()?;
                c.digest()?;
            }
            Ok(())
        }
        Kind::LoginChallengeHeader => challenge_header(c, boundary),
        Kind::LoginSharePlaintext => {
            c.id()?;
            c.take(32)?;
            Ok(())
        }
        // A.14a (A6): the header without share_key_id and share_generation, so the
        // transmitted challenge names no share key (V2-RELAY-013). Body exactly 1,336.
        Kind::LoginChallenge => {
            environment(c, boundary)?;
            c.id()?;
            c.id()?;
            c.u64()?;
            c.take(1224)?;
            Ok(())
        }
        Kind::LoginProofCore | Kind::LoginProof => {
            environment(c, boundary)?;
            c.id()?;
            c.id()?;
            c.generation()?;
            c.u64()?;
            c.take(32)?;
            c.take(32)?;
            if kind == Kind::LoginProof {
                c.signature()?;
                c.digest()?;
            }
            Ok(())
        }
        _ => Err(BAD),
    }
}
