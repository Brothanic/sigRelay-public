use super::*;
use sigrelay_relay_conformance::{
    limits::{route_limited, ManualClock},
    multi_device::Outcome,
};
use sigrelay_relay_edge::http::{Events, Wake};
use sigrelay_relay_interface::{array, rate::RouteQuota};
use sigrelay_wire::contexts::MessageHeader;
use std::time::Duration;

fn principal(l: &mut Lockstep, device: Id, account: Id) -> Principal {
    l.serving
        .bind_enrollment(Principal {
            account,
            device,
            generation: 2,
            enrollment: [0; 16],
        })
        .unwrap()
}

fn read(principal: Principal, queue: Id) -> Read {
    Read {
        principal,
        queue,
        after: 0,
        limit: 64,
    }
}

fn session(p: Principal) -> Session {
    Session {
        device: p.device,
        login_generation: p.generation,
    }
}

fn grant(l: &mut Lockstep, device: Id, queue: Id, enabled: bool) {
    let mut sql = l.cluster.sql(DB);
    let mut tx = sql.transaction().unwrap();
    tx.query_one("SELECT pg_advisory_xact_lock(684614)", &[])
        .unwrap();
    let key: &[&(dyn postgres::types::ToSql + Sync)] = &[&&device[..], &&queue[..]];
    let n = if enabled {
        l.model.add_member(device, trace::RELATIONSHIP).unwrap();
        tx.execute(
            "INSERT INTO relay.entitlements SELECT $1,d.queue,d.seq,d.seq,d.ordinal,pg_catalog.uuid_send(pg_catalog.gen_random_uuid()) FROM relay.directions d WHERE d.queue=$2",
            key,
        )
    } else {
        l.model.withdraw_member(device, trace::RELATIONSHIP).unwrap();
        tx.execute("DELETE FROM relay.entitlements WHERE device=$1 AND queue=$2", key)
    }
    .unwrap();
    assert_eq!(n, 1);
    tx.commit().unwrap();
}

