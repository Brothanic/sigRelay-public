use super::*;
use crate::custody::{hooks, Shared};
use crate::round::{
    fetch::{self, Probe, Snapshot},
    parts::{self, PartRow},
    Fault,
};
use std::sync::atomic::Ordering;

pub(super) fn submit_direction(
    tx: &mut Transaction<'_>,
    a: &Admission<'_>,
) -> Result<postgres::Row, Error> {
    tx.maybe(
        crate::sql::reg::SUBMIT_DIRECTION,
        &[
            &&a.route[..],
            &&a.account[..],
            &number(a.generation)?,
            &&a.device[..],
            &&a.enrollment[..],
        ],
    )
    .map_err(sql_refusal)?
    .ok_or(Error::Rejected)
}

/// Admission into the pool (META042 C4b; catalog design 3.10): the class and window from the relay time and the
/// direction's retention, the slot from the in-memory map, the physical charge reserved before the first statement
/// that can assign an XID, take a row lock or extend a relation, then all parts in this one transaction with the
/// replay and direction updates. The per-queue index is widened before COMMIT.
///
/// The route limit (V2-META-012) is reserved after currency and before the custody charge. `admitted` receives
/// the queue to wake and the provisional route unit, which the caller keeps once COMMIT is attempted; every earlier
/// return drops and so returns it.
pub(super) fn submit<'a>(
    tx: &mut Transaction<'_>,
    a: Admission<'a>,
    h: MessageHeader,
    now: i64,
    admitted: &mut Option<([u8; 32], rate::Debit<'a>)>,
    pool: &Shared,
    hook: &hooks::Slot,
) -> Result<Vec<Vec<u8>>, Error> {
    let d = submit_direction(tx, &a)?;
    if let Some(row) = tx
        .maybe(
            crate::sql::reg::SUBMIT_REPLAY_LIVE,
            &[&&a.route[..], &&h.logical_id[..], &now],
        )
        .map_err(sql_refusal)?
    {
        return output::result(0x9201, Some(row.get(0)), Some(row.get(1)), None);
    }
    // Steps 4 and 5 compare the wire's unsigned fields (RWO-SOL-02): a deadline or key index beyond the signed range
    // is an outcome inside OK, never a container refusal. Relay time is never negative.
    let now_u = u64::try_from(now).map_err(rejected)?;
    let latest = now_u.checked_add(86_700_000).ok_or(Error::Rejected)?;
    if h.deadline < now_u || h.deadline > latest {
        return output::result(0x9204, None, None, None);
    }
    let item: &[u8] = d.get("item");
    let key_id: &[u8] = d.get("key_id");
    // V2-BOOT-021: a provisioned pair can have live ingress before its
    // event-0 receive key. Two empty fields represent that state, independently
    // of relationship eligibility and of either mirror's retained history.
    if item.is_empty() && key_id.is_empty() && d.get::<_, Option<&[u8]>>("mirror_queue").is_some() {
        return output::result(0x9203, None, None, None);
    }
    // Within relay time + D_send + 5 minutes, so it fits the signed column.
    let deadline = number(h.deadline)?;
    let stored = |column: &str| u64::try_from(d.get::<_, i64>(column)).ok();
    // The fixed-key store uses the login generation for fresh admission until MD5
    // supplies the direction's sender-control generation (V2-RECV-002 clause 5).
    if h.sender_generation != a.generation
        || stored("k0") != Some(h.k_p0)
        || stored("k1") != Some(h.k_p1)
        || h.context.as_slice() != d.get::<_, Vec<u8>>("context")
        || h.item.as_slice() != item
        || h.slot != 0
        || h.key_id.as_slice() != key_id
        || i32::from(h.direction) != d.get::<_, i32>("direction")
    {
        // Readable history alone does not establish a current release authority.
        return output::result(0x9204, None, None, None);
    }
    // V2-META-012: the route limit, between currency and volume (docs/relay-service-policy.md). A refusal is inner
    // TRY_LATER without positions; this transaction has run plain reads only, so it commits without an XID and
    // the custody slot counter is untouched.
    let Ok(debit) = a.quota.reserve() else {
        return output::result(0x9203, None, None, None);
    };
    let retention: i64 = d.get("retention");
    let expires = now.checked_add(retention).ok_or(Error::Rejected)?;
    let replay_end = expires.max(deadline.checked_add(300_000).ok_or(Error::Rejected)?);
    let seq = d
        .get::<_, i64>("seq")
        .checked_add(1)
        .ok_or(Error::Rejected)?;
    let ordinal = d
        .get::<_, i64>("ordinal")
        .checked_add(1)
        .ok_or(Error::Rejected)?;
    let queue: Vec<u8> = d.get("queue");
    let queue_id: [u8; 32] = queue.clone().try_into().map_err(rejected)?;
    let chunks = parts::split(a.envelope).map_err(rejected)?;
    let charge = crate::capacity::charge(&chunks).ok_or(Error::Rejected)?;
    // Charge point (3.10): only plain reads so far, so a refusal rolls back an XID-less transaction.
    let slot = match pool.reserve(retention, now, charge) {
        Ok(slot) => slot,
        Err(e) => {
            hooks::refused(hook, tx)?;
            // The fixed retryable refusal (no slot, or a full or blocked one) is V2-RECV-032 step 6
            // ("volume"): an admission outcome, so it travels inside OK (V2-RELAY-022), never as a
            // container status.
            return match e {
                Error::Disconnected => output::result(0x9203, None, None, None),
                e => Err(e),
            };
        }
    };
    if hooks::charged(hook, slot) {
        return Err(Error::Rejected);
    }
    // Delete ended replay before reinsertion, never reuse its old seq/ordinal.
    tx.exec(
        crate::sql::reg::SUBMIT_REPLAY_EXPIRED,
        &[&&a.route[..], &&h.logical_id[..], &now],
    )
    .map_err(sql_refusal)?;
    let insert = sql::slot_insert(slot);
    let n = i16::try_from(chunks.len()).map_err(rejected)?;
    for (i, chunk) in (0i16..).zip(chunks.iter()) {
        tx.exec(
            &insert,
            &[&seq, &ordinal, &now, &expires, &i, &n, &queue, chunk],
        )
        .map_err(sql_refusal)?;
    }
    pool.widen(queue_id, slot, seq)?;
    if hooks::inserted(hook, slot) {
        return Err(Error::Rejected);
    }
    tx.exec(
        crate::sql::reg::INSERT_REPLAY,
        &[
            &&a.route[..],
            &&h.logical_id[..],
            &seq,
            &ordinal,
            &deadline,
            &replay_end,
        ],
    )
    .map_err(sql_refusal)?;
    tx.exec(
        crate::sql::reg::SUBMIT_ADVANCE,
        &[&&a.route[..], &seq, &ordinal],
    )
    .map_err(sql_refusal)?;
    // The result first: the provisional unit reaches the caller only with a complete admission.
    let out = output::result(0x9201, Some(seq), Some(ordinal), None)?;
    *admitted = Some((queue_id, debit));
    Ok(out)
}

