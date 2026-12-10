"""G-14: forbidden committed artifacts. Empty synthetic files only; `.env*` files are
judged by name and never read."""

import os
import unittest
from unittest import mock

import helpers
from lib import pathpolicy, secrets, sources
from test_secrets import synthetic_token

POLICY = helpers.read(os.path.join(helpers.REPO, "gates", "path-policy.toml"))


def stage_policy(root):
    helpers.write(root, "gates/path-policy.toml", POLICY)
    helpers.write(root, "gates/path-debt.txt", "# no debt\n")
    helpers.git(root, "add", "gates/path-policy.toml", "gates/path-debt.txt")


class NoReadSource(object):
    """A source whose files must not be opened (records which ones were asked for)."""
    mode = "fake"

    def __init__(self, heads=None):
        self.asked, self.heads = [], heads or {}

    def read_many(self, paths):
        for path in paths:
            self.asked.append(path)
            yield path, self.heads.get(path, b"")


class DescriptorReadTests(unittest.TestCase):
    def test_source_reads_regular_content_and_rejects_fifo_or_parent_symlink(self):
        root = os.path.realpath(helpers.tmpdir(self))
        helpers.write(root, "regular/value", "abcdef")
        os.symlink("regular", os.path.join(root, "alias"))
        os.mkfifo(os.path.join(root, "fifo"))
        source = sources.Source("tree", root=root)
        self.assertEqual(source.read("regular/value"), b"abcdef")
        self.assertEqual(source.read_tree("regular/value", 3, prefix=True), b"abc")
        self.assertIsNone(source.read("alias/value"))
        self.assertIsNone(source.read("fifo"))
        with self.assertRaises(sources.fileio.TooLarge):
            source.read_tree("regular/value", 3)

    def test_directory_descriptor_survives_path_replacement(self):
        root = os.path.realpath(helpers.tmpdir(self))
        helpers.write(root, "record/value", "original")
        with sources.fileio.directory(root, "record") as pinned:
            os.rename(os.path.join(root, "record"), os.path.join(root, "old"))
            helpers.write(root, "record/value", "replacement")
            self.assertEqual(sources.fileio.read(pinned, "value", 32), b"original")


