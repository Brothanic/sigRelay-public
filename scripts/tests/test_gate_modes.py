"""Client lint coverage and dependency provisioning remain part of the gates."""
import contextlib
import io
import json
import os
import runpy
import shutil
import subprocess
import sys
import unittest
from unittest.mock import patch

import helpers  # noqa: F401
from lib import checkrun, common, gatepolicy, mergeflow, rust, testsrun
from vector_checks import test_hpke_go as hpke
from relay_checks import test_relay_crypto as relay


class MergeFullPreflightTests(unittest.TestCase):
    DEPENDENCIES = ["drift", "cargo-deny", "osv"]

    def check_full(self, steps, failing=None, merge=False):
        names = dict(gatepolicy.legacy().steps["full"])
        def result(name):
            return lambda ctx: common.Result(names[name], "fail" if name == failing else "pass", "synthetic result")

        gate = runpy.run_path(os.path.join(helpers.SCRIPTS, "check"))
        log = os.path.join(helpers.tmpdir(self), "full.json")
        with patch.dict(os.environ, SIGRELAY_MERGE_FULL_PREFLIGHT="1" if merge else "0"), \
                patch.object(common, "install_signal_handlers"), \
                patch.object(checkrun, "sanitize_build_environment", return_value={}), \
                patch.object(checkrun, "environment", return_value={"tools": {}}), \
                patch.object(checkrun, "config_digests", return_value={}), \
                patch.object(checkrun, "source_state", return_value={}), \
                patch.object(checkrun, "plan", return_value=[(name, result(name)) for name in steps]), \
                contextlib.redirect_stdout(io.StringIO()):
            code = gate["main"](["--full", "--log", log])
        return code, json.loads(helpers.read(log))

    def test_merge_full_records_dependency_refusals_before_expensive_checks(self):
        original = [step for step, _ in checkrun.plan("full", False, None)]
        for index, failing in enumerate(self.DEPENDENCIES):
            with self.subTest(failing=failing):
                code, record = self.check_full(original, failing=failing, merge=True)
                self.assertEqual((code, record["result"]), (1, "fail"))
                self.assertEqual([check["step"] for check in record["checks"]], self.DEPENDENCIES[:index + 1])
                self.assertEqual(record["checks"][-1]["status"], "fail")
                self.assertTrue(record["source_validation"]["unchanged"])

    def test_passing_merge_full_runs_every_check_once_and_direct_full_keeps_its_plan(self):
        original = [step for step, _ in checkrun.plan("full", False, None)]
        code, record = self.check_full(original, merge=True)
        self.assertEqual((code, record["result"]), (0, "pass"))
        self.assertEqual([check["step"] for check in record["checks"]],
                         self.DEPENDENCIES + [step for step in original if step not in self.DEPENDENCIES])
        code, record = self.check_full(original, failing="cargo-deny")
        self.assertEqual((code, record["result"]), (1, "fail"))
        self.assertEqual([check["step"] for check in record["checks"]], original)

    def test_merge_launcher_enables_preflight_only_for_full(self):
        root = helpers.tmpdir(self)
        with patch.object(common, "run", return_value=(0, b"", b"", 0)) as run, \
                patch.object(mergeflow, "load_bundle"):
            for tier in ("fast", "full", "long"):
                with self.subTest(tier=tier):
                    helpers.write(root, "target/gates/merge-%s.json" % tier, "{}\n")
                    mergeflow.run_tier(root, tier, base="frozen-main")
                    env = run.call_args.kwargs["env"]
                    self.assertEqual(env.get(checkrun.MERGE_FULL_PREFLIGHT), "1" if tier == "full" else None)
                    self.assertEqual(env.get(checkrun.MERGE_LONG_FAIL_FAST), "1" if tier == "long" else None)
                    self.assertEqual(env["SIGRELAY_CHECK_BASE"], "frozen-main")


