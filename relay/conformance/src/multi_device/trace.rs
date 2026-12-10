//! The chunk-0 trace (multi-device plan, "Implementation order", row 0): two accounts with siblings on both
//! sides and one relationship, with the expected observation of every step at its signed stream position, and who
//! receives it.
//!
//! It is policy-independent: no step depends on an open owner decision. Its assumptions:
//! - The removal is an accepted one: it has a valid signer with `device_set_management`, and an independent
//!   enabled management grant survives it (A6, V2-DEV-022, V2-DEV-025). `Roles` does not encode that grant.
//! - No gap notice is involved (G-3).
//! - The only model inference a step relies on is the sender-control successor timing after Alice's rotation slot
//!   (SQ-4).
//!
//! Generations are those of a fresh open: login generation 1 (A.12a, V2-DEV-012) and sender-control generation 1
//! (the responder seed of A.21). Identifiers and keys are fixture values.
//!
//! Schedule. The trace holds every release of its signed schedule up to its last one, in release order, and
//! [`check_schedule`] verifies that:
//! - day0 is the UTC day of open, Alice's slot offset is 01:00 and Bob's 12:00 ([`OFFSET_ALICE`], [`OFFSET_BOB`]),
//!   so on each day n >= 1 Alice's `SLOT` n is released before Bob's (V2-SCHED-004, V2-SCHED-020); both
//!   `BOOTSTRAP` items are released at open on day 0 (V2-BOOT-020);
//! - every decoy draw is 0, which the Poisson draw of V2-SCHED-021 allows, and there is no emergency, reserve
//!   release or replacement, so each side's A index after its `SLOT` n is n (V2-BOOT-020, V2-SCHED-022);
//! - the trace runs from open to Alice's rotation `SLOT` 7 at 01:00 on day 7; the steps after it happen before
//!   Bob's `SLOT` 7 at 12:00 that day, so Bob's sender-control generation is still 1.
//!
//! Further assumptions about time: both accounts keep custody for 14 days (V2-RECV-006) and markers stay at least
//! 31 days (I7), so nothing listed expires within the trace. The model has no clock: relay time stays at the
//! fixture clock and every header carries the fixture deadline, so the trace asserts no deadline outcome
//! (`model_orders_deadline_before_currency` covers that check). Login rotations other than A2's are left out; they
//! are account-internal and move no position or index (V2-DEV-011).
//!
//! The peer view compares a projection of each listing: positions, logical id tags, sender-control generations and
//! markers. It is no evidence of byte, size or timing independence (V2-ID-020).
use super::{
    fixture, Currency, DirectionSpec, Entry, Id, Listed, Model, ModelError, Outcome, Refused,
    Release, ReleaseKind, Roles, Session, Side,
};
use std::ops::RangeInclusive;

