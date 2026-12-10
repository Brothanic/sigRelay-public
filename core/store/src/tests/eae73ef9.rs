//! Frozen oracle: the receive transition of eae73ef9, with its own constants and helpers, so
//! no rule of the candidate reaches the reference side. Byte for byte from
//! eae73ef9:core/protocol/src/messaging.rs:
//! - lines 4, 6-9 and 40-45: `DAY`, `SKEW`, `HORIZON`, `Rejected`, `valid_id`, `horizon`;
//! - lines 120-258: the `impl State` body (`expire`, `receive`, `classify`) and `same_content`.
//!
//! Only the declarations around them are new. `State` has `ReceiveState`'s fields, and
//! `Outcome` and `ReceivePlan` are eae73ef9's own (without the rejection split). Shared here
//! are only the plain data types.
use sigrelay_protocol::messaging::{
    Admission, AuthenticatedContent, DigestEqual, LogicalRecord, Position, ReceiveState,
    ReplayRecord,
};
use sigrelay_wire::contexts::MessageHeader;
pub const DAY: u64 = 86_400_000;
pub const SKEW: u64 = 300_000;
pub const HORIZON: u64 = 31 * DAY;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rejected;
pub fn valid_id(id: &[u8; 32]) -> bool {
    id.iter().any(|b| *b != 0)
}
pub fn horizon(deadline: u64) -> Result<u64, Rejected> {
    deadline.checked_add(HORIZON).ok_or(Rejected)
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Processed,
    Duplicate,
    Conflict,
    Expired,
    Rejected,
}
#[derive(Clone)]
pub struct State {
    pub context: [u8; 32],
    pub direction: u16,
    pub floor: u64,
    pub processed: Position,
    pub logical: Vec<LogicalRecord>,
    pub replay: Vec<ReplayRecord>,
}
pub struct ReceivePlan {
    pub next: State,
    pub outcome: Outcome,
}
impl From<&ReceiveState> for State {
    fn from(s: &ReceiveState) -> Self {
        Self {
            context: s.context,
            direction: s.direction,
            floor: s.floor,
            processed: s.processed,
            logical: s.logical.clone(),
            replay: s.replay.clone(),
        }
    }
}
impl From<State> for ReceiveState {
    fn from(s: State) -> Self {
        Self {
            context: s.context,
            direction: s.direction,
            floor: s.floor,
            processed: s.processed,
            logical: s.logical,
            replay: s.replay,
        }
    }
}
impl State {
    /// Expiry erasure and the nondecreasing floor are one proposed commit. Never
    /// erase records from an uncommitted copy and then save only the cursor.
    pub fn expire(&self, clock: u64) -> Result<Self, Rejected> {
        let mut next = self.clone();
        next.floor = clock.max(self.floor);
        for r in &self.logical {
            horizon(r.deadline)?;
        }
        for r in &self.replay {
            horizon(r.deadline)?;
        }
        next.logical
            .retain(|r| horizon(r.deadline).is_ok_and(|h| next.floor <= h));
        next.replay
            .retain(|r| horizon(r.deadline).is_ok_and(|h| next.floor <= h));
        Ok(next)
    }
    pub fn receive(
        &self,
        h: &MessageHeader,
        c: &AuthenticatedContent,
        a: Admission,
        clock: u64,
        equal: DigestEqual,
    ) -> Result<ReceivePlan, Rejected> {
        let mut next = self.expire(clock)?;
        let outcome = self.classify(h, c, a, next.floor, equal)?;
        if outcome == Outcome::Processed {
            next.logical.push(LogicalRecord {
                logical_id: h.logical_id,
                payload_id: c.payload_id,
                schema: c.schema,
                payload_digest: c.digest,
                deadline: h.deadline,
            });
        }
        if matches!(outcome, Outcome::Processed | Outcome::Duplicate)
            && a.position.seq > self.processed.seq
        {
            next.replay.push(ReplayRecord {
                key_id: h.key_id,
                attempt_id: h.attempt_id,
                deadline: h.deadline,
            });
        }
        // Rejected/quarantined/expired data is handled inertly, never marked processed.
        // The host separately records an inert disposition before advancing its cursor.
        if matches!(
            outcome,
            Outcome::Processed | Outcome::Duplicate | Outcome::Expired
        ) && a.position.seq > self.processed.seq
        {
            next.processed = a.position;
        }
        Ok(ReceivePlan { next, outcome })
    }
    fn classify(
        &self,
        h: &MessageHeader,
        c: &AuthenticatedContent,
        a: Admission,
        now: u64,
        equal: DigestEqual,
    ) -> Result<Outcome, Rejected> {
        if h.sender_generation != a.sender_generation
            || h.context != self.context
            || h.direction != self.direction
            || !a.entitled
            || a.removed
            || ![1, 3, 7, 14, 30].contains(&a.retention_days)
            || ![0x8200, 0x8201].contains(&a.recipient_side)
        {
            return Ok(Outcome::Rejected);
        }
        if a.position.seq == 0 || a.position.ordinal == 0 {
            return Ok(Outcome::Rejected);
        }
        if now > horizon(h.deadline)? {
            return Ok(Outcome::Expired);
        }
        let admission_limit = h.deadline.checked_add(SKEW).ok_or(Rejected)?;
        let custody_end = a
            .admitted_at
            .checked_add(
                u64::from(a.retention_days)
                    .checked_mul(DAY)
                    .ok_or(Rejected)?,
            )
            .ok_or(Rejected)?;
        if a.admitted_at > admission_limit || now > custody_end {
            return Ok(Outcome::Expired);
        }
        if a.position.seq <= self.processed.seq {
            return Ok(Outcome::Duplicate);
        }
        if a.position.ordinal <= self.processed.ordinal
            || a.terminal_seq.is_some_and(|s| a.position.seq >= s)
            || h.k_p0 < a.required_k[0]
            || h.k_p1 < a.required_k[1]
        {
            return Ok(Outcome::Rejected);
        }
        let recipient_index = if a.recipient_side == 0x8200 {
            h.k_p0
        } else {
            h.k_p1
        };
        if recipient_index < a.key_release_index {
            return Ok(Outcome::Rejected);
        }
        if let Some(r) = self.logical.iter().find(|r| r.logical_id == h.logical_id) {
            return Ok(if same_content(r, c, equal) && r.deadline == h.deadline {
                Outcome::Duplicate
            } else {
                Outcome::Conflict
            });
        }
        if self
            .replay
            .iter()
            .any(|r| r.key_id == h.key_id && r.attempt_id == h.attempt_id)
        {
            return Ok(Outcome::Rejected);
        }
        if self.logical.iter().any(|r| {
            r.payload_id == c.payload_id
                && (r.schema != c.schema || !equal(&r.payload_digest, &c.digest))
        }) {
            return Ok(Outcome::Conflict);
        }
        if c.schema != 0x8000 || !valid_id(&c.payload_id) || c.digest.iter().all(|b| *b == 0) {
            return Ok(Outcome::Rejected);
        }
        Ok(Outcome::Processed)
    }
}
fn same_content(r: &LogicalRecord, c: &AuthenticatedContent, equal: DigestEqual) -> bool {
    r.payload_id == c.payload_id && r.schema == c.schema && equal(&r.payload_digest, &c.digest)
}
