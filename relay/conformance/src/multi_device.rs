//! MD-REFERENCE: memory-only model of account and device state for siblings (multi-device plan chunk 0,
//! review MD-OPUS-01/02/12b). It covers enrollment, the private login generation of each device, the
//! relationship-scoped sender-control generation of each direction, capability roles, releases with their markers,
//! future-only addition to an existing relationship, per-device cursors and removal. It evaluates the `SUBMIT`
//! ingress of V2-RECV-002 in the order of V2-RECV-032 against the actual submitting device. Rules cite
//! spec/v2.md as signed with A6 and A6b (main fbc9d9d9).
//!
//! Positions are the signed ones (V2-RECV-024): each direction has one stream sequence `seq` over envelopes and
//! markers, from 1, and a lifetime message ordinal over envelopes only. A release of either side appends one
//! marker to both direction sequences (V2-SCHED-020, V2-RELAY-031), which advances each `seq` but no ordinal.
//! Each side's releases follow its signed item order: `BOOTSTRAP` first, then `SLOT` n after `SLOT` n-1, a
//! rotation slot exactly when n mod 7 = 0 (V2-SCHED-003, V2-SCHED-025). The model has no clock for the schedule, so
//! the order of one side's releases against the other side's is the caller's (the chunk-0 trace checks its own).
//!
//! It states expected relay outcomes. It is not a relay engine: it has no wire codec, no custody bytes, no
//! released-object bytes, no retention expiry, no volume or pause, no schedule timers and no LOGIN. Removal
//! authority (G-5) and provisioning are outside it. Adapters in the relay tests drive an engine and this model in
//! lockstep and compare the outcomes. Lines marked `Inference:` are not signed rules; the lane report lists them as
//! spec questions.
pub mod fixture;
pub mod trace;
use sigrelay_wire::contexts::MessageHeader;
use std::collections::BTreeMap;

pub type Id = [u8; 32];

/// `D_send` (24 hours, OQ-8) plus 5 minutes: the latest send deadline admitted (V2-RECV-038).
pub const DEADLINE_AHEAD_MS: u64 = 86_700_000;
/// Direction code of `P0_TO_P1`; the other direction is `P1_TO_P0` (`0x8301`).
pub const P0_TO_P1: u16 = 0x8300;

/// Capability bits of one device (V2-ID-002). A new device holds both by default (V2-ID-003). Management rights
/// (`device_set_management`, V2-DEV-022, V2-DEV-025) are a separate grant the model does not hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Roles {
    pub messaging: bool,
    pub control: bool,
}
impl Roles {
    pub const BOTH: Self = Self {
        messaging: true,
        control: true,
    };
    pub const MESSAGING_ONLY: Self = Self {
        messaging: true,
        control: false,
    };
    pub const CONTROL_ONLY: Self = Self {
        messaging: false,
        control: true,
    };
}

/// A device and the login generation used by a model operation.
/// Agreement with this model covers generation changes within an enrollment
/// and device absence after removal. It excludes stale sessions after the same
/// device is re-enrolled: the model has no enrollment identity. The direct
/// Storage and TLS tests exercise that lifetime with captured principals.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Session {
    pub device: Id,
    pub login_generation: u64,
}

/// The values a header must carry to be current at admission (V2-RECV-002 clause 5, V2-RECV-001), as the relay
/// knows them: the recipient side's newest released key and both sides' newest released A indices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Currency {
    pub context: Id,
    pub direction: u16,
    pub item: [u8; 48],
    pub key_id: Id,
    pub indices: [u64; 2],
}

/// One direction as the relay holds it: the route privately owned by the sender account, the recipient's queue.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DirectionSpec {
    pub route: Id,
    pub queue: Id,
    pub sender: Id,
    pub recipient: Id,
    /// At open: the recipient side's `BOOTSTRAP` key and indices (0, 0) (V2-BOOT-020).
    pub currency: Currency,
    /// The sender side's sender-control generation (V2-ID-010), the A.5 `sender_control_generation` peers see.
    pub sender_control_generation: u64,
}

/// The side roles of A.2 and A.4. P0 is the sender of direction `P0_TO_P1`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    P0,
    P1,
}
impl Side {
    /// This side's value of a per-side pair.
    fn of<T: Copy>(self, pair: [T; 2]) -> T {
        let [p0, p1] = pair;
        match self {
            Self::P0 => p0,
            Self::P1 => p1,
        }
    }
    fn set<T>(self, pair: &mut [T; 2], value: T) {
        let [p0, p1] = pair;
        *match self {
            Self::P0 => p0,
            Self::P1 => p1,
        } = value;
    }
}

