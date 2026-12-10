//! The round record in service (catalog design 3.6; accepted 2.1): the mutable-rebuild phase transactions with their
//! durable marker, the record-pair rebuild Q1-Q3, the miss write and the final record transaction. Every record
//! write is an `UPDATE … WHERE gen = g` on the authoritative table under the pair locks, exactly one row; never an
//! INSERT except Q2's copy at `gen + 1`.
use super::*;
use crate::custody::{guarded, Authority};
use crate::round::clock::{BaselineUpdate, Boot, Misses, Stamp};
use crate::round::marker::{self, Effect, Marker};

const PAIR_LOCK: &str = crate::sql::reg::PAIR_LOCK;

/// The authoritative record as maintenance holds it in memory (read at startup, followed after every commit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Anchor {
    pub authority: Authority,
    pub seq: i64,
    /// The anchor `covered_through` (the last successful round's cut).
    pub cov: Stamp,
    /// The durable relay-time baseline.
    pub hw: Stamp,
    pub clock_anomalies: i64,
    pub missed: i64,
    pub missed_seq: i64,
    pub exp_cov_t: i64,
    pub marker: Marker,
    /// The anchor round's XID boundary `L` (accepted 2.1, 2.5; written by the final transaction from C5b).
    pub cov_xid_b: u64,
}

fn boot(bytes: &[u8]) -> Result<Boot, Error> {
    Ok(Boot(bytes.try_into().map_err(rejected)?))
}

impl Anchor {
    pub(crate) fn from_record(
        r: &pool::startup::Record,
        authority: Authority,
    ) -> Result<Anchor, Error> {
        let [cov_e, cov_w, cov_t] = r.cov;
        let [hw_e, hw_w, hw_t] = r.hw;
        Ok(Anchor {
            authority,
            seq: r.seq,
            cov: Stamp {
                e_ms: cov_e,
                boot: boot(&r.cov_boot)?,
                w_ms: cov_w,
                t_ms: cov_t,
            },
            hw: Stamp {
                e_ms: hw_e,
                boot: boot(&r.hw_boot)?,
                w_ms: hw_w,
                t_ms: hw_t,
            },
            clock_anomalies: r.clock_anomalies,
            missed: r.missed,
            missed_seq: r.missed_seq,
            exp_cov_t: r.exp_cov_t,
            marker: marker::decode(r.marker.0, r.marker.1).map_err(rejected)?,
            cov_xid_b: u64::try_from(r.cov_xid_b).map_err(rejected)?,
        })
    }
    pub(crate) fn misses(&self) -> Misses {
        Misses {
            seq: self.seq,
            missed: self.missed,
            missed_seq: self.missed_seq,
        }
    }
}

fn pick(b: bool, a_text: &'static str, b_text: &'static str) -> &'static str {
    if b {
        b_text
    } else {
        a_text
    }
}

fn round_table(b: bool) -> &'static str {
    pick(b, "relay_maint.round_a", "relay_maint.round_b")
}

/// The marker UPDATE of one phase, in the phase's own transaction: exactly one row.
fn write_marker(
    tx: &mut Transaction<'_>,
    a: Authority,
    table: usize,
    phase: u8,
) -> Result<(), Error> {
    let (t, p) = marker::encode(table, phase).map_err(rejected)?;
    let text = pick(
        a.b,
        crate::sql::reg::RECORD_MARKER_A,
        crate::sql::reg::RECORD_MARKER_B,
    );
    if tx.exec(text, &[&a.gen, &t, &p]).map_err(rejected)? != 1 {
        return Err(Error::Rejected);
    }
    Ok(())
}

