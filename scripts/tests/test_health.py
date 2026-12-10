"""R-7 / F-2: scripts/health reports clean only for the current, clean source, fully covered
by current-configuration logs whose every expected run actually ran and passed (typed
outcome fields, derived command and cwd, raw logs in the bundle that reproduce the
results), with no current hard size, unmeasured or record finding."""

import copy
import importlib.machinery
import importlib.util
import json
import os
import unittest

import helpers
from lib import checkrun, common, evbundle, longev, testcheck, testsrun

NOW = {"head": "h" * 40, "head_tree": "t" * 40, "index_sha384": "i" * 96, "dirty": False, "dirty_paths": 0,
       "dirty_sha384": "d" * 96}
DIGESTS = {"gates/tiers.toml": "1" * 96, "gates/known-failures.toml": "2" * 96, "gates/lifecycle.toml": "3" * 96}
# A complete registry for this checkout (GATE-COVERAGE r5: health checks the required items, machinery and in Full
# network-build-boundaries, with their configured starts).
ITEMS = [{"id": "machinery", "tier": "fast", "kind": "python-unittest", "start": "scripts/tests", "timeout": 300},
         {"id": "core", "tier": "full", "kind": "cargo", "workspace": "core", "timeout": 900},
         {"id": "network-build-boundaries", "tier": "full", "kind": "python-unittest", "start": "scripts/network_checks",
          "timeout": 1200}]
BUDGET = {"fast_seconds": 120, "full_seconds": 900}
HARD_FN = {"key": "fn:src/new.ts::f", "kind": "function", "path": "src/new.ts", "value": 200, "level": "hard",
           "limit": 150, "test": False}


