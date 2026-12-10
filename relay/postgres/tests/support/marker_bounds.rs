use super::*;
use sigrelay_relay_postgres::custody::Config;
use sigrelay_wire::codec::{Kind, MAX_FETCH_BYTES};

const DAY: i64 = 86_400_000;

/// Seed P0's own signed BOOTSTRAP at the next forward position.
/// Only the reverse queue receives new key currency. Both heads move together.
fn seed_other(f: &F, forward: i64, retain_through: Option<u64>) -> Signed {
    let signed = Signed::other_side([u64::try_from(forward).unwrap(), 2], RELEASED_AT);
    let mut sql = f.cluster.sql(&f.db);
    let mut tx = sql.transaction().unwrap();
    tx.query_one("SELECT pg_advisory_xact_lock(684614)", &[])
        .unwrap();
    let n = tx
        .execute(
            "UPDATE relay.directions SET seq=$2 WHERE queue=$1 AND seq=$3",
            &[&&QUEUE[..], &forward, &(forward - 1)],
        )
        .unwrap();
    assert_eq!(n, 1);
    let n = tx
        .execute(
            "UPDATE relay.directions SET seq=2,item=$2,key_id=$3
             WHERE queue=$1 AND seq=1 AND ordinal=0",
            &[&&MIRROR_QUEUE[..], &&signed.digest[..], &&[15u8; 32][..]],
        )
        .unwrap();
    assert_eq!(n, 1);
    insert_pair(&mut tx, &signed, [forward, 2], retain_through);
    tx.commit().unwrap();
    signed
}

fn fetch(port: &mut Port, after: u64) -> Vec<u8> {
    suite::exchange(port, &suite::fetch(Operation::Fetch, QUEUE, after, 64))
}

fn check(raw: &[u8], op: Operation, seqs: &[u64], more: bool) {
    let page = reader::page(raw, op);
    assert_eq!(page.more(), more);
    assert_eq!(usize::from(page.count()), seqs.len());
    let got: Vec<_> = page.positions().map(|pos| pos.unwrap().seq).collect();
    assert_eq!(got.as_slice(), seqs);
}

fn check_marker(raw: &[u8], op: Operation, seq: u64, signed: &Signed) {
    let pos = reader::page(raw, op)
        .positions()
        .map(Result::unwrap)
        .find(|pos| pos.seq == seq)
        .unwrap();
    assert_eq!((pos.kind, pos.ordinal), (Kind::ReleaseMarker, None));
    assert_eq!(pos.object, signed.markers[0].as_slice());
    assert_eq!(pos.companion, Some(signed.item.as_slice()));
}

#[test]
fn tail_expiry_and_append_keep_the_first_marker_push() {
    let (f, signed) = prepared(None);
    seed_other(&f, 2, None);
    let mut writer = f.store();
    let earlier = signed.envelope(1, "expires in the tail", 0x8700);
    let later = signed.envelope(2, "appended in the tail", 0x8700);
    assert_eq!(
        reader::submit_from_peer(&mut writer, &earlier, reader::peer()),
        3
    );
    f.clock(RELEASED_AT + 10);

    let mut p = f.port();
    let writer = std::sync::Mutex::new(writer);
    let taken = Arc::new(AtomicU64::new(0));
    let samples = taken.clone();
    let deadline = RELEASED_AT + DAY as u64;
    p.store.set_test_clock(Arc::new(move || {
        let sample = samples.fetch_add(1, Ordering::SeqCst);
        if sample == 0 {
            return deadline;
        }
        if sample == 1 {
            // The snapshot has been taken. The writer is still in the startup window
            // while the reader crosses sequence 3's custody expiry.
            assert_eq!(
                reader::submit_from_peer(&mut *writer.lock().unwrap(), &later, reader::peer()),
                4
            );
        }
        deadline + 1
    }));

    let request = suite::fetch(Operation::Subscribe, QUEUE, 0, 1);
    let stream = p
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    let push = p.next_page(stream).unwrap().unwrap();
    let raw = push.as_bytes();
    check(raw, Operation::Subscribe, &[1], true);
    check_marker(raw, Operation::Subscribe, 1, &signed);
    assert_eq!(taken.load(Ordering::SeqCst), 2, "one attempt");
}