/// One phase transaction of the rebuild of mutable table `table` (an index into `crate::REWRITE`), with its marker
/// committed atomically (design 3.6): 1 and 5 guarded TRUNCATE of the holding table, 2 copy M → H, 3 guarded TRUNCATE
/// of M, 4 copy H → M; the copies carry the row-count check. Replay and I7 phase 4 during recovery copy only rows
/// live at the recovery cutoff. On commit the in-memory marker follows.
pub(crate) fn phase(
    c: &mut Client,
    anchor: &mut Anchor,
    table: usize,
    phase: u8,
    recovery_cutoff: Option<i64>,
) -> Result<(), Error> {
    let name = *REWRITE.get(table).ok_or(Error::Rejected)?;
    let mutable = format!("relay.{name}");
    let holding = format!("relay_maint.h_{name}");
    let a = anchor.authority;
    match marker::effect(phase).map_err(rejected)? {
        Effect::TruncateHolding => {
            guarded::truncate(c, &holding, |tx| write_marker(tx, a, table, phase))?
        }
        Effect::TruncateMutable => {
            guarded::truncate(c, &mutable, |tx| write_marker(tx, a, table, phase))?
        }
        Effect::CopyToHolding | Effect::CopyToMutable => {
            let to_holding = phase == 2;
            let mut tx = c.transaction().map_err(rejected)?;
            tx.run(PAIR_LOCK).map_err(rejected)?;
            use crate::sql::reg;
            let filtered = match (phase, recovery_cutoff, name) {
                (4, Some(cut), "replay") => {
                    Some((cut, reg::REPLAY_RECOVERY_COPY, reg::REPLAY_RECOVERY_COUNTS))
                }
                (4, Some(cut), "bootstrap_releases") => Some((
                    cut,
                    reg::BOOTSTRAP_RECOVERY_COPY,
                    reg::BOOTSTRAP_RECOVERY_COUNTS,
                )),
                _ => None,
            };
            let (copied, counts) = if let Some((cut, copy, count)) = filtered {
                let copied = tx.exec(copy, &[&cut]).map_err(rejected)?;
                (copied, tx.row(count, &[&cut]))
            } else {
                let copied = tx
                    .exec(sql::phase_copy(name, to_holding)?, &[])
                    .map_err(rejected)?;
                (copied, tx.row(sql::phase_counts(name)?, &[]))
            };
            let r = counts.map_err(rejected)?;
            let (m, h): (i64, i64) = (r.get(0), r.get(1));
            #[cfg(feature = "test-hooks")]
            let copied = if name == "replay"
                && phase == 4
                && recovery_cutoff.is_some()
                && crate::crash::point("fault.replay_recovery_counts").is_err()
            {
                // Simulate an INSERT reporting one fewer row without changing the
                // SQL copy or skipping the production count check.
                copied.saturating_sub(1)
            } else {
                copied
            };
            if m != h || i64::try_from(copied).ok() != Some(m) {
                return Err(Error::Rejected);
            }
            write_marker(&mut tx, a, table, phase)?;
            tx.commit().map_err(rejected)?;
        }
    }
    anchor.marker = if phase == 5 {
        Marker::None
    } else {
        Marker::At { table, phase }
    };
    // C6: after the commit and the in-memory marker (an injected failure here leaves memory equal to the record).
    crate::crash::point(crate::crash::mutable_phase(table, phase))
}

/// The record-pair rebuild (3.6): Q1 guarded TRUNCATE of the spare table (also empties a stale one), Q2 copy the
/// authority at `gen + 1` (exactly one row; authority moves at its commit, followed in memory), Q3 guarded TRUNCATE
/// of the old authority.
pub(crate) fn rebuild(c: &mut Client, anchor: &mut Anchor) -> Result<(), Error> {
    let a = anchor.authority;
    guarded::truncate(c, round_table(!a.b), |_| Ok(()))?;
    crate::crash::point("roundpair.after_Q1")?;
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(PAIR_LOCK).map_err(rejected)?;
    let text = pick(
        a.b,
        crate::sql::reg::RECORD_COPY_A_TO_B,
        crate::sql::reg::RECORD_COPY_B_TO_A,
    );
    if tx.exec(text, &[&a.gen]).map_err(rejected)? != 1 {
        return Err(Error::Rejected);
    }
    tx.commit().map_err(rejected)?;
    anchor.authority = Authority {
        b: !a.b,
        gen: a.gen.checked_add(1).ok_or(Error::Rejected)?,
    };
    crate::crash::point("roundpair.after_Q2")?;
    guarded::truncate(c, round_table(a.b), |_| Ok(()))?;
    crate::crash::point("roundpair.after_Q3")
}

/// R2 (design 3.6 step 3; C6): a stale record table left by a crash after Q2 is finished by Q3 alone, the guarded
/// TRUNCATE of the non-authoritative table (one forced XID). Authority is unchanged.
pub(crate) fn complete_stale(c: &mut Client, anchor: &Anchor) -> Result<(), Error> {
    guarded::truncate(c, round_table(!anchor.authority.b), |_| Ok(()))
}

