//! Replays test-vectors/store-pending-v1.tsv (spec/vectors/store_pending.py, independent of
//! Rust): the header, head, entry and frame rows, then this profile's scenario step by step
//! (heads, directories and generation-file digests) through the real component.
use super::*;
use PendingOp::{Put, Remove};

const TSV: &str = include_str!("../../../../../test-vectors/store-pending-v1.tsv");
const SUMS: &str = include_str!("../../../../../test-vectors/store-pending-v1.sha384");

fn hexs(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn rows_named(name: &str) -> Vec<Vec<&'static str>> {
    TSV.lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(n, _)| *n == name)
        .map(|(_, v)| v.split(' ').collect())
        .collect()
}

#[test]
fn vector_file_matches_its_pin() {
    let digest = hexs(&Sha384::digest(TSV.as_bytes()));
    assert_eq!(SUMS, format!("{digest}  store-pending-v1.tsv\n"));
}

#[test]
fn format_rows() {
    let headers = rows_named("header");
    assert_eq!(headers.len(), 3);
    for f in headers {
        let r = rows(f[0].parse().unwrap());
        assert_eq!(hexs(&r.header(f[1].parse().unwrap())), f[2]);
    }
    let mut out = Vec::new();
    PendingHead {
        generation: 0x0102_0304,
        committed_length: 0x10078,
        live_bytes: 0x9abc,
    }
    .encode(&mut out)
    .unwrap();
    assert_eq!(rows_named("head"), [[hexs(&out).as_str()]]);
    let e = PendingEntry {
        identity: SendIdentity {
            logical_id: [0x11; 32],
            payload_id: [0x22; 32],
            deadline: 0x193_0000_0001,
        },
        offset: 0x78,
        length: 0x10629,
        digest: [0x33; 32],
    };
    let mut out = Vec::new();
    e.encode(&mut out).unwrap();
    assert_eq!(rows_named("entry"), [[hexs(&out).as_str()]]);
    let f = &rows_named("frame")[0];
    let nonce: [u8; 24] = std::array::from_fn(|i| i as u8);
    let (frame, entry) = rows(2)
        .seal(5, 4660, nonce, e.identity, b"\x01pending")
        .unwrap();
    assert_eq!([f[0], f[1], f[2]], ["2", "5", "4660"]);
    assert_eq!(
        (hexs(&frame), hexs(&entry.digest)),
        (f[3].to_owned(), f[4].to_owned())
    );
}

fn state(r: &PendingRows, fs: &FaultFs, image: &PendingImage) -> String {
    let mut h = Vec::new();
    image.head.encode(&mut h).unwrap();
    let mut d = Vec::new();
    for e in &image.directory {
        e.encode(&mut d).unwrap();
    }
    let file = fs.get(&r.file_name(image.head.generation)).unwrap();
    let d = if d.is_empty() {
        "-".to_owned()
    } else {
        hexs(&d)
    };
    format!("{} {} {}", hexs(&h), d, hexs(&Sha384::digest(&file)))
}

#[test]
fn scenario_steps() {
    let r = rows(1);
    let mut fs = FaultFs::new(1);
    let mut random = Counter::default();
    let mut image = PendingImage::default();
    let refresh = row_from(1, vec![id(1, 2), id(1, 9)], 256, 2001);
    let steps: Vec<(&str, Option<Vec<PendingOp>>)> = vec![
        ("put0", Some(vec![Put(row(0))])),
        ("put1", Some(vec![Put(row(1))])),
        ("put2", Some(vec![Put(row(2))])),
        ("refresh1", Some(vec![Put(refresh)])),
        ("remove0put3", Some(vec![Remove(id(0, 0)), Put(row(3))])),
        ("remove2", Some(vec![Remove(id(2, 0))])),
        ("compact", None),
    ];
    let expected = rows_named(&format!("{}_step", P::NAME));
    assert_eq!(expected.len(), steps.len());
    for ((name, ops), want) in steps.into_iter().zip(expected) {
        image = commit(&mut fs, &mut random, |io| match ops {
            Some(ops) => r.apply(io, &image, &delta(ops)),
            None => r.compact(io, &image),
        })
        .unwrap();
        assert_eq!(want[0], name);
        assert_eq!(state(&r, &fs, &image), want[1..].join(" "), "{name}");
    }
    let plain = rows::encode_row(&row(0)).unwrap();
    let want = &rows_named(&format!("{}_row", P::NAME))[0];
    assert_eq!(
        [want[1].to_owned(), want[2].to_owned()],
        [plain.len().to_string(), hexs(&Sha384::digest(&plain))]
    );
}
