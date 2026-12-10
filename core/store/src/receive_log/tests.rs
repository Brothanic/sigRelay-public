#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic receive-record fixtures"
)]
//! C10a tests (API freeze §7 L3 row, plan L3): the frame codec, the lookups over real `e`/`y`
//! on the fault model, eviction and the seal count, typed faults, and the §8.1 differential.
//! Shared fixtures here.
use super::*;
use crate::fs::model::{FaultFs, Op};
use crate::fs::Touched;
use crate::log::{Kind as LogKind, Log, Scope};
use crate::trie::{FileContext, HmacKeys, KeyFn, Trie};
use sigrelay_protocol::messaging::{
    receive, Admission, AuthenticatedContent, Outcome, Position, ReceiveError, ReceiveState, DAY,
    HORIZON,
};
use sigrelay_wire::contexts::MessageHeader;
use zeroize::Zeroizing;

mod differential;
mod evict;
mod faults;
mod frame;
mod records;
mod round2;
mod round3;
mod round4;
mod store_fix_2;

const NAMESPACE: [u8; 32] = [8; 32];
const INCARNATION: [u8; 32] = [1; 32];
const VIEW: u8 = 2;
static FP: [u8; 32] = [0x55; 32];
static PAGE: [u8; 32] = [0x66; 32];
/// An empty `j` head.
pub(super) static EMPTY: log::Head = log::Head {
    n: 0,
    tail_segment: 0,
    tail_length: 0,
    first_live_segment: 0,
    first_live_index: 0,
    aux1: 0,
    aux2: 0,
    peaks: Vec::new(),
};

/// The `e` log, the `y` file context and key function of one view.
pub(super) struct View {
    context: FileContext,
    keys: Box<dyn KeyFn>,
}
impl View {
    pub(super) fn new() -> Self {
        Self::with_keys(Box::new(HmacKeys(&FP)))
    }
    pub(super) fn with_keys(keys: Box<dyn KeyFn>) -> Self {
        let context = FileContext::new(
            crate::P::TUPLE,
            crate::P::ENVIRONMENT_ID,
            NAMESPACE,
            INCARNATION,
            VIEW,
        )
        .unwrap();
        Self { context, keys }
    }
    pub(super) fn trie(&self) -> Trie<'_> {
        Trie {
            kind: trie::Kind::Y,
            context: &self.context,
            page_key: &PAGE,
            keys: &*self.keys,
        }
    }
    /// The component bound to `floor`.
    pub(super) fn at(&self, floor: u64) -> ReceiveLog<'_> {
        ReceiveLog::new(e_log(), self.trie(), floor).unwrap()
    }
}
pub(super) fn e_log() -> Log {
    let scope = Scope::new(NAMESPACE, INCARNATION, VIEW, LogKind::Receive).unwrap();
    Log::new(scope, Zeroizing::new([0x42; 32]))
}
pub(super) fn j_log() -> Log {
    let scope = Scope::new(NAMESPACE, INCARNATION, VIEW, LogKind::Junk).unwrap();
    Log::new(scope, Zeroizing::new([0x43; 32]))
}

/// The k-th nonce is k as 24 big-endian bytes.
#[derive(Default)]
pub(super) struct Counter(pub u64);
impl Random for Counter {
    fn fill(&mut self, bytes: &mut [u8]) -> Result<(), crate::Error> {
        bytes.fill(0);
        let n = bytes.len();
        bytes[n - 8..].copy_from_slice(&self.0.to_be_bytes());
        self.0 += 1;
        Ok(())
    }
}

