"""scripts/merge --train in scratch repositories: disjointness and clean-apply refusals,
stacking order, per-member approval, the Long union, record shape, the atomic advance,
failure (nothing merged, no retries). Never touches the real main."""

import json
import os
import sys
import unittest
from unittest import mock

import helpers
from lib import mergeflow, mergetrain
from test_merge_hooks import CHECK_TEST, TIERS, gated_repo, note, rustc_matches_pin

MSG = "touches merge rules, gate machinery, pass/fail policy or Rust configuration ("
IDENTITY = {"GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid", "GIT_COMMITTER_NAME": "t",
            "GIT_COMMITTER_EMAIL": "t@example.invalid"}
FAILING_TEST = ('import unittest\nclass T(unittest.TestCase):\n'
                '    def test_train_failure(self):\n        self.fail("public fixture failure")\n')
LONG = ('[[test]]\nid = "long-%s"\ntier = "long"\nkind = "python-unittest"\nstart = "checks"\n'
        'paths = ["%s/"]\ntimeout = %d\n')
PREPARE = '''
import json
from lib import common, mergeflow, mergetrain
members = json.loads(%r)
for m in members:
    m["notes"] = mergeflow.read_notes(m["review"])
ref = None
try:
    main = mergetrain.freeze(members, "main")
    mergetrain.check_disjoint(members)
    tip, ref = mergetrain.stack(main, members, "test")
    held = common.git("rev-parse", ref).strip()
    mergetrain.check_landed(members)
    summaries = mergetrain.review(members)
    mergetrain.tier_catalog(members, tip)
    union = mergetrain.long_union(members, tip, mergeflow.changed_paths(main, tip))
    for m in members:
        m.pop("notes")
    print("RESULT " + json.dumps({"main": main, "tip": tip, "ref": ref, "held": held, "members": members,
                                  "summaries": summaries, "long": [i["id"] for i in union]}))
except mergeflow.Refused as err:
    print("REFUSED", err)
finally:
    if ref:
        common.git("update-ref", "-d", ref)
'''
ADVANCE = '''
import json, subprocess
from lib import mergeflow, mergetrain
members = json.loads(%r)
main = mergetrain.freeze(members, "main")
tip, ref = mergetrain.stack(main, members, "test")
for argv in json.loads(%r):
    subprocess.check_call(argv)
try:
    mergetrain.advance("main", {"members": members, "main": main, "tip": tip, "ref": ref})
    print("MOVED", tip)
except mergeflow.Refused as err:
    print("REFUSED", err)
'''


def run_py(root, code):
    """helpers.run_py with a committer identity: stacking cherry-picks inside the scratch copy."""
    script = "import sys\nsys.dont_write_bytecode = True\nsys.path.insert(0, 'scripts')\n" + code
    status, out, err, _ = helpers.common.run([sys.executable, "-c", script], cwd=root, env=IDENTITY, timeout=180)
    return status, out.decode() + err.decode()


class TrainFixture(object):
    def setUp(self):
        self.evidence = helpers.tmpdir(self)
        self.root = gated_repo(self, self.evidence)
        self.base = self.git("rev-parse", "HEAD")

    def git(self, *args):
        return helpers.git(self.root, *args)

    def branch(self, name, *commits, start="main"):
        """commits: {path: text or None (delete)} per commit; returns the head."""
        self.git("checkout", "-q", "-B", name, start)
        for number, files in enumerate(commits):
            for rel, text in files.items():
                if text is None:
                    self.git("rm", "-q", rel)
                else:
                    helpers.write(self.root, rel, text)
                    self.git("add", "--", rel)
            self.git("commit", "-q", "-m", "%s %d" % (name, number))
        head = self.git("rev-parse", "HEAD")
        self.git("checkout", "-q", "--detach", "main")
        return head

    def advance_main(self, files):
        self.git("checkout", "-q", "main")
        for rel, text in files.items():
            helpers.write(self.root, rel, text)
            self.git("add", "--", rel)
        self.git("commit", "-q", "-m", "main moves")
        self.git("checkout", "-q", "--detach", "main")
        return self.git("rev-parse", "main")

    def members(self, *pairs):
        return [{"branch": branch, "review": [review]} for branch, review in pairs]

    def prepare(self, *pairs):
        status, out = run_py(self.root, PREPARE % json.dumps(self.members(*pairs)))
        self.assertEqual(status, 0, out)
        if "RESULT " in out:
            return json.loads(out.split("RESULT ", 1)[1].splitlines()[0])
        self.assertIn("REFUSED", out)
        return out

    def note(self, head, base=None, family="gpt"):
        return note(self.root, head, base or self.base, family)

    def assert_nothing_left(self):
        self.assertEqual(self.git("for-each-ref", "refs/merge-train/"), "")
        self.assertEqual(len(self.git("worktree", "list").splitlines()), 1)


