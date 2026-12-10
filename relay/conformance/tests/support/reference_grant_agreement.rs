use super::*;
use sigrelay_relay_conformance::limits::{route_limited, ManualClock};
use sigrelay_relay_interface::{
    array,
    rate::RouteQuota,
    storage::{Input, Read},
};
use sigrelay_wire::contexts::MessageHeader;

const OTHER: Id = [0xae; 32];
const OTHER_PEER: Id = [0xaf; 32];
const SCOPED: Id = [0xad; 32];

fn pair(seed: u8, peer: Id) -> [DirectionSpec; 2] {
    [
        DirectionSpec {
            route: [seed; 32],
            queue: [seed + 1; 32],
            sender: ACCOUNT,
            recipient: peer,
            currency: REF_CURRENCY,
            sender_control_generation: 2,
        },
        DirectionSpec {
            route: [seed + 2; 32],
            queue: [seed + 3; 32],
            sender: peer,
            recipient: ACCOUNT,
            currency: BACK_CURRENCY,
            sender_control_generation: 2,
        },
    ]
}

fn principal(memory: &Memory, device: Id, account: Id) -> Principal {
    Principal {
        account,
        device,
        generation: 2,
        enrollment: memory.enrollment(device).unwrap(),
    }
}

#[test]
fn relationship_grants_replay_and_three_route_units_agree_with_the_model() {
    let [out, back] = pair(0xd0, PEER);
    let [other, other_back] = pair(0xe0, OTHER);
    let mut memory = Memory::fixture().unwrap();
    let mut model = Model::new(fixture::CLOCK);
    for (device, account) in [
        (DEVICE, ACCOUNT),
        (SIBLING, ACCOUNT),
        (SCOPED, ACCOUNT),
        (PEER, PEER),
        (OTHER_PEER, OTHER),
    ] {
        model.enroll(device, account, 2, Roles::BOTH).unwrap();
    }
    for (id, directions) in [
        (REF_RELATIONSHIP, [out, back]),
        (OTHER, [other, other_back]),
    ] {
        model.open(id, directions).unwrap();
        memory.fixture_pair(directions).unwrap();
    }
    model.withdraw_member(SCOPED, REF_RELATIONSHIP).unwrap();
    model.withdraw_member(DEVICE, OTHER).unwrap();
    model.withdraw_member(SIBLING, OTHER).unwrap();
    for (queue, device) in [
        (back.queue, DEVICE),
        (back.queue, SIBLING),
        (out.queue, PEER),
        (other_back.queue, SCOPED),
        (other.queue, OTHER_PEER),
    ] {
        memory.fixture_grant(queue, device, true).unwrap();
    }
    let a = principal(&memory, DEVICE, ACCOUNT);
    let sibling = principal(&memory, SIBLING, ACCOUNT);
    let scoped = principal(&memory, SCOPED, ACCOUNT);
    let peer = principal(&memory, PEER, PEER);
    let limits = route_limited(&ManualClock::default());
    let check = |memory: &mut Memory,
                 model: &mut Model,
                 who: Principal,
                 route,
                 header: &MessageHeader,
                 expected| {
        assert_eq!(
            model.submit(session(who.device, 2), route, header),
            expected
        );
        let result = fixture::execute_submit(memory, who, route, header, &limits);
        assert_eq!(fixture::outcome(result).unwrap(), expected);
    };
    let send = |memory: &mut Memory, model: &mut Model, who, d: DirectionSpec, id, expected| {
        check(
            memory,
            model,
            who,
            d.route,
            &fixture::header(&d.currency, 2, id),
            expected,
        );
    };
    let pair = |n| Outcome::Admitted { seq: n, ordinal: n };
    send(&mut memory, &mut model, a, out, 1, pair(1));
    send(&mut memory, &mut model, scoped, out, 1, Outcome::Rejected);
    send(&mut memory, &mut model, scoped, out, 2, Outcome::Rejected);
    send(&mut memory, &mut model, scoped, other, 1, pair(1));
    send(&mut memory, &mut model, peer, back, 1, pair(1));

    memory.fixture_grant(back.queue, SIBLING, false).unwrap();
    model.withdraw_member(SIBLING, REF_RELATIONSHIP).unwrap();
    for id in [1, 2] {
        send(&mut memory, &mut model, sibling, out, id, Outcome::Rejected);
    }
    memory.fixture_grant(back.queue, SIBLING, true).unwrap();
    model.add_member(SIBLING, REF_RELATIONSHIP).unwrap();
    assert_eq!(model.cursor_of(SIBLING, REF_RELATIONSHIP), Some((1, 1)));
    let read = Read {
        principal: sibling,
        queue: back.queue,
        after: 0,
        limit: 64,
    };
    assert!(model
        .fetch(session(SIBLING, 2), back.queue, 0)
        .unwrap()
        .is_empty());
    assert_eq!(memory.execute(Input::Fetch(read)).unwrap().len(), 1);
    send(&mut memory, &mut model, sibling, out, 1, pair(1));
    send(&mut memory, &mut model, peer, back, 2, pair(2));
    let page = memory.execute(Input::Fetch(read)).unwrap();
    assert_eq!(page.len(), 3);
    assert_eq!(array::<8>(&page[1], 24).unwrap(), 2u64.to_be_bytes());
    assert_eq!(
        model
            .fetch(session(SIBLING, 2), back.queue, 0)
            .unwrap()
            .len(),
        1
    );

    let mut expired = fixture::header(&out.currency, 2, 2);
    expired.deadline = fixture::CLOCK - 1;
    let mut stale = fixture::header(&out.currency, 2, 2);
    stale.k_p0 = 1;
    for mut header in [expired, stale] {
        for (who, expected) in [
            (sibling, Outcome::SubmitRejected),
            (scoped, Outcome::Rejected),
        ] {
            check(&mut memory, &mut model, who, out.route, &header, expected);
        }
        header.logical_id = [1; 32];
        check(
            &mut memory,
            &mut model,
            sibling,
            out.route,
            &header,
            pair(1),
        );
    }
    send(&mut memory, &mut model, sibling, out, 2, pair(2));
    send(&mut memory, &mut model, sibling, out, 3, pair(3));
    assert!(RouteQuota::new(&limits, out.route).reserve().is_err());
    assert_eq!(
        model.fetch(session(PEER, 2), out.queue, 0).unwrap().len(),
        3
    );
    let peer_page = memory
        .execute(Input::Fetch(Read {
            principal: peer,
            queue: out.queue,
            ..read
        }))
        .unwrap();
    assert_eq!(peer_page.len(), 7);
    let holdout = principal(&memory, OTHER_PEER, OTHER);
    let holdout_page = memory
        .execute(Input::Fetch(Read {
            principal: holdout,
            queue: other.queue,
            ..read
        }))
        .unwrap();
    assert_eq!(holdout_page.len(), 3);
    assert_eq!(
        model
            .fetch(session(OTHER_PEER, 2), other.queue, 0)
            .unwrap()
            .len(),
        1
    );
}
