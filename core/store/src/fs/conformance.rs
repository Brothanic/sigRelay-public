//! The shared conformance check of [`Fs`] implementations (STORE-HISTORY C3b). Tests only
//! (`test-memory`): the model ([`super::model::FaultFs`]) and every platform implementation
//! run the same check, so a crash test on the model says something about the platform.
//!
//! It covers every method on a fresh, empty directory: names (both of a rename, before any
//! lookup), exclusive creation, positioned appends and reads, truncation, rename over an
//! existing private file, removal, the refusals of each call for invalid names, absent names
//! and entries that are not private regular files, and lock exclusion between two handles. Durability is the model's subject, not this check's.
use super::FsError::{self, Exists, NotFound, Rejected, Unavailable};
use super::{Entry, EntryKind, Fs, MAX_NAME};
use std::fmt::Debug;

/// A directory under test.
pub trait Directory {
    type Fs: Fs;
    /// A new handle on the same directory, which starts empty.
    fn handle(&self) -> Self::Fs;
    /// Plants an entry that is not a private regular file, called for each of [`OTHERS`]. A
    /// platform should plant a different kind for each (a directory, a link, a file with
    /// group or other permission bits).
    fn plant_other(&self, name: &str);
}

/// The names [`check`] plants with [`Directory::plant_other`].
pub const OTHERS: [&str; 3] = ["other-dir", "other-link", "other-wide"];

/// A failed expectation: what was checked, what came back and what was expected.
#[derive(Debug, Eq, PartialEq)]
pub struct Failure(pub String);

fn eq<T: PartialEq + Debug>(what: &str, got: T, want: T) -> Result<(), Failure> {
    if got == want {
        return Ok(());
    }
    Err(Failure(format!("{what}: got {got:?}, want {want:?}")))
}
fn bytes<F: Fs>(fs: &F, name: &str) -> Result<Vec<u8>, FsError> {
    let len = usize::try_from(fs.size(name)?).map_err(|_| FsError::Rejected)?;
    let mut out = vec![0; len];
    fs.read_at(name, 0, &mut out)?;
    Ok(out)
}
fn sorted(mut list: Vec<Entry>) -> Vec<Entry> {
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}
fn private(name: &str, len: u64) -> Entry {
    Entry {
        name: name.to_owned(),
        kind: EntryKind::Private,
        len,
    }
}

/// Runs every section on `dir`, which must be empty.
pub fn check<D: Directory>(dir: &D) -> Result<(), Failure> {
    eq("starts empty", dir.handle().list(), Ok(Vec::new()))?;
    names(dir)?;
    files(dir)?;
    absent(dir)?;
    others(dir)?;
    locks(dir)?;
    let mut want = vec![
        private("b", 2),
        private("held", 1),
        private("lifecycle.lock", 0),
        private("p", 1),
        private("state.lock", 0),
    ];
    for name in OTHERS {
        want.push(Entry {
            name: name.to_owned(),
            kind: EntryKind::Other,
            len: 0,
        });
    }
    let got = dir.handle().list().map(sorted);
    eq("final listing", got, Ok(sorted(want)))
}

/// Every call refuses an invalid name with Rejected and creates nothing.
fn names<D: Directory>(dir: &D) -> Result<(), Failure> {
    let long = "a".repeat(MAX_NAME.saturating_add(1));
    let bad = [
        "",
        ".",
        "..",
        ".hidden",
        "a/b",
        "../x",
        "Upper",
        "a b",
        long.as_str(),
    ];
    let mut fs = dir.handle();
    for name in bad {
        let what = |call: &str| format!("{call}({name:?})");
        eq(&what("lock"), fs.lock(name).map(drop), Err(Rejected))?;
        eq(&what("size"), fs.size(name), Err(Rejected))?;
        eq(
            &what("read_at"),
            fs.read_at(name, 0, &mut [0]),
            Err(Rejected),
        )?;
        eq(&what("create"), fs.create(name, b"x"), Err(Rejected))?;
        eq(&what("append"), fs.append(name, 0, b"x"), Err(Rejected))?;
        eq(&what("truncate"), fs.truncate(name, 0), Err(Rejected))?;
        eq(&what("sync"), fs.sync(name), Err(Rejected))?;
        eq(&what("remove"), fs.remove(name), Err(Rejected))?;
        eq(&what("rename from"), fs.rename(name, "x"), Err(Rejected))?;
        // An absent source does not hide an invalid destination (L2-ASTRA-05).
        eq(
            &what("rename absent to"),
            fs.rename("gone", name),
            Err(Rejected),
        )?;
    }
    fs.create("x", b"1")
        .map_err(|e| Failure(format!("create x: {e:?}")))?;
    for name in bad {
        eq(
            &format!("rename to {name:?}"),
            fs.rename("x", name),
            Err(Rejected),
        )?;
    }
    fs.remove("x")
        .map_err(|e| Failure(format!("remove x: {e:?}")))?;
    eq("names created nothing", fs.list(), Ok(Vec::new()))
}

