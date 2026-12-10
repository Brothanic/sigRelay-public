"""Ordinary lane preparation in an isolated Git repository."""

import os
import unittest

import helpers


class PrepareTests(unittest.TestCase):
    def test_linked_worktree_uses_the_primary_checkouts_evidence_sibling(self):
        primary = helpers.scratch_repo(self, with_machinery=True)
        store = os.path.join(os.path.dirname(primary), os.path.basename(primary) + "-evidence")
        os.mkdir(store)
        self.addCleanup(os.rmdir, store)
        helpers.write(primary, "gates/evidence-store.txt", "../" + os.path.basename(store) + "\n")
        helpers.git(primary, "add", "-A")
        helpers.git(primary, "commit", "-qm", "base")
        linked = os.path.join(helpers.tmpdir(self), "linked")
        helpers.git(primary, "worktree", "add", "--detach", linked, "main")
        code, out = helpers.run_py(self, linked, """
from lib import mergeflow
store = mergeflow.evidence_store(main="main")
mergeflow.require_pinned_store(store, "main")
print(store)
""")
        self.assertEqual(code, 0, out)
        self.assertEqual(out.strip(), os.path.realpath(store))

    def test_detached_rebase_to_an_alternate_target_preserves_main_and_the_held_lane(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        helpers.git(root, "add", "-A")
        helpers.git(root, "commit", "-qm", "base")
        helpers.git(root, "switch", "-c", "lane/change")
        helpers.write(root, "lane.txt", "lane change\n")
        helpers.git(root, "add", "lane.txt")
        helpers.git(root, "commit", "-qm", "lane change")
        original = helpers.git(root, "rev-parse", "HEAD")
        helpers.git(root, "switch", "-c", "alternate", "main")
        helpers.git(root, "branch", "--force", "main", original)
        helpers.git(root, "config", "rebase.updateRefs", "true")
        helpers.write(root, "alternate.txt", "alternate change\n")
        helpers.git(root, "add", "alternate.txt")
        helpers.git(root, "commit", "-qm", "alternate change")
        base = helpers.git(root, "rev-parse", "HEAD")
        helpers.git(root, "switch", "lane/change")
        code, out = helpers.run_py(self, root, """
from lib import mergeflow
freeze = mergeflow.prepare("lane/change", "alternate")
assert freeze["action"] == "rebase", freeze["action"]
mergeflow.fast_forward(freeze, "alternate")
print(freeze["candidate"])
""")
        self.assertEqual(code, 0, out)
        rebased = out.strip()
        self.assertNotEqual(rebased, original)
        self.assertEqual(helpers.git(root, "rev-parse", "lane/change"), original)
        self.assertEqual(helpers.git(root, "rev-parse", "main"), original)
        self.assertEqual(helpers.git(root, "rev-parse", rebased + "^"), base)
        self.assertEqual(helpers.git(root, "rev-parse", "alternate"), rebased)
