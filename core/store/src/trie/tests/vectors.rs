//! Replays test-vectors/store-trie-v1.tsv (spec/vectors/store_trie.py, an independent
//! Python reference): every format row, then every scripted scenario step, byte for
//! byte (heads, whole-file digests, lookups and refusals).
use super::super::crypt::{open, page_digest, seal};
use super::super::format::Page;
use super::*;
use sha2::{Digest, Sha384};

const TSV: &str = include_str!("../../../../../test-vectors/store-trie-v1.tsv");
const SUMS: &str = include_str!("../../../../../test-vectors/store-trie-v1.sha384");

fn domain(name: &str) -> Domain {
    Domain::ALL
        .into_iter()
        .find(|d| d.name() == name.as_bytes())
        .unwrap()
}

fn kind(name: &str) -> Kind {
    match name {
        "x" => Kind::X,
        "y" => Kind::Y,
        _ => panic!("kind {name}"),
    }
}

fn num(s: &str) -> u64 {
    s.parse().unwrap()
}

fn arr<const N: usize>(s: &str) -> [u8; N] {
    unhex(s).try_into().unwrap()
}

#[test]
fn vector_file_matches_its_pin() {
    let digest = hex(&Sha384::digest(TSV.as_bytes()));
    assert_eq!(SUMS, format!("{digest}  store-trie-v1.tsv\n"));
}

#[test]
fn format_rows() {
    let mut seen = 0;
    for line in TSV.lines() {
        let (name, value) = line.split_once('\t').unwrap();
        let f: Vec<&str> = value.split(' ').collect();
        seen += 1;
        match name {
            "context" => {
                assert_eq!(
                    f,
                    [
                        hex(&CONTEXT.tuple),
                        hex(&CONTEXT.environment),
                        hex(&CONTEXT.namespace),
                        hex(&CONTEXT.incarnation)
                    ]
                );
            }
            "tag" => assert_eq!(domain(f[0]).tag(), arr::<1>(f[1])[0]),
            "key" => {
                let kfp = arr::<32>(f[1]);
                let key = HmacKeys(&kfp).key(domain(f[0]), &unhex(f[2])).unwrap();
                assert_eq!(hex(&key), f[3]);
            }
            "entry" => {
                let e = Entry {
                    key: arr(f[0]),
                    tag: num(f[1]) as u8,
                    index: num(f[2]),
                };
                assert_eq!(hex(&e.encode()), f[3]);
            }
            "nibble" => assert_eq!(
                u64::from(nibble(&arr(f[0]), num(f[1]) as u8).unwrap()),
                num(f[2])
            ),
            "header" => {
                let ctx = context(num(f[0]) as u8);
                let h = generation_header(&ctx, kind(f[1]), num(f[2]) as u32).unwrap();
                assert_eq!(hex(&h), f[3]);
            }
            "view" => view_row(&f),
            "head" => head_row(&f),
            "page" => page_row(&f),
            "frame" => frame_row(&f),
            "sc" => seen -= 1,
            _ => panic!("unknown row {name}"),
        }
    }
    assert_eq!(seen, 38);
}

/// Round 3 (IMPLB-ASTRA-05): the reference refuses the same views, and keeps byte 114.
fn view_row(f: &[&str]) {
    let c = CONTEXT;
    let view = num(f[0]) as u8;
    let context = FileContext::new(c.tuple, c.environment, c.namespace, c.incarnation, view);
    match (f[1], context) {
        ("ok", Ok(context)) => {
            let header = generation_header(&context, Kind::Y, 0).unwrap();
            assert_eq!(hex(&header[114..115]), f[2]);
        }
        ("invalid", Err(Error::Invalid)) => {}
        (want, got) => panic!("view {view}: expected {want}, got {got:?}"),
    }
}

fn head_row(f: &[&str]) {
    let head = Head {
        generation: num(f[0]) as u32,
        committed_length: num(f[1]),
        live_bytes: num(f[2]),
        entries: num(f[3]),
        dangling_bound: num(f[4]),
        root_offset: num(f[5]),
        root_length: num(f[6]) as u32,
        root_digest: arr(f[7]),
    };
    assert_eq!(hex(&head.encode()), f[8]);
    assert_eq!(Head::decode(&unhex(f[8])).unwrap(), head);
    assert_eq!(head.needs_compaction(), f[9] == "1");
}

