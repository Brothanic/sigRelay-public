"""GATE-COVERAGE r2 (review GC-01): the vector wiring regression fails when its check module stops running.

Each case copies the gate tree (scripts/, gates/ and every Python file) into a scratch Git repository, changes one
thing, and runs the registry test there by its id. In round 1 the registry searched the raw text of every Python file
below each unittest start, so it still passed with test_v2_vectors.py renamed out of discovery, excluded from its
item, or only mentioned in a comment or a docstring.
"""
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import unittest

import helpers
from lib import common

ROOT = Path(__file__).resolve().parents[2]
REGISTRY = "test_codec_vectors.CodecVectors.test_every_tracked_check_mode_generator_is_run_by_a_gate_test"
V2 = ("test-vectors/v2_dev_2/check_coverage.py", "test-vectors/v2_dev_2/kdf.py")


class VectorRegistryRegression(unittest.TestCase):
    def scratch(self):
        root = Path(helpers.tmpdir(self))
        listed = common.git("ls-files", "-z", "--cached", "--others", "--exclude-standard", cwd=str(ROOT)).split("\0")
        for rel in sorted(set(p for p in listed if p and (p.startswith(("scripts/", "gates/")) or p.endswith(".py")))):
            if (ROOT / rel).is_file():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(str(ROOT / rel), str(root / rel))
        helpers.git(str(root), "init", "-q")
        helpers.git(str(root), "add", "-A")
        return root

    def registry(self, root):
        result = subprocess.run([sys.executable, "-B", "-m", "unittest", REGISTRY], cwd=str(root / "scripts/tests"),
                                capture_output=True, timeout=600)
        return result.returncode, (result.stdout + result.stderr).decode(errors="replace")

    def test_the_unchanged_scratch_copy_passes(self):
        code, output = self.registry(self.scratch())
        self.assertEqual(code, 0, output[-3000:])

    def assert_v2_unrun(self, root):
        code, output = self.registry(root)
        self.assertNotEqual(code, 0, output[-3000:])
        for path in V2:
            self.assertIn(path, output)

    def test_a_check_module_outside_discovery_fails(self):
        root = self.scratch()
        tests = root / "scripts/tests"
        (tests / "test_v2_vectors.py").rename(tests / "v2_vectors_undiscovered.py")
        self.assert_v2_unrun(root)

    def test_a_check_module_excluded_from_its_item_fails(self):
        root = self.scratch()
        tiers = root / "gates/tiers.toml"
        text = tiers.read_text(encoding="utf-8")
        tables = re.split(r'(?m)(?=^[ \t]*\[\[test\]\])', text)
        primary = [i for i, table in enumerate(tables)
                   if re.search(r'(?m)^[ \t]*id[ \t]*=[ \t]*"machinery"[ \t]*(?:#.*)?$', table)]
        self.assertEqual(len(primary), 1)
        index = primary[0]
        tables[index], replaced = re.subn(r'(?m)^([ \t]*exclude[ \t]*=[ \t]*\[)',
                                          r'\1"test_v2_vectors.", ', tables[index])
        self.assertEqual(replaced, 1)
        tiers.write_text("".join(tables), encoding="utf-8")
        self.assert_v2_unrun(root)

    def test_a_comment_or_docstring_mention_does_not_count(self):
        root = self.scratch()
        tests = root / "scripts/tests"
        (tests / "test_v2_vectors.py").rename(tests / "v2_vectors_undiscovered.py")
        with (tests / "test_codec_vectors.py").open("a", encoding="utf-8") as handle:
            handle.write("\n    def test_mentions_only(self):\n        \"\"\"%s\"\"\"\n        # %s\n" % V2)
        self.assert_v2_unrun(root)


# GATE-COVERAGE r3 (independent reviewer r2 GC-01): a discovered check that unittest skips must fail the gate, not just the registry.
V2_REQUIRED = ("test_v2_vectors.V2DevVectors.test_kdf_vectors_match_the_independent_generator",
               "test_v2_vectors.V2DevVectors.test_manifest_rule_citations_and_catalogue_mapping_check",
               "test_v2_vectors.V2DevVectors.test_hpke_aad_vectors_match_the_independent_generator")
