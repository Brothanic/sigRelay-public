//! Read and reconcile the current store's pending-send rows.
use super::*;
use sigrelay_wire::codec::Kind;

pub(crate) struct PendingMessage {
    pub(crate) id: [u8; 32],
    pub(crate) expired: bool,
    pub(crate) text: Zeroizing<Vec<u8>>,
}

pub(super) fn make_pending_room(state: &mut Snapshot, now: u64) -> Vec<[u8; 32]> {
    // Snapshot::validate caps the outgoing pending list at 256 rows.
    let mut retired = Vec::new();
    if state.pending.len() == 256 {
        state.pending.retain(|row| {
            if row.identity.may_emit(now) {
                return true;
            }
            retired.push(row.identity.logical_id);
            false
        });
    }
    retired
}

impl<S: Store> Client<S> {
    pub(crate) fn pending_list(
        &mut self,
        index: u64,
        clock: u64,
        is_admitted: impl Fn(&[u8; 32]) -> bool,
    ) -> Result<(u64, Option<PendingMessage>), Error> {
        let state = self.snapshot()?;
        let now = clock.max(state.receiver.floor).max(self.expiry_floor);
        let rows = state
            .pending
            .iter()
            .filter(|row| !is_admitted(&row.identity.logical_id));
        let total = u64::try_from(rows.clone().count()).map_err(|_| Error::Rejected)?;
        let row = if index < total {
            rows.clone()
                .nth(usize::try_from(index).map_err(|_| Error::Rejected)?)
                .map(|row| pending_message(row, now))
                .transpose()?
        } else {
            None
        };
        if row.as_ref().is_some_and(|message| message.expired) {
            self.expiry_floor = now;
        }
        Ok((total, row))
    }

    pub(super) fn resend_state(
        &mut self,
        id: &[u8; 32],
        clock: u64,
    ) -> Result<(Snapshot, usize), Error> {
        let mut state = self.snapshot()?;
        let now = clock.max(state.receiver.floor).max(self.expiry_floor);
        let Some(index) = pending_index(&state, id) else {
            return Err(if self.retired_expired.contains(id) {
                Error::Expired
            } else {
                Error::NotPending
            });
        };
        let row = state.pending.get(index).ok_or(Error::Rejected)?;
        if !row.identity.may_emit(now) {
            self.record_expiry(now);
            return Err(Error::Expired);
        }
        state.receiver.floor = now;
        Ok((state, index))
    }

    pub(super) fn record_expiry(&mut self, now: u64) {
        // Expiry is already known. Save the floor for reopen when possible.
        // The session floor prevents further emissions even if this write fails.
        self.expiry_floor = self.expiry_floor.max(now);
        let Ok(mut state) = self.snapshot() else {
            return;
        };
        if now > state.receiver.floor {
            state.receiver.floor = now;
            // commit records a failed write for the next command's storage barrier.
            let _ = self.commit(state);
        }
    }

    pub(crate) fn acknowledge_expired(&mut self, id: &[u8; 32], clock: u64) -> Result<(), Error> {
        let mut state = self.snapshot()?;
        let Some(index) = pending_index(&state, id) else {
            return if self.retired_expired.contains(id) {
                Ok(())
            } else {
                Err(Error::NotPending)
            };
        };
        let now = clock.max(state.receiver.floor).max(self.expiry_floor);
        let row = state.pending.get(index).ok_or(Error::Rejected)?;
        if row.identity.may_emit(now) {
            return Err(Error::Rejected);
        }
        self.expiry_floor = now;
        state.pending.remove(index);
        state.receiver.floor = now;
        let committed = self.commit(state);
        if matches!(committed, Ok(()) | Err(Error::Indeterminate)) {
            self.retired_expired.insert(*id);
        }
        committed
    }

