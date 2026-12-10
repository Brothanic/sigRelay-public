"""review-sol M7: a targeted repair of an ignored-only Long item, proven on real commits and stored bundle bytes.

Catalogs, digests, trees and both ancestry checks come from Git (devfixture). The bundles are written to disk and read
back with the loader that scripts/verify-long-repair uses.
"""

import json
import os
import unittest

import helpers
import devfixture
from devfixture import FAST, FULL, LONG, registry
from lib import common, mergeflow, repairproof


class IgnoredRepairTests(devfixture.DevRepo, unittest.TestCase):
    EXTRA = dict(FAST, id="proofs-extra", tier="full", start="extra")
    ITEMS = (FAST, FULL, LONG, EXTRA)
    TESTS = {"m::quick": False, "m::slow_a": True, "m::slow_b": True}

    def setUp(self):
        super().setUp()
        self.failed = self.lane("lane/failed", {"scope/a.txt": "broken\n"})
        self.between = self.lane("lane/between", {"docs/between.md": "unrelated\n"}, start="lane/failed")
        self.candidate = self.lane("lane/repair", {"scope/a.txt": "fixed\n"}, start="lane/between")
        self.folder = helpers.tmpdir(self)

    def stored(self, bundle):
        """The bundle after a round trip through its files on disk."""
        for rel, data in [(bundle.record_name, bundle.record_bytes)] + [
                (os.path.join(bundle.dir_name, rel), data) for rel, data in bundle.files.items()]:
            path = os.path.join(self.folder, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as handle:
                handle.write(data)
        loaded = mergeflow.load_bundle(os.path.join(self.folder, bundle.record_name))
        self.assertEqual((loaded.record_bytes, loaded.files), (bundle.record_bytes, bundle.files))
        self.assertEqual(json.loads(loaded.record_bytes), loaded.record)
        return loaded

    def bundles(self, candidate=None, *, base=None, full_tests=None, long_tests=None, change=None):
        candidate = candidate or self.candidate

        def edit(tier, record, files):
            if tier == "full" and change:
                change(record)
        self.tamper = edit
        full = self.stored(self.evidence(candidate, "full", base=base or self.base, tests=full_tests))
        long = self.stored(self.evidence(candidate, "long", only=[LONG["id"]], tests=long_tests))
        return full, long

    def verify(self, candidate=None, **fields):
        full, long = self.bundles(candidate, **fields)
        repairproof.verify(long, candidate or self.candidate, self.failed, LONG["id"],
                           common.sha384_bytes(long.record_bytes), full_bundle=full)

    def refused(self, words, candidate=None, **fields):
        with self.assertRaisesRegex(mergeflow.Refused, words):
            self.verify(candidate, **fields)

    def test_the_stored_repair_and_its_full_roster_are_accepted_for_each_valid_base(self):
        self.verify()
        self.verify(base=self.failed)

    def test_full_discovery_and_long_results_must_name_the_same_tests_not_just_as_many(self):
        renamed = {"m::quick": False, "m::slow_a": True, "m::slow_c": True}
        self.refused("does not prove the frozen targeted Long result", long_tests=renamed)
        self.refused("does not prove the frozen targeted Long result", full_tests=renamed)
        self.verify(full_tests=renamed, long_tests=renamed)

    def test_the_comparison_base_catalog_is_read_at_the_base(self):
        """The base's own Full item is gone at the failed tip and at the candidate, so only the base still names it."""
        self.failed = self.lane("lane/dropped", {"gates/tiers.toml": registry(FAST, FULL, LONG), "scope/b.txt": "b\n"})
        candidate = self.lane("lane/dropped-repair", {"scope/b.txt": "c\n"}, start="lane/dropped")
        self.refused("predecessor full item proofs-extra needs a coverage-preserving registry transition", candidate)
        self.verify(candidate, base=self.failed)

    def test_the_candidate_catalog_is_read_at_the_candidate(self):
        """A Full item added only by the repair is part of its roster; a record without that run is refused."""
        added = dict(FAST, id="proofs-added", tier="full", start="added")
        candidate = self.lane("lane/added", {"gates/tiers.toml": registry(FAST, FULL, LONG, self.EXTRA, added)},
                              start="lane/repair")
        self.verify(candidate)

        def drop(record):
            details = record["checks"][-1]["details"]
            details["items"] = [run for run in details["items"] if run["id"] != "proofs-added"]
            results = {k: v for run in details["items"] for k, v in run["results"].items()}
            details["totals"]["tests"] = len(results)
        self.refused("differ from the frozen full selection", candidate, change=drop)

    def test_the_failed_long_definition_is_read_at_the_failed_tip(self):
        changed = dict(LONG, filters=["--ignored", "m::slow"])
        candidate = self.lane("lane/redefined", {"gates/tiers.toml": registry(FAST, FULL, changed, self.EXTRA)},
                              start="lane/repair")
        with self.assertRaisesRegex(ValueError, "changed what it runs"):
            self.verify(candidate)

    def test_the_comparison_base_must_be_ancestral_to_the_failed_tip_itself(self):
        """The refused base is an ancestor of the candidate, but the failed tip does not contain it."""
        self.assertTrue(mergeflow._ancestor(self.between, self.candidate))
        self.refused("comparison base ancestral to the failed tip", base=self.between)

    def test_the_repair_must_descend_from_the_failed_tip(self):
        sibling = self.lane("lane/sibling", {"scope/a.txt": "fixed elsewhere\n"}, start="main")
        self.refused("does not continue the failed dev boundary", sibling)
        # Walking backwards is not a continuation either: here the failed tip is the newer commit.
        repaired, self.failed = self.failed, self.candidate
        self.refused("does not continue the failed dev boundary", repaired)

    def test_full_must_describe_the_candidates_own_tree_and_configuration(self):
        def tree(record):
            record["source"]["head_tree"] = record["source_final"]["head_tree"] = \
                self.git("rev-parse", self.failed + "^{tree}")
        self.refused("does not describe an unchanged clean candidate tree", change=tree)
        self.refused("did not cover the frozen base and candidate",
                     change=lambda record: record["config_sha384"].update({"gates/tiers.toml": "0" * 96}))


if __name__ == "__main__":
    unittest.main()
