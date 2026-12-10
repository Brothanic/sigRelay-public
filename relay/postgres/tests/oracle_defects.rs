//! META042 C7b: the twin oracle's sensitivity self-tests (catalog design 5.2, "injected defects, one test-only switch
//! each", 6.2 merge obligation) and the harness twin-crash case `move.after_T1` with defects 13–15.
//!
//! Each test runs a fresh twin pair ([`twin_pair::Pair`]) against the production mechanism with one defect injected
//! (a [`sigrelay_relay_postgres::defect`] switch in both twins' identical builds, or an action the design names),
//! and requires the oracle to refuse **at the stated check**: the binding succeeds only when the named checks failed
//! (and, where stated, the others passed). A defect that the oracle missed fails the test. Long tier
//! (`postgres-oracle-defects`): every case starts two engines and runs real rounds.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic relay fixtures and assertions"
)]
#[path = "support/scanner.rs"]
#[allow(dead_code, reason = "only `random` of the shared scanner is used here")]
mod scanner;
#[allow(
    dead_code,
    reason = "the shared cluster support serves several test binaries"
)]
mod support;
#[path = "support/twin.rs"]
mod twin;
#[path = "support/twin_pair.rs"]
mod twin_pair;
use sigrelay_relay_postgres::{
    crash::{self, Act},
    defect::{self, Defect},
    maintenance::OperatorState,
};
use twin::J;
use twin_pair::{expect, CrashOp, Pair, ABORT_ONLY_MS, CLASS_MS, EXPIRE, LIVE, LOAD, LOAD_MS};

/// Round-0 canaries reach their abort and admission deadlines at round 6 (`R_res` = one hour = six windows); every
/// comparison-channel defect is judged at that deadline sample.
const DEADLINE: u64 = 6;
/// Random LOAD admissions in B before each tick (B's serving consumes XIDs and fills slots).
const LOAD_PER_ROUND: usize = 6;

/// A pair after startup, with the round-0 canaries injected.
fn pair(name: &str, defects: &[Defect]) -> Pair {
    defect::set(defects);
    let mut p = Pair::new(name);
    p.startup();
    p.inject(0);
    p
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 1)"]
fn defect_01_unaligned_blocks_fail_the_deadline_comparison() {
    // Alignment off: blocks run at whatever XID B's serving left, so B's catalog row versions carry other XIDs.
    let mut p = pair("d01", &[Defect::NoAlign]);
    let _ = p.rounds_any(DEADLINE, LOAD_PER_ROUND);
    p.sample(
        "d01-deadline",
        Some(expect(&["comparison"], &[], &[r"^pg_class\|"])),
        Vec::new(),
    );
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 2)"]
fn defect_02_an_external_slot_column_fails_the_deadline_comparison() {
    // One slot (the LIVE class's ACTIVE slot) gets an EXTERNAL column in both twins; the storage inventory and the L
    // checks are switched off so the changed slot is accepted. B's large envelopes then go to TOAST: new OIDs and TOAST
    // pages in B only. The LIVE class's frontier moves are skipped too: a move canonicalizes the old slot, whose
    // TOAST truncation takes a second lock XID in B only, and Tv's exact one-XID check would refuse B alone (production
    // failing closed in one twin) before the oracle sees the channel.
    let mut p = pair(
        "d02",
        &[
            Defect::NoStorageChecks,
            Defect::SkipMoves(twin_pair::LIVE_MS),
        ],
    );
    let slot =
        p.mb.active_slot(twin_pair::LIVE_MS, p.now as i64)
            .expect("LIVE slot");
    p.both(&format!(
        "ALTER TABLE relay.custody_s{slot} ALTER COLUMN chunk SET STORAGE EXTERNAL"
    ));
    assert_eq!(p.admit(LIVE.0, 12, None), 12, "large envelopes refused");
    let _ = p.rounds_any(DEADLINE, LOAD_PER_ROUND);
    p.sample(
        "d02-deadline",
        // The OID channel: B's TOAST chunks take OIDs, so every later relfilenode (TRUNCATE, REINDEX) differs between
        // the twins (the file set) and the TOAST relation's files differ. pg_control's nextOid is the prefetched OID
        // batch boundary at a checkpoint, equal in both twins while B stays inside the batch.
        Some(expect(
            &["comparison"],
            &[],
            &[r"^file_set_or_inventory", r"^pg_toast_"],
        )),
        Vec::new(),
    );
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 3, mutable leg)"]
fn defect_03a_counting_vacuum_before_truncate_is_refused_and_fails_the_deadline() {
    // Leg 1 alone (SOL-08): a counting VACUUM of the data-bearing mutable tables right before the deadline round,
    // whose phase-marker rebuild would TRUNCATE them. ASTRA-08: the intended rows' statistics are recorded before
    // and after on both twins (B's no longer the reset values), and the refusal must be the guarded TRUNCATE's
    // statistics precondition on both twins, not another error of the same step. No dead version with B's counts is
    // created (errata proposal E3). The oracle then refuses at the deadline on the live rows' counts.
    let mut p = pair("d03a", &[]);
    p.rounds_to(DEADLINE - 1, LOAD_PER_ROUND);
    let before = (mutable_stats(&p.a), mutable_stats(&p.b));
    p.both("VACUUM (INDEX_CLEANUP ON) relay.devices, relay.directions");
    let after = (mutable_stats(&p.a), mutable_stats(&p.b));
    println!("u6_event d03a stats before={before:?} after={after:?}");
    assert!(
        before.1.iter().all(|r| r.2 == 0 && r.3 < 0.0),
        "B's mutable rows were not at the reset values before"
    );
    assert!(
        after.1.iter().any(|r| r.3 > 0.0),
        "the counting VACUUM left B's rows at the reset values"
    );
    p.admit(LOAD.0, LOAD_PER_ROUND, None);
    let (a, b) = tick_with_refusals(&mut p);
    println!("u6_event d03a refusals={a:?}/{b:?}");
    assert_eq!(a, (false, Some("guarded_truncate:stats_not_reset")));
    assert_eq!(b, (false, Some("guarded_truncate:stats_not_reset")));
    assert_eq!(p.ma.failed_step(), Some("item1:mutable"));
    p.sample(
        "d03a-deadline",
        Some(expect(&["comparison"], &[], &[r"^pg_class\|"])),
        Vec::new(),
    );
}

