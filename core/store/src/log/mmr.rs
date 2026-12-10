//! The Merkle mountain range of a log (§1.3). Positions are post-order: leaf `i` sits at
//! `2i − popcount(i)`, and a range of `n` leaves occupies `2n − popcount(n)` positions. Every
//! position here comes from indices and `n` only, never from stored bytes (§1.13).
use super::{Error, Scope};
use sha2::{Digest, Sha384};

/// A list of node digests.
pub(super) type Digests = Vec<[u8; 32]>;

/// Positions used by `n` leaves; also the position of leaf `n`.
pub(super) fn size(n: u64) -> Option<u64> {
    n.checked_mul(2)?.checked_sub(u64::from(n.count_ones()))
}

fn digest(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha384::new();
    for p in parts {
        h.update(p);
    }
    let full = h.finalize();
    let mut out = [0; 32];
    if let Some(first) = full.get(..32) {
        out.copy_from_slice(first);
    }
    out
}

/// First 32 bytes of SHA-384(`SRV2LEAF` ‖ view ‖ kind ‖ `u64` index ‖ `u32` segment ‖ `u32` offset
/// ‖ the whole frame). A view outside §1.1 is [`Error::Invalid`].
pub(super) fn leaf(
    scope: &Scope,
    index: u64,
    segment: u32,
    offset: u32,
    frame: &[u8],
) -> Result<[u8; 32], Error> {
    Ok(digest(&[
        b"SRV2LEAF",
        &[scope.checked_view()?, scope.kind.letter()],
        &index.to_be_bytes(),
        &segment.to_be_bytes(),
        &offset.to_be_bytes(),
        frame,
    ]))
}

/// First 32 bytes of SHA-384(`SRV2NODE` ‖ left ‖ right).
pub(super) fn node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    digest(&[b"SRV2NODE", left, right])
}

/// Appends leaf `n` to the range with `peaks` (highest first). Returns the new peaks and the
/// parent digests to write after the leaf, one per trailing 1-bit of `n`, bottom up.
pub(super) fn append(peaks: &[[u8; 32]], n: u64, leaf: [u8; 32]) -> Option<(Digests, Digests)> {
    if u32::try_from(peaks.len()).ok()? != n.count_ones() {
        return None;
    }
    let merges = usize::try_from(n.trailing_ones()).ok()?;
    let keep = peaks.len().checked_sub(merges)?;
    let mut out = peaks.get(..keep)?.to_vec();
    let mut parents = Vec::with_capacity(merges);
    let mut d = leaf;
    for left in peaks.get(keep..)?.iter().rev() {
        d = node(left, &d);
        parents.push(d);
    }
    out.push(d);
    Some((out, parents))
}

/// The proof path of leaf `i` among `n`: which peak it folds into, and the sibling positions
/// from the peak down, each marked `true` when the sibling is the left child.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Path {
    pub(super) peak: usize,
    pub(super) siblings: Vec<(u64, bool)>,
}

pub(super) fn path(i: u64, n: u64) -> Option<Path> {
    if i >= n {
        return None;
    }
    let mut start = 0u64;
    let mut peak = 0usize;
    for height in (0..64u32).rev() {
        if n & 1u64.checked_shl(height)? == 0 {
            continue;
        }
        let end = start.checked_add(1u64.checked_shl(height)?)?;
        if i >= end {
            start = end;
            peak = peak.checked_add(1)?;
            continue;
        }
        let local = i.checked_sub(start)?;
        let mut base = size(start)?;
        let mut siblings = Vec::with_capacity(usize::try_from(height).ok()?);
        for t in (1..=height).rev() {
            // Each child of a height-t subtree spans 2^t − 1 positions.
            let child = 1u64.checked_shl(t)?.checked_sub(1)?;
            if local.checked_shr(t.checked_sub(1)?)? & 1 == 0 {
                siblings.push((
                    base.checked_add(child)?
                        .checked_add(child)?
                        .checked_sub(1)?,
                    false,
                ));
            } else {
                siblings.push((base.checked_add(child)?.checked_sub(1)?, true));
                base = base.checked_add(child)?;
            }
        }
        return (base == size(i)?).then_some(Path { peak, siblings });
    }
    None
}

/// Folds a leaf digest with its siblings (peak first, as [`path`] returns them).
pub(super) fn fold(leaf: [u8; 32], siblings: &[([u8; 32], bool)]) -> [u8; 32] {
    siblings.iter().rev().fold(
        leaf,
        |d, (s, left)| if *left { node(s, &d) } else { node(&d, s) },
    )
}

#[cfg(test)]
mod tests;
