//! The evictable logs (§1.4): `e` seals and eviction by horizon, the hard-capped `j` window.
use super::{frame_len, Error, Head, Kind, Log, JUNK_WINDOW, MAX_RECORDS, SEAL_FRAME};
use crate::fs::{Fs, Touched};
use crate::protected::Random;
use sigrelay_protocol::messaging::horizon;

/// The seal record (kind 2) closing an `e` segment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Seal {
    pub segment: u32,
    pub first_index: u64,
    /// Records in the segment, excluding the seal.
    pub records: u32,
    /// The largest deadline and `payload_max_deadline` in the segment.
    pub max_deadline: u64,
    pub y_written: u32,
}
impl Seal {
    pub const LEN: usize = 29;
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::LEN);
        out.push(2);
        out.extend_from_slice(&self.segment.to_be_bytes());
        out.extend_from_slice(&self.first_index.to_be_bytes());
        out.extend_from_slice(&self.records.to_be_bytes());
        out.extend_from_slice(&self.max_deadline.to_be_bytes());
        out.extend_from_slice(&self.y_written.to_be_bytes());
        out
    }
    /// Exactly a kind-2 record; anything else is `Corrupt`.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let b: &[u8; Self::LEN] = bytes.try_into().map_err(|_| Error::Corrupt)?;
        let (&[kind], rest) = b.split_first_chunk::<1>().ok_or(Error::Corrupt)?;
        if kind != 2 {
            return Err(Error::Corrupt);
        }
        let (segment, rest) = rest.split_first_chunk::<4>().ok_or(Error::Corrupt)?;
        let (first, rest) = rest.split_first_chunk::<8>().ok_or(Error::Corrupt)?;
        let (records, rest) = rest.split_first_chunk::<4>().ok_or(Error::Corrupt)?;
        let (max, rest) = rest.split_first_chunk::<8>().ok_or(Error::Corrupt)?;
        let y: &[u8; 4] = rest.try_into().map_err(|_| Error::Corrupt)?;
        Ok(Self {
            segment: u32::from_be_bytes(*segment),
            first_index: u64::from_be_bytes(*first),
            records: u32::from_be_bytes(*records),
            max_deadline: u64::from_be_bytes(*max),
            y_written: u32::from_be_bytes(*y),
        })
    }
}

/// One frame for [`Log::append_receive`].
#[derive(Clone, Copy, Debug)]
pub struct ReceiveFrame<'a> {
    pub plaintext: &'a [u8],
    /// The frame's largest deadline (and `payload_max_deadline`).
    pub deadline: u64,
}

impl Log {
    /// The new live frame follows the seal when rollover is required.
    pub(crate) fn receive_index(&self, head: &Head, plaintext: &[u8]) -> Result<u64, Error> {
        let (_, _, index) = self.receive_placement(head, plaintext)?;
        Ok(index)
    }

    /// Place the live frame and reserve every required slot, including the rollover seal.
    fn receive_placement(&self, head: &Head, plaintext: &[u8]) -> Result<(u32, u32, u64), Error> {
        let len = frame_len(Kind::Receive, plaintext)?;
        let (segment, offset) = self.place(head, len, SEAL_FRAME)?;
        let index = head
            .n
            .checked_add(u64::from(segment != head.tail_segment))
            .filter(|i| *i < MAX_RECORDS)
            .ok_or(Error::Invalid)?;
        Ok((segment, offset, index))
    }