fn page_row(f: &[&str]) {
    let depth = num(f[1]) as u8;
    let plain = unhex(f[2]);
    let path = [7u8; 16];
    let page = Page::decode(&plain, depth, &path, Kind::Y, &wide()).unwrap();
    assert_eq!(matches!(page, Page::Leaf(_)), f[0] == "leaf");
    assert_eq!(page.encode(depth).unwrap(), plain);
}

fn frame_row(f: &[&str]) {
    let (k, view, generation, offset) = (kind(f[0]), num(f[1]) as u8, num(f[2]) as u32, num(f[3]));
    let ctx = context(view);
    let header = generation_header(&ctx, k, generation).unwrap();
    let kidx = arr::<32>(f[4]);
    let frame = seal(&kidx, &header, offset, arr(f[5]), &unhex(f[6])).unwrap();
    assert_eq!(hex(&frame), f[7]);
    assert_eq!(
        hex(&page_digest(k, &ctx, generation, offset, &frame).unwrap()),
        f[8]
    );
    assert_eq!(hex(&open(&kidx, &header, offset, &frame).unwrap()), f[6]);
    let mut bad = frame.clone();
    let last = bad.len() - 1;
    bad[last] ^= 1;
    assert!(open(&kidx, &header, offset, &bad).is_err());
    assert!(open(&kidx, &header, offset + 1, &frame).is_err());
}

/// One scenario's state on the implementation under test.
struct Run {
    kind: Kind,
    context: FileContext,
    kidx: [u8; 32],
    kfp: Option<[u8; 32]>,
    keymap: KeyTable,
    store: FaultFs,
    random: Counter,
    head: Head,
    ranges: Ranges,
    targets: Table,
    needs: Option<bool>,
}

impl Run {
    fn begin(f: &[&str]) -> Self {
        let kfp = f[4].strip_prefix("hmac:").map(arr::<32>);
        assert!(kfp.is_some() || f[4] == "table");
        Self {
            kind: kind(f[1]),
            context: context(num(f[2]) as u8),
            kidx: arr(f[3]),
            kfp,
            keymap: KeyTable::default(),
            store: FaultFs::new(7),
            random: Counter::default(),
            head: Head::default(),
            ranges: Ranges::default(),
            targets: Table::default(),
            needs: None,
        }
    }