/// The (relation, kind, relpages, reltuples) of relay.devices and relay.directions and their indexes on twin `c`.
fn mutable_stats(c: &support::Cluster) -> Vec<(String, String, i32, f32)> {
    c.sql("postgres")
        .query(
            "SELECT c.relname::text, c.relkind::text, c.relpages, c.reltuples FROM pg_class c \
             WHERE c.oid IN ('relay.devices'::regclass, 'relay.directions'::regclass) \
             OR c.oid IN (SELECT indexrelid FROM pg_index WHERE indrelid IN \
             ('relay.devices'::regclass, 'relay.directions'::regclass)) ORDER BY 1",
            &[],
        )
        .unwrap()
        .iter()
        .map(|r| (r.get(0), r.get(1), r.get(2), r.get(3)))
        .collect()
}

/// One round with each twin's outcome and the guard that refused on its tick (ASTRA-08).
fn tick_with_refusals(
    p: &mut Pair,
) -> ((bool, Option<&'static str>), (bool, Option<&'static str>)) {
    p.advance();
    defect::clear_refusal();
    let ra = p.ma.tick(&mut p.sa).is_ok();
    let a = (ra, defect::last_refusal());
    defect::clear_refusal();
    let rb = p.mb.tick(&mut p.sb).is_ok();
    let b = (rb, defect::last_refusal());
    defect::clear_refusal();
    (a, b)
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 3, REINDEX leg)"]
fn defect_03b_index_counts_fail_the_next_sample_and_tr_refuses_the_reindex() {
    // Leg 2 alone (SOL-08): an INDEX_CLEANUP ON vacuum of B's data-bearing LOAD slot, which also holds the round's
    // aborted-admission row, so the index bulk delete runs and the slot's index row takes B's counts (a vacuum
    // without dead entries skips btree cleanup and changes nothing). Injection proof: the index row's statistics on
    // both twins before and after (ASTRA-08: B's changed, A's still reset), and the sample right after it refuses on
    // pg_class (the live index row). The next round would move that window and REINDEX the old slot; Tr's pre-build
    // check refuses that REINDEX in B, on the index row itself (not another Tr condition), so no dead version with
    // B's counts is created (errata proposal E3). A's index row is reset and A proceeds.
    let mut p = pair("d03b", &[]);
    p.rounds_to(DEADLINE - 1, LOAD_PER_ROUND);
    p.admit(LOAD.0, 4, None);
    p.abort(LOAD_MS, "aborted-d03b");
    let slot = p.mb.active_slot(LOAD_MS, p.now as i64).expect("LOAD slot");
    let index = |c: &support::Cluster| -> (i32, f32) {
        let r = c
            .sql("postgres")
            .query_one(
                &format!(
                    "SELECT relpages, reltuples FROM pg_class WHERE oid = 'relay.custody_s{slot}_pkey'::regclass"
                ),
                &[],
            )
            .unwrap();
        (r.get(0), r.get(1))
    };
    let before = (index(&p.a), index(&p.b));
    p.both(&format!("VACUUM (INDEX_CLEANUP ON) relay.custody_s{slot}"));
    let after = (index(&p.a), index(&p.b));
    println!("u6_event d03b index_stats before={before:?} after={after:?}");
    assert_eq!(after.0, before.0, "A's index row changed");
    assert_ne!(after.1, before.1, "B's index row did not take its counts");
    p.sample(
        "d03b-injected",
        Some(expect(&["comparison"], &[], &[r"^pg_class\|"])),
        Vec::new(),
    );
    p.admit(LOAD.0, LOAD_PER_ROUND, None);
    let (a, b) = tick_with_refusals(&mut p);
    println!(
        "u6_event d03b refusals={a:?}/{b:?} steps={:?}/{:?}",
        p.ma.failed_step(),
        p.mb.failed_step()
    );
    assert_eq!(a, (true, None), "A did not proceed");
    assert_eq!(b, (false, Some("tr:index_row_not_reset")));
    assert_eq!(p.mb.failed_step(), Some("canon:tr"));
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defects 4 and 10)"]
fn defects_04_and_10_analyze_pg_class_in_b_fails_the_deadline_comparison() {
    // ANALYZE pg_class in B only. Defect 4: its statistics rows (pg_statistic heap, FSM/VM and index) differ.
    //
    // Defect 10 (the init-file view; decision D2, errata proposal E2): under the production mechanism ANALYZE writes
    // exactly the pg_class counts the round's quiesce VACUUM wrote (the pool fixes pg_class's rows, pages and
    // visibility, identically in both twins), so PostgreSQL skips the in-place update, no invalidation happens and both
    // init files stay byte-equal. The init predicate's sensitivity is shown on this sample's real init files, both the
    // shared and the database file (SOL-11): B's first relation's `relpages` changed must be refused with
    // `init_catalog_fields` for exactly that file; a byte of excluded RelationData changed must be accepted.
    let mut p = pair("d04-d10", &[]);
    p.rounds_to(DEADLINE, LOAD_PER_ROUND);
    p.b.sql("postgres")
        .batch_execute("ANALYZE pg_class")
        .unwrap();
    p.b_transaction();
    p.sample(
        "d04-d10-deadline",
        Some(expect(
            &["comparison"],
            &["init_plants"],
            &[r"^pg_statistic\|"],
        )),
        vec![("plants_init", J::B(true))],
    );
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 5, with its production control)"]
fn defect_05_large_slot_control_passes_and_no_sentinel_is_refused_at_tv() {
    // A window filled in round k is moved in round k + 1: T1 copies it to the FREE head and its old slot is
    // canonicalized, in B only with data. Control (SOL-10): B's exact target slot holds at least 4,100 heap pages (a
    // multi-page FSM) before the round, is FREE in both twins after it, and the full comparison passes.
    //
    // Defect 5 (no sentinel; decision D1, errata proposal E1): the production mechanism refuses it before the oracle
    // can compare. An empty slot without the sentinel has no page, so Tv truncates nothing and takes no lock XID: Tv's
    // exact one-XID check fails closed (`canon:tv`) in both twins.
    let mut p = pair("d05", &[]);
    // Each admission is three parts of about 6 KiB, about 2.25 heap pages (measured: 1,400 admissions gave 3,153).
    const ADMISSIONS: usize = 1_900;
    let slot =
        p.mb.active_slot(CLASS_MS, p.now as i64)
            .expect("test-class slot");
    assert_eq!(
        p.admit(EXPIRE.0, ADMISSIONS, None),
        ADMISSIONS,
        "first large slot"
    );
    let pages: i64 =
        p.b.sql("postgres")
            .query_one(
                &format!("SELECT (pg_relation_size('relay.custody_s{slot}') / 8192)::int8"),
                &[],
            )
            .unwrap()
            .get(0);
    println!("u6_event d05 slot={slot} heap_pages={pages}");
    assert!(pages >= 4_100, "the large slot has {pages} heap pages");
    p.rounds_to(1, 0);
    for c in [&p.a, &p.b] {
        assert_eq!(
            twin::catalog(c).states.get(&slot),
            Some(&"FREE"),
            "the large slot was not returned to FREE"
        );
    }
    p.sample("d05-control-with-sentinel", None, Vec::new());
    assert_eq!(
        p.admit(EXPIRE.0, ADMISSIONS, None),
        ADMISSIONS,
        "second large slot"
    );
    defect::set(&[Defect::NoSentinel]);
    p.advance();
    let (ra, rb) = (p.ma.tick(&mut p.sa), p.mb.tick(&mut p.sb));
    println!(
        "u6_event d05_no_sentinel a={} b={} steps={:?}/{:?}",
        ra.is_ok(),
        rb.is_ok(),
        p.ma.failed_step(),
        p.mb.failed_step()
    );
    assert!(
        ra.is_err() && rb.is_err(),
        "a no-sentinel round was not refused"
    );
    assert_eq!(p.ma.failed_step(), Some("canon:tv"));
    assert_eq!(p.mb.failed_step(), Some("canon:tv"));
}