pub const ALICE: Id = [0xA0; 32];
pub const BOB: Id = [0xB0; 32];
pub const A1: Id = [0xA1; 32];
pub const A2: Id = [0xA2; 32];
/// Enrolled after the relationship is open, then added future-only.
pub const A3: Id = [0xA3; 32];
pub const B1: Id = [0xB1; 32];
/// Messaging-only at enrollment (owner O4 opt-in), later control-only.
pub const B2: Id = [0xB2; 32];
pub const RELATIONSHIP: Id = [0x52; 32];
/// Alice's private sending route and Bob's incoming queue (`P0_TO_P1`: Alice is P0).
pub const ROUTE_AB: Id = [0x31; 32];
pub const QUEUE_B: Id = [0x41; 32];
/// Bob's private sending route and Alice's incoming queue.
pub const ROUTE_BA: Id = [0x32; 32];
pub const QUEUE_A: Id = [0x42; 32];
/// Alice's route at open: Bob's `BOOTSTRAP` key, indices (0, 0).
pub const CURRENCY_AB: Currency = Currency {
    context: [0x51; 32],
    direction: 0x8300,
    item: [0x61; 48],
    key_id: [0x71; 32],
    indices: [0, 0],
};
/// Bob's route at open: Alice's `BOOTSTRAP` key, indices (0, 0).
pub const CURRENCY_BA: Currency = Currency {
    context: [0x52; 32],
    direction: 0x8301,
    item: [0x62; 48],
    key_id: [0x72; 32],
    indices: [0, 0],
};
pub const ALICE_BOOTSTRAP: Release = Release {
    kind: ReleaseKind::Bootstrap,
    item: CURRENCY_BA.item,
    key_id: CURRENCY_BA.key_id,
};
pub const BOB_BOOTSTRAP: Release = Release {
    kind: ReleaseKind::Bootstrap,
    item: CURRENCY_AB.item,
    key_id: CURRENCY_AB.key_id,
};
/// Side `account`'s `SLOT` n (n from 1 to 255) as fixture values: a rotation slot when n mod 7 = 0
/// (V2-SCHED-003), with its own receive key (V2-SCHED-002). Its item and key id start with the account's first byte
/// and n.
pub fn slot(account: Id, n: u64) -> Release {
    let [who, ..] = account;
    let n8 = u8::try_from(n).unwrap_or(u8::MAX);
    let tag = |i: usize, fill: u8| match i {
        0 => who,
        1 => n8,
        _ => fill,
    };
    Release {
        kind: if n.is_multiple_of(7) {
            ReleaseKind::RotationSlot
        } else {
            ReleaseKind::Slot
        },
        item: std::array::from_fn(|i| tag(i, 0x60)),
        key_id: std::array::from_fn(|i| tag(i, 0x70)),
    }
}
/// Alice's route when Alice's newest released A index is `a` and Bob's is `b`: Bob's newest key, from his `SLOT` b
/// or, for b = 0, his `BOOTSTRAP`, and indices (a, b) (V2-RECV-001). With no off-slot release a side's A index is
/// its newest slot's n.
pub fn ab(a: u64, b: u64) -> Currency {
    let key = if b == 0 { BOB_BOOTSTRAP } else { slot(BOB, b) };
    Currency {
        item: key.item,
        key_id: key.key_id,
        indices: [a, b],
        ..CURRENCY_AB
    }
}
/// Bob's route at A indices (a, b): Alice's newest key, from her `SLOT` a or, for a = 0, her `BOOTSTRAP`.
pub fn ba(a: u64, b: u64) -> Currency {
    let key = if a == 0 {
        ALICE_BOOTSTRAP
    } else {
        slot(ALICE, a)
    };
    Currency {
        item: key.item,
        key_id: key.key_id,
        indices: [a, b],
        ..CURRENCY_BA
    }
}
/// Milliseconds per schedule day (V2-SCHED-004).
pub const DAY: u64 = 86_400_000;
/// Alice's slot offset, drawn at open: 01:00.
pub const OFFSET_ALICE: u64 = 3_600_000;
/// Bob's slot offset, drawn at open: 12:00.
pub const OFFSET_BOB: u64 = 43_200_000;
pub const AB: DirectionSpec = DirectionSpec {
    route: ROUTE_AB,
    queue: QUEUE_B,
    sender: ALICE,
    recipient: BOB,
    currency: CURRENCY_AB,
    sender_control_generation: 1,
};
pub const BA: DirectionSpec = DirectionSpec {
    route: ROUTE_BA,
    queue: QUEUE_A,
    sender: BOB,
    recipient: ALICE,
    currency: CURRENCY_BA,
    sender_control_generation: 1,
};

/// The account of a trace device.
pub fn account_of(device: Id) -> Option<Id> {
    match device {
        A1 | A2 | A3 => Some(ALICE),
        B1 | B2 => Some(BOB),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Enroll {
        device: Id,
        roles: Roles,
    },
    Open,
    /// A release by side `account` of the trace's relationship.
    Release {
        account: Id,
        release: Release,
    },
    AddMember {
        device: Id,
    },
    RotateLogin {
        device: Id,
    },
    SetRoles {
        device: Id,
        roles: Roles,
    },
    Remove {
        device: Id,
    },
    /// A header for `message` (logical id tag) with attempt id tag `attempt` under `currency`, naming
    /// sender-control generation `control`. A refresh keeps the logical tag and takes a new attempt tag
    /// (V2-RECV-030, V2-RECV-031).
    Submit {
        s: Session,
        route: Id,
        message: u8,
        attempt: u8,
        currency: Currency,
        control: u64,
    },
    Fetch {
        s: Session,
        queue: Id,
        after: u64,
    },
    Cursor {
        s: Session,
        queue: Id,
        seq: u64,
        ordinal: u64,
    },
}

/// Who receives a step's observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    /// An account-internal control step: no peer-visible event (V2-ID-022).
    Internal,
    /// A release: its marker reaches both accounts' queues (V2-SCHED-020).
    Relationship,
    /// Only the submitting device (V2-ID-023).
    Submitter,
    /// The reading device. Listed entries are the other account's peer-visible stream and must not depend on
    /// which sibling sent them (V2-ID-020, V2-ID-021). Floors, cursors and refusals stay account-internal.
    Reader,
}
impl Action {
    pub fn visibility(&self) -> Visibility {
        match self {
            Self::Release { .. } => Visibility::Relationship,
            Self::Submit { .. } => Visibility::Submitter,
            Self::Fetch { .. } | Self::Cursor { .. } => Visibility::Reader,
            _ => Visibility::Internal,
        }
    }
}