class CollisionTests(unittest.TestCase):
    def test_case_unicode_and_directory_clashes_count_as_overlap(self):
        self.assertEqual(mergetrain.collisions(["Docs/A.md"], ["docs/a.md"]), ["docs/a.md"])
        self.assertEqual(mergetrain.collisions(["café.txt"], ["café.txt"]), ["café.txt"])
        self.assertEqual(mergetrain.collisions(["x"], ["x/y", "z"]), ["x/y"])
        self.assertEqual(mergetrain.collisions(["x/y/z"], ["x/y"]), ["x/y"])
        self.assertEqual(mergetrain.collisions(["a/b", "c"], ["a/c", "b", "cc"]), [])

    def test_merge_rules_machinery_policy_and_rust_configuration_merge_alone(self):
        policy = ["scripts/lib/x.py", "gates/review-paths.txt", "gates/known-failures.toml", "gates/lifecycle.toml",
                  "gates/fmt-debt.toml", "gates/secret-fixtures.toml", "Gates/Size-Baseline.json", "Gates/tiers.toml",
                  "hooks/pre-push", ".github/workflows/checks.yml", ".gitleaks.toml", "deny.toml", "relay/deny.toml",
                  "clippy.toml", "client/clippy.toml", "rust-toolchain.toml", "core/rust-toolchain", "core/rustfmt.toml",
                  "relay/.rustfmt.toml", ".cargo/config.toml", "core/.cargo/config", "core/.cargo/config.local.toml",
                  "Cargo.toml", "core/Cargo.toml", "core/wire/Cargo.toml", "core/Cargo.lock", "relay/Cargo.lock"]
        product = ["gates/tiers.toml", "docs/scripts/x", "scriptsx", "core/src/gates/x.rs", "docs/rustfmt.toml.md",
                   "cargo/config.toml", "core/src/cargo.rs", "docs/Cargo.toml.md"]
        self.assertEqual(mergetrain.standalone_paths(policy + product), policy)


class ParseTests(unittest.TestCase):
    def test_reviews_attach_to_the_preceding_member_in_order(self):
        args = mergetrain.parse(["--train", "b", "--review", "nb", "--review", "nb2", "--train", "a",
                                 "--review", "na"])
        self.assertEqual(args.members, [{"branch": "b", "review": ["nb", "nb2"]}, {"branch": "a", "review": ["na"]}])
        self.assertFalse(hasattr(args, "bisect"))

    def test_pins_attach_to_their_member(self):
        args = mergetrain.parse(["--train", "a", "--head", "a" * 40, "--review", "na", "--train", "b", "--review", "nb",
                                 "--expect-main", "e" * 40])
        self.assertEqual(args.members, [{"branch": "a", "review": ["na"], "head": "a" * 40},
                                        {"branch": "b", "review": ["nb"]}])
        self.assertEqual(args.expect_main, "e" * 40)

    def test_malformed_trains_are_usage_errors(self):
        pair = ["--train", "b", "--review", "m"]
        for argv in (["--review", "n", "--train", "a", "--train", "b", "--review", "m"],
                     ["--train", "a", "--review", "n"],
                     ["--train", "a", "--review", "n", "--train", "b"],
                     ["--train", "a", "--review", "n", "--train", "b", "--review", "m", "--long-evidence", "x"],
                     ["--head", "a" * 40, "--train", "a", "--review", "n"] + pair,
                     ["--train", "a", "--head", "abc", "--review", "n"] + pair,
                     ["--train", "a", "--head", "a" * 40, "--head", "a" * 40, "--review", "n"] + pair,
                     ["--train", "a", "--review", "n", "--expect-main", "main"] + pair,
                     ["--train", "a", "--review", "n", "--bisect"] + pair):
            with self.subTest(argv=argv), mock.patch("sys.stderr"):
                with self.assertRaises(SystemExit) as caught:
                    mergetrain.parse(argv)
                self.assertEqual(caught.exception.code, 2)


FROZEN = {"candidate": "c" * 40, "tree": "t" * 40}
SOURCE = {"head": "c" * 40, "head_tree": "t" * 40, "dirty": False}


def run_row(item_id, exit_code=0, results=None, kind="python-unittest", **extra):
    row = {"id": item_id, "exit_code": exit_code, "timed_out": False, "harness_problems": [], "quarantined": [],
           "counts": {"failed": sum(1 for v in (results or {}).values() if v == "failed")},
           "results": results or {"t": "ok"}, "config": {"kind": kind}}
    row.update(extra)
    return row


def record(*rows, others=(), **extra):
    """A completed failing Full record bound to FROZEN, with the given tests:full items."""
    rec = {"result": "fail", "capacity_scale": 1, "source": dict(SOURCE), "source_final": dict(SOURCE),
           "source_validation": {"unchanged": True}, "checks": [{"name": "rust:toolchain", "status": "pass"}] +
           list(others) + [{"name": "tests:full", "status": "fail", "summary": "x", "details": {"items": list(rows)}}]}
    rec.update(extra)
    return rec


ASSERTION = run_row("bad-item", 1, {"m.T.test_b": "failed", "m.T.test_a": "ok"})


