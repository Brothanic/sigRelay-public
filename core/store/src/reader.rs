use crate::Error;

pub(crate) struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    pub(crate) fn new(input: &'a [u8]) -> Self {
        Self(input)
    }
    pub(crate) fn remaining(&self) -> &'a [u8] {
        self.0
    }
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (a, b) = self.0.split_at_checked(n).ok_or(Error::Rejected)?;
        self.0 = b;
        Ok(a)
    }
    pub(crate) fn array<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        self.take(N)?.try_into().map_err(|_| Error::Rejected)
    }
    pub(crate) fn u16(&mut self) -> Result<u16, Error> {
        Ok(u16::from_be_bytes(self.array()?))
    }
    pub(crate) fn u64(&mut self) -> Result<u64, Error> {
        Ok(u64::from_be_bytes(self.array()?))
    }
    pub(crate) fn count(&mut self, max: usize, min_width: usize) -> Result<usize, Error> {
        let n = usize::try_from(u32::from_be_bytes(self.array()?)).map_err(|_| Error::Rejected)?;
        if n > max || n.checked_mul(min_width).is_none_or(|m| m > self.0.len()) {
            return Err(Error::Rejected);
        }
        Ok(n)
    }
    pub(crate) fn blob(&mut self, max: usize) -> Result<&'a [u8], Error> {
        let n = self.count(max, 1)?;
        self.take(n)
    }
}
