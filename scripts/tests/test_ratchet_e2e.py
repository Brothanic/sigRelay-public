"""End to end: the size ratchet blocks growth of a baselined file, and the baseline file
itself may only shrink against HEAD (staged and tree) once its one-time initialization
checkpoint is recorded (scratch repository)."""

import hashlib
import json
import os
import unittest

import helpers
from test_merge_hooks import TIERS, CHECK_TEST, run, rustc_matches_pin

BASELINE = "gates/size-baseline.json"


def big_rust_file(extra=0):
    lines = ["pub fn f%d() -> u32 {\n    %d\n}\n" % (i, i) for i in range(540 + extra)]
    return "".join(lines)  # 1,620 lines plus 3 per extra function: over the 1,500 hard limit


def lifecycle(digest):
    return '[size_baseline]\ninitialized_sha384 = "%s"\n' % digest


@unittest.skipUnless(helpers.have("gitleaks") and rustc_matches_pin(), "needs gitleaks and the pinned rustc")
class RatchetEndToEndTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.scratch_repo(self, with_machinery=True)
        helpers.write(self.root, "gates/tiers.toml", TIERS)
        helpers.write(self.root, "gates/known-failures.toml", "# none\n")
        helpers.write(self.root, "checks/test_scratch.py", CHECK_TEST)
        helpers.write(self.root, "src/legacy.rs", big_rust_file())
        code, out = run(self.root, "scripts/check", "--fast", "--init-size-baseline")
        self.assertIn("PASS sizes", out)
        with open(os.path.join(self.root, BASELINE), "rb") as handle:
            helpers.write(self.root, "gates/lifecycle.toml", lifecycle(hashlib.sha384(handle.read()).hexdigest()))
        helpers.git(self.root, "add", "-A")
        helpers.git(self.root, "commit", "-q", "-m", "baseline")

    def staged_check(self):
        helpers.git(self.root, "add", "-A")
        return run(self.root, "scripts/check", "--staged")

    def edit_baseline(self, change):
        path = os.path.join(self.root, BASELINE)
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
        change(data["entries"])
        with open(path, "w", encoding="utf-8") as handle:
            json.dump(data, handle, indent=2, sort_keys=True)

    def test_baseline_records_the_oversize_file(self):
        self.assertIn('"file:src/legacy.rs": 1620', helpers.read(os.path.join(self.root, BASELINE)))

    def test_growth_of_baselined_file_is_blocked(self):
        helpers.write(self.root, "src/legacy.rs", big_rust_file(extra=1))
        code, out = self.staged_check()
        self.assertEqual(code, 1, out)
        self.assertIn("baseline entry grew: file:src/legacy.rs 1620 -> 1623", out)

    def test_shrinking_passes_and_new_oversize_file_is_blocked(self):
        helpers.write(self.root, "src/legacy.rs", big_rust_file(extra=-10))
        code, out = self.staged_check()
        self.assertEqual(code, 0, out)
        helpers.write(self.root, "src/new.rs", big_rust_file())
        code, out = self.staged_check()
        self.assertEqual(code, 1, out)
        self.assertIn("new violation: file:src/new.rs", out)

    def test_hand_added_baseline_entry_is_refused_staged_and_tree(self):
        helpers.write(self.root, "src/new.rs", big_rust_file())
        self.edit_baseline(lambda e: e.update({"file:src/new.rs": 1620}))
        code, out = self.staged_check()
        self.assertEqual(code, 1, out)
        self.assertIn("baseline entry added: file:src/new.rs", out)
        code, out = run(self.root, "scripts/check", "--fast")
        self.assertEqual(code, 1, out)
        self.assertIn("baseline entry added: file:src/new.rs", out)

    def test_raised_baseline_value_is_refused(self):
        helpers.write(self.root, "src/legacy.rs", big_rust_file(extra=1))
        self.edit_baseline(lambda e: e.update({"file:src/legacy.rs": 1623}))
        code, out = self.staged_check()
        self.assertEqual(code, 1, out)
        self.assertIn("baseline entry raised: file:src/legacy.rs 1620 -> 1623", out)

    def test_checkpoint_cannot_change(self):
        helpers.write(self.root, "gates/lifecycle.toml", lifecycle("0" * 96))
        code, out = self.staged_check()
        self.assertEqual(code, 1, out)
        self.assertIn("initialization checkpoint is set once", out)

    def test_baseline_cannot_be_reinitialized_even_after_it_is_empty(self):
        helpers.write(self.root, "src/legacy.rs", "pub fn f() {}\n")
        code, out = run(self.root, "scripts/check", "--fast", "--update-baseline")
        self.assertIn("PASS sizes", out)
        self.assertEqual(json.loads(helpers.read(os.path.join(self.root, BASELINE)))["entries"], {})
        helpers.git(self.root, "add", "-A")
        helpers.git(self.root, "commit", "-q", "-m", "clean")
        os.remove(os.path.join(self.root, BASELINE))
        code, out = run(self.root, "scripts/check", "--fast", "--init-size-baseline")
        self.assertEqual(code, 1, out)
        self.assertIn("refused: the baseline is initialized once", out)
        helpers.write(self.root, "src/new.rs", big_rust_file())
        self.edit_baseline_from_scratch({"file:src/new.rs": 1620})
        code, out = self.staged_check()
        self.assertEqual(code, 1, out)
        self.assertIn("baseline entry added: file:src/new.rs", out)

    def edit_baseline_from_scratch(self, entries):
        helpers.write(self.root, BASELINE, json.dumps({"entries": entries, "version": 1}, indent=2))


if __name__ == "__main__":
    unittest.main()