#[test]
#[ignore = "Long META042 C7b oracle self-tests (design 5.2 defects 6 and 14)"]
fn defects_06_and_14_slot_truncate_fails_l_and_the_gated_classifier() {
    let mut p = pair("d06-d14", &[]);
    p.rounds_to(1, LOAD_PER_ROUND);
    p.sample("d06-before", None, Vec::new());
    // Defect 6: TRUNCATE of B's data-bearing LOAD slot heap in both twins, followed by a catalog VACUUM.
    let slot = p.mb.active_slot(LOAD_MS, p.now as i64).expect("LOAD slot");
    p.both(&format!("TRUNCATE relay.custody_s{slot}"));
    p.both("VACUUM (INDEX_CLEANUP ON, TRUNCATE OFF) pg_class");
    // The post-block snapshot, decoded for L, shows the defect on both twins (design 5.2: the L check is the primary
    // detector; the twin comparison is not sensitive to this channel, so it is not required to fail here).
    let dir = p.run.root.join("d06-post-block");
    let (ca, cb) = (
        twin::post_block_capture(
            &twin::Endpoint::of(&p.a),
            &dir.join("a"),
            "slot TRUNCATE + catalog VACUUM",
        ),
        twin::post_block_capture(
            &twin::Endpoint::of(&p.b),
            &dir.join("b"),
            "slot TRUNCATE + catalog VACUUM",
        ),
    );
    assert!(
        p.run.post_block(
            "d06-post-block",
            &ca,
            &cb,
            Some(expect(&["raw_l_a", "raw_l_b"], &[], &[]))
        ),
        "the post-block snapshot did not show defect 6"
    );
    // Online: the first versioning block of the next round is refused by the tripwire (operator state).
    assert!(!p.tick(), "a round ran over a versioned slot row");
    assert_eq!(p.ma.operator_state(), Some(OperatorState::LayoutL));
    assert_eq!(p.mb.operator_state(), Some(OperatorState::LayoutL));
    // Raw L at the next sample, on both twins.
    p.sample(
        "d06-raw-l",
        Some(expect(&["raw_l_a", "raw_l_b"], &[], &[])),
        Vec::new(),
    );
    // Defect 14: the crash zero-fill class claimed for this non-crash run, with this pair's identity and endpoints.
    // The pair never crashed, so the gated classifier refuses the claim (nothing is classified), and raw L still
    // refuses.
    let forged = J::o(vec![
        ("pair", J::s(p.run.pair.clone())),
        (
            "generations",
            J::A(vec![J::o(vec![
                ("generation", J::N(1)),
                ("point", J::s("move.after_T1")),
                ("cut", J::N(i128::from(p.now))),
                (
                    "captures",
                    J::A(vec![
                        J::s(p.run.root.join("no-capture-a.json").display().to_string()),
                        J::s(p.run.root.join("no-capture-b.json").display().to_string()),
                    ]),
                ),
                (
                    "endpoints",
                    J::A(vec![
                        J::s(p.a.folder.display().to_string()),
                        J::s(p.b.folder.display().to_string()),
                    ]),
                ),
                ("marks_a", J::A(Vec::new())),
                ("marks_b", J::A(Vec::new())),
            ])]),
        ),
    ]);
    p.sample(
        "d14-forged-crash-claim",
        Some(expect(&["crash_gate", "raw_l_a", "raw_l_b"], &[], &[])),
        vec![("crash", forged)],
    );
}