/// One listed entry as the trace records it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Seen {
    /// Logical id tag, header sender-control generation, message ordinal.
    Envelope { tag: u8, control: u64, ordinal: u64 },
    /// Releasing side and its A index.
    Marker { side: Side, a_index: u64 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Observation {
    /// A control step's result; a login rotation reports the new generation.
    Control(Result<Option<u64>, ModelError>),
    /// A release's result: the side's new A index.
    Released(Result<u64, ModelError>),
    Submitted(Outcome),
    /// Listed entries at their stream positions, in order.
    Listed(Result<Vec<(u64, Seen)>, Refused>),
    Cursor(Result<(), Refused>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step {
    pub action: Action,
    pub expect: Observation,
}

/// The first step at which a replay differs from the trace.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Divergence {
    pub index: usize,
    pub action: Action,
    pub expected: Observation,
    pub actual: Observation,
}

/// The chunk-0 trace with Alice's first two messages sent by `A1` and `A2` and the post-rotation one by `A1`.
pub fn chunk0() -> Vec<Step> {
    with_senders([A1, A2], A1)
}

/// The chunk-0 trace with Alice's first two messages (`0x11`, `0x12`) sent by `first` and her message `0x14`
/// sent by `after_rotation`, after A2's login rotation (A1 at login generation 1, A2 at 2). Every assignment must
/// give Bob the same listings.
pub fn with_senders(first: [Id; 2], after_rotation: Id) -> Vec<Step> {
    let mut steps = enroll_and_open();
    steps.extend(sibling_sends(first));
    steps.extend(login_rotation(after_rotation));
    steps.extend(first_slots());
    steps.extend(daily_slots(2..=6));
    steps.extend(control_rotation());
    steps.extend(future_only_addition());
    steps.extend(removal());
    steps.extend(messaging_disabled());
    steps
}

/// Both sides' `SLOT`s of `days`, in the trace's daily order: Alice's, then Bob's. Each side's A index is the slot's
/// n. No other step happens on these days.
pub fn daily_slots(days: RangeInclusive<u64>) -> Vec<Step> {
    days.flat_map(|n| [rel(ALICE, slot(ALICE, n), n), rel(BOB, slot(BOB, n), n)])
        .collect()
}

/// For the engine adapters' envelope-only comparison only, not the signed schedule: side `account`'s own `SLOT`s 1
/// to `through` in `relationship`. The other side's slots of those days, which the signed schedule also releases
/// (see [`chunk0`]), are left out, so the route keeps the engine fixture's key and only the indices move. Returns
/// the side's new A index.
pub fn own_slots(
    model: &mut Model,
    relationship: Id,
    account: Id,
    through: u64,
) -> Result<u64, ModelError> {
    for n in 1..=through {
        model.release(relationship, account, slot(account, n))?;
    }
    model
        .a_index(relationship, account)
        .ok_or(ModelError::Unknown)
}

/// The signed `not_before` of side `account`'s `SLOT` n in ms after day0 (V2-SCHED-004), for the trace's sides.
pub fn not_before(account: Id, n: u64) -> Option<u64> {
    let offset = match account {
        ALICE => OFFSET_ALICE,
        BOB => OFFSET_BOB,
        _ => return None,
    };
    n.checked_mul(DAY)?.checked_add(offset)
}

/// A trace release out of the signed schedule (see [`check_schedule`]). `index` counts releases.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScheduleError {
    /// A release by an account that is not a side of the trace.
    Unknown { index: usize },
    /// A second `BOOTSTRAP` of `account`, or a `SLOT` while `account` has not released its `BOOTSTRAP` at open.
    Bootstrap { index: usize, account: Id },
    /// The release is `account`'s next `SLOT`, n (V2-SCHED-025), and its rotation label does not match
    /// n mod 7 = 0 (V2-SCHED-003).
    Rotation { index: usize, account: Id, n: u64 },
    /// An `OFF_SLOT` release: the trace draws no decoy and makes no emergency.
    OffSlot { index: usize },
    /// `account`'s `SLOT` n has an earlier `not_before` than this release but is not released before it
    /// (V2-SCHED-004, V2-SCHED-020).
    Missing { index: usize, account: Id, n: u64 },
}

/// The releases of `steps`, in trace order.
pub fn releases(steps: &[Step]) -> Vec<(Id, ReleaseKind)> {
    steps
        .iter()
        .filter_map(|s| match s.action {
            Action::Release { account, release } => Some((account, release.kind)),
            _ => None,
        })
        .collect()
}

/// Checks that `releases`, in order, are exactly the releases of the trace's signed schedule up to the last one:
/// both `BOOTSTRAP`s at open, each side's `SLOT`s in predecessor order with rotation labels at n mod 7 = 0, and
/// before each `SLOT` every slot of either side with an earlier `not_before`. Returns the slots released per side,
/// Alice's first.
pub fn check_schedule(releases: &[(Id, ReleaseKind)]) -> Result<[u64; 2], ScheduleError> {
    let sides = [(ALICE, Side::P0), (BOB, Side::P1)];
    let mut boot = [false, false];
    let mut slots = [0u64, 0];
    for (index, &(account, kind)) in releases.iter().enumerate() {
        let side = match account {
            ALICE => Side::P0,
            BOB => Side::P1,
            _ => return Err(ScheduleError::Unknown { index }),
        };
        let bootstrap = ScheduleError::Bootstrap { index, account };
        let n = match kind {
            ReleaseKind::Bootstrap if side.of(boot) => return Err(bootstrap),
            ReleaseKind::Bootstrap => {
                side.set(&mut boot, true);
                continue;
            }
            ReleaseKind::OffSlot => return Err(ScheduleError::OffSlot { index }),
            ReleaseKind::Slot | ReleaseKind::RotationSlot => side.of(slots).saturating_add(1),
        };
        if (kind == ReleaseKind::RotationSlot) != n.is_multiple_of(7) {
            return Err(ScheduleError::Rotation { index, account, n });
        }
        let unknown = ScheduleError::Unknown { index };
        let at = not_before(account, n).ok_or(unknown)?;
        for (other, s) in sides {
            if !s.of(boot) {
                return Err(ScheduleError::Bootstrap {
                    index,
                    account: other,
                });
            }
            let due = s.of(slots).saturating_add(1);
            if not_before(other, due).is_some_and(|t| t < at) {
                return Err(ScheduleError::Missing {
                    index,
                    account: other,
                    n: due,
                });
            }
        }
        side.set(&mut slots, n);
    }
    Ok(slots)
}

/// A fresh model at the trace's relay time.
pub fn model() -> Model {
    Model::new(fixture::CLOCK)
}

/// Applies `steps` to `model` and returns every actual observation, stopping at the first divergence.
pub fn replay(model: &mut Model, steps: &[Step]) -> Result<Vec<Observation>, Box<Divergence>> {
    let mut out = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        let actual = apply(model, &step.action);
        if actual != step.expect {
            return Err(Box::new(Divergence {
                index,
                action: step.action,
                expected: step.expect.clone(),
                actual,
            }));
        }
        out.push(actual);
    }
    Ok(out)
}

