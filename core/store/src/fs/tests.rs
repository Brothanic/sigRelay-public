#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "synthetic file system fixtures"
)]
use super::conformance::{self, Directory, Failure};
use super::model::{Crash, Effect, FaultFs, Op};
use super::*;
use std::collections::BTreeSet;

fn file(fs: &FaultFs, name: &str) -> Vec<u8> {
    let n = usize::try_from(fs.size(name).unwrap()).unwrap();
    let mut buf = vec![0; n];
    fs.read_at(name, 0, &mut buf).unwrap();
    buf
}

#[test]
fn names_are_flat_and_exact() {
    for good in [
        "root.enc",
        "state.lock",
        "v0-h-00000000.seg",
        "v2-x.meta",
        "a",
        "state.migrating",
    ] {
        assert!(valid_name(good), "{good}");
    }
    let long = "a".repeat(MAX_NAME + 1);
    for bad in [
        "",
        ".",
        "..",
        ".hidden",
        "a/b",
        "../x",
        "Root.enc",
        "a b",
        "é",
        long.as_str(),
    ] {
        assert!(!valid_name(bad), "{bad}");
    }
    assert!(valid_name(&"a".repeat(MAX_NAME)));
    let mut fs = FaultFs::new(1);
    assert_eq!(fs.create("../x", b"1"), Err(FsError::Rejected));
    assert_eq!(fs.size("a/b"), Err(FsError::Rejected));
    // An invalid name is Rejected before the absent source is looked up (L2-ASTRA-05).
    assert_eq!(fs.rename("x", ".."), Err(FsError::Rejected));
    fs.create("x", b"1").unwrap();
    assert_eq!(fs.rename("x", ".."), Err(FsError::Rejected));
    assert!(fs.lock("").is_err());
}

#[test]
fn calls_follow_posix_semantics() {
    let mut fs = FaultFs::new(2);
    assert_eq!(fs.size("a"), Err(FsError::NotFound));
    fs.create("a", b"head").unwrap();
    assert_eq!(fs.create("a", b"x"), Err(FsError::Exists));
    assert_eq!(fs.append("a", 3, b"x"), Err(FsError::Rejected));
    assert_eq!(fs.append("a", 5, b"x"), Err(FsError::Rejected));
    fs.append("a", 4, b"tail").unwrap();
    assert_eq!(file(&fs, "a"), b"headtail");
    let mut two = [0; 2];
    fs.read_at("a", 6, &mut two).unwrap();
    assert_eq!(&two, b"il");
    assert_eq!(fs.read_at("a", 7, &mut two), Err(FsError::Rejected));
    assert_eq!(fs.read_at("a", u64::MAX, &mut two), Err(FsError::Rejected));
    assert_eq!(fs.truncate("a", 9), Err(FsError::Rejected));
    fs.truncate("a", 2).unwrap();
    assert_eq!(file(&fs, "a"), b"he");
    fs.create("b", b"bb").unwrap();
    fs.rename("a", "b").unwrap();
    assert_eq!(fs.size("a"), Err(FsError::NotFound));
    assert_eq!(file(&fs, "b"), b"he");
    fs.remove("b").unwrap();
    assert_eq!(fs.remove("b"), Err(FsError::NotFound));
    fs.plant_other("weird");
    fs.create("c", b"").unwrap();
    let mut list = fs.list().unwrap();
    list.sort_by(|x, y| x.name.cmp(&y.name));
    let c = Entry {
        name: "c".into(),
        kind: EntryKind::Private,
        len: 0,
    };
    let weird = Entry {
        name: "weird".into(),
        kind: EntryKind::Other,
        len: 0,
    };
    assert_eq!(list, vec![c, weird]);
    assert_eq!(fs.size("weird"), Err(FsError::Rejected));
    assert_eq!(fs.create("weird", b"x"), Err(FsError::Exists));
    assert_eq!(fs.rename("c", "weird"), Err(FsError::Rejected));
    assert_eq!(fs.lock("weird").err(), Some(FsError::Rejected));
}

