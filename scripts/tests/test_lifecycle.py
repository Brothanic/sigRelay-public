"""G-13 (and G-5 at merge): clean-state, milestone-close and debt-scope rules between an
accepted base and a candidate, using in-memory sources (no Git on this checkout)."""

import hashlib
import json
import os
import unittest

import helpers
from lib import lifecycle

OPENED = "0" * 40


class FakeSource(object):
    def __init__(self, files):
        self.files = {k: v.encode() for k, v in files.items()}

    def read(self, path):
        return self.files.get(path)


def life(clean="UNSET", name="transition", opened=OPENED, scope=("legacy/v1/",), unknown=("t-old",), cp=None):
    text = '[milestone]\nname = "%s"\nopened = "%s"\nclean = "%s"\nclose_baseline_scope = [%s]\n' % (
        name, opened, clean, ", ".join('"%s"' % s for s in scope))
    text += '[debt]\nunknown_impact = [%s]\n' % ", ".join('"%s"' % u for u in unknown)
    if cp:
        text += '[size_baseline]\ninitialized_sha384 = "%s"\n' % cp
    return text


def known(*ids):
    return "".join('[[failure]]\ntest = "%s"\nreason = "r"\nimpact = "unknown"\nexpires = 2026-12-01\n' % t
                   for t in ids)


def baseline(entries):
    return json.dumps({"entries": entries})


class MilestoneTests(unittest.TestCase):
    def setUp(self):
        self.saved = lifecycle.sources.Source
        at_open = {OPENED: FakeSource({lifecycle.KNOWN: known("t-old")})}
        lifecycle.sources.Source = lambda rev, root=None: at_open.get(rev, FakeSource({}))

    def tearDown(self):
        lifecycle.sources.Source = self.saved

    def problems(self, base, cand):
        return lifecycle.milestone_problems(FakeSource(base), FakeSource(cand))

    def test_open_milestone_with_known_failures_is_fine_before_clean(self):
        files = {lifecycle.PATH: life(), lifecycle.KNOWN: known("t-old")}
        self.assertEqual(self.problems(files, files), [])

    def test_after_clean_any_known_failure_or_baseline_entry_blocks(self):
        base = {lifecycle.PATH: life(clean="a" * 40)}
        cand = dict(base, **{lifecycle.KNOWN: known("t-new")})
        self.assertTrue(any("after the clean checkpoint no known failure" in p for p in self.problems(base, cand)))
        cand = dict(base, **{lifecycle.BASELINE: baseline({"file:x.rs": 2000})})
        self.assertTrue(any("size baseline must be empty" in p for p in self.problems(base, cand)))

    def test_claiming_clean_with_debt_is_refused_and_clean_cannot_be_removed(self):
        base = {lifecycle.PATH: life(), lifecycle.KNOWN: known("t-old")}
        cand = {lifecycle.PATH: life(clean="a" * 40), lifecycle.KNOWN: known("t-old")}
        self.assertTrue(self.problems(base, cand))
        self.assertTrue(any("cannot be changed or removed" in p
                            for p in self.problems({lifecycle.PATH: life(clean="a" * 40)}, {lifecycle.PATH: life()})))

    def test_closing_with_a_known_failure_introduced_since_opening_is_refused(self):
        base = {lifecycle.PATH: life(), lifecycle.KNOWN: known("t-old", "t-new")}
        cand = {lifecycle.PATH: life(name="prototype", opened="b" * 40), lifecycle.KNOWN: known("t-new")}
        self.assertTrue(any("introduced since its opening" in p for p in self.problems(base, cand)))
        cand[lifecycle.KNOWN] = known("t-old")
        self.assertEqual(self.problems(base, cand), [])

    def test_closing_with_baseline_outside_the_deadline_scope_is_refused(self):
        base = {lifecycle.PATH: life()}
        cand = {lifecycle.PATH: life(name="prototype", opened="b" * 40),
                lifecycle.BASELINE: baseline({"file:tools/x.py": 2000, "file:legacy/v1/a.dart": 1600})}
        found = self.problems(base, cand)
        self.assertTrue(any("outside its allowed scope (e.g. file:tools/x.py)" in p for p in found), found)

    def test_unknown_impact_debt_may_only_shrink(self):
        base = {lifecycle.PATH: life()}
        cand = {lifecycle.PATH: life(unknown=("t-old", "t-new"))}
        self.assertTrue(any("may only shrink" in p for p in self.problems(base, cand)))


