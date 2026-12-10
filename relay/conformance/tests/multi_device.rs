//! MD-REFERENCE: the multi-device model's own checks, the chunk-0 trace, and the reference engine (`reference.rs`,
//! unchanged) driven in lockstep with the model for MD-OPUS-01 and MD-OPUS-02.
//!
//! The lockstep compares the envelope-only projection ([`Outcome::envelope_only`]): the engine writes no release
//! markers. For each finding a witness test pins today's projected pairs and passes while the defect is present;
//! the red test (`#[ignore]`) requires agreement. The fix lane deletes the witness and the `#[ignore]` together.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
use sigrelay_relay_conformance::{
    multi_device::{
        fixture,
        trace::{
            self, Action, Observation, ScheduleError, A1, A2, A3, ALICE, B1, B2, BOB, QUEUE_A,
            QUEUE_B, ROUTE_AB, ROUTE_BA,
        },
        Currency, DirectionSpec, EnvelopeOnly, Id, Model, ModelError, Outcome, Refused, Release,
        ReleaseKind, Roles, Session, DEADLINE_AHEAD_MS,
    },
    reference::{Memory, ACCOUNT, DEVICE, QUEUE, ROUTE},
};
use sigrelay_relay_interface::{
    storage::{self, Principal, Storage},
    Request, MESSAGES,
};

fn session(device: Id, login_generation: u64) -> Session {
    Session {
        device,
        login_generation,
    }
}

#[test]
fn chunk0_trace_replays_on_the_model() {
    let steps = trace::chunk0();
    let observed = trace::replay(&mut trace::model(), &steps).unwrap();
    assert_eq!(observed.len(), steps.len());
    // Every observation class occurs, and each one reaches only its stated receiver.
    for (step, o) in steps.iter().zip(&observed) {
        let expected = match o {
            Observation::Control(_) => trace::Visibility::Internal,
            Observation::Released(_) => trace::Visibility::Relationship,
            Observation::Submitted(_) => trace::Visibility::Submitter,
            Observation::Listed(_) | Observation::Cursor(_) => trace::Visibility::Reader,
        };
        assert_eq!(step.action.visibility(), expected, "{:?}", step.action);
    }
}

#[test]
fn chunk0_ends_at_the_signed_positions_and_indices() {
    // MDR-SOL-07: after Alice's rotation SLOT 7 and Bob's SLOT 6, with no off-slot release, the A indices are (7, 6)
    // (V2-BOOT-020, V2-SCHED-022). Fifteen releases put 15 markers in each queue (V2-SCHED-020, V2-RELAY-031).
    let mut m = trace::model();
    trace::replay(&mut m, &trace::chunk0()).unwrap();
    let r = trace::RELATIONSHIP;
    assert_eq!((m.a_index(r, ALICE), m.a_index(r, BOB)), (Some(7), Some(6)));
    assert_eq!(
        (m.interval(r, ALICE), m.interval(r, BOB)),
        (Some(7), Some(6))
    );
    // Alice's route: 15 markers and 10 envelopes; its newest marker is Alice's SLOT 7 at 21.
    assert_eq!(m.position(ROUTE_AB), Some((25, 10, 21)));
    assert_eq!(m.currency(ROUTE_AB), Some(trace::ab(7, 6)));
    assert_eq!(m.sender_control_generation(ROUTE_AB), Some(2));
    // Bob's route: 15 markers and 3 envelopes; its newest marker is Alice's SLOT 7 at 15.
    assert_eq!(m.position(ROUTE_BA), Some((18, 3, 15)));
    assert_eq!(m.currency(ROUTE_BA), Some(trace::ba(7, 6)));
    assert_eq!(m.sender_control_generation(ROUTE_BA), Some(1));
    // A3's exclusive floor is the position of B1's first envelope after the rotation slot.
    assert_eq!(m.floor_of(A3, r), Some((16, 1)));
    assert_eq!(m.cursor_of(A3, r), Some((17, 2)));
}

#[test]
fn chunk0_releases_follow_the_signed_schedule() {
    // Every release due by Alice's SLOT 7, in not_before order (V2-SCHED-004, V2-SCHED-020, V2-SCHED-025).
    let releases = trace::releases(&trace::chunk0());
    assert_eq!(releases.len(), 15);
    assert_eq!(trace::check_schedule(&releases), Ok([7, 6]));
    // The check is not vacuous: leaving out any one release, or swapping one day's two slots, fails it.
    for gap in 0..releases.len() - 1 {
        let mut short = releases.clone();
        short.remove(gap);
        assert!(
            trace::check_schedule(&short).is_err(),
            "without release {gap}"
        );
    }
    let mut swapped = releases.clone();
    swapped.swap(4, 5);
    let missing = ScheduleError::Missing {
        index: 4,
        account: ALICE,
        n: 2,
    };
    assert_eq!(trace::check_schedule(&swapped), Err(missing));
}

