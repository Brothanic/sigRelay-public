#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic reference fixtures and assertions"
)]
//! QUOTA-2 round 2 (Q2-ASTRA-02, -03): a reference admission is staged completely before it is published, and a
//! refusal changes no replay state.
use super::*;
use crate::{
    limits::{route_limited, ManualClock},
    suite::envelope_attempt,
};
use sigrelay_relay_interface::rate::RouteQuota;

const P: Principal = Principal {
    account: ACCOUNT,
    device: DEVICE,
    generation: 2,
    enrollment: [0; 16],
};

fn submit(
    m: &mut Memory,
    limits: &Ledger,
    logical: u8,
    deadline: u64,
) -> Result<Vec<Vec<u8>>, Error> {
    let env = envelope_attempt(logical, logical, deadline);
    let enrollment = m.enrollment(DEVICE).unwrap();
    m.execute(Input::Submit(Admission {
        account: ACCOUNT,
        device: DEVICE,
        generation: 2,
        enrollment,
        route: ROUTE,
        envelope: &env,
        quota: RouteQuota::new(limits, ROUTE),
    }))
}
/// The `SubmitResultCore` status.
fn code(r: &[Vec<u8>]) -> u16 {
    u16::from_be_bytes(r[0][24..26].try_into().unwrap())
}
type State = (Vec<Vec<u8>>, Vec<Vec<u8>>, Replay);
/// Everything an admission can publish: high water, the custody page and the replay records.
fn state(m: &mut Memory) -> State {
    let principal = Principal {
        enrollment: m.enrollment(DEVICE).unwrap(),
        ..P
    };
    let high = m
        .execute(Input::HighWater {
            principal,
            queue: QUEUE,
        })
        .unwrap();
    let page = m
        .execute(Input::Fetch(Read {
            principal,
            queue: QUEUE,
            after: 0,
            limit: 64,
        }))
        .unwrap();
    (high, page, m.replay.clone())
}
/// Route units still available, taken from the ledger itself.
fn units(limits: &Ledger) -> usize {
    (0..8)
        .take_while(|_| {
            RouteQuota::new(limits, ROUTE)
                .reserve()
                .map(|d| d.keep())
                .is_ok()
        })
        .count()
}

#[test]
fn new_grant_in_existing_enrollment_skips_retained_history() {
    let sibling = Principal {
        device: [99; 32],
        ..P
    };
    let mut store = Memory::fixture().unwrap();
    store.fixture_sibling(sibling.device, true).unwrap();
    let limits = crate::limits::unmetered();
    submit(&mut store, &limits, 1, 100_000).unwrap();
    let read = Read {
        principal: Principal {
            enrollment: store.enrollment(sibling.device).unwrap(),
            ..sibling
        },
        queue: QUEUE,
        after: 0,
        limit: 1,
    };
    let mut grant = None;
    assert_eq!(store.read_page(read, &mut grant).unwrap().len(), 3);
    store.fixture_sibling(sibling.device, false).unwrap();
    assert_eq!(
        store.check_page_authority(read, grant, None),
        Err(Error::Rejected)
    );
    store.fixture_sibling(sibling.device, true).unwrap();
    assert_eq!(store.read_page(read, &mut None).unwrap().len(), 1);
    assert_eq!(
        store.check_page_authority(read, grant, Some(1)),
        Err(Error::Rejected)
    );
    submit(&mut store, &limits, 2, 100_000).unwrap();
    assert_eq!(store.read_page(read, &mut None).unwrap().len(), 3);
    let mut new_grant = None;
    store.read_page(read, &mut new_grant).unwrap();
    assert_eq!(store.check_page_authority(read, new_grant, Some(2)), Ok(()));
}

#[test]
fn replacement_sibling_starts_at_head_and_requires_a_new_port() {
    let sibling = Principal {
        device: [99; 32],
        ..P
    };
    let mut store = Memory::fixture().unwrap();
    store.fixture_sibling(sibling.device, true).unwrap();
    let shared = Arc::new(Mutex::new(store));
    let mut old = Reference::new(shared.clone(), sibling);
    let fetch = crate::suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let request = Request::decode(MESSAGES, &fetch).unwrap();
    {
        let mut store = shared.lock().unwrap();
        submit(&mut store, &crate::limits::unmetered(), 1, 100_000).unwrap();
    }
    let page = old.respond(&request, &mut None).unwrap();
    assert_eq!(&page[88..92], &[0x92, 0, 0, 3]);
    {
        let mut store = shared.lock().unwrap();
        store.remove_fixture_device(sibling.device);
        store.fixture_sibling(sibling.device, true).unwrap();
    }
    assert_eq!(
        old.check_page_authority(&request, None, Some(1)),
        Err(Error::Rejected)
    );
    assert_eq!(
        &old.respond(&request, &mut None).unwrap()[88..],
        &[0x92, 4, 0, 0]
    );
    let mut fresh = Reference::new(shared, sibling);
    assert_eq!(
        &fresh.respond(&request, &mut None).unwrap()[88..92],
        &[0x92, 0, 0, 1]
    );
}

