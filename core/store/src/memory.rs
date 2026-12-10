//! Test-only backend: serializes across every commit/load, so restart tests use
//! the actual format instead of retaining an aliased in-memory object graph.
use super::*;
pub struct InMemory {
    bytes: Zeroizing<Vec<u8>>,
    fail_next: bool,
}
impl InMemory {
    pub fn new(s: Snapshot) -> Result<Self, Error> {
        Ok(Self {
            bytes: encode(&s)?,
            fail_next: false,
        })
    }
    pub fn fail_next_commit(&mut self) {
        self.fail_next = true;
    }
    pub fn restart(&self) -> Result<Self, Error> {
        Self::new(self.load()?)
    }
}
impl Store for InMemory {
    fn load(&self) -> Result<Snapshot, Error> {
        decode(&self.bytes)
    }
    fn commit(&mut self, expected_revision: u64, mut next: Snapshot) -> Result<u64, Error> {
        if self.fail_next {
            self.fail_next = false;
            return Err(Error::Unavailable);
        }
        let old = self.load()?;
        if old.revision != expected_revision {
            return Err(Error::Stale);
        }
        validate_successor(&old, &next)?;
        next.revision = expected_revision.checked_add(1).ok_or(Error::Rejected)?;
        let bytes = encode(&next)?;
        self.bytes = bytes;
        Ok(next.revision)
    }
}