#[test]
fn locks_are_exclusive_permanent_files() {
    let fs = FaultFs::new(3);
    let held = fs.lock("state.lock").unwrap();
    assert_eq!(fs.lock("state.lock").err(), Some(FsError::Unavailable));
    let other = fs.lock("lifecycle.lock").unwrap();
    drop(held);
    let again = fs.lock("state.lock").unwrap();
    assert_eq!(
        fs.names(),
        vec!["lifecycle.lock".to_owned(), "state.lock".to_owned()]
    );
    drop((again, other));
    // A guard from before a reboot never releases a lock taken after it.
    let stale = fs.lock("state.lock").unwrap();
    fs.reboot(Crash::Keep);
    let fresh = fs.lock("state.lock").unwrap();
    drop(stale);
    assert_eq!(fs.lock("state.lock").err(), Some(FsError::Unavailable));
    drop(fresh);
}

#[test]
fn drop_crash_keeps_only_synced_bytes_and_names() {
    let mut fs = FaultFs::new(4);
    fs.create("a", b"0123").unwrap();
    fs.sync("a").unwrap();
    fs.create("b", b"bb").unwrap();
    fs.sync("b").unwrap();
    fs.sync_dir().unwrap();
    fs.append("a", 4, b"4567").unwrap(); // unsynced suffix
    fs.create("c", b"cc").unwrap();
    fs.sync("c").unwrap(); // synced bytes, unsynced name
    fs.remove("b").unwrap(); // unsynced removal
    fs.create("d", b"dd").unwrap();
    fs.sync("d").unwrap();
    fs.rename("d", "a").unwrap(); // unsynced rename over a
    assert_eq!(fs.durable("a").unwrap(), b"0123");
    fs.reboot(Crash::Drop);
    assert_eq!(fs.calls(), 0);
    assert_eq!(fs.names(), vec!["a".to_owned(), "b".to_owned()]);
    assert_eq!(file(&fs, "a"), b"0123");
    assert_eq!(file(&fs, "b"), b"bb");
    assert_eq!(fs.calls(), 4);
}

#[test]
fn keep_crash_is_an_orderly_shutdown() {
    let mut fs = FaultFs::new(5);
    fs.create("a", b"01").unwrap();
    fs.create("b", b"b").unwrap();
    fs.rename("b", "c").unwrap();
    fs.reboot(Crash::Keep);
    assert_eq!(fs.names(), vec!["a".to_owned(), "c".to_owned()]);
    assert_eq!(fs.durable("c").unwrap(), b"b");
}

#[test]
fn truncation_is_lost_or_kept_but_never_invents_bytes() {
    let mut fs = FaultFs::new(6);
    fs.create("a", b"abcdef").unwrap();
    fs.sync("a").unwrap();
    fs.sync_dir().unwrap();
    fs.truncate("a", 2).unwrap();
    fs.append("a", 2, b"XY").unwrap();
    assert_eq!(fs.fork().durable("a").unwrap(), b"abcdef");
    let allowed: [&[u8]; 7] = [
        b"abcdef", b"ab", b"abX", b"abXY", b"ab\0", b"ab\0\0", b"abX\0",
    ];
    let mut seen = BTreeSet::new();
    for seed in 0..200 {
        let f = fs.fork();
        f.reseed(seed);
        f.reboot(Crash::Random);
        let got = f.get("a").unwrap();
        assert!(allowed.contains(&got.as_slice()), "{got:?}");
        seen.insert(got);
    }
    assert!(seen.len() >= 5, "{seen:?}");
}