class FailedItemsTests(unittest.TestCase):
    """A failing tier names its failed checks, items and tests; nothing classifies it for retries."""

    def classify(self, rec, tier="full"):
        with self.assertRaises(mergeflow.Refused) as caught:
            mergeflow._check_record(rec, FROZEN, tier, 1)
        return caught.exception

    def test_names_failing_checks_items_and_tests(self):
        rec = record(run_row("ok-item"), ASSERTION, run_row("slow-item", 124, {}, timed_out=True),
                     others=[{"name": "sizes", "status": "fail", "summary": "too long", "details": {}}])
        self.assertEqual(mergeflow.failed_items(rec), [
            {"check": "sizes", "status": "fail", "summary": "too long"},
            {"check": "tests:full", "item": "bad-item", "exit_code": 1, "timed_out": False, "harness_problems": 0,
             "failed_tests": ["m.T.test_b"]},
            {"check": "tests:full", "item": "slow-item", "exit_code": 124, "timed_out": True, "harness_problems": 0,
             "failed_tests": []}])

    def test_every_failing_record_reports_its_items(self):
        for name, rec in (("assertion", record(run_row("ok-item"), ASSERTION)),
                          ("drift", record(ASSERTION, source_validation={"unchanged": False})),
                          ("timeout", record(run_row("slow", 124, {"s.t": "ok"}, timed_out=True))),
                          ("debt", record(ASSERTION, result="debt"))):
            with self.subTest(name):
                err = self.classify(rec)
                self.assertIsInstance(err, mergeflow.GateFailed)
                self.assertIn("did not pass on the candidate (result %s)" % rec["result"], str(err))
                self.assertTrue(err.failed)
        self.assertFalse(hasattr(mergeflow, "GateIncomplete"))
        self.assertFalse(hasattr(mergeflow, "incomplete_reason"))