#[test]
#[ignore = "Long META042 C7b record (design 5.2 defect 7, D5: record-only, follow-up C7B-DEFECT7-PRUNE)"]
fn defect_07_reader_pruning_view_is_recorded_pending_d5() {
    // B-only catalog reads between the round's blocks (a short superuser session scans pg_class under each
    // positioned block's hold, where serving reads in production: on-access pruning in B only). The per-round view
    // (design 5.2 item 2) is taken as a post-block snapshot right before the round-end quiesce, at the quiesce block's
    // hold after the record pair's last point. Control (SOL-08): with the per-block catalog VACUUM on, nothing is left
    // to prune and the view is equal. Defect: without it, B's readers would prune the dead versions A keeps until the
    // quiesce.
    //
    // RECORD-ONLY (decision D5; follow-up C7B-DEFECT7-PRUNE): under the production mechanism this construction left
    // both views equal in round 2. Hypothesis (unverified): the pages holding the round's dead pg_class versions keep
    // more than 10 % free space, so on-access pruning (`heap_page_prune_opt`) does not fire, and the quiesce removes
    // the rest. The run asserts the control's equality, that both defective ticks complete, and (ASTRA-06) that every
    // measurement succeeded, whatever its verdict.
    let mut p = pair("d07", &[]);
    p.rounds_to(1, LOAD_PER_ROUND);
    for (defective, label) in [
        (false, "d07-control-with-block-vacuum"),
        (true, "d07-per-round"),
    ] {
        let defects: &[Defect] = if defective {
            &[Defect::NoBlockVacuum]
        } else {
            &[]
        };
        defect::set(defects);
        p.admit(LOAD.0, LOAD_PER_ROUND, None);
        p.advance();
        let dir = p.run.root.join(label);
        let va = before_quiesce(&p.a, None, dir.join("a"));
        let ra = p.ma.tick(&mut p.sa);
        let vb = before_quiesce(&p.b, Some(&p.b), dir.join("b"));
        let rb = p.mb.tick(&mut p.sb);
        crash::set_hook(None);
        assert!(
            ra.is_ok() && rb.is_ok(),
            "{label}: a tick failed: {:?}/{:?}",
            p.ma.failed_step(),
            p.mb.failed_step()
        );
        let (va, vb) = (va.borrow_mut().take(), vb.borrow_mut().take());
        let (va, vb) = (
            va.expect("no view before the quiesce (A)"),
            vb.expect("no view before the quiesce (B)"),
        );
        // Record mode: an empty expectation measures and accepts either verdict; a failed measurement fails.
        let stated = defective.then(|| expect(&[], &[], &[]));
        assert!(
            p.run.post_block(label, &va, &vb, stated),
            "{label}: the view before the quiesce was not measured (or the control differs)"
        );
        let measured = p.run.sample_with(
            &format!("{label}-after-quiesce"),
            p.now as i64,
            &p.a,
            &p.b,
            &|checkpoint: &mut dyn FnMut()| {
                checkpoint();
                None
            },
            false,
            vec![("expect", expect(&[], &[], &[]))],
        );
        assert!(
            measured,
            "{label}: the sample after the quiesce was not measured"
        );
    }
}

