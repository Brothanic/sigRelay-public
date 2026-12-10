"""Keep independently generated profile vectors reproducible in Fast and Full."""
from pathlib import Path
import io
import os
import shutil
import sys
import tempfile
import unittest
from unittest import mock

import helpers
from lib import common, testsrun, tomlmini

ROOT = Path(__file__).resolve().parents[2]


class ProfileVectors(unittest.TestCase):
    def test_public_tuple_vectors_match_spec_generator(self):
        code, _, _, _ = common.run([sys.executable, "spec/vectors/profiles.py", "--check"],
                                    cwd=ROOT, timeout=10)
        self.assertEqual(code, 0, "profile vector generator failed (124 means timeout)")


class ProfileBuildSelection(unittest.TestCase):
    def run_build(self, cmd, root, env, expected, timeout):
        code, _, err, _ = common.run(cmd, cwd=root, env=env, timeout=timeout)
        self.assertNotEqual(code, 124, "profile build timed out after %ss: %s" % (timeout, " ".join(cmd)))
        self.assertEqual(code, expected, "profile build unexpected exit %s: %s" % (code, " ".join(cmd)))
        return err

    @classmethod
    def setUpClass(cls):
        # The gate's Python-3.9 TOML subset lacks dotted assignment keys.
        # Quote this one known inherited setting; all other syntax stays strict.
        manifest = (ROOT / "core/wire/Cargo.toml").read_text()
        cls.manifest = tomlmini.loads(manifest.replace(
            "edition.workspace = true", '"edition.workspace" = true'))
        cls.workspace = tomlmini.load(ROOT / "core/Cargo.toml")["workspace"]
        cls.features = cls.manifest["features"]

    @staticmethod
    def feature_cfgs(features, selected):
        # Both invocations use --no-default-features. Cargo enables the local
        # feature closure, including the selected names themselves, exactly once.
        enabled, pending = set(), list(selected)
        while pending:
            feature = pending.pop()
            if feature not in enabled:
                enabled.add(feature)
                pending.extend(features[feature])  # non-local edges fail closed
        return sorted(enabled)

    def test_manifest_mapping_matches_profile_selections(self):
        # Pin the assumptions behind compiling this dependency-free library
        # directly. Manifest drift must require an explicit equivalence review.
        self.assertEqual(self.features, {
            "default": ["v2-dev-2"], "v2-dev-2": [],
            "v2-dev-2-proto": [], "test-fixtures": [],
        })
        self.assertEqual(self.feature_cfgs(self.features, ["test-fixtures"]), ["test-fixtures"])
        self.assertEqual(self.feature_cfgs(self.features, ["v2-dev-2", "v2-dev-2-proto", "test-fixtures"]),
                         ["test-fixtures", "v2-dev-2", "v2-dev-2-proto"])
        self.assertEqual(self.manifest["package"], {
            "name": "sigrelay-wire", "version": "0.1.0", "edition.workspace": True, "publish": False,
        })
        self.assertEqual(set(self.manifest), {"package", "features", "dependencies", "lints"})
        self.assertEqual(self.manifest["dependencies"], {})
        self.assertEqual(self.manifest["lints"], {"workspace": True})
        self.assertFalse((ROOT / "core/wire/build.rs").exists())
        self.assertEqual(set(self.workspace["lints"]), {"clippy", "rust"})
        self.assertEqual(self.workspace["lints"]["rust"], {
            "unexpected_cfgs": {"level": "warn", "check-cfg": ["cfg(kani)"]},
        })
        self.assertTrue(all(level in ("allow", "warn", "deny", "forbid")
                            for level in self.workspace["lints"]["clippy"].values()))

    def test_feature_closure_includes_transitive_names_once(self):
        self.assertEqual(self.feature_cfgs({"a": ["b"], "b": ["a", "c"], "c": []}, ["a"]),
                         ["a", "b", "c"])

    def pinned_compiler(self, pin):
        compiler = Path(shutil.which("rustc") or "rustc").resolve()
        if compiler.name == "rustup":
            # CI uses rustup proxies on PATH. Locate its installed pinned binary
            # without starting rustup (even discovery can stall in proxy setup).
            home = Path(os.environ.get("RUSTUP_HOME", Path.home() / ".rustup"))
            candidates = sorted((home / "toolchains").glob(pin + "-*/bin/rustc"))
            self.assertEqual(len(candidates), 1, "put the pinned toolchain bin first on PATH")
            compiler = candidates[0].resolve()
        self.assertEqual(compiler.name, "rustc", "put the pinned toolchain bin first on PATH")
        return compiler

    def test_rustup_proxy_resolves_to_installed_pinned_compiler(self):
        root = Path(helpers.tmpdir(self))
        proxy = root / "bin/rustup"
        proxy.parent.mkdir()
        proxy.touch()
        (proxy.parent / "rustc").symlink_to(proxy)
        compiler = root / "toolchains/1.95.0-test-host/bin/rustc"
        compiler.parent.mkdir(parents=True)
        compiler.touch()
        with mock.patch.object(shutil, "which", return_value=str(proxy.parent / "rustc")), \
                mock.patch.dict(os.environ, {"RUSTUP_HOME": str(root)}):
            self.assertEqual(self.pinned_compiler("1.95.0"), compiler.resolve())
            with self.assertRaisesRegex(AssertionError, "put the pinned toolchain bin first"):
                self.pinned_compiler("0.0.0")

    def test_invalid_profile_selections_fail_even_with_fixtures(self):
        pin = tomlmini.load(ROOT / "rust-toolchain.toml")["toolchain"]["channel"]
        compiler = self.pinned_compiler(pin)
        code, out, _, _ = common.run([str(compiler), "--version"], cwd=ROOT, timeout=10)
        self.assertEqual(code, 0, "pinned rustc version probe failed (124 means timeout)")
        self.assertEqual(out.decode().split()[1], pin)
        package = self.manifest["package"]
        edition = self.workspace["package"]["edition"] if package.get("edition.workspace") else package["edition"]
        unexpected_cfgs = self.workspace["lints"]["rust"]["unexpected_cfgs"]
        flags = ["--" + unexpected_cfgs["level"], "unexpected_cfgs"]
        for check_cfg in unexpected_cfgs["check-cfg"]:
            flags += ["--check-cfg", check_cfg]
        for lint, level in sorted(self.workspace["lints"]["clippy"].items()):
            flags += ["--" + level, "clippy::" + lint]
        cases = (
            (["test-fixtures"], b"select exactly one wire profile"),
            (["v2-dev-2", "v2-dev-2-proto", "test-fixtures"],
             b"wire profiles v2-dev-2 and v2-dev-2-proto are mutually exclusive"),
        )
        for selected, diagnostic in cases:
            with tempfile.TemporaryDirectory() as folder:
                cfgs = []
                for feature in self.feature_cfgs(self.features, selected):
                    cfgs += ["--cfg", 'feature="%s"' % feature]
                # Cargo check's library mode: real source, inherited edition and
                # lints, identical feature cfgs, no cfg(test), metadata only.
                # Codegen/debug/incremental flags cannot affect these cfg guards.
                err = self.run_build(
                    [str(compiler), "--crate-name", package["name"].replace("-", "_"),
                     "--edition=" + edition, "--crate-type", "lib", "--emit=metadata",
                     "--out-dir", folder] + flags + cfgs + [str(ROOT / "core/wire/src/lib.rs")],
                    ROOT, {}, expected=1, timeout=10)
                self.assertIn(diagnostic, err)