    /// Appends one receive frame to `e`. When the frame does not fit with the 73-byte seal
    /// reservation, the tail is sealed first: `y_written(fs, first_index, records)` is then asked
    /// for the count of `y` entries written for the sealed segment's records. It gets a shared
    /// handle to the same directory, taken before anything is written, so it can read those
    /// records (design question: §1.4 names no persisted source for the count).
    pub fn append_receive<F: Fs, R: Random>(
        &self,
        fs: &mut F,
        random: &mut R,
        head: &Head,
        frame: ReceiveFrame<'_>,
        y_written: impl FnOnce(&F, u64, u32) -> Result<u32, Error>,
        touched: &mut Touched,
    ) -> Result<Head, Error> {
        if self.kind() != Kind::Receive {
            return Err(Error::Invalid);
        }
        self.admit(head)?;
        let plaintext = frame.plaintext;
        let deadline = frame.deadline;
        let (segment, offset, index) = self.receive_placement(head, plaintext)?;
        let next_n = index.checked_add(1).ok_or(Error::Invalid)?;
        self.verify_carried(fs, head, next_n)?;
        if index == head.n {
            let mut next = self.put(fs, random, head, (segment, offset), plaintext, touched)?;
            // An empty log's aux1 is 0, so this is also the first frame's deadline.
            next.aux1 = head.aux1.max(deadline);
            return Ok(next);
        }
        // Authenticate the tail's first record, and that the previous segment ends with its own
        // seal, before the counter is asked or either frame is written.
        let first_index = self.tail_first(fs, head)?;
        if head.tail_segment != head.first_live_segment {
            let previous = first_index.checked_sub(1).ok_or(Error::Corrupt)?;
            let record = self.read(fs, head, previous)?.ok_or(Error::Corrupt)?;
            let seal = Seal::decode(&record.plaintext)?;
            if Some(seal.segment) != head.tail_segment.checked_sub(1) {
                return Err(Error::Corrupt);
            }
        }
        let count = head.n.checked_sub(first_index).ok_or(Error::Corrupt)?;
        let records = u32::try_from(count).map_err(|_| Error::Corrupt)?;
        let seal = Seal {
            segment: head.tail_segment,
            first_index,
            records,
            max_deadline: head.aux1,
            y_written: y_written(&*fs, first_index, records)?,
        };
        let sealed = self.put(
            fs,
            random,
            head,
            (head.tail_segment, head.tail_length),
            &seal.encode(),
            touched,
        )?;
        let mut next = self.put(fs, random, &sealed, (segment, offset), plaintext, touched)?;
        next.aux1 = deadline;
        Ok(next)
    }
    /// Every existing peak that an append up to `next_n` leaves consumes becomes a proof sibling,
    /// for all four kinds. A peak ending at leaf count `end` occupies postorder position
    /// size(end) - 1.
    pub(super) fn verify_carried<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        next_n: u64,
    ) -> Result<(), Error> {
        let mut end = head.n;
        for expected in head.peaks.iter().rev() {
            let width = 1u64
                .checked_shl(end.trailing_zeros())
                .ok_or(Error::Corrupt)?;
            if next_n.checked_sub(end).ok_or(Error::Corrupt)? < width {
                break;
            }
            let pos = super::mmr::size(end)
                .and_then(|n| n.checked_sub(1))
                .ok_or(Error::Corrupt)?;
            let mut stored = [0; 32];
            self.meta_read(fs, head, pos, &mut stored)?;
            if &stored != expected {
                return Err(Error::Corrupt);
            }
            end = end.checked_sub(width).ok_or(Error::Corrupt)?;
        }
        Ok(())
    }

    /// One `e` eviction step (§1.4): if the first live segment is not the tail and its seal's
    /// horizon is strictly below `floor` (the durable root's), returns the advanced head and the
    /// seal's `y_written`, to add to the `y` trie's `dangling_bound`.
    pub fn evict_receive<F: Fs>(
        &self,
        fs: &F,
        head: &Head,
        floor: u64,
    ) -> Result<Option<(Head, u32)>, Error> {
        if self.kind() != Kind::Receive {
            return Err(Error::Invalid);
        }
        self.admit(head)?;
        if head.n == 0 || head.first_live_segment == head.tail_segment {
            return Ok(None);
        }
        let index = self.last_leaf_of(fs, head, head.first_live_segment)?;
        let record = self.read(fs, head, index)?.ok_or(Error::Corrupt)?;
        let seal = Seal::decode(&record.plaintext)?;
        if seal.segment != head.first_live_segment
            || seal.first_index != head.first_live_index
            || head.first_live_index.checked_add(u64::from(seal.records)) != Some(index)
        {
            return Err(Error::Corrupt);
        }
        match horizon(seal.max_deadline) {
            Ok(h) if h < floor => (),
            _ => return Ok(None),
        }
        let next = Head {
            first_live_segment: head
                .first_live_segment
                .checked_add(1)
                .ok_or(Error::Corrupt)?,
            first_live_index: index.checked_add(1).ok_or(Error::Corrupt)?,
            ..head.clone()
        };
        next.validate(Kind::Receive)?;
        Ok(Some((next, seal.y_written)))
    }
    /// Appends one junk frame to `j` and advances the window in the same commit (§1.4). Returns
    /// the new head and the count of evicted frames, each of which adds one to the `y` trie's
    /// `dangling_bound`. Segments the window left wholly behind are in [`Log::obsolete`].
    pub fn append_junk<F: Fs, R: Random>(
        &self,
        fs: &mut F,
        random: &mut R,
        head: &Head,
        plaintext: &[u8],
        touched: &mut Touched,
    ) -> Result<(Head, u64), Error> {
        if self.kind() != Kind::Junk {
            return Err(Error::Invalid);
        }
        self.admit(head)?;
        let len = frame_len(Kind::Junk, plaintext)?;
        let at = self.place(head, len, 0)?;
        // Before any write or nonce draw, so that an overflowing total is a write-free Invalid
        // (ST-ASTRA-02): an accepted head may carry both counters near the top of the range.
        let total = head
            .aux1
            .checked_add(u64::from(len))
            .and_then(|t| t.checked_add(4))
            .ok_or(Error::Invalid)?;
        let next_n = head
            .n
            .checked_add(1)
            .filter(|n| *n <= MAX_RECORDS)
            .ok_or(Error::Invalid)?;
        self.verify_carried(fs, head, next_n)?;
        let mut first = head.first_live_index;
        let mut cumulative = head.aux2;
        while total.checked_sub(cumulative).ok_or(Error::Corrupt)? > JUNK_WINDOW {
            let record = self.read_inner(fs, head, first)?.ok_or(Error::Corrupt)?;
            cumulative = cumulative
                .checked_add(u64::from(record.len))
                .and_then(|n| n.checked_add(4))
                .ok_or(Error::Corrupt)?;
            first = first.checked_add(1).ok_or(Error::Corrupt)?;
        }
        let evicted = first
            .checked_sub(head.first_live_index)
            .ok_or(Error::Corrupt)?;
        let segment = if first == head.n {
            at.0
        } else if evicted > 0 {
            self.read_inner(fs, head, first)?
                .ok_or(Error::Corrupt)?
                .segment
        } else {
            head.first_live_segment
        };
        let mut next = self.put(fs, random, head, at, plaintext, touched)?;
        next.aux1 = total;
        next.aux2 = cumulative;
        next.first_live_index = first;
        next.first_live_segment = segment;
        next.validate(Kind::Junk)?;
        Ok((next, evicted))
    }
}
