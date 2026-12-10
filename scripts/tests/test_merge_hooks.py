"""scripts/merge refusals and success path, hooks and installer, in scratch repositories."""

import os
import subprocess
import sys
import unittest

import helpers
from test_secrets import synthetic_token

TIERS = '[[test]]\nid = "scratch"\ntier = "fast"\nkind = "python-unittest"\nstart = "checks"\ntimeout = 120\n'
CHECK_TEST = "import unittest\n\nclass T(unittest.TestCase):\n    def test_ok(self):\n        self.assertTrue(True)\n"


def rustc_matches_pin():
    try:
        out = subprocess.run(["rustc", "--version"], stdout=subprocess.PIPE, timeout=30).stdout.decode().split()
    except (OSError, subprocess.TimeoutExpired):
        return False
    with open(os.path.join(helpers.REPO, "rust-toolchain.toml"), encoding="utf-8") as handle:
        return len(out) > 1 and '"%s"' % out[1] in handle.read()


def gated_repo(test, evidence):
    root = helpers.scratch_repo(test, with_machinery=True)
    for name in ("review-paths.txt",):
        with open(os.path.join(helpers.REPO, "gates", name), encoding="utf-8") as handle:
            helpers.write(root, "gates/" + name, handle.read())
    helpers.write(root, "gates/tiers.toml", TIERS)
    helpers.write(root, "gates/dependencies.toml", "# no lockfiles in the scratch repository\n")
    helpers.write(root, "gates/known-failures.toml", "# none\n")
    helpers.write(root, "gates/evidence-store.txt", "# scratch\n%s\n" % evidence)
    helpers.write(root, "checks/test_scratch.py", CHECK_TEST)
    helpers.write(root, "README.md", "scratch\n")
    # No pubspec project in this fixture: merge gates must not require an SDK.
    helpers.git(root, "add", "-A")
    helpers.git(root, "commit", "-q", "-m", "base")
    return root


def run(root, *args, stdin=None):
    code, out, err, _ = helpers.common.run([sys.executable] + list(args), cwd=root, input_bytes=stdin, timeout=180)
    return code, out.decode() + err.decode()


def note(root, candidate, base, family):
    return helpers.write(root, "reviews/%s-%s.md" % (candidate[:12], family), (
        "candidate: %s\nbase: %s\nreviewer: scratch reviewer\nreviewer_family: %s\nauthor_family: claude\n"
        "verdict: approve\nfindings: none\n\nNo findings.\n") % (candidate, base, family))