/// Exclusive creation, positioned appends and reads, truncation, rename and removal.
fn files<D: Directory>(dir: &D) -> Result<(), Failure> {
    let mut fs = dir.handle();
    eq("create a", fs.create("a", b"head"), Ok(()))?;
    eq("create a again", fs.create("a", b"x"), Err(Exists))?;
    eq("size a", fs.size("a"), Ok(4))?;
    eq("append short", fs.append("a", 3, b"x"), Err(Rejected))?;
    eq("append past", fs.append("a", 5, b"x"), Err(Rejected))?;
    eq("refused appends", bytes(&fs, "a"), Ok(b"head".to_vec()))?;
    eq("append", fs.append("a", 4, b"tail"), Ok(()))?;
    eq("append nothing", fs.append("a", 8, b""), Ok(()))?;
    eq("appended", bytes(&fs, "a"), Ok(b"headtail".to_vec()))?;
    let mut two = [0; 2];
    eq("read inside", fs.read_at("a", 6, &mut two), Ok(()))?;
    eq("read bytes", &two, b"il")?;
    eq(
        "read across end",
        fs.read_at("a", 7, &mut two),
        Err(Rejected),
    )?;
    eq("read at end", fs.read_at("a", 8, &mut []), Ok(()))?;
    eq("read past end", fs.read_at("a", 9, &mut []), Err(Rejected))?;
    let far = fs.read_at("a", u64::MAX, &mut two);
    eq("read at u64::MAX", far, Err(Rejected))?;
    eq("truncate up", fs.truncate("a", 9), Err(Rejected))?;
    eq("truncate", fs.truncate("a", 2), Ok(()))?;
    eq("truncated", bytes(&fs, "a"), Ok(b"he".to_vec()))?;
    eq("sync", fs.sync("a"), Ok(()))?;
    eq("sync_dir", fs.sync_dir(), Ok(()))?;
    eq("create b", fs.create("b", b"bb"), Ok(()))?;
    eq("rename over b", fs.rename("a", "b"), Ok(()))?;
    eq("old name", fs.size("a"), Err(NotFound))?;
    eq("replaced b", bytes(&fs, "b"), Ok(b"he".to_vec()))?;
    eq("create empty", fs.create("e", b""), Ok(()))?;
    eq("empty size", fs.size("e"), Ok(0))?;
    eq("remove e", fs.remove("e"), Ok(()))?;
    eq("removed", fs.size("e"), Err(NotFound))?;
    eq("rename to c", fs.rename("b", "c"), Ok(()))?;
    eq("rename back", fs.rename("c", "b"), Ok(()))?;
    let other = dir.handle();
    eq(
        "second handle sees b",
        bytes(&other, "b"),
        Ok(b"he".to_vec()),
    )?;
    eq("list", fs.list().map(sorted), Ok(vec![private("b", 2)]))
}

/// Every call on an absent name is NotFound.
fn absent<D: Directory>(dir: &D) -> Result<(), Failure> {
    let mut fs = dir.handle();
    eq("size", fs.size("gone"), Err(NotFound))?;
    eq("read_at", fs.read_at("gone", 0, &mut [0]), Err(NotFound))?;
    eq("append", fs.append("gone", 0, b"x"), Err(NotFound))?;
    eq("truncate", fs.truncate("gone", 0), Err(NotFound))?;
    eq("sync", fs.sync("gone"), Err(NotFound))?;
    eq("rename", fs.rename("gone", "x"), Err(NotFound))?;
    eq("remove", fs.remove("gone"), Err(NotFound))?;
    eq("nothing appeared", fs.size("x"), Err(NotFound))
}

/// An entry that is not a private regular file is never opened, replaced or removed.
fn others<D: Directory>(dir: &D) -> Result<(), Failure> {
    let mut fs = dir.handle();
    eq("create p", fs.create("p", b"p"), Ok(()))?;
    for name in OTHERS {
        dir.plant_other(name);
        let what = |call: &str| format!("{call}({name})");
        eq(&what("size"), fs.size(name), Err(Rejected))?;
        eq(
            &what("read_at"),
            fs.read_at(name, 0, &mut []),
            Err(Rejected),
        )?;
        eq(&what("append"), fs.append(name, 0, b"x"), Err(Rejected))?;
        eq(&what("truncate"), fs.truncate(name, 0), Err(Rejected))?;
        eq(&what("sync"), fs.sync(name), Err(Rejected))?;
        eq(&what("remove"), fs.remove(name), Err(Rejected))?;
        eq(&what("lock"), fs.lock(name).map(drop), Err(Rejected))?;
        eq(&what("create"), fs.create(name, b"x"), Err(Exists))?;
        eq(&what("rename over"), fs.rename("p", name), Err(Rejected))?;
        eq(&what("rename from"), fs.rename(name, "q"), Err(Rejected))?;
        eq(&what("nothing moved"), bytes(&fs, "p"), Ok(b"p".to_vec()))?;
        eq(&what("no q"), fs.size("q"), Err(NotFound))?;
    }
    Ok(())
}

/// A lock is exclusive across handles and on one handle, permanent, and never truncates.
fn locks<D: Directory>(dir: &D) -> Result<(), Failure> {
    let (mut one, two) = (dir.handle(), dir.handle());
    let held = one
        .lock("state.lock")
        .map_err(|e| Failure(format!("lock: {e:?}")))?;
    eq(
        "second handle",
        two.lock("state.lock").map(drop),
        Err(Unavailable),
    )?;
    eq(
        "same handle",
        one.lock("state.lock").map(drop),
        Err(Unavailable),
    )?;
    let other = two
        .lock("lifecycle.lock")
        .map_err(|e| Failure(format!("other lock: {e:?}")))?;
    drop(held);
    let again = two.lock("state.lock").map(drop);
    eq("released", again, Ok(()))?;
    eq(
        "other still held",
        one.lock("lifecycle.lock").map(drop),
        Err(Unavailable),
    )?;
    drop(other);
    eq("lock file stays", one.size("state.lock"), Ok(0))?;
    eq("create held", one.create("held", b"x"), Ok(()))?;
    eq("lock a file", one.lock("held").map(drop), Ok(()))?;
    eq("lock kept bytes", bytes(&one, "held"), Ok(b"x".to_vec()))
}
