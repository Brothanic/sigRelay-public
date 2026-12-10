//! The real `p` component against MemoryPending (API freeze §7 L4 row) on the fault model:
//! D-1 batches, refresh in place, refusals before any write, the 256-row cap, shifting
//! indices, the maximum row, compaction and the settle helpers.
use super::memory::MemoryPending;
use super::*;
use PendingOp::{Put, Remove};

struct World {
    r: PendingRows,
    fs: FaultFs,
    random: Counter,
    image: PendingImage,
    oracle: MemoryPending,
}
impl World {
    fn new() -> Self {
        Self {
            r: rows(1),
            fs: FaultFs::new(7),
            random: Counter::default(),
            image: PendingImage::default(),
            oracle: MemoryPending::new(BINDING, DIRECTION),
        }
    }
    fn run(&mut self, ops: Vec<PendingOp>) -> Result<(), Error> {
        let out = self.quiet(ops);
        agree(&self.r, &self.fs, &self.image, &self.oracle);
        out
    }
    /// The same without reading every row back.
    fn quiet(&mut self, ops: Vec<PendingOp>) -> Result<(), Error> {
        let d = delta(ops);
        let expected = self.oracle.apply(&d);
        let before = self.fs.calls();
        let got = commit(&mut self.fs, &mut self.random, |io| {
            self.r.apply(io, &self.image, &d)
        });
        assert_eq!(got.as_ref().err(), expected.as_ref().err());
        match got {
            Ok(next) => self.image = next,
            // A refusal writes nothing.
            Err(_) => assert!(self.fs.trace()[before as usize..]
                .iter()
                .all(|c| !c.op.mutates())),
        }
        expected
    }
    fn fill(&mut self, n: u16) {
        for l in 0..n {
            self.quiet(vec![Put(row(l))]).unwrap();
        }
        agree(&self.r, &self.fs, &self.image, &self.oracle);
    }
}

#[test]
fn removes_plus_one_put_in_one_batch() {
    let mut w = World::new();
    w.fill(256);
    assert_eq!(w.image.directory.len(), MAX_ROWS);
    // 256 removes and one put: one commit, one appended frame.
    let mut ops: Vec<PendingOp> = (0..256).map(|l| Remove(id(l, 0))).collect();
    ops.push(Put(row_with(300, 1, 256, 5000)));
    let before = mutations(&w.fs);
    w.run(ops).unwrap();
    assert_eq!(w.image.directory.len(), 1);
    assert_eq!(mutations(&w.fs) - before, 2, "one append and its sync");
    assert_eq!(
        w.image.head.live_bytes,
        HEADER_LEN + w.image.directory[0].size()
    );
}

#[test]
fn final_cap_and_order() {
    let mut w = World::new();
    w.fill(256);
    // A fresh 257th row is refused; with one remove it goes last.
    assert_eq!(w.quiet(vec![Put(row(256))]), Err(Error::Invalid));
    w.run(vec![Remove(id(3, 0)), Put(row(257))]).unwrap();
    assert_eq!(w.image.directory.len(), MAX_ROWS);
    assert_eq!(
        w.image.directory.last().unwrap().identity.logical_id,
        id(257, 0)
    );
}

#[test]
fn refresh_replaces_in_place() {
    let mut w = World::new();
    w.fill(3);
    let old = w.image.clone();
    let p = row(1);
    // Same identity and content; attempts [a] -> [a, b] with b in the envelope.
    let longer = row_from(1, vec![p.attempts[0], id(1, 9)], 256, p.identity.deadline);
    w.run(vec![Put(longer)]).unwrap();
    assert_eq!(w.image.identities(), old.identities());
    let (a, b) = (&old.directory[1], &w.image.directory[1]);
    assert!(b.offset == old.head.committed_length && b.length == a.length + 32);
    assert_eq!(
        w.image.head.live_bytes,
        old.head.live_bytes - a.size() + b.size()
    );
    // The refreshed row reads back; the others did not move.
    assert_eq!(w.image.directory[0], old.directory[0]);
    assert_eq!(w.image.directory[2], old.directory[2]);
}