class TrainPreparationTests(TrainFixture, unittest.TestCase):
    def test_overlapping_members_refuse_before_stacking(self):
        a = self.branch("work/a", {"shared.txt": "a\n", "a.txt": "a\n"})
        b = self.branch("work/b", {"shared.txt": "b\n"})
        out = self.prepare(("work/a", self.note(a)), ("work/b", self.note(b)))
        self.assertIn("not pairwise file-disjoint", out)
        self.assertIn("work/a and work/b both touch shared.txt", out)
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        self.assert_nothing_left()

    def test_a_reverted_path_still_counts_as_touched(self):
        a = self.branch("work/a", {"x.txt": "a\n"})
        b = self.branch("work/b", {"x.txt": "b\n"}, {"x.txt": None}, {"b.txt": "b\n"})
        out = self.prepare(("work/a", self.note(a)), ("work/b", self.note(b)))
        self.assertIn("both touch x.txt", out)
        self.assert_nothing_left()

    def test_a_member_touching_merge_rules_or_gate_policy_must_merge_alone(self):
        a = self.branch("work/a", {"a.txt": "a\n"})
        for path in ("gates/review-paths.txt", "gates/known-failures.toml", ".gitleaks.toml", "core/rustfmt.toml",
                     "relay/deny.toml", "core/.cargo/config.toml", "core/rust-toolchain"):
            with self.subTest(path):
                b = self.branch("work/b", {path: "# changed\n"})
                out = self.prepare(("work/a", self.note(a)), ("work/b", self.note(b)))
                self.assertIn("work/b touches merge rules, gate machinery, pass/fail policy or Rust configuration (%s)" % path, out)
                self.assert_nothing_left()

    def test_a_later_quarantine_cannot_hide_an_earlier_regression(self):
        a = self.branch("work/a", {"checks/test_regression.py": FAILING_TEST})
        b = self.branch("work/b", {"gates/known-failures.toml":
                                   '[[failure]]\ntest = "scratch::test_regression.T.test_train_failure"\n'})
        out = self.prepare(("work/a", self.note(a)), ("work/b", self.note(b)))
        self.assertIn("work/b touches merge rules, gate machinery, pass/fail policy or Rust configuration (gates/known-failures.toml)", out)
        self.assert_nothing_left()

    def test_any_cargo_manifest_or_lockfile_change_merges_alone(self):
        manifest = ('[package]\nname = "x"\n\n[dependencies]\na = "1"\n\n'
                    '[workspace . lints.rust]\nunused_variables = "deny"\n')
        self.git("checkout", "-q", "main")
        helpers.write(self.root, "crate/Cargo.toml", manifest)
        helpers.write(self.root, "crate/Cargo.lock", "# lock v1\n")
        self.git("add", "crate")
        self.git("commit", "-q", "-m", "crate")
        self.git("checkout", "-q", "--detach", "main")
        self.base = self.git("rev-parse", "main")
        a = self.branch("work/a", {"crate/src/lib.rs": "pub fn f() { let unused = 1; }\n"})
        for name, path, text in (("lints", "crate/Cargo.toml", manifest.replace('"deny"', '"allow"')),
                                 ("deps", "crate/Cargo.toml", manifest.replace('a = "1"', 'a = "2"')),
                                 ("lock", "crate/Cargo.lock", "# lock v2\n")):
            with self.subTest(name):
                other = self.branch("work/" + name, {path: text})
                out = self.prepare(("work/a", self.note(a)), ("work/" + name, self.note(other)))
                self.assertIn("work/%s %s%s)" % (name, MSG, path), out)
                self.assert_nothing_left()

    def test_a_member_that_does_not_apply_cleanly_refuses(self):
        b = self.branch("work/b", {"c.txt": "branch\n"})
        self.advance_main({"c.txt": "main\n"})
        a = self.branch("work/a", {"a.txt": "a\n"})
        out = self.prepare(("work/a", self.note(a, self.git("rev-parse", "main"))), ("work/b", self.note(b)))
        self.assertIn("work/b does not apply cleanly on %s (conflicts: c.txt)" % a[:12], out)
        self.assertEqual(self.git("rev-parse", "work/b"), b)
        self.assert_nothing_left()

    def test_members_stack_in_the_given_order_without_rewriting_lane_branches(self):
        heads = {n: self.branch("work/" + n, {n + ".txt": n + "\n"}, {n + "2.txt": n + "\n"}) for n in "abc"}
        for order in ("abc", "cab"):
            with self.subTest(order=order):
                pairs = [("work/" + n, self.note(heads[n])) for n in order]
                result = self.prepare(*pairs)
                members = result["members"]
                self.assertEqual([m["branch"] for m in members], ["work/" + n for n in order])
                self.assertEqual([m["action"] for m in members], ["reuse", "replay", "replay"])
                self.assertEqual(members[0]["pred"], self.base)
                self.assertEqual(members[0]["boundary"], heads[order[0]])
                for before, after in zip(members, members[1:]):
                    self.assertEqual(after["pred"], before["boundary"])
                    self.assertEqual(self.git("rev-parse", after["commit_map"][0]["landed"] + "^"), before["boundary"])
                self.assertEqual(result["tip"], members[-1]["boundary"])
                for m in members:
                    self.assertEqual([row["original"] for row in m["commit_map"]],
                                     self.git("rev-list", "--reverse", "main.." + m["head"]).split())
                self.assertEqual((result["ref"], result["held"]), ("refs/merge-train/test", result["tip"]))
                self.assertEqual({n: self.git("rev-parse", "work/" + n) for n in "abc"}, heads)
                self.assertEqual(self.git("rev-parse", "main"), self.base)
                self.assert_nothing_left()

    def test_every_member_is_reviewed_against_its_predecessor(self):
        a = self.branch("work/a", {"a.txt": "a\n"})
        b = self.branch("work/b", {"b.txt": "b\n"})
        result = self.prepare(("work/a", self.note(a)), ("work/b", self.note(b)))
        exact, carried = result["summaries"]
        self.assertEqual(exact["carried_approvals"], [])
        check = carried["carried_approvals"][0]
        self.assertEqual((check["approved_commit"], check["approved_base"]), (b, self.base))
        self.assertEqual(check["candidate"], result["tip"])
        self.assertEqual(check["disjoint_base_movement"], "pass")

    def test_a_member_without_its_own_approval_refuses(self):
        a = self.branch("work/a", {"a.txt": "a\n"})
        self.branch("work/b", {"b.txt": "b\n"})
        out = self.prepare(("work/a", self.note(a)), ("work/b", self.note(a)))
        self.assertIn("REFUSED work/b: ", out)
        self.assertIn("delta review", out)
        stale = self.note(self.branch("work/c", {"c.txt": "c\n"}), a)
        out = self.prepare(("work/a", self.note(a)), ("work/c", stale))
        self.assertIn("REFUSED work/c: ", out)
        self.assert_nothing_left()

    def test_freeze_refuses_a_main_or_member_that_moved_from_its_pin(self):
        a = self.branch("work/a", {"a.txt": "a\n"})
        other = self.branch("work/other", {"o.txt": "o\n"})
        status, out = run_py(self.root, '''
from lib import mergeflow, mergetrain
for members, expected in ((%r, %r), (%r, None), (%r, None)):
    try:
        mergetrain.freeze(members, "main", expected)
        print("FROZEN")
    except mergeflow.Refused as err:
        print("REFUSED", err)
''' % ([{"branch": "work/a"}], other, [{"branch": "work/a", "head": other}], [{"branch": "work/a", "head": a}]))
        self.assertEqual(status, 0, out)
        self.assertEqual(out.splitlines(), [
            "REFUSED main moved to %s during the train (expected %s)" % (self.base[:12], other[:12]),
            "REFUSED work/a moved to %s during the train (frozen at %s)" % (a[:12], other[:12]), "FROZEN"])

    def test_cross_family_rule_applies_per_member(self):
        a = self.branch("work/a", {"a.txt": "a\n"})
        b = self.branch("work/b", {"relay/x.txt": "sensitive\n"})
        out = self.prepare(("work/a", self.note(a, family="gpt")), ("work/b", self.note(b, family="claude")))
        self.assertIn("REFUSED work/b: ", out)
        self.assertIn("another model family", out)


REPLAY = '''
import json
from lib import common, mergeflow, mergetrain
members = json.loads(%r)
main = mergetrain.freeze(members, "main")
mergetrain.check_disjoint(members)
tip, ref = mergetrain.stack(main, members, "dry")
common.git("update-ref", "-d", ref)
first, second = members
notes = json.loads(%r)
for path, (candidate, base) in zip(notes, ((first["boundary"], main), (second["boundary"], first["boundary"]))):
    with open(path, "w") as handle:
        handle.write("candidate: %%s\\nbase: %%s\\nreviewer: scratch reviewer\\nreviewer_family: gpt\\n"
                     "author_family: claude\\nverdict: approve\\nfindings: none\\n\\nExact boundary note.\\n"
                     %% (candidate, base))
for m, path in zip(members, notes):
    m["notes"] = mergeflow.read_notes([path])
mergetrain.review(members)
landed = sorted(mergeflow._touched_paths(second["pred"], second["boundary"]))
print("RESULT " + json.dumps({"boundary": second["boundary"], "landed": landed, "touched": second["touched"]}))
'''
FIXED = dict(IDENTITY, GIT_COMMITTER_DATE="2026-11-24T12:00:00+0000")


