"""The staged gate evaluates index content using index policy."""

import unittest

import helpers


class StagedPolicyTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.scratch_repo(self, with_machinery=True)

    def write(self, path, text):
        return helpers.write(self.root, path, text)

    def check(self, step, expected, reason):
        code, out = helpers.run_py(self, self.root, "from lib import checkrun\n"
                                   "step = dict(checkrun.plan(None, True, None))[%r]\n" % step +
                                   "r = step({})\nprint(r.status)\n"
                                   "print(r.details.get('failures', r.details.get('problems')))\n")
        self.assertEqual(code, 0, out)
        self.assertEqual(out.splitlines()[0], expected, out)
        if reason:
            self.assertIn(reason, out)

    def check_both(self, config, strict, relaxed, step, reason):
        for staged, worktree, status in ((strict, relaxed, "fail"), (relaxed, strict, "pass")):
            with self.subTest(config=config, status=status):
                self.write(config, staged)
                helpers.git(self.root, "add", "-A")
                self.write(config, worktree)
                self.check(step, status, reason if status == "fail" else None)

    def test_size_exemptions(self):
        self.write("toy.py", "# synthetic\n" * 1501)
        self.check_both("gates/size-exempt.toml", "# no exemptions\n",
                        '[[exempt]]\npath = "toy.py"\nreason = "synthetic fixture"\n',
                        "sizes", "new violation: file:toy.py")

    def test_record_limits_and_budgets(self):
        self.write("example.md", "synthetic\n")
        strict = ('[[record]]\npath = "example.md"\nlimit = 4\n'
                  '[[budget]]\nname = "example"\npaths = ["example.md"]\nlimit = 4\n')
        self.check_both("gates/records.toml", strict, strict.replace("limit = 4", "limit = 20"),
                        "sizes", "new violation: record:example.md")

    def test_size_baseline(self):
        self.write("toy.py", "# synthetic\n" * 1501)
        empty = '{"entries": {}}\n'
        baseline = '{"entries": {"file:toy.py": 1501}}\n'
        self.check_both("gates/size-baseline.json", empty, baseline,
                        "sizes", "new violation: file:toy.py")

    def test_path_policy(self):
        self.write("synthetic.bin", "")
        self.check_both("gates/path-policy.toml", "# no exceptions\n",
                        '[[allowed]]\npath = "synthetic.bin"\nreason = "synthetic fixture"\n',
                        "path-policy", "synthetic.bin: generated .bin evidence")

    def test_path_debt(self):
        self.write("synthetic.bin", "")
        self.check_both("gates/path-debt.txt", "# no debt\n", "./\n  synthetic.bin\n",
                        "path-policy", "synthetic.bin: generated .bin evidence")
