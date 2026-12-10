//! MD-REFERENCE: the PostgreSQL adapter driven in lockstep with the multi-device model
//! (`sigrelay_relay_conformance::multi_device`) for MD-OPUS-01 and MD-OPUS-02. Requests enter at the `Storage`
//! seam through `storage::input`. The edge validates the session, and PostgreSQL authorizes SUBMIT inside the
//! admitting transaction under the writer lock. For MD-OPUS-02 the tests model a removal or role change that
//! commits after edge session validation and before storage authorization.
//!
//! The lockstep compares the envelope-only projection (`Outcome::envelope_only`): PostgreSQL writes no release
//! markers here. MD-OPUS-01 retains its currency witness. MD-OPUS-02 requires agreement.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
#[path = "support/grant_agreement.rs"]
mod grant_agreement;
#[allow(
    dead_code,
    reason = "the shared cluster support serves several test binaries"
)]
mod support;
use sigrelay_relay_conformance::multi_device::{
    fixture,
    trace::{self, A1, A2, A3, ALICE, B1, BOB, CURRENCY_AB, QUEUE_A, ROUTE_AB},
    Currency, DirectionSpec, EnvelopeOnly, Id, Model, Roles, Session,
};
use sigrelay_relay_interface::{
    storage::{self, Input, Principal, Read, Storage},
    Error, Request, MESSAGES,
};
use sigrelay_relay_postgres::{maintenance::Maintenance, Device, Direction, Store};

const DB: &str = "postgres";
/// A second relationship, between Carol and Alice. Alice's device A4 is entitled there only.
const CAROL: Id = [0xC0; 32];
const A4: Id = [0xA4; 32];
const C1: Id = [0xC1; 32];
const CAROL_RELATIONSHIP: Id = [0x53; 32];
const CA: DirectionSpec = DirectionSpec {
    route: [0x33; 32],
    queue: [0x43; 32],
    sender: CAROL,
    recipient: ALICE,
    currency: Currency {
        context: [0x53; 32],
        direction: 0x8300,
        item: [0x65; 48],
        key_id: [0x75; 32],
        indices: [0, 0],
    },
    sender_control_generation: 2,
};
const AC: DirectionSpec = DirectionSpec {
    route: [0x34; 32],
    queue: [0x44; 32],
    sender: ALICE,
    recipient: CAROL,
    currency: Currency {
        context: [0x54; 32],
        direction: 0x8301,
        item: [0x66; 48],
        key_id: [0x76; 32],
        indices: [0, 0],
    },
    sender_control_generation: 2,
};

fn account(device: Id) -> Id {
    if device == A4 {
        ALICE
    } else {
        trace::account_of(device).unwrap()
    }
}

fn direction(spec: &DirectionSpec) -> Direction {
    Direction {
        route: spec.route,
        queue: spec.queue,
        sender: spec.sender,
        recipient: spec.recipient,
        retention_ms: 86_400_000,
        context: spec.currency.context,
        item: spec.currency.item,
        key_id: spec.currency.key_id,
        indices: spec.currency.indices,
        direction: spec.currency.direction,
    }
}

fn device(device: Id, account: Id) -> Device {
    Device {
        device,
        account,
        generation: 2,
        enrolled_after: 0,
    }
}