#[test]
fn r2_release_order_is_refused() {
    // MDR-SOL-07: the round-2 trace released both BOOTSTRAP items, Bob's SLOT 1 and then Alice's rotation SLOT with A
    // index 1. The schedule check fails at Bob's SLOT 1, because Alice's SLOT 1 (01:00) is due before it (12:00).
    use ReleaseKind::{Bootstrap, RotationSlot, Slot};
    let r2 = [
        (ALICE, Bootstrap),
        (BOB, Bootstrap),
        (BOB, Slot),
        (ALICE, RotationSlot),
    ];
    let missing = ScheduleError::Missing {
        index: 2,
        account: ALICE,
        n: 1,
    };
    assert_eq!(trace::check_schedule(&r2), Err(missing));
    // Without Bob's SLOT 1 it fails at Alice's rotation label: that release is her first SLOT, n = 1.
    let rotation = ScheduleError::Rotation {
        index: 2,
        account: ALICE,
        n: 1,
    };
    let early = [r2[0], r2[1], r2[3]];
    assert_eq!(trace::check_schedule(&early), Err(rotation));
    // The model refuses the same jump for one side, independently of the other side's slots.
    let mut m = two_siblings();
    bootstrapped(&mut m);
    let r = trace::RELATIONSHIP;
    let jump = Release {
        kind: RotationSlot,
        ..trace::slot(ALICE, 7)
    };
    assert_eq!(m.release(r, ALICE, jump), Err(ModelError::Schedule));
}

#[test]
fn chunk0_peer_view_does_not_depend_on_the_sending_sibling() {
    // The last assignment varies a sender whose siblings are at different login generations (A1 at 1, A2 at 2).
    let views: Vec<_> = [
        ([A1, A2], A1),
        ([A1, A1], A2),
        ([A2, A2], A2),
        ([A2, A1], A1),
    ]
    .into_iter()
    .map(|(first, after_rotation)| {
        let steps = trace::with_senders(first, after_rotation);
        let observed = trace::replay(&mut trace::model(), &steps).unwrap();
        (
            trace::peer_view(&steps, &observed, BOB),
            trace::peer_view(&steps, &observed, ALICE),
        )
    })
    .collect();
    assert!(!views[0].0.is_empty() && !views[0].1.is_empty());
    assert!(views.windows(2).all(|w| w[0] == w[1]));
}

#[test]
fn chunk0_replay_reports_the_first_wrong_expectation() {
    // Sensitivity: the checker is not vacuous. Expecting the removed sibling to be admitted must diverge there.
    let mut steps = trace::chunk0();
    let at = steps
        .iter()
        .position(|s| matches!(s.action, Action::Submit { s, message: 0x1A, .. } if s.device == A2))
        .unwrap();
    steps[at].expect = Observation::Submitted(Outcome::Admitted {
        seq: 25,
        ordinal: 10,
    });
    let d = trace::replay(&mut trace::model(), &steps).unwrap_err();
    assert_eq!(d.index, at);
    assert_eq!(d.actual, Observation::Submitted(Outcome::Rejected));
}

/// Alice's route open with A1 and A2 at login generation 2 and sender-control generation 2; no release yet.
fn two_siblings() -> Model {
    let mut m = Model::new(fixture::CLOCK);
    for d in [A1, A2] {
        m.enroll(d, ALICE, 2, Roles::BOTH).unwrap();
    }
    m.enroll(B1, BOB, 2, Roles::BOTH).unwrap();
    m.open(
        trace::RELATIONSHIP,
        [
            DirectionSpec {
                sender_control_generation: 2,
                ..trace::AB
            },
            trace::BA,
        ],
    )
    .unwrap();
    m
}

/// Both `BOOTSTRAP` releases (markers 1 and 2 of both queues).
fn bootstrapped(m: &mut Model) {
    let r = trace::RELATIONSHIP;
    assert_eq!(m.release(r, ALICE, trace::ALICE_BOOTSTRAP), Ok(0));
    assert_eq!(m.release(r, BOB, trace::BOB_BOOTSTRAP), Ok(0));
}

#[test]
fn model_ingress_is_per_device_and_precedes_replay() {
    let mut m = two_siblings();
    let h = fixture::header(&trace::CURRENCY_AB, 2, 1);
    let first = m.submit(session(A1, 2), ROUTE_AB, &h);
    assert_eq!(first, Outcome::Admitted { seq: 1, ordinal: 1 });
    // A sibling's exact retry of an admitted logical id gets the original result (V2-RECV-032 step 3).
    assert_eq!(m.submit(session(A2, 2), ROUTE_AB, &h), first);
    // An unknown device, a peer device and a removed sibling fail before replay.
    let stranger = [0xAF; 32];
    let rejected = Outcome::Rejected;
    assert_eq!(m.submit(session(stranger, 2), ROUTE_AB, &h), rejected);
    assert_eq!(m.submit(session(B1, 2), ROUTE_AB, &h), rejected);
    m.remove(A1).unwrap();
    assert_eq!(m.submit(session(A1, 2), ROUTE_AB, &h), rejected);
    assert_eq!(m.submit(session(A2, 2), ROUTE_AB, &h), first);
    assert_eq!(m.fetch(session(A1, 2), QUEUE_A, 0), Err(Refused));
}