#[test]
fn storage_uses_the_captured_enrollment_even_when_the_tuple_recurs() {
    let mut store = Memory::fixture().unwrap();
    let device = [99; 32];
    store.fixture_sibling(device, true).unwrap();
    let old = Principal {
        device,
        enrollment: store.enrollment(device).unwrap(),
        ..P
    };
    let limits = crate::limits::unmetered();
    submit(&mut store, &limits, 1, 100_000).unwrap();
    store.remove_fixture_device(device);
    store.fixture_sibling(device, true).unwrap();
    let fresh = Principal {
        enrollment: store.enrollment(device).unwrap(),
        ..old
    };
    assert!(old != fresh);
    for id in [1, 2] {
        let bytes = crate::suite::request(
            Operation::Submit,
            &[
                &crate::suite::reference(0x9600, ROUTE),
                &envelope_attempt(id, id, 100_000),
            ],
        );
        let request = Request::decode(MESSAGES, &bytes).unwrap();
        assert_eq!(
            store.execute(input(&request, old, &limits).unwrap()),
            Err(Error::Rejected)
        );
        let entries = store
            .execute(input(&request, fresh, &limits).unwrap())
            .unwrap();
        assert_eq!(code(&entries), 0x9201);
    }
    let read = Read {
        principal: old,
        queue: QUEUE,
        after: 0,
        limit: 1,
    };
    for attempt in [
        Input::Fetch(read),
        Input::HighWater {
            principal: old,
            queue: QUEUE,
        },
        Input::Cursor {
            principal: old,
            queue: QUEUE,
            seq: 1,
            ordinal: 1,
        },
    ] {
        assert_eq!(store.execute(attempt), Err(Error::Rejected));
    }
    let entries = store
        .execute(Input::Fetch(Read {
            principal: fresh,
            ..read
        }))
        .unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(array::<8>(&entries[1], 24).unwrap(), 2u64.to_be_bytes());
}

#[test]
fn replacing_a_store_invalidates_its_enrollment_and_grant() {
    let memory = Arc::new(Mutex::new(Memory::fixture().unwrap()));
    let mut stale = Reference::new(Arc::clone(&memory), P);
    let bytes = crate::suite::fetch(Operation::Fetch, QUEUE, 0, 1);
    let request = Request::decode(MESSAGES, &bytes).unwrap();
    let mut grant = None;
    assert_eq!(
        &stale.respond(&request, &mut grant).unwrap()[88..92],
        &[0x92, 0, 0, 1]
    );
    assert!(grant.is_some());
    *memory.lock().unwrap() = Memory::fixture().unwrap();
    assert_eq!(
        &stale.respond(&request, &mut None).unwrap()[88..],
        &[0x92, 4, 0, 0]
    );
    let fresh = Reference::new(Arc::clone(&memory), P);
    let mut store = memory.lock().unwrap();
    let read = page_read(&request, stale.principal).unwrap();
    assert_eq!(store.read_page(read, &mut None), Err(Error::Rejected));
    let read = Read {
        principal: fresh.principal,
        ..read
    };
    assert_eq!(
        store.check_page_authority(read, grant, None),
        Err(Error::Rejected)
    );
    assert_eq!(store.read_page(read, &mut None).unwrap().len(), 1);
}