/// The immutable custody prefix under the caller's maintenance read guard.
/// Each statement releases its slot locks before the next one starts.
struct Slots<'c, 'a> {
    client: &'c mut Client<'a>,
    queue: [u8; 32],
    s_snap: i64,
    batch: usize,
    /// A statement failed for an engine condition, not the request (RWO-SOL-01): the page is an outage.
    outage: bool,
}

fn fault<T>(_: T) -> Fault {
    Fault::Fetch
}

impl Snapshot for Slots<'_, '_> {
    fn s_snap(&mut self) -> Result<i64, Fault> {
        Ok(self.s_snap)
    }
    fn probe(
        &mut self,
        slots: &[u32],
        after: i64,
        t: i64,
        per_slot: usize,
    ) -> Result<Vec<Probe>, Fault> {
        let per_slot = i64::try_from(per_slot).map_err(fault)?;
        let rows = self
            .client
            .rows(
                &sql::fetch_probe(slots).map_err(fault)?,
                &[&&self.queue[..], &after, &t, &per_slot, &self.s_snap],
            )
            .map_err(|e| {
                self.outage |= transient(&e);
                Fault::FetchQuery
            })?;
        let mut probes: Vec<Probe> = slots
            .iter()
            .map(|s| Probe {
                slot: *s,
                seqs: Vec::new(),
                visible: None,
            })
            .collect();
        for r in rows {
            let slot = u32::try_from(r.get::<_, i32>(0)).map_err(fault)?;
            let p = probes
                .iter_mut()
                .find(|p| p.slot == slot)
                .ok_or(Fault::Fetch)?;
            match (
                r.get::<_, i16>(1),
                r.get::<_, Option<i64>>(2),
                r.get::<_, Option<i64>>(3),
            ) {
                (0, Some(seq), None) => p.seqs.push(seq),
                (1, Some(lo), Some(hi)) => p.visible = Some((lo, hi)),
                (1, None, None) => {}
                _ => return Err(Fault::Fetch),
            }
        }
        Ok(probes)
    }
    fn parts(&mut self, ids: &[(i64, u32)]) -> Result<Vec<PartRow>, Fault> {
        let mut by_slot: std::collections::BTreeMap<u32, Vec<i64>> = Default::default();
        for (seq, slot) in ids {
            by_slot.entry(*slot).or_default().push(*seq);
        }
        let groups: Vec<(u32, Vec<i64>)> = by_slot.into_iter().collect();
        let queue: &[u8] = &self.queue;
        let mut rows = Vec::new();
        for batch in groups.chunks(self.batch) {
            let slots: Vec<u32> = batch.iter().map(|(s, _)| *s).collect();
            let mut params: Vec<&(dyn postgres::types::ToSql + Sync)> = vec![&queue];
            for (_, seqs) in batch {
                params.push(seqs);
            }
            let found = self
                .client
                .rows(&sql::fetch_parts(&slots).map_err(fault)?, &params)
                .map_err(|e| {
                    self.outage |= transient(&e);
                    Fault::FetchQuery
                })?;
            for r in found {
                rows.push(PartRow {
                    seq: r.get(0),
                    part: r.get(1),
                    nparts: r.get(2),
                    ordinal: r.get(3),
                    admitted: r.get(4),
                    expires: r.get(5),
                    chunk: r.get(6),
                });
            }
        }
        // Each batch is ordered by (seq, part); the whole set must be too.
        rows.sort_by_key(|r| (r.seq, r.part));
        Ok(rows)
    }
}

