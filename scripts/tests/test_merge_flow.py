"""G-2, G-10, G-11 in scratch repositories: atomic compare-and-swap, durable complete
evidence, and refusal of source drift during the checks. Never touches the real main."""

import contextlib
import io
import json
import os
from pathlib import Path
import runpy
import unittest
from unittest import mock

import helpers
from lib import common, devgrant, devmerge, evbundle, evstore, gatepolicy, longev, mergeflow, mergetrain, sources, testsrun
from test_merge_hooks import CHECK_TEST, gated_repo, note, run, rustc_matches_pin

MUTATING_TEST = '''import os, unittest

class T(unittest.TestCase):
    def test_mutates_a_tracked_input(self):
        with open(os.path.join(os.path.dirname(__file__), "..", "README.md"), "a") as handle:
            handle.write("changed by a check\\n")
'''
FF = '''import json
from lib import mergeflow
freeze = json.loads(%r)
try:
    mergeflow.fast_forward(freeze, "main")
    print("MOVED")
except mergeflow.Refused as err:
    print("REFUSED", err)
'''


class EvidenceStoreTests(unittest.TestCase):
    def test_relative_default_and_absolute_environment_override(self):
        parent = helpers.tmpdir(self)
        root = os.path.join(parent, "repo")
        default = os.path.join(parent, "sigRelay-evidence")
        config = helpers.write(root, "gates/evidence-store.txt", "../sigRelay-evidence\n")
        alternate = helpers.tmpdir(self)
        with mock.patch.object(mergeflow.common, "ROOT", root):
            with mock.patch.dict(os.environ, SIGRELAY_EVIDENCE_STORE=""):
                with self.assertRaisesRegex(mergeflow.Refused, "does not exist"):
                    mergeflow.evidence_store(config)
                os.mkdir(default)
                self.assertEqual(mergeflow.evidence_store(config), os.path.realpath(default))
            with mock.patch.dict(os.environ, SIGRELAY_EVIDENCE_STORE=alternate):
                self.assertEqual(mergeflow.evidence_store(config), os.path.realpath(alternate))
            with mock.patch.dict(os.environ, SIGRELAY_EVIDENCE_STORE="../relative"):
                with self.assertRaisesRegex(mergeflow.Refused, "absolute path"):
                    mergeflow.evidence_store(config)


class CompareAndSwapTests(unittest.TestCase):
    def setUp(self):
        self.root = gated_repo(self, helpers.tmpdir(self))
        self.base = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "-b", "work/x")
        helpers.write(self.root, "a.txt", "x\n")
        helpers.git(self.root, "add", "a.txt")
        helpers.git(self.root, "commit", "-q", "-m", "x")
        self.cand = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "--detach")

    def ff(self, main=None):
        import json
        freeze = {"candidate": self.cand, "main": main or self.base, "branch_ref": "refs/heads/work/x"}
        return helpers.run_py(self, self.root, FF % json.dumps(freeze))

    def test_failed_worktree_add_does_not_echo_git_stderr(self):
        with mock.patch.object(mergeflow.common, "run", return_value=(7, b"", b"synthetic-local-path", 0)), \
                mock.patch.object(mergeflow, "_cleanup_failed_add", side_effect=os.rmdir):
            with self.assertRaises(mergeflow.Refused) as refused:
                mergeflow._in_temp_worktree("work/x", ["rebase", self.base])
        self.assertIn("exit 7", str(refused.exception))
        self.assertNotIn("synthetic-local-path", str(refused.exception))

    def test_unheld_main_moves_atomically(self):
        code, out = self.ff()
        self.assertIn("MOVED", out)
        self.assertEqual(helpers.git(self.root, "rev-parse", "main"), self.cand)

    def test_concurrent_advance_of_unheld_main_is_refused(self):
        advanced = helpers.git(self.root, "commit-tree", "-m", "advance", "-p", self.base, self.base + "^{tree}")
        helpers.git(self.root, "update-ref", "refs/heads/main", advanced)
        code, out = self.ff()
        self.assertIn("REFUSED compare-and-swap refused", out)
        self.assertEqual(helpers.git(self.root, "rev-parse", "main"), advanced)

    def test_checked_out_main_is_refused_even_when_unchanged(self):
        helpers.git(self.root, "checkout", "-q", "main")
        code, out = self.ff()
        self.assertIn("REFUSED main is checked out", out)
        self.assertEqual(helpers.git(self.root, "rev-parse", "main"), self.base)

    def test_checked_out_main_advanced_after_freeze_is_refused(self):
        helpers.git(self.root, "checkout", "-q", "main")
        helpers.write(self.root, "b.txt", "advance\n")
        helpers.git(self.root, "add", "b.txt")
        helpers.git(self.root, "commit", "-q", "-m", "advance")
        advanced = helpers.git(self.root, "rev-parse", "main")
        code, out = self.ff()
        self.assertIn("REFUSED", out)
        self.assertEqual(helpers.git(self.root, "rev-parse", "main"), advanced)

    def test_moved_candidate_branch_is_refused_inside_the_transaction(self):
        helpers.git(self.root, "update-ref", "refs/heads/work/x", self.base)
        code, out = self.ff()
        self.assertIn("REFUSED compare-and-swap refused", out)
        self.assertEqual(helpers.git(self.root, "rev-parse", "main"), self.base)