/// The miss write (accepted 2.1 rule 1): `missed += 1, missed_seq := seq` once per anchor. Returns whether it wrote.
pub(crate) fn miss(c: &mut Client, anchor: &mut Anchor) -> Result<bool, Error> {
    let a = anchor.authority;
    let mut tx = c.transaction().map_err(rejected)?;
    tx.run(PAIR_LOCK).map_err(rejected)?;
    let text = pick(
        a.b,
        crate::sql::reg::RECORD_MISS_A,
        crate::sql::reg::RECORD_MISS_B,
    );
    let n = tx.exec(text, &[&a.gen, &anchor.seq]).map_err(rejected)?;
    tx.commit().map_err(rejected)?;
    let wrote = match n {
        0 => false,
        1 => {
            anchor.missed = anchor.missed.checked_add(1).ok_or(Error::Rejected)?;
            anchor.missed_seq = anchor.seq;
            true
        }
        _ => return Err(Error::Rejected),
    };
    crate::crash::point("miss.after_commit")?;
    Ok(wrote)
}

/// The R1b startup baseline and anomaly count are updated together under the pair locks. Verify both fields
/// if the commit result is ambiguous. On confirmation the anchor follows and the caller installs the baseline.
pub(crate) fn baseline(
    c: &mut Client,
    anchor: &mut Anchor,
    start: &BaselineUpdate,
) -> Result<(), Error> {
    let baseline = start.baseline;
    let anomaly = i64::from(start.anomaly);
    let count = anchor
        .clock_anomalies
        .checked_add(anomaly)
        .ok_or(Error::Rejected)?;
    let a = anchor.authority;
    let text = pick(
        a.b,
        crate::sql::reg::RECORD_BASELINE_A,
        crate::sql::reg::RECORD_BASELINE_B,
    );
    let boot = baseline.boot.0.as_slice();
    let committed = (|| {
        let mut tx = c.transaction().map_err(rejected)?;
        tx.run(PAIR_LOCK).map_err(rejected)?;
        let n = tx
            .exec(
                text,
                &[
                    &a.gen,
                    &baseline.e_ms,
                    &boot,
                    &baseline.w_ms,
                    &baseline.t_ms,
                    &anomaly,
                ],
            )
            .map_err(rejected)?;
        if n != 1 {
            return Err(Error::Rejected);
        }
        // CLOCK (MEMO-SOL-03): after the UPDATE's XID, before the commit.
        crate::crash::point("r1b.baseline_before_commit")?;
        presented(tx.commit().map_err(rejected))
    })();
    force_extra(c)?;
    if committed.is_err() && read_clock(c, a)? != (baseline, count) {
        return committed;
    }
    anchor.hw = baseline;
    anchor.clock_anomalies = count;
    Ok(())
}

/// Labelled test seam (`test-hooks` builds only; CLOCK-SOL-R2-01): the committed-but-error outcome. The next baseline
/// write on this thread commits durably, then forces `extra_xids` further XIDs on the same session (the registered
/// `FORCE_XID`, one autocommit transaction each: a stand-in for a consumer the post-bound must catch), and presents
/// an error to its caller (a lost acknowledgement); the session stays usable, so the re-read can settle the outcome.
#[cfg(feature = "test-hooks")]
pub fn fail_next_baseline_ack(extra_xids: u32) {
    ACK_FAULT.with(|f| f.set(Some(extra_xids)));
}
#[cfg(feature = "test-hooks")]
thread_local! {
    static ACK_FAULT: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}
/// Whether the seam is still armed (`test-hooks`): it is disarmed once it presented an error.
#[cfg(feature = "test-hooks")]
pub fn baseline_ack_fault_armed() -> bool {
    ACK_FAULT.with(|f| f.get().is_some())
}
/// The commit result as the caller sees it: unchanged in production builds; with the seam armed, a committed
/// write is presented as an error and its extra XIDs are left for `force_extra`.
#[cfg(feature = "test-hooks")]
fn presented(r: Result<(), Error>) -> Result<(), Error> {
    match (r.is_ok(), ACK_FAULT.with(|f| f.get())) {
        (true, Some(extra)) => {
            ACK_FAULT.with(|f| f.set(None));
            ACK_EXTRA.with(|e| e.set(extra));
            Err(Error::Rejected)
        }
        _ => r,
    }
}
#[cfg(not(feature = "test-hooks"))]
#[inline(always)]
fn presented(r: Result<(), Error>) -> Result<(), Error> {
    r
}
#[cfg(feature = "test-hooks")]
thread_local! {
    static ACK_EXTRA: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}
/// The seam's extra XIDs, forced on the session after the presented error (`test-hooks`).
#[cfg(feature = "test-hooks")]
fn force_extra(c: &mut Client) -> Result<(), Error> {
    for _ in 0..ACK_EXTRA.with(|e| e.replace(0)) {
        c.row(crate::sql::reg::FORCE_XID, &[]).map_err(rejected)?;
    }
    Ok(())
}
#[cfg(not(feature = "test-hooks"))]
#[inline(always)]
fn force_extra(_: &mut Client) -> Result<(), Error> {
    Ok(())
}