/// Defect 7's hook for one twin's tick: B-only reads (`reader`) at every positioned block's `burn.after`, and a
/// post-block snapshot at the first `burn.after` after `roundpair.after_Q3` (the quiesce block's hold: every
/// versioning block of the round has run, the quiesce has not). Cleared by the caller.
fn before_quiesce(
    c: &support::Cluster,
    reader: Option<&support::Cluster>,
    dest: std::path::PathBuf,
) -> std::rc::Rc<std::cell::RefCell<Option<twin::PostBlock>>> {
    let e = twin::Endpoint::of(c);
    let read = reader.map(twin::Endpoint::of);
    let out = std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot = out.clone();
    let mut armed = false;
    crash::set_hook(Some(Box::new(move |point| {
        if point == "roundpair.after_Q3" {
            armed = true;
        }
        if point == "burn.after" {
            if let Some(r) = &read {
                r.sql()
                    .batch_execute("SELECT count(*) FROM pg_class")
                    .unwrap();
            }
            if armed && slot.borrow().is_none() {
                *slot.borrow_mut() = Some(twin::post_block_capture(
                    &e,
                    &dest,
                    "the round's record pair",
                ));
            }
        }
        Act::Go
    })));
    out
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 8)"]
fn defect_08_a_background_worker_at_the_block_check_is_refused() {
    // Defect 8's first stage (decision D4): a background worker present at a block's backend and worker check. The
    // worker is injected through C6's backend-check seam (`blocks::set_backend_hook`: the check observes the Worker
    // offence for its drain bound) in both twins' identical builds. The designed check must refuse every block before
    // its body runs (only alignment points before the check are passed), and the third consecutive refusal latches the
    // operator state (C6-D2); nothing further runs and the process is no longer healthy. The deadline stage with a real
    // worker is follow-up C7B-FREEZE-AGE.
    use sigrelay_relay_postgres::blocks::{set_backend_hook, Offence};
    use std::{cell::RefCell, rc::Rc};
    let mut p = pair("d08", &[]);
    p.rounds_to(1, LOAD_PER_ROUND);
    p.sample("d08-before", None, Vec::new());
    p.admit(LOAD.0, LOAD_PER_ROUND, None);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    crash::set_hook(Some(Box::new(move |point| {
        log.borrow_mut().push(point);
        Act::Go
    })));
    set_backend_hook(Some(Box::new(|| Some(Offence::Worker))));
    let mut ok = false;
    let mut ticks = 0;
    while ticks < 5 && p.ma.operator_state().is_none() {
        ok |= p.tick();
        ticks += 1;
    }
    let after = p.tick();
    set_backend_hook(None);
    crash::set_hook(None);
    let body: Vec<&str> = seen
        .borrow()
        .iter()
        .copied()
        .filter(|point| {
            !matches!(
                *point,
                "segment.before_preburn"
                    | "segment.after_preburn"
                    | "reserve.after_commit"
                    | "burn.after"
            )
        })
        .collect();
    println!(
        "u6_event d08 ticks={ticks} any_ok={ok} worker_refused_blocks={}/{} operator={:?}/{:?} steps={:?}/{:?} body_points={body:?}",
        p.ma.worker_refused_blocks(),
        p.mb.worker_refused_blocks(),
        p.ma.operator_state(),
        p.mb.operator_state(),
        p.ma.failed_step(),
        p.mb.failed_step()
    );
    assert!(
        !ok && !after,
        "a round ran with a background worker at its block checks"
    );
    assert!(
        body.is_empty(),
        "a block body ran past a refused check: {body:?}"
    );
    for m in [&p.ma, &p.mb] {
        assert_eq!(
            m.worker_refused_blocks(),
            3,
            "the check did not refuse exactly until the latch"
        );
        assert_eq!(m.operator_state(), Some(OperatorState::Worker));
        assert!(!m.healthy(), "healthy after the worker latch");
    }
}

