"""G-9: records and console carry structured outcomes only. A synthetic marker in test
assertions, tool errors and exception messages reaches the raw log at most, never the
JSON record or the console. Assertions check absence only; the marker is never printed."""

import importlib.machinery
import json
import os
import secrets as pysecrets
import unittest
from unittest import mock

import helpers
from lib import common, deps, drift, osv, testsrun

MARKER_TEST = '''import os, unittest

class T(unittest.TestCase):
    def test_leaks(self):
        self.assertEqual(os.environ["SIGRELAY_MARKER"], "different")
'''


def marker():
    return "MARK" + pysecrets.token_hex(16)


class RedactionTests(unittest.TestCase):
    def setUp(self):
        self.marker = marker()
        self.raw = common.RawLogs(os.path.join(helpers.tmpdir(self), "raw"))

    def raw_text(self):
        out = ""
        for name in os.listdir(self.raw.folder):
            out += helpers.read(os.path.join(self.raw.folder, name))
        return out

    def assert_absent(self, obj):
        self.assertFalse(self.marker in json.dumps(obj, default=str), "marker leaked into the record")

    def test_assertion_output_stays_in_the_raw_log(self):
        folder = helpers.tmpdir(self)
        helpers.write(folder, "t/test_leak.py", MARKER_TEST)
        item = {"id": "leak", "tier": "fast", "kind": "python-unittest", "start": os.path.join(folder, "t"),
                "timeout": 60}
        os.environ["SIGRELAY_MARKER"] = self.marker
        try:
            run = testsrun.run_item(item, True, self.raw)
        finally:
            del os.environ["SIGRELAY_MARKER"]
        self.assertEqual(list(run["results"].values()), ["failed"])
        self.assert_absent(run)
        self.assertTrue(self.marker in self.raw_text(), "raw log should hold the full output")

    def test_tool_errors_stay_in_the_raw_log(self):
        original = common.run
        common.run = lambda *a, **k: (2, b"", ("fatal: https://user:%s@example.invalid/x" % self.marker).encode(), 0.0)
        try:
            results = [osv.osv(["a/Cargo.lock"], os.path.join(helpers.tmpdir(self), "o.json"), self.raw),
                       deps.cargo_deny(True, self.raw)]
            root = helpers.tmpdir(self)
            helpers.write(root, "fixtures/npm/package.json", "{}\n")
            helpers.write(root, "fixtures/npm/package-lock.json", "{}\n")
            with mock.patch.object(common, "ROOT", root):
                problems, record = drift.frozen({"path": "fixtures/npm/package-lock.json", "drift": "npm"}, self.raw)
        finally:
            common.run = original
        for result in results:
            self.assertEqual(result.status, "fail")
            self.assert_absent(result.as_dict())
        self.assert_absent([problems, record])
        self.assertTrue(problems)

    def test_crashing_check_message_stays_in_the_raw_log(self):
        loader = importlib.machinery.SourceFileLoader("scripts_check", os.path.join(helpers.REPO, "scripts", "check"))
        module = loader.load_module()
        secret = self.marker

        def crash(ctx):
            raise RuntimeError("cannot parse line: password = %s" % secret)
        record = {"checks": [], "source": None}
        ctx = {"raw": self.raw, "update": False, "init": False}
        import contextlib
        import io
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            ok, _, _ = module.run_steps([("demo", crash)], ctx, record)
        self.assertFalse(ok)
        self.assertFalse(secret in buf.getvalue(), "marker printed to the console")
        self.assert_absent(record)
        self.assertTrue(secret in self.raw_text())

    def test_git_errors_do_not_echo_git_output(self):
        with self.assertRaises(common.GitError) as ctx:
            common.git("cat-file", "-p", "refs/does-not-exist/" + self.marker)
        self.assertFalse(self.marker in str(ctx.exception))


if __name__ == "__main__":
    unittest.main()