/// One account directory with its nonce source.
pub(super) struct Dir {
    pub fs: FaultFs,
    pub rng: Counter,
}
impl Dir {
    pub(super) fn new() -> Self {
        Self {
            fs: FaultFs::new(7),
            rng: Counter(1),
        }
    }
    /// Stage as a commit does, then sync what it touched.
    pub(super) fn stage(
        &mut self,
        log: &ReceiveLog<'_>,
        heads: &ReceiveHeads,
        j: &log::Head,
        logical: Option<&LogicalRecord>,
        replay: Option<&ReplayRecord>,
    ) -> Result<ReceiveHeads, Error> {
        let mut touched = Touched::default();
        let mut io = Io {
            fs: &mut self.fs,
            random: &mut self.rng,
            touched: &mut touched,
        };
        let next = log.stage(&mut io, heads, j, logical, replay)?;
        touched.sync(&mut self.fs).unwrap();
        Ok(next)
    }
    /// A Processed frame (both records) on an empty `j`.
    pub(super) fn processed(
        &mut self,
        log: &ReceiveLog<'_>,
        heads: &ReceiveHeads,
        (l, r): &(LogicalRecord, ReplayRecord),
    ) -> ReceiveHeads {
        let empty = log::Head::default();
        self.stage(log, heads, &empty, Some(l), Some(r)).unwrap()
    }
    pub(super) fn replay(
        &mut self,
        log: &ReceiveLog<'_>,
        heads: &ReceiveHeads,
        r: &ReplayRecord,
    ) -> ReceiveHeads {
        let empty = log::Head::default();
        self.stage(log, heads, &empty, None, Some(r)).unwrap()
    }
    /// Mutating calls traced so far.
    pub(super) fn mutations(&self) -> usize {
        self.fs.mutation_points().len()
    }
    /// Read calls on `name` traced so far.
    pub(super) fn reads_of(&self, name: &str) -> usize {
        let trace = self.fs.trace();
        trace
            .iter()
            .filter(|c| c.op == Op::Read && c.name == name)
            .count()
    }
}

pub(super) fn id(n: u64) -> [u8; 32] {
    let mut id = [0xa5; 32];
    id[24..].copy_from_slice(&n.to_be_bytes());
    id
}
pub(super) fn digest(payload: u64) -> [u8; 48] {
    let mut d = [0x3c; 48];
    d[40..].copy_from_slice(&payload.to_be_bytes());
    d
}
/// Logical id `n` on payload `payload`, and its pair (key `n`, attempt `n`), both at `deadline`.
pub(super) fn records(n: u64, payload: u64, deadline: u64) -> (LogicalRecord, ReplayRecord) {
    let logical = LogicalRecord {
        logical_id: id(n),
        payload_id: id(1_000_000 + payload),
        schema: 0x8000,
        payload_digest: digest(payload),
        deadline,
    };
    (logical, pair_record(n, deadline))
}
pub(super) fn pair_record(n: u64, deadline: u64) -> ReplayRecord {
    ReplayRecord {
        key_id: id(2_000_000 + n),
        attempt_id: id(3_000_000 + n),
        deadline,
    }
}
/// The first floor at which a record of `deadline` is no longer live.
pub(super) fn past(deadline: u64) -> u64 {
    deadline + HORIZON + 1
}

/// The protocol inputs that classify the envelope of `(l, r)` at a new position.
pub(super) fn envelope(
    (l, r): &(LogicalRecord, ReplayRecord),
    seq: u64,
) -> (MessageHeader, AuthenticatedContent, Admission) {
    let h = MessageHeader {
        context: [1; 32],
        direction: 0x8300,
        item: [2; 48],
        slot: 0,
        key_id: r.key_id,
        k_p0: 1,
        k_p1: 1,
        sender_generation: 1,
        logical_id: l.logical_id,
        attempt_id: r.attempt_id,
        deadline: l.deadline,
        bucket: 0x8700,
    };
    let c = AuthenticatedContent {
        payload_id: l.payload_id,
        schema: l.schema,
        digest: l.payload_digest,
    };
    let a = Admission {
        position: Position { seq, ordinal: seq },
        admitted_at: l.deadline.saturating_sub(DAY),
        retention_days: 30,
        required_k: [0, 0],
        sender_generation: 1,
        key_release_index: 0,
        recipient_side: 0x8201,
        terminal_seq: None,
        entitled: true,
        removed: false,
    };
    (h, c, a)
}
pub(super) fn core(floor: u64, seq: u64) -> sigrelay_protocol::messaging::ReceiveCore {
    let mut s = ReceiveState::empty([1; 32], 0x8300).unwrap();
    s.floor = floor;
    s.processed = Position { seq, ordinal: seq };
    s.core()
}
pub(super) fn equal(a: &[u8; 48], b: &[u8; 48]) -> bool {
    a == b
}