/// Released item kinds (V2-SCHED-001, V2-SCHED-003). A rotation slot is a `SLOT` with n mod 7 = 0; a `Slot` is a
/// `SLOT` with any other n. The model derives n from the side's released slots (V2-SCHED-025) and refuses a label
/// that does not match it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseKind {
    Bootstrap,
    Slot,
    RotationSlot,
    OffSlot,
}

/// One side's release: its kind and the fresh receive key it carries for its incoming direction (V2-SCHED-002).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Release {
    pub kind: ReleaseKind,
    pub item: [u8; 48],
    pub key_id: Id,
}

/// A relay-issued `ReleaseMarker` (A.4) as it appears in one queue. Its released object (V2-RELAY-038) is not
/// modelled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Marker {
    pub kind: ReleaseKind,
    pub side: Side,
    pub released_item: [u8; 48],
    pub side_a_index: u64,
}

/// One listed entry at its stream position. Envelopes carry no submitter field (V2-RECV-003).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Entry {
    Envelope { ordinal: u64, header: MessageHeader },
    Marker(Marker),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Listed {
    pub seq: u64,
    pub entry: Entry,
}

/// The relay's answer to one `SUBMIT`, as the submitting device alone sees it (V2-ID-023).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Relay-level `REJECTED` (response status `0x9204`, no result): V2-RECV-032 steps 1 and 2.
    Rejected,
    /// `ADMITTED` (`0x9201`) with the envelope's stream position and ordinal; an exact replay returns the original.
    Admitted { seq: u64, ordinal: u64 },
    /// `STALE_REFRESH` (`0x9202`) with the direction's newest marker sequence (V2-RECV-004, A.16
    /// `newest_marker_seq`), which an envelope admitted after that marker does not move.
    StaleRefresh { marker: u64 },
    /// Outer OK with one `SubmitResult` `REJECTED` (`0x9204`) and no position or marker.
    SubmitRejected,
}

/// The envelope-only projection the engine adapters compare. The prototype engines write no release markers, so
/// their stream sequence counts envelopes only. The projection keeps the outcome class and the ordinal
/// (envelopes only in both, V2-RECV-024) and omits the sequence and the marker value. Signed positions are asserted
/// on the model itself (the chunk-0 trace).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnvelopeOnly {
    Rejected,
    Admitted { ordinal: u64 },
    StaleRefresh,
    SubmitRejected,
}
impl Outcome {
    pub fn envelope_only(self) -> EnvelopeOnly {
        match self {
            Self::Rejected => EnvelopeOnly::Rejected,
            Self::Admitted { ordinal, .. } => EnvelopeOnly::Admitted { ordinal },
            Self::StaleRefresh { .. } => EnvelopeOnly::StaleRefresh,
            Self::SubmitRejected => EnvelopeOnly::SubmitRejected,
        }
    }
}

/// A read or cursor request the relay refuses (one coarse result, V2-RELAY-021).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Refused;

/// A control step the model cannot apply (unknown or duplicate identifier, inconsistent state).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelError {
    Unknown,
    Duplicate,
    Inconsistent,
    Overflow,
    /// A release out of its side's signed item order: a second `BOOTSTRAP`, a later item before `BOOTSTRAP`
    /// (V2-BOOT-020), or a rotation label that does not match the slot's n (V2-SCHED-003, V2-SCHED-025).
    Schedule,
}

#[derive(Clone, Copy, Debug)]
struct Device {
    account: Id,
    login_generation: u64,
    roles: Roles,
}

#[derive(Clone, Copy, Debug)]
struct Relationship {
    sides: [Id; 2],
    a_index: [u64; 2],
    bootstrapped: [bool; 2],
    /// Each side's newest released `SLOT` n (0 before its `SLOT` 1): its current interval.
    slots: [u64; 2],
}

#[derive(Clone, Debug)]
struct Direction {
    relationship: Id,
    spec: DirectionSpec,
    seq: u64,
    ordinal: u64,
    newest_marker: Option<u64>,
    rows: Vec<Listed>,
    replay: BTreeMap<Id, (u64, u64)>,
}

/// A device's entitlement in one relationship: the exclusive floor (seq, ordinal) of its incoming direction and its
/// processed cursor, which starts at that floor (V2-RECV-024, V2-RECV-028, V2-RELAY-035).
#[derive(Clone, Copy, Debug)]
struct Membership {
    floor: (u64, u64),
    cursor: (u64, u64),
}

