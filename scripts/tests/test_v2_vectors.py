"""V2-VEC-001 / V2-VEC-004: the independent v2_dev_2 corpus is reproduced and its ledger checked by the gate.

GATE-COVERAGE (audit4 E4-opus-03, E2-opus-03), wired like the older vector sets (test_codec_vectors.py,
test_profile_vectors.py, test_protected_vectors.py): machinery runs both read-only `--check` modes the corpus README
documents. kdf.py recomputes kdf.tsv; check_coverage.py checks the SHA-384 manifest, the rule citations of
coverage.tsv and regressions.tsv against spec/v2.md, and the regression catalogue mapping.
"""
from pathlib import Path
import re
import shutil
import subprocess
import sys
import unittest

import helpers
from lib import pathtriggers, testsrun

ROOT = Path(__file__).resolve().parents[2]
CORPUS = "test-vectors/v2_dev_2"
KDF = "test-vectors/v2_dev_2/kdf.py"
HPKE_AAD = "test-vectors/v2_dev_2/hpke_aad.py"
LEDGER = "test-vectors/v2_dev_2/check_coverage.py"
# What check_coverage.py reads outside the corpus.
INPUTS = ("spec/v2.md", "docs/regression-catalogue.json")


def check(script, root=ROOT):
    return subprocess.run([sys.executable, "-I", "-B", script, "--check"], cwd=str(root),
                          timeout=30, capture_output=True)


class V2DevVectors(unittest.TestCase):
    def assert_passes(self, script, root=ROOT):
        result = check(script, root)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace")[-2000:])

    def test_kdf_vectors_match_the_independent_generator(self):
        self.assert_passes(KDF)

    def test_manifest_rule_citations_and_catalogue_mapping_check(self):
        self.assert_passes(LEDGER)

    def test_hpke_aad_vectors_match_the_independent_generator(self):
        """GATE-COVERAGE r6: the HPKE header-AAD corpus the merge-queue chain added (658942aa) is checked like kdf.py,
        as a required check, so the registry's every-generator rule holds for it too."""
        self.assert_passes(HPKE_AAD)

    def copy(self):
        root = Path(helpers.tmpdir(self))
        shutil.copytree(str(ROOT / CORPUS), str(root / CORPUS))
        for rel in INPUTS:
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(str(ROOT / rel), str(root / rel))
        for script in (KDF, LEDGER):
            self.assert_passes(script, root)  # the unchanged copy passes, so each refusal below is the edit's
        return root

    def test_a_one_byte_vector_edit_fails_both_checks(self):
        """Positive control: a kdf.tsv row edited to agree with something else is not the generator's output, and it
        no longer matches the manifest."""
        root = self.copy()
        tsv = root / CORPUS / "kdf.tsv"
        lines = tsv.read_bytes().split(b"\n")
        row = lines[1].split(b"\t")
        row[6] = row[6][:-1] + (b"0" if row[6][-1:] != b"0" else b"1")  # last hex digit of the first okm_hex
        tsv.write_bytes(b"\n".join([lines[0], b"\t".join(row)] + lines[2:]))
        for script in (KDF, LEDGER):
            self.assertEqual(check(script, root).returncode, 1, script)

    def test_a_manifest_edit_or_a_removed_cited_rule_fails_the_ledger_check(self):
        root = self.copy()
        sums = root / CORPUS / "SHA384SUMS"
        data = sums.read_bytes()
        sums.write_bytes((b"0" if data[:1] != b"0" else b"1") + data[1:])  # first hex digit of the first digest
        self.assertEqual(check(LEDGER, root).returncode, 1)
        sums.write_bytes(data)
        spec = root / "spec/v2.md"
        text = spec.read_text(encoding="utf-8")
        self.assertEqual(text.count("- `V2-WIRE-001`"), 1)  # declared once; coverage.tsv's first row cites it
        spec.write_text(text.replace("- `V2-WIRE-001`", "- `V2-WIRE-901`"), encoding="utf-8")
        result = check(LEDGER, root)
        self.assertEqual(result.returncode, 1)
        self.assertIn(b"nonexistent rule(s) V2-WIRE-001", result.stderr)

    def test_a_change_to_any_input_selects_the_checks_in_fast(self):
        """GATE-COVERAGE r2 (review answer 3): machinery is a conditional Fast item. Every file the two checks read (the
        corpus directory, and what check_coverage.py reads through REPO) selects it, so a vector-only Fast cannot pass
        with drift; Full still selects machinery unconditionally."""
        items = testsrun.load_items()
        machinery = next(i for i in items if i["id"] == "machinery")
        reads = re.findall(r'REPO / "([^"]+)"', (ROOT / LEDGER).read_text(encoding="utf-8"))
        self.assertEqual(sorted(reads), sorted(INPUTS))  # the scratch copies above use the same list
        for path in ["%s/%s" % (CORPUS, p.name) for p in sorted((ROOT / CORPUS).iterdir())] + reads:
            self.assertTrue(pathtriggers.matches(machinery, [path]), path)
        self.assertIn(machinery, testsrun.items_for("full", items))


if __name__ == "__main__":
    unittest.main()