#[test]
fn model_same_account_device_without_relationship_entitlement_is_rejected() {
    // MDR-SOL-05: an enabled messaging device of the sender account that holds no entitlement in this
    // relationship fails ingress clause 4 (V2-RECV-002); an entitled sibling is the positive control.
    let mut m = two_siblings();
    let incomplete = [0xA4; 32];
    m.enroll(incomplete, ALICE, 2, Roles::BOTH).unwrap();
    let h = fixture::header(&trace::CURRENCY_AB, 2, 1);
    assert_eq!(
        m.submit(session(incomplete, 2), ROUTE_AB, &h),
        Outcome::Rejected
    );
    assert_eq!(
        m.submit(session(A1, 2), ROUTE_AB, &h),
        Outcome::Admitted { seq: 1, ordinal: 1 }
    );
    assert_eq!(m.fetch(session(incomplete, 2), QUEUE_A, 0), Err(Refused));
}

#[test]
fn model_late_member_cursor_starts_at_its_floor() {
    // MDR-SOL-01: the processed cursor of a device added to an existing relationship starts at the exclusive
    // floor of its entitlement, captured as one (seq, ordinal) pair (V2-RECV-024, V2-RECV-028); a cursor below it
    // is refused.
    let mut m = two_siblings();
    for n in 1..=2 {
        let h = fixture::header(&trace::CURRENCY_BA, 1, n);
        m.submit(session(B1, 2), ROUTE_BA, &h);
    }
    m.enroll(A3, ALICE, 2, Roles::BOTH).unwrap();
    m.add_member(A3, trace::RELATIONSHIP).unwrap();
    assert_eq!(m.cursor_of(A3, trace::RELATIONSHIP), Some((2, 2)));
    let below = [(0, 0), (1, 1), (2, 1), (1, 2)];
    for (seq, ordinal) in below {
        let r = m.cursor(session(A3, 2), QUEUE_A, seq, ordinal);
        assert_eq!(r, Err(Refused), "({seq}, {ordinal})");
    }
    assert_eq!(m.cursor(session(A3, 2), QUEUE_A, 2, 2), Ok(()));
    let h = fixture::header(&trace::CURRENCY_BA, 1, 3);
    m.submit(session(B1, 2), ROUTE_BA, &h);
    assert_eq!(m.cursor(session(A3, 2), QUEUE_A, 3, 3), Ok(()));
    // Siblings enrolled at open keep their (0, 0) start.
    assert_eq!(m.cursor_of(A2, trace::RELATIONSHIP), Some((0, 0)));
}

#[test]
fn model_release_markers_advance_both_sequences_but_no_ordinal() {
    // MDR-SOL-02: each release appends one marker to both direction sequences (V2-SCHED-020, V2-RELAY-031);
    // markers never advance the ordinal (V2-RECV-024); the side's A index counts its releases after BOOTSTRAP
    // (V2-SCHED-022, V2-BOOT-020).
    let mut m = two_siblings();
    bootstrapped(&mut m);
    assert_eq!(m.position(ROUTE_AB), Some((2, 0, 2)));
    assert_eq!(m.position(ROUTE_BA), Some((2, 0, 2)));
    let h = fixture::header(&trace::CURRENCY_AB, 2, 1);
    let admitted = m.submit(session(A1, 2), ROUTE_AB, &h);
    assert_eq!(admitted, Outcome::Admitted { seq: 3, ordinal: 1 });
    // Bob's SLOT 1 alone: a schedule in which Bob's slot offset is earlier in the day than Alice's.
    let r = trace::RELATIONSHIP;
    assert_eq!(m.release(r, BOB, trace::slot(BOB, 1)), Ok(1));
    assert_eq!(m.position(ROUTE_AB), Some((4, 1, 4)));
    assert_eq!(m.position(ROUTE_BA), Some((3, 0, 3)));
    // Both routes now carry indices (0, 1); Bob's key is current on Alice's route only.
    assert_eq!(m.currency(ROUTE_AB), Some(trace::ab(0, 1)));
    assert_eq!(m.currency(ROUTE_BA), Some(trace::ba(0, 1)));
    // A second BOOTSTRAP, or a slot before a side's BOOTSTRAP, is not a legal release.
    let again = m.release(r, BOB, trace::BOB_BOOTSTRAP);
    assert_eq!(again, Err(ModelError::Schedule));
    let mut fresh = two_siblings();
    let early = fresh.release(r, BOB, trace::slot(BOB, 1));
    assert_eq!(early, Err(ModelError::Schedule));
}

