//! A BOOTSTRAP row owns both queue positions and their one signed A.2.
use super::*;
use sigrelay_relay_interface::page::{Bootstrap, Mirror};
use std::collections::BTreeSet;

fn stored(n: i64) -> Result<u64, Error> {
    u64::try_from(n).map_err(|_| Error::Disconnected)
}

fn decode(
    row: &postgres::Row,
    now: u64,
    publishers: &mut BTreeSet<[u8; 32]>,
) -> Result<Bootstrap, Error> {
    let mirror = |queue: &str, seq: &str, bytes: &str, head: &str| {
        let seq: i64 = row.get(seq);
        if seq <= 0 || row.get::<_, Option<i64>>(head).is_none_or(|s| s < seq) {
            return Err(Error::Disconnected);
        }
        Ok(Mirror {
            queue: row
                .get::<_, Vec<u8>>(queue)
                .try_into()
                .map_err(|_| Error::Disconnected)?,
            seq: stored(seq)?,
            bytes: row.get(bytes),
        })
    };
    let context = |name: &str| {
        row.get::<_, Option<Vec<u8>>>(name)
            .and_then(|b| b.try_into().ok())
            .ok_or(Error::Disconnected)
    };
    let release = Bootstrap::decode(
        [
            mirror("queue0", "seq0", "marker0", "head0")?,
            mirror("queue1", "seq1", "marker1", "head1")?,
        ],
        [context("context0")?, context("context1")?],
        row.get("item"),
        stored(row.get("released_at"))?,
        row.get::<_, Option<i64>>("retain_through")
            .map(stored)
            .transpose()?,
    )?;
    if !release.published_by(now) || !publishers.insert(release.publishing_queue()) {
        return Err(Error::Disconnected);
    }
    Ok(release)
}

pub(super) fn read(
    db: &mut impl sql::Exec,
    queue: &[u8; 32],
    after: i64,
    through: i64,
    now: i64,
    observed_at: i64,
) -> Result<Vec<Bootstrap>, Error> {
    if after >= through {
        return Ok(Vec::new());
    }
    let rows = db
        .rows(sql::reg::FETCH_BOOTSTRAPS, &[&&queue[..], &after, &through])
        .map_err(sql_refusal)?;
    if rows.len() > 2 {
        return Err(Error::Disconnected);
    }
    let now = stored(now)?;
    let observed_at = stored(observed_at)?;
    let mut publishers = BTreeSet::new();
    let mut retained = Vec::new();
    for row in &rows {
        // A marker captured by the head may have committed between clock
        // samples. Validate it at the upper sample and filter at the lower.
        let release = decode(row, observed_at, &mut publishers)?;
        if release.retained(now) {
            retained.push(release);
        }
    }
    Ok(retained)
}

/// After R2 has restored the authoritative tables, check every remaining association
/// before opening the serving gate. Page by the primary key in one read-only snapshot.
pub(super) fn validate(c: &mut Client, now: i64) -> Result<(), Error> {
    let now = stored(now)?;
    let mut tx = c.snapshot().map_err(sql_refusal)?;
    // The empty byte string sorts below every 32-byte queue.
    let mut queue = Vec::<u8>::new();
    let mut seq = i64::MIN;
    let mut publishers = BTreeSet::new();
    loop {
        let rows = tx
            .rows(sql::reg::SCAN_BOOTSTRAPS, &[&queue, &seq])
            .map_err(sql_refusal)?;
        if rows.is_empty() {
            break;
        }
        for row in &rows {
            let next_queue: &[u8] = row.get("queue0");
            if next_queue != queue.as_slice() {
                publishers.clear();
                queue = next_queue.to_vec();
            }
            decode(row, now, &mut publishers)?;
            seq = row.get("seq0");
        }
    }
    tx.commit().map_err(sql_refusal)
}