/// Which response [`MemoryRecords`] gives instead of the oracle's.
#[derive(Clone, Copy, Debug)]
pub(super) enum Response {
    Fault(Fault),
    /// `logical` returns the record under another id.
    WrongId,
}
/// Freeze §7 L3 fixture: [`ReceiveRecords`] over the normalized [`ReceiveState`] oracle, with
/// a selectable response for one lookup (0 logical, 1 replay, 2 payload).
pub(super) struct MemoryRecords {
    pub state: ReceiveState,
    pub fail: Option<(u8, Response)>,
}
impl MemoryRecords {
    /// The oracle normalized by its own expiry at its floor.
    pub(super) fn new(state: &ReceiveState) -> Self {
        Self {
            state: state.expire(state.floor).unwrap(),
            fail: None,
        }
    }
    fn check(&self, lookup: u8) -> Result<(), Fault> {
        match self.fail {
            Some((l, Response::Fault(f))) if l == lookup => Err(f),
            _ => Ok(()),
        }
    }
}
impl ReceiveRecords for MemoryRecords {
    fn logical(&self, logical_id: &[u8; 32]) -> Result<Option<LogicalRecord>, Fault> {
        self.check(0)?;
        let found = self.state.logical(logical_id)?;
        Ok(match self.fail {
            Some((0, Response::WrongId)) => found.map(|mut l| {
                l.logical_id[0] ^= 1;
                l
            }),
            _ => found,
        })
    }
    fn replay_used(&self, key_id: &[u8; 32], attempt_id: &[u8; 32]) -> Result<bool, Fault> {
        self.check(1)?;
        self.state.replay_used(key_id, attempt_id)
    }
    fn payload(&self, payload_id: &[u8; 32]) -> Result<Option<(u16, [u8; 48])>, Fault> {
        self.check(2)?;
        self.state.payload(payload_id)
    }
}

/// Two plans are the same decision with the same records.
pub(super) fn same_plan(
    x: &Result<sigrelay_protocol::messaging::ReceivePlan, ReceiveError>,
    y: &Result<sigrelay_protocol::messaging::ReceivePlan, ReceiveError>,
) -> bool {
    match (x, y) {
        (Ok(x), Ok(y)) => {
            let logical = match (&x.add_logical, &y.add_logical) {
                (Some(a), Some(b)) => same_logical(a, b),
                (None, None) => true,
                _ => false,
            };
            let replay = match (&x.add_replay, &y.add_replay) {
                (Some(a), Some(b)) => pair(a) == pair(b) && a.deadline == b.deadline,
                (None, None) => true,
                _ => false,
            };
            x.next == y.next && x.outcome == y.outcome && logical && replay
        }
        (Err(a), Err(b)) => a == b,
        _ => false,
    }
}
pub(super) fn same_logical(a: &LogicalRecord, b: &LogicalRecord) -> bool {
    a.logical_id == b.logical_id
        && a.payload_id == b.payload_id
        && a.schema == b.schema
        && a.payload_digest == b.payload_digest
        && a.deadline == b.deadline
}
/// The `y` file of generation 0 and the first `e` segment of this view.
pub(super) const Y_FILE: &str = "v2-y-00000000.idx";
pub(super) const E_FILE: &str = "v2-e-00000000.seg";

#[test]
fn construction_binds_one_view_of_one_account() {
    let view = View::new();
    assert!(ReceiveLog::new(e_log(), view.trie(), 0).is_ok());
    let wrong_kind = Log::new(
        Scope::new(NAMESPACE, INCARNATION, VIEW, LogKind::History).unwrap(),
        Zeroizing::new([0x42; 32]),
    );
    let other_view = Log::new(
        Scope::new(NAMESPACE, INCARNATION, 1, LogKind::Receive).unwrap(),
        Zeroizing::new([0x42; 32]),
    );
    let other_account = Log::new(
        Scope::new(NAMESPACE, [2; 32], VIEW, LogKind::Receive).unwrap(),
        Zeroizing::new([0x42; 32]),
    );
    let mut x = view.trie();
    x.kind = trie::Kind::X;
    for (e, y) in [
        (wrong_kind, view.trie()),
        (other_view, view.trie()),
        (other_account, view.trie()),
        (e_log(), x),
    ] {
        let refused = ReceiveLog::new(e, y, 0).err();
        assert_eq!(refused, Some(Error::Log(log::Error::Invalid)));
    }
}