#[test]
fn model_slots_follow_their_predecessors() {
    // MDR-SOL-07: a side's SLOT n follows its SLOT n-1 (V2-SCHED-025) and is a rotation slot exactly when
    // n mod 7 = 0 (V2-SCHED-003). An off-slot release counts in the A index but is no slot (V2-SCHED-022).
    let mut m = two_siblings();
    bootstrapped(&mut m);
    let r = trace::RELATIONSHIP;
    let rotation_first = Release {
        kind: ReleaseKind::RotationSlot,
        ..trace::slot(ALICE, 1)
    };
    assert_eq!(
        m.release(r, ALICE, rotation_first),
        Err(ModelError::Schedule)
    );
    for n in 1..=6 {
        assert_eq!(m.release(r, ALICE, trace::slot(ALICE, n)), Ok(n));
    }
    let plain_seventh = Release {
        kind: ReleaseKind::Slot,
        ..trace::slot(ALICE, 7)
    };
    assert_eq!(
        m.release(r, ALICE, plain_seventh),
        Err(ModelError::Schedule)
    );
    // The refused releases appended nothing: two BOOTSTRAP and six slot markers.
    assert_eq!(m.position(ROUTE_AB), Some((8, 0, 8)));
    let decoy = Release {
        kind: ReleaseKind::OffSlot,
        item: [0x5D; 48],
        key_id: [0x5E; 32],
    };
    assert_eq!(m.release(r, ALICE, decoy), Ok(7));
    assert_eq!(m.interval(r, ALICE), Some(6));
    assert_eq!(m.release(r, ALICE, trace::slot(ALICE, 7)), Ok(8));
    assert_eq!(m.interval(r, ALICE), Some(7));
    assert_eq!(m.sender_control_generation(ROUTE_AB), Some(3));
    assert_eq!(m.position(ROUTE_AB), Some((10, 0, 10)));
}

#[test]
fn model_failed_release_changes_nothing() {
    // MDR-SOL-10: every checked increment of a release runs before its first change. Alice's rotation slot cannot
    // advance a seeded sender-control generation of u64::MAX, and neither direction, index nor key moves.
    let mut m = Model::new(fixture::CLOCK);
    m.enroll(A1, ALICE, 2, Roles::BOTH).unwrap();
    m.enroll(B1, BOB, 2, Roles::BOTH).unwrap();
    let ab = DirectionSpec {
        sender_control_generation: u64::MAX,
        ..trace::AB
    };
    let r = trace::RELATIONSHIP;
    m.open(r, [ab, trace::BA]).unwrap();
    bootstrapped(&mut m);
    assert_eq!(trace::own_slots(&mut m, r, ALICE, 6), Ok(6));
    let state = |m: &Model| {
        (
            [ROUTE_AB, ROUTE_BA].map(|route| {
                (
                    m.position(route),
                    m.currency(route),
                    m.sender_control_generation(route),
                )
            }),
            [ALICE, BOB].map(|side| (m.a_index(r, side), m.interval(r, side))),
            [QUEUE_A, QUEUE_B]
                .map(|q| m.fetch(session(if q == QUEUE_A { A1 } else { B1 }, 2), q, 0)),
        )
    };
    let before = state(&m);
    let rotation = m.release(r, ALICE, trace::slot(ALICE, 7));
    assert_eq!(rotation, Err(ModelError::Overflow));
    assert_eq!(state(&m), before);
    // The next release still appends exactly one marker to each direction.
    assert_eq!(m.release(r, BOB, trace::slot(BOB, 1)), Ok(1));
    assert_eq!(m.position(ROUTE_AB), Some((9, 0, 9)));
    assert_eq!(m.position(ROUTE_BA), Some((9, 0, 9)));
}

#[test]
fn model_cursor_pair_names_one_processed_prefix() {
    // V2-RECV-025: a durable forward cursor anchors an envelope and advances both coordinates.
    // The exclusive FETCH position can still resume after a marker under V2-RELAY-039.
    let mut m = two_siblings();
    bootstrapped(&mut m);
    let h = fixture::header(&trace::CURRENCY_AB, 2, 1);
    let admitted = m.submit(session(A1, 2), ROUTE_AB, &h);
    assert_eq!(admitted, Outcome::Admitted { seq: 3, ordinal: 1 });
    let b1 = session(B1, 2);
    assert_eq!(m.cursor(b1, QUEUE_B, 2, 1), Err(Refused));
    assert_eq!(m.cursor(b1, QUEUE_B, 3, 0), Err(Refused));
    assert_eq!(m.cursor_of(B1, trace::RELATIONSHIP), Some((0, 0)));
    assert_eq!(m.cursor(b1, QUEUE_B, 2, 0), Err(Refused));
    assert_eq!(m.cursor(b1, QUEUE_B, 0, 0), Ok(()));
    assert_eq!(
        m.fetch(b1, QUEUE_B, 2).unwrap().first().map(|r| r.seq),
        Some(3)
    );
    assert_eq!(m.cursor(b1, QUEUE_B, 3, 1), Ok(()));
    assert_eq!(m.cursor(b1, QUEUE_B, 3, 1), Ok(()));
    assert_eq!(m.cursor_of(B1, trace::RELATIONSHIP), Some((3, 1)));
}

