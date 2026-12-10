"""Caches are gate-owned, provisionable, and fail with cause-specific diagnostics."""
import os
from pathlib import Path
import sys
import unittest
from unittest import mock

import helpers
from lib import cacheenv, common
from vector_checks import test_hpke_go as hpke


class GateCaches(unittest.TestCase):
    def test_inherited_caches_are_replaced_and_frozen_overrides_survive(self):
        with mock.patch.dict(os.environ, {name: '/unusable/inherited' for name in
                                         ('CARGO_HOME', 'GOCACHE', 'GOMODCACHE', 'GOPATH')}), \
                mock.patch.object(common.command, 'spawn') as launch, \
                mock.patch.object(common.command, 'release'), mock.patch.object(common, 'kill_group'):
            launch.return_value.communicate.return_value = (b'', b'')
            common.run(['fake'])
            env = launch.call_args.kwargs['env']
            for name, value in cacheenv.environment(common.ROOT).items():
                self.assertEqual(env[name], value)
            common.run(['fake'], env={'CARGO_HOME': '/explicit/frozen'})
            self.assertEqual(launch.call_args.kwargs['env']['CARGO_HOME'], '/explicit/frozen')

    def test_android_build_caches_require_explicit_lane_ownership(self):
        root = Path(helpers.tmpdir(self))
        env = dict(GIT_CEILING_DIRECTORIES=str(root), SIGRELAY_GATE_CACHE=str(root/'cache'), PUB_CACHE=str((root/'cache/pub').resolve()))
        with mock.patch.dict(os.environ, env):
            self.assertEqual(cacheenv.owned_build_caches(root/'repo', root/'build')['PUB_CACHE'], str((root/'cache/pub').resolve()))
            with mock.patch.dict(os.environ, PUB_CACHE='/unowned/cache'):
                with self.assertRaises(ValueError):
                    cacheenv.owned_build_caches(root/'repo', root/'build')

    def test_explicit_shared_cache_root(self):
        root = helpers.tmpdir(self)
        with mock.patch.dict(os.environ, SIGRELAY_GATE_CACHE=root):
            self.assertEqual(cacheenv.environment('/other/worktree')['CARGO_HOME'],
                             os.path.join(root, 'cargo'))

    def test_cache_filesystem_failure_names_cache_not_missing_modules(self):
        root = helpers.tmpdir(self)
        path = helpers.write(root, 'blocked', 'file, not directory')
        problem = cacheenv.writable({'GOCACHE': path}, ('GOCACHE',))
        self.assertIn('GOCACHE is not writable', problem)
        self.assertNotIn('dependency cache miss', problem)

    def test_go_replaces_inherited_build_and_module_caches(self):
        with mock.patch.dict(os.environ, GOCACHE='/unusable/build', GOMODCACHE='/unusable/modules'):
            env = hpke.go_environment(False)
        for name in ('GOCACHE', 'GOMODCACHE', 'GOPATH', 'CARGO_HOME'):
            self.assertEqual(env[name], cacheenv.environment(common.ROOT)[name])

    @unittest.skipUnless(helpers.have('go'), 'Go unavailable')
    def test_real_cold_offline_go_miss_names_exact_gate_provisioning(self):
        root = helpers.tmpdir(self)
        with mock.patch.object(common, 'ROOT', root), mock.patch.dict(os.environ, SIGRELAY_CHECK_ONLINE='0', SIGRELAY_GATE_CACHE=root):
            with self.assertRaisesRegex(AssertionError,
                    'offline Go dependency cache miss.*scripts/check --full --online --only hpke-independent-go'):
                hpke.GoHpkeVectors('test_pinned_module_reproduces_hpke_corpus').test_pinned_module_reproduces_hpke_corpus()

    def test_go_permission_failure_is_not_reported_as_offline_miss(self):
        with mock.patch.dict(os.environ, SIGRELAY_CHECK_ONLINE='0'), \
                mock.patch.object(hpke.common, 'run', return_value=(1, b'', b'permission denied', 0)):
            with self.assertRaisesRegex(AssertionError, 'Go filesystem permission failure'):
                hpke.GoHpkeVectors('test_pinned_module_reproduces_hpke_corpus').test_pinned_module_reproduces_hpke_corpus()
