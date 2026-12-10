//! Eviction under the durable floor and the rollover's `y_written` count (§1.4, freeze §3).
use super::*;

/// Appends replay-only frames straight to `e` (no `y` entries) until the tail rolls over,
/// then stops before writing into the new segment; returns the head and the frames written.
/// The seal of the filled segment is written by the next staged frame.
fn fill_tail(
    log: &ReceiveLog<'_>,
    dir: &mut Dir,
    head: &log::Head,
    deadline: u64,
    from: u64,
) -> (log::Head, u64) {
    let mut head = head.clone();
    let mut n = 0;
    // A replay-only frame admits 118 bytes; stop while the next one still fits with the seal.
    while head.n == 0
        || head.tail_length + 118 + 118 + log::SEAL_FRAME <= LogKind::Receive.segment_limit()
    {
        let frame = Frame {
            logical: None,
            replay: pair_record(from + n, deadline),
        }
        .encode();
        let mut touched = Touched::default();
        let receive = log::ReceiveFrame {
            plaintext: &frame,
            deadline,
        };
        let no_seal = |_: &FaultFs, _: u64, _: u32| Err(log::Error::Invalid);
        head = log
            .e
            .append_receive(
                &mut dir.fs,
                &mut dir.rng,
                &head,
                receive,
                no_seal,
                &mut touched,
            )
            .unwrap();
        touched.sync(&mut dir.fs).unwrap();
        n += 1;
    }
    (head, n)
}

/// Segments 0 and 1 sealed with horizon(old) and holding one Processed record each, and the
/// tail segment 2 holding one Processed record at `new`.
fn three_segments(view: &View, dir: &mut Dir, old: u64, new: u64) -> ReceiveHeads {
    let log = view.at(0);
    let mut heads = ReceiveHeads::default();
    for (n, segment) in [(1, 0), (2, 1)] {
        heads = dir.processed(&log, &heads, &records(n, n, old));
        assert_eq!(heads.e.tail_segment, segment);
        let (e, _) = fill_tail(&log, dir, &heads.e, old, 100_000 * n);
        heads.e = e;
    }
    heads = dir.processed(&log, &heads, &records(3, 3, new));
    assert_eq!((heads.e.tail_segment, heads.e.first_live_segment), (2, 0));
    heads
}

fn seal_of(log: &ReceiveLog<'_>, dir: &Dir, heads: &ReceiveHeads, segment: u32) -> log::Seal {
    for index in heads.e.first_live_index..heads.e.n {
        let record = log.e.read(&dir.fs, &heads.e, index).unwrap().unwrap();
        if record.segment == segment {
            if let Ok(seal) = log::Seal::decode(&record.plaintext) {
                return seal;
            }
        }
    }
    panic!("no seal for segment {segment}");
}

/// Freeze §7: evict multiple eligible seals, then stage on the returned heads; the dead
/// entries are never read and the next leaf rewrite drops them.
#[test]
fn evicts_every_eligible_seal_then_stages_on_the_returned_heads() {
    let (view, mut dir) = (View::new(), Dir::new());
    let heads = three_segments(&view, &mut dir, 2 * DAY, 40 * DAY);
    let durable = view.at(past(2 * DAY));
    let seals = [0, 1].map(|s| seal_of(&durable, &dir, &heads, s));
    // Each sealed segment: one Processed frame (3) and its replay-only fillers (1 each).
    for seal in &seals {
        assert_eq!(seal.y_written, seal.records + 2);
        assert_eq!(seal.max_deadline, 2 * DAY);
    }
    let reads = dir.reads_of(E_FILE);
    let evicted = durable.evict(&dir.fs, &heads).unwrap();
    assert!(dir.reads_of(E_FILE) > reads, "seals are read verified");
    assert_eq!(evicted.e.first_live_segment, 2);
    assert_eq!(
        evicted.e.first_live_index,
        seals[1].first_index + u64::from(seals[1].records) + 1
    );
    let added = u64::from(seals[0].y_written + seals[1].y_written);
    assert_eq!(evicted.y.dangling_bound, heads.y.dangling_bound + added);
    assert_eq!(
        (evicted.y.entries, evicted.e.n),
        (heads.y.entries, heads.e.n)
    );
    // Evicted records are misses without reading their frames, and a replay of an evicted
    // envelope is Expired before any lookup.
    let r = durable.records(&dir.fs, &evicted, &EMPTY);
    let before = dir.reads_of(E_FILE);
    assert!(r.logical(&id(1)).unwrap().is_none());
    assert!(r.logical(&id(2)).unwrap().is_none());
    assert_eq!(dir.reads_of(E_FILE), before);
    assert!(r.logical(&id(3)).unwrap().is_some());
    let (h, c, a) = envelope(&records(1, 1, 2 * DAY), 9);
    let plan = receive(&core(past(2 * DAY), 8), &r, &h, &c, a, past(2 * DAY), equal).unwrap();
    assert_eq!(plan.outcome, Outcome::Expired);
    drop(r);
    // Staging on the evicted heads rewrites the root leaf and drops the six dead entries.
    let next = dir.processed(&durable, &evicted, &records(4, 4, 40 * DAY));
    assert_eq!(next.y.entries, 6);
    assert_eq!(next.y.dangling_bound, evicted.y.dangling_bound - 6);
    let r = durable.records(&dir.fs, &next, &EMPTY);
    assert!(r.logical(&id(4)).unwrap().is_some() && r.logical(&id(3)).unwrap().is_some());
    // Zero steps return the heads unchanged.
    assert_eq!(durable.evict(&dir.fs, &next).unwrap(), next);
}

