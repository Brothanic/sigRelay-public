"""SDK pins fail closed without requiring Flutter, Dart, downloads or installs."""

import json
import os
import unittest
from unittest import mock

import helpers
from lib import checkrun, common, flutter, reviews

PIN = '''[flutter]
version = "3.41.6"
dart_version = "3.11.4"
framework_revision = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
engine_revision = "cccccccccccccccccccccccccccccccccccccccc"
linux_sha256 = "%s"
''' % ("a" * 64)


class FlutterPinTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.tmpdir(self)
        self.pinfile = helpers.write(self.root, "gates/toolchains.toml", PIN)
        patch = mock.patch.object(common, "GATES", os.path.join(self.root, "gates"))
        patch.start()
        self.addCleanup(patch.stop)
        projects = mock.patch.object(flutter.sources.Source, "paths", return_value=["sample/pubspec.yaml"])
        projects.start()
        self.addCleanup(projects.stop)
        self.sdk = {"frameworkVersion": "3.41.6", "dartSdkVersion": "3.11.4", "channel": "stable",
                    "frameworkRevision": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "engineRevision": "cccccccccccccccccccccccccccccccccccccccc", "flutterRoot": "/synthetic/sdk"}

    def check(self, sdk=None, flutter_exit=0, dart_exit=0, dart=None, stderr=False):
        payload = json.dumps(self.sdk if sdk is None else sdk).encode()
        dart = b"Dart SDK version: 3.11.4 (stable) on test-platform\n" if dart is None else dart

        def run(cmd, **kwargs):
            if cmd == ["flutter", "--version", "--machine"]:
                return flutter_exit, payload, b"untrusted-output", 0.1
            if cmd == ["dart", "--version"]:
                return dart_exit, b"" if stderr else dart, dart if stderr else b"", 0.1
            if cmd[0] == "git":
                return 0, b"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", b"", 0.1
            raise AssertionError("unexpected command")
        with mock.patch.object(common, "run", side_effect=run):
            return flutter.toolchain()

    def test_no_projects_need_no_pin_or_sdk(self):
        os.remove(self.pinfile)
        with mock.patch.object(flutter.sources.Source, "paths", return_value=[]), \
                mock.patch.object(common, "run") as run:
            result = flutter.toolchain()
            run.assert_not_called()
        self.assertEqual(result.status, "pass")
        self.assertEqual(result.summary, "no Dart/Flutter projects in scope")

    def test_matching_flutter_and_dart_pass_and_record_versions(self):
        for stderr in (False, True):
            with self.subTest(stderr=stderr):
                result = self.check(stderr=stderr)
                self.assertEqual(result.name, "flutter:toolchain")
                self.assertEqual(result.status, "pass")
                self.assertEqual(result.details, {"pinned": "3.41.6", "dart_pinned": "3.11.4",
                                                  "flutter": "3.41.6", "bundled_dart": "3.11.4",
                                                  "stable": True, "dart": "3.11.4",
                                                  "flutter_exit_code": 0, "revision_exit_code": 0,
                                                  "dart_exit_code": 0, "framework_revision": "b" * 40,
                                                  "engine_revision": "c" * 40, "local_revision": "b" * 40})

    def test_different_flutter_or_bundled_dart_or_channel_fails(self):
        for field, value in (("frameworkVersion", "3.41.5"), ("dartSdkVersion", "3.11.3"),
                             ("channel", "beta")):
            with self.subTest(field=field):
                sdk = dict(self.sdk, **{field: value})
                result = self.check(sdk=sdk)
                self.assertEqual(result.status, "fail")
                self.assertIn("does not match pin", result.summary)

    def test_dart_on_path_must_match_even_with_correct_flutter(self):
        for version in (b"3.11.3 (stable)", b"3.11.4-1.0.dev", b"3.11.40 (stable)"):
            with self.subTest(version=version):
                result = self.check(dart=b"Dart SDK version: " + version)
                self.assertEqual(result.status, "fail")
                self.assertIn("Dart on PATH does not match pin", result.summary)

    def test_missing_flutter_fails_clearly(self):
        # Exercise common.run's real missing-executable path; never invokes a real SDK.
        with mock.patch.dict(os.environ, {"PATH": helpers.tmpdir(self)}):
            result = flutter.toolchain()
        self.assertEqual(result.status, "fail")
        self.assertIn("Flutter missing", result.summary)
        self.assertIn("3.41.6 stable", result.summary)

    def test_missing_dart_fails_clearly(self):
        result = self.check(dart_exit=127)
        self.assertEqual(result.status, "fail")
        self.assertIn("Dart missing", result.summary)

    def test_failed_or_timed_out_version_commands_fail(self):
        for tool in ("flutter", "dart"):
            for code in (1, 124):
                with self.subTest(tool=tool, code=code):
                    result = self.check(**{tool + "_exit": code})
                    self.assertEqual(result.status, "fail")
                    self.assertIn("exit %d" % code, result.summary)
                    self.assertNotIn("untrusted-output", json.dumps(result.as_dict()))

    def test_malformed_or_incomplete_flutter_output_fails_without_echo(self):
        for payload in (b"untrusted-output", b"[]", b"null", b"{}", b'{"frameworkVersion": null}'):
            with self.subTest(payload=payload):
                with mock.patch.object(common, "run", return_value=(0, payload, b"", 0.1)):
                    result = flutter.toolchain()
                self.assertEqual(result.status, "fail")
                self.assertNotIn("untrusted-output", json.dumps(result.as_dict()))

    def test_invalid_version_fields_are_not_echoed(self):
        for field in ("frameworkVersion", "dartSdkVersion", "channel"):
            with self.subTest(field=field):
                result = self.check(sdk=dict(self.sdk, **{field: "untrusted-output"}))
                self.assertEqual(result.status, "fail")
                self.assertNotIn("untrusted-output", json.dumps(result.as_dict()))
        result = self.check(dart=b"untrusted-output")
        self.assertEqual(result.status, "fail")
        self.assertNotIn("untrusted-output", json.dumps(result.as_dict()))

    def test_missing_pin_fails_before_running_tools(self):
        os.remove(self.pinfile)
        with mock.patch.object(common, "run") as run:
            result = flutter.toolchain()
            run.assert_not_called()
        self.assertEqual(result.status, "fail")
        self.assertIn("missing or invalid", result.summary)

    def test_inexact_or_invalid_pins_fail_before_running_tools(self):
        for pin in (PIN.replace('"3.41.6"', '"3.41.x"'), PIN.replace('"3.11.4"', '"any"'),
                    PIN.replace('"3.41.6"', 'true'), PIN.replace("a" * 64, "bad"),
                    PIN.replace('framework_revision', 'missing_revision'),
                    PIN.replace('engine_revision', 'missing_engine'), '[flutter]\nversion =', 'flutter = "3.41.6"', ''):
            with self.subTest(pin=pin):
                helpers.write(self.root, "gates/toolchains.toml", pin)
                with mock.patch.object(common, "run") as run:
                    result = flutter.toolchain()
                    run.assert_not_called()
                self.assertEqual(result.status, "fail")

    def test_fast_and_full_plans_execute_the_pin_check(self):
        # Selecting the named step also prevents an inert registration from passing.
        for tier in ("fast", "full"):
            with self.subTest(tier=tier):
                steps = dict(checkrun.plan(tier, False, None))
                with mock.patch.object(flutter, "toolchain", return_value="checked") as check:
                    self.assertEqual(steps["flutter-toolchain"]({}), "checked")
                    check.assert_called_once_with()
        self.assertNotIn("flutter-toolchain", dict(checkrun.plan("long", False, None)))

    def test_pin_file_requires_cross_family_review(self):
        with open(os.path.join(helpers.REPO, "gates/review-paths.txt"), encoding="utf-8") as handle:
            patterns = [line.split("#", 1)[0].strip() for line in handle if line.split("#", 1)[0].strip()]
        self.assertTrue(reviews.sensitive(["gates/toolchains.toml"], patterns))


