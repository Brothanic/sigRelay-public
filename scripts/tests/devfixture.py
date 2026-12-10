"""A scratch repository with real commits, refs, receipts and complete gate evidence for the dev evidence tests.

Only the gate processes (scripts/check, Gitleaks) are replaced. A run's raw log is derived from the committed
registry and from `<workspace>/tests.json` ({test name: is it ignored}) of the exact tip it runs on, so catalogs,
ancestry, trees, digests and discovery rosters all come from Git. No Cargo, rustc or Gitleaks is needed.
"""

import contextlib
import io
import json
import os
from pathlib import Path
import runpy
from unittest import mock

import helpers
from lib import common, devgrant, devmerge, evbundle, evstore, gatepolicy, longev, mergeflow, sources, testcheck, testsrun

RUST_PIN = "1.91.1"
STARTED = "2026-06-01T12:00:00Z"
FAST = {"id": "scratch", "tier": "fast", "kind": "python-unittest", "start": "checks", "timeout": 30}
FULL = {"id": "proofs-full", "tier": "full", "kind": "cargo", "workspace": "core", "args": ["-p", "proofs"], "timeout": 60}
LONG = {"id": "proofs-long", "tier": "long", "kind": "cargo", "workspace": "core", "args": ["-p", "proofs"],
        "filters": ["--ignored"], "paths": ["scope/"], "trigger_workspace": False, "timeout": 60}
CHECK = "import unittest\n\nclass T(unittest.TestCase):\n    def test_ok(self):\n        pass\n"


def registry(*items):
    return "\n".join("[[test]]\n" + "".join("%s = %s\n" % (k, json.dumps(v)) for k, v in item.items()) for item in items)


def policy(**changes):
    """A versioned policy with the repository's own plans and no required item unless the caller names one."""
    own = json.loads(helpers.read(os.path.join(helpers.REPO, gatepolicy.PATH)))
    return json.dumps(dict(own, required={}, **changes)) if "required" not in changes else json.dumps(dict(own, **changes))


def digest(text):
    return common.sha384_bytes(text.encode())


def unittest_raw(passed=1):
    rows = "".join("test_%d (test_scratch.T.test_%d) ... ok\n" % (i, i) for i in range(passed))
    return rows + "\n" + "-" * 70 + "\nRan %d test%s in 0.001s\n\nOK\n" % (passed, "" if passed == 1 else "s")


def cargo_raw(outcomes, suite="proofs"):
    """A libtest transcript of {name: "ok" or "ignored"}."""
    ok = sum(status == "ok" for status in outcomes.values())
    return ("     Running unittests src/lib.rs (target/debug/deps/%s-0123456789abcdef)\n\nrunning %d test%s\n" % (
        suite, len(outcomes), "" if len(outcomes) == 1 else "s") +
        "".join("test %s ... %s\n" % row for row in outcomes.items()) +
        "\ntest result: ok. %d passed; 0 failed; %d ignored; 0 measured; 0 filtered out\n\n" % (ok, len(outcomes) - ok))


def selected_outcomes(item, tests):
    """What `cargo test` would report for the item's libtest selection of {name: ignored}."""
    includes, skips, options = testsrun.libtest_selection(item)
    names = [n for n in tests if (not includes or any(w in n for w in includes)) and not any(w in n for w in skips)]
    if "--ignored" in options:
        return {n: "ok" for n in names if tests[n]}
    return {n: "ignored" if tests[n] and "--include-ignored" not in options else "ok" for n in names}


def passing_run(item, raw):
    results, counts, problems = testsrun.parse(item, raw)
    if problems:
        raise AssertionError(problems)
    command, cwd = testsrun.command(item, True, python="/usr/bin/python3")
    data = (testsrun.launch_header(item, command, cwd) + "\n" + raw).encode()
    rel = "raw/" + testsrun.item_log_name(item)
    return {"id": item["id"], "config": testsrun.item_config(item), "command": command, "cwd": cwd, "exit_code": 0,
            "seconds": 0.1, "timed_out": False, "results": results, "counts": counts, "harness_problems": [],
            "quarantined": [], "raw_log": {"file": rel, "sha384": common.sha384_bytes(data)}}, data