/// PostgreSQL and the model in lockstep: Alice's devices `alice`, Bob's B1 and the trace's relationship, and with
/// `carol` also Alice's A4, entitled only in a relationship with Carol. It is a seeded prototype snapshot: every
/// device at login generation 2 and both directions at sender-control generation 2, the value the prototype
/// client hard-codes for both (client/native/src/host/network.rs:164, 187).
struct Lockstep {
    model: Model,
    serving: Store,
    maintenance: Maintenance,
    cluster: support::Cluster,
}
impl Lockstep {
    fn new(alice: &[Id], carol: bool) -> Self {
        let cluster = support::Cluster::initialized();
        let mut store = cluster.store(DB, support::fixed());
        if !cluster.initialized {
            store.initialize().unwrap();
        }
        let ab = DirectionSpec {
            sender_control_generation: 2,
            ..trace::AB
        };
        let ba = DirectionSpec {
            sender_control_generation: 2,
            ..trace::BA
        };
        let (first, siblings) = alice.split_first().unwrap();
        // Each provisioned direction carries one recipient-side device; Alice's siblings join her queue.
        let (dab, dba, dca) = (direction(&ab), direction(&ba), direction(&CA));
        let (b1, a_first, a4) = (device(B1, BOB), device(*first, ALICE), device(A4, ALICE));
        store.provision_pair((&dab, &b1), (&dba, &a_first)).unwrap();
        if carol {
            store
                .provision_pair((&dca, &a4), (&direction(&AC), &device(C1, CAROL)))
                .unwrap();
        }
        for d in siblings {
            store.enroll(QUEUE_A, &device(*d, ALICE)).unwrap();
        }
        let mut maintenance = Maintenance::default();
        maintenance.startup(&mut store).unwrap();
        let serving = cluster
            .attached(&maintenance, DB, support::fixed())
            .unwrap();
        let mut model = Model::new(fixture::CLOCK);
        for d in alice {
            model.enroll(*d, ALICE, 2, Roles::BOTH).unwrap();
        }
        model.enroll(B1, BOB, 2, Roles::BOTH).unwrap();
        model.open(trace::RELATIONSHIP, [ab, ba]).unwrap();
        if carol {
            model.enroll(A4, ALICE, 2, Roles::BOTH).unwrap();
            model.enroll(C1, CAROL, 2, Roles::BOTH).unwrap();
            model.open(CAROL_RELATIONSHIP, [CA, AC]).unwrap();
            for member in alice {
                model.withdraw_member(*member, CAROL_RELATIONSHIP).unwrap();
            }
        }
        Self {
            model,
            serving,
            maintenance,
            cluster,
        }
    }
    /// One `SUBMIT` on Alice's route of message `message` by `device` at login generation `login`, under
    /// `currency`, naming sender-control generation `control`: the envelope-only (model, PostgreSQL) pair.
    fn submit(
        &mut self,
        device: Id,
        login: u64,
        message: u8,
        currency: &Currency,
        control: u64,
    ) -> (EnvelopeOnly, EnvelopeOnly) {
        let header = fixture::header(currency, control, message);
        let session = Session {
            device,
            login_generation: login,
        };
        let model = self.model.submit(session, ROUTE_AB, &header);
        let bytes = fixture::submit_request(ROUTE_AB, &header).unwrap();
        let request = Request::decode(MESSAGES, &bytes).unwrap();
        let principal = Principal {
            account: account(device),
            device,
            generation: login,
            enrollment: [0; 16],
        };
        // This generation comparison resolves the current enrollment. The
        // direct storage and TLS tests cover a captured enrollment's lifetime.
        let principal = self.serving.bind_enrollment(principal).unwrap_or(principal);
        // Not about rate limits: an unmetered ledger (sigrelay_relay_conformance::limits).
        let limits = sigrelay_relay_conformance::limits::unmetered();
        let input = storage::input(&request, principal, &limits).unwrap();
        let result = self.serving.execute(input);
        let engine = fixture::outcome(result).unwrap();
        if let sigrelay_relay_conformance::multi_device::Outcome::Admitted { seq, ordinal } =
            &engine
        {
            // These stores contain only envelopes, so both returned positions advance together.
            assert_eq!(seq, ordinal);
        }
        (model.envelope_only(), engine.envelope_only())
    }
    fn control(&self) -> Store {
        self.cluster
            .attached_control(&self.maintenance, DB, support::fixed())
            .unwrap()
    }
    /// A daily login rotation, through the host control path `Store::generation_changed`.
    fn rotate_login(&mut self, device: Id) {
        let generation = self.model.rotate_login(device).unwrap();
        self.control()
            .generation_changed(device, generation)
            .unwrap();
    }
    /// An accepted removal, through the host control path `Store::device_removed`.
    fn remove(&mut self, device: Id) {
        self.model.remove(device).unwrap();
        self.control().device_removed(device).unwrap();
    }
    /// Messaging disabled. PostgreSQL has no product path for a role change, so this writes the column its
    /// ingress predicate reads (test-only SQL, as the conformance fixture sets its flags).
    fn disable_messaging(&mut self, device: Id) {
        self.model.set_roles(device, Roles::CONTROL_ONLY).unwrap();
        let n = self
            .cluster
            .sql(DB)
            .execute(
                "UPDATE relay.devices SET messaging=false WHERE device=$1",
                &[&&device[..]],
            )
            .unwrap();
        assert_eq!(n, 1);
    }
    /// Both `BOOTSTRAP` releases, then a synthetic currency transition for this envelope-only comparison, not the
    /// signed schedule (`trace::own_slots`): Alice's own slots 1 to 7, the last her rotation slot, so her A index
    /// and sender-control generation move to 7 and 3. Bob's slots of those days are left out, so Alice's route keeps
    /// its provisioned key. PostgreSQL has no release or sender-control state (MD-OPUS-01); its route's indices are
    /// seeded to match with test-only SQL, as the conformance fixture's `currency` hook does. Returns the route's
    /// currency.
    fn rotation_slot(&mut self) -> Currency {
        let r = trace::RELATIONSHIP;
        self.model
            .release(r, ALICE, trace::ALICE_BOOTSTRAP)
            .unwrap();
        self.model.release(r, BOB, trace::BOB_BOOTSTRAP).unwrap();
        assert_eq!(trace::own_slots(&mut self.model, r, ALICE, 7), Ok(7));
        let now = self.model.currency(ROUTE_AB).unwrap();
        assert_eq!(now.indices, [7, 0]);
        assert_eq!(
            (now.item, now.key_id),
            (CURRENCY_AB.item, CURRENCY_AB.key_id)
        );
        let [k0, k1] = now.indices.map(|k| i64::try_from(k).unwrap());
        let n = self
            .cluster
            .sql(DB)
            .execute(
                "UPDATE relay.directions SET k0=$2, k1=$3 WHERE route=$1",
                &[&&ROUTE_AB[..], &k0, &k1],
            )
            .unwrap();
        assert_eq!(n, 1);
        now
    }
}

