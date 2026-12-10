//! META-042 option B round core (catalog design round 3 as clarified by round 4 and `errata-r4.md`, chunk C2): pure decision logic with no SQL, no clock
//! reads and no wiring; serving and maintenance (C3-C6) call it. The work list itself is the executor's
//! (`maintenance::attempt`), and its block estimate `J` is `maintenance::xids::planned_j` (B3-opus-02 removed the
//! unused pure work-list planner, which still encoded the order and freeze scope before C5B-D1/D2).
//!
//! Units: relay time, wall time and elapsed time are milliseconds (`i64`, as the adapter stores them); full
//! transaction IDs are `u64`; sequence numbers are `i64`; slot numbers are `u32`.
//!
//! Each module cites the design section it implements. Where the round-3 rules differ from the P0 prototype
//! (`p0/relay.py`, `p0/serving.py`), the round-3 rules are implemented and the tests mark the divergence.
pub mod canon;
pub mod clock;
pub mod fetch;
pub mod horizon;
pub mod marker;
pub mod pair;
pub mod parts;
pub mod worklist;
pub mod xid;

/// Every refusal the pure round core can return. The variants map to the design's outcome classes:
/// [`Fault::is_operator_state`] marks the operator states of design 3.8; everything else is a failed block or
/// attempt (retried by the next attempt) or, for serving, the fixed alarm with `Error::Rejected`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Checked arithmetic overflowed or an input was outside its domain (fail closed).
    Arithmetic,
    /// A durable record or map field failed R1a validation (operator state).
    Record,
    /// Pair authority could not be established (3.6; operator state).
    PairAuthority,
    /// The window map or the pool violated a structural rule (R1a/R2; operator state).
    Pool,
    /// `P < P_min` (3.3 startup assertion; operator state).
    PoolBound,
    /// The free list was empty when a block needed a slot (3.3: fixed alarm, failed block).
    FreeListEmpty,
    /// XID-span refusal (accepted 2.5; operator state).
    XidSpan,
    /// XID-age refusal (3.5; operator state).
    XidAge,
    /// `N0 >= att_end - 64` at attempt start: an unsupported XID consumer passed the reservation (3.4; fixed
    /// alarm and a failed attempt).
    ReservationPassed,
    /// A block would exceed its segment's positions (3.4 planning defect; fail closed).
    Positions,
    /// The observed next XID was above a block target before any catalog write (3.4 check 2).
    Overshoot,
    /// A burn reached its iteration cap before its target (3.4 cap exhaustion).
    BurnCap,
    /// A forced XID or the end-of-block XID did not match its position (3.4 checks 4-5; fixed alarm).
    XidMismatch,
    /// A guarded statement's precondition failed (Rule V, 3.2; failed block).
    Precondition,
    /// Canonicalization did not reach the exact FREE state (3.7; failed block, slot stays RETIRING).
    NotCanonical,
    /// A non-head FREE slot is not canonical (R2; operator state).
    FreeSlotDirty,
    /// A mutable-rebuild phase marker is out of range (R1a; operator state).
    Marker,
    /// A message's parts are missing, duplicated or inconsistent (3.10 step 6; fixed alarm, `Rejected`).
    Parts,
    /// The fetch's inputs or probes were inconsistent (3.10; fixed alarm, `Rejected`).
    Fetch,
    /// A storage query failed before its output could be checked.
    FetchQuery,
    /// Accepted 2.4 step 7 failed: a horizon below `B`, a non-normal or unexpected frozen xid, or a pg_xact file
    /// outside the circular interval (META042 C5b; a failed attempt, retried).
    Horizon,
}

impl Fault {
    /// The operator states of design 3.8 (and the R1a/R2 inventory failures they include).
    pub fn is_operator_state(self) -> bool {
        matches!(
            self,
            Fault::Record
                | Fault::PairAuthority
                | Fault::Pool
                | Fault::PoolBound
                | Fault::XidSpan
                | Fault::XidAge
                | Fault::FreeSlotDirty
                | Fault::Marker
        )
    }
}

pub(crate) fn add_i(a: i64, b: i64) -> Result<i64, Fault> {
    a.checked_add(b).ok_or(Fault::Arithmetic)
}
pub(crate) fn sub_i(a: i64, b: i64) -> Result<i64, Fault> {
    a.checked_sub(b).ok_or(Fault::Arithmetic)
}
pub(crate) fn mul_i(a: i64, b: i64) -> Result<i64, Fault> {
    a.checked_mul(b).ok_or(Fault::Arithmetic)
}
pub(crate) fn add_u(a: u64, b: u64) -> Result<u64, Fault> {
    a.checked_add(b).ok_or(Fault::Arithmetic)
}
pub(crate) fn sub_u(a: u64, b: u64) -> Result<u64, Fault> {
    a.checked_sub(b).ok_or(Fault::Arithmetic)
}
pub(crate) fn mul_u(a: u64, b: u64) -> Result<u64, Fault> {
    a.checked_mul(b).ok_or(Fault::Arithmetic)
}
/// Ceiling division of non-negative values; `d` must be positive.
pub(crate) fn ceil_div_u(n: u64, d: u64) -> Result<u64, Fault> {
    let q = n.checked_div(d).ok_or(Fault::Arithmetic)?;
    if n.checked_rem(d).ok_or(Fault::Arithmetic)? == 0 {
        Ok(q)
    } else {
        add_u(q, 1)
    }
}
/// Floor division for relay times (Euclidean, so negative times round down); `d` must be positive.
pub(crate) fn floor_div_i(n: i64, d: i64) -> Result<i64, Fault> {
    if d <= 0 {
        return Err(Fault::Arithmetic);
    }
    n.checked_div_euclid(d).ok_or(Fault::Arithmetic)
}
