//! Pure fixed-key messaging transitions (§8/10). Time, randomness and authenticated
//! content digests are inputs from the native host, never ambient capabilities.
use sigrelay_wire::contexts::MessageHeader;
mod transition;
pub use transition::{
    expire, receive, Fault, ReceiveCore, ReceiveError, ReceivePlan, ReceiveRecords,
};
pub const DAY: u64 = 86_400_000;
pub const SEND_WINDOW: u64 = DAY;
pub const SKEW: u64 = 300_000;
pub const HORIZON: u64 = 31 * DAY;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rejected;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    pub seq: u64,
    pub ordinal: u64,
}
impl Position {
    /// The empty position or a positive pair with at most one envelope per stream slot.
    pub fn is_valid(self) -> bool {
        (self.seq == 0) == (self.ordinal == 0) && self.ordinal <= self.seq
    }

    /// For two valid positions, check prefix order and that every added envelope
    /// consumed a sequence slot (V2-RECV-024). Markers consume only sequence slots.
    pub fn has_valid_delta_from(self, previous: Self) -> bool {
        let (Some(seq), Some(ordinal)) = (
            self.seq.checked_sub(previous.seq),
            self.ordinal.checked_sub(previous.ordinal),
        ) else {
            return false;
        };
        ordinal <= seq
    }

