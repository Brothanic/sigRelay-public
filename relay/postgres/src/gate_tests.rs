//! Gate semantics against P0's `relay.py` `Gate` (reference), plus stress.
#![allow(clippy::arithmetic_side_effects, reason = "bounded test counters")]
use super::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;

const MS: Duration = Duration::from_millis(1);
fn times(wait_ms: u64) -> Times {
    Times {
        wait: MS * u32::try_from(wait_ms).unwrap(),
        drain: MS * 200,
        escalate: MS * 50,
    }
}
/// The drain's step with a successful `pg_terminate_backend` for `backend`.
fn terminated(g: &Gate, backend: Backend) {
    if let Some(t) = g.begin_termination(backend) {
        g.finish_termination(t, true);
    }
}
fn open(wait_ms: u64) -> Arc<Gate> {
    let g = Gate::new(times(wait_ms));
    g.open(7);
    g
}

#[test]
fn closed_at_creation_and_refuses_at_once() {
    let g = Gate::new(times(5_000));
    let t = Instant::now();
    assert!(matches!(g.read(), Err(Error::Disconnected)));
    assert!(
        t.elapsed() < Duration::from_secs(1),
        "closed must not wait B_wait"
    );
    g.open(7);
    assert!(g.read().is_ok());
    assert!(g.same_server(7) && !g.same_server(8));
    g.close();
    assert!(g.read().is_err() && !g.same_server(7));
    assert_eq!(g.stats().refusals, 2);
}

#[test]
fn writer_preference_blocks_new_readers_and_refuses_after_b_wait() {
    let g = open(100);
    let first = g.read().unwrap();
    let mut hold = g.request().unwrap();
    assert!(g.request().is_err(), "one maintenance hold at a time");
    // A requested hold already stops new entrants; they give up after B_wait.
    let t = Instant::now();
    assert!(matches!(g.read(), Err(Error::Disconnected)));
    assert!(t.elapsed() >= MS * 100);
    assert!(!hold.drain(MS * 20), "in-flight reader not drained");
    drop(first);
    assert!(hold.drain(MS * 20) && hold.held());
    assert!(g.read().is_err());
    hold.finish(None);
    assert!(g.read().is_ok());
}

#[test]
fn waiting_reader_enters_after_the_block_and_withdrawn_request_releases() {
    let g = open(2_000);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS * 10));
    let (tx, rx) = mpsc::channel();
    let g2 = g.clone();
    let child = thread::spawn(move || {
        let r = g2.read().map(|_| ());
        tx.send(r).unwrap();
    });
    assert!(
        rx.recv_timeout(MS * 100).is_err(),
        "reader must wait for the block"
    );
    hold.finish(None);
    assert!(rx.recv_timeout(Duration::from_secs(2)).unwrap().is_ok());
    child.join().unwrap();
    // A request dropped before it was granted lets readers in again.
    let reader = g.read().unwrap();
    let mut pending = g.request().unwrap();
    assert!(!pending.drain(MS * 5));
    drop(pending);
    drop(reader);
    assert!(g.read().is_ok());
}

#[test]
fn close_wakes_waiters_and_refuses_permits() {
    let g = open(5_000);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    let g2 = g.clone();
    let child = thread::spawn(move || {
        let t = Instant::now();
        (g2.read().is_err(), t.elapsed())
    });
    thread::sleep(MS * 50);
    g.close();
    let (refused, waited) = child.join().unwrap();
    assert!(refused && waited < Duration::from_secs(2));
    drop(hold);
    g.open(8);
    let mut r = g.read().unwrap();
    g.close();
    assert!(r.take(1).is_err(), "no permit while closed");
}

#[test]
fn permits_are_unlimited_until_budgets_are_set() {
    let g = open(100);
    let mut r = g.read().unwrap();
    for _ in 0..10_000 {
        r.take(2).unwrap();
    }
    assert_eq!(g.stats().used, 20_000);
    assert_eq!(g.stats().budget, None);
    r.take(0).unwrap();
}

#[test]
fn exhausted_gap_waits_for_the_next_block_without_blocking_it() {
    let g = open(2_000);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    // C5B-SOL-01: serving's share of a gap is the budget minus the maintenance reserve.
    hold.finish(Some(3 + MAINTENANCE_RESERVE));
    let mut r = g.read().unwrap();
    r.take(2).unwrap();
    let g2 = g.clone();
    let child = thread::spawn(move || {
        let mut r = g2.read().unwrap();
        // Needs 2, only 1 left: releases its share and waits for the next gap.
        r.take(2).map(|_| g2.stats().used)
    });
    drop(r);
    thread::sleep(MS * 50);
    assert_eq!(g.stats().readers, 0, "permit waiter released its share");
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS * 100), "the waiter must not block the block");
    hold.finish(Some(10 + MAINTENANCE_RESERVE));
    assert_eq!(child.join().unwrap().unwrap(), 2);
    assert_eq!(g.stats().epoch, 2);
}

