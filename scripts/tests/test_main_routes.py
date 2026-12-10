"""Direct main merges and main trains: which rosters they run, and what they refuse before main moves.

The numbers are the cases of the machinery r9 report. The gate processes are replaced (see devfixture).
"""

import unittest
from unittest import mock

import helpers  # noqa: F401
import devfixture
from devfixture import FAST, FULL, LONG, cargo_raw, policy, registry, unittest_raw
from lib import gatepolicy, longev, mergeflow, mergetrain

TIERS = "gates/tiers.toml"
ONE, TWO = "scratch::test_scratch.T.test_0", "scratch::test_scratch.T.test_1"


class MainRepo(devfixture.DevRepo):
    TESTS = {"m::quick": False, "m::slow_a": True, "m::slow_b": True}
    REQUIRED = {"scratch": {"start": "checks", "tiers": ["fast", "full"], "identities": [ONE, TWO]}}
    BASE_FILES = {"gates/review-paths.txt": "scope/\ngates/\n", gatepolicy.PATH: policy(required=REQUIRED)}

    def setUp(self):
        super().setUp()
        self.raws["scratch"] = unittest_raw(2)

    def merge(self, branch, status=0, author="gpt", reviewer="claude"):
        tip = self.git("rev-parse", branch)
        out = self.invoke([branch, "--review", self.approval(tip, self.base, author=author, reviewer=reviewer)], status)
        self.assertEqual(self.git("rev-parse", "main"), self.base if status else tip)
        return out

    def train(self, *branches, status=0):
        argv = []
        for branch in branches:
            head = self.git("rev-parse", branch)
            argv += ["--train", branch, "--head", head, "--review", self.approval(head, self.base)]
        return self.invoke(argv, status)


class DirectMainTests(MainRepo, unittest.TestCase):
    """Case 20."""

    def split(self):
        long = dict(LONG, paths=["moved/"])
        rows = (FAST, dict(FULL, id="full-quick", filters=["m::quick"]), dict(FULL, id="full-slow", filters=["m::slow"]),
                dict(long, id="long-a", filters=["--ignored", "slow_a"]), dict(long, id="long-b", filters=["--ignored", "slow_b"]))
        return rows, self.lane("lane/split", {TIERS: registry(*rows), "moved/x.txt": "x\n"})

    def test_20_split_and_retriggered_items_run_the_candidates_roster_after_cross_family_approval(self):
        rows, tip = self.split()
        self.raws["full-slow"] = cargo_raw({"m::slow_a": "ignored", "m::slow_b": "ignored", "m::slow_c": "ok"})
        self.assertIn("required Long item proofs-long was removed", self.admit("lane/split", status=2))
        self.assertIn("review verification failed", self.merge("lane/split", 2, author="claude", reviewer="claude"))
        self.assert_no_gate_ran()
        self.merge("lane/split")
        self.assertEqual([call.args[1] for call in self.gates.call_args_list], ["full", "long"])
        selected = [item["id"] for item in longev.required(list(rows), mergeflow.changed_paths(self.base, tip))]
        self.assertEqual((self.gates.call_args.args[2], selected), (["long-a", "long-b"], ["long-a", "long-b"]))

    def test_20_an_empty_caller_selection_still_runs_the_candidates_own_obligation(self):
        tip = self.lane("lane/one", {"scope/a.txt": "a\n"})
        self.assertEqual(self.check(tip, mode="merge-main", items=[])[1], ["proofs-long"])
        self.assertEqual(self.gates.call_args.args[1:3], ("long", ["proofs-long"]))

    def test_20_a_dropped_mandate_is_refused_before_any_gate(self):
        fewer = {"scratch": dict(self.REQUIRED["scratch"], identities=[ONE])}
        self.lane("lane/fewer", {gatepolicy.PATH: policy(required=fewer)})
        self.assertIn("candidate dropped predecessor required identities for scratch", self.merge("lane/fewer", 2))
        self.assert_no_gate_ran()

    def test_20_incomplete_or_contradicting_evidence_is_refused_before_main_moves(self):
        self.lane("lane/one", {"scope/a.txt": "a\n"})

        def totals(tier, record, files):
            if tier == "full":
                record["checks"][-1]["details"]["totals"]["tests"] += 1
        skipped = unittest_raw(2).replace("test_1 (test_scratch.T.test_1) ... ok", "test_1 (test_scratch.T.test_1) ... "
                                          "skipped 'absent'").replace("\nOK\n", "\nOK (skipped=1)\n")
        for label, raws, tamper, words in (
                ("mandate did not run", {"scratch": unittest_raw(1)}, None, "required check %s did not run" % TWO),
                ("mandate skipped", {"scratch": skipped}, None, "required check %s was skipped" % TWO),
                ("all ignored", {"proofs-full": cargo_raw({"m::quick": "ignored", "m::slow_a": "ignored"})}, None,
                 "proofs-full: no tests passed"),
                ("other Long tests", {"proofs-long": cargo_raw({"m::slow_a": "ok", "m::slow_c": "ok"})}, None,
                 "Long results differ from the selected Full ignored roster"),
                ("wrong totals", {}, totals, "the tests summary contradicts the verified runs")):
            with self.subTest(evidence=label):
                with mock.patch.dict(self.raws, raws), mock.patch.object(self, "tamper", tamper):
                    self.assertIn(words, self.merge("lane/one", 2))
        self.merge("lane/one")


