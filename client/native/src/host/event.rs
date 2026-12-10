use super::*;

pub(super) const UNCONFIRMED: u32 = 1 << 5;
pub(super) const SETTLED: u32 = 1 << 6;
#[derive(Clone, Copy)]
#[repr(u16)]
pub enum EventKind {
    State = 1,
    Send = 2,
    Message = 3,
    Receive = 4,
    Idle = 5,
    Invitation = 6,
    Gap = 7,
    #[cfg(feature = "proto-network-app")]
    LoginDiagnostic = 8,
}
#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Outcome {
    None = 0,
    Pending = 1,
    Admitted = 2,
    StaleRefresh = 3,
    TryLater = 4,
    Rejected = 5,
    Processed = 6,
    Duplicate = 7,
    Conflict = 8,
    Expired = 9,
    InvitationValid = 10,
    InvitationMiss = 11,
    Integrity = 12,
    NotPending = 17,
}
/// No Debug/Display; Message and pending-list rows may carry local content.
pub struct Event {
    pub kind: EventKind,
    pub outcome: Outcome,
    pub id: [u8; 32],
    pub position: Position,
    pub text: Zeroizing<Vec<u8>>,
    pub flags: u32,
}
impl Event {
    /// V2-REQ-002 / V2-RELAY-036: one unusable-link outcome, with a local-only hint.
    pub fn invitation_failure(error: crate::invitations::FetchError) -> Self {
        // A relay TRY_LATER says nothing about the link (not an unusable-link case).
        if error == crate::invitations::FetchError::TryLater {
            return Self::simple(EventKind::Invitation, Outcome::TryLater);
        }
        let mut event = Self::simple(EventKind::Invitation, Outcome::InvitationMiss);
        event.flags = if error.clock_hint().is_some() { 4 } else { 0 };
        event
    }

    pub fn new(kind: EventKind, outcome: Outcome, id: [u8; 32], position: Position) -> Self {
        Self {
            kind,
            outcome,
            id,
            position,
            text: Zeroizing::new(Vec::new()),
            flags: 0,
        }
    }
    pub(super) fn message(
        row: &sigrelay_store::History,
        index: u64,
        total: u64,
    ) -> Result<Self, E> {
        let mut event = Self::new(
            EventKind::Message,
            Outcome::Processed,
            row.payload_id,
            Position {
                seq: index.checked_add(1).ok_or(E::InternalFailure)?,
                ordinal: total,
            },
        );
        event.text = row.text.clone();
        Ok(event)
    }
    pub fn simple(kind: EventKind, outcome: Outcome) -> Self {
        Self::new(kind, outcome, [0; 32], Position { seq: 0, ordinal: 0 })
    }
    pub fn encode(&self) -> Result<Zeroizing<Vec<u8>>, E> {
        let carries_text = matches!(self.kind, EventKind::Message)
            || (matches!(self.kind, EventKind::Send)
                && matches!(self.outcome, Outcome::Pending | Outcome::Expired)
                && self.position.seq != 0);
        if self.text.len() > 16384 || (!carries_text && !self.text.is_empty()) {
            return Err(E::InternalFailure);
        }
        let mut b = Zeroizing::new(Vec::with_capacity(64usize.saturating_add(self.text.len())));
        b.extend(sigrelay_bridge::host::EVENT_VERSION.to_le_bytes());
        b.extend((self.kind as u16).to_le_bytes());
        b.extend((self.outcome as u32).to_le_bytes());
        b.extend(self.id);
        b.extend(self.position.seq.to_le_bytes());
        b.extend(self.position.ordinal.to_le_bytes());
        b.extend(
            u32::try_from(self.text.len())
                .map_err(|_| E::InternalFailure)?
                .to_le_bytes(),
        );
        b.extend(self.flags.to_le_bytes());
        b.extend(self.text.iter());
        Ok(b)
    }
}

#[cfg(test)]
mod tests;