#[test]
fn catalog_barrier_refuses_a_permit_waiter_even_when_the_next_gap_has_budget() {
    let g = open(5_000);
    g.set_budget(MAINTENANCE_RESERVE);
    let (ready, admitted) = mpsc::channel();
    let g2 = g.clone();
    let waiter = thread::spawn(move || {
        let mut guard = g2.read().unwrap();
        ready.send(()).unwrap();
        guard.take(1)
    });
    admitted.recv_timeout(Duration::from_secs(1)).unwrap();
    let mut hold = g.request().unwrap();
    assert!(hold.drain(Duration::from_secs(1)));
    g.set_catalog_dirty(true);
    hold.finish(Some(MAINTENANCE_RESERVE + 1));

    assert!(matches!(waiter.join().unwrap(), Err(Error::Disconnected)));
    assert_eq!(g.stats().used, 0);
    assert!(g.same_server(7));
    assert!(!g.is_open());
    assert!(!g.stats().open);

    let mut hold = g.request().unwrap();
    assert!(hold.drain(Duration::from_secs(1)));
    g.set_catalog_dirty(false);
    hold.finish(None);
    g.read().unwrap().take(1).unwrap();

    let mut hold = g.request().unwrap();
    assert!(hold.drain(Duration::from_secs(1)));
    g.set_catalog_dirty(true);
    g.close();
    g.set_catalog_dirty(false);
    drop(hold);
    assert!(
        g.read().is_err(),
        "catalog cleanup cannot undo crash closure"
    );
}

#[test]
fn exhausted_gap_refuses_at_b_wait_and_cap_tightens() {
    let g = open(100);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(1_000));
    let mut r = g.read().unwrap();
    r.take(900 - MAINTENANCE_RESERVE).unwrap();
    // Pre-burn cap: at most R - 128 more from now; never loosens a smaller budget.
    g.cap_gap(50 + MAINTENANCE_RESERVE);
    assert_eq!(g.stats().budget, Some(950));
    g.cap_gap(500);
    assert_eq!(g.stats().budget, Some(950));
    r.take(50).unwrap();
    let t = Instant::now();
    assert!(matches!(r.take(1), Err(Error::Disconnected)));
    assert!(t.elapsed() >= MS * 90);
    assert_eq!(g.stats().permit_refusals, 1);
    drop(r);
    assert_eq!(g.stats().readers, 0, "refused guard holds no share");
}

#[test]
fn burst_of_9000_writes_between_blocks_stays_within_each_gap() {
    // Gap budget Delta - c - 16 for c = 4 (design 3.4): 8,172 permits.
    let budget = 8_192 - 4 - 16;
    let share = budget - MAINTENANCE_RESERVE;
    let g = open(3_000);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(budget));
    let granted = Arc::new(AtomicU64::new(0));
    let workers: Vec<_> = (0..6)
        .map(|_| {
            let (g, granted) = (g.clone(), granted.clone());
            thread::spawn(move || {
                let mut refused = 0;
                for _ in 0..1_500 {
                    match g.read().and_then(|mut r| r.take(1)) {
                        Ok(()) => {
                            granted.fetch_add(1, Ordering::SeqCst);
                        }
                        Err(_) => refused += 1,
                    }
                }
                refused
            })
        })
        .collect();
    let mut gaps = 0;
    while granted.load(Ordering::SeqCst) < 9_000 && gaps < 10 {
        thread::sleep(MS * 20);
        let s = g.stats();
        assert!(s.used <= s.budget.unwrap(), "gap budget exceeded");
        if s.used == share {
            let mut hold = g.request().unwrap();
            assert!(hold.drain(Duration::from_secs(1)));
            hold.finish(Some(budget));
            gaps += 1;
        }
    }
    let refused: u64 = workers.into_iter().map(|w| w.join().unwrap()).sum();
    assert_eq!(refused, 0);
    assert_eq!(granted.load(Ordering::SeqCst), 9_000);
    assert_eq!(gaps, 1, "9,000 writes need exactly one more gap");
}

