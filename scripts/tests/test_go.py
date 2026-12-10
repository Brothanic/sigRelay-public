"""Go pins fail closed in scope, without needing a Go installation in unit tests."""

import json
import os
import unittest
from unittest import mock

import helpers
from lib import checkrun, common, go

PIN = '''[go]
version = "1.27.1"
linux_sha256 = "%s"
''' % ("a" * 64)


class GoPinTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.tmpdir(self)
        self.pinfile = helpers.write(self.root, "gates/toolchains.toml", PIN)
        patch = mock.patch.object(common, "GATES", os.path.join(self.root, "gates"))
        patch.start()
        self.addCleanup(patch.stop)
        projects = mock.patch.object(go.sources.Source, "paths", return_value=["sample/go.mod"])
        projects.start()
        self.addCleanup(projects.stop)

    def check(self, output=b"go version go1.27.1 darwin/arm64\n", code=0):
        with mock.patch.object(common, "run", return_value=(code, output, b"untrusted-output", 0.1)) as run:
            result = go.toolchain()
            run.assert_called_once_with(["go", "version"], timeout=30,
                                        env={"GOTOOLCHAIN": "local", "GOENV": "off", "GOWORK": "off"})
        self.assertNotIn("untrusted-output", json.dumps(result.as_dict()))
        return result

    def test_no_modules_need_no_pin_or_go(self):
        os.remove(self.pinfile)
        for paths in ([], ["sample/go.sum", "sample/go.mod.backup", "go.mod/README.md"]):
            with self.subTest(paths=paths), mock.patch.object(go.sources.Source, "paths", return_value=paths), \
                    mock.patch.object(common, "run") as run:
                result = go.toolchain()
                run.assert_not_called()
                self.assertEqual(result.status, "pass")
                self.assertEqual(result.summary, "no Go modules in scope")

    def test_matching_release_passes_and_records_version(self):
        for platform in (b"darwin/arm64", b"linux/amd64", b"windows/386"):
            with self.subTest(platform=platform):
                result = self.check(b"go version go1.27.1 " + platform + b"\n")
                self.assertEqual(result.name, "go:toolchain")
                self.assertEqual(result.status, "pass")
                self.assertEqual(result.details, {"pinned": "1.27.1", "go": "1.27.1", "exit_code": 0})

    def test_different_patch_minor_or_prerelease_fails(self):
        for version in (b"1.26.0", b"1.27.0", b"1.27.2", b"1.27.10", b"1.27.1rc1", b"1.28rc1"):
            with self.subTest(version=version):
                result = self.check(b"go version go" + version + b" linux/amd64\n")
                self.assertEqual(result.status, "fail")
                self.assertIn("does not match pin", result.summary)

    def test_missing_go_fails_clearly(self):
        with mock.patch.dict(os.environ, {"PATH": helpers.tmpdir(self)}):
            result = go.toolchain()
        self.assertEqual(result.status, "fail")
        self.assertIn("Go missing", result.summary)
        self.assertIn("1.27.1", result.summary)

    def test_failed_or_timed_out_version_commands_fail(self):
        for code in (1, 124, 127, -9):
            with self.subTest(code=code):
                self.assertEqual(self.check(code=code).status, "fail")

    def test_malformed_development_or_extra_output_fails_without_echo(self):
        for payload in (b"", b"untrusted-output", b"go version devel go1.27.1 linux/amd64",
                        b"go version go1.27.1", b"go version go1.27.1 linux/amd64\nuntrusted-output"):
            with self.subTest(payload=payload):
                self.assertEqual(self.check(payload).status, "fail")

    def test_missing_pin_fails_before_running_go(self):
        os.remove(self.pinfile)
        with mock.patch.object(common, "run") as run:
            result = go.toolchain()
            run.assert_not_called()
        self.assertEqual(result.status, "fail")
        self.assertIn("missing or invalid", result.summary)

    def test_invalid_or_inexact_pins_fail_before_running_go(self):
        for pin in (PIN.replace('"1.27.1"', '"1.27.x"'), PIN.replace('"1.27.1"', '"1.27.1rc1"'),
                    PIN.replace('"1.27.1"', 'true'), PIN.replace("a" * 64, "bad"),
                    '[go]\nversion =', 'go = "1.27.1"', ''):
            with self.subTest(pin=pin):
                helpers.write(self.root, "gates/toolchains.toml", pin)
                with mock.patch.object(common, "run") as run:
                    result = go.toolchain()
                    run.assert_not_called()
                self.assertEqual(result.status, "fail")

    def test_fast_and_full_plans_execute_go_check(self):
        for tier in ("fast", "full"):
            with self.subTest(tier=tier), mock.patch.object(go, "toolchain", return_value="checked") as check:
                self.assertEqual(dict(checkrun.plan(tier, False, None))["go-toolchain"]({}), "checked")
                check.assert_called_once_with()
        self.assertNotIn("go-toolchain", dict(checkrun.plan("long", False, None)))


if __name__ == "__main__":
    unittest.main()
