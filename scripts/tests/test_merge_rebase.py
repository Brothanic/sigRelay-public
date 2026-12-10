"""Approval carry rules exercised against real, isolated Git histories."""

import json
import os
import unittest

import helpers
from test_merge_hooks import gated_repo, note, run, rustc_matches_pin


class RebaseApprovalTests(unittest.TestCase):
    def setUp(self):
        self.evidence = helpers.tmpdir(self)
        self.root = gated_repo(self, self.evidence)
        self.base = self.git('rev-parse', 'HEAD')
        self.git('checkout', '-q', '-b', 'series')
        self.first = self.commit('a.txt', 'one\n')
        self.approved = self.commit('b.txt', 'two\n')
        self.review = note(self.root, self.approved, self.base, 'gpt')
        self.git('checkout', '-q', 'main')
        self.main = self.commit('other.txt', 'main moved\n')
        self.replay()

    def git(self, *args):
        return helpers.git(self.root, *args)

    def commit(self, path, value):
        helpers.write(self.root, path, value)
        self.git('add', path)
        self.git('commit', '-q', '-m', path)
        return self.git('rev-parse', 'HEAD')

    def replay(self, commits=None):
        self.git('checkout', '-q', '-B', 'rebased', 'main')
        for commit in commits or [self.first, self.approved]:
            self.git('cherry-pick', commit)
        self.candidate = self.git('rev-parse', 'HEAD')

    def verify(self, review=None):
        code, out = helpers.run_py(self, self.root, '''
import json
from lib import mergeflow
try:
    summary, paths = mergeflow.review_step({'main': %r, 'candidate': %r},
                                          mergeflow.read_notes([%r]))
    print(json.dumps(summary))
except mergeflow.Refused as err:
    print('REFUSED', err)
''' % (self.main, self.candidate, review or self.review))
        self.assertEqual(code, 0, out)
        return out

    def refused(self, reason):
        out = self.verify()
        self.assertIn('REFUSED', out)
        self.assertIn('delta review', out)
        self.assertIn(reason, out)

    def test_identical_rebase_carries_and_records_checks(self):
        summary = json.loads(self.verify())
        check = summary['carried_approvals'][0]
        self.assertEqual(check['approved_commit'], self.approved)
        self.assertEqual(check['approved_base'], self.base)
        self.assertEqual(check['candidate'], self.candidate)
        self.assertEqual(check['same_patch_ids'], 'pass')
        self.assertEqual(check['same_raw_diffs'], 'pass')
        self.assertEqual(check['approved_raw_diffs'], check['candidate_raw_diffs'])
        self.assertEqual(check['disjoint_base_movement'], 'pass')
        self.assertEqual(check['overlapping_paths'], [])
        self.assertEqual(check['approved_patch_ids'], check['candidate_patch_ids'])
        self.assertEqual(len(check['approved_patch_ids']), 2)

    def test_changed_patch_refuses(self):
        helpers.write(self.root, 'b.txt', 'changed\n')
        self.git('commit', '-q', '-am', 'changed patch', '--amend')
        self.candidate = self.git('rev-parse', 'HEAD')
        self.refused('patch ids differ')

    def test_reordered_series_refuses(self):
        self.replay([self.approved, self.first])
        self.refused('patch ids differ')

    def test_squashed_series_refuses(self):
        self.git('reset', '--soft', self.main)
        self.git('commit', '-q', '-m', 'squashed')
        self.candidate = self.git('rev-parse', 'HEAD')
        self.refused('patch ids differ')

    def touch_and_revert(self, rename=False):
        self.git('checkout', '-q', 'main')
        if rename:
            self.git('mv', 'other.txt', 'a.txt')
            self.git('commit', '-q', '-m', 'rename across series')
            self.git('mv', 'a.txt', 'other.txt')
            self.git('commit', '-q', '-m', 'rename back')
        else:
            self.commit('a.txt', 'transient\n')
            self.git('rm', 'a.txt')
            self.git('commit', '-q', '-m', 'remove transient')
        self.main = self.git('rev-parse', 'HEAD')
        self.replay()

    def test_base_touch_reverted_before_rebase_still_refuses(self):
        self.touch_and_revert()
        self.refused('a.txt')

    def test_rename_destination_touch_refuses(self):
        self.touch_and_revert(rename=True)
        self.refused('a.txt')

    def test_unrelated_commit_note_refuses(self):
        self.git('checkout', '-q', '--orphan', 'unrelated')
        self.git('rm', '-q', '-rf', '.')
        unrelated = self.commit('unrelated.txt', 'other history\n')
        self.git('checkout', '-q', '--detach', 'main')
        self.review = note(self.root, unrelated, self.base, 'gpt')
        self.refused('ancestry')

    def test_partially_landed_approved_history_refuses(self):
        self.git('checkout', '-q', '-B', 'partial', self.first)
        self.main = self.first
        self.git('cherry-pick', self.approved)
        self.git('commit', '-q', '--amend', '-m', 'replayed metadata')
        self.candidate = self.git('rev-parse', 'HEAD')
        self.refused('shares commits')

    def test_empty_commit_refuses(self):
        self.git('commit', '-q', '--allow-empty', '-m', 'empty')
        self.candidate = self.git('rev-parse', 'HEAD')
        self.refused('patch id for every commit')

    def test_merge_commit_in_series_refuses(self):
        self.git('checkout', '-q', '-b', 'side', self.main)
        side = self.commit('side.txt', 'side\n')
        self.git('checkout', '-q', 'rebased')
        self.git('merge', '--no-ff', '-m', 'merge side', side)
        self.candidate = self.git('rev-parse', 'HEAD')
        self.refused('linear series')

    def test_approved_base_not_on_main_refuses(self):
        self.review = note(self.root, self.approved, self.first, 'gpt')
        self.refused('ancestry')

    def test_carried_note_still_needs_cross_family_review(self):
        self.git('checkout', '-q', 'main')
        self.main = self.commit('gates/review-paths.txt', 'a.txt\n')
        self.replay()
        self.review = note(self.root, self.approved, self.base, 'claude')
        self.assertIn('another model family', self.verify())

    def test_unknown_approved_commit_refuses(self):
        self.review = note(self.root, 'f' * 40, self.base, 'gpt')
        self.refused('commit')

    def test_exact_candidate_note_keeps_existing_validation(self):
        exact = note(self.root, self.candidate, self.main, 'gpt')
        self.assertEqual(json.loads(self.verify(exact))['carried_approvals'], [])
        stale = note(self.root, self.candidate, self.base, 'gpt')
        self.assertIn('not current main', self.verify(stale))

    def test_carried_note_still_needs_closed_findings(self):
        text = helpers.read(self.review).replace('findings: none', 'findings: open')
        helpers.write(self.root, os.path.relpath(self.review, self.root), text)
        self.assertIn('findings are still open', self.verify())

    @unittest.skipUnless(helpers.have('gitleaks') and rustc_matches_pin(), 'needs gitleaks and pinned rustc')
    def test_merge_record_keeps_original_note_and_both_commits(self):
        original = helpers.read(self.review)
        self.git('checkout', '-q', '--detach')
        code, out = run(self.root, 'scripts/merge', 'rebased', '--review', self.review)
        self.assertEqual(code, 0, out)
        folder = os.path.join(self.evidence, 'merges', os.listdir(os.path.join(self.evidence, 'merges'))[0])
        record = json.loads(helpers.read(os.path.join(folder, 'merge-record.json')))
        self.assertEqual(record['candidate'], self.candidate)
        self.assertEqual(record['reviewed_base'], self.main)
        self.assertEqual(record['checks']['full']['result'], 'pass')
        check = record['review']['carried_approvals'][0]
        self.assertEqual(check['approved_commit'], self.approved)
        self.assertEqual(check['approved_base'], self.base)
        self.assertEqual(check['candidate'], self.candidate)
        self.assertTrue(any(helpers.read(os.path.join(folder, 'reviews', name)) == original
                            for name in os.listdir(os.path.join(folder, 'reviews'))))