#[test]
fn expiry_of_the_first_deferred_marker_clears_more() {
    let (f, signed) = prepared(None);
    let other = seed_other(&f, 2, Some(END));
    let mut p = f.port();
    p.store.set_test_clock(Arc::new(|| END));
    let raw = fetch(&mut p, 0);
    check(&raw, Operation::Fetch, &[1, 2], false);
    check_marker(&raw, Operation::Fetch, 2, &other);

    let clock = AtomicU64::new(END);
    p.store
        .set_test_clock(Arc::new(move || clock.fetch_max(END + 1, Ordering::SeqCst)));
    let raw = suite::exchange(&mut p, &suite::fetch(Operation::Fetch, QUEUE, 0, 1));
    check(&raw, Operation::Fetch, &[1], false);
    check_marker(&raw, Operation::Fetch, 1, &signed);
}

#[test]
fn postgres_first_page_merges_both_sources_across_slot_batches() {
    let maintenance = Maintenance::with_config(Config {
        fetch_cap: 1,
        ..Config::default()
    });
    let (f, signed) = prepared_with(maintenance, None);
    let mut sql = f.cluster.sql(&f.db);
    let mut store = f.store();
    let mut admit = |seq: u8, days: i64| {
        let n = sql
            .execute(
                "UPDATE relay.directions SET retention=$2 WHERE queue=$1",
                &[&&QUEUE[..], &(days * DAY)],
            )
            .unwrap();
        assert_eq!(n, 1);
        let envelope = signed.envelope(seq, "slot boundary", 0x8700);
        let admitted = reader::submit_from_peer(&mut store, &envelope, reader::peer());
        assert_eq!(admitted, u64::from(seq));
    };
    admit(2, 3);
    admit(3, 7);
    let other = seed_other(&f, 4, None);
    admit(5, 1);

    let mut p = f.port();
    check(&fetch(&mut p, 1), Operation::Fetch, &[2, 3, 4, 5], false);
    let raw = fetch(&mut p, 2);
    check(&raw, Operation::Fetch, &[3, 4, 5], false);
    check_marker(&raw, Operation::Fetch, 4, &other);
    check(&fetch(&mut p, 4), Operation::Fetch, &[5], false);

    admit(6, 3);
    admit(7, 7);
    // Both remaining slot ranges now straddle 4. The three-day rows have
    // expired, but their ten-minute window still contributes lambda=4.
    f.clock(3 * DAY as u64 + RELEASED_AT + 1);
    let raw = fetch(&mut p, 3);
    check(&raw, Operation::Fetch, &[4, 7], false);
    check_marker(&raw, Operation::Fetch, 4, &other);

    let reverse = store
        .execute(Input::Fetch(Read {
            principal: reader::peer(),
            queue: MIRROR_QUEUE,
            after: 1,
            limit: 64,
        }))
        .unwrap();
    assert_eq!(reverse.len(), 4);
    assert_eq!(reverse[2], other.markers[1]);
    assert_eq!(reverse[3], other.item);
}

#[test]
fn postgres_subscription_resumes_with_the_whole_byte_deferred_pair() {
    let (f, signed) = prepared(None);
    let mut store = f.store();
    let large = "x".repeat(16_384);
    for id in 1..=60u8 {
        let (text, bucket) = if id <= 58 {
            (large.as_str(), 0x8704)
        } else {
            ("x", 0x8700)
        };
        let envelope = signed.envelope(id, text, bucket);
        let seq = reader::submit_from_peer(&mut store, &envelope, reader::peer());
        assert_eq!(seq, u64::from(id) + 1);
    }
    let other = seed_other(&f, 62, None);
    let mut p = f.port();
    let request = suite::fetch(Operation::Subscribe, QUEUE, 1, 64);
    let stream = p
        .subscribe(Request::decode(MESSAGES, &request).unwrap())
        .unwrap();
    let first = p.next_page(stream).unwrap().unwrap();
    let raw = first.as_bytes();
    let expected: Vec<_> = (2..=61).collect();
    check(raw, Operation::Subscribe, &expected, true);
    // The absent-ordinal metadata and A.4 fit. The complete A.2 crosses the limit.
    let partial = raw.len() + (4 + 42) + (4 + other.markers[0].len());
    assert!(partial <= MAX_FETCH_BYTES);
    assert!(partial + 4 + other.item.len() > MAX_FETCH_BYTES);
    let second = p.next_page(stream).unwrap().unwrap();
    check(second.as_bytes(), Operation::Subscribe, &[62], false);
    check_marker(second.as_bytes(), Operation::Subscribe, 62, &other);
    assert!(p.next_page(stream).unwrap().is_none());
}