#[test]
fn random_crashes_stay_inside_the_power_loss_envelope() {
    let mut base = FaultFs::new(7);
    base.create("synced", b"S").unwrap();
    base.sync("synced").unwrap();
    base.create("old", b"O").unwrap();
    base.sync("old").unwrap();
    base.sync_dir().unwrap();
    base.append("synced", 1, b"0123456789").unwrap();
    base.create("new", b"N").unwrap();
    base.sync("new").unwrap();
    base.rename("old", "moved").unwrap();
    let (mut names, mut tails) = (BTreeSet::new(), BTreeSet::new());
    for seed in 0..300 {
        let fs = base.fork();
        fs.reseed(seed);
        fs.reboot(Crash::Random);
        let n = fs.names();
        assert!(n.contains(&"synced".to_owned()));
        if let Some(b) = fs.get("new") {
            assert_eq!(b, b"N");
        }
        for name in ["old", "moved"] {
            if let Some(b) = fs.get(name) {
                assert_eq!(b, b"O");
            }
        }
        let s = fs.get("synced").unwrap();
        assert_eq!(s[0], b'S');
        let written = &b"0123456789"[..s.len() - 1];
        let zeros = s[1..].iter().rev().take_while(|b| **b == 0).count();
        assert_eq!(&s[1..s.len() - zeros], &written[..s.len() - 1 - zeros]);
        tails.insert(s.len());
        names.insert(n);
        // Same seed, same outcome.
        let again = base.fork();
        again.reseed(seed);
        again.reboot(Crash::Random);
        assert_eq!(again.names(), fs.names());
        assert_eq!(again.get("synced"), fs.get("synced"));
    }
    assert!(names.len() >= 6, "{names:?}");
    assert!(tails.len() >= 8, "{tails:?}");
}

#[test]
fn planned_failures_take_the_chosen_effect() {
    let mut fs = FaultFs::new(8);
    fs.create("a", b"00").unwrap(); // call 0
    fs.fail_at(1, FsError::StorageFull, Effect::None);
    assert_eq!(fs.append("a", 2, b"1111"), Err(FsError::StorageFull));
    assert_eq!(file(&fs, "a"), b"00");
    fs.fail_at(4, FsError::Io, Effect::Full);
    assert_eq!(fs.append("a", 2, b"1111"), Err(FsError::Io));
    assert_eq!(file(&fs, "a"), b"001111");
    let mut torn = BTreeSet::new();
    for seed in 0..64 {
        let f = fs.fork();
        f.reseed(seed);
        let at = f.calls();
        f.fail_at(at, FsError::Io, Effect::Torn);
        let mut g = f.clone();
        assert_eq!(g.append("a", 6, b"2222"), Err(FsError::Io));
        torn.insert(f.get("a").unwrap().len());
        f.clear_plan();
        let len = f.size("a").unwrap();
        g.append("a", len, b"z").unwrap();
    }
    assert!(torn.len() >= 3, "{torn:?}");
    assert!(torn.iter().all(|n| (6..=10).contains(n)), "{torn:?}");
    let at = fs.calls();
    fs.fail_at(at, FsError::Io, Effect::None);
    assert_eq!(fs.sync("a"), Err(FsError::Io));
    assert_eq!(fs.durable("a"), None);
    fs.fail_at(at + 1, FsError::Io, Effect::Full);
    assert_eq!(fs.sync("a"), Err(FsError::Io));
    fs.fail_at(at + 2, FsError::Unavailable, Effect::Full);
    assert_eq!(fs.sync_dir(), Err(FsError::Unavailable));
    assert_eq!(fs.durable("a").unwrap(), b"001111");
    fs.create("b", b"b").unwrap();
    fs.fail_at(at + 4, FsError::Io, Effect::Full);
    assert_eq!(fs.rename("b", "a"), Err(FsError::Io));
    assert_eq!(fs.get("a").unwrap(), b"b");
    fs.fail_at(at + 5, FsError::Io, Effect::None);
    assert_eq!(fs.remove("a"), Err(FsError::Io));
    assert!(fs.get("a").is_some());
    fs.fail_at(at + 6, FsError::Io, Effect::None);
    assert_eq!(fs.read_at("a", 0, &mut [0]), Err(FsError::Io));
    fs.fail_at(at + 7, FsError::Unavailable, Effect::None);
    assert_eq!(fs.list(), Err(FsError::Unavailable));
    fs.fail_at(at + 8, FsError::Unavailable, Effect::None);
    assert_eq!(fs.lock("state.lock").err(), Some(FsError::Unavailable));
    fs.fail_at(at + 9, FsError::Io, Effect::None);
    assert_eq!(fs.create("c", b"c"), Err(FsError::Io));
    assert_eq!(fs.size("c"), Err(FsError::NotFound));
    fs.fail_at(at + 11, FsError::Io, Effect::Full);
    assert_eq!(fs.truncate("a", 0), Err(FsError::Io));
    assert_eq!(fs.get("a").unwrap(), b"");
}