class FlutterProjectDetectionTests(unittest.TestCase):
    def test_real_git_tree_project_scope(self):
        # No SDK or pin: any in-scope project must fail closed before running tools.
        cases = (("empty", None, False), ("tracked", "app/pubspec.yaml", True),
                 ("untracked", "packages/sample/pubspec.yaml", True),
                 ("ignored", "ignored/pubspec.yaml", False),
                 ("tracked_ignored", "ignored/pubspec.yaml", True),
                 ("deleted", "app/pubspec.yaml", False),
                 ("lookalike", "app/pubspec.yaml.bak", False))
        for state, rel, detected in cases:
            with self.subTest(state=state):
                root = helpers.scratch_repo(self)
                helpers.write(root, ".gitignore", "ignored/\n")
                if rel:
                    helpers.write(root, rel, "name: sample\n")
                if state in ("tracked", "tracked_ignored", "deleted"):
                    helpers.git(root, "add", "-f", rel)
                if state == "deleted":
                    os.remove(os.path.join(root, rel))
                with mock.patch.object(common, "ROOT", root), \
                        mock.patch.object(common, "GATES", os.path.join(root, "gates")), \
                        mock.patch.object(flutter, "load_pin", wraps=flutter.load_pin) as pin:
                    result = flutter.toolchain()
                self.assertEqual(result.status, "fail" if detected else "pass")
                self.assertEqual(pin.call_count, int(detected))
                self.assertEqual(result.summary, "gates/toolchains.toml missing or invalid" if detected
                                 else "no Dart/Flutter projects in scope")


if __name__ == "__main__":
    unittest.main()