def passing_checks(tier, plan, frozen, tests, files):
    """Every other gate step of a tree without dependency workspaces, locks, debt or staged changes."""
    outcomes = {
        "publication-scrub": ("no findings", {"findings": []}),
        "sizes": ("within limits", {"failures": [], "notes": [], "soft_findings": [], "baseline_entries": 0,
                                    "hard_findings": 0, "unmeasured_functions": {"count": 0}}),
        "pure-dependencies": ("no core workspace in scope", {}),
        "toolchain": ("matches pin", {"pinned": RUST_PIN, "rustc": RUST_PIN, "exit_code": 0}),
        "flutter-toolchain": ("no Dart/Flutter projects in scope", {}),
        "flutter-app-isolation": ("reviewed release-disabled structure and Android pins match",
                                  {"problems": [], "in_scope": False}),
        "go-toolchain": ("no Go modules in scope", {}),
        "android-abi-owner": ("no native/core project in scope", {}),
        "fmt": ("no Rust files in scope", {"files": [], "concurrency": 1, "memory_ceiling_kib": 524288,
                                           "timeout_seconds": 30}),
        "drift": ("no active lockfiles", {"operations": [], "problems": []}),
        "clippy": ("no Rust workspaces in scope", {}),
        "cargo-deny": ("no Rust workspaces in scope", {"exceptions": 0}),
        "osv": ("no active lockfiles (deps:coverage refuses unclassified ones)", {}),
        "tests": ("tests passed", tests),
    }
    for step in ("known-failures", "deps-coverage", "deps-preflight", "ci-pins"):
        outcomes[step] = ("no problems", {"problems": []})
    debt = len(mergeflow.pathpolicy.load_debt((frozen.read("gates/path-debt.txt") or b"").decode()))
    for step in ("path-policy", "path-policy:staged"):
        outcomes[step] = ("no forbidden paths", {"problems": [], "problem_count": 0, "debt_entries": debt})
    for mode, count in (("tree", len(frozen.paths())), ("staged", 0)) if tier != "long" else ():
        report, log = "gitleaks-%s.json" % mode, "raw/gitleaks-%s.log" % mode
        files.update({report: b"[]\n", log: b"no leaks found\n"})
        outcomes["secrets:" + mode] = ("no findings", {
            "files_scanned": count, "finding_count": 0, "findings": [], "pinned_fixtures_cleared": 0, "exit_code": 0,
            "report": report, "report_sha384": common.sha384_bytes(files[report]),
            "raw_log": {"file": log, "sha384": common.sha384_bytes(files[log])}})
    return [dict(step=step, name=name, status="pass", seconds=0.1, summary=outcomes[step][0], details=outcomes[step][1])
            for step, name in plan]


