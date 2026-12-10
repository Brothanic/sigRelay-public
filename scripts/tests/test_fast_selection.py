"""Conditional Fast selection, complete Full coverage and parallel failure reporting."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import helpers
import vector_registry
from lib import common, pathtriggers, testsrun


class FastSelectionTests(unittest.TestCase):
    def test_machinery_partitions_share_the_original_path_triggers(self):
        items = testsrun.load_items()
        machinery = [item for item in testsrun.items_for("fast", items) if item.get("start") == "scripts/tests"]
        self.assertEqual({item["id"] for item in machinery},
                         {"machinery", "machinery-merge", "machinery-merge-train", "machinery-integration"})
        for item in machinery:
            self.assertIn(item, testsrun.items_for("full", items))
            self.assertEqual(item["timeout"], 300)
            for path in ("core/wire/src/lib.rs", "app/flutter/lib/main.dart", "docs/architecture.md"):
                self.assertFalse(pathtriggers.matches(item, [path]), (item["id"], path))
            for path in ("scripts/check", "gates/tiers.toml", "tools/a.py", ".github/workflows/checks.yml",
                         "spec/v2.md", "test-vectors/v2_dev_2/kdf.tsv", "docs/regression-catalogue.json"):
                self.assertTrue(pathtriggers.matches(item, [path]), (item["id"], path))
        self.assertTrue(all(item["paths"] == machinery[0]["paths"] for item in machinery))

    def test_each_machinery_test_has_one_item_and_keeps_its_identity(self):
        items = [item for item in testsrun.items_for("fast", testsrun.load_items())
                 if item.get("start") == "scripts/tests"]
        for item in items:
            self.assertEqual(item.get("identity_prefix", item["id"]), "machinery")
        discovered = vector_registry.discover(common.ROOT, "scripts/tests")
        self.assertTrue(discovered)
        for test_id, module_file in discovered:
            self.assertIsNotNone(module_file, test_id)
            owners = [item["id"] for item in items if vector_registry.selected(item, test_id)]
            self.assertEqual(len(owners), 1, (test_id, owners))

    def test_relay_partitions_use_complementary_filters_in_both_profiles(self):
        items = testsrun.load_items()
        relay = [item for item in testsrun.items_for("fast", items) if item.get("workspace") == "relay"]
        full_only_by_profile = []
        for profile in ("default", "proto"):
            prefix = "relay-" + profile + "-fast-"
            parts = {item["id"][len(prefix):]: item for item in relay if item["id"].startswith(prefix)}
            self.assertEqual(set(parts), {"workspace", "rounds", "gate", "xids"})
            remainder = parts.pop("workspace")
            selected = [pattern for item in parts.values() for pattern in item["filters"]]
            self.assertEqual(len(selected), len(set(selected)))
            self.assertTrue(set(selected) <= set(remainder["skip"]))
            full_only = set(remainder["skip"]) - set(selected)
            full_only_by_profile.append(full_only)
            self.assertIn("recovery::", full_only)
            for item in parts.values():
                self.assertEqual(set(item["skip"]), full_only, item["id"])
            for item in [remainder, *parts.values()]:
                self.assertIsNone(item.get("paths"))
                self.assertEqual(item["args"], remainder["args"])
                self.assertEqual(item.get("identity_namespace"), "V2_DEV_2_PROTO" if profile == "proto" else None)
                self.assertEqual(item["test_threads"], 4)
                self.assertEqual(item["timeout"], 600)
                self.assertNotIn(item, testsrun.items_for("full", items))
        self.assertEqual(*full_only_by_profile)

    def test_branch_index_worktree_and_untracked_paths_and_missing_base(self):
        changes = ['base\n', 'core/wire/a.rs\0', 'scripts/check\0', 'scripts/check\0src/work.rs\0', 'tools/new.py\0']
        with mock.patch.object(common, 'git', side_effect=changes):
            self.assertEqual(pathtriggers.changed_paths(),
                             ['core/wire/a.rs', 'scripts/check', 'src/work.rs', 'tools/new.py'])
        with mock.patch.object(common, 'git', side_effect=common.GitError('missing')):
            self.assertIsNone(pathtriggers.changed_paths())

    def test_changes_cancelled_between_base_and_worktree_still_trigger(self):
        root = helpers.scratch_repo(self)
        for name in ('committed', 'staged'):
            helpers.write(root, 'scripts/' + name, 'base bytes')
        helpers.git(root, 'add', 'scripts')
        helpers.git(root, 'commit', '-qm', 'base')
        helpers.git(root, 'checkout', '-qb', 'work')

        helpers.write(root, 'scripts/committed', 'changed bytes')
        helpers.git(root, 'commit', '-qam', 'branch change')
        helpers.write(root, 'scripts/staged', 'changed bytes')
        helpers.git(root, 'add', 'scripts/staged')
        for name in ('committed', 'staged'):
            helpers.write(root, 'scripts/' + name, 'base bytes')

        with mock.patch.object(common, 'ROOT', root), \
                mock.patch.dict(os.environ, {'SIGRELAY_CHECK_BASE': 'main'}):
            self.assertEqual(pathtriggers.changed_paths(), ['scripts/committed', 'scripts/staged'])

    def test_parallel_modules_preserve_failure_and_subtest_identities(self):
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, 'test_a.py').write_text('import unittest\nclass T(unittest.TestCase):\n def test_bad(self):\n  for i in (1,2):\n   with self.subTest(i=i): self.fail("synthetic")\n')
            Path(folder, 'test_b.py').write_text('import unittest\nclass T(unittest.TestCase):\n def test_ok(self): pass\n')
            command = [sys.executable, os.path.join(common.ROOT, 'scripts/unittest-runner'), '--start', folder]
            outputs = []
            for workers in (1, 2, 3):
                run = subprocess.run(command + ['--workers', str(workers)], capture_output=True, timeout=30)
                self.assertEqual(run.returncode, 1)
                results, counts, problems = testsrun.parse_unittest(run.stdout.decode(), 'fixture')
                self.assertEqual(problems, [])
                self.assertEqual(counts, {'passed': 1, 'failed': 2, 'ignored': 0})
                outputs.append(results)
            self.assertEqual(outputs[0], outputs[1])

    def test_parallel_worker_death_fails_promptly(self):
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, 'test_dead.py').write_text(
                'import os, unittest\nclass T(unittest.TestCase):\n def test_die(self): os._exit(7)\n')
            run = subprocess.run([sys.executable, os.path.join(common.ROOT, 'scripts/unittest-runner'),
                                  '--start', folder, '--workers', '3'], capture_output=True, timeout=15)
            self.assertNotEqual(run.returncode, 0)
            self.assertIn('BrokenProcessPool', run.stderr.decode())

    def test_unmatched_exclude_is_an_error(self):
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, 'test_a.py').write_text(
                'import unittest\nclass T(unittest.TestCase):\n def test_ok(self): pass\n')
            command = [sys.executable, os.path.join(common.ROOT, 'scripts/unittest-runner'), '--start', folder]
            for pattern in ('test_a.T.renamed', 'test_missing.'):
                run = subprocess.run(command + ['--exclude', pattern], capture_output=True, timeout=15)
                self.assertEqual(run.returncode, 2)
                self.assertIn('matched no tests', run.stderr.decode())

    def test_exclusive_missing_override_and_empty_delta(self):
        with mock.patch.dict(os.environ, {'SIGRELAY_CHECK_BASE': 'missing'}), \
                mock.patch.object(common, 'git', side_effect=common.GitError('missing')) as git:
            self.assertIsNone(pathtriggers.changed_paths())
            self.assertEqual(git.call_count, 1)
            self.assertEqual(git.call_args.args, ('merge-base', 'missing', 'HEAD'))
        with mock.patch.object(common, 'git', side_effect=['head', '', '', '', '']):
            self.assertEqual(pathtriggers.changed_paths(), [])
        item = {'paths': ['scripts/']}
        self.assertFalse(pathtriggers.matches(item, ['scripts-other/check', 'core/scripts/check']))
        self.assertTrue(pathtriggers.matches(item, ['scripts/check']))

    def test_include_selection_keeps_identities_and_refuses_renamed_patterns(self):
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, 'test_selected.py').write_text(
                'import unittest\nclass T(unittest.TestCase):\n'
                ' def test_kept(self): pass\n def test_excluded(self): self.fail("must not execute")\n')
            base = [sys.executable, 'scripts/unittest-runner', '--start', folder,
                    '--include', 'test_selected.T.']
            run = subprocess.run(base + ['--exclude', 'test_selected.T.test_excluded'],
                                 cwd=common.ROOT, capture_output=True, text=True, timeout=15)
            self.assertEqual(run.returncode, 0, run.stderr)
            results, counts, problems = testsrun.parse_unittest(run.stdout, 'unchanged')
            self.assertEqual(results, {'unchanged::test_selected.T.test_kept': 'ok'})
            self.assertEqual(problems, [])
            missing = subprocess.run(base + ['--include', 'test_selected.T.renamed'],
                                     cwd=common.ROOT, capture_output=True, text=True, timeout=15)
            self.assertEqual(missing.returncode, 2)
            self.assertIn('matched no tests', missing.stderr)

    def test_include_selectors_are_evidence_configuration_and_validated(self):
        item = dict(id='partition', kind='python-unittest', tier='full', timeout=10,
                    start='fixture', include=['test_selected.T.'], identity_prefix='original')
        self.assertEqual(testsrun.item_config(item)['include'], item['include'])
        cmd, cwd = testsrun.command(item, True)
        self.assertEqual(cmd[-2:], ['--include', 'test_selected.T.'])
        for invalid in ('string', [None], ['']):
            with self.assertRaisesRegex(ValueError, 'include must contain'):
                testsrun.validate_items([dict(item, include=invalid)])