const fn admitted(ordinal: u64) -> EnvelopeOnly {
    EnvelopeOnly::Admitted { ordinal }
}
const REJECTED: EnvelopeOnly = EnvelopeOnly::Rejected;

#[test]
fn one_device_postgres_agrees_with_the_model() {
    let mut l = Lockstep::new(&[A1], false);
    let c = CURRENCY_AB;
    let refused = EnvelopeOnly::SubmitRejected;
    assert_eq!(l.submit(A1, 2, 1, &c, 3), (refused, refused));
    assert_eq!(l.submit(A1, 2, 1, &c, 2), (admitted(1), admitted(1)));
    assert_eq!(l.submit(A1, 2, 1, &c, 2), (admitted(1), admitted(1)));
    // An ended login session and a peer device fail at ingress in both.
    assert_eq!(l.submit(A1, 1, 2, &c, 2), (REJECTED, REJECTED));
    assert_eq!(l.submit(B1, 2, 2, &c, 2), (REJECTED, REJECTED));
    // Development authorization control: a sole device that is also the last manager cannot be removed through
    // the signed production path (G-5, V2-DEV-025).
    l.remove(A1);
    assert_eq!(l.submit(A1, 2, 2, &c, 2), (REJECTED, REJECTED));
}

/// MD-OPUS-01 with siblings A1 and A2: A1's daily login rotation to 3 leaves the relationship's sender-control
/// generation at 2; then Alice's rotation slot moves it to 3 while A2 stays at login generation 2. After the slot
/// an exact replay keeps its original result and a fresh attempt naming the old generation is stale (SQ-1), so
/// removing the comparison or checking the generation before replay cannot pass (MDR-SOL-03).
fn md_opus_01_postgres() -> Vec<(EnvelopeOnly, EnvelopeOnly)> {
    let c = CURRENCY_AB;
    let mut l = Lockstep::new(&[A1, A2], false);
    l.rotate_login(A1);
    let mut pairs = vec![l.submit(A2, 2, 1, &c, 2), l.submit(A1, 3, 2, &c, 2)];
    let now = l.rotation_slot();
    pairs.push(l.submit(A2, 2, 1, &c, 2));
    pairs.push(l.submit(A2, 2, 3, &now, 3));
    pairs.push(l.submit(A2, 2, 4, &now, 2));
    pairs
}

#[test]
fn md_opus_01_postgres_witness() {
    // The fixed-key store uses the login generation as its first-admission currency pin.
    assert_eq!(
        md_opus_01_postgres(),
        [
            (admitted(1), admitted(1)),
            (admitted(2), EnvelopeOnly::SubmitRejected),
            (admitted(1), admitted(1)),
            (admitted(3), EnvelopeOnly::SubmitRejected),
            (EnvelopeOnly::StaleRefresh, admitted(2)),
        ]
    );
}

#[test]
#[ignore = "red until the MD-OPUS-01 fix lane: PostgreSQL compares sender-control and login generations"]
fn md_opus_01_postgres_red() {
    for (model, postgres) in md_opus_01_postgres() {
        assert_eq!(postgres, model);
    }
}

