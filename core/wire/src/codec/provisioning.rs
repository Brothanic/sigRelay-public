//! A.12a is hash-only. Structural validity does not establish ceremony acceptance.
use super::{cursor::*, Boundary};
use crate::Error;
pub(super) fn validate(c: &mut Cursor<'_>, b: Boundary<'_>) -> Result<(), Error> {
    b.validate(c.take(8)?)?;
    c.id()?;
    c.initial()?;
    c.digest()?;
    c.digest()?;
    for _ in 0..2 {
        c.id()?;
        c.initial()?;
        c.digest()?;
    }
    let predecessor = c.opt()?;
    if predecessor {
        c.digest()?;
    }
    require((c.u64()? != 0) == predecessor)?;
    c.id()?;
    c.digest()?;
    Ok(())
}