class MergeTests(unittest.TestCase):
    def setUp(self):
        self.evidence = helpers.tmpdir(self)
        self.root = gated_repo(self, self.evidence)
        self.base = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "-b", "gates/change")
        helpers.write(self.root, "gates/known-failures.toml", "# none (edited)\n")
        helpers.git(self.root, "commit", "-q", "-am", "sensitive change")
        self.candidate = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "--detach", "main")  # merge needs main unheld

    def merge(self, *notes):
        args = ["scripts/merge", "gates/change"]
        for path in notes:
            args += ["--review", path]
        return run(self.root, *args)

    def main_commit(self):
        return helpers.git(self.root, "rev-parse", "main")

    def test_refuses_when_evidence_store_unset(self):
        helpers.write(self.root, "gates/evidence-store.txt", "UNSET\n")
        code, out = self.merge(note(self.root, self.candidate, self.base, "gpt"))
        self.assertEqual(code, 2, out)
        self.assertIn("evidence-store path is unset", out)
        self.assertEqual(self.main_commit(), self.base)

    def test_review_paths_come_from_frozen_main(self):
        helpers.write(self.root, "gates/review-paths.txt", "# invoking checkout only\n")
        review = note(self.root, self.candidate, self.base, "claude")
        script = (
            "from lib import mergeflow\n"
            "try:\n    mergeflow.review_step({'main': %r, 'candidate': %r}, mergeflow.read_notes([%r]))\n"
            "except mergeflow.Refused as err:\n    print(err)\n"
        ) % (self.base, self.candidate, review)
        code, out = helpers.run_py(self, self.root, script)
        self.assertEqual(code, 0, out)
        self.assertIn("no approving note is from another model family", out)

    def test_held_main_is_refused_before_preparing_candidate(self):
        helpers.git(self.root, "checkout", "-q", "main")
        code, out = self.merge(note(self.root, self.candidate, self.base, "claude"))
        self.assertEqual(code, 2, out)
        self.assertIn("main is checked out", out)
        self.assertNotIn("step 1:", out)
        self.assertEqual(self.main_commit(), self.base)

    def test_refuses_sensitive_change_without_review_note(self):
        code, out = self.merge()
        self.assertEqual(code, 2, out)
        self.assertIn("at least one --review note", out)
        self.assertEqual(self.main_commit(), self.base)

    def test_refuses_sensitive_change_with_same_family_note_only(self):
        code, out = self.merge(note(self.root, self.candidate, self.base, "claude"))
        self.assertEqual(code, 2, out)
        self.assertIn("another model family", out)
        self.assertEqual(self.main_commit(), self.base)

    def test_refuses_note_for_an_earlier_candidate(self):
        code, out = self.merge(note(self.root, self.base, self.base, "gpt"))
        self.assertEqual(code, 2, out)
        self.assertIn("delta review", out)

    @unittest.skipUnless(helpers.have("gitleaks") and rustc_matches_pin(), "needs gitleaks and the pinned rustc")
    def test_merges_with_cross_family_note_and_stores_record(self):
        code, out = self.merge(note(self.root, self.candidate, self.base, "gpt"))
        self.assertEqual(code, 0, out)
        self.assertEqual(self.main_commit(), self.candidate)
        merges = os.listdir(os.path.join(self.evidence, "merges"))
        self.assertEqual(len(merges), 1)
        folder = os.path.join(self.evidence, "merges", merges[0])
        self.assertIn("merge-record.json", os.listdir(folder))
        self.assertIn("outcome.json", os.listdir(folder))

    @unittest.skipUnless(helpers.have("gitleaks"), "needs gitleaks")
    def test_history_scan_refuses_before_running_full_or_updating_main(self):
        from test_secrets import synthetic_token

        helpers.git(self.root, "checkout", "-q", "gates/change")
        value = synthetic_token()
        helpers.write(self.root, "temporary.txt", 'api_key = "%s"\n' % value)
        helpers.git(self.root, "add", "temporary.txt")
        helpers.git(self.root, "commit", "-qm", "add scanner fixture")
        helpers.git(self.root, "rm", "temporary.txt")
        helpers.write(self.root, "scripts/check", "raise SystemExit('gate must not be run')\n")
        helpers.git(self.root, "add", "scripts/check")
        helpers.git(self.root, "commit", "-qm", "remove scanner fixture")
        candidate = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "--detach", "main")
        code, out = self.merge(note(self.root, candidate, self.base, "gpt"))
        self.assertEqual(code, 2, out)
        self.assertIn("outgoing history scan failed before main update", out)
        self.assertNotIn("gate must not be run", out)
        self.assertFalse(value in out)
        self.assertEqual(self.main_commit(), self.base)

    def test_refuses_missing_soft_limit_reason_before_running_full(self):
        helpers.git(self.root, "checkout", "-q", "gates/change")
        helpers.write(self.root, "src/transaction.rs", "fn transact() {\n" + "    step();\n" * 81 + "}\n")
        helpers.write(self.root, "scripts/check", "raise SystemExit('gate must not be run')\n")
        helpers.git(self.root, "add", "--", "src/transaction.rs", "scripts/check")
        helpers.git(self.root, "commit", "-q", "-m", "soft-limit crossing")
        candidate = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "--detach", "main")
        code, out = self.merge(note(self.root, candidate, self.base, "gpt"))
        self.assertEqual(code, 2, out)
        self.assertIn("soft-limit crossing without a reason in the review note: fn:src/transaction.rs::fn transact", out)
        self.assertEqual(self.main_commit(), self.base)

    @unittest.skipUnless(helpers.have("gitleaks") and rustc_matches_pin(), "needs gitleaks and the pinned rustc")
    def test_ordinary_change_merges_with_same_family_manager_note(self):
        helpers.git(self.root, "checkout", "-q", "-b", "docs/change", "main")
        helpers.write(self.root, "README.md", "scratch, edited\n")
        helpers.git(self.root, "commit", "-q", "-am", "ordinary change")
        candidate = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "checkout", "-q", "--detach", "main")
        code, out = run(self.root, "scripts/merge", "docs/change", "--review",
                        note(self.root, candidate, self.base, "claude"))
        self.assertEqual(code, 0, out)
        self.assertEqual(self.main_commit(), candidate)


class HookTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.scratch_repo(self, with_machinery=True)
        helpers.write(self.root, "a.txt", "1\n")
        helpers.git(self.root, "add", "-A")
        helpers.git(self.root, "commit", "-q", "-m", "one")
        self.old = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.write(self.root, "a.txt", "2\n")
        helpers.git(self.root, "commit", "-q", "-am", "two")
        self.new = helpers.git(self.root, "rev-parse", "HEAD")

    def pre_push(self, line):
        return run(self.root, "hooks/pre-push", "origin", "url", stdin=(line + "\n").encode())

    def test_refuses_non_fast_forward_and_deletion_of_main(self):
        helpers.git(self.root, "checkout", "-q", "-b", "side", self.old)
        helpers.write(self.root, "b.txt", "x\n")
        helpers.git(self.root, "add", "b.txt")
        helpers.git(self.root, "commit", "-q", "-m", "side")
        side = helpers.git(self.root, "rev-parse", "HEAD")
        code, out = self.pre_push("refs/heads/side %s refs/heads/main %s" % (side, self.new))
        self.assertEqual(code, 1, out)
        self.assertIn("non-fast-forward", out)
        code, out = self.pre_push("(delete) %s refs/heads/main %s" % ("0" * 40, self.new))
        self.assertIn("refusing to delete", out)

    def test_refuses_moving_a_tag(self):
        code, out = self.pre_push("refs/tags/ref/x %s refs/tags/ref/x %s" % (self.new, self.old))
        self.assertEqual(code, 1, out)
        self.assertIn("refusing to move existing tag", out)

    @unittest.skipUnless(helpers.have("gitleaks"), "gitleaks not installed")
    def test_fast_forward_to_main_runs_outgoing_scan_and_passes(self):
        code, out = self.pre_push("refs/heads/main %s refs/heads/main %s" % (self.new, self.old))
        self.assertEqual(code, 0, out)
        self.assertIn("secrets:outgoing", out)

    @unittest.skipUnless(helpers.have("gitleaks"), "gitleaks not installed")
    def test_new_branch_pushed_to_a_url_runs_a_valid_outgoing_scan(self):
        url = "git@example.invalid:o/r.git"
        line = "refs/heads/topic %s refs/heads/topic %s\n" % (self.new, "0" * 40)
        for configured in (False, True):
            with self.subTest(configured_remote=configured):
                if configured:
                    helpers.git(self.root, "remote", "add", "origin", url)
                code, out = run(self.root, "hooks/pre-push", url, url, stdin=line.encode())
                self.assertEqual(code, 0, out)
                self.assertIn("PASS secrets:outgoing", out)

    @unittest.skipUnless(helpers.have("gitleaks"), "gitleaks not installed")
    def test_stale_tracking_refs_never_hide_outgoing_history(self):
        """D-1: a token-bearing commit the destination does not hold is scanned even when a
        stale remote-tracking ref contains it, in the pushed tip or removed by a later commit."""
        url = "git@example.invalid:o/r.git"
        helpers.git(self.root, "remote", "add", "origin", url)
        token = synthetic_token()
        helpers.write(self.root, "src/settings.py", 'api_key = "%s"\n' % token)
        helpers.git(self.root, "add", "src/settings.py")
        helpers.git(self.root, "commit", "-q", "-m", "token")
        leaked = helpers.git(self.root, "rev-parse", "HEAD")
        helpers.git(self.root, "update-ref", "refs/remotes/origin/previous", leaked)
        helpers.git(self.root, "rm", "-q", "src/settings.py")
        helpers.git(self.root, "commit", "-q", "-m", "remove token")
        cleaned = helpers.git(self.root, "rev-parse", "HEAD")
        unknown = "1" * 40  # a remote commit that is not available locally
        for tip, remote_sha in ((leaked, "0" * 40), (cleaned, "0" * 40), (cleaned, unknown)):
            with self.subTest(tip=tip[:7], remote=remote_sha[:1]):
                line = "refs/heads/topic %s refs/heads/topic %s\n" % (tip, remote_sha)
                code, out = run(self.root, "hooks/pre-push", url, url, stdin=line.encode())
                self.assertNotIn(token, out)
                self.assertEqual(code, 1, "the outgoing scan must refuse")
                self.assertIn("outgoing secret scan failed", out)

    def test_installer_sets_hooks_path(self):
        code, out = run(self.root, "-c", "import subprocess,sys; sys.exit(subprocess.call(['sh', "
                                         "'scripts/install-hooks']))")
        self.assertEqual(code, 0, out)
        self.assertEqual(helpers.git(self.root, "config", "--get", "core.hooksPath"), "hooks")

    def test_installer_refuses_linked_worktree_without_worktree_config(self):
        linked = os.path.join(helpers.tmpdir(self), "wt")
        helpers.git(self.root, "worktree", "add", "-q", "--detach", linked)
        code, out = run(linked, "-c", "import subprocess,sys; sys.exit(subprocess.call(['sh', "
                                      "'scripts/install-hooks']))")
        self.assertEqual(code, 1, out)
        self.assertIn("refusing", out)
        self.assertEqual(helpers.git(self.root, "config", "--get", "core.hooksPath", check=False), "")


if __name__ == "__main__":
    unittest.main()
