//! MR-SOL-07, one engine: recovery of a populated I7 table (`bootstrap_releases`, the fifth mutable). One
//! relationship holds two releases. `live` (P1's, position 1) has no end. `ended` (P0's, position 2) is retained
//! through `END`, its last live millisecond. A rebuild at `END` is interrupted while both are live, and recovery runs
//! one millisecond later. Recovery must restore exactly the live row's bytes and never the ended one, with serving
//! closed until it is done. The twin cases are in `tests/twin_crash.rs`.
use super::super::ack_proxy::{AckProxy, Step};
use super::super::custody::{DAY, H, W};
use super::super::signed_bootstrap::{reader, Signed, END, KEY_ID, RELEASED_AT};
use super::super::*;
use super::{arm, config, durable, mutable_points, superuser, watch_closed_with, Watch};
use sigrelay_relay_postgres::crash::{self, Act};
use sigrelay_relay_postgres::custody::Config;
use std::cell::RefCell;
use std::rc::Rc;

/// `bootstrap_releases` in the durable marker.
const TABLE: i16 = 5;
const PHASE_3: &str = "mutable.bootstrap_releases.phase3";
const PHASE_4: &str = "mutable.bootstrap_releases.phase4";
const PHASE_5: &str = "mutable.bootstrap_releases.phase5";

/// Every row of one table, in full, as text, in byte order.
fn rows(sql: &mut postgres::Client, table: &str) -> Vec<String> {
    let mut all: Vec<String> = sql
        .query(&format!("SELECT x::text FROM {table} x"), &[])
        .unwrap()
        .iter()
        .map(|r| r.get(0))
        .collect();
    all.sort();
    all
}

/// The mutable and the holding table.
#[derive(Clone, PartialEq, Eq)]
struct Stored {
    mutable: Vec<String>,
    holding: Vec<String>,
}

fn stored(sql: &mut postgres::Client) -> Stored {
    Stored {
        mutable: rows(sql, "relay.bootstrap_releases"),
        holding: rows(sql, "relay_maint.h_bootstrap_releases"),
    }
}

/// Both heads and ordinals and every device cursor.
fn coordinates(sql: &mut postgres::Client) -> Vec<String> {
    let mut all = rows(sql, "relay.directions");
    all.extend(rows(sql, "relay.entitlements"));
    all
}

/// A key's bytes on disk in I7's heap and index tuples: the end of the queue, seven bytes of padding (the queue is
/// stored with a one-byte header and the sequence is 8-byte aligned) and the sequence. `seeded` checks that each
/// relation holds its key.
fn key(queue: [u8; 32], seq: i64) -> Vec<u8> {
    let mut k = queue[20..].to_vec();
    k.extend([0; 7]);
    k.extend(seq.to_le_bytes());
    k
}

struct Seeded {
    h: H,
    live: Signed,
    ended: Signed,
    /// `live`'s and `ended`'s stored rows.
    row: [String; 2],
    coordinates: Vec<String>,
    /// The canaries of the ended release: 24 random bytes in its item, and its key in each index.
    canaries: [Vec<u8>; 3],
    /// The session's link of the last recovery. Declared last: `h` ends its sessions before the link closes.
    link: Option<AckProxy>,
}

fn seeded() -> Seeded {
    let mut h = H::new(Config::default(), 0, DAY);
    marker_pages::provision(h.owner.as_mut().unwrap());
    let live = Signed::new();
    let mut ended = Signed::other_side([2, 2], RELEASED_AT);
    // Inside the signature, which the relay stores but does not check.
    let token = scanner::random(24);
    let mut item = std::mem::take(&mut ended.item);
    item[1_700..1_724].copy_from_slice(&token);
    ended.item = suite::sealed(item);
    let mut sql = h.c.sql("postgres");
    let mut tx = sql.transaction().unwrap();
    tx.query_one("SELECT pg_advisory_xact_lock(684614)", &[])
        .unwrap();
    let heads = |tx: &mut postgres::Transaction<'_>, seq: i64| {
        let both = [&QUEUE[..], &MIRROR_QUEUE[..]];
        let n = tx
            .execute(
                "UPDATE relay.directions SET seq=$2 WHERE queue=ANY($1)",
                &[&&both[..], &seq],
            )
            .unwrap();
        assert_eq!(n, 2);
    };
    heads(&mut tx, 1);
    marker_pages::insert_pair(&mut tx, &live, [1, 1], None);
    heads(&mut tx, 2);
    marker_pages::insert_pair(&mut tx, &ended, [2, 2], Some(END));
    // Different heads, ordinals and cursors on the two queues, so a swap shows.
    tx.execute(
        "UPDATE relay.directions SET seq=3,ordinal=1,item=$2,key_id=$3 WHERE queue=$1",
        &[&&QUEUE[..], &&live.digest[..], &&KEY_ID[..]],
    )
    .unwrap();
    tx.execute(
        "UPDATE relay.directions SET item=$2,key_id=$3 WHERE queue=$1",
        &[&&MIRROR_QUEUE[..], &&ended.digest[..], &&[15u8; 32][..]],
    )
    .unwrap();
    let n = tx
        .execute(
            "UPDATE relay.entitlements SET cursor_seq=3,cursor_ordinal=1 WHERE device=$1 AND queue=$2",
            &[&&P_DEVICE[..], &&QUEUE[..]],
        )
        .unwrap();
    assert_eq!(n, 1);
    tx.commit().unwrap();
    drop(sql);
    h.set_clock(END - W as u64);
    h.startup().unwrap();
    let mut sql = h.c.sql("postgres");
    let at = |sql: &mut postgres::Client, seq: i64| -> String {
        sql.query_one(
            "SELECT x::text FROM relay.bootstrap_releases x WHERE seq0=$1",
            &[&seq],
        )
        .unwrap()
        .get(0)
    };
    let row = [at(&mut sql, 1), at(&mut sql, 2)];
    let coordinates = coordinates(&mut sql);
    drop(sql);
    let canaries = [token, key(QUEUE, 2), key(MIRROR_QUEUE, 2)];
    h.update("CHECKPOINT");
    // Positive control: the heap holds all three, and each index its own key.
    for (relation, held) in [
        ("relay.bootstrap_releases", [true, true, true]),
        ("relay.bootstrap_releases_pkey", [false, true, false]),
        ("relay.bootstrap_releases_reverse_key", [false, false, true]),
    ] {
        assert!(
            in_file(&h, relation, &canaries) == held,
            "{relation}: canaries"
        );
    }
    let s = Seeded {
        h,
        live,
        ended,
        row,
        coordinates,
        canaries,
        link: None,
    };
    s.expect_served(&[true, true]);
    s
}

