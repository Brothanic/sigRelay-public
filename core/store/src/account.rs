//! STORE-ACTIVATION C6a: the account transaction, the bounded logical reads and the root
//! authority seams of the segmented store (API freeze §§1, 4, 5 and the §6 conversions).
//!
//! L5 declares this contract; L6 implements it over the segmented root and L7 consumes it
//! behind internal constructors. Dormant: today's production entry points keep the legacy
//! [`crate::Store`] until the L9 switch.
use crate::pending::PendingDelta;
use crate::{Error, History, Pending};
use sigrelay_protocol::messaging::{
    LogicalRecord, Position, ReceiveCore, ReceiveRecords, ReplayRecord, SendIdentity,
};

mod convert;
pub(crate) use convert::fs_error;
pub use convert::{log_fault, receive_log_fault, trie_fault};

/// A 32-byte logical, payload or record id.
pub type Id = [u8; 32];

/// The bounded scalars of one view at one authenticated revision. Constructed by the store.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct State {
    pub revision: u64,
    pub core: ReceiveCore,
    pub cursor: Position,
}

/// A view commit: the successor core and cursor and the owned component changes.
#[non_exhaustive]
pub struct ViewUpdate {
    pub core: ReceiveCore,
    pub cursor: Position,
    pub changes: Changes,
}

/// The optional component appends of one commit and the pending delta. The default has every
/// append absent and an empty delta.
#[non_exhaustive]
#[derive(Default)]
pub struct Changes {
    pub history: Option<History>,
    pub logical: Option<LogicalRecord>,
    pub replay: Option<ReplayRecord>,
    pub evidence: Option<Evidence>,
    pub pending: PendingDelta,
}

impl ViewUpdate {
    pub fn new(core: ReceiveCore, cursor: Position, changes: Changes) -> Self {
        Self {
            core,
            cursor,
            changes,
        }
    }
}

/// Retained inert evidence, identified by its envelope (design §1.6).
pub enum Evidence {
    Authentic {
        class: AuthClass,
        position: Position,
        envelope: Vec<u8>,
    },
    Junk {
        position: Position,
        envelope: Vec<u8>,
        receiver_time: u64,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthClass {
    Conflict,
    Content,
    Policy,
}

/// The volatile repeat counters one decision adds: all zero, or exactly one field 1.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Counts {
    pub q_repeats: u64,
    pub j_repeats: u64,
    pub j_unrecorded: u64,
}

/// What a transaction callback decided.
#[allow(
    clippy::large_enum_variant,
    reason = "API freeze §1 shape: the owned update moves out of the callback once"
)]
pub enum Decision<T> {
    /// No logical change; `T` is returned and the counts accumulate in memory.
    Observe(T, Counts),
    /// Publish this update; on durable success `T` is returned.
    Commit(ViewUpdate, T, Counts),
}

/// A durable commit: the new view revision, the history index it appended, if any, and the
/// history total from the same new head.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Committed {
    pub revision: u64,
    pub history_index: Option<u64>,
    pub history_total: u64,
}

/// The outcome classes of a failed transaction (API freeze §6).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TxError {
    /// The entry barrier failed with this step error (even Indeterminate); no new save.
    Barrier(Error),
    /// The previous logical root stands. Write-free validation preserves both flags.
    /// Tracked or potentially effective staging requires settle under the account lock.
    Refused(Error),
    /// This save's root publication is uncertain until settle.
    PublicationUnknown,
}

/// One view's account transaction (API freeze §1). Static dispatch.
pub trait Store {
    /// The serialized diagnostic read; performs no settle.
    fn load(&self) -> Result<State, Error>;
    /// One authenticated revision for the callback; returns the settled bit sampled in the
    /// same lock hold.
    fn read<T>(
        &self,
        f: impl FnOnce(&State, &dyn Lookup) -> Result<T, Error>,
    ) -> Result<(T, bool), Error>;
    /// Settle as required, then run the callback once on the selected root and publish a
    /// commit decision. `Some(expected_view)` must equal the view's revision.
    fn transact<T>(
        &self,
        expected_view: Option<u64>,
        f: impl FnOnce(&State, &dyn Lookup) -> Result<Decision<T>, Error>,
    ) -> Result<(Option<Committed>, T, bool), TxError>;
    /// Run every required settle step; idempotent.
    fn barrier(&self) -> Result<(), Error>;
    /// Both shared flags clear, sampled under the account mutex without I/O.
    fn settled(&self) -> Result<bool, Error>;
}

/// Bounded logical reads bound to one authenticated root (API freeze §4). Side-effect free.
pub trait Lookup {
    fn records(&self) -> &dyn ReceiveRecords;
    fn history(&self, index: u64) -> Result<Option<History>, Error>;
    fn history_len(&self) -> u64;
    fn find_payload(&self, id: &Id) -> Result<Option<(u64, History)>, Error>;
    fn quarantined(&self, envelope: &[u8]) -> Result<bool, Error>;
    fn junk_retained(&self, envelope: &[u8]) -> Result<bool, Error>;
    fn junk_budget_left(&self, receiver_time: u64) -> (u16, u32);
    fn pending_len(&self) -> u16;
    fn pending_identity_at(&self, index: u16) -> Option<SendIdentity>;
    fn pending(&self, logical_id: &Id) -> Result<Option<Pending>, Error>;
    fn pending_at(&self, index: u16) -> Result<Option<Pending>, Error>;
}

/// Owned, validated network authority and its bundle revision from one read (API freeze §5).
/// No Debug: the authority owns secrets.
#[cfg(feature = "proto-network")]
pub struct NetworkState {
    pub bundle_revision: u64,
    pub authority: crate::network_authority::NetworkAuthority,
}

/// Bounded authority reads and the Local→Ready peer setup of a network account.
#[cfg(feature = "proto-network")]
pub trait NetworkRoot {
    fn network_state(&self) -> Result<NetworkState, Error>;
    fn initialize_peer(
        &self,
        expected_bundle_revision: u64,
        key_id: [u8; 32],
        public: [u8; 1216],
    ) -> Result<u64, Error>;
}

/// The bounded authority read of a reference account.
#[cfg(feature = "proto-authority")]
pub trait ReferenceRoot {
    fn reference_authority(&self) -> Result<crate::development::DevelopmentAuthority, Error>;
}

#[cfg(test)]
mod tests;
