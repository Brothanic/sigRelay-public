//! Settle steps 3-5 for one log (§1.10, §1.12, §1.14), and the authenticated segment boundaries
//! they and the `e` rollover share. Nothing destructive happens before [`Log::trim`].
use super::{frame, meta_len, read_error, Error, Head, Log, SEGMENT_HEADER};
use crate::fs::{Fs, FsError};

impl Log {
    /// The segment of leaf entry `index`, bound-checked but not authenticated.
    fn segment_of<F: Fs>(&self, fs: &F, head: &Head, index: u64) -> Result<u32, Error> {
        Ok(self.entry(fs, head, index)?.segment)
    }
    /// The last leaf in `segment`, by binary search over the leaf entries in
    /// [`first_live_index`, n). The result is unauthenticated: [`Log::sealed_end`] verifies it.
    pub(super) fn last_leaf_of<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        segment: u32,
    ) -> Result<u64, Error> {
        let mut lo = head.first_live_index;
        let mut hi = head.n;
        if lo >= hi || self.segment_of(fs, head, lo)? > segment {
            return Err(Error::Corrupt);
        }
        // Invariant: segment(lo) <= segment, and every leaf at or after hi is in a later segment.
        while hi.checked_sub(lo).ok_or(Error::Corrupt)? > 1 {
            let half = hi
                .checked_sub(lo)
                .and_then(|d| d.checked_div(2))
                .ok_or(Error::Corrupt)?;
            let mid = lo.checked_add(half).ok_or(Error::Corrupt)?;
            if self.segment_of(fs, head, mid)? <= segment {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if self.segment_of(fs, head, lo)? != segment {
            return Err(Error::Corrupt);
        }
        Ok(lo)
    }
    /// The authenticated boundary after sealed segment `segment` (< `tail_segment`): its last
    /// record and the byte length that record ends at. Both witnesses are verified against H: the
    /// last record lies in `segment`, and the next one starts `segment + 1` at offset 120. A
    /// wrong search result, a short file or an understated entry is therefore [`Error::Corrupt`].
    pub(super) fn sealed_end<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        segment: u32,
    ) -> Result<(u64, u64), Error> {
        let last = self.last_leaf_of(fs, head, segment)?;
        let (entry, _) = self.verified_leaf(fs, head, last)?;
        let next = last.checked_add(1).ok_or(Error::Corrupt)?;
        if next >= head.n {
            return Err(Error::Corrupt);
        }
        let (following, _) = self.verified_leaf(fs, head, next)?;
        if entry.segment != segment
            || Some(following.segment) != segment.checked_add(1)
            || following.offset != SEGMENT_HEADER
        {
            return Err(Error::Corrupt);
        }
        let end = u64::from(entry.offset)
            .checked_add(4)
            .and_then(|e| e.checked_add(u64::from(entry.len)))
            .ok_or(Error::Corrupt)?;
        Ok((last, end))
    }
    /// The authenticated first record of the tail segment: `first_live_index` when the tail is
    /// the first live segment, otherwise the record after the previous segment's verified end.
    /// Either way that record is verified to start the tail at offset 120.
    pub(super) fn tail_first<F: Fs>(&self, fs: &F, head: &Head) -> Result<u64, Error> {
        let first = if head.tail_segment == head.first_live_segment {
            head.first_live_index
        } else {
            let previous = head.tail_segment.checked_sub(1).ok_or(Error::Corrupt)?;
            let (last, _) = self.sealed_end(fs, head, previous)?;
            last.checked_add(1).ok_or(Error::Corrupt)?
        };
        let (entry, _) = self.verified_leaf(fs, head, first)?;
        if entry.segment != head.tail_segment || entry.offset != SEGMENT_HEADER {
            return Err(Error::Corrupt);
        }
        Ok(first)
    }
    /// The file's stored header must be exactly `expected` (§1.15).
    fn header_matches<F: Fs>(&self, fs: &F, name: &str, expected: &[u8]) -> Result<(), Error> {
        let mut stored = vec![0; expected.len()];
        fs.read_at(name, 0, &mut stored).map_err(read_error)?;
        if stored != expected {
            return Err(Error::Corrupt);
        }
        Ok(())
    }
    /// Settle step 3: every file `head` names exists with its exact stored header and at least
    /// its committed length. The tail segment and the meta file may be longer (an interrupted
    /// append, trimmed in step 5). A sealed segment must end exactly at its authenticated end:
    /// nothing ever appends to it, so extra bytes have no legitimate source. The last record must
    /// authenticate, lie in the tail segment and end exactly at the committed tail length. In `e`,
    /// the first live record must authenticate and open the first live segment. Anything else is
    /// [`Error::Corrupt`], and nothing is changed.
    pub fn check_prefixes<F: Fs>(&self, fs: &F, head: &Head) -> Result<(), Error> {
        self.admit(head)?;
        if head.n == 0 {
            return Ok(());
        }
        let scope = &self.scope;
        let meta = scope.meta_name()?;
        if fs.size(&meta).map_err(read_error)? < meta_len(head.n)? {
            return Err(Error::Corrupt);
        }
        self.header_matches(fs, &meta, &scope.meta_header()?)?;
        if self.kind() == super::Kind::Receive {
            let (first, _) = self.verified_leaf(fs, head, head.first_live_index)?;
            if first.segment != head.first_live_segment || first.offset != SEGMENT_HEADER {
                return Err(Error::Corrupt);
            }
        }
        for segment in head.first_live_segment..head.tail_segment {
            let name = scope.segment_name(segment)?;
            let (_, end) = self.sealed_end(fs, head, segment)?;
            if fs.size(&name).map_err(read_error)? != end {
                return Err(Error::Corrupt);
            }
            self.header_matches(fs, &name, &scope.segment_header(segment)?)?;
        }
        let index = head.n.checked_sub(1).ok_or(Error::Corrupt)?;
        let (last, _) = self.verified_leaf(fs, head, index)?;
        let end = last
            .offset
            .checked_add(4)
            .and_then(|n| n.checked_add(last.len));
        if last.segment != head.tail_segment || end != Some(head.tail_length) {
            return Err(Error::Corrupt);
        }
        let tail = scope.segment_name(head.tail_segment)?;
        if fs.size(&tail).map_err(read_error)? < u64::from(head.tail_length) {
            return Err(Error::Corrupt);
        }
        self.header_matches(fs, &tail, &scope.segment_header(head.tail_segment)?)
    }
    /// Settle step 4, the rollback tripwire: authenticates the uncommitted suffix beyond the
    /// committed end, continuing into segment `tail_segment + 1`, as records `n`, `n + 1`, ...
    /// Returns [`Error::Rollback`] as soon as more frames authenticate than one commit can
    /// append, so a later I/O error cannot mask that verdict.
    pub fn tripwire<F: Fs>(&self, fs: &F, head: &Head) -> Result<(), Error> {
        self.admit(head)?;
        let (segment, start) = if head.n == 0 {
            (0, SEGMENT_HEADER)
        } else {
            (head.tail_segment, head.tail_length)
        };
        let limit = self.kind().per_commit();
        let mut index = head.n;
        let mut budget = limit.checked_add(1).ok_or(Error::Corrupt)?;
        let found = self.suffix(fs, segment, start, &mut index, budget)?;
        if found > limit {
            return Err(Error::Rollback);
        }
        budget = budget.checked_sub(found).ok_or(Error::Corrupt)?;
        // A tail at the last segment number can never have rolled over.
        let Some(next) = segment.checked_add(1) else {
            return Ok(());
        };
        let more = self.suffix(fs, next, SEGMENT_HEADER, &mut index, budget)?;
        if found.checked_add(more).ok_or(Error::Corrupt)? > limit {
            return Err(Error::Rollback);
        }
        Ok(())
    }
    /// Counts up to `budget` consecutive frames that authenticate from `start` in `segment`, as
    /// records `index`, ..., stopping at the first that does not (a torn terminal frame is
    /// legitimate). A missing file holds none.
    fn suffix<F: Fs>(
        &self,
        fs: &F,
        segment: u32,
        start: u32,
        index: &mut u64,
        budget: u64,
    ) -> Result<u64, Error> {
        let name = self.scope.segment_name(segment)?;
        let size = match fs.size(&name) {
            Ok(size) => size,
            Err(FsError::NotFound) => return Ok(0),
            Err(e) => return Err(read_error(e)),
        };
        let mut offset = start;
        let mut found = 0u64;
        while found < budget {
            let mut prefix = [0; 4];
            if u64::from(offset).checked_add(4).is_none_or(|e| e > size) {
                break;
            }
            fs.read_at(&name, u64::from(offset), &mut prefix)
                .map_err(read_error)?;
            let len = u32::from_be_bytes(prefix);
            let total = len.checked_add(4).and_then(|t| offset.checked_add(t));
            let fits =
                total.is_some_and(|t| t <= self.kind().segment_limit() && u64::from(t) <= size);
            if len < self.kind().min_len() || len > self.kind().max_len() || !fits {
                break;
            }
            let mut bytes = vec![
                0;
                usize::try_from(len)
                    .map_err(|_| Error::Corrupt)?
                    .saturating_add(4)
            ];
            fs.read_at(&name, u64::from(offset), &mut bytes)
                .map_err(read_error)?;
            let aad = frame::aad(&self.scope, segment, *index, offset, len)?;
            if frame::open(&self.key, &aad, &bytes).is_err() {
                break;
            }
            found = found.checked_add(1).ok_or(Error::Corrupt)?;
            *index = index.checked_add(1).ok_or(Error::Corrupt)?;
            offset = total.ok_or(Error::Corrupt)?;
        }
        Ok(found)
    }
    /// Settle step 5 for this log's named files: truncates the tail segment and the meta file to
    /// their committed lengths, then syncs both, whether or not this call shortened them. An
    /// earlier attempt may have truncated without a durable sync, and a retry that sees the
    /// committed length must still make it durable. Orphan files (see [`Log::is_orphan`]) are
    /// the caller's sweep.
    pub fn trim<F: Fs>(&self, fs: &mut F, head: &Head) -> Result<(), Error> {
        self.admit(head)?;
        if head.n == 0 {
            return Ok(());
        }
        let scope = &self.scope;
        for (name, committed) in [
            (
                scope.segment_name(head.tail_segment)?,
                u64::from(head.tail_length),
            ),
            (scope.meta_name()?, meta_len(head.n)?),
        ] {
            let size = fs.size(&name).map_err(read_error)?;
            if size < committed {
                return Err(Error::Corrupt);
            }
            if size > committed {
                fs.truncate(&name, committed)?;
            }
            fs.sync(&name)?;
        }
        Ok(())
    }
}
