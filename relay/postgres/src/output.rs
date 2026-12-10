use super::*;
use sigrelay_wire::{codec::Kind, SelectedWireProfile as P};
fn option(b: &mut Vec<u8>, n: Option<i64>) {
    b.extend(if n.is_some() { 2u16 } else { 1u16 }.to_be_bytes());
    if let Some(n) = n {
        b.extend(n.to_be_bytes());
    }
}
pub(super) fn result(
    status: u16,
    seq: Option<i64>,
    ord: Option<i64>,
    marker: Option<i64>,
) -> Result<Vec<Vec<u8>>, Error> {
    let mut b = P::TUPLE.to_vec();
    b.extend(status.to_be_bytes());
    option(&mut b, seq);
    option(&mut b, ord);
    option(&mut b, marker);
    Ok(vec![object(Kind::SubmitResult, &b)?])
}
pub(super) fn high(
    queue: [u8; 32],
    row: &postgres::Row,
    count: i64,
) -> Result<Vec<Vec<u8>>, Error> {
    let mut b = P::TUPLE.to_vec();
    b.extend(queue);
    for n in [
        row.get::<_, i64>("seq")
            .checked_add(1)
            .ok_or(Error::Rejected)?,
        row.get("ordinal"),
        row.get("cursor_seq"),
        row.get("cursor_ordinal"),
        count,
    ] {
        b.extend(n.to_be_bytes());
    }
    Ok(vec![object(Kind::HighWater, &b)?])
}
/// Encode the eligible prefix once for both FETCH and SUBSCRIBE.
pub(super) fn page(
    queue: [u8; 32],
    messages: &[crate::round::parts::Message],
    releases: &[page::Bootstrap],
    limit: u16,
) -> Result<(Vec<Vec<u8>>, Option<u64>), Error> {
    let unsigned = |n| u64::try_from(n).map_err(|_| Error::Disconnected);
    let mut envelopes = Vec::with_capacity(messages.len());
    for m in messages {
        envelopes.push(page::Entry::envelope(
            unsigned(m.seq)?,
            unsigned(m.ordinal)?,
            unsigned(m.admitted)?,
            &m.envelope,
        ));
    }
    let markers = releases
        .iter()
        .map(|r| r.entry(&queue).ok_or(Error::Disconnected))
        .collect::<Result<Vec<_>, _>>()?;
    page::select_with_lookahead(
        queue,
        limit,
        envelopes.into_iter(),
        markers.into_iter(),
        false,
    )
}