#[test]
fn maintenance_keeps_its_reserve_when_serving_exhausts_its_share() {
    // C5B-SOL-01: serving can take only `budget − MAINTENANCE_RESERVE`; maintenance's charge still has the reserve,
    // and the total never exceeds the budget. The pre-burn cap keeps the reserve too.
    let g = open(100);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(10 + MAINTENANCE_RESERVE));
    let mut r = g.read().unwrap();
    r.take(10).unwrap();
    assert!(
        matches!(r.take(1), Err(Error::Disconnected)),
        "serving's share is spent"
    );
    drop(r);
    g.cap_gap(8_064);
    assert_eq!(g.stats().budget, Some(10 + MAINTENANCE_RESERVE));
    for _ in 0..MAINTENANCE_RESERVE {
        assert!(g.charge(1), "maintenance takes the reserve");
    }
    assert!(!g.charge(1), "never past the budget");
    assert_eq!(g.stats().used, 10 + MAINTENANCE_RESERVE);
    // A gap smaller than the reserve gives serving nothing and maintenance the whole gap.
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(3));
    let mut r = g.read().unwrap();
    assert!(r.take(1).is_err());
    drop(r);
    assert!(g.charge(3) && !g.charge(1));
}

#[test]
fn the_reserve_covers_every_sweep_of_the_longest_tail_at_the_minimum_tick() {
    // B2-D2 (B2-opus-04): the supported minimum tick interval is 30 s. The longest gap between two positioned blocks
    // is a tail of one round period (the next attempt is due then; a failed one is retried at the next tick), and
    // every tick in it charges one sweep: at most ROUND_MS / 30 s, plus one for a tick at each end, 61 of 64.
    const MIN_TICK_MS: i64 = 30_000;
    let sweeps = u64::try_from(crate::round::clock::ROUND_MS / MIN_TICK_MS + 1).unwrap();
    assert_eq!(sweeps, 61);
    assert!(sweeps <= MAINTENANCE_RESERVE, "the reserve covers the tail");
    // With serving's share spent, every one of those sweeps still gets its permit.
    let g = open(100);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(10 + MAINTENANCE_RESERVE));
    let mut r = g.read().unwrap();
    r.take(10).unwrap();
    assert!(r.take(1).is_err(), "serving's share is spent");
    drop(r);
    for i in 0..sweeps {
        assert!(g.charge(1), "sweep {i} of the tail");
    }
}

#[test]
fn a_zero_permit_read_passes_a_charged_reserve_and_keeps_its_other_checks() {
    // META042 audit V3-3: FETCH and HighWater take no XID (design 3.4), so `take(0)` is not refused by the permit
    // ceiling, also once a sweep's charge went into the reserve (`used > budget − M`); writes are still refused.
    let g = open(100);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(10 + MAINTENANCE_RESERVE));
    let mut r = g.read().unwrap();
    r.take(10).unwrap();
    drop(r);
    assert!(g.charge(1), "the sweep's charge uses the reserve");
    let used = g.stats().used;
    assert_eq!(used, 11);
    let refusals = g.stats().permit_refusals;
    let mut r = g.read().unwrap();
    let t = Instant::now();
    r.take(0).unwrap();
    assert!(t.elapsed() < MS * 50, "a zero-permit read does not wait");
    r.take(0).unwrap();
    assert_eq!(g.stats().used, used, "no permit counted");
    assert_eq!(g.stats().permit_refusals, refusals);
    assert!(
        matches!(r.take(1), Err(Error::Disconnected)),
        "a write is still refused"
    );
    assert!(
        r.take(0).is_err(),
        "a guard that released its share is refused"
    );
    drop(r);
    // The admission checks stay: a catalog barrier or a closed gate refuses a held guard's zero-permit read.
    let mut r = g.read().unwrap();
    g.set_catalog_dirty(true);
    assert!(r.take(0).is_err(), "catalog barrier");
    g.set_catalog_dirty(false);
    r.take(0).unwrap();
    g.close();
    assert!(r.take(0).is_err(), "closed gate");
    drop(r);
    assert_eq!(g.stats().readers, 0);
}

