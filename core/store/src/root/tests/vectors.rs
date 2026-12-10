//! The independent root vectors (`spec/vectors/store_root.py`, test-vectors/store-root-v1.tsv):
//! the same public inputs give byte-identical subkeys, guard and roots, and each vector root
//! opens to the account it was built from.
use super::*;
use sigrelay_protocol::messaging::Position;

const TSV: &str = include_str!("../../../../../test-vectors/store-root-v1.tsv");

fn row(name: &str) -> Vec<u8> {
    let key = format!("{}_{name}", P::NAME);
    let value = TSV
        .lines()
        .find_map(|l| l.strip_prefix(key.as_str())?.strip_prefix('\t'))
        .unwrap_or_else(|| panic!("missing row {key}"));
    hex(value)
}

fn hex(value: &str) -> Vec<u8> {
    let digit = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|p| digit(p[0]) << 4 | digit(p[1]))
        .collect()
}

#[test]
fn bound_retired_envelopes_are_recognized_from_memory_and_file() {
    let check = |value: &str, profile| {
        let bytes = hex(value.trim());
        let fs = FaultFs::new(31);
        fs.put(ROOT, &bytes);
        assert_eq!(
            recognize(&bytes, &NS, profile).err(),
            Some(Error::FormatResetRequired)
        );
        assert_eq!(
            read(&fs, &NS, profile).err(),
            Some(Error::FormatResetRequired)
        );
    };
    let reference = include_str!("../../../../../test-vectors/protected-v1.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(name, _)| *name == P::NAME)
        .unwrap();
    check(reference.1, Profile::Reference);
    #[cfg(feature = "proto-network")]
    check(
        include_str!("../../protected/network/v1.hex"),
        Profile::Network,
    );
}

#[test]
fn subkeys_and_guard_match_the_independent_vectors() {
    let k = Subkeys {
        root: &R,
        incarnation: INC,
        namespace: NS,
    };
    let cases = [
        ("subkey_root", k.root_key().unwrap()),
        ("subkey_log_h0", k.log(log::Kind::History, 0).unwrap()),
        ("subkey_log_e2", k.log(log::Kind::Receive, 2).unwrap()),
        ("subkey_idx_x1", k.idx(trie::Kind::X, 1).unwrap()),
        ("subkey_idx_y2", k.idx(trie::Kind::Y, 2).unwrap()),
        ("subkey_pnd0", k.pending(0).unwrap()),
        ("subkey_fp1", k.fp(1).unwrap()),
    ];
    for (name, key) in cases {
        assert_eq!(row(name), key.to_vec(), "{name}");
    }
    assert_eq!(row("guard"), guard(&NS));
}

/// The populated reference view of the generator.
fn populated() -> Account {
    let mut a = reference();
    let v = &mut a.views[0];
    let peaks = |a: u8, b: u8| vec![[a; 32], [b; 32]];
    v.heads.h = log::Head {
        n: 3,
        tail_length: 400,
        peaks: peaks(0x31, 0x32),
        ..log::Head::default()
    };
    v.heads.e = log::Head {
        n: 5,
        tail_segment: 1,
        tail_length: 300,
        first_live_segment: 1,
        first_live_index: 2,
        aux1: 777,
        aux2: 0,
        peaks: peaks(0x51, 0x52),
    };
    v.heads.x = trie::Head {
        generation: 2,
        committed_length: 5000,
        live_bytes: 1000,
        entries: 7,
        dangling_bound: 1,
        root_offset: 300,
        root_length: 200,
        root_digest: [0x61; 32],
    };
    v.heads.y = trie::Head {
        committed_length: 240,
        live_bytes: 240,
        entries: 3,
        root_offset: 120,
        root_length: 116,
        root_digest: [0x62; 32],
        ..trie::Head::default()
    };
    v.heads.p = PendingHead {
        generation: 1,
        committed_length: 120 + 2 * 1004,
        // live = 120 + Σ(4 + L) over the two 1,000-byte frames.
        live_bytes: 120 + 2 * 1004,
    };
    let entry = |l: u8, deadline, offset| PendingEntry {
        identity: SendIdentity {
            logical_id: [l; 32],
            payload_id: [l + 1; 32],
            deadline,
        },
        offset,
        length: 1000,
        digest: [l + 2; 32],
    };
    let s = &mut v.state;
    s.revision = 9;
    s.core.floor = 123_456;
    s.core.processed = Position { seq: 5, ordinal: 4 };
    s.cursor = Position { seq: 3, ordinal: 2 };
    s.directory = vec![entry(0x71, 5000, 120), entry(0x74, 6000, 1124)];
    s.counters = Counters {
        q_repeats: 1,
        j_repeats: 2,
        j_unrecorded: 3,
        j_day: 4,
        j_day_records: 5,
        j_day_bytes: 335,
    };
    a
}

#[test]
fn roots_match_the_independent_vectors() {
    #[allow(unused_mut, reason = "network only with proto-network")]
    let mut cases = vec![
        ("reference_empty_root", reference()),
        ("reference_populated_root", populated()),
    ];
    #[cfg(feature = "proto-network")]
    cases.push(("network_empty_root", network()));
    for (name, a) in cases {
        let want = row(name);
        assert_eq!(sealed(&a), want, "{name}");
        assert!(same(&opened(&want, a.profile).unwrap(), &a), "{name}");
    }
}