/// Eviction is strict: a seal whose horizon equals the floor stays; one below it goes.
#[test]
fn a_seal_at_the_floor_is_kept() {
    let (view, mut dir) = (View::new(), Dir::new());
    let heads = three_segments(&view, &mut dir, 2 * DAY, 40 * DAY);
    let at_horizon = view.at(2 * DAY + HORIZON);
    assert_eq!(at_horizon.evict(&dir.fs, &heads).unwrap(), heads);
    // At equality the records are still live.
    let r = at_horizon.records(&dir.fs, &heads, &EMPTY);
    assert!(r.logical(&id(1)).unwrap().is_some());
    let below = view.at(past(2 * DAY)).evict(&dir.fs, &heads).unwrap();
    assert_eq!(below.e.first_live_segment, 2);
}

/// Plan L3 (L3-ASTRA-03): a commit that proposes a floor above a seal's horizon while the
/// durable floor is below it evicts nothing. A receive plan made through the durable
/// capability at a later clock proposes the higher floor; eviction and staging through that
/// same capability keep both seals. A capability bound to the proposed floor, as after that
/// commit is durable, is the control that evicts them.
#[test]
fn a_proposed_floor_does_not_evict() {
    let (view, mut dir) = (View::new(), Dir::new());
    let heads = three_segments(&view, &mut dir, 2 * DAY, 40 * DAY);
    let durable_floor = DAY;
    let durable = view.at(durable_floor);
    let seal_horizon = seal_of(&durable, &dir, &heads, 1).max_deadline + HORIZON;
    let fresh = records(5, 5, 40 * DAY);
    let (h, c, a) = envelope(&fresh, 1);
    let r = durable.records(&dir.fs, &heads, &EMPTY);
    let plan = receive(&core(durable_floor, 0), &r, &h, &c, a, past(2 * DAY), equal).unwrap();
    drop(r);
    assert_eq!(plan.outcome, Outcome::Processed);
    assert!(durable_floor < seal_horizon && plan.next.floor > seal_horizon);
    let evicted = durable.evict(&dir.fs, &heads).unwrap();
    assert_eq!(evicted, heads);
    let (logical, replay) = (plan.add_logical.as_ref(), plan.add_replay.as_ref());
    let next = dir
        .stage(&durable, &evicted, &EMPTY, logical, replay)
        .unwrap();
    assert_eq!((next.e.first_live_segment, next.e.first_live_index), (0, 0));
    assert!(durable
        .records(&dir.fs, &next, &EMPTY)
        .logical(&id(1))
        .unwrap()
        .is_some());
    let proposed = view.at(plan.next.floor);
    let control = proposed.evict(&dir.fs, &next).unwrap();
    assert_eq!(control.e.first_live_segment, 2);
}

/// AF3-OPUS-03: `y_written` is added saturating; a saturated bound keeps compaction due and is
/// never a refusal.
#[test]
fn a_saturated_dangling_bound_keeps_compaction_due() {
    let (view, mut dir) = (View::new(), Dir::new());
    let mut heads = three_segments(&view, &mut dir, 2 * DAY, 40 * DAY);
    heads.y.dangling_bound = u64::MAX - 1;
    let durable = view.at(past(2 * DAY));
    let evicted = durable.evict(&dir.fs, &heads).unwrap();
    assert_eq!(evicted.y.dangling_bound, u64::MAX);
    assert!(evicted.y.needs_compaction());
    let next = dir.processed(&durable, &evicted, &records(6, 6, 40 * DAY));
    assert_eq!(next.y.dangling_bound, u64::MAX - 6);
    assert!(next.y.needs_compaction());
}

/// §1.4 worst case: a segment of 8,884 replay-only records (118 admitted bytes). The 8,885th
/// would still fit without the 73-byte seal reservation, so it rolls over, and the seal count
/// makes 8,884 verified reads. A larger count is refused before any read.
#[test]
fn the_worst_case_rollover_reads_8884_records() {
    let (view, mut dir) = (View::new(), Dir::new());
    let log = view.at(0);
    let mut heads = dir.replay(&log, &ReceiveHeads::default(), &pair_record(0, 3 * DAY));
    let (head, n) = fill_tail(&log, &mut dir, &heads.e, 3 * DAY, 1);
    // The first and last fitting records both have real index entries.
    assert_eq!(n, 8_882);
    heads.e = head;
    let heads = dir.replay(&log, &heads, &pair_record(9_001, 3 * DAY));
    assert_eq!((heads.e.n, heads.e.tail_segment), (8_884, 0));
    assert_eq!(heads.e.tail_length, 120 + 8_884 * 118);
    assert!(120 + 8_885 * 118 <= LogKind::Receive.segment_limit());
    let reads = dir.reads_of(E_FILE);
    let heads = dir.replay(&log, &heads, &pair_record(9_002, 3 * DAY));
    assert_eq!((heads.e.n, heads.e.tail_segment), (8_886, 1));
    // Every sealed record's frame read once, plus the rollover's own boundary checks.
    let frame_reads = dir.reads_of(E_FILE) - reads;
    assert!((8_884..8_884 + 8).contains(&frame_reads), "{frame_reads}");
    let seal = seal_of(&log, &dir, &heads, 0);
    assert_eq!((seal.records, seal.y_written), (8_884, 8_884));
    assert_eq!(MAX_SEALED_RECORDS, 8_884);
    let calls = dir.fs.calls();
    let over = log.seal_scan(&dir.fs, &heads.e, 0, MAX_SEALED_RECORDS + 1);
    assert_eq!(over, Err(log::Error::Corrupt));
    assert_eq!(dir.fs.calls(), calls);
}