#[test]
fn model_stale_reply_names_the_newest_marker_not_the_stream_position() {
    // MDR-SOL-02: STALE_REFRESH carries the newest marker sequence (V2-RECV-004, A.16 `newest_marker_seq`); an
    // envelope admitted after that marker does not move it.
    let mut m = two_siblings();
    bootstrapped(&mut m);
    let r = trace::RELATIONSHIP;
    m.release(r, BOB, trace::slot(BOB, 1)).unwrap();
    let old = fixture::header(&trace::CURRENCY_AB, 2, 1);
    let stale = Outcome::StaleRefresh { marker: 3 };
    assert_eq!(m.submit(session(A1, 2), ROUTE_AB, &old), stale);
    // The refresh is a new attempt of the same logical send (V2-RECV-031).
    let refreshed = fixture::attempt(&trace::ab(0, 1), 2, 1, 0x81);
    assert_ne!(refreshed.attempt_id, old.attempt_id);
    assert_eq!(
        m.submit(session(A1, 2), ROUTE_AB, &refreshed),
        Outcome::Admitted { seq: 4, ordinal: 1 }
    );
    let late = fixture::header(&trace::CURRENCY_AB, 2, 2);
    assert_eq!(m.submit(session(A2, 2), ROUTE_AB, &late), stale);
    assert_eq!(m.position(ROUTE_AB), Some((4, 1, 3)));
}

/// RELAY-A6B F4 on the model. Fails without `h.slot == 0` in `current`.
#[test]
fn f4_model_refuses_every_other_key_slot() {
    let mut m = two_siblings();
    let before = m.position(ROUTE_AB);
    let mut h = fixture::header(&trace::CURRENCY_AB, 2, 1);
    for slot in 1..=3 {
        h.slot = slot;
        let refused = m.submit(session(A1, 2), ROUTE_AB, &h);
        assert_eq!(refused, Outcome::SubmitRejected, "slot {slot}");
        assert_eq!(m.position(ROUTE_AB), before);
    }
    // Control: the same logical send for slot 0 takes the first position.
    h.slot = 0;
    assert_eq!(
        m.submit(session(A1, 2), ROUTE_AB, &h),
        Outcome::Admitted { seq: 1, ordinal: 1 }
    );
}

#[test]
fn model_orders_deadline_before_currency() {
    let mut m = two_siblings();
    bootstrapped(&mut m);
    m.release(trace::RELATIONSHIP, BOB, trace::slot(BOB, 1))
        .unwrap();
    // The header still names the old key and indices; an expired deadline is reported first (V2-RECV-032 step 4).
    let mut h = fixture::header(&trace::CURRENCY_AB, 2, 2);
    h.deadline = m.clock - 1;
    let deadline = Outcome::SubmitRejected;
    assert_eq!(m.submit(session(A1, 2), ROUTE_AB, &h), deadline);
    h.deadline = m.clock + DEADLINE_AHEAD_MS + 1;
    assert_eq!(m.submit(session(A1, 2), ROUTE_AB, &h), deadline);
    h.deadline = fixture::DEADLINE;
    assert_eq!(
        m.submit(session(A1, 2), ROUTE_AB, &h),
        Outcome::StaleRefresh { marker: 3 }
    );
}

