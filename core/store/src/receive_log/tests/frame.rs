//! The receive frame plaintext (§1.5, revision errata): 0b11 and 0b10 only.
use super::*;

fn both() -> Frame {
    let (l, r) = records(1, 1, 5 * DAY);
    Frame {
        logical: Some((l, 7 * DAY)),
        replay: r,
    }
}

#[test]
fn both_and_replay_only_frames_have_their_exact_layouts() {
    let frame = both();
    let bytes = frame.encode();
    assert_eq!(bytes.len(), BOTH_LEN);
    assert_eq!(&bytes[..2], &[1, 3]);
    assert_eq!(&bytes[2..34], &id(1));
    assert_eq!(&bytes[66..68], &0x8000u16.to_be_bytes());
    assert_eq!(&bytes[116..124], &(5 * DAY).to_be_bytes());
    assert_eq!(&bytes[124..132], &(7 * DAY).to_be_bytes());
    assert_eq!(&bytes[132..164], &id(2_000_001));
    let back = Frame::decode(&bytes).unwrap();
    let (l, max) = back.logical.as_ref().unwrap();
    assert!(same_logical(l, &frame.logical.as_ref().unwrap().0) && *max == 7 * DAY);
    assert_eq!(back.encode(), bytes);
    assert_eq!((back.deadline(), back.y_written()), (7 * DAY, 3));

    let replay = Frame {
        logical: None,
        replay: pair_record(4, 3 * DAY),
    };
    let bytes = replay.encode();
    assert_eq!((bytes.len(), &bytes[..2]), (REPLAY_ONLY_LEN, &[1u8, 2][..]));
    let back = Frame::decode(&bytes).unwrap();
    assert!(back.logical.is_none() && back.encode() == bytes);
    assert_eq!((back.deadline(), back.y_written()), (3 * DAY, 1));
    // L = 40 + plaintext: 244 (the e maximum) and 114 (the §1.4 worst case).
    assert_eq!(BOTH_LEN + 40, LogKind::Receive.max_len() as usize);
}

#[test]
fn unassigned_masks_and_malformed_frames_are_corrupt() {
    let good = both().encode();
    let replay_only = Frame {
        logical: None,
        replay: pair_record(4, 3 * DAY),
    }
    .encode();
    let corrupt = |bytes: &[u8]| Frame::decode(bytes).err() == Some(log::Error::Corrupt);
    // 0b01 (logical only, import-only and retired) and 0b00, at every plausible length.
    for mask in [0u8, 1, 4, 7, 0x83] {
        for len in [2, 2 + 122 + 8, REPLAY_ONLY_LEN, BOTH_LEN] {
            let mut b = good.clone();
            b.resize(len, 0x11);
            b[1] = mask;
            assert!(corrupt(&b), "mask {mask} len {len}");
        }
    }
    // A seal (kind 2) or any other kind; short, long and empty plaintexts.
    for kind in [0u8, 2, 3] {
        let mut b = good.clone();
        b[0] = kind;
        assert!(corrupt(&b));
    }
    for b in [
        &good[..BOTH_LEN - 1],
        &replay_only[..REPLAY_ONLY_LEN - 1],
        &[][..],
        &[1][..],
    ] {
        assert!(corrupt(b));
    }
    let mut long = replay_only.clone();
    long.push(0);
    assert!(corrupt(&long));
    // Field checks: zero ids, schema, zero digest, overflowing horizons, payload max below
    // the deadline.
    let mut cases: Vec<(usize, Vec<u8>)> = vec![
        (2, vec![0; 32]),
        (34, vec![0; 32]),
        (66, vec![0x80, 0x01]),
        (68, vec![0; 48]),
        (116, u64::MAX.to_be_bytes().to_vec()),
        (124, u64::MAX.to_be_bytes().to_vec()),
        (124, (5 * DAY - 1).to_be_bytes().to_vec()),
        (132, vec![0; 32]),
        (164, vec![0; 32]),
        (196, (u64::MAX - HORIZON + 1).to_be_bytes().to_vec()),
    ];
    for (at, patch) in cases.drain(..) {
        let mut b = good.clone();
        b[at..at + patch.len()].copy_from_slice(&patch);
        assert!(corrupt(&b), "field at {at}");
    }
    // The largest representable horizon is still valid.
    let mut b = good.clone();
    for field in [116..124, 124..132, 196..204] {
        b[field].copy_from_slice(&(u64::MAX - HORIZON).to_be_bytes());
    }
    assert!(Frame::decode(&b).is_ok());
}

const TSV: &str = include_str!("../../../../../test-vectors/store-log-v1.tsv");

/// The row `<profile>_<name>` of `spec/vectors/store_log.py` for this build's profile.
fn row(name: &str) -> Vec<u8> {
    let key = format!("{}_{name}", crate::P::NAME);
    let line = TSV
        .lines()
        .find(|l| l.split('\t').next() == Some(key.as_str()));
    let hex = line
        .unwrap_or_else(|| panic!("missing row {key}"))
        .split('\t')
        .nth(1)
        .unwrap();
    let digit = |c: u8| char::from(c).to_digit(16).unwrap() as u8;
    hex.as_bytes()
        .chunks_exact(2)
        .map(|p| digit(p[0]) << 4 | digit(p[1]))
        .collect()
}

/// The independent generator's frames: both live shapes decode to its records and encode
/// byte for byte; the retired 0b01 and unassigned 0b00 frames are corrupt (8).
#[test]
fn independent_frame_vectors_match() {
    let deadline = 0x0102_0304_0506_0708;
    let replay = ReplayRecord {
        key_id: [0x34; 32],
        attempt_id: [0x35; 32],
        deadline,
    };
    let both = Frame {
        logical: Some((
            LogicalRecord {
                logical_id: [0x31; 32],
                payload_id: [0x32; 32],
                schema: 0x8000,
                payload_digest: [0x33; 48],
                deadline,
            },
            deadline + 1,
        )),
        replay: replay.clone(),
    };
    assert_eq!(both.encode(), row("receive_frame_both"));
    let decoded = Frame::decode(&row("receive_frame_both")).unwrap();
    assert_eq!(decoded.encode(), row("receive_frame_both"));
    let lone = Frame {
        logical: None,
        replay,
    };
    assert_eq!(lone.encode(), row("receive_frame_replay"));
    assert!(Frame::decode(&row("receive_frame_replay"))
        .unwrap()
        .logical
        .is_none());
    for name in ["receive_frame_mask_01", "receive_frame_mask_00"] {
        let refused = Frame::decode(&row(name)).err();
        assert_eq!(refused, Some(log::Error::Corrupt), "{name}");
        let status = crate::Error::from(refused.unwrap());
        assert_eq!(status, crate::Error::Rejected, "{name} is status 8");
    }
}