/// Select custody in the caller's fixed queue prefix.
pub(super) fn custody(
    client: &mut Client<'_>,
    r: Read,
    after: i64,
    head: i64,
    now: i64,
    pool: &Shared,
) -> Result<Vec<parts::Message>, Error> {
    pool.with(|live| {
        let req = fetch::Request {
            queue: r.queue,
            after,
            t: now,
            limit: usize::from(r.limit),
            cap: live.config.fetch_cap,
        };
        let mut snap = Slots {
            client,
            queue: r.queue,
            s_snap: head,
            batch: req.cap.min(fetch::BATCH),
            outage: false,
        };
        let got = fetch::fetch((), &live.index, &req, |s| live.view(s), &mut snap);
        got.map(|f| f.messages).map_err(|fault| {
            if matches!(fault, Fault::Fetch | Fault::Parts) {
                let _ =
                    pool.fetch_alarms
                        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |count| {
                            count.checked_add(1)
                        });
            }
            if snap.outage {
                Error::Disconnected
            } else {
                Error::Rejected
            }
        })
    })
}

/// High water's `retained_above_cursor` (V2-RECV-025: the retained custody rows with ordinal above the cursor;
/// design 3.10 has no rule for it): the messages with `ordinal > cursor_ordinal`, `0 < seq ≤ S` and `expires ≥ T`,
/// counted by part 0 over the queue's candidate slots (window not ended, `λ ≤ S`). The count does not depend on the
/// device's enrollment, which bounds only what FETCH serves (V2-RELAY-035); D4-opus-02 aligned it with the
/// reference. `S` is the direction's `seq` read with the authorization: every row up to it is committed, so the count
/// equals the count at the supplied cutoff for that head. Return the earliest
/// counted expiry too. Each statement covers at most 64 slots and commits on its own.
pub(super) fn backlog(
    c: &mut Client,
    queue: [u8; 32],
    row: &postgres::Row,
    now: i64,
    pool: &Shared,
) -> Result<(i64, Option<i64>), Error> {
    let cursor: i64 = row.get("cursor_ordinal");
    // Every sequence is at least 1: no enrollment floor (see above).
    let floor: i64 = 0;
    let s_snap: i64 = row.get("seq");
    let slots = pool.with(|live| {
        let entries = live
            .index
            .lock()
            .map_err(|_| Error::Disconnected)?
            .entries(&queue);
        let cands =
            fetch::candidates(&entries, floor, now, s_snap, |s| live.view(s)).map_err(rejected)?;
        Ok(cands.into_iter().map(|c| c.slot).collect::<Vec<u32>>())
    })?;
    let mut total = 0i64;
    let mut earliest = None;
    for batch in slots.chunks(fetch::BATCH) {
        let count = c
            .row(
                &sql::backlog_count(batch).map_err(rejected)?,
                &[&&queue[..], &cursor, &floor, &now, &s_snap],
            )
            .map_err(sql_refusal)?;
        total = total.checked_add(count.get(0)).ok_or(Error::Rejected)?;
        earliest = earliest
            .into_iter()
            .chain(count.get::<_, Option<i64>>(1))
            .min();
    }
    Ok((total, earliest))
}