#[test]
fn sender_membership_and_reader_membership_use_the_same_incoming_queue() {
    let mut l = Lockstep::new(&[A1], true);
    let principal = Principal {
        account: ALICE,
        device: A4,
        generation: 2,
        enrollment: [0; 16],
    };
    let session = Session {
        device: A4,
        login_generation: 2,
    };
    for (spec, allowed) in [(&AC, true), (&trace::AB, false)] {
        let header = fixture::header(&spec.currency, 2, 1);
        let bytes = fixture::submit_request(spec.route, &header).unwrap();
        let request = Request::decode(MESSAGES, &bytes).unwrap();
        let limits = sigrelay_relay_conformance::limits::unmetered();
        let input = storage::input(&request, principal, &limits).unwrap();
        let model = l.model.submit(session, spec.route, &header);
        let actual = fixture::outcome(l.serving.execute(input)).unwrap();
        assert_eq!(actual, model);
        assert_eq!(
            actual.envelope_only(),
            if allowed { admitted(1) } else { REJECTED }
        );
    }
    for (queue, granted) in [(CA.queue, true), (QUEUE_A, false)] {
        let read = Read {
            principal,
            queue,
            after: 0,
            limit: 1,
        };
        assert_eq!(l.model.fetch(session, queue, 0).is_ok(), granted);
        assert_eq!(l.model.cursor(session, queue, 0, 0).is_ok(), granted);
        for input in [
            Input::Fetch(read),
            Input::HighWater { principal, queue },
            Input::Cursor {
                principal,
                queue,
                seq: 0,
                ordinal: 0,
            },
        ] {
            let result = l.serving.execute(input);
            if granted {
                assert!(result.is_ok());
            } else {
                assert!(matches!(result, Err(Error::Rejected)));
            }
        }
        let mut grant = None;
        assert_eq!(l.serving.read_page(read, &mut grant).is_ok(), granted);
        let publication = l.serving.check_page_authority(read, grant, None);
        let expected = if granted {
            Ok(())
        } else {
            Err(Error::Rejected)
        };
        assert_eq!(publication, expected);
    }
}

/// MD-OPUS-02 with siblings A1, A2 and A3, plus A4 (entitled only with Carol): A1 is removed; A2 loses
/// `messaging_participation` and retries an already-admitted logical id; A4 submits on a relationship it holds no
/// entitlement in (MDR-SOL-05). Each submits while a sibling at the same login generation qualifies, and after each
/// transition A3 submits a fresh message (MDR-SOL-04).
fn md_opus_02_postgres() -> Vec<(EnvelopeOnly, EnvelopeOnly)> {
    let c = CURRENCY_AB;
    let mut l = Lockstep::new(&[A1, A2, A3], true);
    let mut pairs = vec![l.submit(A2, 2, 1, &c, 2), l.submit(A3, 2, 1, &c, 2)];
    l.remove(A1);
    pairs.push(l.submit(A1, 2, 2, &c, 2));
    pairs.push(l.submit(A3, 2, 3, &c, 2));
    l.disable_messaging(A2);
    pairs.push(l.submit(A2, 2, 1, &c, 2));
    pairs.push(l.submit(A2, 2, 4, &c, 2));
    pairs.push(l.submit(A3, 2, 5, &c, 2));
    pairs.push(l.submit(A4, 2, 1, &c, 2));
    pairs.push(l.submit(A4, 2, 6, &c, 2));
    pairs.push(l.submit(A3, 2, 7, &c, 2));
    pairs
}

#[test]
fn md_opus_02_postgres_agreement() {
    // V2-RECV-002 clause 4: “it is eligible for the relationship”. This also precedes replay.
    assert_eq!(
        md_opus_02_postgres(),
        [
            (admitted(1), admitted(1)),
            (admitted(1), admitted(1)),
            (REJECTED, REJECTED),
            (admitted(2), admitted(2)),
            (REJECTED, REJECTED),
            (REJECTED, REJECTED),
            (admitted(3), admitted(3)),
            (REJECTED, REJECTED),
            (REJECTED, REJECTED),
            (admitted(4), admitted(4)),
        ]
    );
}

#[test]
fn surviving_route_keeps_its_sender_grant() {
    let mut l = Lockstep::new(&[A1, A2], true);
    let c = CURRENCY_AB;
    assert_eq!(l.submit(A1, 2, 1, &c, 2), (admitted(1), admitted(1)));
    let deleted = l
        .cluster
        .sql(DB)
        .execute(
            "DELETE FROM relay.directions WHERE queue=$1",
            &[&&QUEUE_A[..]],
        )
        .unwrap();
    assert_eq!(deleted, 1);
    assert_eq!(l.submit(A2, 2, 1, &c, 2), (admitted(1), admitted(1)));
    assert_eq!(l.submit(A2, 2, 2, &c, 2), (admitted(2), admitted(2)));
    assert_eq!(l.submit(A4, 2, 1, &c, 2), (REJECTED, REJECTED));
}
