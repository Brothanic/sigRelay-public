"""Types, limits and counts in the gate evidence itself: capacity scale, durations, budgets, scanner counts, advisory age.

The numbers are the cases of the machinery r9 report. The gate processes are replaced (see devfixture).
"""

import datetime
import json
import os
import unittest
from unittest import mock

import helpers
import devfixture
from devfixture import FAST, FULL, LONG
from lib import common, deps, devmerge, evbundle, gatepolicy, gateresults, lifecycle, longev, mergeflow, pathpolicy, \
    sources, testcheck, testsrun

MISSING = object()


class TierEvidence(devfixture.DevRepo):
    ITEMS = (FAST, FULL, dict(LONG, filters=["m::quick"]))

    def setUp(self):
        super().setUp()
        self.candidate = self.lane("lane/one", {"scope/a.txt": "a\n"})
        self.policy = gatepolicy.read(sources.Source(self.candidate))
        self.assertTrue(self.policy.receipt)

    def verify(self, tier, **changes):
        """Verify one otherwise valid modern bundle of the tier, as direct main does."""
        def edit(_, record, files):
            for key, value in changes.items():
                record.pop(key, None) if value is MISSING else record.update({key: value})
        self.tamper = edit
        bundle = self.evidence(self.candidate, tier, base=self.base)
        frozen = {"main": self.base, "candidate": self.candidate, "tree": devmerge.tree(self.candidate), "mode": "merge-main"}
        catalog, digests = longev.candidate_items(self.candidate), longev.candidate_digests(self.candidate)
        if tier == "long":
            with mock.patch.object(mergeflow, "load_bundle", return_value=bundle):
                return mergeflow._long(frozen, "unused", testsrun.items_for("long", catalog), digests, "supplied.json", [],
                                       full=None, catalog=catalog, policy=self.policy)
        return mergeflow.verify_tier(bundle, frozen, tier, 0, digests, testsrun.items_for(tier, catalog),
                                     mergeflow.changed_paths(self.base, self.candidate), self.policy)

    def refused(self, tier, words, **changes):
        with self.assertRaisesRegex(mergeflow.Refused, words):
            self.verify(tier, **changes)


class ScaleAndDurationTests(TierEvidence, unittest.TestCase):
    def test_12_modern_evidence_needs_both_scale_fields_with_their_exact_types(self):
        for tier in ("fast", "full", "long"):
            self.verify(tier)
            for changes in ({"capacity_scale": True}, {"capacity_scale_decimal": 1}, {"capacity_scale": MISSING},
                            {"capacity_scale_decimal": MISSING}):
                with self.subTest(tier=tier, changes=sorted(changes.items(), key=str)):
                    self.refused(tier, "capacity_scale=1", **changes)

    def test_13_modern_evidence_needs_a_finite_nonnegative_numeric_duration(self):
        for tier in ("fast", "full", "long"):
            self.verify(tier, wall_seconds=0)
            for value in (-1, -0.5, True, MISSING, float("nan"), float("inf"), "1"):
                with self.subTest(tier=tier, value=str(value)):
                    self.refused(tier, "must give a finite nonnegative wall duration", wall_seconds=value)


class FrozenBudgetTests(devfixture.DevRepo, unittest.TestCase):
    """Case 14: a stored clean admission is judged by the budget frozen in its own candidate."""

    @staticmethod
    def life(seconds):
        return {"gates/lifecycle.toml": '[milestone]\nname = "M"\nopened = "UNSET"\nclean = "%s"\n\n[budget]\n'
                                        'fast_seconds = %d\nfull_seconds = %d\n' % ("c" * 40, seconds, seconds)}

    def replay(self, seconds, later):
        """Admit a clean candidate with a 10-second budget, then change the budget and replay the first receipt."""
        self.tamper = lambda tier, record, files: record.update(wall_seconds=seconds)
        self.lane("lane/clean", self.life(10))
        with mock.patch.object(mergeflow, "require_duration"):
            one = self.admit("lane/clean")
        self.tamper = None
        self.lane("lane/later", self.life(later))
        two = self.admit("lane/later")
        frozen = {"main": self.base, "candidate": self.git("rev-parse", "dev")}
        return devmerge.verify_admissions(frozen, [str(one), str(two)], str(self.store))

    def test_14_a_run_over_its_frozen_budget_is_refused_under_a_looser_later_budget(self):
        with self.assertRaisesRegex(mergeflow.Refused, "must meet its 10s budget .took 10.1s"):
            self.replay(10.1, later=100)

    def test_14_a_run_inside_its_frozen_budget_is_accepted_under_a_tighter_later_budget(self):
        self.replay(9.9, later=5)


