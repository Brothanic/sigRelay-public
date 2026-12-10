//! The pure receive transition over a lookup interface (store-history design §8.1). A plan
//! reports only the next core and the records to add; persisting them is the caller's. No
//! I/O and no clock. Today's snapshot store uses it through `ReceiveState`.
use super::{
    horizon, valid_id, Admission, AuthenticatedContent, DigestEqual, LogicalRecord, Outcome,
    Position, RejectClass, ReplayRecord, DAY, SKEW,
};
use sigrelay_wire::contexts::MessageHeader;
/// The bounded part of one direction's receive state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReceiveCore {
    pub context: [u8; 32],
    pub direction: u16,
    pub floor: u64,
    pub processed: Position,
}
/// A lookup failure, by cause. It never means "absent" (STORE API freeze §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// An operational read failure (device I/O, an unavailable provider); retryable.
    Io,
    /// Stored data failed a bound, layout, digest, AEAD or identity check.
    Corrupt,
}
/// Receive-record lookups. Each returns only records live under the `core.floor` passed to
/// `receive`: a record is live iff floor <= horizon(deadline), the rule of today's expiry.
pub trait ReceiveRecords {
    /// The live logical record with this id (at most one is live).
    fn logical(&self, logical_id: &[u8; 32]) -> Result<Option<LogicalRecord>, Fault>;
    /// Whether a live replay record holds this key replay pair.
    fn replay_used(&self, key_id: &[u8; 32], attempt_id: &[u8; 32]) -> Result<bool, Fault>;
    /// (schema, digest) of a live logical record with this payload id; all live ones agree.
    fn payload(&self, payload_id: &[u8; 32]) -> Result<Option<(u16, [u8; 48])>, Fault>;
}
/// A receive decision. No plaintext is owned here.
#[derive(Clone)]
pub struct ReceivePlan {
    /// floor = max(clock, floor); `processed` moves only for an advancing outcome.
    pub next: ReceiveCore,
    pub outcome: Outcome,
    /// Some only for Processed.
    pub add_logical: Option<LogicalRecord>,
    /// Processed, or Duplicate at a new seq whose pair is not live yet (D2-opus-02).
    pub add_replay: Option<ReplayRecord>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReceiveError {
    /// The core itself is invalid.
    Rejected,
    /// A lookup failed; nothing was classified. The cause is preserved.
    Fault(Fault),
}
impl From<Fault> for ReceiveError {
    fn from(cause: Fault) -> Self {
        Self::Fault(cause)
    }
}
/// Raise the floor to the receiver time (V2-RECV-041). Records below it stop being live;
/// erasing them is the store's.
pub fn expire(core: &ReceiveCore, clock: u64) -> ReceiveCore {
    ReceiveCore {
        floor: clock.max(core.floor),
        ..*core
    }
}
/// Classify one authenticated envelope at its admission position. Lookups use the
/// pre-transition `core.floor`. The host commits the plan atomically with payload
/// reconciliation, before it emits a CURSOR action (V2-RECV-012).
pub fn receive(
    core: &ReceiveCore,
    records: &dyn ReceiveRecords,
    h: &MessageHeader,
    c: &AuthenticatedContent,
    a: Admission,
    clock: u64,
    equal: DigestEqual,
) -> Result<ReceivePlan, ReceiveError> {
    let p = core.processed;
    if !valid_id(&core.context) || ![0x8300, 0x8301].contains(&core.direction) || !p.is_valid() {
        return Err(ReceiveError::Rejected);
    }
    let mut next = expire(core, clock);
    let outcome = classify(core, records, h, c, a, next.floor, equal)?;
    let advance = a.position.seq > p.seq;
    let add_logical = match outcome {
        Outcome::Processed => Some(LogicalRecord {
            logical_id: h.logical_id,
            payload_id: c.payload_id,
            schema: c.schema,
            payload_digest: c.digest,
            deadline: h.deadline,
        }),
        _ => None,
    };
    // D2-opus-02: Processed already found its pair unused. A Duplicate at a new position is
    // acknowledged (V2-RECV-035/040) and records its pair only if no live record holds it.
    let record_pair = match outcome {
        Outcome::Processed => advance,
        Outcome::Duplicate if advance => !records.replay_used(&h.key_id, &h.attempt_id)?,
        _ => false,
    };
    let add_replay = if record_pair {
        Some(ReplayRecord {
            key_id: h.key_id,
            attempt_id: h.attempt_id,
            deadline: h.deadline,
        })
    } else {
        None
    };
    // Rejected and conflicting entries stay inert and never move `processed`. The host
    // records their inert disposition separately.
    let inert = matches!(outcome, Outcome::Conflict | Outcome::Rejected(_));
    if advance && !inert {
        next.processed = a.position;
    }
    Ok(ReceivePlan {
        next,
        outcome,
        add_logical,
        add_replay,
    })
}
fn classify(
    core: &ReceiveCore,
    records: &dyn ReceiveRecords,
    h: &MessageHeader,
    c: &AuthenticatedContent,
    a: Admission,
    now: u64,
    equal: DigestEqual,
) -> Result<Outcome, Fault> {
    const POLICY: Outcome = Outcome::Rejected(RejectClass::Policy);
    let p = core.processed;
    if h.sender_generation != a.sender_generation
        || h.context != core.context
        || h.direction != core.direction
        || !a.entitled
        || a.removed
        || ![1, 3, 7, 14, 30].contains(&a.retention_days)
        || ![0x8200, 0x8201].contains(&a.recipient_side)
    {
        return Ok(POLICY);
    }
    if a.position.seq == 0 || a.position.ordinal == 0 {
        return Ok(POLICY);
    }
    // D1-opus-01: a new position must carry a new ordinal (V2-RECV-024). This runs before
    // every branch that may advance `processed`, so no outcome lowers either component.
    if a.position.seq > p.seq && a.position.ordinal <= p.ordinal {
        return Ok(POLICY);
    }
    // CG-ASTRA-01: every envelope takes one seq and one ordinal, a marker only a seq
    // (V2-RECV-024). No envelope's ordinal exceeds its seq, and no advance adds more
    // ordinals than seqs. Like the rule above it runs before the expiry branch, which
    // would otherwise move `processed` to the impossible position.
    if !a.position.is_valid() || (a.position.seq > p.seq && !a.position.has_valid_delta_from(p)) {
        return Ok(POLICY);
    }
    if discarded(h, a, now) {
        return Ok(Outcome::Expired);
    }
    if a.position.seq <= p.seq {
        return Ok(Outcome::Duplicate);
    }
    let recipient_index = if a.recipient_side == 0x8200 {
        h.k_p0
    } else {
        h.k_p1
    };
    if a.terminal_seq.is_some_and(|s| a.position.seq >= s)
        || h.k_p0 < a.required_k[0]
        || h.k_p1 < a.required_k[1]
        || recipient_index < a.key_release_index
    {
        return Ok(POLICY);
    }
    if let Some(r) = records.logical(&h.logical_id)? {
        // A record for a different id is a lookup inconsistency, never a classification.
        if r.logical_id != h.logical_id {
            return Err(Fault::Corrupt);
        }
        return Ok(if same_content(&r, c, equal) && r.deadline == h.deadline {
            Outcome::Duplicate
        } else {
            Outcome::Conflict
        });
    }
    if records.replay_used(&h.key_id, &h.attempt_id)? {
        return Ok(POLICY);
    }
    if let Some((schema, digest)) = records.payload(&c.payload_id)? {
        if schema != c.schema || !equal(&digest, &c.digest) {
            return Ok(Outcome::Conflict);
        }
    }
    if c.schema != 0x8000 || !valid_id(&c.payload_id) || c.digest.iter().all(|b| *b == 0) {
        return Ok(Outcome::Rejected(RejectClass::Content));
    }
    Ok(Outcome::Processed)
}
/// Apply the horizon (V2-RECV-040) and late-admission limit (V2-RECV-039) on
/// every key. Admission plus retention is an extra limit for old keys (V2-RECV-011).
/// D1-opus-01: an overflowing bound discards the envelope as expired.
fn discarded(h: &MessageHeader, a: Admission, now: u64) -> bool {
    let limits = (horizon(h.deadline), h.deadline.checked_add(SKEW));
    let (Ok(end), Some(limit)) = limits else {
        return true;
    };
    if now > end || a.admitted_at > limit {
        return true;
    }
    if a.terminal_seq.is_none() {
        return false;
    }
    let custody = u64::from(a.retention_days).checked_mul(DAY);
    let custody_end = custody.and_then(|d| a.admitted_at.checked_add(d));
    custody_end.is_none_or(|e| now > e)
}
fn same_content(r: &LogicalRecord, c: &AuthenticatedContent, equal: DigestEqual) -> bool {
    r.payload_id == c.payload_id && r.schema == c.schema && equal(&r.payload_digest, &c.digest)
}