#[derive(Clone, Debug, Default)]
pub struct Model {
    /// Relay time in ms.
    pub clock: u64,
    devices: BTreeMap<Id, Device>,
    relationships: BTreeMap<Id, Relationship>,
    /// By route.
    directions: BTreeMap<Id, Direction>,
    /// Queue to route.
    queues: BTreeMap<Id, Id>,
    /// By (device, relationship).
    members: BTreeMap<(Id, Id), Membership>,
}
impl Model {
    pub fn new(clock: u64) -> Self {
        Self {
            clock,
            ..Self::default()
        }
    }
    /// An enrolled device's I2 binding (V2-ID-002). Possession, provisioning and the DeviceSet CAS are outside
    /// the model.
    pub fn enroll(
        &mut self,
        device: Id,
        account: Id,
        login_generation: u64,
        roles: Roles,
    ) -> Result<(), ModelError> {
        if self.devices.contains_key(&device) {
            return Err(ModelError::Duplicate);
        }
        self.devices.insert(
            device,
            Device {
                account,
                login_generation,
                roles,
            },
        );
        Ok(())
    }
    /// Opens both directions of a relationship between two accounts together (V2-ID-010, V2-ID-013, V2-RELAY-030).
    /// One direction is `P0_TO_P1`, the other `P1_TO_P0`. Every device enrolled on either account at that moment is
    /// a member from position (0, 0): an already enrolled sibling keeps its initial entitlement at a new
    /// relationship's open (plan, "Enrollment versus installation"). The `BOOTSTRAP` releases follow as releases.
    pub fn open(
        &mut self,
        relationship: Id,
        directions: [DirectionSpec; 2],
    ) -> Result<(), ModelError> {
        let [x, y] = directions;
        if x.sender != y.recipient
            || x.recipient != y.sender
            || x.sender == x.recipient
            || x.route == y.route
            || x.queue == y.queue
        {
            return Err(ModelError::Inconsistent);
        }
        let p0 = match (x.currency.direction, y.currency.direction) {
            (P0_TO_P1, 0x8301) => x.sender,
            (0x8301, P0_TO_P1) => y.sender,
            _ => return Err(ModelError::Inconsistent),
        };
        let p1 = if p0 == x.sender { y.sender } else { x.sender };
        if self.relationships.contains_key(&relationship)
            || [x, y].iter().any(|d| {
                self.directions.contains_key(&d.route) || self.queues.contains_key(&d.queue)
            })
        {
            return Err(ModelError::Duplicate);
        }
        self.relationships.insert(
            relationship,
            Relationship {
                sides: [p0, p1],
                a_index: [0, 0],
                bootstrapped: [false, false],
                slots: [0, 0],
            },
        );
        for spec in [x, y] {
            self.queues.insert(spec.queue, spec.route);
            self.directions.insert(
                spec.route,
                Direction {
                    relationship,
                    spec,
                    seq: 0,
                    ordinal: 0,
                    newest_marker: None,
                    rows: Vec::new(),
                    replay: BTreeMap::new(),
                },
            );
        }
        let joined: Vec<Id> = self
            .devices
            .iter()
            .filter(|(_, d)| d.account == p0 || d.account == p1)
            .map(|(id, _)| *id)
            .collect();
        for device in joined {
            self.members.insert(
                (device, relationship),
                Membership {
                    floor: (0, 0),
                    cursor: (0, 0),
                },
            );
        }
        Ok(())
    }
    /// Future-only addition of an enrolled device to an existing relationship (V2-DEV-001 to 003, V2-RECV-005).
    /// The exclusive floor is the incoming direction's current (seq, ordinal), captured together when the
    /// entitlement becomes effective, and the processed cursor starts there (V2-RECV-024, V2-RECV-028): earlier
    /// custody is never listed to the device and positions at or below the floor are never inside its range.
    pub fn add_member(&mut self, device: Id, relationship: Id) -> Result<(), ModelError> {
        let account = self
            .devices
            .get(&device)
            .ok_or(ModelError::Unknown)?
            .account;
        let incoming = self
            .directions
            .values()
            .find(|d| d.relationship == relationship && d.spec.recipient == account)
            .ok_or(ModelError::Unknown)?;
        let floor = (incoming.seq, incoming.ordinal);
        if self.members.contains_key(&(device, relationship)) {
            return Err(ModelError::Duplicate);
        }
        self.members.insert(
            (device, relationship),
            Membership {
                floor,
                cursor: floor,
            },
        );
        Ok(())
    }
    /// Withdraw one relationship grant on a still-enrolled device.
    pub fn withdraw_member(&mut self, device: Id, relationship: Id) -> Result<(), ModelError> {
        self.members
            .remove(&(device, relationship))
            .map(|_| ())
            .ok_or(ModelError::Unknown)
    }