class ReplayPathTests(TrainFixture, unittest.TestCase):
    """MT-SOL-07, the reviewer's reproduction: main renamed notes.txt to Cargo.toml; the second member's
    own commit edits notes.txt, so the pre-stack rules accept it, but its clean replay lands on Cargo.toml.
    Exact notes for both replayed boundaries are valid; the train must still refuse before any gate."""

    def test_a_replay_that_follows_a_rename_into_a_protected_path_refuses_before_gates(self):
        lines = "".join("# fixture %d\n" % i for i in range(30))
        self.git("checkout", "-q", "main")
        helpers.write(self.root, "notes.txt", lines)
        self.git("add", "notes.txt")
        self.git("commit", "-q", "-m", "fixture base")
        self.git("checkout", "-q", "--detach", "main")
        second = self.branch("second", {"notes.txt": lines + "# edited\n"})
        self.git("checkout", "-q", "main")
        self.git("mv", "notes.txt", "Cargo.toml")
        self.git("commit", "-q", "-m", "relocate fixture text")
        self.git("checkout", "-q", "--detach", "main")
        self.base = self.git("rev-parse", "main")
        first = self.branch("first", {"readme.txt": "first\n"})
        notes = [os.path.join(self.root, "reviews", name) for name in ("first-exact.md", "second-exact.md")]
        os.makedirs(os.path.dirname(notes[0]), exist_ok=True)
        members = [{"branch": "first", "review": []}, {"branch": "second", "review": []}]
        status, out, err, _ = helpers.common.run([sys.executable, "-c", "import sys\nsys.dont_write_bytecode = True\n"
                                                  "sys.path.insert(0, 'scripts')\n" + REPLAY % (json.dumps(members),
                                                                                                json.dumps(notes))],
                                                 cwd=self.root, env=FIXED, timeout=180)
        text = out.decode() + err.decode()
        self.assertEqual(status, 0, text)  # both exact boundary notes pass the real review verifier
        dry = json.loads(text.split("RESULT ", 1)[1].splitlines()[0])
        self.assertEqual((dry["touched"], dry["landed"]), (["notes.txt"], ["Cargo.toml"]))
        self.assertEqual(self.git("rev-parse", "second"), second)
        status, out, err, _ = helpers.common.run(
            [sys.executable, "scripts/merge", "--train", "first", "--review", notes[0], "--train", "second",
             "--review", notes[1]], cwd=self.root, env=FIXED, timeout=600)
        text = out.decode() + err.decode()
        self.assertEqual(status, 2, text)
        self.assertIn(" as %s\n" % dry["boundary"][:12], text)  # the same replay the exact notes approve
        self.assertIn("second: its replayed commits touch other paths than its own commits (gained Cargo.toml; "
                      "lost notes.txt)", text)
        self.assertIn("second %sCargo.toml)" % MSG, text)
        self.assertNotIn("step 4", text)
        self.assertNotIn("refused check diagnostics", text)
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        self.assertFalse(os.path.isdir(os.path.join(self.evidence, "merges")) and
                         os.listdir(os.path.join(self.evidence, "merges")))
        self.assert_nothing_left()


class LongUnionTests(TrainFixture, unittest.TestCase):
    def setUp(self):
        TrainFixture.setUp(self)
        self.git("checkout", "-q", "main")
        helpers.write(self.root, "gates/tiers.toml", TIERS + "".join(LONG % (n, n, 60) for n in "abc"))
        self.git("commit", "-q", "-am", "long items")
        self.git("checkout", "-q", "--detach", "main")
        self.base = self.git("rev-parse", "main")

    def test_union_of_member_obligations_in_tip_order(self):
        b = self.branch("work/b", {"b/x.txt": "b\n"})
        a = self.branch("work/a", {"a/x.txt": "a\n"})
        result = self.prepare(("work/b", self.note(b)), ("work/a", self.note(a)))
        self.assertEqual(result["long"], ["long-a", "long-b"])
        self.assertEqual([m["long"] for m in result["members"]], [["long-b"], ["long-a"]])

    def test_a_catalog_change_that_drops_or_redefines_an_item_merges_alone(self):
        a = self.branch("work/a", {"c/x.txt": "c\n"})
        catalog = "".join(LONG % (n, n, 60) for n in "abc")
        for name, tiers, item in (
                ("drop-long", TIERS + LONG % ("a", "a", 60) + LONG % ("b", "b", 60), "long-c"),
                ("redefine-long", TIERS + "".join(LONG % (n, n, 90 if n == "c" else 60) for n in "abc"), "long-c"),
                ("drop-fast", catalog, "scratch"),
                ("narrow-fast", TIERS.replace('timeout = 120\n', 'timeout = 120\npaths = ["nowhere/"]\n') + catalog,
                 "scratch")):
            with self.subTest(name):
                b = self.branch("work/" + name, {"gates/tiers.toml": tiers})
                expected = "work/%s %sgates/tiers.toml (removes or redefines %s))" % (name, MSG, item)
                for order in ((("work/a", a), ("work/" + name, b)), (("work/" + name, b), ("work/a", a))):
                    out = self.prepare(*[(branch, self.note(head)) for branch, head in order])
                    self.assertIn(expected, out)  # first or later: only additions ride in a train
                self.assert_nothing_left()

    def test_a_catalog_change_that_only_adds_items_may_ride(self):
        a = self.branch("work/a", {"a/x.txt": "a\n"})
        b = self.branch("work/b", {"gates/tiers.toml": TIERS + "".join(LONG % (n, n, 60) for n in "abcd")})
        result = self.prepare(("work/b", self.note(b)), ("work/a", self.note(a)))
        self.assertEqual([m["branch"] for m in result["members"]], ["work/b", "work/a"])

    def test_a_tip_catalog_change_triggers_every_tip_obligation(self):
        a = self.branch("work/a", {"a/x.txt": "a\n"})
        b = self.branch("work/b", {"gates/tiers.toml": TIERS + "".join(LONG % (n, n, 60) for n in "abcd")})
        result = self.prepare(("work/a", self.note(a)), ("work/b", self.note(b)))
        self.assertEqual(result["long"], ["long-a", "long-b", "long-c", "long-d"])
        self.assertEqual(result["members"][0]["long"], ["long-a"])