class PathPolicyTests(unittest.TestCase):
    def setUp(self):
        self.policy = pathpolicy.load_policy(POLICY)

    def reasons(self, paths, debt=(), heads=None):
        source = NoReadSource(heads)
        found = dict(pathpolicy.violations(source, paths, self.policy, set(debt)))
        return found, source.asked

    def test_forbidden_names(self):
        found, asked = self.reasons([".env", "app/.env.local", "x/app.apk", "y/win.exe", "a/build/out.txt",
                                     "evidence/run.bin", "b/Q.app/Contents/MacOS/Q", "lib/libx.so"])
        self.assertEqual(len(found), 8, found)
        self.assertEqual(asked, [])  # decided by name: nothing read, .env files included

    def test_released_vectors_allowed_and_listed_debt_skipped(self):
        found, asked = self.reasons(["test-vectors/v1/a.bin", "old/evidence/a.bin", "src/main.rs"],
                                    debt=["old/evidence/a.bin"])
        self.assertEqual(found, {})
        self.assertEqual(asked, ["src/main.rs", "test-vectors/v1/a.bin"])

    def test_reviewed_allowed_path(self):
        self.policy = pathpolicy.load_policy(POLICY + '\n[[allowed]]\npath = "synthetic/tool.jar"\n'
                                             'reason = "reviewed synthetic build tool"\n')
        found, _ = self.reasons(["synthetic/tool.jar", "other/x.jar"])
        self.assertEqual(list(found), ["other/x.jar"])

    def test_repository_policy_has_no_jar_exception(self):
        found, asked = self.reasons(["android/gradle/wrapper/gradle-wrapper.jar"])
        self.assertEqual(len(found), 1)
        self.assertEqual(asked, [])

    def test_executable_magic_without_a_telling_name(self):
        found, _ = self.reasons(["tools/bin/runner"], heads={"tools/bin/runner": b"\x7fELF"})
        self.assertEqual(found, {"tools/bin/runner": "executable binary (magic bytes)"})

    def test_windows_executable_magic_without_an_extension(self):
        path = "tools/runner"
        found, _ = self.reasons([path], heads={path: b"MZ\x90\x00"})
        self.assertEqual(found, {path: "executable binary (magic bytes)"})

    def test_archive_headers_refused_in_tree_and_index(self):
        root = helpers.scratch_repo(self)
        stage_policy(root)
        token = ("gh" + "p_" + synthetic_token(36)).encode()
        for name, header in (("zip.txt", b"PK\x03\x04"), ("gzip.txt", b"\x1f\x8b\x08\x00")):
            with open(os.path.join(root, name), "wb") as handle:
                handle.write(header + b"\nvalue = " + token + b"\n")
        helpers.git(root, "add", "zip.txt", "gzip.txt")
        for mode in ("tree", "index"):
            with self.subTest(mode=mode):
                result = pathpolicy.check(sources.Source(mode, root))
                self.assertEqual(result.status, "fail")
                self.assertEqual(result.details["problem_count"], 2)

    def test_fast_and_full_use_staged_archive_bytes(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        stage_policy(root)
        path = helpers.write(root, "archive.txt", "synthetic")
        with open(path, "wb") as handle:
            handle.write(b"PK\x03\x04\nsynthetic\n")
        helpers.git(root, "add", "archive.txt")
        helpers.write(root, "archive.txt", "clean working tree bytes")
        code, out = helpers.run_py(self, root, '''
from lib import checkrun
for tier in ("fast", "full"):
    check = dict(checkrun.plan(tier, False, None))["path-policy:staged"]
    assert check({}).status == "fail"
''')
        self.assertEqual(code, 0, out)

    def test_known_archive_path_cannot_admit_changed_bytes(self):
        root = helpers.scratch_repo(self)
        stage_policy(root)
        path, = self.policy["archives"]
        helpers.write(root, path, "changed bytes")
        helpers.git(root, "add", path)
        for mode in ("tree", "index"):
            result = pathpolicy.check(sources.Source(mode, root))
            self.assertEqual(result.status, "fail")
            self.assertEqual(result.details["problem_count"], 1)

    def test_debt_list_format_and_transition(self):
        text = "# c\nold/evidence/\n  a.bin\n  b.bin\n"
        self.assertEqual(pathpolicy.load_debt(text), {"old/evidence/a.bin", "old/evidence/b.bin"})
        self.assertEqual(pathpolicy.debt_transition(text, "old/evidence/\n  a.bin\n"), [])
        self.assertEqual(pathpolicy.debt_transition(text, text + "new/\n  c.bin\n"), ["path debt added: new/c.bin"])

    def test_tree_check_with_empty_files_and_stale_debt(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        for rel in ("src/ok.txt", "evidence/new.bin", ".env.example"):
            helpers.write(root, rel, "")
        helpers.write(root, "gates/path-debt.txt", "gone/\n  old.bin\n")
        code, out = helpers.run_py(self, root, "from lib import pathpolicy, sources\n"
                                               "r = pathpolicy.check(sources.Source('tree'))\n"
                                               "print(r.status); print('\\n'.join(r.details['problems']))\n")
        self.assertIn("fail", out)
        self.assertIn("evidence/new.bin: generated .bin evidence", out)
        self.assertIn(".env.example: .env file", out)
        self.assertIn("listed debt no longer exists", out)
        self.assertNotIn("src/ok.txt", out)

    def test_scanner_refuses_protected_names_and_links_before_loading_scanner_config(self):
        root = helpers.scratch_repo(self)
        blob = helpers.git(root, "hash-object", "-w", "--stdin")
        helpers.git(root, "update-index", "--add", "--cacheinfo", "100644," + blob + ",.ENV.local")
        helpers.git(root, "update-index", "--add", "--cacheinfo", "120000," + blob + ",tracked-link")
        with mock.patch.object(secrets, "_scanner_config") as scanner_config:
            result = secrets.scan("staged", os.path.join(root, "report.json"), root=root)
        scanner_config.assert_not_called()
        self.assertEqual(result.status, "fail")
        self.assertTrue(any(".ENV.local" in p for p in result.details["problems"]))
        self.assertTrue(any("tracked-link" in p for p in result.details["problems"]))

    def test_checkout_aliases_and_build_directory_aliases_are_refused(self):
        self.assertTrue(pathpolicy.collisions(["docs/Café/a", "docs/Cafe\u0301/b"]))
        self.assertTrue(pathpolicy.collisions(["docs/Entry", "docs/entry/b"]))
        self.assertTrue(pathpolicy.path_reason("app/BUILD/out.txt", self.policy))

    def test_repository_tree_has_no_unlisted_violation(self):
        result = pathpolicy.check(sources.Source("tree"))
        self.assertEqual(result.status, "pass", result.details.get("problems"))


if __name__ == "__main__":
    unittest.main()