#[test]
fn refresh_lineage_refusals_before_any_append() {
    let mut w = World::new();
    w.fill(2);
    let deadline = row(1).identity.deadline;
    let (a, b, c) = (id(1, 2), id(1, 3), id(1, 4));
    // Take the stored row to [a, b] first, so truncation has something to drop.
    w.run(vec![Put(row_from(1, vec![a, b], 256, deadline))])
        .unwrap();
    let good = row_from(1, vec![a, b, c], 256, deadline);
    let cases: Vec<(&str, Pending)> = vec![
        ("same attempts", row_from(1, vec![a, b], 256, deadline)),
        ("truncated attempts", row_from(1, vec![a], 256, deadline)),
        (
            "replaced attempts",
            row_from(1, vec![a, c, id(1, 5)], 256, deadline),
        ),
        (
            "reordered attempts",
            row_from(1, vec![b, a, c], 256, deadline),
        ),
        (
            "changed content",
            row_from(1, vec![a, b, c], 1024, deadline),
        ),
        (
            "changed deadline",
            row_from(1, vec![a, b, c], 256, deadline + 1),
        ),
        ("changed payload", {
            let mut q = good.clone();
            q.identity.payload_id = id(1, 99);
            q
        }),
        ("invalid envelope", {
            let mut q = good.clone();
            q.envelope[30] ^= 1;
            q
        }),
    ];
    for (what, p) in cases {
        assert_eq!(w.run(vec![Put(p)]), Err(Error::Invalid), "{what}");
    }
    w.run(vec![Put(good)]).unwrap();
}

#[test]
fn delta_rules_on_push_and_check() {
    let mut d = PendingDelta::default();
    d.push(Remove(id(1, 0))).unwrap();
    assert_eq!(
        d.push(Remove(id(1, 0))),
        Err(Error::Invalid),
        "duplicate remove"
    );
    assert_eq!(d.push(Put(row(1))), Err(Error::Invalid), "put after remove");
    d.push(Put(row(2))).unwrap();
    assert_eq!(d.push(Put(row(3))), Err(Error::Invalid), "second put");
    assert_eq!(
        d.push(Remove(id(2, 0))),
        Err(Error::Invalid),
        "remove after put"
    );
    let mut d = PendingDelta::default();
    for l in 0..256 {
        d.push(Remove(id(l, 0))).unwrap();
    }
    assert_eq!(
        d.push(Remove(id(0, 5))),
        Err(Error::Invalid),
        "257th remove"
    );
    assert_eq!(d.as_slice().len(), 256);
    // check: absent removes, an old row for a fresh id, and none for a present one.
    let dir = [row(1).identity];
    let check = |ops: Vec<PendingOp>, old: Option<&Pending>| {
        delta(ops).check(&dir, old, &BINDING, DIRECTION)
    };
    assert_eq!(check(vec![Remove(id(9, 0))], None), Err(Error::Invalid));
    assert_eq!(check(vec![Put(row(2))], Some(&row(1))), Err(Error::Invalid));
    assert_eq!(
        check(vec![Remove(id(1, 0))], Some(&row(1))),
        Err(Error::Invalid)
    );
    assert_eq!(check(vec![Put(row(1))], None), Err(Error::Invalid));
    assert_eq!(check(vec![Put(row(2)), Remove(id(1, 0))], None), Ok(()));
    // An oversized directory is refused before any work that scales with it (L4-ASTRA-02).
    let big: Vec<SendIdentity> = (0..100_000u32)
        .map(|i| SendIdentity {
            logical_id: id((i >> 16) as u16, i as u16),
            ..row(0).identity
        })
        .collect();
    for n in [MAX_ROWS + 1, big.len()] {
        let got = PendingDelta::default().check(&big[..n], None, &BINDING, DIRECTION);
        assert_eq!(got, Err(Error::Invalid), "{n} distinct entries");
    }
    let other = delta(vec![Put(row(2))]).check(&dir, None, &[2; 32], DIRECTION);
    assert_eq!(other, Err(Error::Invalid), "row bound to another context");
    // Order independence: the same batch in either order gives the same rows.
    let mut a = World::new();
    let mut b = World::new();
    a.fill(4);
    b.fill(4);
    a.run(vec![Remove(id(0, 0)), Put(row(9)), Remove(id(2, 0))])
        .unwrap();
    b.run(vec![Put(row(9)), Remove(id(2, 0)), Remove(id(0, 0))])
        .unwrap();
    assert_eq!(a.image.identities(), b.image.identities());
}

#[test]
fn indices_shift_and_removes_read_nothing() {
    let mut w = World::new();
    w.fill(5);
    // Removes alone read and write nothing.
    let d = delta(vec![Remove(id(1, 0)), Remove(id(3, 0))]);
    let (calls, image) = (w.fs.calls(), w.image.clone());
    let next = commit(&mut w.fs, &mut w.random, |io| w.r.apply(io, &image, &d)).unwrap();
    assert_eq!(w.fs.calls(), calls);
    w.oracle.apply(&d).unwrap();
    w.image = next;
    let at = |i| {
        w.r.at(&w.fs, &w.image, i)
            .unwrap()
            .map(|p| p.identity.logical_id)
    };
    assert_eq!(
        [at(0), at(1), at(2), at(3)],
        [Some(id(0, 0)), Some(id(2, 0)), Some(id(4, 0)), None]
    );
    // A send: drop the expired rows, add one; the survivors keep their order.
    let mut legacy: Vec<Id> = w
        .oracle
        .rows
        .iter()
        .map(|p| p.identity.logical_id)
        .collect();
    legacy.retain(|i| *i != id(2, 0));
    legacy.push(id(8, 0));
    w.run(vec![Remove(id(2, 0)), Put(row(8))]).unwrap();
    let ids: Vec<Id> = w.image.identities().iter().map(|i| i.logical_id).collect();
    assert_eq!(ids, legacy);
    // Removing every row keeps the generation; live bytes fall back to the header.
    w.run(vec![Remove(id(0, 0)), Remove(id(4, 0)), Remove(id(8, 0))])
        .unwrap();
    assert!(!w.image.head.is_empty() && w.image.head.live_bytes == HEADER_LEN);
}