class FirstMergePathDebtTests(unittest.TestCase):
    def test_first_cleaned_tree_merge_refuses_listed_path_debt(self):
        root = gated_repo(self, helpers.tmpdir(self))
        base = helpers.git(root, "rev-parse", "HEAD")
        helpers.git(root, "checkout", "-q", "-b", "work/d")
        helpers.write(root, "old/evidence/a.bin", "")
        helpers.write(root, "gates/path-debt.txt", "old/evidence/\n  a.bin\n")
        helpers.git(root, "add", "-A")
        helpers.git(root, "commit", "-q", "-m", "debt")
        cand = helpers.git(root, "rev-parse", "HEAD")
        code, out = helpers.run_py(self, root, "from lib import mergeflow\ntry:\n    mergeflow.lifecycle_step("
                                               "{'main': %r, 'candidate': %r})\n    print('ACCEPTED')\n"
                                               "except mergeflow.Refused as err:\n    print(err)\n" % (base, cand))
        self.assertIn("must be cleaned up before the first cleaned-tree merge", out)


@unittest.skipUnless(helpers.have("gitleaks") and rustc_matches_pin(), "needs gitleaks and the pinned rustc")
class MergeEvidenceTests(unittest.TestCase):
    def setUp(self):
        self.evidence = helpers.tmpdir(self)
        self.root = gated_repo(self, self.evidence)
        self.base = helpers.git(self.root, "rev-parse", "HEAD")

    def candidate(self, files):
        helpers.git(self.root, "checkout", "-q", "-b", "work/c", "main")
        for rel, text in files.items():
            helpers.write(self.root, rel, text)
        helpers.git(self.root, "add", "-A")
        helpers.git(self.root, "commit", "-q", "-m", "c")
        cand = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "--detach", "main")
        return cand

    def merge(self, cand):
        return run(self.root, "scripts/merge", "work/c", "--review", note(self.root, cand, self.base, "gpt"))

    def test_evidence_set_survives_the_temporary_worktree(self):
        cand = self.candidate({"docs/a.md": "a\n"})
        code, out = self.merge(cand)
        self.assertEqual(code, 0, out)
        folder = os.path.join(self.evidence, "merges", os.listdir(os.path.join(self.evidence, "merges"))[0])
        files = []
        for base, _, names in os.walk(folder):
            files += [os.path.relpath(os.path.join(base, n), folder) for n in names]
        self.assertTrue(any(f.startswith("checks/full/") and "/raw/" in f for f in files), files)
        self.assertTrue(any(f.endswith("gitleaks-tree.json") for f in files), files)
        self.assertTrue(any(f.startswith("reviews/") for f in files), files)
        self.assertFalse([n for n in os.listdir(os.path.join(self.evidence, "merges")) if n.startswith(".")])

    def test_merge_fresh_worktree_uses_callers_shared_cache_offline(self):
        # Provision an isolated Cargo directory source. Its config and dependency
        # exist only in the caller's cache, never in the new merge worktree.
        cache = os.path.join(self.root, 'target/gates/cache')
        cargo = os.path.join(cache, 'cargo')
        vendor = os.path.join(cargo, 'vendor')
        helpers.write(vendor, 'gate-fixture/Cargo.toml',
                      '[package]\nname="gate-fixture"\nversion="0.1.0"\nedition="2021"\n')
        helpers.write(vendor, 'gate-fixture/src/lib.rs', 'pub fn value() -> u8 { 7 }\n')
        helpers.write(vendor, 'gate-fixture/.cargo-checksum.json', '{"files":{},"package":null}')
        helpers.write(cargo, 'config.toml', '[source.crates-io]\nreplace-with="cached"\n'
                      '[source.cached]\ndirectory=%r\n' % vendor)
        code = """import os, sys, unittest
from pathlib import Path
sys.path.insert(0, "scripts")
from lib import common
class T(unittest.TestCase):
    def test_shared(self):
        cache = Path(os.environ['SIGRELAY_GATE_CACHE'])
        self.assertEqual(os.environ['CARGO_HOME'], str(cache / 'cargo'))
        self.assertEqual(os.environ['SIGRELAY_CHECK_ONLINE'], '0')
        for name in ('RUSTFLAGS', 'RUSTDOCFLAGS', 'RUSTC_WRAPPER', 'CARGO_PROFILE_DEV_OPT_LEVEL'):
            self.assertFalse(name in os.environ, "unexpected inherited build variable: " + name)
        self.assertNotIn(str(Path.cwd()), str(cache))
        root = Path('target/cargo-probe')
        (root / 'src').mkdir(parents=True)
        (root / 'Cargo.toml').write_text('[package]\\nname="probe"\\nversion="0.1.0"\\nedition="2021"\\n'
                                       '[dependencies]\\ngate-fixture="=0.1.0"\\n')
        (root / 'src/lib.rs').write_text('#[test] fn cached() { assert_eq!(gate_fixture::value(), 7); }')
        # Build output and locks belong to this fresh worktree, even if the outer
        # gate uses a shared CARGO_TARGET_DIR. Bound parallel compiler/test work.
        status, out, err, _ = common.run(
            ['cargo', 'test', '--offline', '--jobs', '1', '--manifest-path', str(root / 'Cargo.toml'),
             '--', '--test-threads=1'],
            env={'CARGO_TARGET_DIR': str(Path.cwd() / root / 'target'), 'CARGO_INCREMENTAL': '0'},
            timeout=120)
        # This fixture has only public synthetic data. Keep the compiler's cause
        # in the raw unittest log instead of reducing every failure to a status.
        self.assertEqual(status, 0, (out + err).decode(errors='replace'))
"""
        from test_merge_hooks import TIERS
        cand = self.candidate({'checks/test_shared.py': code,
                               'gates/tiers.toml': TIERS.replace('timeout = 120', 'timeout = 150')})
        with mock.patch.dict(os.environ):
            for name in ("SIGRELAY_GATE_CACHE", "CARGO_TARGET_DIR", "RUSTC_WRAPPER",
                         "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_TARGET", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTDOCFLAGS"):
                os.environ.pop(name, None)
            os.environ.update(RUSTFLAGS="--cfg synthetic_probe", RUSTDOCFLAGS="--cfg synthetic_probe",
                              RUSTC_WRAPPER="nonexistent-synthetic-wrapper", CARGO_PROFILE_DEV_OPT_LEVEL="1")
            status, out = self.merge(cand)
        if status:
            # This nested fixture is deleted by unittest cleanup. Carry its public
            # Cargo diagnostic into the outer machinery log that merge retains.
            from pathlib import Path
            for log in (Path(self.root) / 'target/gates/refused').glob('*/merge-full.d/raw/tests-scratch.log'):
                out += '\n' + log.read_text()
        self.assertEqual(status, 0, out)
        self.assertEqual(helpers.git(self.root, 'rev-parse', 'main'), cand)
        self.assertEqual(len(helpers.git(self.root, 'worktree', 'list').splitlines()), 1)

    def test_cleanup_failure_after_fast_forward_keeps_success_in_outcome(self):
        import json
        cand = self.candidate({"docs/a.md": "a\n"})
        review = note(self.root, cand, self.base, "gpt")
        self.addCleanup(self.remove_fixture_worktrees)
        code, out = helpers.run_py(self, self.root, """
import runpy
from unittest import mock
from lib import mergeflow
module = runpy.run_path('scripts/merge')
with mock.patch.object(mergeflow, 'remove_worktree', side_effect=OSError):
    raise SystemExit(module['main'](['work/c', '--review', %r]))
""" % review)
        self.assertEqual(code, 4, out)
        self.assertIn('temporary worktree cleanup failed:', out)
        self.assertIn('step 5: main', out)
        self.assertEqual(helpers.git(self.root, 'rev-parse', 'main'), cand)
        folder = os.path.join(self.evidence, 'merges', os.listdir(os.path.join(self.evidence, 'merges'))[0])
        with open(os.path.join(folder, 'outcome.json')) as handle:
            outcome = json.load(handle)
        self.assertEqual(outcome['main'], 'fast-forwarded')
        self.assertEqual(outcome['main_actual'], cand)
        self.assertEqual(outcome['exit'], 0)
        self.assertTrue(os.path.isdir(outcome['cleanup_failure']))
        # The injected failure deliberately left the registered worktree behind.
        mergeflow_path = outcome['cleanup_failure']
        helpers.git(self.root, 'worktree', 'remove', '--force', mergeflow_path)

    def remove_fixture_worktrees(self):
        # The cleanup-failure injection may leave a worktree even when an earlier
        # assertion fails. This repository and every registration are test-owned.
        entries = helpers.git(self.root, 'worktree', 'list', '--porcelain', '-z').split('\0')
        for entry in entries:
            if entry.startswith('worktree '):
                path = entry[len('worktree '):]
                if os.path.realpath(path) != os.path.realpath(self.root):
                    helpers.git(self.root, 'worktree', 'remove', '--force', path)

    def test_refused_check_keeps_raw_diagnostics_and_removes_worktree(self):
        cand = self.candidate({'checks/test_failure.py':
                              'import unittest\nclass T(unittest.TestCase):\n'
                              '    def test_failure(self):\n        self.fail("public fixture failure")\n'})
        status, out = self.merge(cand)
        self.assertEqual(status, 2, out)
        self.assertEqual(helpers.git(self.root, 'rev-parse', 'main'), self.base)
        self.assertEqual(len(helpers.git(self.root, 'worktree', 'list').splitlines()), 1)
        prefix = 'refused check diagnostics: '
        retained = next(line[len(prefix):] for line in out.splitlines() if line.startswith(prefix))
        self.assertTrue(os.path.isfile(os.path.join(retained, 'merge-full.json')))
        raw = helpers.read(os.path.join(retained, 'merge-full.d', 'raw', 'tests-scratch.log'))
        self.assertIn('public fixture failure', raw)
        self.assertIn('FAILED (failures=1)', raw)

    def test_storage_failure_before_the_ref_update_leaves_main(self):
        cand = self.candidate({"docs/a.md": "a\n"})
        helpers.write(self.evidence, "merges", "not a folder\n")
        code, out = self.merge(cand)
        self.assertEqual(code, 3, out)
        self.assertIn("main is unchanged (%s)." % self.base[:12], out)
        self.assertEqual(helpers.git(self.root, "rev-parse", "main"), self.base)

    def test_a_check_that_mutates_a_tracked_input_is_refused(self):
        cand = self.candidate({"checks/test_mutate.py": MUTATING_TEST})
        code, out = self.merge(cand)
        self.assertEqual(code, 2, out)
        self.assertIn("source inputs changed during this check", out)
        self.assertEqual(helpers.git(self.root, "rev-parse", "main"), self.base)

    def test_scripts_check_itself_refuses_source_drift(self):
        helpers.write(self.root, "checks/test_mutate.py", MUTATING_TEST)
        code, out = run(self.root, "scripts/check", "--fast")
        self.assertEqual(code, 1, out)
        self.assertIn("source inputs changed during this check", out)


if __name__ == "__main__":
    unittest.main()

class CleanupFailureTests(unittest.TestCase):
    def test_failed_worktree_removal_is_an_error(self):
        with mock.patch.object(mergeflow.common, 'run', return_value=(255, b'', b'', 0)):
            with self.assertRaisesRegex(mergeflow.Refused, 'worktree removal failed'):
                mergeflow.remove_worktree('/unused/scratch')


class DevModesTests(unittest.TestCase):
    RUST_PIN = "1.91.1"

    def setUp(self):
        self.root = Path(helpers.scratch_repo(self)).resolve()
        self.store = Path(helpers.tmpdir(self)).resolve()
        self.git("config", "core.hooksPath", str(self.root / "no-hooks"))
        self.git("config", "user.name", "Reviewer fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        helpers.write(self.root, ".gitignore", "target/\n")
        helpers.write(self.root, "gates/evidence-store.txt", str(self.store) + "\n")
        helpers.write(self.root, "gates/review-paths.txt", "scope/\n")
        helpers.write(self.root, "rust-toolchain.toml", '[toolchain]\nchannel = "%s"\n' % self.RUST_PIN)
        helpers.write(self.root, "checks/test_scratch.py", CHECK_TEST)
        helpers.write(self.root, "gates/tiers.toml", """
[[test]]
id = "scratch"
tier = "fast"
kind = "python-unittest"
start = "checks"
timeout = 30

[[test]]
id = "demo-long"
tier = "long"
kind = "python-unittest"
start = "checks"
paths = ["scope/"]
timeout = 30
""")
        self.base = self.commit("main base")
        self.git("branch", "dev")
        self.git("switch", "-c", "manager/tracking-dev")
        self.addCleanup(mock.patch.stopall)
        mock.patch.object(common, "ROOT", str(self.root)).start()
        mock.patch.dict(os.environ, SIGRELAY_EVIDENCE_STORE=str(self.store)).start()
        os.environ.pop("SIGRELAY_PROMOTION_FAILURE_RECEIPT", None)  # never write to a real run's receipt
        mock.patch.object(devgrant, "read", return_value=mock.sentinel.workspace_grant).start()
        mock.patch.object(devgrant, "require").start()
        mock.patch.object(evstore, "scan_staging", return_value={"result": "pass"}).start()
        mock.patch.object(mergeflow, "scan_merge_history", return_value=self.bundle("outgoing", {})).start()
        self.gates = mock.patch.object(mergeflow, "run_tier", side_effect=self.tier).start()
        self.long = mock.patch.object(mergeflow, "_long", wraps=mergeflow._long).start()
        self.run_merge = runpy.run_path(os.path.join(helpers.SCRIPTS, "merge"))["main"]

    def git(self, *args):
        return helpers.git(self.root, *args)

    def commit(self, title):
        self.git("add", "-A")
        self.git("commit", "-m", title)
        return self.git("rev-parse", "HEAD")

    def bundle(self, tier, record, files=None):
        return evbundle.Bundle("merge-%s.json" % tier, json.dumps(record).encode(),
                               "merge-%s.d" % tier, files or {"raw/fixture.log": b"synthetic test output\n"})

    def tier(self, worktree, tier, only=(), base=None):
        tip = helpers.git(worktree, "rev-parse", "HEAD")
        source = {"head": tip, "head_tree": devmerge.tree(tip), "dirty": False}
        frozen = sources.Source(tip)
        policy = gatepolicy.read(frozen)
        roster = testsrun.items_for(tier, longev.candidate_items(tip))
        item, = [item for item in roster if not only or item["id"] in only]
        raw = ("test_ok (test_scratch.T.test_ok) ... ok\n\n" + "-" * 70 +
               "\nRan 1 test in 0.001s\n\nOK\n")
        results, counts, problems = testsrun.parse(item, raw)
        self.assertEqual(problems, [])
        command, cwd = testsrun.command(item, True)
        rel = "raw/" + testsrun.item_log_name(item)
        data = (testsrun.launch_header(item, command, cwd) + "\n" + raw).encode()
        run = dict(id=item["id"], config=testsrun.item_config(item), command=command, cwd=cwd,
                   exit_code=0, seconds=0.1, timed_out=False, results=results, counts=counts,
                   harness_problems=[], quarantined=[], raw_log={"file": rel, "sha384": common.sha384_bytes(data)})
        tests = dict(items=[run], known_failures_not_run_in_tier=0, problems=[], quarantined=[],
                     path_skipped=[], path_skip_reason=None, unstarted=[], failed_item=None,
                     totals=dict(tests=1, ignored=0, failed=0, quarantined=0))
        files = {rel: data}
        checks = self.passing_checks(tier, policy, frozen, tests, files)
        record = {"tier": tier, "result": "pass", "argv": ["--" + tier] + ["--only=" + name for name in only],
                  "source": source, "source_final": source, "checks": checks,
                  "check_base": base, "source_validation": {"unchanged": True, "phases": len(checks),
                                                            "changed_during": []},
                  "capacity_scale": 1.0, "capacity_scale_decimal": "1", "wall_seconds": 1.0,
                  "environment": {"cargo_network": "offline"},
                  "report_dir": "merge-%s.d" % tier, "config_sha384": longev.candidate_digests(tip)}
        return 0, self.bundle(tier, record, files)

    def passing_checks(self, tier, policy, frozen, tests, files):
        # This scratch tree has no dependency workspaces, locks, debt or staged changes.
        outcomes = {
            "publication-scrub": ("no findings", {"findings": []}),
            "sizes": ("within limits", dict(failures=[], notes=[], soft_findings=[], baseline_entries=0,
                                            hard_findings=0, unmeasured_functions={"count": 0})),
            "pure-dependencies": ("no core workspace in scope", {}),
            "toolchain": ("matches pin", {"pinned": self.RUST_PIN, "rustc": self.RUST_PIN, "exit_code": 0}),
            "flutter-toolchain": ("no Dart/Flutter projects in scope", {}),
            "flutter-app-isolation": ("reviewed release-disabled structure and Android pins match", {}),
            "go-toolchain": ("no Go modules in scope", {}),
            "android-abi-owner": ("no native/core project in scope", {}),
            "fmt": ("no Rust files in scope", dict(files=[], concurrency=1, memory_ceiling_kib=524288,
                                                   timeout_seconds=30)),
            "drift": ("no active lockfiles", {"operations": [], "problems": []}),
            "clippy": ("no Rust workspaces in scope", {}),
            "cargo-deny": ("no Rust workspaces in scope", {"exceptions": 0}),
            "osv": ("no active lockfiles (deps:coverage refuses unclassified ones)", {}),
            "tests": ("1 test, 0 quarantined known failures", tests),
        }
        for step in ("known-failures", "deps-coverage", "deps-preflight", "ci-pins"):
            outcomes[step] = ("no problems", {"problems": []})
        for step in ("path-policy", "path-policy:staged"):
            outcomes[step] = ("no forbidden paths", dict(problems=[], problem_count=0, debt_entries=0))
        if tier != "long":
            for mode, count in (("tree", len(frozen.paths())), ("staged", 0)):
                report = "gitleaks-%s.json" % mode
                log = "raw/gitleaks-%s.log" % mode
                files[report] = b"[]\n"
                files[log] = b"no leaks found\n"
                outcomes["secrets:" + mode] = ("no findings", dict(
                    files_scanned=count, finding_count=0, findings=[], pinned_fixtures_cleared=0, exit_code=0,
                    report=report, report_sha384=common.sha384_bytes(files[report]),
                    raw_log={"file": log, "sha384": common.sha384_bytes(files[log])}))
        return [dict(step=step, name=name, status="pass", seconds=0.1, summary=outcomes[step][0],
                     details=outcomes[step][1]) for step, name in policy.steps[tier]]

    def approval(self, candidate, base, receipts=(), author="gpt", reviewer="claude"):
        path = self.store / ("note-" + candidate[:12] + "-" + base[:12] + ".md")
        header = "candidate: %s\nbase: %s\nreviewer: Reviewer\nreviewer_family: %s\nauthor_family: %s\n"
        body = "\nadmission_ids: " + " ".join(path.parent.name for path in receipts) + "\n" if receipts else ""
        path.write_text((header % (candidate, base, reviewer, author)) + "verdict: approve\nfindings: closed\n" + body)
        return str(path)

    def invoke(self, argv, status=0):
        with contextlib.redirect_stdout(io.StringIO()) as out, contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(self.run_merge(argv), status, out.getvalue() + err.getvalue())
        return out.getvalue() + err.getvalue()

    def admit(self, branch, candidate, base, *, author="gpt", reviewer="claude"):
        review = self.approval(candidate, base, author=author, reviewer=reviewer)
        self.invoke(["--integrate-dev", branch, "--expect-dev", base, "--expect-candidate", candidate, "--review", review])
        return self.receipt(candidate)

    def receipt(self, candidate):
        return next((self.store / "merges").glob("*-" + candidate[:12] + "/merge-record.json"))

    def promotion(self, candidate, receipts, review):
        argv = ["--promote-dev", "--expect-main", self.base, "--expect-dev", candidate,
                "--promotion-date", "2026-11-30", "--review", review]
        for receipt in receipts:
            argv += ["--admission", str(receipt)]
        return argv

    def test_promotion_gates_a_path_touched_then_reverted_and_retains_admission_provenance(self):
        self.git("switch", "-c", "lane/add")
        helpers.write(self.root, "scope/demo.txt", "demo\n")
        first = self.commit("add scoped file")
        self.git("switch", "manager/tracking-dev")
        one = self.admit("lane/add", first, self.base, author="gpt")
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        first_record = json.loads(one.read_bytes())
        self.assertEqual(first_record["obligation_state"], "deferred")
        self.assertEqual(set(first_record["checks"]), {"fast", "full", "outgoing"})
        self.long.assert_not_called()
        self.git("reset", "--hard", first)
        self.git("switch", "-c", "lane/revert")
        self.git("rm", "scope/demo.txt")
        final = self.commit("remove scoped file")
        self.git("switch", "manager/tracking-dev")
        two = self.admit("lane/revert", final, first, author="claude", reviewer="gpt")
        self.git("switch", "-c", "manager/tracking-main", self.base)
        self.assertEqual(self.git("diff", "--name-only", self.base, final), "")
        receipts = (one, two)
        review = self.approval(final, self.base, receipts)
        argv = self.promotion(final, (two,), review)
        calls = self.gates.call_count
        self.invoke(argv, status=2)
        self.assertEqual(self.gates.call_count, calls)
        self.invoke(self.promotion(final, receipts, review), status=2)
        self.assertEqual(self.gates.call_count, calls)
        review = self.approval(final, self.base, receipts, reviewer="human")
        self.invoke(self.promotion(final, receipts, review))
        self.assertEqual(self.git("rev-parse", "main"), final)
        self.assertEqual([item["id"] for item in self.long.call_args.args[2]], ["demo-long"])
        promotion = next(json.loads(p.read_bytes()) for p in (self.store / "merges").glob("*/merge-record.json")
                         if json.loads(p.read_bytes())["mode"] == "promote-dev")
        self.assertEqual(promotion["admission_ids"], [one.parent.name, two.parent.name])
        self.assertEqual(promotion["obligation_state"], "passed")
        sources = promotion["long_provenance"]["demo-long"]
        recomputed = [row for row in sources if row.get("source") != "recorded deferral"]
        recorded = [row for row in sources if row.get("source") == "recorded deferral"]
        self.assertTrue(all(row["paths"] == ["scope/demo.txt"] for row in recomputed))
        self.assertEqual({row["admission"] for row in recomputed}, {one.parent.name, two.parent.name})
        self.assertEqual({row["admission"] for row in recorded}, {one.parent.name, two.parent.name})
        self.assertTrue(all(row["paths"] == [] for row in recorded))

    def test_explicit_empty_selection_cannot_skip_a_main_obligation(self):
        self.git("switch", "-c", "lane/required")
        helpers.write(self.root, "scope/demo.txt", "demo\n")
        candidate = self.commit("main candidate")
        frozen = dict(main=self.base, candidate=candidate, tree=devmerge.tree(candidate),
                      mode="merge-main", target_ref="refs/heads/main")
        worktree = self.root.parent / (self.root.name + "-check")
        try:
            _, required, _ = mergeflow.check_step(frozen, [], str(worktree), None, {}, items=[])
            self.assertEqual(required, ["demo-long"])
            self.long.assert_called_once()
        finally:
            if worktree.exists():
                mergeflow.remove_worktree(str(worktree))

    def test_deferral_is_bound_to_the_local_dev_ref(self):
        frozen = dict(mode="integrate-dev", target_ref="refs/heads/main")
        with self.assertRaisesRegex(mergeflow.Refused, "requires the local dev target"):
            mergeflow.check_step(frozen, [], "/unused", None, {}, items=[])

    def test_cas_checks_the_frozen_dev_pin_when_promoting(self):
        self.git("switch", "-c", "lane/demo")
        helpers.write(self.root, "text.txt", "first\n")
        pinned = self.commit("pinned dev")
        helpers.write(self.root, "text.txt", "second\n")
        actual = self.commit("new dev")
        self.git("update-ref", "refs/heads/dev", actual)
        frozen = dict(main=self.base, candidate=pinned, branch_ref="refs/heads/dev", mode="promote-dev")
        with self.assertRaisesRegex(mergeflow.Refused, "compare-and-swap"):
            mergeflow.fast_forward(frozen, "main")
        self.assertEqual(self.git("rev-parse", "main"), self.base)

    def test_dev_train_stores_one_verified_transition_with_both_member_boundaries(self):
        self.git("switch", "-c", "lane/first")
        helpers.write(self.root, "scope/first.txt", "first\n")
        first = self.commit("first member")
        self.git("switch", "-c", "lane/second", self.base)
        helpers.write(self.root, "second.txt", "second\n")
        second = self.commit("second member")
        self.git("switch", "manager/tracking-dev")
        args = ["--integrate-dev", "--expect-dev", self.base,
                "--train", "lane/first", "--head", first, "--review", self.approval(first, self.base),
                "--train", "lane/second", "--head", second, "--review", self.approval(second, self.base)]
        for forbidden in (args, ["--main", "dev", *args[3:]]):
            with contextlib.redirect_stderr(io.StringIO()) as err, self.assertRaises(SystemExit) as stopped:
                self.run_merge(forbidden)
            self.assertEqual(stopped.exception.code, 2)
            self.assertIn("dev trains are disabled for the pilot", err.getvalue())
        self.git("symbolic-ref", "refs/heads/dev-alias", "refs/heads/dev")
        self.assertIn("dev trains are disabled for the pilot",
                      self.invoke(["--main", "dev-alias", *args[3:]], status=2))
        self.gates.assert_not_called()
        self.assertEqual(self.git("rev-parse", "dev"), self.base)
        # Keep exercising the dormant train writer for a later interlocked rollout.
        from lib import mergetrain
        with mock.patch.object(mergetrain, "WORKSPACE_DEV_TRAIN_DISABLED", False):
            self.invoke(args)
        tip = self.git("rev-parse", "dev")
        self.assertNotEqual(tip, second)
        self.assertEqual(self.git("rev-parse", "main"), self.base)
        self.long.assert_not_called()
        receipt = self.receipt(tip)
        record = json.loads(receipt.read_bytes())
        self.assertEqual([m["boundary"] for m in record["train"]["members"]], [first, tip])
        self.assertEqual([m["long_obligations"] for m in record["train"]["members"]], [["demo-long"], []])
        frozen = {"main": self.base, "candidate": tip}
        union, _, receipts, authors, _ = devmerge.verify_admissions(frozen, [str(receipt)], str(self.store))
        self.assertEqual(([i["id"] for i in union], len(receipts), authors), (["demo-long"], 1, {"gpt"}))


class InheritedReceiptTests(unittest.TestCase):
    def test_refused_scratch_promotions_leave_the_outer_receipt_alone(self):
        outer = Path(helpers.tmpdir(self)) / "promotion-failure.json"
        outer.write_bytes(b"outer\n")
        case = DevModesTests(
            "test_promotion_gates_a_path_touched_then_reverted_and_retains_admission_provenance")
        result = unittest.TestResult()
        with mock.patch.dict(os.environ, SIGRELAY_PROMOTION_FAILURE_RECEIPT=str(outer)):
            case.run(result)
            self.assertEqual(os.environ["SIGRELAY_PROMOTION_FAILURE_RECEIPT"], str(outer))
        self.assertEqual((result.testsRun, result.failures, result.errors), (1, [], []))
        self.assertEqual(outer.read_bytes(), b"outer\n")


class OrdinaryMainDevGuardTests(unittest.TestCase):
    MAIN = "a" * 40
    DEV = "b" * 40
    DESCENDANT = "c" * 40
    INDEPENDENT = "d" * 40

    def git_io(self, argv):
        if argv in (["git", "symbolic-ref", "-q", mergeflow.MAIN_REF],
                    ["git", "symbolic-ref", "-q", "refs/heads/Main"]):
            return 1, b"", b"", 0
        if argv == ["git", "symbolic-ref", "-q", "refs/heads/main-alias"]:
            return 0, (mergeflow.MAIN_REF + "\n").encode(), b"", 0
        if argv[:3] in (["git", "show-ref", "--verify"], ["git", "reflog", "exists"]):
            return 0, b"", b"", 0
        if argv[:3] == ["git", "merge-base", "--all"]:
            shared = self.MAIN if argv[-1] == self.INDEPENDENT else self.DEV
            return 0, (shared + "\n").encode(), b"", 0
        raise AssertionError(argv)

    def begin(self, alias, candidate, main="main"):
        git = {("reflog", "show", "--format=%H", devmerge.DEV): self.DEV,
               ("merge-base", "--independent", self.DEV): self.DEV}
        if candidate == self.INDEPENDENT and main == "main":
            git["merge-base", self.MAIN, candidate] = self.MAIN
            git["rev-parse", candidate + "^{tree}"] = "0" * 40
        with mock.patch.object(common, "git", side_effect=lambda *a: git[a]), \
                mock.patch.object(devmerge, "pinned_store"), \
                mock.patch.object(devmerge, "recorded_dev_tips", return_value=[]), \
                mock.patch.object(mergeflow, "require_safe_paths"), \
                mock.patch.object(mergeflow, "require_safe_history"), \
                mock.patch.object(common, "run", side_effect=self.git_io), \
                mock.patch.object(mergeflow, "_ancestor", side_effect=lambda older, _: older == self.MAIN), \
                mock.patch.object(mergeflow, "_branch_ref", return_value="refs/heads/" + alias), \
                mock.patch.object(mergeflow, "_rev", side_effect=lambda ref: {
                    mergeflow.MAIN_REF: self.MAIN, devmerge.DEV: self.DEV, "refs/heads/" + alias: candidate}[ref]):
            return mergeflow.prepare(alias, main, guard=devmerge.ordinary_main_pin)

    def test_queue_alias_and_dev_descendant_refuse_before_preparation(self):
        for alias, candidate in (("manager/queue/hidden", self.DEV), ("lane/child", self.DESCENDANT)):
            with self.subTest(alias=alias), self.assertRaisesRegex(mergeflow.Refused, "--promote-dev"):
                self.begin(alias, candidate)

    def test_independent_lane_keeps_the_dev_pin_for_the_main_transaction(self):
        frozen = self.begin("lane/independent", self.INDEPENDENT)
        self.assertEqual(frozen["verify_refs"], {devmerge.DEV: self.DEV})

    def test_main_target_alias_and_case_variant_refuse_before_preparation(self):
        for main in ("main-alias", "Main"):
            with self.subTest(main=main), self.assertRaisesRegex(mergeflow.Refused, "exact name"):
                self.begin("lane/independent", self.INDEPENDENT, main)

    def test_train_checks_original_member_heads_before_stacking(self):
        members = [{"head": self.INDEPENDENT}, {"head": self.DESCENDANT}]
        run = {"members": members}
        with mock.patch.object(mergetrain, "freeze", return_value=self.MAIN), \
                mock.patch.object(devmerge, "ordinary_main_pin", side_effect=mergeflow.Refused("--promote-dev")) as guard, \
                mock.patch.object(mergetrain, "stack") as stack, \
                self.assertRaisesRegex(mergeflow.Refused, "--promote-dev"):
            mergetrain._attempt_steps(run, {"main_ref": "main"})
        guard.assert_called_once_with(self.MAIN, [self.INDEPENDENT, self.DESCENDANT])
        stack.assert_not_called()


class PilotConditionTests(unittest.TestCase):
    BASE = "a" * 40
    BOUNDARY = "b" * 40
    TIP = "c" * 40
    TREE = "d" * 40

    def test_partial_promotion_keeps_live_dev_pin_in_the_cas(self):
        args = mock.Mock(promote_dev=True, expect_main=self.BASE, expect_dev=self.BOUNDARY,
                         expect_dev_tip=self.TIP, promotion_date="2026-11-30")
        with mock.patch.object(devmerge, "require_workspace", return_value=self.BASE), \
                mock.patch.object(mergeflow, "_branch_ref", return_value=devmerge.DEV), \
                mock.patch.object(devmerge, "linear_commits") as linear, \
                mock.patch.object(devmerge, "tree", return_value=self.TREE):
            frozen = devmerge.freeze(args, "/evidence")
        self.assertIn(mock.call(self.BOUNDARY, self.TIP), linear.call_args_list)
        with mock.patch.object(mergeflow, "require_main_unheld"), mock.patch.object(mergeflow, "update_refs") as update:
            mergeflow.fast_forward(frozen, "main")
        self.assertEqual(update.call_args.args,
                         (devmerge.MAIN, self.BASE, self.BOUNDARY, {devmerge.DEV: self.TIP}))

    def test_recorded_and_recomputed_deferrals_both_survive_selector_drift(self):
        common_fields = {"kind": "cargo", "tier": "long", "workspace": "core", "timeout": 30}
        catalog = [dict(common_fields, id="older", paths=["old/"]), dict(common_fields, id="newer", paths=["new/"])]
        plan = devmerge.LongPlan()
        with mock.patch.object(longev, "candidate_items", return_value=catalog), \
                mock.patch.object(devmerge, "linear_commits", return_value=[(self.BASE, self.BOUNDARY)]), \
                mock.patch.object(mergeflow, "changed_paths", return_value=["new/file"]):
            current = devmerge.item_ids(plan.member(self.BASE, self.BOUNDARY, self.BOUNDARY, "receipt"))
            drift = []
            devmerge.note_drift(drift, "receipt", self.BOUNDARY, ["older"], current)
            plan.record_deferrals(["older"], self.BASE, self.BOUNDARY, self.BOUNDARY, "receipt")
            self.assertEqual(devmerge.item_ids(plan.items(self.BOUNDARY)), ["older", "newer"])
        self.assertEqual((drift[0]["recorded_only"], drift[0]["recomputed_only"]), (["older"], ["newer"]))

    def test_deleted_dev_still_protects_recorded_admission_ancestry(self):
        missing = (1, b"", b"", 0)
        shared = (0, self.BOUNDARY.encode(), b"", 0)
        with mock.patch.object(devmerge, "pinned_store", return_value="/evidence"), \
                mock.patch.object(devmerge, "recorded_dev_tips", return_value=[self.BOUNDARY]), \
                mock.patch.object(common, "run", side_effect=[missing, shared]), \
                mock.patch.object(common, "git", return_value=self.BOUNDARY), \
                mock.patch.object(mergeflow, "_ancestor", return_value=False), \
                self.assertRaisesRegex(mergeflow.Refused, "unpromoted dev history"):
            devmerge.ordinary_main_pin(self.BASE, [self.TIP])

    def test_ordinary_alias_to_dev_cannot_reach_the_ref_transaction(self):
        target = (0, devmerge.DEV.encode(), b"", 0)
        with mock.patch.object(common, "run", return_value=target) as run, \
                self.assertRaisesRegex(mergeflow.Refused, "--integrate-dev"):
            mergeflow.update_refs("refs/heads/alias", self.BASE, self.TIP, {})
        run.assert_called_once_with(["git", "symbolic-ref", "-q", "refs/heads/alias"])

    def test_interruption_after_cas_can_finalize_the_prepared_outcome(self):
        root = Path(helpers.tmpdir(self)).resolve()
        name = "2026-11-30T000000Z-" + self.TIP[:12]
        final = root / "merges" / name
        final.mkdir(parents=True)
        record_path = final / "merge-record.json"
        frozen = dict(mode="promote-dev", target_ref=devmerge.MAIN, main=self.BASE, candidate=self.TIP)
        common.write_json(str(record_path), dict(mode="promote-dev", target_ref=devmerge.MAIN,
                                                reviewed_base=self.BASE, candidate=self.TIP, tree=self.TREE))
        digest = devmerge.record_digest(str(record_path))
        devmerge.prepare_outcome(str(final), frozen, digest)
        outcome = final / "outcome.json"
        self.assertEqual(json.loads(outcome.read_bytes())["state"], "prepared")
        with mock.patch.object(devmerge, "pinned_store", return_value=str(root)), \
                mock.patch.object(devmerge, "tree", return_value=self.TREE), \
                mock.patch.object(mergeflow, "_ancestor", return_value=True), \
                mock.patch.object(mergeflow, "_rev", return_value=self.TIP), \
                mock.patch.object(common, "git", return_value=self.TIP + "\t" + devmerge.ref_message(digest)) as git:
            with mock.patch.object(mergeflow, "_rev", return_value=self.BASE), \
                    self.assertRaisesRegex(mergeflow.Refused, "ref-transaction witness"):
                git.return_value = self.BASE + "\tprevious update"
                devmerge.reconcile(name)
            self.assertEqual(json.loads(outcome.read_bytes())["state"], "prepared")
            git.return_value = self.TIP + "\t" + devmerge.ref_message(digest)
            devmerge.reconcile(name)
            devmerge.reconcile(name)
        result = json.loads(outcome.read_bytes())
        self.assertEqual((result["state"], result["exit"], result["record_sha384"]),
                         ("fast-forwarded", 0, digest))
