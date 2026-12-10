"""What dev intake must refuse from the frozen registry and policy: unprovable ignored-only Long items, missing
mandatory items, changed Long definitions, and changes that only a later promotion would notice.

The numbers are the cases of the machinery r9 report. The gate processes are replaced (see devfixture).
"""

import json
import unittest

import helpers  # noqa: F401
import devfixture
from devfixture import FAST, FULL, LONG, policy, registry
from lib import common, gatepolicy, mergeflow

TIERS = "gates/tiers.toml"


class IgnoredDiscoveryTests(devfixture.DevRepo, unittest.TestCase):
    """Case 22: the first admission of an ignored-only Long item."""

    ITEMS = (FAST, dict(FULL, skip=["hidden"]), LONG)
    TESTS = {"m::quick": False, "m::slow": True, "m::hidden": True}
    WORKSPACE = dict(LONG, id="other-workspace", workspace="other")
    NAMESPACE = dict(LONG, id="other-namespace", identity_namespace="layer")

    def add(self, name, *items, files=()):
        return self.lane(name, {TIERS: registry(*self.ITEMS, *items), **dict(files)})

    def test_22_items_without_compatible_full_discovery_are_named_before_any_gate(self):
        for label, items in (("workspace", [self.WORKSPACE]), ("namespace", [self.NAMESPACE]),
                             ("both", [self.WORKSPACE, self.NAMESPACE])):
            with self.subTest(differs=label):
                with self.assertRaises(mergeflow.Refused) as refused:
                    self.check(self.add("lane/" + label, *items))
                self.assertEqual(str(refused.exception), "deferred Long items have no compatible Full discovery: " +
                                 ", ".join(item["id"] for item in items))
        self.assert_no_gate_ran()

    def test_22_a_full_item_that_only_runs_ignored_tests_is_no_discovery(self):
        running = dict(FULL, id="other-full", workspace="other", filters=["--include-ignored"])
        with self.assertRaisesRegex(mergeflow.Refused, "no compatible Full discovery: other-workspace"):
            self.check(self.add("lane/running", self.WORKSPACE, running))
        self.assert_no_gate_ran()

    def test_22_matching_full_discovery_is_accepted(self):
        other = {"identity_namespace": "other", "workspace": "other"}
        candidate = self.add("lane/matching", dict(self.WORKSPACE, **other), dict(FULL, id="other-full", **other),
                             files={"other/tests.json": json.dumps({"o::quick": False, "o::slow": True})})
        self.assertEqual(self.check(candidate)[1], ["proofs-long", "other-workspace"])

    def test_22_an_identity_that_full_filters_out_is_named_after_full_and_nothing_is_published(self):
        items = [dict(LONG, id="proofs-hidden", filters=["--ignored", "m::hidden"])]
        self.ITEMS = (FAST, dict(FULL, skip=["hidden"]), dict(LONG, filters=["--ignored", "m::slow"]))
        self.git("update-ref", "refs/heads/main", self.lane("base", {TIERS: registry(*self.ITEMS)}))
        self.git("update-ref", "refs/heads/dev", "main")
        self.base = self.git("rev-parse", "main")
        self.add("lane/hidden", *items)
        out = self.admit("lane/hidden", status=2)
        self.assertIn("proofs-hidden: Full discovered no selected ignored tests", out)
        self.assertNotIn("proofs-long:", out)
        self.assertEqual([call.args[1] for call in self.gates.call_args_list], ["fast", "full"])
        self.assertFalse((self.store / "merges").exists())
        self.assertEqual(self.git("rev-parse", "dev"), self.base)


