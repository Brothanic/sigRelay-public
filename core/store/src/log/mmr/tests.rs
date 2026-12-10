#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "MMR reference fixtures"
)]
use super::*;

fn leaf_digest(i: u64) -> [u8; 32] {
    let mut d = [0; 32];
    d[..8].copy_from_slice(&i.to_be_bytes());
    d[31] = 0xa5;
    d
}

/// Post-order digests of a perfect tree over `leaves`, built recursively (no positions).
fn post_order(leaves: &[[u8; 32]], out: &mut Vec<[u8; 32]>) -> [u8; 32] {
    if leaves.len() == 1 {
        out.push(leaves[0]);
        return leaves[0];
    }
    let (l, r) = leaves.split_at(leaves.len() / 2);
    let a = post_order(l, out);
    let b = post_order(r, out);
    let root = node(&a, &b);
    out.push(root);
    root
}

/// The whole range: every position's digest and the peaks, from the mountains of `n`.
fn reference(n: u64) -> (Vec<[u8; 32]>, Vec<[u8; 32]>) {
    let leaves: Vec<_> = (0..n).map(leaf_digest).collect();
    let (mut positions, mut peaks, mut start) = (Vec::new(), Vec::new(), 0usize);
    for h in (0..64).rev() {
        if n & (1 << h) != 0 {
            let size = 1usize << h;
            peaks.push(post_order(&leaves[start..start + size], &mut positions));
            start += size;
        }
    }
    (positions, peaks)
}

#[test]
fn sizes_and_leaf_positions() {
    let expect = [0u64, 1, 3, 4, 7, 8, 10, 11, 15, 16, 18];
    for (n, want) in expect.iter().enumerate() {
        assert_eq!(size(n as u64), Some(*want), "n={n}");
    }
    assert_eq!(size(1 << 56), Some((1 << 57) - 1));
    assert_eq!(size(u64::MAX), None);
}

#[test]
fn incremental_append_matches_the_recursive_range() {
    let mut peaks = Vec::new();
    let mut written = Vec::new();
    for n in 0..300u64 {
        let (next, parents) = append(&peaks, n, leaf_digest(n)).unwrap();
        assert_eq!(parents.len() as u32, n.trailing_ones());
        assert_eq!(written.len() as u64, size(n).unwrap());
        written.push(leaf_digest(n));
        written.extend(parents);
        peaks = next;
        let (positions, want) = reference(n + 1);
        assert_eq!(peaks, want, "n={}", n + 1);
        assert_eq!(written, positions);
    }
    assert!(
        append(&peaks, 299, [0; 32]).is_none(),
        "peak count must match n"
    );
}

#[test]
fn every_path_folds_into_its_peak() {
    for n in 1..=130u64 {
        let (positions, peaks) = reference(n);
        for i in 0..n {
            let p = path(i, n).unwrap();
            let siblings: Vec<_> = p
                .siblings
                .iter()
                .map(|(pos, left)| (positions[*pos as usize], *left))
                .collect();
            assert_eq!(
                fold(leaf_digest(i), &siblings),
                peaks[p.peak],
                "i={i} n={n}"
            );
            let (mut start, mut height) = (0u64, None);
            for h in (0..64).rev() {
                if n & (1 << h) != 0 && height.is_none() {
                    if i < start + (1 << h) {
                        height = Some(h);
                    }
                    start += 1 << h;
                }
            }
            assert_eq!(Some(p.siblings.len()), height);
        }
        assert!(path(n, n).is_none());
    }
}

#[test]
fn paths_stay_below_the_committed_range_at_the_format_limit() {
    let n = 1u64 << 56;
    for i in [0, 1, n / 2, n - 2, n - 1] {
        let p = path(i, n).unwrap();
        assert_eq!(p.peak, 0);
        assert_eq!(p.siblings.len(), 56);
        assert!(p.siblings.iter().all(|(pos, _)| *pos < size(n).unwrap()));
    }
    let n = (1u64 << 56) - 1;
    let p = path(n - 1, n).unwrap();
    assert_eq!((p.peak, p.siblings.len()), (55, 0));
}