class ScannerCountTests(TierEvidence, unittest.TestCase):
    """Case 15: the tree scan must claim exactly the regular files of the frozen tree."""

    def claim(self, count):
        def edit(_, record, files):
            next(c for c in record["checks"] if c["step"] == "secrets:tree")["details"]["files_scanned"] = count
        self.tamper = edit
        return gateresults.problems(self.evidence(self.candidate, "full", base=self.base), self.candidate, self.policy)

    def test_15_the_tree_scan_claims_every_regular_file_and_no_link(self):
        os.symlink("scope/a.txt", self.root / "link.txt")
        self.git("switch", "-q", "lane/one")
        self.candidate = self.commit("approved link")
        modes = [row.split()[0] for row in self.git("ls-tree", "-r", self.candidate).splitlines()]
        regular, links = modes.count("100644"), modes.count("120000")
        self.assertEqual((regular > 3, links), (True, 1))
        with mock.patch.dict(pathpolicy.SYMLINKS, {"link.txt": "scope/a.txt"}):
            self.assertEqual(self.claim(regular), [])
            for count in (1, regular - 1, regular + links, 0, True):
                with self.subTest(claimed=count):
                    self.assertEqual(self.claim(count), ["secrets:tree: incomplete or contradictory non-test evidence"])


class AdvisoryAgeTests(unittest.TestCase):
    """Case 16: the advisory database age counts from the recorded start of the run, not from the replay."""

    START = datetime.datetime(2026, 1, 20, 12, 0, 0, tzinfo=datetime.timezone.utc)
    LOG = b'{"type":"summary","fields":{"advisories":{"errors":0,"warnings":0,"notes":0,"helps":0}}}\n'

    def problems(self, age):
        stamp = (self.START - age).isoformat()
        command = ["cargo", "deny", "--locked", "--format", "json", "--config", "/checkout/deny.toml", "--offline", "check"]
        summary, diagnostics = deps._deny_summary(self.LOG)
        self.assertTrue(summary)
        raw = {name: {"file": "raw/%s.log" % name, "sha384": common.sha384_bytes(self.LOG)}
               for name in ("cargo-deny-fetch", "cargo-deny-core")}
        details = {"exceptions": 0, "problems": [], "advisory_db_last_commit": stamp,
                   "fetch": {"command": ["cargo", "deny", "--config", "/checkout/deny.toml", "fetch", "db"], "exit_code": 0,
                             "raw_log": raw["cargo-deny-fetch"]},
                   "core": {"command": command, "exit_code": 0, "summary": summary, "diagnostics": diagnostics,
                            "raw_log": raw["cargo-deny-core"]}}
        record = {"started": self.START.strftime("%Y-%m-%dT%H:%M:%SZ"), "environment": {"cargo_network": "offline"},
                  "checks": [{"step": "cargo-deny", "name": "deps:cargo-deny", "status": "pass", "seconds": 1.0,
                              "summary": "advisories clean", "details": details}]}
        bundle = evbundle.Bundle("full.json", json.dumps(record).encode(), "full.d",
                                 {ref["file"]: self.LOG for ref in raw.values()})
        frozen = {"gates/dependencies.toml": b'[[lockfile]]\npath = "core/Cargo.lock"\ndrift = "cargo"\n'}
        source = mock.Mock()
        source.paths.return_value = sorted(frozen)
        source.read.side_effect = frozen.get
        with mock.patch.object(gateresults.sources, "Source", return_value=source):
            return gateresults.problems(bundle, "c" * 40, mock.Mock(receipt={"version": 1}))

    def test_16_seven_whole_days_are_accepted_and_eight_are_refused_whenever_it_is_replayed(self):
        day = datetime.timedelta(days=1)
        for age in (7 * day, 8 * day - datetime.timedelta(seconds=1)):
            self.assertEqual(self.problems(age), [])
        self.assertEqual(self.problems(8 * day), ["cargo-deny: incomplete or contradictory non-test evidence"])


if __name__ == "__main__":
    unittest.main()