#[test]
fn relationship_grants_replay_and_three_route_units_agree_with_the_model() {
    let mut l = Lockstep::new(&[A1, A2], true);
    let a = principal(&mut l, A1, ALICE);
    let sibling = principal(&mut l, A2, ALICE);
    let scoped = principal(&mut l, A4, ALICE);
    let bob = principal(&mut l, B1, BOB);
    let carol = principal(&mut l, C1, CAROL);
    let mut reader = l
        .cluster
        .attached(&l.maintenance, DB, support::fixed())
        .unwrap();
    let mut holdout = l
        .cluster
        .attached(&l.maintenance, DB, support::fixed())
        .unwrap();
    let bob_read = read(bob, trace::QUEUE_B);
    let carol_read = read(carol, AC.queue);
    assert_eq!(reader.execute(Input::Fetch(bob_read)).unwrap().len(), 1);
    assert_eq!(holdout.execute(Input::Fetch(carol_read)).unwrap().len(), 1);
    let mut wake = reader.events().unwrap();
    let mut other_wake = holdout.events().unwrap();
    let limits = route_limited(&ManualClock::default());
    let check = |l: &mut Lockstep, p: Principal, route: Id, header: &MessageHeader, expected| {
        assert_eq!(l.model.submit(session(p), route, header), expected);
        assert_eq!(
            fixture::outcome(fixture::execute_submit(
                &mut l.serving,
                p,
                route,
                header,
                &limits
            ))
            .unwrap(),
            expected
        );
    };
    let send = |l: &mut Lockstep, p, d: DirectionSpec, id, expected| {
        check(
            l,
            p,
            d.route,
            &fixture::header(&d.currency, 2, id),
            expected,
        );
    };
    let pair = |n| Outcome::Admitted { seq: n, ordinal: n };
    send(&mut l, a, trace::AB, 1, pair(1));
    assert!(wake.wait(Duration::ZERO).unwrap() == Wake::Event);
    send(&mut l, scoped, trace::AB, 1, Outcome::Rejected);
    send(&mut l, scoped, trace::AB, 2, Outcome::Rejected);
    assert!(wake.wait(Duration::ZERO).unwrap() == Wake::Timeout);
    assert!(other_wake.wait(Duration::ZERO).unwrap() == Wake::Timeout);
    send(&mut l, scoped, AC, 1, pair(1));
    assert!(other_wake.wait(Duration::ZERO).unwrap() == Wake::Event);
    assert!(wake.wait(Duration::ZERO).unwrap() == Wake::Timeout);

    send(&mut l, bob, trace::BA, 1, pair(1));
    grant(&mut l, A2, QUEUE_A, false);
    let sibling_read = read(sibling, QUEUE_A);
    assert!(matches!(
        l.serving.execute(Input::Fetch(sibling_read)),
        Err(Error::Rejected)
    ));
    for id in [1, 2] {
        send(&mut l, sibling, trace::AB, id, Outcome::Rejected);
    }
    grant(&mut l, A2, QUEUE_A, true);
    assert_eq!(l.model.cursor_of(A2, trace::RELATIONSHIP), Some((1, 1)));
    assert_eq!(
        l.serving.execute(Input::Fetch(sibling_read)).unwrap().len(),
        1
    );
    assert!(l
        .model
        .fetch(session(sibling), QUEUE_A, 0)
        .unwrap()
        .is_empty());
    send(&mut l, sibling, trace::AB, 1, pair(1));
    send(&mut l, bob, trace::BA, 2, pair(2));
    let page = l.serving.execute(Input::Fetch(sibling_read)).unwrap();
    assert_eq!(page.len(), 3);
    assert_eq!(array::<8>(&page[1], 24).unwrap(), 2u64.to_be_bytes());
    assert_eq!(
        l.model.fetch(session(sibling), QUEUE_A, 0).unwrap().len(),
        1
    );

    let mut expired = fixture::header(&CURRENCY_AB, 2, 2);
    expired.deadline = fixture::CLOCK - 1;
    let mut stale = fixture::header(&CURRENCY_AB, 2, 2);
    stale.k_p0 = 1;
    for mut header in [expired, stale] {
        check(&mut l, sibling, ROUTE_AB, &header, Outcome::SubmitRejected);
        check(&mut l, scoped, ROUTE_AB, &header, Outcome::Rejected);
        header.logical_id = [1; 32];
        check(&mut l, sibling, ROUTE_AB, &header, pair(1));
    }
    assert!(wake.wait(Duration::ZERO).unwrap() == Wake::Timeout);
    for id in [2, 3] {
        send(&mut l, sibling, trace::AB, id, pair(u64::from(id)));
        assert!(wake.wait(Duration::ZERO).unwrap() == Wake::Event);
    }
    assert!(RouteQuota::new(&limits, ROUTE_AB).reserve().is_err());
    assert!(other_wake.wait(Duration::ZERO).unwrap() == Wake::Timeout);
    assert_eq!(reader.execute(Input::Fetch(bob_read)).unwrap().len(), 7);
    assert_eq!(holdout.execute(Input::Fetch(carol_read)).unwrap().len(), 3);
    let mut sql = l.cluster.sql(DB);
    assert_eq!(support::custody_count(&mut sql), 6);
    let replay: i64 = sql
        .query_one("SELECT count(*) FROM relay.replay", &[])
        .unwrap()
        .get(0);
    assert_eq!(replay, 6);
}

#[test]
fn a_live_reciprocal_binding_must_agree_on_each_endpoint_and_reverse_queue() {
    let mut l = Lockstep::new(&[A1, A2], true);
    let a = principal(&mut l, A1, ALICE);
    let limits = sigrelay_relay_conformance::limits::unmetered();
    let submit = |store: &mut Store, id| {
        let header = fixture::header(&CURRENCY_AB, 2, id);
        fixture::outcome(fixture::execute_submit(
            store, a, ROUTE_AB, &header, &limits,
        ))
        .unwrap()
    };
    let first = Outcome::Admitted { seq: 1, ordinal: 1 };
    assert_eq!(submit(&mut l.serving, 1), first);
    let mut sql = l.cluster.sql(DB);
    for (statement, wrong, right) in [
        (
            "UPDATE relay.directions SET sender=$1 WHERE queue=$2",
            CAROL,
            BOB,
        ),
        (
            "UPDATE relay.directions SET recipient=$1 WHERE queue=$2",
            CAROL,
            ALICE,
        ),
        (
            "UPDATE relay.directions SET mirror_queue=$1 WHERE queue=$2",
            AC.queue,
            trace::QUEUE_B,
        ),
    ] {
        assert_eq!(
            sql.execute(statement, &[&&wrong[..], &&QUEUE_A[..]])
                .unwrap(),
            1
        );
        assert_eq!(submit(&mut l.serving, 1), Outcome::Rejected);
        assert_eq!(submit(&mut l.serving, 2), Outcome::Rejected);
        assert_eq!(
            sql.execute(statement, &[&&right[..], &&QUEUE_A[..]])
                .unwrap(),
            1
        );
        assert_eq!(submit(&mut l.serving, 1), first);
    }
    assert_eq!(
        submit(&mut l.serving, 2),
        Outcome::Admitted { seq: 2, ordinal: 2 }
    );
}