    /// The post-state of a successful generation activation at LOGIN (V2-DEV-010, V2-RELAY-014, A6): this device's
    /// private login generation is the next one and sessions at the old generation end (V2-DEV-011). A certificate
    /// accepted before that LOGIN changes nothing here. Returns the new generation.
    pub fn rotate_login(&mut self, device: Id) -> Result<u64, ModelError> {
        let d = self.devices.get_mut(&device).ok_or(ModelError::Unknown)?;
        d.login_generation = d
            .login_generation
            .checked_add(1)
            .ok_or(ModelError::Overflow)?;
        Ok(d.login_generation)
    }
    /// A release by side `account` (V2-SCHED-020, V2-SCHED-022, V2-RELAY-031). `BOOTSTRAP` is the side's released
    /// event 0 and leaves its A index at 0 (V2-BOOT-020); every later release advances it by one. A `SLOT` is the
    /// side's next one, n = its newest slot + 1 (V2-SCHED-025), and is a rotation slot exactly when n mod 7 = 0
    /// (V2-SCHED-003); an `OFF_SLOT` belongs to the current interval (its index order, V2-SCHED-026, is not
    /// modelled). The released key becomes current for the side's incoming direction, both directions' headers
    /// must carry the new indices (V2-RECV-001), and one marker is appended to each direction sequence. A rotation
    /// slot also brings the side's successor sender-control generation into force for its outgoing direction.
    /// Inference: from that release on, as V2-SCHED-027 states for the receive-control successor of the same A.3
    /// extension (spec question SQ-4). Every checked step runs before the first change, so a refused release
    /// changes nothing. Returns the side's new A index.
    pub fn release(
        &mut self,
        relationship: Id,
        account: Id,
        release: Release,
    ) -> Result<u64, ModelError> {
        let rel = *self
            .relationships
            .get(&relationship)
            .ok_or(ModelError::Unknown)?;
        let side = match rel.sides {
            [p0, _] if p0 == account => Side::P0,
            [_, p1] if p1 == account => Side::P1,
            _ => return Err(ModelError::Unknown),
        };
        let (bootstrapped, k, n) = (
            side.of(rel.bootstrapped),
            side.of(rel.a_index),
            side.of(rel.slots),
        );
        let next = || k.checked_add(1).ok_or(ModelError::Overflow);
        let (k, n) = match release.kind {
            ReleaseKind::Bootstrap if !bootstrapped => (0, 0),
            ReleaseKind::Bootstrap => return Err(ModelError::Schedule),
            _ if !bootstrapped => return Err(ModelError::Schedule),
            ReleaseKind::OffSlot => (next()?, n),
            ReleaseKind::Slot | ReleaseKind::RotationSlot => {
                let n = n.checked_add(1).ok_or(ModelError::Overflow)?;
                if (release.kind == ReleaseKind::RotationSlot) != n.is_multiple_of(7) {
                    return Err(ModelError::Schedule);
                }
                (next()?, n)
            }
        };
        let mut indices = rel.a_index;
        side.set(&mut indices, k);
        let rotation = release.kind == ReleaseKind::RotationSlot;
        let mut appends = Vec::new();
        for (route, d) in &self.directions {
            if d.relationship != relationship {
                continue;
            }
            let seq = d.seq.checked_add(1).ok_or(ModelError::Overflow)?;
            let mut control = d.spec.sender_control_generation;
            if rotation && d.spec.sender == account {
                control = control.checked_add(1).ok_or(ModelError::Overflow)?;
            }
            appends.push((*route, seq, control));
        }
        let marker = Marker {
            kind: release.kind,
            side,
            released_item: release.item,
            side_a_index: k,
        };
        for (route, seq, control) in appends {
            if let Some(d) = self.directions.get_mut(&route) {
                apply_release(d, account, &release, indices, marker, (seq, control));
            }
        }
        if let Some(rel) = self.relationships.get_mut(&relationship) {
            side.set(&mut rel.bootstrapped, true);
            rel.a_index = indices;
            side.set(&mut rel.slots, n);
        }
        Ok(k)
    }
    /// A role change of one device, for example messaging disabled (V2-ID-002), effective for its next request.
    pub fn set_roles(&mut self, device: Id, roles: Roles) -> Result<(), ModelError> {
        self.devices
            .get_mut(&device)
            .ok_or(ModelError::Unknown)?
            .roles = roles;
        Ok(())
    }
    /// An accepted removal (V2-DEV-020(1)): at once no login, custody or ingress for this device. Its binding,
    /// memberships and cursor go; custody and replay records stay with the route. The signer and the surviving
    /// management grant (G-5, V2-DEV-022, V2-DEV-025) are outside the model.
    pub fn remove(&mut self, device: Id) -> Result<(), ModelError> {
        self.devices.remove(&device).ok_or(ModelError::Unknown)?;
        self.members.retain(|(d, _), _| *d != device);
        Ok(())
    }
    /// `SUBMIT` in the order of V2-RECV-032. Step 2 evaluates ingress clauses 1 to 4 of V2-RECV-002 for the
    /// session's own device (MD-OPUS-02), never for some device of the account. Step 5 compares the header's keys
    /// and indices with the newest released ones and its `sender_control_generation` with the direction's
    /// sender-control generation (MD-OPUS-01), never with a login generation. Stale currency gets the newest
    /// marker sequence (V2-RECV-004, A.16) when one exists and an inner rejection before the first release.
    /// The model supports the primary key slot only. Volume and pause are outside its scope.
    pub fn submit(&mut self, session: Session, route: Id, header: &MessageHeader) -> Outcome {
        let Some(d) = self.directions.get(&route) else {
            return Outcome::Rejected;
        };
        if !self.may_send(session, d) {
            return Outcome::Rejected;
        }
        if let Some((seq, ordinal)) = d.replay.get(&header.logical_id) {
            return Outcome::Admitted {
                seq: *seq,
                ordinal: *ordinal,
            };
        }
        if header.deadline < self.clock
            || header.deadline > self.clock.saturating_add(DEADLINE_AHEAD_MS)
        {
            return Outcome::SubmitRejected;
        }
        if !current(&d.spec, header) {
            return match d.newest_marker {
                Some(marker) => Outcome::StaleRefresh { marker },
                None => Outcome::SubmitRejected,
            };
        }
        self.admit(route, header)
    }
    /// Ingress clauses 1 to 4: the session's device is enrolled at this login generation, belongs to the sender
    /// account, holds `messaging_participation` and is a member of the relationship.
    fn may_send(&self, s: Session, d: &Direction) -> bool {
        self.devices.get(&s.device).is_some_and(|v| {
            v.login_generation == s.login_generation
                && v.account == d.spec.sender
                && v.roles.messaging
        }) && self.members.contains_key(&(s.device, d.relationship))
    }
    fn admit(&mut self, route: Id, header: &MessageHeader) -> Outcome {
        let Some(d) = self.directions.get_mut(&route) else {
            return Outcome::Rejected;
        };
        let (Some(seq), Some(ordinal)) = (d.seq.checked_add(1), d.ordinal.checked_add(1)) else {
            return Outcome::Rejected;
        };
        d.seq = seq;
        d.ordinal = ordinal;
        d.rows.push(Listed {
            seq,
            entry: Entry::Envelope {
                ordinal,
                header: *header,
            },
        });
        d.replay.insert(header.logical_id, (seq, ordinal));
        Outcome::Admitted { seq, ordinal }
    }
    /// `FETCH` of a queue by one device: envelopes and markers above both `after` and the device's floor, only for
    /// an enrolled device of the recipient account at its current login generation with an entitlement in the
    /// relationship (V2-RELAY-035, V2-RELAY-037). Inference: ordinary custody listing also needs
    /// `messaging_participation`, as the retained contract ties ordinary-chat entitlement to the messaging roles
    /// and gives a control-only device control roles only; control-only access to releases is not modelled (SQ-2).
    pub fn fetch(&self, session: Session, queue: Id, after: u64) -> Result<Vec<Listed>, Refused> {
        let (d, m) = self.reader(session, queue)?;
        Ok(d.rows
            .iter()
            .filter(|r| r.seq > after && r.seq > m.floor.0)
            .copied()
            .collect())
    }
    /// `CURSOR`: this device's own processed cursor. V2-RECV-025 allows an exact repeat or forward movement of
    /// both coordinates. The model retains every entry, so it checks the envelope at the actual position.
    pub fn cursor(
        &mut self,
        session: Session,
        queue: Id,
        seq: u64,
        ordinal: u64,
    ) -> Result<(), Refused> {
        let (d, m) = self.reader(session, queue)?;
        if (seq, ordinal) == m.cursor {
            return Ok(());
        }
        if seq <= m.cursor.0 || ordinal <= m.cursor.1 || seq > d.seq || !d.rows.iter().any(|r| {
            r.seq == seq
                && matches!(r.entry, Entry::Envelope { ordinal: actual, .. } if actual == ordinal)
        }) {
            return Err(Refused);
        }
        let key = (session.device, d.relationship);
        let m = self.members.get_mut(&key).ok_or(Refused)?;
        m.cursor = (seq, ordinal);
        Ok(())
    }
    fn reader(&self, s: Session, queue: Id) -> Result<(&Direction, Membership), Refused> {
        let d = self
            .queues
            .get(&queue)
            .and_then(|route| self.directions.get(route))
            .ok_or(Refused)?;
        let entitled = self.devices.get(&s.device).is_some_and(|v| {
            v.login_generation == s.login_generation
                && v.account == d.spec.recipient
                && v.roles.messaging
        });
        let m = self
            .members
            .get(&(s.device, d.relationship))
            .ok_or(Refused)?;
        if !entitled {
            return Err(Refused);
        }
        Ok((d, *m))
    }
    pub fn login_generation(&self, device: Id) -> Option<u64> {
        self.devices.get(&device).map(|d| d.login_generation)
    }
    pub fn sender_control_generation(&self, route: Id) -> Option<u64> {
        self.directions
            .get(&route)
            .map(|d| d.spec.sender_control_generation)
    }
    /// The current (seq, ordinal) and newest marker sequence (0 before the first release).
    pub fn position(&self, route: Id) -> Option<(u64, u64, u64)> {
        self.directions
            .get(&route)
            .map(|d| (d.seq, d.ordinal, d.newest_marker.unwrap_or(0)))
    }
    pub fn currency(&self, route: Id) -> Option<Currency> {
        self.directions.get(&route).map(|d| d.spec.currency)
    }
    pub fn cursor_of(&self, device: Id, relationship: Id) -> Option<(u64, u64)> {
        self.members.get(&(device, relationship)).map(|m| m.cursor)
    }
    pub fn floor_of(&self, device: Id, relationship: Id) -> Option<(u64, u64)> {
        self.members.get(&(device, relationship)).map(|m| m.floor)
    }
    /// Side `account`'s newest released A index in `relationship`.
    pub fn a_index(&self, relationship: Id, account: Id) -> Option<u64> {
        self.side_value(relationship, account, |r| r.a_index)
    }
    /// Side `account`'s newest released `SLOT` n in `relationship` (0 before its `SLOT` 1).
    pub fn interval(&self, relationship: Id, account: Id) -> Option<u64> {
        self.side_value(relationship, account, |r| r.slots)
    }
    fn side_value(
        &self,
        relationship: Id,
        account: Id,
        pair: impl Fn(&Relationship) -> [u64; 2],
    ) -> Option<u64> {
        let r = self.relationships.get(&relationship)?;
        let [p0, p1] = r.sides;
        let [v0, v1] = pair(r);
        (p0 == account)
            .then_some(v0)
            .or((p1 == account).then_some(v1))
    }
}
/// One release's effect on one direction of its relationship (see [`Model::release`]), with its precomputed
/// marker position and sender-control generation.
fn apply_release(
    d: &mut Direction,
    account: Id,
    release: &Release,
    indices: [u64; 2],
    marker: Marker,
    (seq, control): (u64, u64),
) {
    d.spec.currency.indices = indices;
    if d.spec.recipient == account {
        d.spec.currency.item = release.item;
        d.spec.currency.key_id = release.key_id;
    }
    d.spec.sender_control_generation = control;
    d.seq = seq;
    d.newest_marker = Some(seq);
    d.rows.push(Listed {
        seq,
        entry: Entry::Marker(marker),
    });
}
/// Clause 5 plus the sender-control generation of step 5 (see [`Model::submit`]).
fn current(spec: &DirectionSpec, h: &MessageHeader) -> bool {
    let c = &spec.currency;
    h.context == c.context
        && h.direction == c.direction
        && h.item == c.item
        && h.slot == 0
        && h.key_id == c.key_id
        && [h.k_p0, h.k_p1] == c.indices
        && h.sender_generation == spec.sender_control_generation
}