class AdvanceTests(TrainFixture, unittest.TestCase):
    def setUp(self):
        TrainFixture.setUp(self)
        self.a = self.branch("work/a", {"a.txt": "a\n"})
        self.b = self.branch("work/b", {"b.txt": "b\n"})
        self.other = self.branch("work/other", {"o.txt": "o\n"})

    def advance(self, *drift):
        members = self.members(("work/a", "unused"), ("work/b", "unused"))
        status, out = run_py(self.root, ADVANCE % (json.dumps(members), json.dumps([list(d) for d in drift])))
        self.assertEqual(status, 0, out)
        return out

    def test_one_transaction_moves_main_to_the_tip_and_drops_the_train_ref(self):
        out = self.advance()
        tip = out.split("MOVED ", 1)[1].split()[0]
        self.assertEqual(self.git("rev-parse", "main"), tip)
        self.assertEqual(self.git("rev-parse", "main^"), self.a)
        self.assertEqual((self.git("rev-parse", "work/a"), self.git("rev-parse", "work/b")), (self.a, self.b))
        self.assert_nothing_left()

    def test_any_moved_ref_refuses_and_main_stays(self):
        for drift, expected_main in ((["git", "update-ref", "refs/heads/work/b", self.other], self.base),
                                     (["git", "update-ref", "refs/heads/main", self.other], self.other)):
            with self.subTest(ref=drift[2]):
                out = self.advance(drift)
                self.assertIn("REFUSED compare-and-swap refused", out)
                self.assertEqual(self.git("rev-parse", "main"), expected_main)
                self.git("update-ref", "refs/heads/main", self.base)
                self.git("update-ref", "refs/heads/work/b", self.b)
                for ref in self.git("for-each-ref", "--format=%(refname)", "refs/merge-train/").split():
                    self.git("update-ref", "-d", ref)

    def test_checked_out_main_refuses(self):
        out = self.advance(["git", "checkout", "-q", "main"])
        self.assertIn("REFUSED main is checked out", out)
        self.assertEqual(self.git("rev-parse", "main"), self.base)


class PinTests(TrainFixture, unittest.TestCase):
    """MT-SOL-06: the launcher's checked refs are the ones the product freezes."""

    def run_train(self, *extra):
        status, out, err, _ = helpers.common.run(
            [sys.executable, "scripts/merge", "--train", "work/a", *extra[:2], "--review", self.na,
             "--train", "work/b", "--review", self.nb] + list(extra[2:]), cwd=self.root, env=IDENTITY, timeout=180)
        return status, out.decode() + err.decode()

    def test_a_moved_pinned_ref_refuses_before_stacking(self):
        a = self.branch("work/a", {"a.txt": "a\n"})
        b = self.branch("work/b", {"b.txt": "b\n"})
        self.na, self.nb = self.note(a), self.note(b)
        for extra, expected in ((["--head", b], "work/a moved to %s during the train (frozen at %s)" % (a[:12], b[:12])),
                                (["--head", a, "--expect-main", a],
                                 "main moved to %s during the train (expected %s)" % (self.base[:12], a[:12]))):
            with self.subTest(extra=extra):
                status, out = self.run_train(*extra)
                self.assertEqual(status, 2, out)
                self.assertIn(expected, out)
                self.assertEqual(self.git("rev-parse", "main"), self.base)
                self.assert_nothing_left()