#[test]
fn model_stale_sender_control_generation_is_refreshed() {
    // Inference (spec question SQ-1): an old sender-control generation after a rotation slot is not current, while
    // an exact replay of an envelope admitted before the slot still returns its original result.
    // The days before the rotation slot follow the trace's schedule: both sides' SLOTs 1 to 6.
    let mut m = two_siblings();
    bootstrapped(&mut m);
    let before = fixture::header(&trace::CURRENCY_AB, 2, 1);
    let first = m.submit(session(A1, 2), ROUTE_AB, &before);
    assert_eq!(first, Outcome::Admitted { seq: 3, ordinal: 1 });
    trace::replay(&mut m, &trace::daily_slots(1..=6)).unwrap();
    let r = trace::RELATIONSHIP;
    assert_eq!(m.release(r, ALICE, trace::slot(ALICE, 7)), Ok(7));
    assert_eq!(m.sender_control_generation(ROUTE_AB), Some(3));
    assert_eq!(m.sender_control_generation(ROUTE_BA), Some(1));
    assert_eq!(m.submit(session(A1, 2), ROUTE_AB, &before), first);
    let now = m.currency(ROUTE_AB).unwrap();
    assert_eq!(now, trace::ab(7, 6));
    let old = fixture::header(&now, 2, 2);
    // Markers 1 and 2, the envelope at 3, twelve slot markers at 4 to 15, and Alice's SLOT 7 at 16.
    assert_eq!(
        m.submit(session(A1, 2), ROUTE_AB, &old),
        Outcome::StaleRefresh { marker: 16 }
    );
    let new = fixture::attempt(&now, 3, 2, 0x82);
    assert_eq!(
        m.submit(session(A1, 2), ROUTE_AB, &new),
        Outcome::Admitted {
            seq: 17,
            ordinal: 2
        }
    );
    assert_eq!(m.login_generation(A1), Some(2));
}

#[test]
fn model_control_only_device_cannot_list_ordinary_custody() {
    // Inference (spec question SQ-2): ordinary envelope listing needs `messaging_participation`.
    let mut m = two_siblings();
    m.enroll(B2, BOB, 2, Roles::MESSAGING_ONLY).unwrap();
    m.add_member(B2, trace::RELATIONSHIP).unwrap();
    let h = fixture::header(&trace::CURRENCY_AB, 2, 1);
    m.submit(session(A1, 2), ROUTE_AB, &h);
    assert_eq!(m.fetch(session(B2, 2), QUEUE_B, 0).map(|v| v.len()), Ok(1));
    m.set_roles(B2, Roles::CONTROL_ONLY).unwrap();
    assert_eq!(m.fetch(session(B2, 2), QUEUE_B, 0), Err(Refused));
    assert_eq!(m.cursor(session(B2, 2), QUEUE_B, 1, 1), Err(Refused));
    assert_eq!(m.fetch(session(B1, 2), QUEUE_B, 0).map(|v| v.len()), Ok(1));
}

#[test]
fn model_cursor_is_per_device() {
    let mut m = trace::model();
    let steps = trace::chunk0();
    let open = steps.iter().position(|s| s.action == Action::Open).unwrap();
    trace::replay(&mut m, &steps[..=open]).unwrap();
    for n in 1..=3 {
        let h = fixture::header(&trace::CURRENCY_BA, 1, n);
        m.submit(session(B1, 1), ROUTE_BA, &h);
    }
    m.cursor(session(A1, 1), QUEUE_A, 3, 3).unwrap();
    assert_eq!(m.cursor_of(A2, trace::RELATIONSHIP), Some((0, 0)));
    assert_eq!(m.cursor(session(A2, 1), QUEUE_A, 4, 4), Err(Refused));
    m.cursor(session(A2, 1), QUEUE_A, 1, 1).unwrap();
    assert_eq!(m.cursor(session(A1, 1), QUEUE_A, 2, 2), Err(Refused));
    // Bob's devices cannot read Alice's queue at all.
    assert_eq!(m.fetch(session(B1, 1), QUEUE_A, 0), Err(Refused));
    assert_eq!(m.fetch(session(B1, 1), QUEUE_B, 0).map(|v| v.len()), Ok(0));
}

/// The reference engine's route `ROUTE` of account `ACCOUNT` (side P0), current at the reference fixture's key
/// values and indices.
const REF_CURRENCY: Currency = Currency {
    context: [5; 32],
    direction: 0x8300,
    item: [6; 48],
    key_id: [7; 32],
    indices: [0, 0],
};
const BACK_CURRENCY: Currency = Currency {
    context: [0x94; 32],
    direction: 0x8301,
    item: [0x93; 48],
    key_id: [0x92; 32],
    indices: [0, 0],
};
const REF_RELATIONSHIP: Id = [0x95; 32];
const SIBLING: Id = [0x22; 32];
const PEER: Id = [0x99; 32];

#[path = "support/reference_grant_agreement.rs"]
mod reference_grant_agreement;