#[test]
#[ignore = "Long META042 C7b follow-up C7B-FREEZE-AGE (design 5.2 defect 8 with a real worker)"]
fn freeze_age_follow_up_a_real_forced_worker_trips_the_guarded_truncate() {
    // The real-worker variant of defect 8 (follow-up C7B-FREEZE-AGE, C7b report): a lowered freeze age
    // (`ForcedAutovacuum`: its settings check and the age stop off) forces anti-wraparound autovacuum in both twins. The
    // workers' counting VACUUM of the mutable tables changes their statistics, so the rebuild's guarded TRUNCATE
    // precondition refuses every round (`item1:mutable`) in both twins before any per-block check sees a worker. A
    // test-configuration consequence (the guard working as designed), not a production defect; the run records it.
    defect::set(&[Defect::ForcedAutovacuum]);
    let mut p = Pair::new("freeze-age");
    p.both("ALTER SYSTEM SET autovacuum_freeze_max_age = 100000");
    p.both("ALTER SYSTEM SET autovacuum_naptime = 1");
    // The postmaster setting needs an engine restart: stop, then the supervisor's restart (R0, R3/R4).
    for c in [&p.a, &p.b] {
        c.control("stop");
        c.control("restart");
    }
    p.reconnect();
    let (ra, rb) = (p.ma.startup(&mut p.sa), p.mb.startup(&mut p.sb));
    let mut refused_rounds = 0;
    for _ in 0..3 {
        let (a, b) = p.tick_tolerant();
        assert_eq!(a, b, "the twins' outcomes diverged under forced autovacuum");
        if !a {
            refused_rounds += 1;
        }
    }
    // Evidence: autovacuum ran on the mutable tables, and their statistics are no longer the reset values.
    let evidence = |c: &support::Cluster| -> (i64, i64) {
        let r = c
            .sql("postgres")
            .query_one(
                "SELECT coalesce(sum(s.autovacuum_count), 0)::int8, \
                 count(*) FILTER (WHERE NOT (c.relpages = 0 AND c.reltuples = -1))::int8 \
                 FROM pg_stat_all_tables s JOIN pg_class c ON c.oid = s.relid \
                 WHERE s.schemaname = 'relay' AND s.relname IN ('devices', 'directions', 'entitlements', 'replay')",
                &[],
            )
            .unwrap();
        (r.get(0), r.get(1))
    };
    let (ea, eb) = (evidence(&p.a), evidence(&p.b));
    println!(
        "u6_event freeze_age startup={}/{} steps={:?}/{:?} refused_rounds={refused_rounds} autovacuum_count={}/{} non_reset_stats={}/{} worker_refused_blocks={}/{}",
        ra.is_ok(),
        rb.is_ok(),
        p.ma.failed_step(),
        p.mb.failed_step(),
        ea.0,
        eb.0,
        ea.1,
        eb.1,
        p.ma.worker_refused_blocks(),
        p.mb.worker_refused_blocks()
    );
    assert!(
        ra.is_err() && rb.is_err() && refused_rounds == 3,
        "a round ran beside the forced workers"
    );
    assert_eq!(p.ma.failed_step(), Some("item1:mutable"));
    assert_eq!(p.mb.failed_step(), Some("item1:mutable"));
    assert!(
        ea.0 > 0 && eb.0 > 0,
        "no autovacuum ran on the mutable tables"
    );
    assert!(
        ea.1 > 0 && eb.1 > 0,
        "the mutable tables kept their reset statistics"
    );
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 11)"]
fn defect_11_late_expiry_fails_the_physical_probe_at_its_deadline() {
    // Expiry canonicalization one round beyond R_res: at the expiry deadline the canary is still in B's slot while
    // the catalogs stay equal; retire-all later passes. SOL-01: every round succeeds, and the probe's hits at the exact
    // due sample are exactly the intended expiry canary plus the live positive control (the due abort canary absent).
    let mut p = pair("d11", &[Defect::LateExpiry]);
    // The round-0 expiry canary's window ends at T0 + 3W; its deadline is T0 + 9W.
    p.rounds_to(9, LOAD_PER_ROUND);
    let mut e = expect(
        &["physical_b"],
        &["comparison", "raw_l_a", "raw_l_b", "physical_a"],
        &[],
    );
    hits(&mut e, &[("expired", "expired-0"), ("live", "live-0")]);
    p.sample("d11-expiry-deadline", Some(e), Vec::new());
    p.retire_all(None);
}