    fn step(&mut self, op: &str, f: &[&str]) {
        let hmac_keys = self.kfp.as_ref().map(HmacKeys);
        let keys: &dyn KeyFn = match &hmac_keys {
            Some(k) => k,
            None => &self.keymap,
        };
        let trie = Trie {
            kind: self.kind,
            context: &self.context,
            page_key: &self.kidx,
            keys,
        };
        match op {
            "keymap" => {
                let d = domain(f[0]);
                self.keymap.0.insert((d.tag(), unhex(f[1])), arr(f[2]));
            }
            "ranges" => {
                let v: Vec<u64> = f.iter().map(|s| num(s)).collect();
                let live = |i: usize| Live {
                    first: v[i],
                    n: v[i + 1],
                };
                self.ranges = Ranges {
                    h: live(0),
                    q: live(2),
                    e: live(4),
                    j: live(6),
                };
            }
            "target" => self.targets.set(
                domain(f[0]),
                num(f[1]),
                &unhex(f[2]),
                f[3] == "1",
                f[4] == "1",
            ),
            "untarget" => {
                self.targets.rows.remove(&(domain(f[0]).tag(), num(f[1])));
            }
            "insert" => {
                let parsed: Vec<(Domain, Vec<u8>, u64)> = match f[1] {
                    "-" => Vec::new(),
                    _ => f[1..]
                        .iter()
                        .map(|item| {
                            let p: Vec<&str> = item.split(':').collect();
                            (domain(p[0]), unhex(p[1]), num(p[2]))
                        })
                        .collect(),
                };
                let batch: Vec<Insert<'_>> = parsed
                    .iter()
                    .map(|(d, i, n)| Insert {
                        domain: *d,
                        identity: i,
                        index: *n,
                    })
                    .collect();
                let (head, ranges, targets) = (&self.head, &self.ranges, &self.targets);
                let r = commit(&mut self.store, &mut self.random, |io| {
                    trie.insert(io, head, ranges, &batch, targets)
                });
                self.head = outcome(f[0], r, self.head);
            }
            "needs" => self.needs = Some(f[0] == "1"),
            "compact" => {
                assert_eq!(self.needs.take(), Some(self.head.needs_compaction()));
                let (head, ranges) = (&self.head, &self.ranges);
                let r = commit(&mut self.store, &mut self.random, |io| {
                    trie.compact(io, head, ranges)
                });
                self.head = outcome(f[0], r, self.head);
            }
            "bulk" => {
                for name in self.store.names() {
                    self.store.delete(&name);
                }
                // Through the public constructor: an unknown tag or an index of 2^56 or more
                // is refused before bulk load is reached (and so before any write).
                let entries: Result<Vec<Entry>, Error> = match f[1] {
                    "-" => Ok(Vec::new()),
                    _ => f[1..]
                        .iter()
                        .map(|item| {
                            let p: Vec<&str> = item.split(':').collect();
                            let domain = Domain::from_tag(num(p[1]) as u8).ok_or(Error::Invalid)?;
                            Entry::new(arr(p[0]), domain, num(p[2]))
                        })
                        .collect(),
                };
                let ranges = &self.ranges;
                let r = entries.and_then(|entries| {
                    commit(&mut self.store, &mut self.random, |io| {
                        trie.bulk_load(io, ranges, entries)
                    })
                });
                self.head = outcome(f[0], r, self.head);
            }
            "dangling" => self.head.add_dangling(num(f[0])),
            "find" => {
                let r = trie.find(
                    &self.store,
                    &self.head,
                    &self.ranges,
                    domain(f[0]),
                    &unhex(f[1]),
                    &self.targets,
                );
                let got = match r {
                    Ok(None) => "absent".to_string(),
                    Ok(Some(hit)) => format!(
                        "{}:{}:{}",
                        hit.index,
                        u8::from(hit.status.live),
                        u8::from(hit.status.consistent)
                    ),
                    Err(Error::Corrupt) => "corrupt".to_string(),
                    Err(Error::Invalid) => "invalid".to_string(),
                    Err(e) => panic!("find error {e:?}"),
                };
                assert_eq!(got, f[2]);
            }
            "corrupt" => {
                assert!(self
                    .store
                    .corrupt(f[0], num(f[1]) as usize, num(f[2]) as u8));
            }
            "expect" => {
                assert_eq!(hex(&self.head.encode()), f[0]);
                let files: Vec<String> = files(&self.store)
                    .iter()
                    .map(|(n, d)| format!("{n}:{}:{}", d.len(), hex(&Sha384::digest(d))))
                    .collect();
                let files = if files.is_empty() {
                    "-".to_string()
                } else {
                    files.join(" ")
                };
                assert_eq!(files, f[1..].join(" "));
            }
            "file" => assert_eq!(hex(&files(&self.store)[f[0]]), f[1]),
            _ => panic!("unknown op {op}"),
        }
    }
}

fn outcome(expected: &str, result: Result<Head, Error>, old: Head) -> Head {
    match (expected, result) {
        ("ok", Ok(head)) => head,
        ("corrupt", Err(Error::Corrupt)) | ("invalid", Err(Error::Invalid)) => old,
        (want, got) => panic!("expected {want}, got {got:?}"),
    }
}

#[test]
fn scenarios_replay_byte_for_byte() {
    let mut run: Option<Run> = None;
    let mut names = Vec::new();
    for line in TSV.lines() {
        let Some(value) = line.strip_prefix("sc\t") else {
            continue;
        };
        let (op, rest) = value.split_once(' ').unwrap_or((value, ""));
        let f: Vec<&str> = rest.split(' ').collect();
        match op {
            "begin" => {
                assert!(run.is_none());
                names.push(f[0].to_string());
                run = Some(Run::begin(&f));
            }
            "end" => {
                let r = run.take().unwrap();
                assert!(r.needs.is_none());
            }
            _ => run.as_mut().unwrap().step(op, &f),
        }
    }
    assert!(run.is_none());
    assert_eq!(
        names,
        [
            "x-basic",
            "y-split",
            "replace",
            "dead-junk",
            "dead-bulk",
            "collide",
            "bulk",
            "corrupt",
            "empty-compact",
            "receive",
            "index-limit",
            "ranges"
        ]
    );
}