/// The reference engine and the model in lockstep. The reference keeps one enabled/eligible/messaging flag set
/// and one login generation for its sole fixture device. Its state is a seeded prototype snapshot at login
/// and sender-control generation 2.
struct ReferenceLockstep {
    model: Model,
    memory: Memory,
}
impl ReferenceLockstep {
    fn new(siblings: &[Id]) -> Self {
        let mut model = Model::new(fixture::CLOCK);
        for d in [DEVICE].iter().chain(siblings) {
            model.enroll(*d, ACCOUNT, 2, Roles::BOTH).unwrap();
        }
        model.enroll([0x98; 32], PEER, 2, Roles::BOTH).unwrap();
        let out = DirectionSpec {
            route: ROUTE,
            queue: [0x97; 32],
            sender: ACCOUNT,
            recipient: PEER,
            currency: REF_CURRENCY,
            sender_control_generation: 2,
        };
        let back = DirectionSpec {
            route: [0x96; 32],
            queue: QUEUE,
            sender: PEER,
            recipient: ACCOUNT,
            currency: BACK_CURRENCY,
            sender_control_generation: 2,
        };
        model.open(REF_RELATIONSHIP, [out, back]).unwrap();
        let mut memory = Memory::fixture().unwrap();
        for sibling in siblings {
            memory.fixture_sibling(*sibling, true).unwrap();
        }
        Self { model, memory }
    }
    /// One `SUBMIT` on `ROUTE` of message `message` by `device` at login generation `login`, under `currency`,
    /// naming sender-control generation `control`: the envelope-only (model, reference) pair.
    fn submit(
        &mut self,
        device: Id,
        login: u64,
        message: u8,
        currency: &Currency,
        control: u64,
    ) -> (EnvelopeOnly, EnvelopeOnly) {
        let header = fixture::header(currency, control, message);
        let model = self.model.submit(session(device, login), ROUTE, &header);
        let bytes = fixture::submit_request(ROUTE, &header).unwrap();
        let request = Request::decode(MESSAGES, &bytes).unwrap();
        // This generation comparison resolves the current enrollment. The
        // direct reference storage tests cover a captured enrollment's lifetime.
        let principal = Principal {
            account: ACCOUNT,
            device,
            generation: login,
            enrollment: self.memory.enrollment(device).unwrap_or_default(),
        };
        // Not about rate limits: an unmetered ledger (sigrelay_relay_conformance::limits).
        let limits = sigrelay_relay_conformance::limits::unmetered();
        let input = storage::input(&request, principal, &limits).unwrap();
        let result = self.memory.execute(input);
        let engine = fixture::outcome(result).unwrap();
        if let sigrelay_relay_conformance::multi_device::Outcome::Admitted { seq, ordinal } =
            &engine
        {
            // These stores contain only envelopes, so both returned positions advance together.
            assert_eq!(seq, ordinal);
        }
        (model.envelope_only(), engine.envelope_only())
    }
    /// Both `BOOTSTRAP` releases, then a synthetic currency transition for this envelope-only comparison, not the
    /// signed schedule ([`trace::own_slots`]): `ACCOUNT`'s own slots 1 to 7, the last its rotation slot, so its A
    /// index and sender-control generation move to 7 and 3. The peer's slots of those days are left out, so `ROUTE`
    /// keeps the reference fixture's key. The reference has no release or sender-control state; its currency
    /// indices are seeded to match, as the shared suite's `currency` hook does. Returns the route's new currency.
    fn rotation_slot(&mut self) -> Currency {
        let r = REF_RELATIONSHIP;
        let peer_bootstrap = Release {
            kind: ReleaseKind::Bootstrap,
            item: REF_CURRENCY.item,
            key_id: REF_CURRENCY.key_id,
        };
        let own_bootstrap = Release {
            item: BACK_CURRENCY.item,
            key_id: BACK_CURRENCY.key_id,
            ..peer_bootstrap
        };
        self.model.release(r, ACCOUNT, own_bootstrap).unwrap();
        self.model.release(r, PEER, peer_bootstrap).unwrap();
        assert_eq!(trace::own_slots(&mut self.model, r, ACCOUNT, 7), Ok(7));
        let now = self.model.currency(ROUTE).unwrap();
        assert_eq!(now.indices, [7, 0]);
        assert_eq!(
            (now.item, now.key_id),
            (REF_CURRENCY.item, REF_CURRENCY.key_id)
        );
        self.memory.current_indices = now.indices;
        now
    }
}

const fn admitted(ordinal: u64) -> EnvelopeOnly {
    EnvelopeOnly::Admitted { ordinal }
}
const REJECTED: EnvelopeOnly = EnvelopeOnly::Rejected;

#[test]
fn one_device_reference_agrees_with_the_model() {
    let mut l = ReferenceLockstep::new(&[]);
    let c = REF_CURRENCY;
    let refused = EnvelopeOnly::SubmitRejected;
    assert_eq!(l.submit(DEVICE, 2, 1, &c, 3), (refused, refused));
    assert_eq!(l.submit(DEVICE, 2, 1, &c, 2), (admitted(1), admitted(1)));
    assert_eq!(l.submit(DEVICE, 2, 1, &c, 2), (admitted(1), admitted(1)));
    // Development authorization control: a sole device that is also the last manager cannot be removed
    // through the signed production path (G-5, V2-DEV-025).
    l.model.remove(DEVICE).unwrap();
    l.memory.enabled = false;
    assert_eq!(l.submit(DEVICE, 2, 2, &c, 2), (REJECTED, REJECTED));
}

