use crate::{registry::J_MAX, Error};

pub(super) const BAD: Error = Error::NonCanonicalEncoding;

/// A checked, borrowed cursor: input lengths never size an allocation.
pub(super) struct Cursor<'a>(pub(super) &'a [u8]);
impl<'a> Cursor<'a> {
    pub(super) fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (head, tail) = self.0.split_at_checked(n).ok_or(BAD)?;
        self.0 = tail;
        Ok(head)
    }
    pub(super) fn u16(&mut self) -> Result<u16, Error> {
        Ok(u16::from_be_bytes(
            self.take(2)?.try_into().map_err(|_| BAD)?,
        ))
    }
    pub(super) fn u32(&mut self) -> Result<u32, Error> {
        Ok(u32::from_be_bytes(
            self.take(4)?.try_into().map_err(|_| BAD)?,
        ))
    }
    pub(super) fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_be_bytes(
            self.take(8)?.try_into().map_err(|_| BAD)?,
        ))
    }
    /// An item index (V2-SCHED-028, V2-ENC-006): at most J_MAX. Intervals and side
    /// slots are separate fields and never take this bound.
    pub(super) fn index(&mut self) -> Result<u64, Error> {
        let value = self.u64()?;
        require(value <= J_MAX)?;
        Ok(value)
    }
    pub(super) fn nonzero(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let value = self.take(n)?;
        require(value.iter().any(|b| *b != 0))?;
        Ok(value)
    }
    pub(super) fn id(&mut self) -> Result<(), Error> {
        self.nonzero(32).map(|_| ())
    }
    pub(super) fn digest(&mut self) -> Result<(), Error> {
        self.nonzero(48).map(|_| ())
    }
    pub(super) fn generation(&mut self) -> Result<(), Error> {
        require(self.u64()? != 0)
    }
    pub(super) fn initial(&mut self) -> Result<(), Error> {
        require(self.u64()? == 1)
    }
    pub(super) fn choice(&mut self, choices: &[u16]) -> Result<u16, Error> {
        let value = self.u16()?;
        require(choices.contains(&value))?;
        Ok(value)
    }
    pub(super) fn opt(&mut self) -> Result<bool, Error> {
        Ok(self.choice(&[1, 2])? == 2)
    }
    pub(super) fn opt_u64(&mut self) -> Result<Option<u64>, Error> {
        if self.opt()? {
            Ok(Some(self.u64()?))
        } else {
            Ok(None)
        }
    }
    pub(super) fn bytes(&mut self, max: usize) -> Result<&'a [u8], Error> {
        let n = usize::try_from(self.u32()?).map_err(|_| BAD)?;
        require(n <= max)?;
        self.take(n)
    }
    pub(super) fn finish(self) -> Result<(), Error> {
        require(self.0.is_empty())
    }
    pub(super) fn hpk(&mut self) -> Result<(), Error> {
        require(self.u16()? == 1)?;
        self.take(32)?;
        require(self.u16()? == 2)?;
        self.take(1952)?;
        Ok(())
    }
    pub(super) fn signature(&mut self) -> Result<(), Error> {
        crate::HybridSignatureSet::parse_exact(self.take(3377)?)?;
        Ok(())
    }
}
pub(super) fn require(value: bool) -> Result<(), Error> {
    if value {
        Ok(())
    } else {
        Err(BAD)
    }
}
pub(super) fn bucket(value: u16) -> Result<usize, Error> {
    match value {
        0x8700 => Ok(256),
        0x8701 => Ok(1024),
        0x8702 => Ok(4096),
        0x8703 => Ok(8192),
        0x8704 => Ok(16384),
        _ => Err(BAD),
    }
}
