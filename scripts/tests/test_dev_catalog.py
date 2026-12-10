"""Catalog transitions on every dev evidence route: admission, stored receipt, targeted repair and promotion.

The numbers are the cases of the machinery r9 report. The gate processes are replaced (see devfixture).
"""

import json
import os
from pathlib import Path
import unittest
from unittest import mock

import helpers
import devfixture
from devfixture import FAST, FULL, LONG, digest, policy, registry
from lib import common, devmerge, gatepolicy, longev, mergeflow, repairproof

TIERS = "gates/tiers.toml"
NEEDS = "needs a coverage-preserving registry transition"


class CatalogRepo(devfixture.DevRepo):
    NARROW = dict(FULL, filters=["m::quick", "m::slow"])
    ITEMS = (FAST, NARROW, LONG)
    TESTS = {"m::quick": False, "m::slow": True, "m::extra": False}

    def ledger(self, *receipts, base=None):
        frozen = {"main": base or self.base, "candidate": self.git("rev-parse", "dev")}
        return devmerge.verify_admissions(frozen, [str(path) for path in receipts], str(self.store))

    def repair(self, branch, start, base):
        """Verify a targeted repair of the Long item on branch, compared with base."""
        failed = self.git("rev-parse", start)
        tip = self.lane(branch, {"scope/repair.txt": "repaired\n"}, start=start)
        full = self.evidence(tip, "full", base=base)
        long = self.evidence(tip, "long", only=["proofs-long"])
        repairproof.verify(long, tip, failed, "proofs-long", common.sha384_bytes(long.record_bytes), full_bundle=full)

    def unchecked(self):
        """Admit a transition the production check refuses, so that the later routes can be tried on it."""
        return mock.patch.object(longev, "require_catalog_transition")

    def every_route_accepts(self, files):
        self.lane("lane/one", files)
        receipt = self.admit("lane/one")
        self.ledger(receipt)
        self.repair("lane/repair", "dev", self.base)
        self.promote([receipt])
        self.assertEqual(self.git("rev-parse", "main"), self.git("rev-parse", "dev"))

    def every_route_refuses(self, files, words):
        tip = self.lane("lane/one", files)
        self.assertIn(words, self.admit("lane/one", status=2))
        self.assert_no_gate_ran()
        with self.unchecked():
            receipt = self.admit("lane/one")
        self.scan.reset_mock()
        self.gates.reset_mock()
        with self.assertRaisesRegex(mergeflow.Refused, words):
            self.ledger(receipt)
        with self.assertRaisesRegex(mergeflow.Refused, words):
            self.repair("lane/repair", "dev", self.base)
        with self.assertRaisesRegex(mergeflow.Refused, words):
            self.check(tip, mode="promote-dev")
        self.assertIn(words, self.promote([receipt], status=2))
        self.assert_no_gate_ran()
        self.assertEqual(self.git("rev-parse", "main"), self.base)


class BroadenedFullTests(CatalogRepo, unittest.TestCase):
    """Case 5."""

    def test_05_a_broadened_full_filter_passes_every_route(self):
        broad = dict(self.NARROW, filters=["m::quick", "m::slow", "m::extra"])
        self.every_route_accepts({TIERS: registry(FAST, broad, LONG), "scope/a.txt": "a\n"})

    def test_05_a_removed_predecessor_selection_is_refused_on_every_route(self):
        fewer = dict(self.NARROW, filters=["m::slow", "m::extra"])
        self.every_route_refuses({TIERS: registry(FAST, fewer, LONG), "scope/a.txt": "a\n"},
                                 "predecessor full item proofs-full " + NEEDS)


class RenamedFullTests(CatalogRepo, unittest.TestCase):
    """Case 6."""

    def renamed(self, base_digest=None):
        before, after = registry(*self.ITEMS), registry(FAST, dict(self.NARROW, id="proofs-renamed"), LONG)
        transition = {"base_sha384": base_digest or digest(before), "candidate_sha384": digest(after),
                      "items": {"proofs-full": ["proofs-renamed"]}}
        return {TIERS: after, gatepolicy.PATH: policy(registry_transition=transition), "scope/a.txt": "a\n"}

    def test_06_a_rename_under_its_exact_transition_passes_every_route(self):
        self.every_route_accepts(self.renamed())

    def test_06_a_transition_from_another_predecessor_is_refused_on_every_route(self):
        self.every_route_refuses(self.renamed("0" * 96), "predecessor full item proofs-full " + NEEDS)