/// MD-OPUS-01: (a) one device after a daily login rotation, the relationship's sender-control generation still 2;
/// (b) a rotation slot moves the sender-control generation to 3 while the login generation stays 2. In (b) an
/// exact replay across the slot keeps its original result and a fresh attempt naming the old generation is stale
/// (SQ-1), so removing the comparison or checking the generation before replay cannot pass (MDR-SOL-03).
fn md_opus_01_reference() -> Vec<(EnvelopeOnly, EnvelopeOnly)> {
    let c = REF_CURRENCY;
    let mut a = ReferenceLockstep::new(&[]);
    assert_eq!(a.model.rotate_login(DEVICE), Ok(3));
    a.memory.generation = 3;
    let mut pairs = vec![a.submit(DEVICE, 3, 1, &c, 2)];
    let mut b = ReferenceLockstep::new(&[]);
    pairs.push(b.submit(DEVICE, 2, 1, &c, 2));
    let now = b.rotation_slot();
    pairs.push(b.submit(DEVICE, 2, 1, &c, 2));
    pairs.push(b.submit(DEVICE, 2, 2, &now, 3));
    pairs.push(b.submit(DEVICE, 2, 3, &now, 2));
    pairs
}

#[test]
fn md_opus_01_reference_witness() {
    // The fixed-key reference uses the login generation as its first-admission currency pin.
    assert_eq!(
        md_opus_01_reference(),
        [
            (admitted(1), EnvelopeOnly::SubmitRejected),
            (admitted(1), admitted(1)),
            (admitted(1), admitted(1)),
            (admitted(2), EnvelopeOnly::SubmitRejected),
            (EnvelopeOnly::StaleRefresh, admitted(2)),
        ]
    );
}

#[test]
#[ignore = "red until the MD-OPUS-01 fix lane: the reference compares sender-control and login generations"]
fn md_opus_01_reference_red() {
    for (model, reference) in md_opus_01_reference() {
        assert_eq!(reference, model);
    }
}

/// MD-OPUS-02: (a) `DEVICE` removed while `SIBLING` remains; (b) `DEVICE` loses `messaging_participation`, then
/// retries an already-admitted logical id; (c) a same-account device without an entitlement in the relationship
/// (MDR-SOL-05). After each transition an eligible sibling submits a fresh message (MDR-SOL-04). Project
/// the fixture device's transitions onto its reference flags and seed the same sibling grant.
fn md_opus_02_reference() -> Vec<(EnvelopeOnly, EnvelopeOnly)> {
    let c = REF_CURRENCY;
    let mut a = ReferenceLockstep::new(&[SIBLING]);
    let mut pairs = vec![a.submit(SIBLING, 2, 1, &c, 2)];
    pairs.push(a.submit(DEVICE, 2, 1, &c, 2));
    a.model.remove(DEVICE).unwrap();
    a.memory.enabled = false;
    pairs.push(a.submit(DEVICE, 2, 2, &c, 2));
    pairs.push(a.submit(SIBLING, 2, 3, &c, 2));
    let mut b = ReferenceLockstep::new(&[SIBLING]);
    pairs.push(b.submit(DEVICE, 2, 1, &c, 2));
    b.model.set_roles(DEVICE, Roles::CONTROL_ONLY).unwrap();
    b.memory.messaging = false;
    pairs.push(b.submit(DEVICE, 2, 1, &c, 2));
    pairs.push(b.submit(DEVICE, 2, 2, &c, 2));
    pairs.push(b.submit(SIBLING, 2, 3, &c, 2));
    let mut x = ReferenceLockstep::new(&[]);
    let incomplete = [0x23; 32];
    x.model.enroll(incomplete, ACCOUNT, 2, Roles::BOTH).unwrap();
    x.memory.fixture_sibling(incomplete, false).unwrap();
    pairs.push(x.submit(DEVICE, 2, 1, &c, 2));
    pairs.push(x.submit(incomplete, 2, 1, &c, 2));
    pairs.push(x.submit(incomplete, 2, 2, &c, 2));
    pairs.push(x.submit(DEVICE, 2, 2, &c, 2));
    pairs
}

#[test]
fn md_opus_02_reference_agreement() {
    // V2-RECV-002 clause 4: “it is eligible for the relationship”.
    assert_eq!(
        md_opus_02_reference(),
        [
            (admitted(1), admitted(1)),
            (admitted(1), admitted(1)),
            (REJECTED, REJECTED),
            (admitted(2), admitted(2)),
            (admitted(1), admitted(1)),
            (REJECTED, REJECTED),
            (REJECTED, REJECTED),
            (admitted(2), admitted(2)),
            (admitted(1), admitted(1)),
            (REJECTED, REJECTED),
            (REJECTED, REJECTED),
            (admitted(2), admitted(2)),
        ]
    );
}