/// The listings that devices of `account` received, in trace order (its peer-visible view of the other side).
pub fn peer_view(steps: &[Step], observed: &[Observation], account: Id) -> Vec<Observation> {
    steps
        .iter()
        .zip(observed)
        .filter(|(step, _)| {
            matches!(step.action, Action::Fetch { s, .. } if account_of(s.device) == Some(account))
        })
        .map(|(_, o)| o.clone())
        .collect()
}

pub fn apply(model: &mut Model, action: &Action) -> Observation {
    let done = |r: Result<(), ModelError>| Observation::Control(r.map(|()| None));
    match *action {
        Action::Enroll { device, roles } => match account_of(device) {
            Some(account) => done(model.enroll(device, account, 1, roles)),
            None => done(Err(ModelError::Unknown)),
        },
        Action::Open => done(model.open(RELATIONSHIP, [AB, BA])),
        Action::Release { account, release } => {
            Observation::Released(model.release(RELATIONSHIP, account, release))
        }
        Action::AddMember { device } => done(model.add_member(device, RELATIONSHIP)),
        Action::RotateLogin { device } => {
            Observation::Control(model.rotate_login(device).map(Some))
        }
        Action::SetRoles { device, roles } => done(model.set_roles(device, roles)),
        Action::Remove { device } => done(model.remove(device)),
        Action::Submit {
            s,
            route,
            message,
            attempt,
            currency,
            control,
        } => {
            let header = fixture::attempt(&currency, control, message, attempt);
            Observation::Submitted(model.submit(s, route, &header))
        }
        Action::Fetch { s, queue, after } => {
            Observation::Listed(model.fetch(s, queue, after).map(|rows| seen(&rows)))
        }
        Action::Cursor {
            s,
            queue,
            seq,
            ordinal,
        } => Observation::Cursor(model.cursor(s, queue, seq, ordinal)),
    }
}