V2_INPUTS = ("test-vectors/v2_dev_2/", "spec/v2.md", "docs/regression-catalogue.json")
# The isolated probe preserves the configured item id and start for run_item and item_problems.
# Its scratch tree omits dependencies needed to discover unrelated machinery modules.
GATE_RUN = r"""
import json, sys
sys.path.insert(0, "scripts")
from lib import testcheck, testsrun
item = dict(next(i for i in testsrun.load_items() if i["id"] == "machinery"), workers=1, include=sys.argv[1:], exclude=[])
run = testsrun.run_item(item, True)
print(json.dumps({"exit": run["exit_code"], "results": run["results"],
                  "problems": testcheck.item_problems(item, run, set())}))
"""


class SkippedCheckRegression(unittest.TestCase):
    def gate_tree(self, drift, skip):
        root = Path(helpers.tmpdir(self))
        listed = common.git("ls-files", "-z", "--cached", "--others", "--exclude-standard", cwd=str(ROOT)).split("\0")
        for rel in sorted(p for p in listed if p.startswith(("scripts/", "gates/") + V2_INPUTS)):
            if (ROOT / rel).is_file():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(str(ROOT / rel), str(root / rel))
        if drift:  # one hex digit of the first okm_hex, as in the reviewer's probe
            tsv = root / "test-vectors/v2_dev_2/kdf.tsv"
            lines = tsv.read_bytes().split(b"\n")
            row = lines[1].split(b"\t")
            row[6] = row[6][:-1] + (b"0" if row[6][-1:] != b"0" else b"1")
            tsv.write_bytes(b"\n".join([lines[0], b"\t".join(row)] + lines[2:]))
        if skip:  # a unittest quarantine of the whole vector class
            module = root / "scripts/tests/test_v2_vectors.py"
            text = module.read_text(encoding="utf-8")
            self.assertEqual(text.count("\nclass V2DevVectors("), 1)
            module.write_text(text.replace("\nclass V2DevVectors(", "\n@unittest.skip(\"quarantined\")\nclass V2DevVectors("),
                              encoding="utf-8")
        return root

    def gate(self, root):
        result = subprocess.run([sys.executable, "-B", "-c", GATE_RUN, *V2_REQUIRED], cwd=str(root),
                                capture_output=True, timeout=600)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace")[-3000:])
        out = json.loads(result.stdout.decode().splitlines()[-1])
        out["v2"] = sorted(p for p in out["problems"] if "test_v2_vectors" in p)
        out["v2_results"] = {k: v for k, v in out["results"].items() if "test_v2_vectors" in k}
        return out

    def test_a_skipped_vector_check_on_a_drifted_corpus_fails_machinery(self):
        """The reviewer's probe: kdf.tsv drifted and the vector class skipped. The direct check rejects the drift and
        the runner alone exits 0 with the checks skipped; the gate verdict must refuse the item. Red on accf4bd8."""
        root = self.gate_tree(drift=True, skip=True)
        direct = subprocess.run([sys.executable, "-I", "-B", "test-vectors/v2_dev_2/kdf.py", "--check"], cwd=str(root),
                                capture_output=True, timeout=60)
        self.assertEqual(direct.returncode, 1)  # the drift is real
        out = self.gate(root)
        self.assertEqual(out["exit"], 0)  # the runner reports success
        self.assertEqual(out["v2_results"], {"machinery::" + t: "ignored" for t in V2_REQUIRED})
        self.assertEqual(out["v2"], sorted("machinery: required check machinery::%s was skipped" % t for t in V2_REQUIRED))

    def test_controls_a_failing_check_fails_and_a_clean_run_passes(self):
        out = self.gate(self.gate_tree(drift=True, skip=False))
        self.assertIn("machinery: required check machinery::%s failed" % V2_REQUIRED[0], out["v2"])
        clean = self.gate(self.gate_tree(drift=False, skip=False))
        self.assertEqual((clean["exit"], clean["v2"]), (0, []))
        self.assertEqual(clean["v2_results"], {"machinery::" + t: "ok" for t in V2_REQUIRED})


if __name__ == "__main__":
    unittest.main()