def health():
    loader = importlib.machinery.SourceFileLoader("health_script", os.path.join(helpers.SCRIPTS, "health"))
    spec = importlib.util.spec_from_loader("health_script", loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


# A complete machinery run includes the gate's required checks (GATE-COVERAGE r4: stored records are judged by them).
REQUIRED_MACHINERY = testcheck.REQUIRED["machinery"][1]


def unittest_raw(names, statuses=None, footer="OK"):
    """Verbose unittest output for machinery identities ("machinery::module.Class.method")."""
    lines = []
    for name in names:
        owner, method = name.split("::", 1)[1].rsplit(".", 1)
        lines.append("%s (%s) ... %s" % (method, owner, (statuses or {}).get(name, "ok")))
    return "\n".join(lines) + "\n\n" + "-" * 70 + "\nRan %d tests in 0.010s\n\n%s\n" % (len(names), footer)


MACHINERY_NAMES = list(REQUIRED_MACHINERY) + ["machinery::test_x.T.test_a", "machinery::test_x.T.test_b"]
NETWORK_NAMES = list(testcheck.REQUIRED["network-build-boundaries"][1]) + [
    "network-build-boundaries::test_network.NetworkBuilds.test_release_exclusion"]
RAW = {
    "machinery": unittest_raw(MACHINERY_NAMES),
    "network-build-boundaries": unittest_raw(NETWORK_NAMES),
    "core": "     Running unittests src/lib.rs (target/debug/deps/core-0123456789abcdef)\n\nrunning 2 tests\n"
            "test a::t1 ... ok\ntest a::t2 ... ok\n\ntest result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; "
            "0 filtered out\n\n",
}


def run(item):
    """A complete passing run of item, as testcheck records it."""
    results, counts, problems = testsrun.parse(item, RAW[item["id"]])
    assert not problems and results, problems
    return {"id": item["id"], "config": testsrun.item_config(item),
            "command": testsrun.command(item, True, python="/usr/bin/python3")[0],
            "cwd": testsrun.command(item, True)[1], "exit_code": 0, "seconds": 1.5, "timed_out": False,
            "counts": counts, "results": results, "harness_problems": [], "quarantined": [],
            "raw_log": {"file": "raw/tests-%s.log" % item["id"],
                        "sha384": common.sha384_bytes(RAW[item["id"]].encode())}}


def record(tier, items=ITEMS):
    checks = []
    for step, _ in checkrun.plan(tier, False, None):
        details = {}
        if step == "tests":
            details = {"items": [run(i) for i in testsrun.items_for(tier, items)]}
            results = {name: status for item in details["items"] for name, status in item["results"].items()}
            details.update(testcheck.outcome_summary([], results)[1], problems=[])
        checks.append({"step": step, "name": "tests:" + tier if step == "tests" else step, "status": "pass",
                       "details": details})
    return {"tier": tier, "result": "pass", "source": dict(NOW), "source_final": dict(NOW),
            "source_validation": {"unchanged": True}, "config_sha384": dict(DIGESTS), "report_dir": tier + ".d",
            "environment": {"cargo_network": "offline"}, "wall_seconds": 10.0, "checks": checks}


def bundle_files():
    return {"raw/tests-%s.log" % k: v.encode() for k, v in RAW.items()}


def bundle(rec, files=None):
    if files is None:
        files = bundle_files()
    return evbundle.Bundle("check.json", json.dumps(rec).encode(), rec["report_dir"], files)


def tests_runs(rec):
    return [c for c in rec["checks"] if c["step"] == "tests"][0]["details"]["items"]


class CleanStatusTests(unittest.TestCase):
    def setUp(self):
        self.health = health()
        self.logs = {"fast": bundle(record("fast")), "full": bundle(record("full"))}

    def clean(self, measured=(), now=None, digests=None, items=None, logs=None):
        return self.health.clean_status(list(measured), [], {}, self.logs if logs is None else logs,
                                        now or dict(NOW), digests or dict(DIGESTS), items or ITEMS, BUDGET)

    def test_current_complete_green_logs_are_clean(self):
        out = self.clean()
        self.assertEqual(out["tier_logs"], {"fast": True, "full": True})
        self.assertIs(out["clean"], True)

    def test_path_skips_require_exact_conditional_list_and_reason(self):
        items = [dict(ITEMS[0], paths=["scripts/"]), ITEMS[1]]
        def check(skipped, reason, tier="fast", missing=True):
            rec = record(tier)
            details = next(c["details"] for c in rec["checks"] if c["step"] == "tests")
            if missing:
                details["items"] = [r for r in details["items"] if r["id"] != "machinery"]
                results = {name: status for item in details["items"] for name, status in item["results"].items()}
                details.update(testcheck.outcome_summary([], results)[1])
            else:
                details["items"][0]["config"] = testsrun.item_config(items[0])
            details.update(path_skipped=skipped, path_skip_reason=reason)
            return self.health.tier_problems(bundle(rec), tier, NOW, DIGESTS, items)
        reason = {"reason": "no matching changed paths", "changed_paths": ["core/a.rs"]}
        self.assertEqual(check(["machinery"], reason), [])
        for skipped, why in (([], None), (["other"], reason), (["machinery", "other"], reason),
                             (["machinery", "machinery"], reason), (["machinery"], None),
                             (["machinery"], dict(reason, reason="arbitrary")),
                             (["machinery"], dict(reason, changed_paths=["scripts/check"])),
                             (["machinery"], dict(reason, changed_paths=None))):
            with self.subTest(skipped=skipped, reason=why):
                self.assertTrue(check(skipped, why))
        self.assertTrue(check(["machinery"], reason, missing=False))
        self.assertTrue(check(["machinery"], reason, tier="full"))
        self.assertTrue(self.health.tier_problems(
            bundle(dict(record("fast"), checks=[dict(c, details=dict(c["details"], items=[]))
                   if c["step"] == "tests" else c for c in record("fast")["checks"]])),
            "fast", NOW, DIGESTS, ITEMS))

    def test_new_hard_function_finding_is_not_clean(self):
        """The reviewer's reproduction: green same-HEAD logs, empty debt, a new hard violation."""
        out = self.clean([HARD_FN])
        self.assertIs(out["clean"], False)
        self.assertEqual(out["current_hard_findings"]["count"], 1)
        unmeasured = dict(HARD_FN, key="unmeasured:src/x.kt", kind="unmeasured")
        self.assertIs(self.clean([unmeasured])["clean"], False)

    def test_dirty_worktree_with_same_head_is_not_clean(self):
        self.assertIs(self.clean(now=dict(NOW, dirty=True, dirty_paths=1, dirty_sha384="x" * 96))["clean"], False)
        self.assertIs(self.clean(now=dict(NOW, index_sha384="j" * 96))["clean"], False)

    def test_changed_configuration_or_missing_tier_item_is_not_clean(self):
        self.assertIs(self.clean(digests=dict(DIGESTS, **{"gates/tiers.toml": "9" * 96}))["clean"], False)
        items = ITEMS + [{"id": "extra", "tier": "full", "kind": "cargo", "workspace": "x", "timeout": 9}]
        self.assertIs(self.clean(items=items)["clean"], False)
        rec = record("full")
        rec["checks"] = [c for c in rec["checks"] if c["step"] != "osv"]
        self.assertIs(self.clean(logs=dict(self.logs, full=bundle(rec)))["clean"], False)
        rec = record("fast")
        rec["checks"][0]["status"] = "fail"
        self.assertIs(self.clean(logs=dict(self.logs, fast=bundle(rec)))["clean"], False)

    def mutated(self, change, tiers=("fast", "full"), files=None):
        logs = dict(self.logs)
        for tier in tiers:
            rec = record(tier)
            for r in tests_runs(rec):
                change(r)
            logs[tier] = bundle(rec, files)
        return self.clean(logs=logs)

    def test_sol_failed_and_aborted_runs_are_not_clean(self):
        """F-2, the reviewer's reproduction: identity, configuration and plan intact, every
        expected run explicitly failed and aborted."""
        def abort(r):
            r.update(command=["true"], cwd="elsewhere", exit_code=137, timed_out=True,
                     counts={"passed": 0, "failed": 1, "ignored": 0}, results={"x::t": "failed"},
                     harness_problems=["suite x ended without a result summary (crash or abort)"])
        out = self.mutated(abort)
        self.assertIs(out["clean"], False)
        self.assertTrue(all(p is not True for p in out["tier_logs"].values()), out["tier_logs"])

    def test_each_nonpassing_outcome_is_not_clean(self):
        failed = dict(run(ITEMS[0])["results"], **{"machinery::test_x.T.test_a": "failed"})
        for change in ({"exit_code": 137}, {"exit_code": 1}, {"timed_out": True}, {"harness_problems": ["abort"]},
                       {"quarantined": ["machinery::test_x.T.test_a"]}, {"results": {}},
                       {"counts": {"passed": 1, "failed": 1, "ignored": 0}, "results": failed},
                       {"command": ["true"]}, {"cwd": "elsewhere"}):
            with self.subTest(change=change):
                out = self.mutated(lambda r: r.update(change), tiers=("fast",))
                self.assertIs(out["clean"], False)
                self.assertNotEqual(out["tier_logs"]["fast"], True)

    def test_missing_outcome_fields_are_not_clean(self):
        """The id/config-only run of the previous positive fixture is refused."""
        out = self.mutated(lambda r: [r.pop(k) for k in list(r) if k not in ("id", "config")])
        self.assertIs(out["clean"], False)
        for field in ("command", "cwd", "exit_code", "timed_out", "counts", "results", "harness_problems",
                      "quarantined", "raw_log"):
            with self.subTest(field=field):
                self.assertIs(self.mutated(lambda r: r.pop(field), tiers=("full",))["clean"], False)
        rec = record("fast")
        rec.pop("environment")
        self.assertIs(self.clean(logs=dict(self.logs, fast=bundle(rec)))["clean"], False)

    def test_missing_or_contradicting_raw_log_is_not_clean(self):
        self.assertIs(self.mutated(lambda r: None, files={})["clean"], False)
        files = {"raw/tests-%s.log" % k: v.encode() + b"x" for k, v in RAW.items()}
        self.assertIs(self.mutated(lambda r: None, files=files)["clean"], False)
        failing = RAW["core"].replace("a::t2 ... ok", "a::t2 ... FAILED").replace("2 passed; 0 failed",
                                                                                 "1 passed; 1 failed")
        files = dict(bundle_files(), **{"raw/tests-core.log": failing.encode()})

        def rebind(r):
            if r["id"] == "core":
                r["raw_log"]["sha384"] = common.sha384_bytes(failing.encode())
        self.assertIs(self.mutated(rebind, tiers=("full",), files=files)["clean"], False)

    def test_a_recorded_pass_with_a_required_check_skipped_or_absent_is_not_clean(self):
        """GATE-COVERAGE r4 (round 3 GC-01): raw-backed Fast and Full records whose machinery run passes, with a
        passing sibling test, while one required check is skipped or absent. The live verdict refuses such a run;
        the stored-record validator (longev.run_problems, used by health and merge) must too. Red on 85bd557d."""
        target = REQUIRED_MACHINERY[-1]
        variants = {
            "skipped": (unittest_raw(MACHINERY_NAMES, {target: "skipped 'quarantined'"}, "OK (skipped=1)"),
                        "was skipped"),
            "absent": (unittest_raw([n for n in MACHINERY_NAMES if n != target]), "did not run"),
        }
        for label, (raw, word) in variants.items():
            with self.subTest(variant=label):
                files = dict(bundle_files(), **{"raw/tests-machinery.log": raw.encode()})
                results, counts, problems = testsrun.parse(ITEMS[0], raw)
                self.assertEqual(problems, [])
                self.assertTrue(counts["passed"] and not counts["failed"])

                def rebind(r):
                    if r["id"] == "machinery":
                        r.update(results=results, counts=counts, raw_log={"file": "raw/tests-machinery.log",
                                                                          "sha384": common.sha384_bytes(raw.encode())})
                out = self.mutated(rebind, files=files)
                self.assertIs(out["clean"], False)
                self.assertNotEqual(out["tier_logs"]["fast"], True)
                self.assertNotEqual(out["tier_logs"]["full"], True)
                stored = dict(run(ITEMS[0]), results=results, counts=counts,
                              raw_log={"file": "raw/tests-machinery.log", "sha384": common.sha384_bytes(raw.encode())})
                found = longev.run_problems(ITEMS[0], [stored], True, bundle(record("fast"), files))
                self.assertEqual(found, ["machinery: required check %s %s" % (target, word)])

    def test_a_registry_and_records_without_the_machinery_item_are_not_clean(self):
        """GATE-COVERAGE r5 (round 4 F6-gpt-01, the reviewer's health case): the machinery item omitted from both the
        registry and the raw-backed Fast and Full records. Every remaining run is complete and passing, but the
        registry lacks a required item, so neither tier is green. Red on 79362acd."""
        without = [i for i in ITEMS if i["id"] != "machinery"]
        logs = {tier: bundle(record(tier, without)) for tier in ("fast", "full")}
        out = self.clean(items=without, logs=logs)
        self.assertIs(out["clean"], False)
        self.assertNotEqual(out["tier_logs"]["fast"], True)
        self.assertNotEqual(out["tier_logs"]["full"], True)
        self.assertIs(self.clean()["clean"], True)  # the complete registry and its records stay clean

    def test_contradicting_totals_a_stale_failed_item_or_an_unstarted_tail_is_not_clean(self):
        """r9 case 11: every run in the bundle is valid and passing, and only the tier's own summary is wrong."""
        self.assertIs(self.clean()["clean"], True)
        for tier in ("fast", "full"):
            totals = next(c["details"]["totals"] for c in record(tier)["checks"] if c["step"] == "tests")
            changes = [("totals", dict(totals, **{key: value + 1})) for key, value in totals.items()]
            changes += [("failed_item", "machinery"), ("unstarted", ["machinery"])]
            for key, value in changes:
                with self.subTest(tier=tier, field=key, value=value):
                    rec = record(tier)
                    next(c["details"] for c in rec["checks"] if c["step"] == "tests")[key] = value
                    out = self.clean(logs=dict(self.logs, **{tier: bundle(rec)}))
                    self.assertEqual(out["tier_logs"][tier], ["the tests summary contradicts the verified runs"])
                    self.assertIs(out["clean"], False)

    def test_long_obligation_needs_a_valid_current_long_bundle(self):
        items = ITEMS + [{"id": "proofs", "tier": "long", "kind": "cargo", "workspace": "core", "timeout": 9}]
        out = self.clean(items=items)
        self.assertIs(out["clean"], False)
        self.assertNotEqual(out["long_obligations"]["proofs"], True)
        fake = copy.deepcopy(record("full"))
        fake.update(tier="long", result="pass")
        self.assertIs(self.clean(items=items, logs=dict(self.logs, long=bundle(fake)))["clean"], False)


if __name__ == "__main__":
    unittest.main()
