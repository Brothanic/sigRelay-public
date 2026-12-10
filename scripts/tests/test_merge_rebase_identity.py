"""Whitespace, exact blob identity and main-history path regressions."""

import json
import os
import unittest

import helpers
from test_merge_hooks import note
import test_merge_rebase


class RebaseIdentityTests(unittest.TestCase):
    setUp = test_merge_rebase.RebaseApprovalTests.setUp
    git = test_merge_rebase.RebaseApprovalTests.git
    commit = test_merge_rebase.RebaseApprovalTests.commit
    replay = test_merge_rebase.RebaseApprovalTests.replay
    verify = test_merge_rebase.RebaseApprovalTests.verify
    refused = test_merge_rebase.RebaseApprovalTests.refused

    def pair(self, path, approved, candidate, initial=None, moved=None):
        self.git('checkout', '-q', '-B', 'pair-base', self.base)
        if initial is not None:
            self.base = self.commit(path, initial)
        self.git('checkout', '-q', '-B', 'pair-approved')
        self.approved = self.commit(path, approved)
        self.review = note(self.root, self.approved, self.base, 'gpt')
        self.git('checkout', '-q', '-B', 'main', self.base)
        self.main = self.commit(path if moved else 'unrelated.txt', moved or 'main\n')
        self.git('checkout', '-q', '-B', 'pair-candidate')
        self.candidate = self.commit(path, candidate)

    def test_python_indentation_change_refuses(self):
        self.pair('danger.py', 'def run():\n    if ready:\n        pass\n        delete_everything()\n',
                  'def run():\n    if ready:\n        pass\n    delete_everything()\n')
        self.refused('patch ids differ')

    def test_string_literal_space_change_refuses(self):
        self.pair('command.py', 'cmd = "rm -rf /tmp/x"\n', 'cmd = "rm -rf /tmp/ x"\n')
        self.refused('patch ids differ')

    def test_makefile_tab_to_spaces_refuses(self):
        self.pair('Makefile', 'all:\n\techo ready\n', 'all:\n    echo ready\n')
        self.refused('patch ids differ')

    def test_missing_final_newline_refuses(self):
        self.pair('final.txt', 'done\n', 'done')
        self.refused('patch ids differ')

    def test_non_utf8_diff_refuses_with_delta_reason(self):
        self.pair('latin.txt', 'cafe\n', 'cafe\n')
        with open(os.path.join(self.root, 'latin.txt'), 'wb') as handle:
            handle.write(b'caf\xe9\n')
        self.git('commit', '-q', '-am', 'latin1', '--amend')
        self.candidate = self.git('rev-parse', 'HEAD')
        self.refused('UTF-8 diff text')

    def test_same_diff_text_with_changed_blob_refuses(self):
        middle = ''.join('line %d\n' % i for i in range(20))
        self.pair('long.txt', 'new\n' + middle + 'old tail\n',
                  'new\n' + middle + 'new tail\n',
                  initial='old\n' + middle + 'old tail\n',
                  moved='old\n' + middle + 'new tail\n')
        self.refused('raw file deltas differ')

    def test_only_diff_file_order_changes_carries(self):
        self.git('checkout', '-q', '-B', 'ordered', self.base)
        self.commit('a.txt', 'one\n')
        self.git('reset', '--soft', self.base)
        self.approved = self.commit('b.txt', 'two\n')
        self.review = note(self.root, self.approved, self.base, 'gpt')
        self.git('checkout', '-q', '-B', 'rebased', 'main')
        self.git('cherry-pick', self.approved)
        self.candidate = self.git('rev-parse', 'HEAD')
        # Both series use the same content; per-diff file ordering alone changes.
        order = helpers.write(self.evidence, 'order.txt', 'b.txt\na.txt\n')
        code, out = helpers.run_py(self, self.root, '''
import json
from lib import mergeflow, common
original = common.git
def reordered(*args, **kwargs):
    if args and args[0] == 'diff' and '--binary' in args and args[-1] == %r:
        args = args[:1] + ('-O', %r) + args[1:]
    return original(*args, **kwargs)
common.git = reordered
summary, _ = mergeflow.review_step({'main': %r, 'candidate': %r}, mergeflow.read_notes([%r]))
print(json.dumps(summary))
''' % (self.candidate, order, self.main, self.candidate, self.review))
        self.assertEqual(code, 0, out)
        self.assertEqual(json.loads(out)['carried_approvals'][0]['same_raw_diffs'], 'pass')

    def touched(self, base, tip):
        code, out = helpers.run_py(self, self.root, '''
import json
from lib import mergeflow
print(json.dumps(sorted(mergeflow._touched_paths(%r, %r))))
''' % (base, tip))
        self.assertEqual(code, 0, out)
        return json.loads(out)

    def test_rename_source_is_touched(self):
        self.git('checkout', '-q', '-B', 'main', self.first)
        self.git('mv', 'a.txt', 'renamed.txt')
        self.git('commit', '-q', '-m', 'rename series source')
        tip = self.git('rev-parse', 'HEAD')
        self.assertIn('a.txt', self.touched(self.first, tip))

    def test_merge_commit_on_main_touches_series_path(self):
        self.git('checkout', '-q', '-B', 'side', self.base)
        self.commit('other-side.txt', 'side\n')
        self.git('checkout', '-q', 'main')
        self.git('merge', '--no-ff', '--no-commit', 'side')
        self.main = self.commit('a.txt', 'evil merge only\n')
        self.assertIn('a.txt', self.touched(self.base, self.main))

    def test_submodule_changes_ignore_local_ignore_setting(self):
        self.git('checkout', '-q', '-B', 'gitlink', self.base)
        self.git('update-index', '--add', '--cacheinfo', '160000', self.first, 'sub')
        self.git('commit', '-q', '-m', 'gitlink')
        base = self.git('rev-parse', 'HEAD')
        self.git('update-index', '--cacheinfo', '160000', self.approved, 'sub')
        self.git('commit', '-q', '-m', 'move gitlink')
        tip = self.git('rev-parse', 'HEAD')
        self.git('config', 'diff.ignoreSubmodules', 'all')
        self.assertIn('sub', self.touched(base, tip))
        code, out = helpers.run_py(self, self.root, '''
from lib import mergeflow
ids, raw = mergeflow._series_patch_ids(%r, %r)
assert len(ids) == 1 and '160000' in raw[0][0]
''' % (base, tip))
        self.assertEqual(code, 0, out)
