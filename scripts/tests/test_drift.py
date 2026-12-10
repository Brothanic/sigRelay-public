"""G-12 / R-5: npm/pub preflight catches missing resolution and changed sources; the frozen
operations fail closed when their tool is unavailable or when they change any copied
manifest or lockfile, even with exit 0 (no network used here)."""

import json
import os
import unittest
from unittest import mock

import helpers
from lib import common, deps, drift, pubspec

GO_ROW = {"path": "test-vectors/conformance/ed25519_parity/go_circl/go.mod", "drift": "go"}
NPM_ROW = {"path": "fixtures/npm/package-lock.json", "drift": "npm"}

MANIFEST = """name: app
dependencies:
  dep_git:
    git:
      url: https://example.invalid/new.git
      ref: main
  dep_path:
    path: ../lib
  args: ^2.7.0
"""
LOCK = """packages:
  args:
    dependency: "direct main"
    description:
      name: args
      url: "https://pub.dev"
    source: hosted
    version: "2.7.0"
  dep_git:
    dependency: "direct main"
    description:
      path: "."
      ref: main
      resolved-ref: "0123456789abcdef0123456789abcdef01234567"
      url: "https://example.invalid/old.git"
    source: git
    version: "1.0.0"
  dep_path:
    dependency: "direct main"
    description:
      path: "../lib"
      relative: true
    source: path
    version: "1.0.0"
"""


class PubPreflightTests(unittest.TestCase):
    def folder(self, manifest, lock):
        root = helpers.tmpdir(self)
        helpers.write(root, "pubspec.yaml", manifest)
        helpers.write(root, "pubspec.lock", lock)
        return root

    def test_changed_git_source_is_refused(self):
        problems = pubspec.preflight(self.folder(MANIFEST, LOCK))
        self.assertEqual(problems, ["dep_git: locked git source does not match pubspec.yaml"])
        fixed = LOCK.replace("old.git", "new.git")
        self.assertEqual(pubspec.preflight(self.folder(MANIFEST, fixed)), [])

    def test_changed_path_source_and_missing_resolution_are_refused(self):
        problems = pubspec.preflight(self.folder(MANIFEST.replace("../lib", "../other"),
                                                 LOCK.replace("old.git", "new.git")))
        self.assertIn("dep_path: locked path source does not match pubspec.yaml", problems)
        problems = pubspec.preflight(self.folder(MANIFEST + "  extra: ^1.0.0\n", LOCK.replace("old.git", "new.git")))
        self.assertIn("extra is in pubspec.yaml but not resolved in pubspec.lock", problems)


class NpmPreflightTests(unittest.TestCase):
    def folder(self, packages):
        root = helpers.tmpdir(self)
        helpers.write(root, "package.json", json.dumps({"dependencies": {"left-pad": "^1.3.0"}}))
        helpers.write(root, "package-lock.json", json.dumps({"lockfileVersion": 3, "packages": packages}))
        return root

    def test_root_entry_without_resolution_is_refused(self):
        problems = deps.npm_preflight(self.folder({"": {"dependencies": {"left-pad": "^1.3.0"}}}))
        self.assertIn("left-pad is declared but not resolved in package-lock.json", problems)

    def test_entry_without_integrity_is_refused(self):
        packages = {"": {"dependencies": {"left-pad": "^1.3.0"}},
                    "node_modules/left-pad": {"version": "1.3.0", "resolved": "https://registry.invalid/x.tgz"}}
        problems = deps.npm_preflight(self.folder(packages))
        self.assertEqual(problems, ["node_modules/left-pad has no pinned version, resolved URL and integrity"])
        packages["node_modules/left-pad"]["integrity"] = "sha512-x"
        self.assertEqual(deps.npm_preflight(self.folder(packages)), [])