#[test]
fn a_permit_waiter_takes_a_same_epoch_widening_after_the_hold_ends() {
    // META042 audit A2-astra-06: `set_budget` widens the gap without a new epoch (end_plan's tail). A waiter on the
    // exhausted gap retries on that widening, but only once no hold is held or requested (writer preference).
    let g = open(3_000);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(1 + MAINTENANCE_RESERVE));
    let epoch = g.stats().epoch;
    g.read().unwrap().take(1).unwrap();
    let g2 = g.clone();
    let (started, ready) = mpsc::channel();
    let (sent, outcome) = mpsc::channel();
    let child = thread::spawn(move || {
        let mut r = g2.read().unwrap();
        started.send(()).unwrap();
        let t = Instant::now();
        let result = r.take(1);
        sent.send((result, t.elapsed())).unwrap();
        drop(r);
    });
    ready.recv().unwrap();
    let t = Instant::now();
    while g.stats().readers > 0 {
        assert!(
            t.elapsed() < Duration::from_secs(1),
            "the waiter released its share"
        );
        thread::sleep(MS);
    }
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS * 100), "the waiter does not block the hold");
    g.set_budget(2 + MAINTENANCE_RESERVE);
    assert!(
        outcome.recv_timeout(MS * 200).is_err(),
        "no permit while the hold is held"
    );
    // An unpositioned hold keeps its gap: no new epoch.
    drop(hold);
    let (result, waited) = outcome.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(result.is_ok(), "the waiter took the widened gap's permit");
    assert!(waited < Duration::from_secs(2), "well before B_wait");
    child.join().unwrap();
    let s = g.stats();
    assert_eq!((s.epoch, s.used, s.permit_refusals), (epoch, 2, 0));
}

#[test]
fn a_rebased_gap_starts_after_every_admitted_write() {
    // META042 GR-ASTRA-01: a tiny fresh tail, two writes that hold permits of the old gap but have not assigned their
    // XIDs yet, and a third write asking for its permit while N is sampled. A model N: a write assigns its XID just
    // before its guard drops. The new budget is the room from the sampled N up to `END`. Every XID assigned after the
    // sample must fit that budget, and the writes may hold none of the new gap's reserve. (Before the fix the rebase
    // sampled at once: the two admitted writes and the third, granted under the old budget, assigned 3 XIDs after the
    // sample against a budget of 1.)
    const END: u64 = 101;
    let g = open(300);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    let old = 1_000 + MAINTENANCE_RESERVE;
    hold.finish(Some(old));
    let n = Arc::new(AtomicU64::new(100));
    let (taken, admitted) = mpsc::channel();
    let writers: Vec<_> = (0..2)
        .map(|_| {
            let (g, n, taken) = (g.clone(), n.clone(), taken.clone());
            thread::spawn(move || {
                let mut r = g.read().unwrap();
                r.take(1).unwrap();
                taken.send(()).unwrap();
                // The write runs until the gap changes: the fix closes grants first, the old code published its sample.
                let t = Instant::now();
                while g.stats().budget == Some(old) {
                    assert!(t.elapsed() < Duration::from_secs(5), "the gap changed");
                    thread::sleep(MS);
                }
                n.fetch_add(1, Ordering::SeqCst);
                drop(r);
            })
        })
        .collect();
    for _ in 0..2 {
        admitted.recv_timeout(Duration::from_secs(5)).unwrap();
    }
    let (sampled, late) = (AtomicU64::new(0), AtomicU64::new(0));
    g.rebase(|| {
        let at = n.load(Ordering::SeqCst);
        sampled.store(at, Ordering::SeqCst);
        // A third write asks for its permit while N is sampled; a granted one assigns its XID after the sample.
        if g.read().and_then(|mut r| r.take(1)).is_ok() {
            late.fetch_add(1, Ordering::SeqCst);
        }
        Some(END.saturating_sub(at))
    });
    for w in writers {
        w.join().unwrap();
    }
    let after =
        n.load(Ordering::SeqCst) + late.load(Ordering::SeqCst) - sampled.load(Ordering::SeqCst);
    let s = g.stats();
    let budget = s.budget.unwrap();
    assert!(
        after <= budget,
        "{after} XIDs after the sample, new budget {budget}"
    );
    assert!(
        s.used <= budget.saturating_sub(MAINTENANCE_RESERVE),
        "writes hold {} permits of a {budget}-permit gap's reserve",
        s.used
    );
}

