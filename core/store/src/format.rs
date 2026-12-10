//! One complete versioned format, namespace/profile bound. Count/byte caps are
//! checked before allocation; truncated, trailing or inconsistent states reject.
use super::*;
use crate::reader::Reader;
use sigrelay_protocol::messaging::{LogicalRecord, Position, ReplayRecord};
const MAX: usize = 64 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"SRV2MSG\0";
pub fn encode(s: &Snapshot) -> Result<Zeroizing<Vec<u8>>, Error> {
    s.validate()?;
    // Count with the same field traversal, without copying plaintext. Both the
    // reference and network bundles use this encoder. Never grow a buffer after
    // copying history or pending content: zeroizing the last allocation alone
    // would not clear allocations released by Vec growth.
    let mut count = Writer::Counting(0);
    write_snapshot(s, &mut count)?;
    let Writer::Counting(size) = count else {
        return Err(Error::Rejected);
    };
    let mut w = Writer::Output(Zeroizing::new(Vec::with_capacity(size)));
    write_snapshot(s, &mut w)?;
    match w {
        Writer::Output(bytes) if bytes.len() == size => Ok(bytes),
        _ => Err(Error::Rejected),
    }
}
fn write_snapshot(s: &Snapshot, w: &mut Writer) -> Result<(), Error> {
    w.bytes(MAGIC)?;
    w.u16(1)?;
    w.bytes(&P::TUPLE)?;
    w.bytes(&P::ENVIRONMENT_ID)?;
    w.u64(s.revision)?;
    w.bytes(&s.receiver.context)?;
    w.u16(s.receiver.direction)?;
    w.u64(s.receiver.floor)?;
    for v in [
        s.receiver.processed.seq,
        s.receiver.processed.ordinal,
        s.cursor.seq,
        s.cursor.ordinal,
    ] {
        w.u64(v)?;
    }
    w.count(s.receiver.logical.len())?;
    for l in &s.receiver.logical {
        w.bytes(&l.logical_id)?;
        w.bytes(&l.payload_id)?;
        w.u16(l.schema)?;
        w.bytes(&l.payload_digest)?;
        w.u64(l.deadline)?;
    }
    w.count(s.receiver.replay.len())?;
    for r in &s.receiver.replay {
        w.bytes(&r.key_id)?;
        w.bytes(&r.attempt_id)?;
        w.u64(r.deadline)?;
    }
    w.count(s.pending.len())?;
    for p in &s.pending {
        w.bytes(&p.identity.logical_id)?;
        w.bytes(&p.identity.payload_id)?;
        w.u64(p.identity.deadline)?;
        w.blob(&p.content)?;
        w.count(p.attempts.len())?;
        for a in &p.attempts {
            w.bytes(a)?;
        }
        w.blob(&p.envelope)?;
    }
    w.count(s.history.len())?;
    for h in &s.history {
        w.bytes(&h.payload_id)?;
        w.u16(h.schema)?;
        w.blob(&h.text)?;
    }
    w.count(s.quarantine.len())?;
    for q in &s.quarantine {
        w.u64(q.position.seq)?;
        w.u64(q.position.ordinal)?;
        w.u16(q.reason as u16)?;
        w.blob(&q.envelope)?;
    }
    Ok(())
}
pub fn decode(input: &[u8]) -> Result<Snapshot, Error> {
    if input.len() > MAX {
        return Err(Error::Rejected);
    }
    let mut r = Reader::new(input);
    if r.take(8)? != MAGIC
        || r.u16()? != 1
        || r.take(8)? != P::TUPLE
        || r.take(32)? != P::ENVIRONMENT_ID
    {
        return Err(Error::Rejected);
    }
    let revision = r.u64()?;
    let context = r.array()?;
    let direction = r.u16()?;
    let floor = r.u64()?;
    let processed = Position {
        seq: r.u64()?,
        ordinal: r.u64()?,
    };
    let cursor = Position {
        seq: r.u64()?,
        ordinal: r.u64()?,
    };
    let n = r.count(65536, 122)?;
    let mut logical = Vec::with_capacity(n);
    for _ in 0..n {
        logical.push(LogicalRecord {
            logical_id: r.array()?,
            payload_id: r.array()?,
            schema: r.u16()?,
            payload_digest: r.array()?,
            deadline: r.u64()?,
        });
    }
    let n = r.count(65536, 72)?;
    let mut replay = Vec::with_capacity(n);
    for _ in 0..n {
        replay.push(ReplayRecord {
            key_id: r.array()?,
            attempt_id: r.array()?,
            deadline: r.u64()?,
        });
    }
    let n = r.count(256, 80)?;
    let mut pending = Vec::with_capacity(n);
    for _ in 0..n {
        let identity = SendIdentity {
            logical_id: r.array()?,
            payload_id: r.array()?,
            deadline: r.u64()?,
        };
        let content = Zeroizing::new(r.blob(16460)?.to_vec());
        let n = r.count(1024, 32)?;
        let mut attempts = Vec::with_capacity(n);
        for _ in 0..n {
            attempts.push(r.array()?);
        }
        let envelope = r.blob(17888)?.to_vec();
        pending.push(Pending {
            identity,
            content,
            attempts,
            envelope,
        });
    }
    let n = r.count(65536, 38)?;
    let mut history = Vec::with_capacity(n);
    for _ in 0..n {
        history.push(History {
            payload_id: r.array()?,
            schema: r.u16()?,
            text: Zeroizing::new(r.blob(16384)?.to_vec()),
        });
    }
    let n = r.count(256, 22)?;
    let mut quarantine = Vec::with_capacity(n);
    for _ in 0..n {
        let position = Position {
            seq: r.u64()?,
            ordinal: r.u64()?,
        };
        let reason = match r.u16()? {
            1 => QuarantineReason::Invalid,
            2 => QuarantineReason::Conflict,
            _ => return Err(Error::Rejected),
        };
        let envelope = r.blob(32768)?.to_vec();
        quarantine.push(Quarantine {
            position,
            reason,
            envelope,
        });
    }
    if !r.remaining().is_empty() {
        return Err(Error::Rejected);
    }
    let s = Snapshot {
        revision,
        receiver: ReceiveState {
            context,
            direction,
            floor,
            processed,
            logical,
            replay,
        },
        cursor,
        pending,
        history,
        quarantine,
    };
    s.validate()?;
    Ok(s)
}
enum Writer {
    Counting(usize),
    Output(Zeroizing<Vec<u8>>),
}
impl Writer {
    fn bytes(&mut self, b: &[u8]) -> Result<(), Error> {
        let len = match self {
            Self::Counting(n) => *n,
            Self::Output(bytes) => bytes.len(),
        };
        let next = len
            .checked_add(b.len())
            .filter(|n| *n <= MAX)
            .ok_or(Error::Rejected)?;
        match self {
            Self::Counting(n) => *n = next,
            Self::Output(bytes) => {
                // Fail before copying if the counting and writing passes diverge.
                if next > bytes.capacity() {
                    return Err(Error::Rejected);
                }
                bytes.extend_from_slice(b);
            }
        }
        Ok(())
    }
    fn u16(&mut self, n: u16) -> Result<(), Error> {
        self.bytes(&n.to_be_bytes())
    }
    fn u64(&mut self, n: u64) -> Result<(), Error> {
        self.bytes(&n.to_be_bytes())
    }
    fn count(&mut self, n: usize) -> Result<(), Error> {
        self.bytes(&u32::try_from(n).map_err(|_| Error::Rejected)?.to_be_bytes())
    }
    fn blob(&mut self, b: &[u8]) -> Result<(), Error> {
        self.count(b.len())?;
        self.bytes(b)
    }
}