/// Require exactly these physical-probe hits `(group, label)` in a stated expectation (SOL-01).
fn hits(e: &mut J, set: &[(&str, &str)]) {
    if let J::O(fields) = e {
        fields.push((
            "physical_hits".to_owned(),
            J::A(
                set.iter()
                    .map(|(g, l)| J::A(vec![J::s(*g), J::s(*l)]))
                    .collect(),
            ),
        ));
    }
}

#[test]
#[ignore = "Long META042 C7b oracle self-test (design 5.2 defect 12)"]
fn defect_12_a_skipped_abort_only_move_fails_the_physical_probe() {
    // The 3-day class receives only an aborted admission; its windows' frontier moves are skipped, so the dead row
    // stays in the slot past the abort deadline. The catalogs stay equal. SOL-01: every round succeeds, and the hits at
    // the exact abort deadline are exactly that abort-only canary plus the live control (the ordinary due abort canary
    // `aborted-0` absent).
    let mut p = pair("d12", &[Defect::SkipMoves(ABORT_ONLY_MS)]);
    p.abort(ABORT_ONLY_MS, "aborted-only-0");
    p.rounds_to(DEADLINE, LOAD_PER_ROUND);
    let mut e = expect(
        &["physical_b"],
        &["comparison", "raw_l_a", "raw_l_b", "physical_a"],
        &[],
    );
    hits(&mut e, &[("aborted", "aborted-only-0"), ("live", "live-0")]);
    p.sample("d12-abort-deadline", Some(e), Vec::new());
}