class MainTrainTests(MainRepo, unittest.TestCase):
    """Case 21."""

    ADDED = dict(LONG, id="added", filters=["--ignored", "slow_b"], paths=["more/"])
    ITEMS = (FAST, FULL, dict(LONG, filters=["--ignored", "slow_a"]))

    def members(self, *branches):
        out, cursor = [], self.base
        for branch in branches:
            out.append({"pred": cursor, "boundary": self.git("rev-parse", branch)})
            cursor = out[-1]["boundary"]
        return out, cursor

    def test_21_an_added_item_is_selected_for_the_earlier_member_that_triggers_it(self):
        self.lane("lane/first", {"more/x.txt": "x\n"})
        self.lane("lane/second", {TIERS: registry(*self.ITEMS, self.ADDED)}, start="lane/first")
        members, tip = self.members("lane/first", "lane/second")
        union = mergetrain.long_union(members, tip, mergeflow.changed_paths(self.base, tip), direct_main=True)
        self.assertEqual([member["long"] for member in members], [["added"], ["proofs-long", "added"]])
        self.assertEqual([item["id"] for item in union], ["proofs-long", "added"])

    def test_21_an_obligation_of_the_whole_tip_that_no_member_selected_is_refused(self):
        self.lane("lane/first", {"docs/a.md": "a\n"})
        self.lane("lane/second", {"docs/b.md": "b\n"}, start="lane/first")
        members, tip = self.members("lane/first", "lane/second")
        paths = mergeflow.changed_paths(self.base, tip)
        self.assertEqual(mergetrain.long_union(members, tip, paths, direct_main=True), [])
        with self.assertRaisesRegex(mergeflow.Refused, "misses obligations of the whole train: proofs-long"):
            mergetrain.long_union(members, tip, paths + ["scope/a.txt"], direct_main=True)

    def test_21_an_add_only_train_runs_the_union_and_an_edited_item_is_refused_before_any_gate(self):
        self.lane("lane/edited", {TIERS: registry(FAST, FULL, dict(self.ITEMS[2], args=["-p", "other"]))})
        self.lane("lane/docs", {"docs/a.md": "a\n"})
        self.assertIn("removes or redefines proofs-long", self.train("lane/edited", "lane/docs", status=2))
        self.assert_no_gate_ran()
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        self.lane("lane/adds", {TIERS: registry(*self.ITEMS, self.ADDED)})
        self.train("lane/docs", "lane/adds")
        self.assertEqual(self.gates.call_args.args[1:3], ("long", ["proofs-long", "added"]))
        self.assertNotEqual(self.git("rev-parse", "main"), self.base)


if __name__ == "__main__":
    unittest.main()