fn read_while_marker_locked(
    f: &F,
    op: Operation,
    initial: &[u64],
    change: impl FnOnce(),
) -> Vec<u8> {
    let mut p = f.port();
    check(&fetch(&mut p, 0), Operation::Fetch, initial, false);
    let mut observer = f.cluster.sql(&f.db);
    let mut holder = f.cluster.sql(&f.db);
    let mut lock = holder.transaction().unwrap();
    lock.batch_execute("LOCK TABLE relay.bootstrap_releases IN ACCESS EXCLUSIVE MODE")
        .unwrap();

    // The table lock gates only the I7 statement. The port has already bound
    // its wake source, and the in-flight selection has read authority and T.
    let in_flight = std::thread::spawn(move || {
        if op == Operation::Fetch {
            return fetch(&mut p, 0);
        }
        let request = suite::fetch(op, QUEUE, 0, 64);
        let stream = p
            .subscribe(Request::decode(MESSAGES, &request).unwrap())
            .unwrap();
        let response = p.next_page(stream).unwrap().unwrap();
        assert_eq!(&response.as_bytes()[88..92], &[0x92, 0x04, 0, 0]);
        assert!(matches!(p.next_page(stream), Err(Error::StreamEnded)));
        response.as_bytes().to_vec()
    });
    super::super::write_outcomes::lock_waiter(&mut observer);
    change();
    lock.commit().unwrap();
    in_flight.join().unwrap()
}

#[test]
fn marker_expiry_alone_keeps_the_selection_snapshot() {
    let (f, signed) = prepared(Some(END));
    let raw = read_while_marker_locked(&f, Operation::Fetch, &[1], || f.clock(END + 1));
    check(&raw, Operation::Fetch, &[1], false);
    check_marker(&raw, Operation::Fetch, 1, &signed);
    check(&fetch(&mut f.port(), 0), Operation::Fetch, &[], false);
}

#[test]
fn custody_batches_exclude_appends_above_the_selection_head() {
    let (f, signed) = prepared(None);
    let mut store = f.store();
    let earlier = signed.envelope(1, "before selection", 0x8700);
    let later = signed.envelope(2, "during selection", 0x8700);
    assert_eq!(
        reader::submit_from_peer(&mut store, &earlier, reader::peer()),
        2
    );
    let raw = read_while_marker_locked(&f, Operation::Fetch, &[1, 2], || {
        assert_eq!(
            reader::submit_from_peer(&mut store, &later, reader::peer()),
            3
        );
    });
    check(&raw, Operation::Fetch, &[1, 2], false);
    check(&fetch(&mut f.port(), 2), Operation::Fetch, &[3], false);
}