class ProfileBuildTimeout(unittest.TestCase):
    def test_timeout_reports_failure_and_reaps_pipe_holding_child(self):
        root = Path(helpers.tmpdir(self))
        pidfile = root / "child"
        # Model Cargo's compiler child inheriting stdout/stderr. A direct-process
        # kill can leave communicate() waiting on these pipes indefinitely.
        code = ("import subprocess,sys,time,signal; "
                "p=subprocess.Popen([sys.executable,'-c','import time; time.sleep(60)']); "
                "open(sys.argv[1],'w').write(str(p.pid)); "
                "signal.signal(signal.SIGTERM,lambda *a: (p.wait(),sys.exit(0))); time.sleep(60)")
        case = ProfileBuildSelection()
        with self.assertRaisesRegex(AssertionError, "profile build timed out after 1s"):
            case.run_build([sys.executable, '-c', code, str(pidfile)], root, {}, 0, 1)
        child = int(pidfile.read_text())
        with self.assertRaises(ProcessLookupError):
            os.kill(child, 0)

    def test_build_timeout_has_a_parseable_failing_status(self):
        output = io.StringIO()
        suite = unittest.TestSuite([ProfileBuildSelection(
            'test_invalid_profile_selections_fail_even_with_fixtures')])
        pin = tomlmini.load(ROOT / 'rust-toolchain.toml')['toolchain']['channel']
        responses = [(0, ('rustc ' + pin + ' (test)\n').encode(), b'', 0),
                     (124, b'', b'[timeout]', 10)]
        with mock.patch.object(common, 'run', side_effect=responses):
            result = unittest.TextTestRunner(stream=output, verbosity=2).run(suite)
        self.assertFalse(result.wasSuccessful())
        self.assertIn('profile build timed out after 10s:', output.getvalue())
        _, counts, problems = testsrun.parse_unittest(output.getvalue(), 'machinery')
        self.assertEqual(problems, [])
        self.assertEqual(counts['failed'], 1)