/// Read the baseline and its counter to settle an ambiguous R1b commit.
fn read_clock(c: &mut Client, a: Authority) -> Result<(Stamp, i64), Error> {
    let text = pick(a.b, crate::sql::reg::RECORD_A, crate::sql::reg::RECORD_B);
    let rows = c.rows(text, &[&a.gen]).map_err(rejected)?;
    let [r] = rows.as_slice() else {
        return Err(Error::Rejected);
    };
    let hw_boot: Vec<u8> = r.get(9);
    Ok((
        Stamp {
            e_ms: r.get(6),
            boot: boot(&hw_boot)?,
            w_ms: r.get(7),
            t_ms: r.get(8),
        },
        r.get(12),
    ))
}

/// What the final transaction writes besides the counters.
pub(crate) struct Final {
    pub cut: Stamp,
    /// The high-water candidate (CLOCK): `max(W_c, T_b + (E_c − E_b))` over the installed baseline; installed by the
    /// caller after this transaction is confirmed.
    pub hw: Stamp,
    pub late: bool,
    pub anomalies: i64,
    pub exp_cov_t: i64,
    /// C5b: the attempt's first segment start `B` (accepted 2.4 step 10: `cov_xid_b := B`).
    pub cov_xid_b: u64,
}

fn read_seq(c: &mut Client, a: Authority) -> Result<i64, Error> {
    let text = pick(a.b, crate::sql::reg::RECORD_A, crate::sql::reg::RECORD_B);
    let rows = c.rows(text, &[&a.gen]).map_err(rejected)?;
    let [r] = rows.as_slice() else {
        return Err(Error::Rejected);
    };
    Ok(r.get(0))
}

/// The final record transaction (accepted 2.1 rule 2, 2.4 step 10; design 3.3): miss evaluation at `E_verify`
/// (`late`), the new anchor and baseline, `exp_cov_t`, the anomaly count and `seq + 1`, in one statement under
/// `WHERE gen = g AND seq = seq_old` with no marker in flight. An ambiguous commit is settled by re-reading `seq`.
/// The caller installs `f.hw` and then passes `final.after_commit` (CLOCK: after the in-memory follow-up).
pub(crate) fn final_tx(c: &mut Client, anchor: &mut Anchor, f: &Final) -> Result<(), Error> {
    let a = anchor.authority;
    let next = anchor.misses().discharge(f.late).map_err(rejected)?;
    let count = anchor
        .clock_anomalies
        .checked_add(f.anomalies)
        .ok_or(Error::Rejected)?;
    let text = pick(
        a.b,
        crate::sql::reg::RECORD_FINAL_A,
        crate::sql::reg::RECORD_FINAL_B,
    );
    let (cb, hb) = (f.cut.boot.0.as_slice(), f.hw.boot.0.as_slice());
    let l = i64::try_from(f.cov_xid_b).map_err(rejected)?;
    let committed = (|| {
        let mut tx = c.transaction().map_err(rejected)?;
        tx.run(PAIR_LOCK).map_err(rejected)?;
        let n = tx
            .exec(
                text,
                &[
                    &a.gen,
                    &anchor.seq,
                    &f.cut.e_ms,
                    &cb,
                    &f.cut.w_ms,
                    &f.cut.t_ms,
                    &f.hw.e_ms,
                    &hb,
                    &f.hw.w_ms,
                    &f.hw.t_ms,
                    &next.missed,
                    &next.missed_seq,
                    &f.anomalies,
                    &f.exp_cov_t,
                    &l,
                ],
            )
            .map_err(rejected)?;
        if n != 1 {
            return Err(Error::Rejected);
        }
        crate::crash::point("final.before_commit")?;
        tx.commit().map_err(rejected)
    })();
    if committed.is_err() {
        // Accepted 2.6: `seq_old + 1` means it committed; `seq_old` means it did not; anything else is an alarm.
        let seq = read_seq(c, a)?;
        if Some(seq) != anchor.seq.checked_add(1) {
            return committed;
        }
    }
    anchor.seq = next.seq;
    anchor.missed = next.missed;
    anchor.missed_seq = next.missed_seq;
    anchor.cov = f.cut;
    anchor.hw = f.hw;
    anchor.clock_anomalies = count;
    anchor.exp_cov_t = f.exp_cov_t;
    anchor.cov_xid_b = f.cov_xid_b;
    Ok(())
}