class ChainCheckTests(TrainFixture, unittest.TestCase):
    """Single-merge checks the merge-queue chain added (bf6fdb54) apply to trains too."""

    def test_a_checked_out_main_refuses_the_train_before_stacking(self):
        a = self.branch("work/a", {"a.txt": "a\n"})
        b = self.branch("work/b", {"b.txt": "b\n"})
        self.git("checkout", "-q", "main")
        status, out, err, _ = helpers.common.run(
            [sys.executable, "scripts/merge", "--train", "work/a", "--review", self.note(a), "--train", "work/b",
             "--review", self.note(b)], cwd=self.root, env=IDENTITY, timeout=180)
        text = out.decode() + err.decode()
        self.assertEqual(status, 2, text)
        self.assertIn("REFUSED: main is checked out in worktree", text)
        self.assertNotIn("step 1-2", text)
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        self.assert_nothing_left()

    def test_a_nonzero_long_exit_still_refuses_and_names_the_items(self):
        rec = record(ASSERTION, tier="long")
        item = {"id": "long-a", "tier": "long", "kind": "python-unittest", "start": "checks", "timeout": 60}
        with mock.patch.object(mergeflow, "run_tier", return_value=(1, mock.Mock(record=rec, files={}))), \
                mock.patch.object(mergeflow, "worktree_clean") as clean:
            with self.assertRaises(mergeflow.GateFailed) as caught:
                mergeflow._long(dict(FROZEN, main="m" * 40), "/unused", [item], {}, None, [])
        self.assertEqual(str(caught.exception), "scripts/check --long exited 1 on the candidate")
        self.assertEqual((caught.exception.tier, caught.exception.failed[0]["item"]), ("long", "bad-item"))
        clean.assert_not_called()


class FastBaseTests(unittest.TestCase):
    """MT-SOL-04: Fast path selection compares the candidate with the frozen main."""

    def test_scripts_check_gets_the_frozen_main_over_an_inherited_base(self):
        seen = []

        def fake_run(cmd, cwd=None, env=None, timeout=None, **kwargs):
            seen.append((cmd, env))
            return 1, b"", b"", 0

        frozen = {"main": "m" * 40, "candidate": "c" * 40, "tree": "t" * 40}
        with mock.patch.dict(os.environ, {"SIGRELAY_CHECK_BASE": "refs/heads/elsewhere"}), \
                mock.patch.object(mergeflow.common, "git"), \
                mock.patch.object(mergeflow.gatepolicy, "read", return_value=mergeflow.gatepolicy.legacy()), \
                mock.patch.object(mergeflow.sources.Source, "paths", return_value=[]), \
                mock.patch.object(mergeflow.longev, "candidate_items", return_value=[]), \
                mock.patch.object(mergeflow, "changed_paths", return_value=[]), \
                mock.patch.object(mergeflow.longev, "candidate_digests", return_value={}), \
                mock.patch.object(mergeflow, "scan_merge_history"), \
                mock.patch.object(mergeflow.common, "run", side_effect=fake_run), mock.patch("sys.stdout"):
            with self.assertRaisesRegex(mergeflow.Refused, "wrote no log"):
                mergeflow.check_step(frozen, [], "/nonexistent-merge-worktree", None, {"milestone": {"clean": "x"}},
                                     items=[])
        cmd, env = seen[0]
        self.assertIn("--fast", cmd)
        self.assertEqual(env["SIGRELAY_CHECK_BASE"], "m" * 40)


@unittest.skipUnless(helpers.have("gitleaks") and rustc_matches_pin(), "needs gitleaks and the pinned rustc")
class FastSelectionMergeTests(TrainFixture, unittest.TestCase):
    """MT-SOL-04 integration: after the clean checkpoint, a Fast item that only the first member triggers runs
    on the tip even when the ordinary main ref already contains that member."""

    def test_fast_item_of_the_first_member_runs_against_the_frozen_main(self):
        start = self.base
        self.git("checkout", "-q", "main")
        helpers.write(self.root, "gates/lifecycle.toml", '[milestone]\nname = "t"\nopened = "%s"\nclean = "%s"\n'
                      % (start, start))
        helpers.write(self.root, "gates/tiers.toml", TIERS + '[[test]]\nid = "a-only"\ntier = "fast"\n'
                      'kind = "python-unittest"\nstart = "checks_a"\npaths = ["a/"]\ntimeout = 120\n')
        helpers.write(self.root, "checks_a/test_a.py", CHECK_TEST)
        self.git("add", "-A", "gates", "checks_a")
        self.git("commit", "-q", "-m", "clean checkpoint and a path-conditional Fast item")
        self.git("checkout", "-q", "--detach", "main")
        self.base = self.git("rev-parse", "main")
        self.git("branch", "alternate-main", self.base)
        a = self.branch("work/a", {"a/x.txt": "a\n"})
        b = self.branch("work/b", {"docs/b.md": "b\n"})
        self.git("update-ref", "refs/heads/main", a)  # the ordinary main already holds member a
        status, out, err, _ = helpers.common.run(
            [sys.executable, "scripts/merge", "--train", "work/a", "--review", self.note(a), "--train", "work/b",
             "--review", self.note(b), "--main", "alternate-main"], cwd=self.root, env=IDENTITY, timeout=600)
        text = out.decode() + err.decode()
        self.assertEqual(status, 0, text)
        merges = os.path.join(self.evidence, "merges")
        folder = os.path.join(merges, sorted(os.listdir(merges))[0])
        with open(os.path.join(folder, "merge-record.json"), encoding="utf-8") as handle:
            rec = json.load(handle)
        with open(os.path.join(folder, rec["checks"]["fast"]["record"]), encoding="utf-8") as handle:
            fast = json.load(handle)
        tests = next(c for c in fast["checks"] if c["name"] == "tests:fast")["details"]
        self.assertIn("a-only", [run["id"] for run in tests["items"]])
        self.assertNotIn("a-only", tests["path_skipped"])