class BaselineTransitionTests(unittest.TestCase):
    def test_no_additions_or_increases(self):
        self.assertEqual(lifecycle.baseline_transition({"a": 5}, {"a": 4}), [])
        self.assertEqual(sorted(lifecycle.baseline_transition({"a": 5}, {"a": 6, "b": 1})),
                         ["baseline entry added: b", "baseline entry raised: a 5 -> 6"])



class InitializationAnchorTests(unittest.TestCase):
    """R-2: at merge the authorized initialization is anchored in the range base..candidate,
    never chosen by the candidate's final checkpoint value."""

    def setUp(self):
        self.root = helpers.scratch_repo(self, with_machinery=True)
        helpers.write(self.root, "README.md", "pre-gates main\n")
        self.commit("base without lifecycle data")
        self.base = helpers.git(self.root, "rev-parse", "HEAD")

    def commit(self, message):
        helpers.git(self.root, "add", "-A")
        helpers.git(self.root, "commit", "-q", "--allow-empty", "-m", message)

    def initialize(self, entries, digest=None):
        text = baseline(entries)
        helpers.write(self.root, "gates/size-baseline.json", text)
        helpers.write(self.root, "gates/lifecycle.toml", '[size_baseline]\ninitialized_sha384 = "%s"\n' % (
            digest or hashlib.sha384(text.encode()).hexdigest()))

    def problems(self, base=None):
        code, out = helpers.run_py(self, self.root, "from lib import lifecycle, sources\n"
                                                    "print(lifecycle.ratchet_problems(sources.Source(%r), "
                                                    "sources.Source('HEAD'), 'HEAD', %r))\n" % (base or self.base,
                                                                                               base or self.base))
        self.assertEqual(code, 0, out)
        return out

    def test_shrinking_after_the_first_initialization_passes(self):
        self.initialize({"file:a.rs": 1600, "file:c.rs": 1700})
        self.commit("initialize")
        helpers.write(self.root, "gates/size-baseline.json", baseline({"file:a.rs": 1600}))
        self.commit("shrink")
        self.assertEqual(self.problems().strip(), "[]")

    def test_later_replacement_initialization_is_refused(self):
        """The reviewer's reproduction: base without checkpoint, initialize A, replace with A+B and its digest."""
        self.initialize({"file:a.rs": 1600})
        self.commit("initialize")
        self.initialize({"file:a.rs": 1600, "file:b.rs": 1700})
        self.commit("replace the initialization")
        out = self.problems()
        self.assertIn("changes the size-baseline initialization checkpoint", out)
        self.assertIn("baseline entry added: file:b.rs", out)

    def test_delete_then_recreate_is_refused(self):
        self.initialize({"file:a.rs": 1600})
        self.commit("initialize")
        text = helpers.read(os.path.join(self.root, "gates/lifecycle.toml"))
        os.remove(os.path.join(self.root, "gates/lifecycle.toml"))
        self.commit("remove the checkpoint")
        helpers.write(self.root, "gates/lifecycle.toml", text)
        self.commit("re-create the same checkpoint")
        self.assertIn("removes the size-baseline initialization checkpoint", self.problems())

    def test_hand_edit_that_keeps_the_digest_is_refused(self):
        self.initialize({"file:a.rs": 1600})
        self.commit("initialize")
        helpers.write(self.root, "gates/size-baseline.json", baseline({"file:a.rs": 1600, "file:b.rs": 1700}))
        self.commit("hand edit")
        self.assertIn("baseline entry added: file:b.rs", self.problems())

    def test_initialization_must_hold_the_baseline_it_names(self):
        self.initialize({"file:a.rs": 1600}, digest="0" * 96)
        self.commit("initialize with a wrong digest")
        self.assertIn("does not hold the baseline its checkpoint names", self.problems())

    def test_base_checkpoint_must_hold_in_every_range_commit(self):
        self.initialize({"file:a.rs": 1600})
        self.commit("initialize")
        base = helpers.git(self.root, "rev-parse", "HEAD")
        text = helpers.read(os.path.join(self.root, "gates/lifecycle.toml"))
        helpers.write(self.root, "gates/lifecycle.toml", text.replace(text[-98:-2], "f" * 96))
        self.commit("change")
        helpers.write(self.root, "gates/lifecycle.toml", text)
        self.commit("restore")
        self.assertIn("changes the size-baseline initialization checkpoint", self.problems(base))


if __name__ == "__main__":
    unittest.main()
