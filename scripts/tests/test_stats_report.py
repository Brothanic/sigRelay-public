"""Stats file/test categories share the gate's test-path classification."""

from pathlib import Path
import unittest
from unittest import mock

import helpers
import stats_report
from lib import sizes


class StatsTestClassificationTests(unittest.TestCase):
    def test_test_counts_and_categories_match_size_gate(self):
        paths = ["src/tests.rs", "src/parser_tests.rs", "src/parser_test.rs",
                 "tests/roundtrip.rs", "test/check.rs", "src/parser.rs",
                 "src/contests.rs", "src/parser_tests.rs.bak", "src/test_helpers.rs",
                 "scripts/tests/test_gate.py", "lib/widget_test.dart", "ui/widget.test.ts",
                 "web/widget_test.mjs", "pkg/client_test.go", "src/client.spec.js"]
        root = Path(helpers.tmpdir(self))
        for rel in paths:
            helpers.write(str(root), rel, "sample\n")
        expected = sorted(p for p in paths if sizes.is_test_path(p))
        with mock.patch.object(stats_report, "REPO_ROOT", root):
            result = stats_report.collect_tests([root / p for p in paths])
            categories = stats_report.collect_file_categories([root / p for p in paths])
        self.assertEqual(result["files"], expected)
        self.assertEqual(result["count"], len(expected))
        self.assertEqual(result["by_kind"]["rust"], 5)
        self.assertEqual(categories["categories"]["tests"]["files"], len(expected))
        self.assertEqual(categories["categories"]["source"]["files"], len(paths) - len(expected))
        for rel in paths:
            with self.subTest(path=rel):
                self.assertEqual(stats_report.classify_file(rel) == "tests", sizes.is_test_path(rel))

    def test_counts_exclude_noncode_and_size_exemptions(self):
        root = Path(helpers.tmpdir(self))
        files = {"tests/test_check.py": b"pass\n", "tests/runner": b"#!/bin/sh\ntrue\n",
                 "tests/README.md": b"docs\n", "tests/example.priv": b"public fixture\n",
                 "tests/example.pub": b"public fixture\n", "tests/fixture.txt": b"fixture\n",
                 "tests/no_extension": b"fixture\n", "core/third_party/tests/check.rs": b"// vendor\n",
                 "generated/tests/check.py": b"pass\n"}
        for rel, data in files.items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        helpers.write(str(root), "gates/size-exempt.toml",
                      '[[exempt]]\npath = "core/third_party/"\nreason = "vendor"\n'
                      '[[generated]]\npath = "generated/"\ngenerator = "fixture"\n')
        with mock.patch.object(stats_report, "REPO_ROOT", root), \
                mock.patch.object(sizes.common, "GATES", str(root / "gates")):
            result = stats_report.collect_tests([root / p for p in files])
        self.assertEqual(result["files"], ["tests/runner", "tests/test_check.py"])
        self.assertEqual(result["count"], 2)
        self.assertEqual(sum(result["by_kind"].values()), 2)


if __name__ == "__main__":
    unittest.main()