#[test]
fn postgres_head_and_retention_share_the_admission_cut() {
    // At the first sample, move head and expiry before the snapshot but
    // return the old time. At the second, move both after the snapshot.
    for append_at in [0, 1] {
        let (f, signed) = prepared(None);
        let mut store = f.store();
        let earlier = signed.envelope(1, "expires first", 0x8700);
        let later = signed.envelope(2, "still retained", 0x8700);
        assert_eq!(
            reader::submit_from_peer(&mut store, &earlier, reader::peer()),
            2
        );
        let mut p = f.port();
        check(&fetch(&mut p, 1), Operation::Fetch, &[2], false);

        let before_expiry = RELEASED_AT + 1;
        let after_expiry = before_expiry + DAY as u64;
        f.clock(before_expiry);
        let clock = f.clock.clone();
        let pending = std::sync::Mutex::new(Some((store, later)));
        let samples = AtomicU64::new(0);
        let cluster = f.cluster.clone();
        let db = f.db.clone();
        p.store.set_test_clock(Arc::new(move || {
            let sample = samples.fetch_add(1, Ordering::SeqCst);
            if sample == append_at {
                // Fail promptly if FETCH owns the key, without queuing a
                // synchronous SUBMIT behind a lock held by this reader.
                let mut sql = cluster.sql(&db);
                let mut tx = sql.transaction().unwrap();
                let can_append: bool = tx
                    .query_one("SELECT pg_try_advisory_xact_lock(684614)", &[])
                    .unwrap()
                    .get(0);
                tx.commit().unwrap();
                assert!(can_append, "FETCH held the admission key");
                let (mut store, later) = pending.lock().unwrap().take().unwrap();
                assert_eq!(
                    reader::submit_from_peer(&mut store, &later, reader::peer()),
                    3
                );
                clock.store(after_expiry, Ordering::SeqCst);
            }
            if sample == 0 {
                before_expiry
            } else {
                clock.load(Ordering::SeqCst)
            }
        }));

        check(&fetch(&mut p, 1), Operation::Fetch, &[3], false);
        check(&fetch(&mut f.port(), 1), Operation::Fetch, &[3], false);
    }
}

#[test]
fn marker_expiry_inside_the_clock_bracket_reselects_the_page() {
    let (f, _) = prepared(Some(END));
    let mut p = f.port();
    f.clock(END);
    check(&fetch(&mut p, 0), Operation::Fetch, &[1], false);
    let clock = AtomicU64::new(END);
    p.store
        .set_test_clock(Arc::new(move || clock.fetch_max(END + 1, Ordering::SeqCst)));
    check(&fetch(&mut p, 0), Operation::Fetch, &[], false);
}

#[test]
fn a_marker_published_inside_the_bracket_needs_no_retry() {
    let (f, signed) = prepared(None);
    let mut p = f.port();
    let taken = Arc::new(AtomicU64::new(0));
    let samples = taken.clone();
    // The marker is visible to the snapshot, with a publication stamp between the samples.
    p.store.set_test_clock(Arc::new(move || {
        if samples.fetch_add(1, Ordering::SeqCst) == 0 {
            RELEASED_AT - 1
        } else {
            RELEASED_AT
        }
    }));
    let raw = fetch(&mut p, 0);
    check(&raw, Operation::Fetch, &[1], false);
    check_marker(&raw, Operation::Fetch, 1, &signed);
    assert_eq!(taken.load(Ordering::SeqCst), 2);
}

fn revoked_page_is_discarded(change: impl Fn(&F)) {
    for op in [Operation::Fetch, Operation::Subscribe] {
        let (f, _) = prepared(Some(END));
        let raw = read_while_marker_locked(&f, op, &[1], || change(&f));
        assert_eq!(&raw[88..92], &[0x92, 0x04, 0, 0]);
        assert!(suite::entries(&raw).is_empty());
    }
}

#[test]
fn removal_discards_prepared_marker_pages() {
    revoked_page_is_discarded(|f| {
        f.clock(END + 1);
        f.control().device_removed(P_DEVICE).unwrap();
    });
}

#[test]
fn disable_discards_prepared_marker_pages() {
    revoked_page_is_discarded(|f| {
        let count = f
            .cluster
            .sql(&f.db)
            .execute(
                "UPDATE relay.devices SET enabled=false WHERE device=$1",
                &[&&P_DEVICE[..]],
            )
            .unwrap();
        assert_eq!(count, 1);
    });
}

#[test]
fn supersession_discards_prepared_marker_pages() {
    revoked_page_is_discarded(|f| f.control().generation_changed(P_DEVICE, 3).unwrap());
}