    /// For two valid positions of one stream, in either sequence order, check that the later
    /// one is reachable from the earlier one (V2-RECV-024). Equal seqs need equal ordinals.
    pub fn is_consistent_with(self, other: Self) -> bool {
        if self.seq <= other.seq {
            other.has_valid_delta_from(self)
        } else {
            self.has_valid_delta_from(other)
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SendIdentity {
    pub logical_id: [u8; 32],
    pub payload_id: [u8; 32],
    pub deadline: u64,
}
impl SendIdentity {
    pub fn new(
        logical_id: [u8; 32],
        payload_id: [u8; 32],
        first_emission_at: u64,
    ) -> Result<Self, Rejected> {
        if !valid_id(&logical_id) || !valid_id(&payload_id) || logical_id == payload_id {
            return Err(Rejected);
        }
        Ok(Self {
            logical_id,
            payload_id,
            deadline: first_emission_at.checked_add(SEND_WINDOW).ok_or(Rejected)?,
        })
    }
    pub fn may_emit(&self, now: u64) -> bool {
        now <= self.deadline
    }
}
pub fn valid_id(id: &[u8; 32]) -> bool {
    id.iter().any(|b| *b != 0)
}
pub fn horizon(deadline: u64) -> Result<u64, Rejected> {
    deadline.checked_add(HORIZON).ok_or(Rejected)
}
/// Receiver-pinned admission-position facts; not values taken from the envelope.
#[derive(Clone, Copy)]
pub struct Admission {
    pub position: Position,
    pub admitted_at: u64,
    pub retention_days: u16,
    pub required_k: [u64; 2],
    pub sender_generation: u64,
    pub key_release_index: u64,
    pub recipient_side: u16,
    /// Hosts must supply `Some` with the terminal marker sequence for any ended key.
    /// `None` means the key is current (including a parked last key) and skips
    /// the old-key retention limit in V2-RECV-011.
    pub terminal_seq: Option<u64>,
    pub entitled: bool,
    pub removed: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Processed,
    Duplicate,
    Conflict,
    Expired,
    Rejected(RejectClass),
}
/// Why an authenticated envelope was rejected inert.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RejectClass {
    /// Generation, context, entitlement, retention, side, position, ordinal, terminal marker,
    /// key indices or a used key replay pair.
    Policy,
    /// The content: schema other than CHAT_TEXT_V1, invalid payload id or zero digest.
    Content,
}
/// A local content fingerprint; never carried to the peer/relay or formatted.
#[derive(Clone)]
pub struct LogicalRecord {
    pub logical_id: [u8; 32],
    pub payload_id: [u8; 32],
    pub schema: u16,
    pub payload_digest: [u8; 48],
    pub deadline: u64,
}
#[derive(Clone)]
pub struct ReplayRecord {
    pub key_id: [u8; 32],
    pub attempt_id: [u8; 32],
    pub deadline: u64,
}
#[derive(Clone)]
pub struct ReceiveState {
    pub context: [u8; 32],
    pub direction: u16,
    pub floor: u64,
    pub processed: Position,
    pub logical: Vec<LogicalRecord>,
    pub replay: Vec<ReplayRecord>,
}
/// A `ReceivePlan` applied to today's snapshot state. No plaintext is owned here. The host
/// atomically commits it alongside payload reconciliation, before it emits a CURSOR action.
pub struct StateTransition {
    pub next: ReceiveState,
    pub outcome: Outcome,
}
/// The native host supplies a constant-time fingerprint comparison. Protocol
/// remains dependency-free of cryptography and never implements secret equality.
pub type DigestEqual = fn(&[u8; 48], &[u8; 48]) -> bool;
pub struct AuthenticatedContent {
    pub payload_id: [u8; 32],
    pub schema: u16,
    pub digest: [u8; 48],
}
impl ReceiveState {
    pub fn empty(context: [u8; 32], direction: u16) -> Result<Self, Rejected> {
        if !valid_id(&context) || ![0x8300, 0x8301].contains(&direction) {
            return Err(Rejected);
        }
        Ok(Self {
            context,
            direction,
            floor: 0,
            processed: Position { seq: 0, ordinal: 0 },
            logical: Vec::new(),
            replay: Vec::new(),
        })
    }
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
    /// The bounded core of this state.
    pub fn core(&self) -> ReceiveCore {
        ReceiveCore {
            context: self.context,
            direction: self.direction,
            floor: self.floor,
            processed: self.processed,
        }
    }
    /// Apply a plan made from `self.core()` and `self` to today's snapshot lists. Records
    /// below the new floor are erased in the same commit that raises it (V2-RECV-041).
    pub fn apply(&self, plan: &ReceivePlan) -> Result<Self, Rejected> {
        if plan.next.context != self.context || plan.next.direction != self.direction {
            return Err(Rejected);
        }
        let mut next = self.expire(plan.next.floor)?;
        next.processed = plan.next.processed;
        next.logical.extend(plan.add_logical.clone());
        next.replay.extend(plan.add_replay.clone());
        Ok(next)
    }
    /// `transition::receive` over this state's lists, applied with `apply`.
    pub fn receive(
        &self,
        h: &MessageHeader,
        c: &AuthenticatedContent,
        a: Admission,
        clock: u64,
        equal: DigestEqual,
    ) -> Result<StateTransition, ReceiveError> {
        let plan = transition::receive(&self.core(), self, h, c, a, clock, equal)?;
        let next = self.apply(&plan).map_err(|_| ReceiveError::Rejected)?;
        Ok(StateTransition {
            next,
            outcome: plan.outcome,
        })
    }
    /// A stored deadline whose horizon overflows is corrupt state (STORE API freeze §3).
    fn live(&self, deadline: u64) -> Result<bool, Fault> {
        horizon(deadline)
            .map(|end| self.floor <= end)
            .map_err(|_| Fault::Corrupt)
    }
}
/// Today's store: lookups over the snapshot lists, live under this state's floor. A record
/// below the floor stays in the lists until the next erasing commit (a send raises the
/// floor without erasing); it is not live and is never returned.
impl ReceiveRecords for ReceiveState {
    fn logical(&self, logical_id: &[u8; 32]) -> Result<Option<LogicalRecord>, Fault> {
        for r in &self.logical {
            if r.logical_id == *logical_id && self.live(r.deadline)? {
                return Ok(Some(r.clone()));
            }
        }
        Ok(None)
    }
    fn replay_used(&self, key_id: &[u8; 32], attempt_id: &[u8; 32]) -> Result<bool, Fault> {
        for r in &self.replay {
            if r.key_id == *key_id && r.attempt_id == *attempt_id && self.live(r.deadline)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn payload(&self, payload_id: &[u8; 32]) -> Result<Option<(u16, [u8; 48])>, Fault> {
        for r in &self.logical {
            if r.payload_id == *payload_id && self.live(r.deadline)? {
                return Ok(Some((r.schema, r.payload_digest)));
            }
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests;