#[test]
fn rebase_closes_grants_drains_admitted_writes_and_starts_an_empty_count() {
    // META042 FIXC-ASTRA-03, GR-ASTRA-01: the rebase closes positive grants, waits for the permits outstanding then to
    // drain, and only then samples N; the new gap's count starts empty. Completed permits and earlier charges (their
    // XIDs are below that N) are not counted again, and nothing is granted or charged while N is sampled.
    let g = open(100);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    let old = 100 + MAINTENANCE_RESERVE;
    hold.finish(Some(old));
    let mut done = g.read().unwrap();
    done.take(5).unwrap();
    drop(done);
    assert!(g.charge(2));
    let mut inflight = g.read().unwrap();
    inflight.take(3).unwrap();
    let s = g.stats();
    assert_eq!((s.used, s.outstanding), (10, 3));
    let g2 = g.clone();
    let writer = thread::spawn(move || {
        // The admitted write ends only after grants are closed.
        let t = Instant::now();
        while g2.stats().budget == Some(old) {
            assert!(t.elapsed() < Duration::from_secs(5), "grants closed");
            thread::sleep(MS);
        }
        drop(inflight);
    });
    let published = g.rebase(|| {
        assert_eq!(
            g.stats().outstanding,
            0,
            "N is sampled only after the admitted write ended"
        );
        let mut during = g.read().unwrap();
        assert!(during.take(1).is_err(), "no permit while N is sampled");
        drop(during);
        assert!(!g.charge(1), "no charge while N is sampled");
        Some(50 + MAINTENANCE_RESERVE)
    });
    writer.join().unwrap();
    assert!(published);
    let s = g.stats();
    assert_eq!(
        (s.budget, s.used, s.outstanding),
        (Some(50 + MAINTENANCE_RESERVE), 0, 0)
    );
    // Serving's share and the reserve both hold in the new gap.
    let mut r = g.read().unwrap();
    r.take(50).unwrap();
    assert!(r.take(1).is_err(), "serving's share ends at budget − M");
    drop(r);
    assert!(g.charge(MAINTENANCE_RESERVE) && !g.charge(1));
    // No sample: grants stay closed and the count is kept.
    assert!(!g.rebase(|| None));
    let s = g.stats();
    assert_eq!(s.budget, Some(s.used));
    assert!(!g.charge(1));
    // A gap restarted while N was sampled (a block completed) is kept.
    let epoch = g.stats().epoch;
    assert!(!g.rebase(|| {
        let mut hold = g.request().unwrap();
        assert!(hold.drain(MS));
        hold.finish(Some(9));
        Some(1_000)
    }));
    let s = g.stats();
    assert_eq!((s.epoch, s.budget, s.used), (epoch + 1, Some(9), 0));
}

#[test]
fn rebase_stays_closed_while_an_admitted_write_does_not_drain() {
    // GR-ASTRA-01, fail closed: a write that holds its permit past B_drain may still assign its XID, so no sample is
    // taken and positive grants stay closed until the next gap; reads go on.
    let g = open(100);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(100 + MAINTENANCE_RESERVE));
    let mut stuck = g.read().unwrap();
    stuck.take(1).unwrap();
    let mut sampled = false;
    let t = Instant::now();
    assert!(!g.rebase(|| {
        sampled = true;
        Some(1_000)
    }));
    assert!(!sampled, "no sample while a write may still assign its XID");
    assert!(t.elapsed() >= MS * 200, "waited B_drain");
    let s = g.stats();
    assert_eq!((s.budget, s.used), (Some(1), 1));
    let mut r = g.read().unwrap();
    r.take(0).unwrap();
    assert!(r.take(1).is_err(), "no new permit");
    drop(r);
    assert!(!g.charge(1));
    drop(stuck);
    assert!(!g.charge(1), "still closed after the write ended");
    // The next gap reopens.
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(10 + MAINTENANCE_RESERVE));
    g.read().unwrap().take(1).unwrap();
}

#[test]
fn rebase_wakes_a_permit_waiter_on_the_freed_share() {
    // FIXC-ASTRA-03 with A2-astra-06: double-counted completed writes exhausted serving's share; the rebase frees it
    // in the same epoch and the waiter takes its permit without a block.
    let g = open(3_000);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(4 + MAINTENANCE_RESERVE));
    g.read().unwrap().take(4).unwrap();
    let epoch = g.stats().epoch;
    let g2 = g.clone();
    let (started, ready) = mpsc::channel();
    let child = thread::spawn(move || {
        let mut r = g2.read().unwrap();
        started.send(()).unwrap();
        let t = Instant::now();
        (r.take(1), t.elapsed())
    });
    ready.recv().unwrap();
    let t = Instant::now();
    while g.stats().readers > 0 {
        assert!(
            t.elapsed() < Duration::from_secs(1),
            "the waiter released its share"
        );
        thread::sleep(MS);
    }
    g.rebase(|| Some(2 + MAINTENANCE_RESERVE));
    let (result, waited) = child.join().unwrap();
    assert!(result.is_ok() && waited < Duration::from_secs(2));
    let s = g.stats();
    assert_eq!((s.epoch, s.used, s.outstanding), (epoch, 1, 0));
}