class GateModes(unittest.TestCase):
    def test_log_reservations_are_unique_and_explicit_reuse_is_refused(self):
        gate = runpy.run_path(os.path.join(helpers.SCRIPTS, "check"))
        root = helpers.tmpdir(self)
        allocate = gate["allocate_log"]
        with patch.object(common, "log_dir", return_value=root):
            first, folder = allocate(None, "20261130T220000Z", "long")
            second, _ = allocate(None, "20261130T220000Z", "long")
        self.assertNotEqual(first, second)
        self.assertTrue(first.endswith("-long.json"))
        self.assertTrue(os.path.isdir(folder))
        explicit = os.path.join(root, "explicit.json")
        allocate(explicit, "", "long")
        with self.assertRaises(FileExistsError):
            allocate(explicit, "", "long")


    def test_direct_gate_records_sanitized_build_environment(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        log = os.path.join(root, "target", "record.json")
        overrides = {"RUSTFLAGS": "--cfg synthetic_probe", "CARGO_BUILD_RUSTC_WRAPPER": "synthetic-wrapper",
                     "CARGO_PROFILE_DEV_OPT_LEVEL": "3", "CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER": "synthetic-linker",
                     "CLIPPY_CONF_DIR": "synthetic-clippy-config"}
        env = dict(os.environ, **overrides, CARGO_INCREMENTAL="0",
                   CARGO_TARGET_DIR=os.path.join(root, "target", "synthetic"))
        result = subprocess.run([sys.executable, "scripts/check", "--staged", "--log", log],
                                cwd=root, env=env, capture_output=True, timeout=90)
        self.assertTrue(os.path.isfile(log), result.stdout.decode(errors="replace"))
        text = helpers.read(log)
        record = json.loads(text)["environment"].get("build_environment")
        self.assertIsNotNone(record)
        self.assertTrue(set(overrides) <= set(record["cleared_overrides"]))
        self.assertEqual(record["cargo_incremental"], "0")
        self.assertTrue(record["cargo_target_dir_override"])
        self.assertTrue(all(value not in text for name, value in overrides.items()
                            if name != "CARGO_PROFILE_DEV_OPT_LEVEL"))

    def test_gate_records_ancestor_cargo_config_entries_without_their_contents(self):
        parent = helpers.tmpdir(self)
        root = os.path.join(parent, "checkout")
        shutil.move(helpers.scratch_repo(self, with_machinery=True), root)
        value = "synthetic-ancestor-config-value"
        helpers.write(parent, ".cargo/config.toml", '[build]\nrustflags = ["' + value + '"]\n')
        helpers.write(root, ".cargo/config.toml", "# inside the checkout")
        log = os.path.join(root, "target", "record.json")
        result = subprocess.run([sys.executable, "scripts/check", "--staged", "--log", log],
                                cwd=root, capture_output=True, timeout=90)
        raw = helpers.read(log)
        record = json.loads(raw)["environment"]["build_environment"]
        self.assertIn({"parent_levels": 1, "path": ".cargo/config.toml"}, record["ancestor_cargo_configs"])
        self.assertFalse(any(row["parent_levels"] == 0 for row in record["ancestor_cargo_configs"]))
        self.assertFalse(value in raw or value.encode() in (result.stdout + result.stderr))

    def test_gate_records_unsearchable_ancestor_cargo_config(self):
        parent = helpers.tmpdir(self)
        root = os.path.join(parent, "checkout")
        shutil.move(helpers.scratch_repo(self, with_machinery=True), root)
        helpers.write(parent, ".cargo", "synthetic non-directory")
        log = os.path.join(root, "target", "record.json")
        result = subprocess.run([sys.executable, "scripts/check", "--staged", "--log", log],
                                cwd=root, capture_output=True, timeout=90)
        self.assertTrue(os.path.isfile(log), "staged gate did not write a record")
        rows = json.loads(helpers.read(log))["environment"]["build_environment"]["ancestor_cargo_configs"]
        self.assertIn({"parent_levels": 1, "path": ".cargo/config", "error": "ENOTDIR"}, rows)
        self.assertIn({"parent_levels": 1, "path": ".cargo/config.toml", "error": "ENOTDIR"}, rows)
        self.assertNotIn(b"synthetic non-directory", result.stdout + result.stderr)

    def test_clippy_lints_core_clients_in_both_test_profiles(self):
        with patch.object(rust.deps, 'cargo_workspaces', return_value=['core', 'client/native']), \
                patch.object(rust.common, 'run', return_value=(0, b'', b'', 0)) as run:
            self.assertEqual(rust.clippy(True).status, 'pass')
        core = [c.args[0] for c in run.call_args_list
                if c.kwargs['cwd'].endswith('/core') and '--workspace' in c.args[0]]
        self.assertEqual(len(core), 2)
        for cmd in core:
            features = cmd[cmd.index('--features') + 1].split(',')
            self.assertIn('sigrelay-crypto/client', features)
            self.assertIn('sigrelay-crypto/relay-login', features)
            self.assertIn('--all-targets', cmd)
        self.assertTrue(any('--no-default-features' in c and 'v2-dev-2-proto' in c[c.index('--features') + 1]
                            for c in core))

    def test_pure_clippy_denies_purity_lints_in_both_profiles(self):
        jobs = {label: args for _, label, args in rust.clippy_jobs(["core"], rust.load_strict(), strict_proto=True)}
        for crate in ("sigrelay-wire", "sigrelay-protocol"):
            default = jobs["strict:" + crate]
            proto = jobs["strict:" + crate + ":proto"]
            self.assertEqual(default[:default.index("--")], ["-p", crate, "--lib", "--no-deps"])
            self.assertEqual(proto, default[:default.index("--")] +
                             ["--no-default-features", "--features", "v2-dev-2-proto"] +
                             default[default.index("--"):])
            flags = default[default.index("--") + 1:]
            for lint in ("clippy::disallowed_methods", "clippy::disallowed_types"):
                self.assertEqual(flags[flags.index(lint) - 1], "-D")

    def test_no_core_workspace_means_no_core_clippy(self):
        with patch.object(rust.deps, 'cargo_workspaces', return_value=[]), \
                patch.object(rust, 'load_strict', return_value=[]), \
                patch.object(rust.common, 'run') as run:
            self.assertEqual(rust.clippy(True).status, 'pass')
        run.assert_not_called()

    def test_runner_overrides_inherited_online_mode(self):
        item = dict(id='probe', kind='python-unittest', start='scripts/vector_checks', timeout=1)
        for offline in (True, False):
            with patch.dict(os.environ, SIGRELAY_CHECK_ONLINE='untrusted'), \
                    patch.object(testsrun.common, 'run', return_value=(0, b'Ran 0 tests in 0s\n', b'', 0)) as run:
                testsrun.run_item(item, offline)
            self.assertEqual(run.call_args.kwargs['env']['SIGRELAY_CHECK_ONLINE'], '0' if offline else '1')

    def test_go_online_downloads_then_verifies_before_running(self):
        for online in (True, False):
            with patch.dict(os.environ, SIGRELAY_CHECK_ONLINE='1' if online else '0'), \
                    patch.object(hpke.common, 'run', return_value=(0, b'', b'', 0)) as run:
                hpke.GoHpkeVectors('test_pinned_module_reproduces_hpke_corpus').test_pinned_module_reproduces_hpke_corpus()
            commands = [c.args[0] for c in run.call_args_list]
            self.assertEqual(commands[:-1], ([['go', 'mod', 'download']] if online else []) + [['go', 'mod', 'verify']])
            env = run.call_args.kwargs['env']
            self.assertEqual(env['GOFLAGS'], '-mod=readonly -modcacherw')
            self.assertEqual(env['GOSUMDB'], 'sum.golang.org' if online else 'off')
            self.assertEqual(env['GOPROXY'], 'https://proxy.golang.org,direct' if online else 'off')

    def test_go_verification_failure_stops_and_names_provision_command(self):
        for online in (True, False):
            with patch.dict(os.environ, SIGRELAY_CHECK_ONLINE='1' if online else '0'), \
                    patch.object(hpke.common, 'run', return_value=(1, b'', b'module lookup disabled by GOPROXY=off', 0)) as run:
                with self.assertRaisesRegex(AssertionError, 'scripts/check --full --online --only hpke-independent-go'):
                    hpke.GoHpkeVectors('test_pinned_module_reproduces_hpke_corpus').test_pinned_module_reproduces_hpke_corpus()
            self.assertEqual(run.call_count, 1)

    def test_relay_cargo_honours_mode_without_prior_items(self):
        for online in (True, False):
            with patch.dict(os.environ, SIGRELAY_CHECK_ONLINE='1' if online else '0'), \
                    patch.object(relay.common, 'run', return_value=(0, b'', b'', 0)) as run:
                relay.RelayCrypto().check_profile('v2-dev-2-proto')
            self.assertEqual(run.call_count, 2)
            for c in run.call_args_list:
                self.assertEqual('--offline' in c.args[0], not online)
                self.assertIn('--locked', c.args[0])