#[test]
fn maximum_row_round_trips() {
    let p = max_row(1);
    assert_eq!(rows::encode_row(&p).unwrap().len(), 1 + 67_200);
    let mut w = World::new();
    w.run(vec![Put(p)]).unwrap();
    assert_eq!(w.image.directory[0].length, MAX_FRAME_L);
    let mut too_big = max_row(2);
    too_big.attempts.push(id(2, 2000));
    assert_eq!(rows::encode_row(&too_big).err(), Some(Error::Invalid));
}

#[test]
fn compaction_streams_rows_into_the_next_generation() {
    let mut w = World::new();
    w.fill(4);
    w.run(vec![Remove(id(1, 0))]).unwrap();
    let old = w.image.clone();
    let next = commit(&mut w.fs, &mut w.random, |io| w.r.compact(io, &old)).unwrap();
    assert_eq!(next.head.generation, old.head.generation + 1);
    assert_eq!(next.head.committed_length, next.head.live_bytes);
    assert_eq!(next.head.live_bytes, old.head.live_bytes);
    w.image = next.clone();
    agree(&w.r, &w.fs, &w.image, &w.oracle);
    assert_eq!(
        w.r.obsolete(&old.head, &next.head).unwrap(),
        Some(w.r.file_name(0))
    );
    assert!(w.r.is_orphan(&w.r.file_name(0), &next.head).unwrap());
    assert!(!w.r.is_orphan(&w.r.file_name(1), &next.head).unwrap());
    assert!(!w.r.is_orphan("v2-p-00000000.pnd", &next.head).unwrap());
    // Writes continue in G+1; an empty image compacts to itself.
    w.run(vec![Put(row(9))]).unwrap();
    assert_eq!(w.image.head.generation, 1);
    let empty = PendingImage::default();
    assert_eq!(
        commit(&mut w.fs, &mut w.random, |io| w.r.compact(io, &empty)),
        Ok(empty)
    );
    // The trigger.
    let h = |c, l| PendingHead {
        generation: 0,
        committed_length: c,
        live_bytes: l,
    };
    assert!(!h(2 * 200 + COMPACTION_SLACK, 200).needs_compaction());
    assert!(h(2 * 200 + COMPACTION_SLACK + 1, 200).needs_compaction());
}

#[test]
fn settle_helpers_check_and_trim_the_named_generation() {
    let mut w = World::new();
    w.fill(2);
    let head = w.image.head;
    let name = w.r.file_name(0);
    PendingStore::<FaultFs>::check_prefix(&w.r, &w.fs, &head).unwrap();
    // An uncommitted tail is trimmed and synced.
    let mut bytes = w.fs.get(&name).unwrap();
    bytes.extend([7; 50]);
    w.fs.put(&name, &bytes);
    w.r.trim(&mut w.fs, &head).unwrap();
    assert_eq!(w.fs.get(&name).unwrap().len() as u64, head.committed_length);
    // Short, missing, or a wrong header is corrupt.
    w.fs.put(&name, &bytes[..head.committed_length as usize - 1]);
    assert_eq!(w.r.check_prefix(&w.fs, &head), Err(Error::Corrupt));
    w.fs.put(&name, &bytes);
    w.fs.corrupt(&name, 3, 1);
    assert_eq!(w.r.check_prefix(&w.fs, &head), Err(Error::Corrupt));
    w.fs.delete(&name);
    assert_eq!(w.r.check_prefix(&w.fs, &head), Err(Error::Corrupt));
    let bad = PendingHead {
        live_bytes: 1,
        ..head
    };
    assert_eq!(w.r.named(&bad), Err(Error::Corrupt));
    assert_eq!(w.r.named(&PendingHead::default()), Ok(None));
    // The constructor binds a §1.1 view, a valid context and a messaging direction.
    let ctx = context(0);
    let key = || Zeroizing::new(KEY);
    assert!(PendingRows::new(&ctx, [0; 32], DIRECTION, key()).is_err());
    assert!(PendingRows::new(&ctx, BINDING, 0x8302, key()).is_err());
    assert!(PendingRows::new(&ctx, BINDING, 0x8301, key()).is_ok());
}