#[test]
#[ignore = "Long META042 C7b twin-crash case move.after_T1 (design 5.2) with defects 13 and 15 and R4-S1"]
fn twin_crash_move_after_t1_classifies_with_provenance_and_refuses_defects_13_15() {
    let mut p = pair("crash-move-after-t1", &[]);
    p.attribution(true);
    p.rounds_to(2, LOAD_PER_ROUND);
    p.sample("crash-control", None, Vec::new());
    p.admit(LOAD.0, LOAD_PER_ROUND, None);
    p.crash_both("move.after_T1");
    // After recovery (the run carries the crash claim): logical equality or classified crash zero-fill only, with
    // complete provenance; the interrupted move block's own range in both twins, as each capture bound it (SOL-03,
    // ASTRA-03); and the planted cases on this real sample, each on its exact block with an unplanted control and the
    // stated verdict (SOL-02, ASTRA-07): defect 13, defect 15, the R4-S1 control and its two negatives. Defects 13 and
    // 15 run again on the deadline sample (ASTRA-07, design 5.2).
    let mut e = crash_expect();
    if let J::O(fields) = &mut e {
        fields.push(("interrupted_block".to_owned(), J::B(true)));
    }
    p.sample("crash-recovered", Some(e), vec![("plants", J::B(true))]);
    p.rounds_to(DEADLINE, LOAD_PER_ROUND);
    p.sample(
        "crash-deadline",
        Some(crash_expect()),
        vec![("plants", J::B(true))],
    );
    // Retire-all of a crashed pair, with its claim (SOL-04).
    p.retire_all(Some(expect(&[], &CRASH_OK, &[])));
}

const CRASH_OK: [&str; 6] = [
    "comparison",
    "raw_l_a",
    "raw_l_b",
    "physical_a",
    "physical_b",
    "crash_gate",
];

/// Every check passes, and the requested plants behaved.
fn crash_expect() -> J {
    let mut e = expect(&[], &CRASH_OK, &[]);
    if let J::O(fields) = &mut e {
        fields.push(("plants".to_owned(), J::B(true)));
    }
    e
}

#[test]
#[ignore = "Long META042 C7b twin-crash chain (design 5.3): mappair.after_Q2, then a second crash during its R2"]
fn twin_crash_chain_interrupts_the_first_recovery_at_its_stale_map_completion() {
    // ASTRA-02: C8's second-crash cases. The first crash leaves a stale map pair (after Q2); the recovery that must
    // complete it (R2's stale-map Q3) is itself interrupted: `crash_chain` arms `r2.after_stale_map_q3` before the
    // first post-crash startup runs. Two generations are captured and bound; the second recovery completes; samples
    // after it (and retire-all) carry both generations.
    let mut p = pair("crash-chain-mappair", &[]);
    p.attribution(true);
    p.rounds_to(2, LOAD_PER_ROUND);
    p.admit(LOAD.0, LOAD_PER_ROUND, None);
    p.crash_chain(&[
        ("mappair.after_Q2", CrashOp::Tick),
        ("r2.after_stale_map_q3", CrashOp::Recovery),
    ]);
    assert_eq!(p.run.generations.len(), 2);
    p.sample(
        "chain-recovered",
        Some(expect(&[], &CRASH_OK, &[])),
        Vec::new(),
    );
    p.retire_all(Some(expect(&[], &CRASH_OK, &[])));
}
