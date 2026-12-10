//! Power loss at every call of a `p` write and of a compaction (C3a model). Until its root is
//! published the old image stays the durable one: after reboot and settle (check, trim and
//! sweep against the old head) every old row reads, and a retry writes exactly the bytes of
//! a run that never crashed. A completed compaction restarts at either root until G is
//! retired; after retirement only the new root reads.
use super::memory::MemoryPending;
use super::*;
use crate::fs::model::Crash;
use PendingOp::{Put, Remove};

struct Case {
    name: &'static str,
    base: FaultFs,
    old: PendingImage,
    oracle: MemoryPending,
    op: Op,
}
enum Op {
    Apply(PendingDelta),
    Compact,
}

fn run(r: &PendingRows, case: &Case, fs: &mut FaultFs) -> Result<PendingImage, Error> {
    let mut random = Counter(1000);
    commit(fs, &mut random, |io| match &case.op {
        Op::Apply(d) => r.apply(io, &case.old, d),
        Op::Compact => r.compact(io, &case.old),
    })
}

/// Settle against `head`: the named prefix, the trim, the sweep of orphan generations, and
/// the directory sync, which design §1.10 step 5 requires even when this call removed nothing:
/// an earlier attempt's unlink may have taken effect without becoming durable.
fn settle(r: &PendingRows, fs: &mut FaultFs, head: &PendingHead) -> Result<(), Error> {
    r.trim(fs, head)?;
    for e in fs.list()? {
        if r.is_orphan(&e.name, head)? {
            fs.remove(&e.name)?;
        }
    }
    fs.sync_dir()?;
    Ok(())
}

fn files(fs: &FaultFs) -> Vec<(String, Vec<u8>)> {
    fs.names()
        .into_iter()
        .map(|n| (n.clone(), fs.get(&n).unwrap()))
        .collect()
}

fn cases(r: &PendingRows) -> Vec<Case> {
    let mut out = Vec::new();
    let mut fs = FaultFs::new(11);
    let mut random = Counter::default();
    let mut image = PendingImage::default();
    let mut oracle = MemoryPending::new(BINDING, DIRECTION);
    let mut case = |name, fs: &FaultFs, image: &PendingImage, oracle: &MemoryPending, op| {
        let mut o = MemoryPending::new(BINDING, DIRECTION);
        o.rows = oracle.rows.clone();
        out.push(Case {
            name,
            base: fs.fork(),
            old: image.clone(),
            oracle: o,
            op,
        });
    };
    case(
        "first put",
        &fs,
        &image,
        &oracle,
        Op::Apply(delta(vec![Put(row(0))])),
    );
    for l in 0..4 {
        let d = delta(vec![Put(row(l))]);
        oracle.apply(&d).unwrap();
        image = commit(&mut fs, &mut random, |io| r.apply(io, &image, &d)).unwrap();
    }
    case(
        "put",
        &fs,
        &image,
        &oracle,
        Op::Apply(delta(vec![Remove(id(0, 0)), Put(row(9))])),
    );
    let refresh = row_from(
        2,
        vec![row(2).attempts[0], id(2, 9)],
        256,
        row(2).identity.deadline,
    );
    case(
        "refresh",
        &fs,
        &image,
        &oracle,
        Op::Apply(delta(vec![Put(refresh)])),
    );
    let d = delta(vec![Remove(id(1, 0))]);
    oracle.apply(&d).unwrap();
    image = commit(&mut fs, &mut random, |io| r.apply(io, &image, &d)).unwrap();
    case("compaction", &fs, &image, &oracle, Op::Compact);
    out
}

