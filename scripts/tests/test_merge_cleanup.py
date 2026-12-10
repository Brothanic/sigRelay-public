"""Preparation failures and final cleanup preserve the primary merge outcome."""

import contextlib
import io
import os
import runpy
import unittest
from unittest import mock

import helpers
from lib import mergeflow


class PreparationCleanupTests(unittest.TestCase):
    def failed_add(self, failure):
        root = helpers.scratch_repo(self, with_machinery=True)
        helpers.write(root, 'a.txt', 'a\n')
        helpers.write(root, '.gitattributes', '*.txt filter=fail\n' if failure == 'filter' else '')
        helpers.git(root, 'add', '-A')
        helpers.git(root, 'commit', '-qm', 'base')
        helpers.git(root, 'branch', 'work')
        if failure == 'hook':
            hook = helpers.write(root, '.git/hooks/post-checkout', '#!/bin/sh\nexit 1\n')
            os.chmod(hook, 0o755)
        else:
            helpers.git(root, 'config', 'filter.fail.smudge', 'false')
            helpers.git(root, 'config', 'filter.fail.required', 'true')
        code, out = helpers.run_py(self, root, '''
import os, runpy, tempfile
from unittest import mock
from lib import mergeflow
parent = tempfile.mkdtemp()
tempfile.tempdir = parent
module = runpy.run_path('scripts/merge')
def run(args, state):
    mergeflow._in_temp_worktree('work', ['rebase', 'main'])
with mock.patch.dict(module['main'].__globals__, run=run):
    assert module['main'](['work']) == 2, 'failed add must retain refusal status'
assert not os.listdir(parent), 'failed-add directory leaked'
entries = mergeflow.common.git('worktree', 'list', '--porcelain')
assert entries.count('worktree ') == 1, 'failed-add registration leaked'
assert 'branch refs/heads/work' not in entries, 'candidate branch still held'
os.rmdir(parent)
''')
        self.assertEqual(code, 0, out)
        self.assertIn('REFUSED: cannot prepare work', out)
        self.assertNotIn('cleanup failed', out)

    def test_failed_post_checkout_hook_removes_registered_worktree(self):
        self.failed_add('hook')

    def test_failed_smudge_filter_already_removed_directory_is_not_cleanup_failure(self):
        self.failed_add('filter')

    def test_checked_out_branch_refuses_without_git_stderr_and_removes_empty_directory(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        helpers.write(root, 'a.txt', 'a\n')
        helpers.git(root, 'add', '-A')
        helpers.git(root, 'commit', '-qm', 'base')
        code, out = helpers.run_py(self, root, '''
import os, tempfile
from lib import mergeflow
parent = tempfile.mkdtemp()
tempfile.tempdir = parent
try:
    mergeflow._in_temp_worktree('main', ['rebase', 'main'])
except mergeflow.Refused as err:
    print(err)
assert not os.listdir(parent), 'empty preparation directory leaked'
os.rmdir(parent)
''')
        self.assertEqual(code, 0, out)
        self.assertRegex(out, r'cannot prepare main in a temporary worktree \(exit [1-9][0-9]*\)')
        self.assertNotIn(root, out)
        self.assertNotRegex(out, r'already (checked out|used by worktree)')
        self.assertNotIn('removal failed', out)

    def test_body_refusal_survives_removal_failure(self):
        parent = helpers.tmpdir(self)
        with mock.patch.object(mergeflow.tempfile, 'mkdtemp', return_value=parent), \
                mock.patch.object(mergeflow.common, 'run', side_effect=[
                    (0, b'', b'', 0), (1, b'', b'', 0),
                    (0, b'', b'', 0), (0, b'', b'', 0)]), \
                mock.patch.object(mergeflow, 'remove_worktree', side_effect=OSError), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            with self.assertRaisesRegex(mergeflow.Refused, 'could not rebase'):
                mergeflow._in_temp_worktree('work', ['rebase', 'main'])
        self.assertIn(parent, err.getvalue())


class FinalCleanupTests(unittest.TestCase):
    def test_cleanup_keeps_primary_status_and_always_reports_outcome(self):
        module = runpy.run_path(os.path.join(helpers.SCRIPTS, 'merge'))
        main = module['main']
        for primary, expected in [(None, 4), (mergeflow.Refused('test refusal'), 2),
                                  (RuntimeError(), 3), (SystemExit(143), 143), (SystemExit(130), 130)]:
            with self.subTest(primary=type(primary).__name__, exit=expected):
                workdir = helpers.tmpdir(self)
                advanced = primary is None

                def run(args, state):
                    state.update(freeze={'main': 'base', 'candidate': 'candidate',
                                         'mode': 'merge-main', 'target_ref': 'refs/heads/main'},
                                 final='/unused/record', workdir=workdir, main_advanced=advanced)
                    if primary:
                        raise primary

                stdout, stderr = io.StringIO(), io.StringIO()
                with mock.patch.dict(main.__globals__, run=run), \
                        mock.patch.object(mergeflow.common, 'install_signal_handlers'), \
                        mock.patch.object(mergeflow, 'remove_worktree', side_effect=OSError), \
                        mock.patch.object(mergeflow, '_rev', return_value='candidate' if advanced else 'base'), \
                        mock.patch.object(module['evstore'], 'outcome') as outcome, \
                        contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
                    if isinstance(primary, SystemExit):
                        with self.assertRaises(SystemExit) as raised:
                            main(['work', '--review', 'unused'])
                        self.assertEqual(raised.exception.code, expected)
                    else:
                        self.assertEqual(main(['work', '--review', 'unused']), expected)
                self.assertIn(workdir, stderr.getvalue())
                self.assertIn('(fast-forwarded)' if advanced else 'main is unchanged', stderr.getvalue())
                outcome.assert_called_once()
                record = outcome.call_args.args[1]
                self.assertEqual(record['exit'], 0 if advanced else expected)
                self.assertEqual(record['cleanup_failure'], workdir)
                self.assertEqual(record['main'], 'fast-forwarded' if advanced else 'not advanced')
                self.assertEqual(record['main_actual'], 'candidate' if advanced else 'base')


    def test_diagnostics_failure_or_second_interrupt_still_removes_worktree(self):
        module = runpy.run_path(os.path.join(helpers.SCRIPTS, 'merge'))
        main = module['main']
        for primary, expected in [(mergeflow.Refused('refused'), 2),
                                  (RuntimeError(), 3), (SystemExit(130), 130)]:
            for failure in [OSError(), SystemExit(130), KeyboardInterrupt()]:
                workdir = helpers.tmpdir(self)

                def run(args, state):
                    state.update(workdir=workdir)
                    raise primary

                with mock.patch.dict(main.__globals__, run=run), \
                        mock.patch.object(mergeflow, 'retain_refused_checks', side_effect=failure), \
                        mock.patch.object(mergeflow, 'remove_worktree') as remove, \
                        mock.patch.dict(main.__globals__, report_main=lambda *args: 'main unchanged'), \
                        contextlib.redirect_stderr(io.StringIO()) as stderr:
                    if isinstance(primary, SystemExit):
                        with self.assertRaises(SystemExit) as raised:
                            main(['work'])
                        self.assertEqual(raised.exception.code, expected)
                    else:
                        self.assertEqual(main(['work']), expected)
                remove.assert_called_once_with(workdir)
                self.assertIn('could not retain refused check diagnostics', stderr.getvalue())

    def test_retention_keeps_newest_ten_attempts(self):
        root, workdir = helpers.tmpdir(self), helpers.tmpdir(self)
        helpers.write(workdir, 'target/gates/merge-full.json', '{}')
        parent = os.path.join(root, 'target/gates/refused')
        helpers.write(root, 'target/gates/refused/.partial-abandoned/log', 'partial')
        for index in range(14):
            path = helpers.write(root, 'target/gates/refused/attempt-%02d/log' % index, 'old')
            os.utime(os.path.dirname(path), ns=(index + 1, index + 1))
        with mock.patch.object(mergeflow.common, 'ROOT', root):
            retained = mergeflow.retain_refused_checks(workdir)
        entries = {entry.name for entry in os.scandir(parent) if entry.is_dir()}
        self.assertEqual(len(entries), 10)
        self.assertFalse(os.path.exists(os.path.join(parent, '.partial-abandoned')))
        self.assertTrue({'attempt-%02d' % index for index in range(5, 14)} <= entries)
        self.assertTrue(os.path.isfile(os.path.join(retained, 'merge-full.json')))

    def test_interrupted_copy_never_publishes_a_complete_attempt(self):
        for failure in (OSError(), SystemExit(130), KeyboardInterrupt()):
            root, workdir = helpers.tmpdir(self), helpers.tmpdir(self)
            helpers.write(workdir, 'target/gates/merge-full.d/log', 'partial')
            original = mergeflow.shutil.copytree

            def interrupted(src, dst, **kwargs):
                original(src, dst, **kwargs)
                raise failure

            with mock.patch.object(mergeflow.common, 'ROOT', root), \
                    mock.patch.object(mergeflow.shutil, 'copytree', side_effect=interrupted):
                with self.assertRaises(type(failure)):
                    mergeflow.retain_refused_checks(workdir)
            parent = os.path.join(root, 'target/gates/refused')
            self.assertEqual(os.listdir(parent), ['.retention.lock'])

    def test_retention_copies_links_and_prunes_without_following_them(self):
        root, workdir, elsewhere = helpers.tmpdir(self), helpers.tmpdir(self), helpers.tmpdir(self)
        sentinel = helpers.write(elsewhere, 'keep', 'unrelated')
        logs = os.path.dirname(helpers.write(workdir, 'target/gates/merge-full.d/log', 'raw'))
        os.symlink(elsewhere, os.path.join(logs, 'link'))
        parent = os.path.join(root, 'target/gates/refused')
        os.makedirs(parent)
        os.symlink(elsewhere, os.path.join(parent, 'external'))
        for index in range(12):
            path = helpers.write(root, 'target/gates/refused/attempt-%02d/log' % index, 'old')
            os.symlink(elsewhere, os.path.join(os.path.dirname(path), 'link'))
            os.utime(os.path.dirname(path), ns=(index + 1, index + 1))
        with mock.patch.object(mergeflow.common, 'ROOT', root):
            retained = mergeflow.retain_refused_checks(workdir)
        self.assertTrue(os.path.islink(os.path.join(retained, 'merge-full.d/link')))
        self.assertTrue(os.path.islink(os.path.join(parent, 'external')))
        with open(sentinel) as saved:
            self.assertEqual(saved.read(), 'unrelated')

    def test_retention_never_prunes_through_a_symlinked_parent(self):
        root, workdir, elsewhere = helpers.tmpdir(self), helpers.tmpdir(self), helpers.tmpdir(self)
        helpers.write(workdir, 'target/gates/merge-full.json', '{}')
        for index in range(12):
            helpers.write(elsewhere, 'keep-%02d/log' % index, 'unrelated')
        os.makedirs(os.path.join(root, 'target/gates'))
        os.symlink(elsewhere, os.path.join(root, 'target/gates/refused'))
        with mock.patch.object(mergeflow.common, 'ROOT', root):
            with self.assertRaises(OSError):
                mergeflow.retain_refused_checks(workdir)
        self.assertEqual(len(os.listdir(elsewhere)), 12)

    def test_interrupted_prune_is_hidden_and_swept_on_next_save(self):
        for failure in (OSError(), SystemExit(130), KeyboardInterrupt()):
            root, workdir = helpers.tmpdir(self), helpers.tmpdir(self)
            helpers.write(workdir, 'target/gates/merge-full.json', '{}')
            for index in range(10):
                path = helpers.write(root, 'target/gates/refused/attempt-%02d/log' % index, 'old')
                os.utime(os.path.dirname(path), ns=(index + 1, index + 1))
            def interrupted(path):
                os.unlink(os.path.join(path, 'log'))
                raise failure

            with mock.patch.object(mergeflow.common, 'ROOT', root):
                with mock.patch.object(mergeflow.shutil, 'rmtree', side_effect=interrupted):
                    with self.assertRaises(type(failure)):
                        mergeflow.retain_refused_checks(workdir)
                parent = os.path.join(root, 'target/gates/refused')
                self.assertFalse(os.path.exists(os.path.join(parent, 'attempt-00')))
                self.assertTrue(os.path.isdir(os.path.join(parent, '.partial-prune-attempt-00')))
                mergeflow.retain_refused_checks(workdir)
                self.assertFalse(any(name.startswith('.partial-') for name in os.listdir(parent)))
                self.assertEqual(sum(e.is_dir() for e in os.scandir(parent)), 10)

    def test_symlink_check_precedes_parent_creation(self):
        for link in ('target', 'target/gates'):
            root, workdir, elsewhere = helpers.tmpdir(self), helpers.tmpdir(self), helpers.tmpdir(self)
            helpers.write(workdir, 'target/gates/merge-full.json', '{}')
            os.makedirs(os.path.dirname(os.path.join(root, link)), exist_ok=True)
            os.symlink(elsewhere, os.path.join(root, link))
            with mock.patch.object(mergeflow.common, 'ROOT', root):
                with self.assertRaises(OSError):
                    mergeflow.retain_refused_checks(workdir)
            self.assertEqual(os.listdir(elsewhere), [])

    def test_retention_lock_refuses_symlink(self):
        root, workdir, elsewhere = helpers.tmpdir(self), helpers.tmpdir(self), helpers.tmpdir(self)
        helpers.write(workdir, 'target/gates/merge-full.json', '{}')
        sentinel = helpers.write(elsewhere, 'keep', 'unchanged')
        parent = os.path.join(root, 'target/gates/refused')
        os.makedirs(parent)
        os.symlink(sentinel, os.path.join(parent, '.retention.lock'))
        with mock.patch.object(mergeflow.common, 'ROOT', root):
            with self.assertRaises(OSError):
                mergeflow.retain_refused_checks(workdir)
        with open(sentinel) as handle:
            self.assertEqual(handle.read(), 'unchanged')
        self.assertEqual(os.listdir(parent), ['.retention.lock'])