/// Which canaries the relation's main file holds.
fn in_file(h: &H, relation: &str, canaries: &[Vec<u8>; 3]) -> [bool; 3] {
    let path: String =
        h.c.sql("postgres")
            .query_one(
                "SELECT pg_relation_filepath($1::text::regclass)",
                &[&relation],
            )
            .unwrap()
            .get(0);
    let bytes = std::fs::read(h.c.folder.join("data").join(path)).unwrap();
    [0, 1, 2].map(|i: usize| memchr::memmem::find(&bytes, &canaries[i]).is_some())
}

/// One FETCH by the entitled device of each queue.
fn fetch_both(s: &mut Store) -> [Result<Vec<Vec<u8>>, Error>; 2] {
    let receiver = Principal {
        account: P_ACCOUNT,
        device: P_DEVICE,
        generation: 2,
        enrollment: [0; 16],
    };
    [(receiver, QUEUE), (reader::peer(), MIRROR_QUEUE)].map(|(principal, queue)| {
        s.execute(Input::Fetch(Read {
            principal,
            queue,
            after: 0,
            limit: 64,
        }))
    })
}

impl Seeded {
    fn both(&self) -> Vec<String> {
        let mut both = self.row.to_vec();
        both.sort();
        both
    }
    fn only_live(&self) -> Vec<String> {
        vec![self.row[0].clone()]
    }
    /// `[live, ended]`: which release both queues serve now, byte for byte with its companion.
    fn expect_served(&self, served: &[bool; 2]) {
        let mut store = self.h.serving();
        let out = fetch_both(&mut store);
        for (side, page) in out.into_iter().enumerate() {
            let page = page.unwrap();
            let expected: Vec<&Signed> = [&self.live, &self.ended]
                .into_iter()
                .zip(served)
                .filter_map(|(r, on)| on.then_some(r))
                .collect();
            assert_eq!(page.len(), 1 + 3 * expected.len(), "queue {side}");
            for (group, release) in page[1..].chunks(3).zip(expected) {
                assert!(group[1] == release.markers[side], "queue {side}: marker");
                assert!(group[2] == release.item, "queue {side}: companion");
            }
        }
    }
    fn stored(&self) -> Stored {
        stored(&mut self.h.c.sql("postgres"))
    }
    /// Serving is closed and answers nothing.
    fn expect_closed(&self, serving: &mut Store) {
        assert!(!self.h.m.gate().is_open());
        assert!(fetch_both(serving).iter().all(Result::is_err));
        assert!(self.h.try_serving().is_err());
    }
    /// The round at `END` crashes the engine at `point`. The engine restarts, maintenance does not.
    fn crash_round(&mut self, point: &'static str) {
        self.h.set_clock(END);
        let mut serving = self.h.serving();
        let w = arm(&self.h, point);
        assert!(self.h.tick().is_err(), "the crashed round failed");
        crash::set_hook(None);
        assert!(w.fired.get(), "{point} not reached");
        self.expect_closed(&mut serving);
        drop(serving);
        self.h.owner = None;
        self.h.c.control("restart");
    }
    /// The recovery startup at the current clock crashes the engine at `point`.
    fn crash_recovery(&mut self, point: &'static str) -> Vec<&'static str> {
        self.h.m = Maintenance::with_config(config());
        let w = arm(&self.h, point);
        assert!(self.h.startup().is_err(), "the recovery crashed");
        crash::set_hook(None);
        assert!(w.fired.get(), "{point} not reached");
        assert!(!self.h.m.gate().is_open());
        self.h.owner = None;
        self.h.c.control("restart");
        mutable_points(&w)
    }
    /// The round at `END` fails at `point` without an engine restart, and every retry fails before its phase.
    fn fail_round(&mut self, point: &'static str) {
        self.h.set_clock(END);
        let mut serving = self.h.serving();
        let fired = Rc::new(std::cell::Cell::new(false));
        let seen = fired.clone();
        crash::set_hook(Some(Box::new(move |p| {
            if p == point {
                seen.set(true);
                Act::Fail
            } else if p == "burn.after" && seen.get() {
                Act::Fail
            } else {
                Act::Go
            }
        })));
        let tick = self.h.tick();
        crash::set_hook(None);
        assert!(tick.is_err() && fired.get(), "{point} not reached");
        assert!(fetch_both(&mut serving).iter().all(Result::is_err));
    }
    /// The recovered state after the ended release's deadline: one live row, its exact bytes, nothing in holding,
    /// the heads, ordinals and cursors unchanged, and after the next round no canary left in the cluster.
    fn expect_recovered(mut self) {
        assert!(self.h.m.healthy());
        assert_eq!(durable(&self.h).marker, (0, 0));
        let now = self.stored();
        assert!(now.mutable == self.only_live(), "the mutable table");
        assert!(now.holding.is_empty(), "the holding table");
        assert!(
            coordinates(&mut self.h.c.sql("postgres")) == self.coordinates,
            "a head, ordinal or cursor changed"
        );
        self.expect_served(&[true, false]);
        // The scan cannot name a short piece of a canary in the log, so the segments up to here must go as well.
        let last = scanner::log_now(&mut self.h.c.sql("postgres"));
        self.h.set_clock(END + 1 + W as u64);
        self.h.tick().unwrap();
        self.h.update("CHECKPOINT");
        assert!(scanner::log_is_newer(&self.h.c.folder, &last));
        let mut tokens = self.canaries.to_vec();
        tokens.push(key(QUEUE, 1));
        let hits = scanner::scan(&self.h.c.folder, &tokens);
        assert!(hits[3] > 0, "the live key is the positive control");
        assert_eq!(hits[..3], [0, 0, 0], "bytes of the ended release remain");
    }
    /// A new maintenance process recovers at the current clock and must succeed, with serving closed throughout. Its
    /// session is recorded: on success phase 4 copied as many rows as it counted, and a failure is reported with the
    /// state it left, so that phase 4 refused by its count and any other failure read differently.
    fn recover(&mut self, mut observe: Box<dyn FnMut(&'static str)>) -> Watch {
        self.h.owner = None;
        let receipt = std::fs::read_to_string(self.h.c.folder.join("recovery-r3-r4.json")).unwrap();
        assert!(receipt.contains("\"r3_files\""), "{receipt}");
        self.h.m = Maintenance::with_config(config());
        let link = AckProxy::recording(&self.h.c);
        self.h.owner = Some(owner_through(&self.h, &link));
        let note = link.noter();
        let observe = Box::new(move |p: &'static str| {
            note(p);
            observe(p);
        });
        let w = watch_closed_with(self.h.m.gate().clone(), observe);
        let recovered = self.h.startup();
        crash::set_hook(None);
        let steps = link.steps();
        self.link = Some(link);
        let copies = phase_4_counts(&steps);
        if let Err(e) = recovered {
            let marker = durable(&self.h).marker;
            let points = w.seen.borrow().clone();
            let now = self.stored();
            // Every attempt ended at its count, the session lives, and the durable state is still phase 3's. Not told
            // apart: a fault in production that skips the count's check and fails before its next statement.
            let authority =
                marker == (TABLE, 3) && now.mutable.is_empty() && now.holding == self.both();
            let counts =
                refused_by_count(&steps).filter(|_| authority && !self.h.m.reconcile_required());
            assert!(
                counts.is_none(),
                "recovery refused phase 4 by its count: marker still at phase 3, nothing copied; \
                 copied, stored and counted in each of {ATTEMPTS} attempts: {:?} ({e:?})",
                counts.unwrap_or_default()
            );
            let errors: Vec<&String> = steps
                .iter()
                .filter_map(|s| match s {
                    Step::Failed(code) => Some(code),
                    _ => None,
                })
                .collect();
            panic!(
                "recovery failed elsewhere: {e:?}, step {:?}, marker {marker:?}, {points:?}, \
                 {errors:?}, copied, stored and counted: {copies:?}",
                self.h.m.failed_step()
            );
        }
        assert!(!w.open_after.get(), "serving opened before R5 succeeded");
        let copies = copies.expect("every phase 4 copy and its count finished");
        assert!(
            !copies.is_empty() && copies.iter().all(|c| c.0[0] == c.0[1] && !c.1),
            "a phase 4 copy and its count differ: {copies:?}"
        );
        assert!(self.h.m.healthy());
        assert!(self.h.m.layout_report().is_some_and(|r| r.clean()));
        w
    }
    /// Recovery at `END + 1`. Returns the first mutable points it passed and what phase 4 of I7 found, at each pass.
    fn recover_after_the_end(&mut self) -> (Vec<&'static str>, Vec<Stored>) {
        self.h.set_clock(END + 1);
        let (seen, observe) = at_phase_4(&self.h);
        let w = self.recover(observe);
        let found = seen.borrow().clone();
        (mutable_points(&w), found)
    }
}

/// The maintenance session through `link`.
fn owner_through(h: &H, link: &AckProxy) -> Store {
    let clock = h.clock.clone();
    let mut owner = Store::connect(link.dir(), h.c.port, "postgres", "relay_maintenance").unwrap();
    owner.set_test_clock(Arc::new(move || clock.load(Ordering::SeqCst)));
    owner
}

/// Phase 4's copy and count of I7, without and with the recovery's condition. A red may add to the condition's end.
const COPY: &str =
    "INSERT INTO relay.bootstrap_releases SELECT * FROM relay_maint.h_bootstrap_releases";
const COUNT: &str = "SELECT (SELECT count(*) FROM relay.bootstrap_releases),(SELECT count(*) FROM \
                     relay_maint.h_bootstrap_releases";
const LIVE: &str = " WHERE retain_through IS NULL OR retain_through >= $1";

/// How often one recovery runs the resumed block: the first time and `MARKER_RETRIES` (maintenance, `attempt.rs`).
const ATTEMPTS: usize = 3;

fn is_sent(step: &Step, start: &str) -> bool {
    matches!(step, Step::Sent(text) if text.starts_with(start))
}

/// `[copied, stored, counted]` of the copy at the start of `steps`, and the steps after its count: the copy's tag, then
/// the rows of the mutable table and the rows the count expects there. `None` if the copy or the count did not finish
/// (a failed statement, for example one past its time), or if anything came between them.
fn copy_counts(steps: &[Step]) -> Option<([i64; 3], &[Step])> {
    let [_, Step::Done(copy), Step::Sent(_), Step::Row(row), Step::Done(_), rest @ ..] = steps
    else {
        return None;
    };
    let copied = copy.strip_prefix("INSERT 0 ")?.parse().ok()?;
    let [stored, counted] = row[..] else {
        return None;
    };
    is_sent(&steps[2], COUNT).then_some(([copied, stored, counted], rest))
}

/// Whether the step asks for a rollback, however it is spelled.
fn asks_rollback(step: &Step) -> bool {
    matches!(step, Step::Sent(text) if text.trim_end_matches(';').eq_ignore_ascii_case("ROLLBACK"))
}

/// Every phase 4 of I7 in a session's steps, as its counts and whether a rollback followed; `None` if one did not
/// finish.
fn phase_4_counts(steps: &[Step]) -> Option<Vec<([i64; 3], bool)>> {
    (0..steps.len())
        .filter(|i| is_sent(&steps[*i], COPY))
        .map(|i| {
            let (counts, rest) = copy_counts(&steps[i..])?;
            Some((counts, rest.first().is_none_or(asks_rollback)))
        })
        .collect()
}

/// One attempt at the resumed phase 4: `block` is everything from its burn to the next burn. Its counts, if exactly the
/// count refused it: no point before the block's end (so no phase committed), no failed statement, one copy with the
/// recovery's condition, a count of it that does not fit, and then at once a `ROLLBACK` that the server finished.
fn refused_attempt(block: &[Step]) -> Option<[i64; 3]> {
    let end = block.iter().position(|s| matches!(s, Step::At(_)))?;
    let failed = block.iter().any(|s| matches!(s, Step::Failed(_)));
    if failed || block[end] != Step::At("block.before_catalog_vacuum") {
        return None;
    }
    let body = &block[..end];
    let copies: Vec<usize> = (0..end).filter(|i| is_sent(&body[*i], COPY)).collect();
    let [at] = copies[..] else {
        return None;
    };
    let (counts, rest) = copy_counts(&body[at..])?;
    let [copied, stored, counted] = counts;
    let filtered = is_sent(&body[at], &format!("{COPY}{LIVE}"))
        && is_sent(&body[at + 2], &format!("{COUNT}{LIVE}"));
    // The server's own answer to the rollback must be the next one.
    let (back, after) = rest.split_first()?;
    let reply = after.iter().find(|s| !matches!(s, Step::Sent(_)));
    let rolled_back = asks_rollback(back) && reply == Some(&Step::Done("ROLLBACK".into()));
    let differ = stored != counted || copied != stored;
    (filtered && rolled_back && differ).then_some(counts)
}

/// The counts that refused every attempt of a recovery, the same each time. Burns delimit the attempts, not their
/// copies: the first burn of a recovery is the resumed block's and its retries follow at once. So an attempt that failed
/// before its copy, or even before its burn, is missing here, and then the recovery was not refused by the count.
fn refused_by_count(steps: &[Step]) -> Option<[i64; 3]> {
    let blocks: Vec<&[Step]> = steps
        .split(|s| *s == Step::At("burn.after"))
        .skip(1)
        .collect();
    let attempts = blocks.get(..ATTEMPTS)?;
    let first = refused_attempt(attempts[0])?;
    let same = attempts.iter().all(|b| refused_attempt(b) == Some(first));
    same.then_some(first)
}

#[test]
fn only_a_finished_count_that_differs_is_a_refusal_by_the_count() {
    let sent = |text: &str| Step::Sent(text.to_owned());
    let done = |tag: &str| Step::Done(tag.to_owned());
    let late = || Step::Failed("57014".into());
    let end = || Step::At("block.before_catalog_vacuum");
    // A block from its burn up to the next one; `body` runs inside the transaction.
    let block = |body: Vec<Step>| {
        let head = vec![Step::At("burn.after"), sent("BEGIN"), done("BEGIN")];
        [head, body, vec![end(), sent("VACUUM"), done("VACUUM")]].concat()
    };
    let lock = || vec![sent("LOCK TABLE pair"), done("LOCK TABLE")];
    let copy = || sent(&format!("{COPY}{LIVE}"));
    // Both finish. `counted` is what the count expects; `copied` what the copy and the table have.
    let counts = |copied: i64, counted: i64| {
        let count = sent(&format!("{COUNT}{LIVE} OR true"));
        let row = Step::Row(vec![copied, counted]);
        let copied = done(&format!("INSERT 0 {copied}"));
        [lock(), vec![copy(), copied, count, row, done("SELECT 1")]].concat()
    };
    let back = || vec![sent("ROLLBACK"), done("ROLLBACK")];
    // An attempt whose count differs and whose transaction then ends so.
    let ends = |tail: Vec<Step>| block([counts(1, 2), tail].concat());
    let pass = || ends(back());
    // A copy of it with one step replaced.
    let with = |at: usize, step: Step| {
        let mut steps = pass();
        steps[at] = step;
        steps
    };
    let result = |attempts: &[Vec<Step>]| refused_by_count(&attempts.concat());
    let other = || block(vec![sent("SELECT canon"), done("SELECT 1")]);
    let all = Some([1, 1, 2]);
    assert_eq!(result(&[pass(), pass(), pass()]), all);
    assert_eq!(result(&[pass(), pass(), pass(), other()]), all);
    // Another spelling of the statement, and the next request sent before its reply.
    let spelled = ends(vec![sent("rollback;"), done("ROLLBACK")]);
    let early = ends(vec![sent("ROLLBACK"), sent("N"), done("ROLLBACK")]);
    assert_eq!(result(&[pass(), spelled, early]), all);
    // Only the copy's own number differs.
    let mut short = with(6, done("INSERT 0 0"));
    short[8] = Step::Row(vec![1, 1]);
    assert_eq!(result(&vec![short; ATTEMPTS]), Some([0, 1, 1]));
    // Anything else in any one attempt. With "no burn" the attempt is missing, and the next block takes its place.
    let timeout = |body: Vec<Step>| block([body, vec![late()], back()].concat());
    let in_count = vec![copy(), done("INSERT 0 1"), sent(COUNT)];
    let rejected = [
        ("at the burn", vec![Step::At("burn.after"), late()]),
        ("no end", vec![Step::At("burn.after"), sent("BEGIN")]),
        ("at the lock", timeout(vec![sent("LOCK TABLE pair")])),
        ("in the copy", timeout([lock(), vec![copy()]].concat())),
        ("in the count", timeout([lock(), in_count].concat())),
        ("in the rollback", ends(vec![sent("ROLLBACK"), late()])),
        ("after the rollback", with(14, late())),
        ("no answer to the rollback", ends(vec![sent("ROLLBACK")])),
        ("nothing after the count", ends(vec![])),
        ("a commit", ends(vec![sent("COMMIT"), done("ROLLBACK")])),
        ("the marker", with(10, sent("UPDATE relay_maint.round_a"))),
        ("a phase", ends([back(), vec![Step::At(PHASE_4)]].concat())),
        ("no condition", with(5, sent(COPY))),
        (
            "two copies",
            block([counts(1, 2), counts(1, 2), back()].concat()),
        ),
        ("numbers that fit", block([counts(2, 2), back()].concat())),
        ("other numbers", block([counts(1, 3), back()].concat())),
        ("another block", other()),
        ("no burn", Vec::new()),
    ];
    for (what, steps) in rejected {
        for i in 0..ATTEMPTS {
            let mut attempts = vec![pass(); ATTEMPTS];
            attempts[i] = steps.clone();
            attempts.push(other());
            assert_eq!(result(&attempts), None, "{what}, attempt {i}");
        }
    }
    assert_eq!(result(&[]), None);
}

type Found = Rc<RefCell<Vec<Stored>>>;

/// Record both tables at every pass of I7 phase 4 (right after its commit).
fn at_phase_4(h: &H) -> (Found, Box<dyn FnMut(&'static str)>) {
    let seen = Found::default();
    let out = seen.clone();
    let connect = superuser(&h.c);
    let observe: Box<dyn FnMut(&'static str)> = Box::new(move |p: &'static str| {
        if p == PHASE_4 {
            out.borrow_mut().push(stored(&mut connect()));
        }
    });
    (seen, observe)
}

/// The engine crashes after I7 phase `phase` at `END`; recovery runs at `END + 1`.
fn phase_case(phase: i16) {
    let mut s = seeded();
    let (both, none) = (s.both(), Vec::new());
    s.crash_round(
        crash::POINTS
            .iter()
            .copied()
            .find(|p| *p == format!("mutable.bootstrap_releases.phase{phase}"))
            .unwrap(),
    );
    let marker = if phase == 5 { (0, 0) } else { (TABLE, phase) };
    assert_eq!(durable(&s.h).marker, marker);
    let (mutable, holding) = match phase {
        1 | 5 => (both, none),
        2 | 4 => (both.clone(), both),
        _ => (none, both),
    };
    assert!(
        s.stored() == Stored { mutable, holding },
        "the tables after phase {phase}"
    );
    let (points, found) = s.recover_after_the_end();
    let next = if phase == 5 {
        "mutable.devices.phase1".to_owned()
    } else {
        format!("mutable.bootstrap_releases.phase{}", phase + 1)
    };
    assert_eq!(points[0], next, "the marker resumes exactly");
    // Crashes after phases 1 to 3 pass phase 4 twice: the resume, then the round's own rebuild.
    assert_eq!(found.len(), if phase <= 3 { 2 } else { 1 });
    assert!(
        found.iter().all(|f| f.mutable == s.only_live()),
        "phase 4 restored an ended release or lost the live one"
    );
    // At the resume holding still has what phase 2 copied before the deadline.
    let held = if phase == 2 || phase == 3 {
        s.both()
    } else {
        s.only_live()
    };
    assert!(found[0].holding == held, "the holding table at phase 4");
    s.expect_recovered();
}

#[test]
fn crash_after_release_phase_1_recovers_only_the_live_pair() {
    phase_case(1);
}
#[test]
fn crash_after_release_phase_2_recovers_only_the_live_pair() {
    phase_case(2);
}
#[test]
fn crash_after_release_phase_3_recovers_only_the_live_pair() {
    phase_case(3);
}
#[test]
fn crash_after_release_phase_4_recovers_only_the_live_pair() {
    phase_case(4);
}
#[test]
fn crash_after_release_phase_5_recovers_only_the_live_pair() {
    phase_case(5);
}

#[test]
fn the_last_live_millisecond_recovers_both_pairs_from_holding() {
    // Control for the cases above: the same crash after phase 3, but recovery runs at `END` itself.
    let mut s = seeded();
    s.crash_round(PHASE_3);
    let (seen, observe) = at_phase_4(&s.h);
    s.recover(observe);
    let found = seen.borrow().clone();
    assert!(found.len() == 2 && found.iter().all(|f| f.mutable == s.both()));
    let now = s.stored();
    assert!(now.mutable == s.both() && now.holding.is_empty());
    s.expect_served(&[true, true]);
    assert!(coordinates(&mut s.h.c.sql("postgres")) == s.coordinates);
}

#[test]
fn a_second_crash_before_phase_4_keeps_holding_authoritative() {
    // After phase 3 only holding has the rows. The recovery at `END` crashes at its first burn, before phase 4, so
    // the next one must still resume at phase 4, with its own later cut.
    let mut s = seeded();
    s.crash_round(PHASE_3);
    let points = s.crash_recovery("burn.after");
    assert!(points.is_empty(), "no phase ran before the second crash");
    assert_eq!(durable(&s.h).marker, (TABLE, 3));
    let now = s.stored();
    assert!(now.mutable.is_empty() && now.holding == s.both());
    let (points, found) = s.recover_after_the_end();
    assert_eq!(points[..2], [PHASE_4, PHASE_5]);
    assert!(found[0].mutable == s.only_live() && found[0].holding == s.both());
    s.expect_recovered();
}

#[test]
fn a_second_crash_after_phase_4_never_copies_the_ended_pair_again() {
    // The first recovery restores both rows, both live at its cut, and crashes right after phase 4. The next one
    // runs after the end: the sweep removes the ended row and the resume starts at phase 5.
    let mut s = seeded();
    s.crash_round(PHASE_3);
    assert_eq!(s.crash_recovery(PHASE_4), [PHASE_4]);
    assert_eq!(durable(&s.h).marker, (TABLE, 4));
    let now = s.stored();
    assert!(now.mutable == s.both() && now.holding == s.both());
    let (points, found) = s.recover_after_the_end();
    assert_eq!(points[..2], [PHASE_5, "mutable.devices.phase1"]);
    assert!(found.iter().all(|f| f.mutable == s.only_live()));
    s.expect_recovered();
}

#[test]
fn one_recovery_attempt_keeps_one_cut_across_a_retry() {
    // Recovery starts at `END`, when both rows are live, and fails after phase 3 while the clock passes `END`. Its
    // immediate retry runs phase 4 with the attempt's own cut, so the copy and the count both still include the
    // ended row. Serving already hides it, and the next round's sweep removes it.
    let mut s = seeded();
    s.fail_round("mutable.bootstrap_releases.phase2");
    assert_eq!(durable(&s.h).marker, (TABLE, 2));
    let (seen, mut observe) = at_phase_4(&s.h);
    let (clock, gate) = (s.h.clock.clone(), s.h.m.gate().clone());
    let failed = Rc::new(std::cell::Cell::new(false));
    let (once, open) = (failed.clone(), Rc::new(std::cell::Cell::new(false)));
    let opened = open.clone();
    crash::set_hook(Some(Box::new(move |p| {
        opened.set(opened.get() || gate.is_open());
        observe(p);
        if p == PHASE_3 && !once.replace(true) {
            clock.store(END + 1, Ordering::SeqCst);
            return Act::Fail;
        }
        Act::Go
    })));
    let started = s.h.startup();
    crash::set_hook(None);
    started.unwrap();
    assert!(failed.get() && !open.get());
    assert!(
        seen.borrow()[0].mutable == s.both(),
        "the retry used another cut"
    );
    s.expect_served(&[true, false]);
    s.h.set_clock(END + 1 + W as u64);
    s.h.tick().unwrap();
    assert!(s.stored().mutable == s.only_live());
}

#[test]
fn a_failed_count_at_phase_4_commits_nothing_and_holding_stays_authoritative() {
    // Seeded fault: one row that holding does not have is in the empty mutable table. The copy itself succeeds, so
    // only the count can refuse it. Every retry refuses too, and nothing commits.
    let mut s = seeded();
    s.fail_round(PHASE_3);
    assert_eq!(durable(&s.h).marker, (TABLE, 3));
    s.h.update(
        "INSERT INTO relay.bootstrap_releases SELECT queue0,seq0+100,marker0,queue1,seq1+100,marker1,item,\
         released_at,retain_through FROM relay_maint.h_bootstrap_releases WHERE seq0=1",
    );
    let foreign = s.stored().mutable;
    assert_eq!(foreign.len(), 1);
    let w = watch_closed_with(s.h.m.gate().clone(), Box::new(|_| ()));
    let refused = s.h.startup();
    crash::set_hook(None);
    assert!(refused.is_err() && !w.open_after.get());
    assert!(
        w.seen.borrow().contains(&"burn.after"),
        "recovery reached the phase"
    );
    assert!(mutable_points(&w).is_empty(), "a miscounted copy committed");
    assert_eq!(durable(&s.h).marker, (TABLE, 3));
    let now = s.stored();
    assert!(now.mutable == foreign && now.holding == s.both());
    assert!(!s.h.m.healthy() && s.h.try_serving().is_err());
    // Control: without the foreign row the same holding rows recover, filtered at the new cut.
    s.h.update("DELETE FROM relay.bootstrap_releases");
    s.h.set_clock(END + 1);
    let (seen, observe) = at_phase_4(&s.h);
    let w = watch_closed_with(s.h.m.gate().clone(), observe);
    let recovered = s.h.startup();
    crash::set_hook(None);
    recovered.unwrap();
    assert!(!w.open_after.get());
    assert_eq!(mutable_points(&w)[..2], [PHASE_4, PHASE_5]);
    assert!(seen.borrow()[0].mutable == s.only_live());
    s.expect_recovered();
}

/// Phase 4's COMMIT in a recovery at `END` is reported as failed: `committed` if it really took effect and only its
/// acknowledgement was lost, otherwise its backend ends before it. The next recovery must follow the durable marker.
fn unknown_commit(committed: bool) {
    let mut s = seeded();
    s.fail_round(PHASE_3);
    assert_eq!(durable(&s.h).marker, (TABLE, 3));
    let proxy = Rc::new(AckProxy::start(&s.h.c));
    s.h.owner = Some(owner_through(&s.h, &proxy));
    let connect = superuser(&s.h.c);
    let (link, fired) = (proxy.clone(), Rc::new(std::cell::Cell::new(false)));
    let once = fired.clone();
    // The first burn of this recovery is the resumed block's, and its next COMMIT is phase 4's.
    crash::set_hook(Some(Box::new(move |p| {
        if p == "burn.after" && !once.replace(true) {
            if committed {
                link.arm();
            } else {
                connect()
                    .execute(
                        "SELECT pg_terminate_backend(pid,5000) FROM pg_stat_activity \
                         WHERE usename='relay_maintenance'",
                        &[],
                    )
                    .unwrap();
            }
        }
        Act::Go
    })));
    let started = s.h.startup();
    crash::set_hook(None);
    assert!(started.is_err() && fired.get());
    assert_eq!(proxy.withheld(), committed);
    assert!(!s.h.m.gate().is_open() && s.h.m.reconcile_required());
    assert!(
        s.h.tick().is_err(),
        "no round without reading the durable state"
    );
    s.h.owner = None;
    drop(proxy);
    let phase = if committed { 4 } else { 3 };
    assert_eq!(durable(&s.h).marker, (TABLE, phase), "what really happened");
    let now = s.stored();
    let mutable = if committed { s.both() } else { Vec::new() };
    assert!(now.mutable == mutable && now.holding == s.both());
    // The same maintenance, whose memory may say otherwise, recovers after the end.
    s.h.set_clock(END + 1);
    let (seen, observe) = at_phase_4(&s.h);
    let w = watch_closed_with(s.h.m.gate().clone(), observe);
    let recovered = s.h.startup();
    crash::set_hook(None);
    recovered.unwrap();
    assert!(!w.open_after.get());
    let first = if committed { PHASE_5 } else { PHASE_4 };
    assert_eq!(mutable_points(&w)[0], first);
    assert!(seen.borrow().iter().all(|f| f.mutable == s.only_live()));
    s.expect_recovered();
}

#[test]
fn a_lost_acknowledgement_of_phase_4_resumes_at_phase_5() {
    unknown_commit(true);
}
#[test]
fn a_commit_of_phase_4_that_never_happened_resumes_at_phase_4() {
    unknown_commit(false);
}

/// One two-page log segment, otherwise zero: its number, its first bytes, its last ones, and the first page's last and
/// the second page's first ones.
type Segment<'a> = (u32, &'a [u8], &'a [u8], [&'a [u8]; 2]);
const NONE: [&[u8]; 2] = [&[], &[]];