#[test]
fn same_floor_regrant_rejects_a_prepared_empty_page_and_ends_the_idle_stream() {
    let mut store = Memory::fixture().unwrap();
    let device = [99; 32];
    store.fixture_sibling(device, true).unwrap();
    let principal = Principal {
        device,
        enrollment: store.enrollment(device).unwrap(),
        ..P
    };
    let read = Read {
        principal,
        queue: QUEUE,
        after: 0,
        limit: 1,
    };
    let mut grant = None;
    assert_eq!(store.read_page(read, &mut grant).unwrap().len(), 1);
    assert_eq!(store.check_page_authority(read, grant, None), Ok(()));
    let memory = Arc::new(Mutex::new(store));
    let mut port = Reference::new(Arc::clone(&memory), principal);
    let bytes = crate::suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let stream = port
        .subscribe(Request::decode(MESSAGES, &bytes).unwrap())
        .unwrap();
    assert!(port.next_page(stream).unwrap().is_none());
    {
        let mut store = memory.lock().unwrap();
        store.fixture_sibling(device, false).unwrap();
        store.fixture_sibling(device, true).unwrap();
        assert_eq!(
            store.check_page_authority(read, grant, None),
            Err(Error::Rejected)
        );
        assert_eq!(store.read_page(read, &mut None).unwrap().len(), 1);
        submit(&mut store, &crate::limits::unmetered(), 1, 100_000).unwrap();
    }
    let refused = port.next_page(stream).unwrap().unwrap();
    assert_eq!(&refused.as_bytes()[88..], &[0x92, 4, 0, 0]);
}

#[test]
fn idle_expiry_keeps_each_record_through_its_own_deadline() {
    let limits = route_limited(&ManualClock::default());
    let mut m = Memory::fixture().unwrap();
    let custody_end = m.clock + RETENTION_MS;
    let deadline = custody_end + 300_000;
    let replay_end = deadline + 300_000;
    let original = submit(&mut m, &limits, 1, deadline).unwrap();
    assert_eq!(code(&original), 0x9201);
    m.set_clock(custody_end);
    assert_eq!(m.queues[&QUEUE].rows.len(), 1);
    m.set_clock(custody_end + 1);
    assert!(m.queues[&QUEUE].rows.is_empty());
    m.set_clock(replay_end);
    assert!(submit(&mut m, &limits, 1, deadline).unwrap() == original);
    m.set_clock(replay_end + 1);
    assert!(m.replay.is_empty() && m.expiries.is_empty());
    assert_eq!(code(&submit(&mut m, &limits, 1, deadline).unwrap()), 0x9204);
    assert_eq!(units(&limits), 2);
}

#[test]
fn reads_keep_live_custody_visible_with_expired_rows_still_stored() {
    let limits = crate::limits::unmetered();
    let mut m = Memory::fixture().unwrap();
    let first_expiry = m.clock + RETENTION_MS;
    let deadline = m.clock + 100_000;
    assert_eq!(code(&submit(&mut m, &limits, 1, deadline).unwrap()), 0x9201);
    m.set_clock(m.clock + 1);
    assert_eq!(code(&submit(&mut m, &limits, 2, deadline).unwrap()), 0x9201);

    // Sample relay time on the serving path before an idle sweep can run.
    m.clock = first_expiry + 1;
    assert_eq!(m.queues[&QUEUE].rows.len(), 2);
    let (high, page, _) = state(&mut m);
    assert_eq!(page.len(), 3); // Page header, sequenced entry, and envelope.
    assert!(page[2] == envelope_attempt(2, 2, deadline));
    assert_eq!(high[0][88..], 1u64.to_be_bytes());
}

#[test]
fn a_backlog_drains_in_batches_and_reused_replay_keys_survive() {
    let limits = crate::limits::unmetered();
    let mut m = Memory::fixture().unwrap();
    for id in 1..=65 {
        assert_eq!(code(&submit(&mut m, &limits, id, 100_000).unwrap()), 0x9201);
    }
    let end = m.clock + RETENTION_MS;
    m.set_clock(end);
    assert_eq!(m.expiries.len(), 130);
    m.set_clock(end + 1);
    assert_eq!(m.expiries.len(), 130 - EXPIRY_BATCH);
    assert!(m.queues[&QUEUE].rows.contains_key(&65));
    let (high, page, _) = state(&mut m);
    let tuple = |seq: u64, ordinal: u64| {
        [66u64, 65, seq, ordinal, 0]
            .into_iter()
            .flat_map(u64::to_be_bytes)
            .collect::<Vec<_>>()
    };
    assert_eq!(high[0][56..], tuple(0, 0));
    assert_eq!(page.len(), 1);
    let principal = Principal {
        enrollment: m.enrollment(DEVICE).unwrap(),
        ..P
    };
    assert!(m
        .execute(Input::Cursor {
            principal,
            queue: QUEUE,
            seq: 65,
            ordinal: 65,
        })
        .unwrap()
        .is_empty());
    assert_eq!(state(&mut m).0[0][56..], tuple(65, 65));
    let fresh = submit(&mut m, &limits, 1, end + 100_000).unwrap();
    assert_eq!(code(&fresh), 0x9201);
    m.set_clock(end + 1);
    assert_eq!(m.replay.len(), 1);
    assert_eq!(m.queues[&QUEUE].rows.len(), 1);
    assert!(submit(&mut m, &limits, 1, end + 100_000).unwrap() == fresh);
}