fn seen(rows: &[Listed]) -> Vec<(u64, Seen)> {
    rows.iter()
        .map(|r| {
            let what = match r.entry {
                Entry::Envelope { ordinal, header } => {
                    let [tag, ..] = header.logical_id;
                    Seen::Envelope {
                        tag,
                        control: header.sender_generation,
                        ordinal,
                    }
                }
                Entry::Marker(m) => Seen::Marker {
                    side: m.side,
                    a_index: m.side_a_index,
                },
            };
            (r.seq, what)
        })
        .collect()
}

// Row helpers. A device sends on its account's route and reads its account's incoming queue.
fn session(device: Id, login_generation: u64) -> Session {
    Session {
        device,
        login_generation,
    }
}
fn own(device: Id) -> (Id, Id) {
    if account_of(device) == Some(ALICE) {
        (ROUTE_AB, QUEUE_A)
    } else {
        (ROUTE_BA, QUEUE_B)
    }
}
fn step(action: Action, expect: Observation) -> Step {
    Step { action, expect }
}
fn ctl(action: Action, generation: Option<u64>) -> Step {
    step(action, Observation::Control(Ok(generation)))
}
fn enroll(device: Id, roles: Roles) -> Step {
    ctl(Action::Enroll { device, roles }, None)
}
fn rel(account: Id, release: Release, a_index: u64) -> Step {
    let action = Action::Release { account, release };
    step(action, Observation::Released(Ok(a_index)))
}
fn send(
    device: Id,
    login: u64,
    message: u8,
    currency: Currency,
    control: u64,
    expect: Outcome,
) -> Step {
    attempt(device, login, (message, message), currency, control, expect)
}
/// A refresh or other new attempt of logical send `message` with attempt tag `tag` (V2-RECV-031).
fn attempt(
    device: Id,
    login: u64,
    (message, tag): (u8, u8),
    currency: Currency,
    control: u64,
    expect: Outcome,
) -> Step {
    let (route, _) = own(device);
    let action = Action::Submit {
        s: session(device, login),
        route,
        message,
        attempt: tag,
        currency,
        control,
    };
    step(action, Observation::Submitted(expect))
}
fn read(device: Id, login: u64, after: u64, expect: Result<Vec<(u64, Seen)>, Refused>) -> Step {
    let (_, queue) = own(device);
    let s = session(device, login);
    let action = Action::Fetch { s, queue, after };
    step(action, Observation::Listed(expect))
}
fn list(device: Id, login: u64, after: u64, expect: &[(u64, Seen)]) -> Step {
    read(device, login, after, Ok(expect.to_vec()))
}
fn commit(device: Id, login: u64, seq: u64, ordinal: u64, accepted: bool) -> Step {
    let (_, queue) = own(device);
    let s = session(device, login);
    let action = Action::Cursor {
        s,
        queue,
        seq,
        ordinal,
    };
    let result = if accepted { Ok(()) } else { Err(Refused) };
    step(action, Observation::Cursor(result))
}
fn ok(seq: u64, ordinal: u64) -> Outcome {
    Outcome::Admitted { seq, ordinal }
}
fn stale(marker: u64) -> Outcome {
    Outcome::StaleRefresh { marker }
}
/// An envelope entry: position, tag, sender-control generation, ordinal.
fn e(seq: u64, tag: u8, control: u64, ordinal: u64) -> (u64, Seen) {
    let what = Seen::Envelope {
        tag,
        control,
        ordinal,
    };
    (seq, what)
}
/// A marker entry: position, releasing side, its A index.
fn m(seq: u64, side: Side, a_index: u64) -> (u64, Seen) {
    (seq, Seen::Marker { side, a_index })
}
/// Login generations after A2's rotation.
fn login_after_rotation(device: Id) -> u64 {
    if device == A2 {
        2
    } else {
        1
    }
}
const REJECTED: Outcome = Outcome::Rejected;
const P0: Side = Side::P0;
const P1: Side = Side::P1;