class FrozenOperationTests(unittest.TestCase):
    def setUp(self):
        root = helpers.tmpdir(self)
        helpers.write(root, "fixtures/npm/package.json", '{"dependencies": {}}\n')
        helpers.write(root, "fixtures/npm/package-lock.json", '{"lockfileVersion": 3, "packages": {"": {}}}\n')
        for folder, manifest in (("dart", "name: sample\ndependencies: {}\n"),
                                 ("flutter", "name: sample\ndependencies:\n  flutter:\n    sdk: flutter\n")):
            helpers.write(root, "fixtures/" + folder + "/pubspec.yaml", manifest)
            helpers.write(root, "fixtures/" + folder + "/pubspec.lock", "packages: {}\n")
        helpers.write(root, os.path.dirname(GO_ROW["path"]) + "/go.mod", "module example.invalid/test\ngo 1.22\n")
        helpers.write(root, os.path.dirname(GO_ROW["path"]) + "/go.sum", "")
        patch = mock.patch.object(common, "ROOT", root)
        patch.start()
        self.addCleanup(patch.stop)

    def test_disposable_copy_is_removed_on_every_exit_path(self):
        # Simulate Go's read-only module cache directories, as well as resolver and
        # logging exceptions; cleanup must remove the whole copy on every path.
        for outcome in ("success", "exit", "drift", "exception", "raw-exception", "copy-exception"):
            with self.subTest(outcome=outcome):
                created = []
                original = drift.tempfile.TemporaryDirectory

                def tempdir(**kwargs):
                    tmp = original(**kwargs)
                    created.append(tmp.name)
                    return tmp

                def run(cmd, cwd=None, **kwargs):
                    cache = os.path.join(created[0], "cache", "gomod", "readonly")
                    helpers.write(cache, "module.txt", "cached module")
                    os.chmod(cache, 0o555)
                    if outcome == "exception":
                        raise RuntimeError("resolver exception")
                    if outcome == "drift":
                        helpers.write(cwd, "go.sum", "changed")
                    return (1 if outcome == "exit" else 0), b"", b"", 0.0

                raw = mock.Mock()
                if outcome == "raw-exception":
                    raw.save.side_effect = RuntimeError("raw log exception")
                with mock.patch.object(drift.tempfile, "TemporaryDirectory", side_effect=tempdir), \
                        mock.patch.object(common, "tool_version", return_value="test"), \
                        mock.patch.object(common, "run", side_effect=run), \
                        mock.patch.object(drift, "_copy", wraps=drift._copy) as copy:
                    if outcome == "copy-exception":
                        copy.side_effect = RuntimeError("copy exception")
                    if outcome in ("exception", "raw-exception", "copy-exception"):
                        with self.assertRaises(RuntimeError):
                            drift.frozen(GO_ROW, raw)
                    else:
                        problems, _ = drift.frozen(GO_ROW, raw)
                        self.assertEqual(bool(problems), outcome != "success")
                self.assertEqual(len(created), 1)
                self.assertFalse(os.path.exists(created[0]))

    def test_go_drift_version_probe_forces_local_toolchain(self):
        with mock.patch.object(common, "run", return_value=(0, b"", b"", 0.0)) as run:
            problems, _ = drift.frozen(GO_ROW)
        self.assertEqual(problems, [])
        probes = [call for call in run.call_args_list if call.args[0] == ["go", "version"]]
        self.assertEqual(len(probes), 1)
        self.assertEqual(probes[0].kwargs["env"], {"GOTOOLCHAIN": "local"})

    def test_unavailable_tool_fails_closed(self):
        saved = os.environ.get("PATH")
        os.environ["PATH"] = helpers.tmpdir(self)  # no npm, go, dart or flutter here
        try:
            for row in ({"path": "fixtures/npm/package-lock.json", "drift": "npm"},
                        {"path": "fixtures/dart/pubspec.lock", "drift": "pub"},
                        {"path": "fixtures/flutter/pubspec.lock", "drift": "pub"},
                        {"path": "test-vectors/conformance/ed25519_parity/go_circl/go.mod",
                         "drift": "go"}):
                problems, record = drift.frozen(row)
                self.assertTrue(problems and "tool unavailable" in problems[0], (row, problems))
        finally:
            os.environ["PATH"] = saved

    def frozen_with(self, row, effect):
        """drift.frozen with every tool simulated as exit 0; effect(argv, cwd) edits the copy."""
        saved = common.run

        def fake(cmd, cwd=None, **kwargs):
            if cmd[0] in ("npm", "go", "dart", "flutter") and len(cmd) > 1 and cmd[1] != "--version":
                effect(cmd, cwd)
            return 0, b"", b"", 0.0
        common.run = fake
        try:
            return drift.frozen(row)
        finally:
            common.run = saved

    def test_successful_go_commands_that_rewrite_go_sum_are_drift(self):
        """R-5: `go mod download` adding a checksum line in the copy is refused although all exit 0."""
        def add_checksum(cmd, cwd):
            if cmd[:3] == ["go", "mod", "download"]:
                with open(os.path.join(cwd, "go.sum"), "a") as handle:
                    handle.write("example.invalid/mod v1.0.0/go.mod h1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=\n")
        problems, record = self.frozen_with(GO_ROW, add_checksum)
        self.assertTrue(problems and "lockfile drift" in problems[0], problems)
        self.assertTrue(any(p.startswith("changed ") and p.endswith("go.sum") for p in
                            record["commands"][0]["inputs_changed"]), record)
        self.assertEqual(len(record["commands"]), 1)  # stops at the first drifting command

    def test_removed_or_added_manifest_is_drift_at_any_command(self):
        def remove_go_sum(cmd, cwd):
            if cmd[:3] == ["go", "mod", "verify"]:
                os.remove(os.path.join(cwd, "go.sum"))
        problems, record = self.frozen_with(GO_ROW, remove_go_sum)
        self.assertTrue(problems and "removed" in problems[0], problems)
        self.assertEqual(len(record["commands"]), 2)

        def add_work(cmd, cwd):
            if cmd[:2] == ["go", "list"]:
                helpers.write(cwd, "go.work", "go 1.22\n")
        problems, _ = self.frozen_with(GO_ROW, add_work)
        self.assertTrue(problems and "added" in problems[0], problems)

        def rewrite_lock(cmd, cwd):
            with open(os.path.join(cwd, "package-lock.json"), "a") as handle:
                handle.write("\n")
        problems, _ = self.frozen_with(NPM_ROW, rewrite_lock)
        self.assertTrue(problems and "lockfile drift" in problems[0], problems)

    def test_unchanged_inputs_with_other_outputs_pass(self):
        def install(cmd, cwd):
            helpers.write(cwd, "node_modules/.package-lock.json", "{}\n")
        problems, record = self.frozen_with(NPM_ROW, install)
        self.assertEqual(problems, [])
        self.assertIn("fixtures/npm/package-lock.json", record["inputs_sha384"])
        problems, record = self.frozen_with(GO_ROW, lambda cmd, cwd: None)
        self.assertEqual((problems, len(record["commands"])), ([], 3))

    def test_pub_copies_path_dependencies_and_rejects_changed_lock(self):
        helpers.write(common.ROOT, "fixtures/dart/pubspec.yaml", "name: sample\ndependencies:\n  dep:\n    path: ../dep\n")
        helpers.write(common.ROOT, "fixtures/dep/pubspec.yaml", "name: dep\n")
        helpers.write(common.ROOT, "fixtures/dep/pubspec.lock", "packages: {}\n")

        def rewrite_dependency(cmd, cwd):
            helpers.write(os.path.dirname(cwd), "dep/pubspec.lock", "packages: {}\n# changed\n")
        problems, record = self.frozen_with({"path": "fixtures/dart/pubspec.lock", "drift": "pub"},
                                            rewrite_dependency)
        self.assertTrue(problems and "lockfile drift" in problems[0], problems)
        self.assertIn("fixtures/dep/pubspec.lock", record["inputs_sha384"])
        self.assertEqual(record["operation"], "pub-dart")

    def test_unchanged_pub_inputs_pass_for_both_sdk_flavours(self):
        for folder in ("dart", "flutter"):
            with self.subTest(folder=folder):
                problems, record = self.frozen_with({"path": "fixtures/" + folder + "/pubspec.lock", "drift": "pub"},
                                                    lambda cmd, cwd: None)
                self.assertEqual(problems, [])
                self.assertEqual(record["operation"], "pub-" + folder)

    def test_no_drift_kind_skips_a_lockfile(self):
        original = deps.load
        deps.load = lambda: ([{"path": "x/go.mod", "drift": "none", "reason": "r"}], [])
        try:
            result = deps.drift(True)
        finally:
            deps.load = original
        self.assertEqual(result.status, "fail")

    def test_repository_lockfiles_all_have_a_frozen_operation(self):
        active, _ = deps.load()
        self.assertTrue(active)
        for row in active:
            self.assertIn(row["drift"], ("cargo", "npm", "pub", "go"), row["path"])


if __name__ == "__main__":
    unittest.main()
