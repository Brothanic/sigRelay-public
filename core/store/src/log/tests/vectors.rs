//! The independent C4 vectors (`spec/vectors/store_log.py`, test-vectors/store-log-v1.tsv):
//! the same public inputs must give byte-identical headers, digests, records, files and heads,
//! and the independent files must read back verified.
use super::*;
use sigrelay_protocol::messaging::HORIZON;

const TSV: &str = include_str!("../../../../../test-vectors/store-log-v1.tsv");

fn unhex(s: &str) -> Vec<u8> {
    let digit = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    s.as_bytes()
        .chunks_exact(2)
        .map(|p| digit(p[0]) << 4 | digit(p[1]))
        .collect()
}

/// The row `<profile>_<name>` of this build's wire profile.
fn row(name: &str) -> Vec<u8> {
    let key = format!("{}_{name}", P::NAME);
    let line = TSV
        .lines()
        .find(|l| l.split('\t').next() == Some(key.as_str()));
    unhex(
        line.unwrap_or_else(|| panic!("missing row {key}"))
            .split('\t')
            .nth(1)
            .unwrap(),
    )
}

/// Rows `<profile>_<prefix><file name>` against the live files of `fs`: length and SHA-384.
fn files_match(fs: &FaultFs, prefix: &str) {
    let key = format!("{}_{prefix}", P::NAME);
    let rows: Vec<&str> = TSV.lines().filter(|l| l.starts_with(&key)).collect();
    assert_eq!(rows.len(), fs.names().len(), "{prefix}");
    for name in fs.names() {
        let data = fs.get(&name).unwrap();
        let mut want = (data.len() as u64).to_be_bytes().to_vec();
        want.extend_from_slice(&Sha384::digest(&data));
        assert_eq!(row(&format!("{prefix}{name}")), want, "{name}");
    }
}

fn encoded(head: &Head, kind: Kind) -> Vec<u8> {
    let mut out = Vec::new();
    head.encode(kind, &mut out).unwrap();
    out
}

#[test]
fn headers_digests_and_seal_records_match() {
    let e = Scope::new(NAMESPACE, INCARNATION, 2, Kind::Receive).unwrap();
    assert_eq!(e.segment_header(7).unwrap(), row("segment_header_v2_e_7"));
    let q = Scope::new(NAMESPACE, INCARNATION, 1, Kind::Quarantine).unwrap();
    assert_eq!(q.meta_header().unwrap(), row("meta_header_v1_q"));
    let frame: Vec<u8> = (0..200u8).collect();
    assert_eq!(
        mmr::leaf(&q, 5, 3, 1234, &frame).unwrap().to_vec(),
        row("leaf_digest")
    );
    assert_eq!(
        mmr::node(&[0x11; 32], &[0x22; 32]).to_vec(),
        row("node_digest")
    );
    let seal = Seal {
        segment: 3,
        first_index: 0x0102_0304_0506_0708,
        records: 4227,
        max_deadline: (1 << 63) + 5,
        y_written: 12_681,
    };
    assert_eq!(seal.encode(), row("seal_record"));
    assert_eq!(Seal::decode(&row("seal_record")), Ok(seal));
}

#[test]
fn a_history_log_matches_byte_for_byte() {
    let sizes = [1, 2, 100, 16_423, 3, 4_096, 257];
    let (log, fs, _, head, all) = history(&sizes);
    assert_eq!(encoded(&head, Kind::History), row("h7_head"));
    assert_eq!(fs.get("v0-h-00000000.seg").unwrap(), row("h7_segment0"));
    assert_eq!(fs.get("v0-h.meta").unwrap(), row("h7_meta"));
    // The independent files verify under the independent head.
    let other = FaultFs::new(0);
    other.put("v0-h-00000000.seg", &row("h7_segment0"));
    other.put("v0-h.meta", &row("h7_meta"));
    let head = Head::decode(Kind::History, &mut &row("h7_head")[..]).unwrap();
    verify(&log, &other, &head, &all);
}

#[test]
fn a_receive_log_through_a_seal_and_an_eviction_matches() {
    let log = log(2, Kind::Receive);
    let mut fs = FaultFs::new(0);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let mut after_seal = None;
    while after_seal != Some(2) {
        let i = head.n;
        let mut t = Touched::default();
        let p = plaintext(i, 204);
        let frame = ReceiveFrame {
            plaintext: &p,
            deadline: 1_000_000 + (i * 7_919) % 5_000,
        };
        let y = |_: &FaultFs, _: u64, records: u32| Ok(3 * records);
        let next = log
            .append_receive(&mut fs, &mut rng, &head, frame, y, &mut t)
            .unwrap();
        t.sync(&mut fs).unwrap();
        after_seal = match after_seal {
            None if next.tail_segment == 1 => Some(0),
            None => None,
            Some(k) => Some(k + 1),
        };
        head = next;
    }
    assert_eq!(encoded(&head, Kind::Receive), row("e_head"));
    let index = log.last_leaf_of(&fs, &head, 0).unwrap();
    let seal = log.read(&fs, &head, index).unwrap().unwrap();
    let segment = fs.get("v2-e-00000000.seg").unwrap();
    let at = seal.offset as usize;
    assert_eq!(&segment[at..at + 73], &row("e_seal_frame")[..]);
    files_match(&fs, "e_file_");
    let floor = Seal::decode(&seal.plaintext).unwrap().max_deadline + HORIZON + 1;
    assert_eq!(log.evict_receive(&fs, &head, floor - 1), Ok(None));
    let (evicted, y) = log.evict_receive(&fs, &head, floor).unwrap().unwrap();
    let mut want = encoded(&evicted, Kind::Receive);
    want.extend_from_slice(&y.to_be_bytes());
    assert_eq!(want, row("e_evicted_head"));
}

#[test]
fn a_junk_log_past_the_window_matches() {
    let log = log(1, Kind::Junk);
    let mut fs = FaultFs::new(0);
    let mut rng = Nonces(0);
    let mut head = Head::default();
    let mut evicted = 0u64;
    for i in 0..420u64 {
        let mut t = Touched::default();
        let p = plaintext(i, 32_790 - (i as usize * 4_099) % 20_000);
        let (next, gone) = log
            .append_junk(&mut fs, &mut rng, &head, &p, &mut t)
            .unwrap();
        t.sync(&mut fs).unwrap();
        for name in log.obsolete(&head, &next).unwrap() {
            fs.remove(&name).unwrap();
        }
        fs.sync_dir().unwrap();
        evicted += gone;
        head = next;
    }
    assert_eq!(encoded(&head, Kind::Junk), row("j_head"));
    assert_eq!(evicted.to_be_bytes().to_vec(), row("j_evicted"));
    files_match(&fs, "j_file_");
}
