"""G-1: osv-scanner fails closed on absent, empty, partial or erroring scans (no network)."""

import json
import os
import unittest

import helpers
from lib import common, osv

LOCKS = ["a/Cargo.lock", "b/pubspec.lock"]


def scanned(root, counts):
    return "".join("Scanned %s file and found %d packages\n" % (os.path.join(root, p), n) for p, n in counts.items())


def report(root, per_lock, vulns=()):
    results = []
    for path, n in per_lock.items():
        packages = [{"package": {"name": "p%d" % i, "version": "1.0.%d" % i, "ecosystem": "crates.io"}}
                    for i in range(n)]
        for pkg in packages:
            if pkg["package"]["name"] in vulns:
                pkg["vulnerabilities"] = [{"id": "TEST-0001"}]
        results.append({"source": {"path": os.path.join(root, path), "type": "lockfile"}, "packages": packages})
    return {"results": results}


class OsvEvaluateTests(unittest.TestCase):
    def setUp(self):
        self.root = os.path.realpath(helpers.tmpdir(self))
        self.report = os.path.join(self.root, "osv.json")
        self.full = {"a/Cargo.lock": 3, "b/pubspec.lock": 2}

    def write(self, data):
        with open(self.report, "w", encoding="utf-8") as handle:
            json.dump(data, handle)

    def evaluate(self, code, stderr):
        return osv.evaluate(code, self.report, stderr, LOCKS, self.root)

    def test_complete_clean_scan_passes_with_coverage_recorded(self):
        self.write(report(self.root, self.full))
        status, summary, details = self.evaluate(0, scanned(self.root, self.full))
        self.assertEqual(status, "pass", summary)
        self.assertEqual(details["reported_packages"], self.full)

    def test_missing_report_fails_even_with_exit_zero(self):
        status, summary, _ = self.evaluate(0, scanned(self.root, self.full))
        self.assertEqual(status, "fail")
        self.assertIn("no report", summary)

    def test_zero_package_scan_fails(self):
        self.write({"results": []})
        status, summary, _ = self.evaluate(0, "")
        self.assertEqual(status, "fail")
        self.assertIn("no package coverage for a/Cargo.lock", summary)

    def test_partial_lockfile_coverage_fails(self):
        self.write(report(self.root, {"a/Cargo.lock": 3}))
        status, summary, _ = self.evaluate(0, scanned(self.root, {"a/Cargo.lock": 3}))
        self.assertEqual(status, "fail")
        self.assertIn("no package coverage for b/pubspec.lock", summary)

    def test_network_error_with_a_full_package_report_fails(self):
        # osv-scanner 2.7 writes all packages, without vulnerabilities, when the query fails.
        self.write(report(self.root, self.full))
        stderr = scanned(self.root, self.full) + "Error during extraction: request failed: dial tcp: refused\n"
        for code in (0, 1, 127):
            status, summary, details = self.evaluate(code, stderr)
            self.assertEqual(status, "fail", code)
            self.assertEqual(details["unexpected_diagnostic_lines"], 1)
            self.assertNotIn("dial tcp", json.dumps(details))

    def test_vulnerabilities_fail_and_exit_must_match(self):
        self.write(report(self.root, self.full, vulns=("p0",)))
        status, summary, details = self.evaluate(1, scanned(self.root, self.full))
        self.assertEqual(status, "fail")
        self.assertEqual(len(details["vulnerabilities"]), 2)
        self.assertIn("known vulnerabilities", summary)
        status, summary, _ = self.evaluate(0, scanned(self.root, self.full))
        self.assertIn("does not match its report", summary)

    def test_stale_report_is_removed_before_the_run(self):
        self.write(report(self.root, self.full))
        original = common.run
        common.run = lambda *a, **k: (0, b"", scanned(self.root, self.full).encode(), 0.1)
        try:
            result = osv.osv(LOCKS, self.report, root=self.root)
        finally:
            common.run = original
        self.assertEqual(result.status, "fail")
        self.assertIn("no report", result.summary)


if __name__ == "__main__":
    unittest.main()