#[test]
fn power_off_after_a_call_then_a_second_crash() {
    let mut fs = FaultFs::new(9);
    fs.create("a", b"1").unwrap(); // 0
    fs.sync("a").unwrap(); // 1
    fs.power_off_after(2);
    fs.sync_dir().unwrap(); // 2 completes
    assert!(fs.powered_off());
    assert_eq!(fs.append("a", 1, b"2"), Err(FsError::Io));
    assert_eq!(fs.size("a"), Err(FsError::Io));
    assert_eq!(fs.calls(), 3);
    fs.reboot(Crash::Drop);
    assert!(!fs.powered_off());
    assert_eq!(fs.calls(), 0);
    assert_eq!(file(&fs, "a"), b"1"); // calls 0 and 1 of the second boot
    fs.power_off_after(2);
    fs.append("a", 1, b"2").unwrap(); // 2, unsynced
    assert_eq!(fs.sync("a"), Err(FsError::Io));
    fs.reboot(Crash::Drop);
    assert_eq!(fs.get("a").unwrap(), b"1");
    fs.power_off();
    assert_eq!(fs.list(), Err(FsError::Io));
}

#[test]
fn trace_names_every_mutation_point() {
    let mut fs = FaultFs::new(10);
    let _l = fs.lock("state.lock").unwrap();
    fs.create("root.next", b"r").unwrap();
    fs.sync("root.next").unwrap();
    fs.size("root.next").unwrap();
    fs.rename("root.next", "root.enc").unwrap();
    fs.sync_dir().unwrap();
    fs.list().unwrap();
    fs.remove("root.enc").unwrap();
    let ops: Vec<Op> = fs.trace().iter().map(|c| c.op).collect();
    let want = [
        Op::Lock,
        Op::Create,
        Op::Sync,
        Op::Size,
        Op::Rename,
        Op::SyncDir,
        Op::List,
        Op::Remove,
    ];
    assert_eq!(ops, want);
    assert_eq!(fs.mutation_points(), vec![0, 1, 2, 4, 5, 7]);
    assert_eq!(fs.trace()[4].name, "root.next");
}

#[test]
fn capacity_refuses_without_effect_and_helpers_act_durably() {
    let mut fs = FaultFs::new(11);
    fs.set_capacity(Some(6));
    fs.create("a", b"1234").unwrap();
    assert_eq!(fs.append("a", 4, b"567"), Err(FsError::StorageFull));
    assert_eq!(fs.create("b", b"567"), Err(FsError::StorageFull));
    fs.append("a", 4, b"56").unwrap();
    fs.set_capacity(None);
    fs.put("p", b"planted");
    assert!(fs.corrupt("p", 0, 1));
    assert!(!fs.corrupt("p", 99, 1));
    assert_eq!(fs.durable("p").unwrap(), b"qlanted");
    fs.delete("p");
    fs.reboot(Crash::Drop);
    assert_eq!(fs.names(), Vec::<String>::new());
}