#[test]
fn unregistered_and_unexpected_losses_close() {
    let g = open(100);
    g.session_lost(None);
    assert!(!g.is_open(), "an unregistered session's loss closes");
    g.open(9);
    let t = g.register((40, 1_000));
    g.session_lost(Some(t));
    assert!(
        !g.is_open(),
        "a registered session's unexpected loss closes"
    );
    g.open(9);
    terminated(&g, (41, 1_000));
    terminated(&g, (40, 999));
    g.session_lost(Some(t));
    assert!(
        !g.is_open(),
        "no registration with that exact incarnation: nothing exempt"
    );
}

#[test]
fn expected_loss_is_per_connection_and_survives_repeated_reports() {
    let g = open(100);
    let t = g.register((41, 1_000));
    terminated(&g, (41, 1_000));
    for _ in 0..3 {
        g.session_lost(Some(t));
        assert!(g.is_open(), "the terminated connection stays expected");
    }
    g.close();
    g.open(10);
    g.session_lost(Some(t));
    assert!(g.is_open(), "close/open does not forget the identity");
    g.deregister(t);
    g.session_lost(Some(t));
    assert!(!g.is_open(), "a deregistered token is not an exemption");
}

/// Report order 1: the terminated connection reports before another backend
/// reuses its pid (different backend_start) and registers.
#[test]
fn pid_reuse_old_report_before_new_registration() {
    let g = open(100);
    let old = g.register((43, 1_000));
    terminated(&g, (43, 1_000));
    g.session_lost(Some(old));
    assert!(g.is_open());
    let new = g.register((43, 2_000));
    g.session_lost(Some(old));
    assert!(g.is_open(), "the old connection stays expected after reuse");
    g.session_lost(Some(new));
    assert!(
        !g.is_open(),
        "the reusing connection's unexpected loss closes"
    );
}

/// B4-opus-01: a loss reported by a connection of an earlier server instance
/// than the one serving reopened on is the crash that startup recovered from.
/// Losses on the current instance, without a known instance, or of an
/// ambiguous pair still close, also after a reopen on the same instance.
#[test]
fn a_loss_on_an_earlier_server_instance_keeps_the_reopened_gate_open() {
    let g = open(100);
    let old = g.register((60, 1_000));
    let pair = (g.register((61, 1_100)), g.register((61, 1_100)));
    g.close();
    let unknown = g.register((62, 1_200));
    g.session_lost(Some(old));
    assert!(!g.is_open(), "a stale loss never opens");
    g.open(8);
    for _ in 0..2 {
        g.session_lost(Some(old));
        assert!(g.is_open(), "instance 7's loss after the reopen on 8");
    }
    g.session_lost(Some(pair.0));
    assert!(!g.is_open(), "an ambiguous pair is never attributed");
    g.open(8);
    g.session_lost(Some(unknown));
    assert!(!g.is_open(), "registered while closed: no instance");
    g.open(8);
    let current = g.register((63, 2_000));
    g.session_lost(Some(current));
    assert!(!g.is_open(), "a loss on the current instance closes");
    g.open(8);
    g.session_lost(Some(current));
    assert!(!g.is_open(), "also after a reopen on the same instance");
    g.open(9);
    g.session_lost(Some(current));
    assert!(g.is_open(), "instance 8's loss after the reopen on 9");
    g.session_lost(None);
    assert!(!g.is_open(), "an unregistered loss closes");
}

/// Report order 2: the old Store stays unused, a new backend reuses the pid
/// and registers, and only then does the old Store report its first loss.
#[test]
fn pid_reuse_old_report_after_new_registration() {
    let g = open(100);
    let old = g.register((44, 1_000));
    terminated(&g, (44, 1_000));
    let new = g.register((44, 2_000));
    g.session_lost(Some(old));
    assert!(
        g.is_open(),
        "the delayed first report is still the expected loss"
    );
    g.session_lost(Some(new));
    assert!(
        !g.is_open(),
        "the reusing connection's unexpected loss closes"
    );
}