/// A cluster folder with only this log.
fn write_log(folder: &std::path::Path, segments: &[Segment<'_>]) {
    let log = folder.join("data/pg_wal");
    let _ = std::fs::remove_dir_all(&log);
    std::fs::create_dir_all(&log).unwrap();
    std::fs::write(folder.join("server.log"), []).unwrap();
    for (number, first, last, [page, next]) in segments {
        let mut bytes = vec![0; 16_384];
        // The two page headers have 40 and 24 bytes.
        for (at, part) in [
            (40, *first),
            (16_384 - last.len(), *last),
            (8_192 - page.len(), *page),
            (8_192 + 24, *next),
        ] {
            bytes[at..at + part.len()].copy_from_slice(part);
        }
        std::fs::write(log.join(format!("0000000100000000{number:08X}")), bytes).unwrap();
    }
}

#[test]
fn a_canary_cut_by_a_log_segment_boundary_is_found() {
    let canary = scanner::random(24);
    let folder = std::env::temp_dir().join(format!("sr-cut-{}", std::process::id()));
    let tokens = [canary.clone()];
    let hits = |segments: &[Segment<'_>]| {
        write_log(&folder, segments);
        let all = scanner::scan(&folder, &tokens);
        assert_eq!(all, scanner::scan_wal(&folder, &tokens));
        all[0]
    };
    let none: &[u8] = &[];
    for n in 1..24 {
        let (left, right) = canary.split_at(n);
        let long = usize::from(n >= 12) + usize::from(n <= 12);
        let cut = [(3, none, left, NONE), (4, right, none, NONE)];
        assert_eq!(hits(&cut), 1, "cut after {n} bytes");
        // Only one part is left: half of the canary is enough.
        assert_eq!(hits(&cut[..1]), usize::from(n >= 12), "left part, {n}");
        assert_eq!(hits(&cut[1..]), usize::from(n <= 12), "right part, {n}");
        // Not adjacent: a segment is missing between them, or each part is at the outer edge.
        let apart = [(3, none, left, NONE), (5, right, none, NONE)];
        assert_eq!(hits(&apart), long, "a gap, {n}");
        let outer = [(3, right, none, NONE), (4, none, left, NONE)];
        assert_eq!(hits(&outer), long, "the outer edges, {n}");
        // Control: inside one segment, across its two pages.
        assert_eq!(hits(&[(3, none, none, [left, right])]), 1, "pages, {n}");
    }
    assert_eq!(hits(&[(3, &canary[..], none, NONE)]), 1);
    assert_eq!(hits(&[(3, none, none, NONE), (4, none, none, NONE)]), 0);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_log_segment_that_should_be_gone_is_found() {
    let folder = std::env::temp_dir().join(format!("sr-age-{}", std::process::id()));
    let none: &[u8] = &[];
    write_log(&folder, &[(3, none, none, NONE), (4, none, none, NONE)]);
    let newer = |n: u32| scanner::log_is_newer(&folder, &format!("0000000100000000{n:08X}"));
    assert_eq!([2, 3, 4].map(newer), [true, false, false]);
    write_log(&folder, &[]);
    assert!(!newer(2), "no segment at all");
    std::fs::remove_dir_all(&folder).unwrap();
}