/// Positions 1 and 2 of both queues are the `BOOTSTRAP` markers (event 0, A indices stay 0).
fn enroll_and_open() -> Vec<Step> {
    vec![
        enroll(A1, Roles::BOTH),
        enroll(A2, Roles::BOTH),
        enroll(B1, Roles::BOTH),
        enroll(B2, Roles::MESSAGING_ONLY),
        // Both directions together; all four enrolled siblings are members from (0, 0).
        ctl(Action::Open, None),
        rel(ALICE, ALICE_BOOTSTRAP, 0),
        rel(BOB, BOB_BOOTSTRAP, 0),
    ]
}

/// Two siblings send on one route: one sequence, one sender-control generation, no device field.
fn sibling_sends(first: [Id; 2]) -> Vec<Step> {
    let [x, y] = first;
    let start = [m(1, P0, 0), m(2, P1, 0), e(3, 0x11, 1, 1), e(4, 0x12, 1, 2)];
    vec![
        send(x, 1, 0x11, CURRENCY_AB, 1, ok(3, 1)),
        send(y, 1, 0x12, CURRENCY_AB, 1, ok(4, 2)),
        list(B1, 1, 0, &start),
        list(B2, 1, 0, &start),
        commit(B1, 1, 4, 2, true),
        // B2's own cursor: a cursor shared by siblings would refuse this as moving backwards.
        commit(B2, 1, 3, 1, true),
    ]
}

/// MD-OPUS-01: a daily login rotation of one sibling leaves the relationship's sender-control generation alone.
fn login_rotation(after_rotation: Id) -> Vec<Step> {
    let login = login_after_rotation(after_rotation);
    vec![
        ctl(Action::RotateLogin { device: A2 }, Some(2)),
        // A2's old session ends.
        send(A2, 1, 0x13, CURRENCY_AB, 1, REJECTED),
        // Siblings at login generations 2 and 1 name the same sender-control generation.
        send(A2, 2, 0x13, CURRENCY_AB, 1, ok(5, 3)),
        send(after_rotation, login, 0x14, CURRENCY_AB, 1, ok(6, 4)),
    ]
}

/// Day 1: Alice's `SLOT` 1, then Bob's (markers 7 and 8 on Alice's route, 3 and 4 on Bob's), so Alice's route
/// carries Bob's slot-1 key and indices (1, 1). A stale attempt names the newest marker, also after an envelope was
/// admitted behind it (V2-RECV-004, A.16).
fn first_slots() -> Vec<Step> {
    let mut steps = daily_slots(1..=1);
    steps.extend([
        send(A1, 1, 0x15, CURRENCY_AB, 1, stale(8)),
        // The refresh: a new attempt of the same logical send under the newest key and indices (V2-RECV-031).
        attempt(A1, 1, (0x15, 0x95), ab(1, 1), 1, ok(9, 5)),
        // Position 9 is now an envelope; the newest marker is still 8.
        send(A2, 2, 0x16, CURRENCY_AB, 1, stale(8)),
        attempt(A2, 2, (0x16, 0x96), ab(1, 1), 1, ok(10, 6)),
    ]);
    steps
}

/// Both sides' slot markers of `days` at stream positions from `first`, in the trace's daily order.
fn day_markers(first: u64, days: RangeInclusive<u64>) -> Vec<(u64, Seen)> {
    days.flat_map(|n| [(P0, n), (P1, n)])
        .zip(first..)
        .map(|((side, n), at)| m(at, side, n))
        .collect()
}