/// review round 3, finding 1, at identity level: A reads its incarnation (45, 1000) and
/// pauses before register; A's backend dies; B, the reused pid 45 with a later
/// backend_start, registers; A registers late with the larger token. The drain
/// terminates B: only B is expected, whatever the registration order.
#[test]
fn delayed_admission_of_a_dead_backend_cannot_take_the_live_exemption() {
    let g = open(100);
    let b = g.register((45, 2_000));
    let a = g.register((45, 1_000));
    assert!(a > b, "A registered last");
    terminated(&g, (45, 2_000));
    g.session_lost(Some(b));
    assert!(g.is_open(), "the drain's termination of B is expected");
    g.session_lost(Some(a));
    assert!(!g.is_open(), "A's own unexpected death is not exempt");
    // Same pid, different incarnation: never exempt by the pid alone.
    g.open(11);
    let c = g.register((46, 3_000));
    terminated(&g, (46, 3_001));
    g.session_lost(Some(c));
    assert!(!g.is_open());
}

/// review round 4, finding 1: after a clock rollback a reused pid can repeat the exact
/// (pid, backend_start) of a dead registration. Equal pair, different tokens:
/// neither is exempt, the drain's termination closes the gate, and a later
/// unique pair is exempt again.
#[test]
fn equal_pair_after_clock_rollback_exempts_neither_token() {
    let g = open(100);
    let dead = g.register((47, 5_000));
    let live = g.register((47, 5_000));
    terminated(&g, (47, 5_000));
    g.session_lost(Some(dead));
    assert!(!g.is_open(), "the dead duplicate's loss is not exempt");
    g.open(12);
    g.session_lost(Some(live));
    assert!(
        !g.is_open(),
        "the drain's termination of an ambiguous pair closes"
    );
    g.open(12);
    let unique = g.register((48, 6_000));
    terminated(&g, (48, 6_000));
    g.session_lost(Some(unique));
    assert!(g.is_open(), "a later unique pair is exempt again");
}

/// An ambiguous pair stays ambiguous: dropping one holder does not let a later
/// drain exempt the other, and a mark made before the duplicate arrived is
/// withdrawn.
#[test]
fn ambiguity_marked_at_register_time_survives_deregistration() {
    let g = open(100);
    let first = g.register((49, 7_000));
    terminated(&g, (49, 7_000));
    let second = g.register((49, 7_000));
    g.session_lost(Some(first));
    assert!(
        !g.is_open(),
        "the earlier mark is withdrawn once the pair repeats"
    );
    g.open(13);
    g.deregister(first);
    terminated(&g, (49, 7_000));
    g.session_lost(Some(second));
    assert!(
        !g.is_open(),
        "the surviving holder of an ambiguous pair is never exempt"
    );
}

/// C3-FRESH-01: the exemption needs the drain's own successful signal. A
/// failed outcome (no row, false, error) withdraws the provisional mark.
#[test]
fn unsuccessful_termination_confers_no_exemption() {
    let g = open(100);
    let t = g.register((50, 8_000));
    let h = g.begin_termination((50, 8_000)).unwrap();
    g.finish_termination(h, false);
    assert!(g.is_open(), "a failed termination alone does not close");
    g.session_lost(Some(t));
    assert!(!g.is_open(), "the later genuine loss closes");
    g.open(14);
    let h = g.begin_termination((50, 8_000)).unwrap();
    g.finish_termination(h, true);
    g.session_lost(Some(t));
    assert!(g.is_open(), "a successful retry confers it");
    assert!(
        g.begin_termination((51, 1)).is_none(),
        "no registration: no handle"
    );
}

/// Loss reported while the termination is provisional, then the outcome.
#[test]
fn loss_before_outcome_is_held_then_decided() {
    let g = open(100);
    let t = g.register((52, 9_000));
    let h = g.begin_termination((52, 9_000)).unwrap();
    assert!(
        g.begin_termination((52, 9_000)).is_none(),
        "one provisional at a time"
    );
    g.session_lost(Some(t));
    assert!(g.is_open(), "held until the outcome is known");
    g.finish_termination(h, true);
    assert!(g.is_open(), "success: the held loss is the expected one");
    g.session_lost(Some(t));
    assert!(g.is_open());
    let u = g.register((53, 9_100));
    let h = g.begin_termination((53, 9_100)).unwrap();
    g.session_lost(Some(u));
    assert!(g.is_open());
    g.finish_termination(h, false);
    assert!(!g.is_open(), "failure: the held loss closes the gate");
    g.session_lost(Some(u));
    assert!(!g.is_open(), "and nothing reopens it");
}

/// Outcome first, then the loss report.
#[test]
fn outcome_before_loss_decides_the_later_report() {
    let g = open(100);
    let t = g.register((54, 9_200));
    let h = g.begin_termination((54, 9_200)).unwrap();
    g.finish_termination(h, true);
    g.session_lost(Some(t));
    assert!(g.is_open(), "success then loss: expected");
    let u = g.register((55, 9_300));
    let h = g.begin_termination((55, 9_300)).unwrap();
    g.finish_termination(h, false);
    g.session_lost(Some(u));
    assert!(!g.is_open(), "failure then loss: closes");
}