    pub(crate) fn remove_known_admission(&mut self, id: &[u8; 32]) -> Result<(), Error> {
        let mut state = self.snapshot()?;
        if let Some(index) = pending_index(&state, id) {
            state.pending.remove(index);
            self.commit(state)?;
        }
        Ok(())
    }
}

fn pending_index(state: &Snapshot, id: &[u8; 32]) -> Option<usize> {
    state
        .pending
        .iter()
        .position(|row| &row.identity.logical_id == id)
}

/// A.6 chat text (V2-WIRE-006); only this schema is ever exposed as pending text.
const CHAT_SCHEMA: [u8; 2] = 0x8000u16.to_be_bytes();

fn pending_message(row: &Pending, now: u64) -> Result<PendingMessage, Error> {
    // The wire decoder checks bounds, UTF-8 and zero padding. In PROTO it also accepts the A.18
    // reference schema 0x8001 (V2-LC-005), whose bytes include a content key, so the chat schema
    // is checked here.
    let content = Object::decode(&row.content, boundary()).map_err(|_| Error::Rejected)?;
    let body = content.core().body();
    let chat = body.get(8..10) == Some(CHAT_SCHEMA.as_slice());
    if content.core().kind() != Kind::EncryptedContent || !chat {
        return Err(Error::Rejected);
    }
    let length = u32::from_be_bytes(
        body.get(50..54)
            .ok_or(Error::Rejected)?
            .try_into()
            .map_err(|_| Error::Rejected)?,
    );
    let end = 60usize
        .checked_add(usize::try_from(length).map_err(|_| Error::Rejected)?)
        .ok_or(Error::Rejected)?;
    Ok(PendingMessage {
        id: row.identity.logical_id,
        expired: !row.identity.may_emit(now),
        text: Zeroizing::new(body.get(60..end).ok_or(Error::Rejected)?.to_vec()),
    })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "synthetic pending rows"
    )]
    use super::*;

    fn row(content: &[u8]) -> Pending {
        Pending {
            identity: SendIdentity::new([1; 32], [2; 32], 1_000).unwrap(),
            content: Zeroizing::new(content.to_vec()),
            attempts: vec![[3; 32]],
            envelope: Vec::new(),
        }
    }

    /// WFA-OPUS-04: a stored A.6 row with the A.18 reference schema never becomes pending text,
    /// although the PROTO decoder accepts it.
    #[test]
    fn pending_text_requires_the_chat_schema() {
        let chat = messaging::content(&[2; 32], 1_000, "hi", boundary()).unwrap();
        let message = pending_message(&row(&chat), 1_000).unwrap();
        assert_eq!(message.text.as_slice(), b"hi");

        let mut reference = sigrelay_wire::SelectedWireProfile::TUPLE.to_vec();
        reference.extend(0x9021u16.to_be_bytes());
        reference.extend([4; 32]); // Content id
        reference.extend([5; 32]); // Synthetic content key
        reference.extend([6; 48]); // Fingerprint
        reference.extend(123u64.to_be_bytes());
        reference.extend(65_536u32.to_be_bytes());
        reference.extend(1u32.to_be_bytes());
        reference.extend(10u32.to_be_bytes());
        reference.extend(b"text/plain");
        reference.extend(1u16.to_be_bytes()); // Absent file name

        // Same 256 bucket: rewrite the schema, the payload length and the payload after the
        // 16-octet frame prefix (A.6 body: schema at 8, length at 50, padded payload at 60).
        let mut content = chat.to_vec();
        content[24..26].copy_from_slice(&0x8001u16.to_be_bytes());
        let length = u32::try_from(reference.len()).unwrap();
        content[66..70].copy_from_slice(&length.to_be_bytes());
        content[76..76 + reference.len()].copy_from_slice(&reference);
        let decoded = Object::decode(&content, boundary());
        assert_eq!(decoded.is_ok(), cfg!(feature = "v2-dev-2-proto"));
        assert!(matches!(
            pending_message(&row(&content), 1_000),
            Err(Error::Rejected)
        ));
    }
}
