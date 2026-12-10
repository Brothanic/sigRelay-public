#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic,
    reason = "synthetic part fixtures and assertions"
)]
use super::*;

fn rows_of(seq: i64, env: &[u8]) -> Vec<PartRow> {
    let parts = split(env).unwrap();
    let n = parts.len() as i16;
    parts
        .iter()
        .enumerate()
        .map(|(i, c)| PartRow {
            seq,
            part: i as i16,
            nparts: n,
            ordinal: seq + 100,
            admitted: 7,
            expires: 9,
            chunk: c.to_vec(),
        })
        .collect()
}

#[test]
fn split_boundaries() {
    let counts = [
        (1, 1),
        (7_999, 1),
        (8_000, 1),
        (8_001, 2),
        (16_000, 2),
        (16_001, 3),
        (16_660, 3),
        (ENVELOPE_CAP, 3),
    ];
    for (len, n) in counts {
        let env: Vec<u8> = (0..len).map(|i| i as u8).collect();
        let parts = split(&env).unwrap();
        assert_eq!(parts.len(), n, "len {len}");
        assert!(parts[..n - 1].iter().all(|p| p.len() == CHUNK));
        assert_eq!(parts.concat(), env);
        // Round trip through validation.
        assert_eq!(assemble(&rows_of(5, &env)).unwrap().envelope, env);
    }
    assert_eq!(split(&[]), Err(Fault::Parts));
    assert_eq!(split(&vec![0; ENVELOPE_CAP + 1]), Err(Fault::Parts));
}

#[test]
fn validation_refuses_every_malformed_layout() {
    let env: Vec<u8> = (0..16_500).map(|i| (i % 251) as u8).collect();
    let good = rows_of(3, &env);
    assert_eq!(assemble(&good).unwrap().seq, 3);
    let mut cases: Vec<(&str, Vec<PartRow>)> = vec![
        ("missing middle", vec![good[0].clone(), good[2].clone()]),
        ("missing last", good[..2].to_vec()),
        (
            "duplicate",
            vec![good[0].clone(), good[1].clone(), good[1].clone()],
        ),
        ("extra part", [good.clone(), vec![good[2].clone()]].concat()),
    ];
    let mut c = good.clone();
    c[2].part = 3; // part ≥ nparts
    cases.push(("part ≥ nparts", c));
    let mut c = good.clone();
    c[1].nparts = 2;
    cases.push(("nparts differs", c));
    for (name, field) in [("ordinal", 0), ("admitted", 1), ("expires", 2), ("seq", 3)] {
        let mut c = good.clone();
        match field {
            0 => c[1].ordinal += 1,
            1 => c[1].admitted += 1,
            2 => c[1].expires += 1,
            _ => c[1].seq += 1,
        }
        cases.push((name, c));
    }
    let mut c = good.clone();
    c[0].chunk.pop(); // a non-last part shorter than 8000
    cases.push(("short middle", c));
    let mut c = good.clone();
    c[2].chunk.clear(); // empty last part
    cases.push(("empty last", c));
    let mut c = good.clone();
    c.swap(0, 1);
    cases.push(("out of order", c));
    let mut c = rows_of(4, &[1u8; 10]);
    c[0].nparts = 0;
    cases.push(("nparts 0", c));
    let mut c = rows_of(4, &[1u8; 10]);
    c[0].nparts = 4;
    cases.push(("nparts 4", c));
    let mut c = rows_of(4, &[1u8; 10]);
    c[0].part = -1;
    c[0].nparts = 1;
    cases.push(("negative part", c));
    // Three full parts exceed the envelope cap.
    let c: Vec<PartRow> = (0..3)
        .map(|i| PartRow {
            seq: 8,
            part: i,
            nparts: 3,
            ordinal: 1,
            admitted: 1,
            expires: 1,
            chunk: vec![0; CHUNK],
        })
        .collect();
    cases.push(("over cap", c));
    cases.push(("no rows", Vec::new()));
    for (name, rows) in cases {
        assert_eq!(assemble(&rows), Err(Fault::Parts), "{name}");
    }
}

#[test]
fn assemble_all_requires_exact_coverage() {
    let a = rows_of(1, &[1u8; 100]);
    let b = rows_of(2, &vec![2u8; 9_000]);
    let all = [a.clone(), b.clone()].concat();
    let msgs = assemble_all(&[1, 2], &all).unwrap();
    assert_eq!(msgs.len(), 2);
    assert_eq!(msgs[1].envelope.len(), 9_000);
    // An identity without parts (an aborted admission's part-0 cannot appear, but a race or defect could).
    assert_eq!(assemble_all(&[1, 2, 3], &all), Err(Fault::Parts));
    // A row of an unselected identity.
    assert_eq!(assemble_all(&[1], &all), Err(Fault::Parts));
    assert_eq!(assemble_all(&[], &[]).unwrap(), Vec::new());
}