class SuccessiveTransitionTests(CatalogRepo, unittest.TestCase):
    """Cases 7 and 27: each step is valid for its own predecessor, but not for an older main."""

    def rename(self, branch, rows, new_rows, old, new, start="dev"):
        before, after = registry(*rows), registry(*new_rows)
        transition = {"base_sha384": digest(before), "candidate_sha384": digest(after), "items": {old: [new]}}
        return self.lane(branch, {TIERS: after, gatepolicy.PATH: policy(registry_transition=transition)}, start=start)

    def rows(self, name):
        return FAST, dict(self.NARROW, id=name), LONG

    def test_07_a_second_rename_waits_until_the_first_is_on_main(self):
        self.rename("lane/b", self.ITEMS, self.rows("proofs-b"), "proofs-full", "proofs-b")
        one = self.admit("lane/b")
        self.rename("lane/c", self.rows("proofs-b"), self.rows("proofs-c"), "proofs-b", "proofs-c")
        self.scan.reset_mock()
        self.gates.reset_mock()
        self.assertIn("predecessor full item proofs-full " + NEEDS, self.admit("lane/c", status=2))
        self.assert_no_gate_ran()
        self.promote([one])
        self.promote([self.admit("lane/c")])
        self.assertEqual(self.git("rev-parse", "main"), self.git("rev-parse", "lane/c"))

    def test_07_already_witnessed_renames_promote_one_prefix_at_a_time(self):
        first = self.rename("lane/b", self.ITEMS, self.rows("proofs-b"), "proofs-full", "proofs-b")
        one = self.admit("lane/b")
        self.rename("lane/c", self.rows("proofs-b"), self.rows("proofs-c"), "proofs-b", "proofs-c")
        compare = mergeflow.catalog_transition

        def own_predecessor_only(base, candidate, **options):
            return compare(first if base == self.base else base, candidate, **options)
        with mock.patch.object(mergeflow, "catalog_transition", side_effect=own_predecessor_only):
            two = self.admit("lane/c")
        self.ledger(one, two)
        self.assertIn("predecessor full item proofs-full " + NEEDS, self.promote([one, two], status=2))
        self.promote([one], candidate=first)
        self.promote([two])
        self.assertEqual(self.git("rev-parse", "main"), self.git("rev-parse", "dev"))

    def test_27_a_moving_main_prefix_needs_each_digest_bound_step_in_order(self):
        extra = dict(FAST, id="optional-x", tier="full", start="x", identity_prefix="optional")
        renamed, unrelated = dict(extra, id="optional-y"), dict(FAST, id="unrelated", tier="full", start="u")
        with_x = self.ITEMS + (extra,)
        first = self.lane("lane/b", {TIERS: registry(*with_x)})
        one = self.admit("lane/b")
        second = self.rename("lane/c", with_x, self.ITEMS + (renamed,), "optional-x", "optional-y")
        two = self.admit("lane/c")
        self.lane("lane/d", {TIERS: registry(*self.ITEMS, renamed, unrelated)})
        three = self.admit("lane/d")
        self.promote([one], candidate=first)
        self.assertIn("predecessor full item optional-x " + NEEDS, self.promote([two, three], status=2))
        self.promote([two], candidate=second)
        self.promote([three])
        self.assertEqual(self.git("rev-parse", "main"), self.git("rev-parse", "dev"))


class CarriedApprovalTests(devfixture.DevRepo, unittest.TestCase):
    """Case 29: a protected lane, then a lane whose approval is carried from a sibling series."""

    def test_29_carried_notes_replay_but_promotion_needs_its_own_aggregate_note_and_every_bundle(self):
        self.lane("lane/protected", {"scope/a.txt": "a\n"})
        one = self.admit("lane/protected")
        sibling = self.lane("lane/sibling", {"docs/b.md": "b\n"}, start="main")
        self.track("dev")
        self.git("switch", "-q", "-c", "lane/carried")
        self.git("cherry-pick", sibling)
        tip, base = self.git("rev-parse", "HEAD"), self.git("rev-parse", "dev")
        self.track("dev")
        carried = self.approval(sibling, self.base)
        self.invoke(["--integrate-dev", "lane/carried", "--expect-dev", base, "--expect-candidate", tip, "--review", carried])
        two = self.receipt(tip)
        carry, = json.loads(two.read_bytes())["review"]["carried_approvals"]
        self.assertEqual((carry["approved_commit"], carry["candidate"]), (sibling, tip))
        frozen = {"main": self.base, "candidate": tip}
        _, _, receipts, authors, _ = devmerge.verify_admissions(frozen, [str(one), str(two)], str(self.store))
        self.assertEqual(([row["id"] for row in receipts], authors), ([one.parent.name, two.parent.name], {"gpt"}))
        self.gates.reset_mock()
        with mock.patch.object(self, "approval", return_value=carried):
            self.assertIn("must approve the exact frozen main and dev pins", self.promote([one, two], status=2))
        swapped = self.approval(tip, self.base, [two, one], reviewer="human")
        with mock.patch.object(self, "approval", return_value=swapped):
            self.assertIn("must name the ordered admission IDs", self.promote([one, two], status=2))
        same_family = self.approval(tip, self.base, [one, two], author="claude", reviewer="gpt")
        with mock.patch.object(self, "approval", return_value=same_family):
            self.assertIn("no aggregate cross-family reviewer for protected gpt changes", self.promote([one, two], status=2))
        kept = one.parent.with_name("kept")
        one.parent.rename(kept)
        self.assertIn("could not validate the frozen admission ledger", self.promote([one, two], status=2))
        self.gates.assert_not_called()
        kept.rename(one.parent)
        self.promote([one, two])
        self.assertEqual(self.git("rev-parse", "main"), tip)


class InheritedReceiptTests(unittest.TestCase):
    """A refused scratch promotion never writes to the failure receipt of the run that started the tests."""

    def test_refused_scratch_promotions_leave_the_outer_receipt_alone(self):
        outer = Path(helpers.tmpdir(self)) / "promotion-failure.json"
        outer.write_bytes(b"outer\n")
        result = unittest.TestResult()
        with mock.patch.dict(os.environ, SIGRELAY_PROMOTION_FAILURE_RECEIPT=str(outer)):
            CarriedApprovalTests(
                "test_29_carried_notes_replay_but_promotion_needs_its_own_aggregate_note_and_every_bundle").run(result)
            self.assertEqual(os.environ["SIGRELAY_PROMOTION_FAILURE_RECEIPT"], str(outer))
        self.assertEqual((result.testsRun, result.failures, result.errors), (1, [], []))
        self.assertEqual(outer.read_bytes(), b"outer\n")


if __name__ == "__main__":
    unittest.main()