/// Day 7: Alice's rotation `SLOT` 7 is her eighth release (A index 7; Bob's is 6). It is marker 21 on Alice's route
/// (15 on Bob's), the route's indices become (7, 6), and Alice's sender-control generation becomes 2 for both
/// siblings, whatever their login generation.
fn control_rotation() -> Vec<Step> {
    let mut later = vec![
        m(7, P0, 1),
        m(8, P1, 1),
        e(9, 0x15, 1, 5),
        e(10, 0x16, 1, 6),
    ];
    later.extend(day_markers(11, 2..=6));
    later.extend([m(21, P0, 7), e(22, 0x17, 2, 7), e(23, 0x18, 2, 8)]);
    vec![
        rel(ALICE, slot(ALICE, 7), 7),
        send(A1, 1, 0x17, ab(7, 6), 2, ok(22, 7)),
        send(A2, 2, 0x18, ab(7, 6), 2, ok(23, 8)),
        list(B2, 1, 6, &later),
    ]
}

/// A device added to an existing relationship (Alice's queue at (16, 1)) lists only what arrives later, and its
/// processed cursor starts at that floor (V2-RECV-028). Listing is not decryption: A3 decrypts only under keys
/// released after its seeds were installed, normally from Alice's next slot (V2-DEV-003); the model has no keys.
fn future_only_addition() -> Vec<Step> {
    let mut all = vec![m(1, P0, 0), m(2, P1, 0)];
    all.extend(day_markers(3, 1..=6));
    all.extend([m(15, P0, 7), e(16, 0x21, 1, 1), e(17, 0x22, 1, 2)]);
    vec![
        send(B1, 1, 0x21, ba(7, 6), 1, ok(16, 1)),
        enroll(A3, Roles::BOTH),
        ctl(Action::AddMember { device: A3 }, None),
        // (15, 0) is a consistent pair below the floor.
        commit(A3, 1, 15, 0, false),
        send(B2, 1, 0x22, ba(7, 6), 1, ok(17, 2)),
        list(A3, 1, 0, &[e(17, 0x22, 1, 2)]),
        list(A1, 1, 0, &all),
        commit(A3, 1, 17, 2, true),
        // The new device sends; Bob cannot tell it from its siblings.
        send(A3, 1, 0x19, ab(7, 6), 2, ok(24, 9)),
    ]
}

/// MD-OPUS-02: a removed sibling is refused at once although A1 and A3 still qualify.
fn removal() -> Vec<Step> {
    vec![
        ctl(Action::Remove { device: A2 }, None),
        send(A2, 2, 0x1A, ab(7, 6), 2, REJECTED),
        read(A2, 2, 0, Err(Refused)),
        send(A1, 1, 0x1B, ab(7, 6), 2, ok(25, 10)),
    ]
}

/// MD-OPUS-02 on Bob's side: a sibling without `messaging_participation` is refused while B1 qualifies.
fn messaging_disabled() -> Vec<Step> {
    let mut everything = vec![
        m(1, P0, 0),
        m(2, P1, 0),
        e(3, 0x11, 1, 1),
        e(4, 0x12, 1, 2),
        e(5, 0x13, 1, 3),
        e(6, 0x14, 1, 4),
        m(7, P0, 1),
        m(8, P1, 1),
        e(9, 0x15, 1, 5),
        e(10, 0x16, 1, 6),
    ];
    everything.extend(day_markers(11, 2..=6));
    everything.extend([
        m(21, P0, 7),
        e(22, 0x17, 2, 7),
        e(23, 0x18, 2, 8),
        e(24, 0x19, 2, 9),
        e(25, 0x1B, 2, 10),
    ]);
    let control_only = Action::SetRoles {
        device: B2,
        roles: Roles::CONTROL_ONLY,
    };
    vec![
        ctl(control_only, None),
        send(B2, 1, 0x23, ba(7, 6), 1, REJECTED),
        send(B1, 1, 0x23, ba(7, 6), 1, ok(18, 3)),
        list(A3, 1, 0, &[e(17, 0x22, 1, 2), e(18, 0x23, 1, 3)]),
        list(B1, 1, 0, &everything),
    ]
}
