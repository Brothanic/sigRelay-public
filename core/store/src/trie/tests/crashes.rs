//! Power loss after every call of a commit's trie writes and syncs (C3a model): the
//! durable root still names the old head, so after reboot and settle the committed
//! entries read, and a retry yields exactly the bytes of a run that never crashed. A
//! commit whose syncs completed survives a power loss that keeps only synced data.
use super::faults::{cases, intact, run, with_trie, Fixture};
use super::*;
use crate::fs::model::Crash;

#[test]
fn power_loss_at_every_call_keeps_the_old_head() {
    let f = Fixture::new();
    with_trie(&f, |trie| {
        for case in cases(&f) {
            let mut clean = case.base.fork();
            let start = clean.calls();
            let expected = run(trie, &case, &mut clean).unwrap();
            let calls = clean.calls() - start;
            for k in 0..calls {
                for (crash, seed) in [
                    (Crash::Drop, 0),
                    (Crash::Keep, 0),
                    (Crash::Random, 1),
                    (Crash::Random, 2),
                ] {
                    let what = format!("power off after call {k}, {crash:?} {seed}");
                    let mut fs = case.base.fork();
                    fs.power_off_after(start + k);
                    let _ = run(trie, &case, &mut fs);
                    fs.reseed(seed);
                    fs.reboot(crash);
                    settle(trie, &mut fs, &case.head).unwrap();
                    intact(trie, &f, &case, &fs, &what);
                    assert_eq!(
                        run(trie, &case, &mut fs),
                        Ok(expected),
                        "{}: {what}",
                        case.name
                    );
                    assert_eq!(files(&fs), files(&clean), "{}: {what}", case.name);
                }
            }
            // The completed commit is durable: only synced bytes and names survive.
            let survivor = clean.fork();
            survivor.reboot(Crash::Drop);
            assert_eq!(files(&survivor), files(&clean), "{}", case.name);
            trie.check_prefix(&survivor, &expected).unwrap();
        }
    });
}

/// A second crash during settle (the trim and the orphan sweep) is itself recoverable.
#[test]
fn second_crash_during_settle() {
    let f = Fixture::new();
    with_trie(&f, |trie| {
        for case in cases(&f) {
            let mut clean = case.base.fork();
            let expected = run(trie, &case, &mut clean).unwrap();
            let mut fs = case.base.fork();
            fs.power_off_after(clean.calls() - 2);
            let _ = run(trie, &case, &mut fs);
            fs.reboot(Crash::Keep);
            let before = fs.calls();
            let mut probe = fs.fork();
            settle(trie, &mut probe, &case.head).unwrap();
            for k in before..probe.calls() {
                let mut again = fs.fork();
                again.power_off_after(k);
                let _ = settle(trie, &mut again, &case.head);
                again.reseed(k);
                again.reboot(Crash::Random);
                settle(trie, &mut again, &case.head).unwrap();
                intact(trie, &f, &case, &again, "second crash");
                assert_eq!(
                    run(trie, &case, &mut again),
                    Ok(expected),
                    "{}: settle call {k}",
                    case.name
                );
            }
        }
    });
}