class MandatoryRosterTests(devfixture.DevRepo, unittest.TestCase):
    """Case 23: a mandatory item in the policy without a matching registry row."""

    ROW = {"id": "mandatory", "tier": "fast", "kind": "python-unittest", "start": "mandatory", "timeout": 30}

    def candidate(self, label, *rows):
        required = {"mandatory": {"start": "mandatory", "tiers": ["fast", "full"],
                                  "identities": ["mandatory::test_scratch.T.test_0"]}}
        return self.lane("lane/" + label, {gatepolicy.PATH: policy(required=required), TIERS: registry(*self.ITEMS, *rows),
                                           "mandatory/test_scratch.py": devfixture.CHECK})

    OMISSIONS = (("both", (), ("fast", "full")), ("fast", (dict(ROW, tier="full"),), ("fast",)),
                 ("full", (dict(ROW, covered_in_full=True),), ("full",)),
                 ("start", (dict(ROW, start="elsewhere"),), ("fast", "full")))

    def test_23_every_dev_route_refuses_before_the_outgoing_scan_and_any_tier(self):
        for label, rows, tiers in self.OMISSIONS:
            tip = self.candidate(label, *rows)
            for mode in ("integrate-dev", "promote-dev"):
                with self.subTest(omitted=label, mode=mode):
                    with self.assertRaises(mergeflow.Refused) as refused:
                        self.check(tip, mode=mode)
                    self.assertEqual(str(refused.exception), "mandatory dev roster refused: " + "; ".join(
                        "required item mandatory (start mandatory) is missing from the %s tier" % tier for tier in tiers))
        self.assert_no_gate_ran()

    def test_23_a_complete_roster_passes_both_dev_routes(self):
        tip = self.candidate("complete", self.ROW)
        for mode in ("integrate-dev", "promote-dev"):
            self.check(tip, mode=mode)

    def test_23_direct_main_still_refuses_in_the_tier_verification(self):
        tip = self.candidate("direct")
        with self.assertRaisesRegex(mergeflow.GateFailed, "full evidence refused: required item mandatory"):
            self.check(tip, mode="merge-main")
        self.scan.assert_called_once()
        self.assertEqual([call.args[1] for call in self.gates.call_args_list], ["full"])


class LongDefinitionTests(devfixture.DevRepo, unittest.TestCase):
    """Case 19."""

    def test_19_a_changed_or_reverted_binding_long_definition_is_refused_before_any_gate(self):
        original = {TIERS: registry(*self.ITEMS)}
        changed = {TIERS: registry(FAST, FULL, dict(LONG, args=["-p", "other"]))}
        for label, steps in (("changed", (changed,)), ("reverted", (changed, original))):
            with self.subTest(definition=label):
                self.lane("lane/" + label, *steps)
                self.assertIn("required Long item proofs-long was removed, reclassified or changed what it runs",
                              self.admit("lane/" + label, status=2))
        self.assert_no_gate_ran()
        self.assertEqual(self.git("rev-parse", "dev"), self.base)


class CrossLaneDiscoveryTests(devfixture.DevRepo, unittest.TestCase):
    """Case 24: B removes the last ignored identity of an item that only A's paths trigger."""

    ITEMS = (FAST, FULL, dict(LONG, filters=["--ignored", "m::slow"]))

    def unignored(self):
        return {"core/tests.json": json.dumps({"m::quick": False, "m::slow": False})}

    def test_24_a_later_lane_cannot_remove_the_last_ignored_test_of_a_deferred_item(self):
        self.lane("lane/a", {"scope/a.txt": "a\n"})
        self.assertEqual(json.loads(self.admit("lane/a").read_bytes())["long_obligations"], ["proofs-long"])
        self.lane("lane/b", self.unignored())
        self.assertIn("proofs-long: Full discovered no selected ignored tests", self.admit("lane/b", status=2))

    def test_24_the_obligation_survives_a_reverted_trigger_and_is_not_recorded_again(self):
        self.lane("lane/a", {"scope/a.txt": "a\n"}, {"scope/a.txt": None})
        one = self.admit("lane/a")
        base = self.git("rev-parse", "dev")
        self.assertEqual(mergeflow.changed_paths(self.base, base), [])
        self.lane("lane/b", self.unignored())
        self.assertIn("proofs-long: Full discovered no selected ignored tests", self.admit("lane/b", status=2))
        self.lane("lane/benign", {"docs/b.md": "b\n"})
        two = self.admit("lane/benign")
        self.assertEqual([json.loads(path.read_bytes())["long_obligations"] for path in (one, two)], [["proofs-long"], []])
        self.promote([one, two])