#[test]
fn committed_authority_changes_discard_prepared_reference_pages() {
    let changes: [fn(&mut Memory); 5] = [
        |memory| memory.remove_fixture_device(DEVICE),
        |memory| {
            memory.grants.remove(&(QUEUE, DEVICE));
        },
        |memory| memory.messaging = false,
        |memory| memory.enabled = false,
        |memory| memory.generation = 3,
    ];
    for change in changes {
        for operation in [Operation::Fetch, Operation::Subscribe] {
            let mut memory = Memory::fixture().unwrap();
            let entries = submit(&mut memory, &crate::limits::unmetered(), 1, 100_000).unwrap();
            assert_eq!(code(&entries), 0x9201);
            let memory = Arc::new(Mutex::new(memory));
            let mut port = Reference::new(memory.clone(), P);
            let bytes = crate::suite::fetch(operation, QUEUE, 0, 1);
            let request = Request::decode(MESSAGES, &bytes).unwrap();
            let mut grant = None;
            let response = port.respond(&request, &mut grant).unwrap();
            assert_eq!(&response[88..92], &[0x92, 0x00, 0, 3]);
            change(&mut memory.lock().unwrap());
            let refused = if operation == Operation::Fetch {
                Response::decode(&request, response)
                    .unwrap()
                    .check_page_authority(&request, |first| {
                        port.check_page_authority(&request, grant, first)
                    })
                    .unwrap()
            } else {
                match Push::decode(&request, response)
                    .unwrap()
                    .check_authority(&request, |first| {
                        port.check_page_authority(&request, grant, first)
                    })
                    .unwrap()
                {
                    Push::End(response) => response,
                    _ => panic!("a revoked reference subscription must end"),
                }
            };
            assert_eq!(&refused.as_bytes()[88..], &[0x92, 0x04, 0, 0]);
        }
    }
}

#[test]
fn an_exhausted_ordinal_publishes_nothing_and_returns_the_unit() {
    let limits = route_limited(&ManualClock::default());
    // A sequence with room and an ordinal without: the admission fails its checked arithmetic.
    let mut m = Memory::resume_fixture(5, u64::MAX).unwrap();
    let before = state(&mut m);
    assert_eq!(submit(&mut m, &limits, 1, 100_000), Err(Error::Rejected));
    assert_eq!(
        state(&mut m),
        before,
        "high water, custody and replay unchanged"
    );
    assert_eq!(units(&limits), 3, "the route unit was returned");
}

#[test]
fn a_replay_end_beyond_the_clock_range_publishes_nothing_and_returns_the_unit() {
    let limits = route_limited(&ManualClock::default());
    // An otherwise accepted deadline near the top of the range: deadline + 5 minutes does not fit.
    let mut m = Memory::fixture().unwrap();
    m.clock = u64::MAX - 86_700_000;
    let before = state(&mut m);
    assert_eq!(
        submit(&mut m, &limits, 1, u64::MAX - 100),
        Err(Error::Rejected)
    );
    assert_eq!(
        state(&mut m),
        before,
        "high water, custody and replay unchanged"
    );
    assert_eq!(units(&limits), 3, "the route unit was returned");
}

#[test]
fn a_refusal_leaves_expired_replay_records_in_place() {
    let clock = ManualClock::default();
    let limits = route_limited(&clock);
    let mut m = Memory::fixture().unwrap();
    for id in 1..=3 {
        assert_eq!(code(&submit(&mut m, &limits, id, 100_000).unwrap()), 0x9201);
    }
    // Relay time passes every replay end; the rate clock stands still, so the route stays saturated.
    m.clock = 200_000_000;
    let before = m.replay.clone();
    assert_eq!(before.len(), 3);
    assert_eq!(
        code(&submit(&mut m, &limits, 4, 200_001_000).unwrap()),
        0x9203
    );
    assert_eq!(
        m.replay, before,
        "a refusal leaves expired replay records in place"
    );
    // An expired record no longer answers: the same logical id is a fresh send, refused at the limit as well.
    assert_eq!(
        code(&submit(&mut m, &limits, 1, 200_001_000).unwrap()),
        0x9203
    );
    assert_eq!(m.replay, before);
    // The next admission prunes them.
    clock.set(60_000);
    assert_eq!(
        code(&submit(&mut m, &limits, 5, 200_001_000).unwrap()),
        0x9201
    );
    assert_eq!(m.replay.len(), 1);
}