fn matrix(crashes: &[(Crash, u64)], only: Option<&str>) {
    let r = rows(1);
    for case in cases(&r)
        .into_iter()
        .filter(|c| only.is_none_or(|n| n == c.name))
    {
        let mut clean = case.base.fork();
        let start = clean.calls();
        let expected = run(&r, &case, &mut clean).unwrap();
        for k in 0..clean.calls() - start {
            for (crash, seed) in crashes {
                let what = format!("{}: power off after call {k}, {crash:?} {seed}", case.name);
                let mut fs = case.base.fork();
                fs.power_off_after(start + k);
                let _ = run(&r, &case, &mut fs);
                fs.reseed(*seed);
                fs.reboot(*crash);
                settle(&r, &mut fs, &case.old.head).unwrap();
                agree(&r, &fs, &case.old, &case.oracle);
                assert_eq!(run(&r, &case, &mut fs).as_ref(), Ok(&expected), "{what}");
                assert_eq!(files(&fs), files(&clean), "{what}");
            }
        }
        // The completed write is durable: only synced bytes and names survive.
        let mut survivor = clean.fork();
        survivor.reboot(Crash::Drop);
        assert_eq!(files(&survivor), files(&clean), "{}", case.name);
        settle(&r, &mut survivor.fork(), &expected.head).unwrap();
        if matches!(case.op, Op::Compact) {
            either_root(&r, &mut survivor, &case, &expected);
        }
    }
}

/// After a durable compaction both roots read until G is retired; then only G+1 does.
fn either_root(r: &PendingRows, fs: &mut FaultFs, case: &Case, new: &PendingImage) {
    agree(r, fs, &case.old, &case.oracle);
    agree(r, fs, new, &case.oracle);
    let retired = r.obsolete(&case.old.head, &new.head).unwrap().unwrap();
    fs.remove(&retired).unwrap();
    fs.sync_dir().unwrap();
    fs.reboot(Crash::Drop);
    agree(r, fs, new, &case.oracle);
    assert_eq!(
        r.at(&*fs, &case.old, 0).err(),
        Some(Error::Corrupt),
        "G is gone"
    );
}

/// L4-ASTRA-03: a durable orphan G+1 whose unlink takes effect while the directory sync fails
/// without effect. The same-process retry finds no orphan but still syncs the directory, so a
/// power loss cannot restore G+1, and the next compaction can create it again.
#[test]
fn settle_retry_syncs_the_directory_after_a_failed_sweep() {
    use crate::fs::model::{Effect, Op as Call};
    let r = rows(1);
    let case = cases(&r)
        .into_iter()
        .find(|c| c.name == "compaction")
        .unwrap();
    let mut fs = case.base.fork();
    let expected = run(&r, &case, &mut fs).unwrap();
    // The compaction is durable but its root was never published: G+1 is an orphan.
    fs.reboot(Crash::Drop);
    let g1 = r.file_name(expected.head.generation);
    assert!(fs.names().contains(&g1));
    let mut probe = fs.fork();
    let start = probe.calls();
    settle(&r, &mut probe, &case.old.head).unwrap();
    let sync = probe.trace()[start as usize..]
        .iter()
        .find(|c| c.op == Call::SyncDir)
        .unwrap()
        .index;
    fs.fail_at(sync, FsError::Io, Effect::None);
    assert_eq!(
        settle(&r, &mut fs, &case.old.head),
        Err(Error::Fs(FsError::Io))
    );
    assert!(!fs.names().contains(&g1), "the unlink took effect");
    settle(&r, &mut fs, &case.old.head).unwrap();
    fs.reboot(Crash::Drop);
    assert!(
        !fs.names().contains(&g1),
        "the retry made the unlink durable"
    );
    agree(&r, &fs, &case.old, &case.oracle);
    assert_eq!(run(&r, &case, &mut fs), Ok(expected));
}

#[test]
fn compaction_power_loss_drop() {
    matrix(&[(Crash::Drop, 0)], Some("compaction"));
}

#[test]
#[ignore = "crash matrix: every call of every case under four crash models"]
fn power_loss_at_every_call_keeps_the_old_image() {
    matrix(
        &[
            (Crash::Drop, 0),
            (Crash::Keep, 0),
            (Crash::Random, 1),
            (Crash::Random, 2),
        ],
        None,
    );
}