#[test]
fn touched_files_are_synced_then_the_directory() {
    let mut fs = FaultFs::new(12);
    fs.create("old", b"o").unwrap();
    fs.sync("old").unwrap();
    fs.sync_dir().unwrap();
    let mut t = Touched::default();
    assert!(t.is_empty());
    fs.append("old", 1, b"+").unwrap();
    t.wrote("old");
    let start = fs.calls();
    t.sync(&mut fs).unwrap();
    assert_eq!(fs.calls(), start + 1); // no directory sync without a new name
    fs.create("new", b"n").unwrap();
    t.created("new");
    t.wrote("new");
    assert_eq!(t.files().collect::<Vec<_>>(), vec!["new", "old"]);
    assert!(t.created_any());
    let start = fs.calls();
    t.sync(&mut fs).unwrap();
    let ops: Vec<Op> = fs.trace()[start as usize..].iter().map(|c| c.op).collect();
    assert_eq!(ops, vec![Op::Sync, Op::Sync, Op::SyncDir]);
    fs.reboot(Crash::Drop);
    assert_eq!(fs.get("old").unwrap(), b"o+");
    assert_eq!(fs.get("new").unwrap(), b"n");
    let mut f = FaultFs::new(13);
    f.create("a", b"a").unwrap();
    let mut t = Touched::default();
    t.created("a");
    f.fail_at(f.calls(), FsError::Io, Effect::None);
    assert_eq!(t.sync(&mut f), Err(FsError::Io));
}

/// SI-A-ASTRA-05: a planned error is returned by the call it was planned for, even when the name
/// is absent and the operation could not have completed, for every effect.
#[test]
fn planned_errors_win_over_absent_names() {
    for effect in [Effect::None, Effect::Torn, Effect::Full] {
        let mut fs = FaultFs::new(14);
        let plan = |fs: &FaultFs| fs.fail_at(fs.calls(), FsError::Io, effect);
        plan(&fs);
        assert_eq!(fs.size("gone"), Err(FsError::Io), "{effect:?}");
        plan(&fs);
        assert_eq!(fs.read_at("gone", 0, &mut [0]), Err(FsError::Io));
        plan(&fs);
        assert_eq!(fs.append("gone", 0, b"x"), Err(FsError::Io));
        plan(&fs);
        assert_eq!(fs.truncate("gone", 0), Err(FsError::Io));
        plan(&fs);
        assert_eq!(fs.sync("gone"), Err(FsError::Io));
        plan(&fs);
        assert_eq!(fs.rename("gone", "other"), Err(FsError::Io));
        plan(&fs);
        assert_eq!(fs.remove("gone"), Err(FsError::Io));
        assert!(fs.names().is_empty(), "nothing appeared");
        // An operation that cannot complete keeps the planned error and has no effect.
        fs.create("a", b"0123").unwrap();
        plan(&fs);
        assert_eq!(fs.append("a", 9, b"x"), Err(FsError::Io));
        assert_eq!(fs.get("a").unwrap(), b"0123");
    }
}

/// SI-A-ASTRA-05: `lock` can create its file, so it is a mutation point, and a full-effect error
/// creates the file before returning.
#[test]
fn lock_is_a_mutation_point_that_can_create_its_file() {
    let fs = FaultFs::new(15);
    fs.fail_at(0, FsError::Io, Effect::Full);
    assert_eq!(fs.lock("state.lock").err(), Some(FsError::Io));
    assert_eq!(fs.names(), vec!["state.lock".to_owned()]);
    assert_eq!(fs.mutation_points(), vec![0]);
    let fs = FaultFs::new(16);
    fs.fail_at(0, FsError::Io, Effect::None);
    assert_eq!(fs.lock("state.lock").err(), Some(FsError::Io));
    assert!(fs.names().is_empty());
    assert!(fs.lock("state.lock").is_ok());
}

struct Model(FaultFs);
impl Directory for Model {
    type Fs = FaultFs;
    fn handle(&self) -> FaultFs {
        self.0.clone()
    }
    fn plant_other(&self, name: &str) {
        self.0.plant_other(name);
    }
}

/// C3b: the model passes the same conformance check as the platform implementation
/// (`client/native/src/storage/tests/osfs.rs`).
#[test]
fn model_passes_the_shared_conformance_check() {
    let model = Model(FaultFs::new(17));
    assert_eq!(conformance::check(&model), Ok(()));
    // The check sees a deviation: a model whose second handle is a separate directory.
    struct Split;
    impl Directory for Split {
        type Fs = FaultFs;
        fn handle(&self) -> FaultFs {
            FaultFs::new(18)
        }
        fn plant_other(&self, _: &str) {}
    }
    assert!(matches!(conformance::check(&Split), Err(Failure(_))));
}