class OverlappingDiscoveryTests(devfixture.DevRepo, unittest.TestCase):
    """Case 25: two ignored-only items that select the same Full identity."""

    ONE = dict(LONG, filters=["--ignored", "m::slow"])
    TWO = dict(LONG, id="proofs-more", filters=["--ignored", "slow_b"], paths=["more/"])
    ITEMS = (FAST, FULL, ONE, TWO)
    TESTS = {"m::quick": False, "m::slow_a": True, "m::slow_b": True}
    REFUSAL = "Full ignored discovery overlaps across Long items: proofs-long, proofs-more"

    def test_25_overlap_in_one_admission_names_both_items_after_full(self):
        self.lane("lane/a", {"scope/a.txt": "a\n", "more/b.txt": "b\n"})
        self.assertIn(self.REFUSAL, self.admit("lane/a", status=2))
        self.assertEqual([call.args[1] for call in self.gates.call_args_list], ["fast", "full"])
        self.assertEqual(self.git("rev-parse", "dev"), self.base)

    def test_25_overlap_across_lanes_names_both_items(self):
        self.lane("lane/a", {"scope/a.txt": "a\n"})
        self.admit("lane/a")
        self.lane("lane/b", {"more/b.txt": "b\n"})
        self.assertIn(self.REFUSAL, self.admit("lane/b", status=2))


class DisjointDiscoveryTests(OverlappingDiscoveryTests):
    ONE = dict(OverlappingDiscoveryTests.ONE, filters=["--ignored", "slow_a"])
    ITEMS = (FAST, FULL, ONE, OverlappingDiscoveryTests.TWO)
    test_25_overlap_in_one_admission_names_both_items_after_full = None
    test_25_overlap_across_lanes_names_both_items = None

    def test_25_disjoint_selectors_are_admitted_and_promoted(self):
        self.lane("lane/a", {"scope/a.txt": "a\n"})
        one = self.admit("lane/a")
        self.lane("lane/b", {"more/b.txt": "b\n"})
        two = self.admit("lane/b")
        self.promote([one, two])
        self.assertEqual(self.gates.call_args.args[1:3], ("long", ["proofs-long", "proofs-more"]))


class AggregateHistoryTests(devfixture.DevRepo, unittest.TestCase):
    """Case 26: rules that only the whole main-to-tip range breaks."""

    FORBID = '[forbid]\ndirs = ["build"]\n'
    ALLOWED = FORBID + '\n[[allowed]]\npath = "build/generated.txt"\nreason = "reviewed"\n'
    BASELINE = json.dumps({"entries": {"file:relay/old.rs": 900}})
    LIFE = ('[size_baseline]\ninitialized_sha384 = "%s"\n\n[milestone]\nname = "%%s"\nopened = "UNSET"\n'
            'clean = "UNSET"\nclose_baseline_scope = %%s\n' % common.sha384_bytes(BASELINE.encode()))
    BASE_FILES = {"gates/path-policy.toml": FORBID, "gates/path-debt.txt": "# none\n", "gates/size-baseline.json": BASELINE,
                  "gates/lifecycle.toml": LIFE % ("M1", '["core/"]')}

    def test_26_a_generated_file_and_its_removed_allowance_are_refused_until_the_first_lane_is_on_main(self):
        self.lane("lane/a", {"gates/path-policy.toml": self.ALLOWED, "build/generated.txt": "generated\n"})
        one = self.admit("lane/a")
        self.lane("lane/b", {"gates/path-policy.toml": self.FORBID, "build/generated.txt": None})
        self.scan.reset_mock()
        self.gates.reset_mock()
        self.assertIn("unsafe paths in frozen history", self.admit("lane/b", status=2))
        self.assert_no_gate_ran()
        self.promote([one])
        self.admit("lane/b")

    def test_26_a_close_that_only_an_unpromoted_wider_scope_permits_is_refused_until_it_is_on_main(self):
        self.lane("lane/a", {"gates/lifecycle.toml": self.LIFE % ("M1", '["core/", "relay/"]')})
        one = self.admit("lane/a")
        self.lane("lane/b", {"gates/lifecycle.toml": self.LIFE % ("M2", '["core/"]')})
        self.scan.reset_mock()
        self.gates.reset_mock()
        self.assertIn("milestone M1 cannot close with 1 baseline entr(ies) outside its allowed scope",
                      self.admit("lane/b", status=2))
        self.assert_no_gate_ran()
        self.promote([one])
        self.admit("lane/b")


if __name__ == "__main__":
    unittest.main()