/// A Store dropped while its termination is provisional keeps its held loss
/// until the outcome; a duplicate pair arriving meanwhile withdraws it.
#[test]
fn provisional_survives_drop_and_duplicate_withdraws_it() {
    let g = open(100);
    let t = g.register((56, 9_400));
    let h = g.begin_termination((56, 9_400)).unwrap();
    g.session_lost(Some(t));
    g.deregister(t);
    g.finish_termination(h, false);
    assert!(!g.is_open(), "dropped Store, failed termination: closes");
    g.open(15);
    let t = g.register((57, 9_500));
    let h = g.begin_termination((57, 9_500)).unwrap();
    g.session_lost(Some(t));
    g.deregister(t);
    g.finish_termination(h, true);
    assert!(
        g.is_open(),
        "dropped Store, successful termination: expected"
    );
    let t = g.register((58, 9_600));
    let h = g.begin_termination((58, 9_600)).unwrap();
    g.session_lost(Some(t));
    let _dup = g.register((58, 9_600));
    assert!(
        !g.is_open(),
        "a duplicate pair withdraws a held provisional loss"
    );
    g.open(16);
    g.finish_termination(h, true);
    assert!(g.is_open(), "a later outcome never reopens or closes again");
    g.session_lost(Some(t));
    assert!(!g.is_open(), "the withdrawn connection is not exempt");
}

#[test]
fn close_wakes_a_permit_waiter_asleep_for_the_next_gap() {
    let g = open(5_000);
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS));
    hold.finish(Some(1 + MAINTENANCE_RESERVE));
    let mut first = g.read().unwrap();
    first.take(1).unwrap();
    let g2 = g.clone();
    let (tx, rx) = mpsc::channel();
    let child = thread::spawn(move || {
        let mut r = g2.read().unwrap();
        tx.send(()).unwrap();
        let t = Instant::now();
        (r.take(1).is_err(), t.elapsed())
    });
    rx.recv().unwrap();
    thread::sleep(MS * 100);
    assert_eq!(g.stats().readers, 1, "the waiter sleeps without its share");
    g.close();
    let (refused, waited) = child.join().unwrap();
    assert!(
        refused && waited < Duration::from_secs(2),
        "woken and refused at close"
    );
    drop(first);
    assert_eq!(g.stats().readers, 0);
}

#[test]
fn panicking_reader_releases_its_share() {
    let g = open(100);
    let g2 = g.clone();
    let r = thread::spawn(move || {
        let _guard = g2.read().unwrap();
        panic!("injected");
    })
    .join();
    assert!(r.is_err());
    let mut hold = g.request().unwrap();
    assert!(hold.drain(MS * 10));
}

#[test]
fn stress_never_overlaps_readers_with_a_held_block() {
    let g = open(2_000);
    let inside = Arc::new(AtomicU64::new(0));
    let held = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let readers: Vec<_> = (0..8u64)
        .map(|k| {
            let (g, inside, held, stop) = (g.clone(), inside.clone(), held.clone(), stop.clone());
            thread::spawn(move || {
                let mut ops = 0u64;
                while !stop.load(Ordering::SeqCst) {
                    if let Ok(mut r) = g.read() {
                        r.take(k % 3).unwrap();
                        inside.fetch_add(1, Ordering::SeqCst);
                        assert!(!held.load(Ordering::SeqCst), "reader inside a block");
                        thread::yield_now();
                        inside.fetch_sub(1, Ordering::SeqCst);
                        ops += 1;
                    }
                }
                ops
            })
        })
        .collect();
    for _ in 0..200 {
        let mut hold = g.request().unwrap();
        assert!(hold.drain(Duration::from_secs(1)));
        held.store(true, Ordering::SeqCst);
        assert_eq!(inside.load(Ordering::SeqCst), 0);
        thread::sleep(Duration::from_micros(200));
        held.store(false, Ordering::SeqCst);
        hold.finish(None);
    }
    stop.store(true, Ordering::SeqCst);
    let ops: u64 = readers.into_iter().map(|r| r.join().unwrap()).sum();
    assert!(ops > 0);
    assert_eq!(g.stats().epoch, 200);
    assert_eq!(g.stats().refusals, 0, "no reader waited B_wait");
}