class DevRepo(object):
    """Mixin: one scratch repository with main, dev and the manager's tracking checkout."""

    ITEMS = (FAST, FULL, LONG)
    TESTS = {"m::quick": False, "m::slow": True}
    BASE_FILES = {}

    def setUp(self):
        self.root = Path(helpers.scratch_repo(self)).resolve()
        pin = self.make_store()
        self.git("config", "core.hooksPath", str(self.root / "no-hooks"))
        self.git("config", "user.name", "Reviewer fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        self.write({".gitignore": "target/\n", "gates/evidence-store.txt": pin + "\n",
                    "gates/review-paths.txt": "scope/\n", gatepolicy.PATH: policy(),
                    "rust-toolchain.toml": '[toolchain]\nchannel = "%s"\n' % RUST_PIN, "checks/test_scratch.py": CHECK,
                    "gates/tiers.toml": registry(*self.ITEMS), "core/tests.json": json.dumps(self.TESTS),
                    **self.BASE_FILES})
        self.base = self.commit("main base")
        self.git("branch", "dev")
        self.git("switch", "-q", "-c", "manager/tracking-dev")
        self.raws = {}  # {item id: transcript} to report instead of the derived one
        self.tamper = None  # callable(tier, record, files) that edits one run's evidence before it is serialized
        patches = [mock.patch.object(common, "ROOT", str(self.root)),
                   mock.patch.dict(os.environ, SIGRELAY_EVIDENCE_STORE=str(self.store)),
                   mock.patch.object(devgrant, "read", return_value=mock.sentinel.workspace_grant),
                   mock.patch.object(devgrant, "require"),
                   mock.patch.object(evstore, "scan_staging", return_value={"result": "pass"})]
        for patch in patches:
            patch.start()
            self.addCleanup(patch.stop)
        # A refused scratch promotion must not write its receipt into a real run. patch.dict above restores the value.
        os.environ.pop("SIGRELAY_PROMOTION_FAILURE_RECEIPT", None)
        self.scan = self.patched(mergeflow, "scan_merge_history", side_effect=lambda *_: evbundle.Bundle(
            "merge-outgoing.json", b"{}", "merge-outgoing.d", {"raw/fixture.log": b"synthetic\n"}))
        self.gates = self.patched(mergeflow, "run_tier", side_effect=self.run_tier)
        self.run_merge = runpy.run_path(os.path.join(helpers.SCRIPTS, "merge"))["main"]

    def make_store(self):
        """Create the evidence store and return the pin that names it."""
        self.store = Path(helpers.tmpdir(self)).resolve()
        return str(self.store)

    def patched(self, owner, name, **fields):
        patch = mock.patch.object(owner, name, **fields)
        self.addCleanup(patch.stop)
        return patch.start()

    def git(self, *args):
        return helpers.git(str(self.root), *args)

    def write(self, files):
        for rel, text in files.items():
            if text is None:
                self.git("rm", "-q", rel)
            else:
                helpers.write(str(self.root), rel, text)

    def commit(self, title):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", title)
        return self.git("rev-parse", "HEAD")

    def lane(self, name, files, *more, start="dev"):
        """A lane branch with one commit per file map (None removes a file); the tracking checkout is restored."""
        self.git("switch", "-q", "-c", name, start)
        for step, changes in enumerate((files,) + more):
            self.write(changes)
            tip = self.commit("%s %d" % (name, step))
        self.git("switch", "-q", "manager/tracking-dev")
        return tip

    # Gate evidence

    def run_tier(self, worktree, tier, only=(), base=None):
        return 0, self.evidence(helpers.git(worktree, "rev-parse", "HEAD"), tier, only=only, base=base)

    def evidence(self, tip, tier, *, only=(), base=None, tests=None):
        """The complete passing bundle scripts/check would leave for tip, reparsed from its own bytes.

        tests: {name: ignored} that the Cargo runs report instead of the tip's own tests.json."""
        frozen = sources.Source(tip)
        gate = gatepolicy.read(frozen)
        source = {"head": tip, "head_tree": devmerge.tree(tip), "dirty": False}
        runs, files, results = [], {}, {}
        for item in testsrun.items_for(tier, longev.candidate_items(tip)):
            if only and item["id"] not in only:
                continue
            raw = self.raws.get(item["id"])
            if raw is None:
                raw = unittest_raw() if item["kind"] == "python-unittest" else cargo_raw(selected_outcomes(
                    item, tests or json.loads(frozen.read(item["workspace"] + "/tests.json"))))
            run, files["raw/" + testsrun.item_log_name(item)] = passing_run(item, raw)
            runs.append(run)
            results.update(run["results"])
        tests = dict(testcheck.outcome_summary([], results)[1], items=runs, problems=[], path_skipped=[],
                     path_skip_reason=None, unstarted=[], failed_item=None)
        checks = passing_checks(tier, gate.steps[tier], frozen, tests, files)
        record = {"tier": tier, "result": "pass", "source": source, "source_final": source, "checks": checks,
                  "argv": ["--" + tier] + [word for name in only for word in ("--only", name)], "check_base": base,
                  "source_validation": {"unchanged": True, "phases": len(checks), "changed_during": []},
                  "capacity_scale": 1.0, "capacity_scale_decimal": "1", "wall_seconds": 1.0, "started": STARTED,
                  "environment": {"cargo_network": "offline"}, "report_dir": "merge-%s.d" % tier,
                  "config_sha384": longev.candidate_digests(tip), "evidence_policy": gate.receipt}
        if self.tamper:
            self.tamper(tier, record, files)
        return evbundle.Bundle("merge-%s.json" % tier, json.dumps(record).encode(), "merge-%s.d" % tier, files)

    # Merge command

    def approval(self, candidate, base, receipts=(), author="gpt", reviewer="claude"):
        path = self.store / ("note-%s-%s-%s.md" % (candidate[:12], base[:12], reviewer))
        path.write_text("candidate: %s\nbase: %s\nreviewer: Reviewer\nreviewer_family: %s\nauthor_family: %s\n"
                        "verdict: approve\nfindings: closed\n" % (candidate, base, reviewer, author) + (
                            "\nadmission_ids: " + " ".join(p.parent.name for p in receipts) + "\n" if receipts else ""))
        return str(path)

    def invoke(self, argv, status=0):
        with contextlib.redirect_stdout(io.StringIO()) as out, contextlib.redirect_stderr(io.StringIO()) as err:
            code = self.run_merge(argv)
        self.assertEqual(code, status, out.getvalue() + err.getvalue())
        return out.getvalue() + err.getvalue()

    def track(self, ref, start=None):
        """Put the manager's clean tracking checkout on the live ref (or on an earlier pin of main)."""
        self.git("switch", "-q", "-C", "manager/tracking-" + ref, start or ref)

    def admit(self, branch, *, base=None, status=0, author="gpt", reviewer="claude"):
        """Admit the lane through scripts/merge: the receipt path, or the refusal text when status is not 0."""
        base = base or self.git("rev-parse", "dev")
        candidate = self.git("rev-parse", branch)
        self.track("dev")
        out = self.invoke(["--integrate-dev", branch, "--expect-dev", base, "--expect-candidate", candidate, "--review",
                           self.approval(candidate, base, author=author, reviewer=reviewer)], status)
        return out if status else self.receipt(candidate)

    def receipt(self, candidate):
        receipt, = (self.store / "merges").glob("*-" + candidate[:12] + "/merge-record.json")
        return receipt

    def promote(self, receipts, *, candidate=None, status=0):
        base, live = self.git("rev-parse", "main"), self.git("rev-parse", "dev")
        candidate = candidate or live
        self.track("main")
        argv = ["--promote-dev", "--expect-main", base, "--expect-dev", candidate, "--promotion-date", "2026-11-30",
                "--review", self.approval(candidate, base, receipts, reviewer="human")]
        if candidate != live:
            argv += ["--expect-dev-tip", live]
        for receipt in receipts:
            argv += ["--admission", str(receipt)]
        return self.invoke(argv, status)

    def check(self, candidate, *, mode="integrate-dev", base=None, life=None, items=None):
        """Run only the gate step (mergeflow.check_step) for candidate; returns (bundles, Long item ids)."""
        base = base or self.base
        target = devmerge.DEV if mode == "integrate-dev" else devmerge.MAIN
        frozen = {"mode": mode, "target_ref": target, "main": base, "candidate": candidate,
                  "tree": devmerge.tree(candidate), "verify_refs": {devmerge.MAIN: self.git("rev-parse", "main")}}
        worktree = os.path.join(helpers.tmpdir(self), "check")
        try:
            return mergeflow.check_step(frozen, mergeflow.changed_paths(base, candidate), worktree, None, life or {},
                                        items=items)[:2]
        finally:
            if os.path.exists(worktree):
                mergeflow.remove_worktree(worktree)

    def assert_no_gate_ran(self):
        self.scan.assert_not_called()
        self.gates.assert_not_called()