@unittest.skipUnless(helpers.have("gitleaks") and rustc_matches_pin(), "needs gitleaks and the pinned rustc")
class TrainMergeTests(TrainFixture, unittest.TestCase):
    """Integration: two tiny synthetic branches through scripts/merge --train with real gates."""

    def merge(self, *extra, members=None, pins=False):
        args = [sys.executable, "scripts/merge"] + (["--expect-main", self.base] if pins else [])
        for branch, review in members or self.pairs:
            args += ["--train", branch] + (["--head", self.git("rev-parse", branch)] if pins else []) + \
                ["--review", review]
        status, out, err, _ = helpers.common.run(args + list(extra), cwd=self.root, env=IDENTITY, timeout=600)
        text = out.decode() + err.decode()
        result = json.loads(text.split("train result: ", 1)[1].splitlines()[0])
        self.assertEqual(result["exit"], status, text)
        return status, text, result

    def records(self):
        merges = os.path.join(self.evidence, "merges")
        names = sorted(os.listdir(merges)) if os.path.isdir(merges) else []
        out = []
        for name in names:
            with open(os.path.join(merges, name, "merge-record.json"), encoding="utf-8") as handle:
                out.append((os.path.join(merges, name), json.load(handle)))
        return out

    def setUp(self):
        TrainFixture.setUp(self)
        self.a = self.branch("work/a", {"docs/a.md": "a\n"})

    def test_two_branches_land_atomically_with_one_record_each(self):
        b = self.branch("work/b", {"docs/b.md": "b\n"})
        self.pairs = [("work/a", self.note(self.a)), ("work/b", self.note(b))]
        status, out, result = self.merge(pins=True)
        self.assertEqual(status, 0, out)
        tip = self.git("rev-parse", "main")
        self.assertEqual(self.git("rev-parse", "main^"), self.a)
        self.assertEqual(self.git("rev-parse", "work/b"), b)
        self.assertEqual([row["result"] for row in result["attempts"]], ["landed"])
        records = self.records()
        self.assertEqual(len(records), 2)
        by_branch = {rec["branch"]: (folder, rec) for folder, rec in records}
        shared = set()
        for position, (branch, review) in enumerate(self.pairs, 1):
            folder, rec = by_branch[branch]
            self.assertEqual((rec["mode"], rec["train"]["position"], rec["train"]["size"]), ("train", position, 2))
            self.assertEqual((rec["tested_tip"], rec["train"]["tested_tip"]), (tip, tip))
            self.assertEqual(rec["train"]["main_before"], self.base)
            self.assertEqual(rec["reviewed_base"], self.base if position == 1 else self.a)
            self.assertEqual(rec["candidate"], self.a if position == 1 else tip)
            self.assertEqual(rec["preparation"], "reuse" if position == 1 else "replay")
            self.assertEqual([n["given_path"] for n in rec["review_notes"]], [review])
            self.assertEqual(helpers.read(os.path.join(folder, rec["review_notes"][0]["file"])), helpers.read(review))
            self.assertEqual(rec["review"]["approving_notes"], [review])
            self.assertEqual(rec["checks"]["full"]["result"], "pass")
            self.assertEqual(sorted(rec["train"]["records"]), sorted(os.path.basename(f) for f, _ in records))
            checks = {k: v["sha384"] for k, v in rec["files"].items() if k.startswith("checks/")}
            self.assertTrue(any("/raw/" in k for k in checks))
            shared.add((rec["train"]["evidence_sha384"], json.dumps(checks, sort_keys=True)))
            with open(os.path.join(folder, "outcome.json"), encoding="utf-8") as handle:
                outcome = json.load(handle)
            self.assertEqual((outcome["main"], outcome["main_actual"], outcome["tested_tip"]),
                             ("fast-forwarded", tip, tip))
        self.assertEqual(len(shared), 1)
        self.assert_nothing_left()

    def test_a_gate_failure_merges_nothing_and_names_the_failed_item(self):
        b = self.branch("work/b", {"checks/test_train_failure.py": FAILING_TEST})
        self.pairs = [("work/a", self.note(self.a)), ("work/b", self.note(b))]
        status, out, result = self.merge()
        self.assertEqual(status, 2, out)
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        self.assertEqual(self.records(), [])
        self.assertIn("failed items: tests:full/scratch (scratch::test_train_failure.T.test_train_failure)", out)
        self.assertIn("nothing was merged; merge the members one by one", out)
        self.assertEqual(len(result["attempts"]), 1)  # no retries: bisect is not part of this tool
        attempt = result["attempts"][0]
        self.assertEqual((attempt["result"], attempt["tier"]), ("gate failed", "full"))
        self.assertEqual(attempt["failed"][0]["item"], "scratch")
        self.assertIn("refused check diagnostics: ", out)
        self.assertEqual((self.git("rev-parse", "work/a"), self.git("rev-parse", "work/b")), (self.a, b))
        self.assert_nothing_left()


if __name__ == "__main__":
    unittest.main()
