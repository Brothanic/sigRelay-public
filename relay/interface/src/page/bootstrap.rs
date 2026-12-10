use super::Entry;
use crate::{array, boundary, storage, Error};
use sigrelay_wire::{
    codec::{Core, Kind, Object},
    HYBRID_SIGNATURE_SET_LEN,
};

/// One stored A.4 and its index key. The context is supplied by the actual direction.
pub struct Mirror {
    pub queue: [u8; 32],
    pub seq: u64,
    pub bytes: Vec<u8>,
}

/// Read representation of the I7 release supported by the current A.2 codec.
pub struct Bootstrap {
    mirrors: [Mirror; 2],
    publishes_forward: bool,
    item: Vec<u8>,
    released_at: u64,
    /// The last key deadline, certified only once all entitled contributions were
    /// consumed. An outstanding consumption or unknown deadline keeps the pair live.
    retain_through: Option<u64>,
}

impl Bootstrap {
    /// Both arrays are in P0-to-P1, P1-to-P0 direction order. Decoding stored
    /// bytes confers no release or signing authority. Peers verify the signature.
    pub fn decode(
        mirrors: [Mirror; 2],
        contexts: [[u8; 32]; 2],
        item: Vec<u8>,
        released_at: u64,
        retain_through: Option<u64>,
    ) -> Result<Self, Error> {
        let [forward, reverse] = &mirrors;
        let [c0, c1] = &contexts;
        if forward.queue == reverse.queue || c0 == c1 {
            return Err(Error::Disconnected);
        }
        if let Some(end) = retain_through {
            let minimum = released_at
                .checked_add(31 * 86_400_000)
                .ok_or(Error::Disconnected)?;
            if end < minimum {
                return Err(Error::Disconnected);
            }
        }
        for (m, context) in mirrors.iter().zip(&contexts) {
            let decoded = Object::decode(&m.bytes, boundary()).map_err(|_| Error::Disconnected)?;
            let body = decoded.core().body();
            if decoded.core().kind() != Kind::ReleaseMarker
                || body.get(8..40) != Some(context.as_slice())
                || body.get(40..48) != Some(m.seq.to_be_bytes().as_slice())
                || body.get(48..50) != Some(0x9010u16.to_be_bytes().as_slice())
                || body.get(100..108) != Some(0u64.to_be_bytes().as_slice())
                || body.get(108..116) != Some(released_at.to_be_bytes().as_slice())
            {
                return Err(Error::Disconnected);
            }
        }
        // Everything from marker_kind through released_at is identical on the mirrors.
        if forward.bytes.get(64..) != reverse.bytes.get(64..) {
            return Err(Error::Disconnected);
        }
        let signed = Object::decode(&item, boundary()).map_err(|_| Error::Disconnected)?;
        let body = signed.core().body();
        let not_before = u64::from_be_bytes(array(body, 60).map_err(|_| Error::Disconnected)?);
        let side = body.get(40..42).ok_or(Error::Disconnected)?;
        let publishes_forward = side == 0x8201u16.to_be_bytes();
        let incoming = if publishes_forward { c0 } else { c1 };
        if signed.core().kind() != Kind::ReleaseItem
            || not_before > released_at
            || body.get(8..40) != Some(incoming.as_slice())
            || body.get(42..44) != Some(0x9000u16.to_be_bytes().as_slice())
            || forward.bytes.get(66..68) != Some(side)
            || !storage::final_digest_matches(&item)
            || forward.bytes.get(68..116) != Some(item_digest(body)?.as_slice())
        {
            return Err(Error::Disconnected);
        }
        Ok(Self {
            mirrors,
            publishes_forward,
            item,
            released_at,
            retain_through,
        })
    }

    /// Event zero can occur once per publishing side of an I4 pair.
    pub fn publishing_queue(&self) -> [u8; 32] {
        let [forward, reverse] = &self.mirrors;
        if self.publishes_forward {
            forward.queue
        } else {
            reverse.queue
        }
    }

    pub fn published_by(&self, now: u64) -> bool {
        self.released_at <= now
    }

    pub fn retained(&self, now: u64) -> bool {
        self.retain_through.is_none_or(|end| now <= end)
    }

    pub fn entry(&self, queue: &[u8; 32]) -> Option<Entry<'_>> {
        let m = self.mirrors.iter().find(|m| &m.queue == queue)?;
        Some(Entry {
            seq: m.seq,
            admitted: self.released_at,
            ordinal: None,
            object: &m.bytes,
            companion: Some(&self.item),
        })
    }
}

/// A.2 identifies the core's ObjectDigestFrame, independent of the wrapper and HSig.
fn item_digest(body: &[u8]) -> Result<[u8; 48], Error> {
    let end = body
        .len()
        .checked_sub(HYBRID_SIGNATURE_SET_LEN + 48)
        .ok_or(Error::Disconnected)?;
    let core = Core::decode(
        Kind::ReleaseItemCore,
        body.get(..end).ok_or(Error::Disconnected)?,
        boundary(),
    )
    .map_err(|_| Error::Disconnected)?;
    let mut frame = vec![0; end.checked_add(28).ok_or(Error::Disconnected)?];
    let len = core
        .encode_digest_into(&mut frame)
        .map_err(|_| Error::Disconnected)?;
    Ok(storage::final_digest(
        frame.get(..len).ok_or(Error::Disconnected)?,
    ))
}
