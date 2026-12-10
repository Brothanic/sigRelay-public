"""CI pin consistency and environment probes use only local toolchains."""

import os
import unittest
from unittest import mock

import helpers
from lib import checkrun, cipins, common, go


class CiPinTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.tmpdir(self)
        with open(os.path.join(helpers.REPO, '.github/workflows/checks.yml')) as f:
            self.workflow = f.read().replace('63d339f0da5ab53635a56f2490a7984dfe12dfcff22ad749f63edaf590168445', 'a' * 64)
        helpers.write(self.root, 'gates/toolchains.toml', '[go]\nversion = "1.27.1"\nlinux_sha256 = "' + 'a' * 64 + '"\n')
        with open(os.path.join(helpers.REPO, 'gates/toolchains.toml')) as f:
            text = f.read()
        with open(os.path.join(self.root, 'gates/toolchains.toml'), 'a') as f:
            f.write('\n[flutter]' + text.split('[flutter]', 1)[1].split('[android_app]', 1)[0])
        pg_pin = 'gates/postgres-pin.toml'
        helpers.write(self.root, pg_pin, helpers.read(os.path.join(helpers.REPO, pg_pin)))
        helpers.write(self.root, 'rust-toolchain.toml', '[toolchain]\nchannel = "1.95.0"\n')
        for name, value in (("ROOT", self.root), ("GATES", os.path.join(self.root, "gates"))):
            patch = mock.patch.object(common, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    def check(self, workflow):
        helpers.write(self.root, '.github/workflows/checks.yml', workflow)
        return cipins.check()

    def test_matching_pins(self):
        self.assertEqual(self.check(self.workflow).status, 'pass')

    def test_each_mismatched_pin_fails(self):
        for old, new in (('1.27.1', '1.27.2'), ('a' * 64, 'b' * 64), ('1.95.0', '1.94.0')):
            with self.subTest(pin=old):
                self.assertEqual(self.check(self.workflow.replace(old, new)).status, 'fail')

    def test_missing_duplicate_dynamic_and_local_override_fail(self):
        for workflow in (self.workflow.replace('  GO_VERSION: "1.27.1"\n', ''),
                         self.workflow.replace('jobs:', '  GO_VERSION: "1.27.1"\njobs:'),
                         self.workflow.replace('"1.27.1"', '${{ vars.GO_VERSION }}'),
                         self.workflow + '  fast:\n    env:\n      GO_VERSION: "1.27.2"\n',
                         self.workflow + '  fast:\n    env: {GO_VERSION: "1.27.2"}\n',
                         self.workflow.replace('  GO_VERSION: "1.27.1"\n', '  X: "1.27.1"  # GO_VERSION: old\n')):
            with self.subTest(workflow=workflow):
                self.assertEqual(self.check(workflow).status, 'fail')
        os.remove(os.path.join(self.root, '.github/workflows/checks.yml'))
        self.assertEqual(cipins.check().status, 'fail')


    def test_install_usage_rejects_hardcoded_url_checksum_and_pin_writes(self):
        install = ('      - name: Install pinned tools\n        run: |\n'
                   '          curl -sSfL -o go.tgz "https://go.dev/dl/go${GO_VERSION}.linux-amd64.tar.gz"\n'
                   '          echo "${GO_SHA256}  go.tgz" | sha256sum -c -\n'
                   '          tar -xzf go.tgz -C "$RUNNER_TEMP"\n')
        self.assertEqual(self.check(self.workflow + install).status, 'pass')
        mutations = [install.replace('${GO_VERSION}', '1.27.2'),
                     install.replace('go.tgz', 'alternate.tar.gz').replace(
                         'https://go.dev/dl/go${GO_VERSION}', 'https://dl.google.com/go/go1.27.2'),
                     install.replace('${GO_SHA256}', 'b' * 64),
                     install.replace('          echo', '          # echo'),
                     install + '          GO_VERSION=1.27.2\n',
                     install + '          export RUST_TOOLCHAIN=1.94.0\n']
        for name in ('GO_VERSION', 'GO_SHA256', 'RUST_TOOLCHAIN'):
            mutations.extend([install + '          echo "' + name + '=replacement" >> "$GITHUB_ENV"\n',
                              install + '          cat >> "${GITHUB_ENV}" <<EOF\n' + name + '=replacement\nEOF\n'])
        for changed in mutations:
            with self.subTest(install=changed):
                self.assertEqual(self.check(self.workflow + changed).status, 'fail')

    def test_go_install_checks_order_in_each_install(self):
        lines = self.workflow.splitlines(keepends=True)
        downloads = [i for i, line in enumerate(lines) if 'curl -sSfL -o go.tgz' in line]
        self.assertEqual(len(downloads), 2)
        for download in downloads:
            for first in (download, download + 1):
                with self.subTest(download=download, first=first):
                    changed = lines.copy()
                    changed[first], changed[first + 1] = changed[first + 1], changed[first]
                    self.assertEqual(self.check(''.join(changed)).status, 'fail')

    def test_flutter_install_mutations_fail(self):
        for old, new in (('FLUTTER_VERSION: "3.41.6"', 'FLUTTER_VERSION: "3.41.5"'),
                         ('${FLUTTER_SHA256}', 'bad'),
                         ('tar -xJf flutter.tar.xz', '# tar -xJf flutter.tar.xz'),
                         ('releases/stable/linux/', 'flutter/stable/linux/')):
            self.assertEqual(self.check(self.workflow.replace(old, new)).status, 'fail')

    def test_workflow_env_rejects_unavailable_contexts(self):
        for context in ('runner', 'steps', 'job', 'env', 'needs', 'matrix', 'strategy'):
            for expression in (context + '.temp', context + "['temp']", 'toJSON(' + context + ')', '\n      ' + context + '.temp\n    '):
                with self.subTest(expression=expression):
                    workflow = self.workflow.replace('env:\n', 'env:\n  BAD: ${{ ' + expression + ' }}\n', 1)
                    self.assertEqual(self.check(workflow).status, 'fail')
        for expression in ('github.ref', 'secrets.VALUE', 'inputs.value', 'vars.VALUE', "format('runner.temp', github.ref)"):
            workflow = self.workflow.replace('env:\n', 'env:\n  OK: ${{ ' + expression + ' }}\n', 1)
            self.assertEqual(self.check(workflow).status, 'pass')

    def test_pub_cache_export_and_persistence_required_in_each_install(self):
        for command in ('export PUB_CACHE="$RUNNER_TEMP/pub-cache"',
                        'echo "PUB_CACHE=$PUB_CACHE" >> "$GITHUB_ENV"'):
            for count in (1, 2):
                with self.subTest(command=command, count=count):
                    changed = self.workflow.replace(command, '# removed', count)
                    self.assertEqual(self.check(changed).status, 'fail')
        changed = self.workflow.replace('echo "PUB_CACHE=$PUB_CACHE"', 'echo "PUB_CACHE=elsewhere"')
        self.assertEqual(self.check(changed).status, 'fail')

    def test_postgres_provisioning_and_pin_mutations_fail(self):
        for old, new in (
                ('POSTGRES_VERSION: "18.6"', 'POSTGRES_VERSION: "18.5"'),
                ('POSTGRES_SHA256: "555610', 'POSTGRES_SHA256: "000000'),
                ('run: python3 relay/postgres/build.py', 'run: true'),
                ('build-essential bison flex pkg-config', 'build-essential pkg-config'),
                ('target/gates/cache/postgres/engines/', '/tmp/unqualified'),
                ("hashFiles('relay/postgres/build.py', 'gates/postgres-pin.toml')", "hashFiles('Cargo.lock')")):
            with self.subTest(mutation=old):
                self.assertEqual(self.check(self.workflow.replace(old, new)).status, 'fail')
        for tier in ('Fast', 'Full', 'Long'):
            changed = self.workflow.replace('- name: Provision qualified PostgreSQL', '- name: ' + tier + ' tier', 1)
            self.assertEqual(self.check(changed).status, 'fail')

    def test_postgres_dependencies_and_cache_precede_provisioning(self):
        for name in ('Install PostgreSQL build dependencies', 'Cache qualified PostgreSQL build'):
            changed = self.workflow.replace('- name: ' + name, '- name: removed', 1)
            self.assertEqual(self.check(changed).status, 'fail')
            lines = self.workflow.splitlines(keepends=True)
            start = next(i for i, line in enumerate(lines) if line.strip() == '- name: ' + name)
            end = next(i for i in range(start + 1, len(lines)) if lines[i].startswith('      - name:'))
            block = lines[start:end]
            del lines[start:end]
            target = next(i for i, line in enumerate(lines) if line.strip() == '- name: Fast tier')
            lines[target:target] = block
            self.assertEqual(self.check(''.join(lines)).status, 'fail')

    def test_fast_and_full_include_pin_check(self):
        for tier in ('fast', 'full'):
            with mock.patch.object(cipins, 'check', return_value='checked') as check:
                self.assertEqual(dict(checkrun.plan(tier, False, None))['ci-pins']({}), 'checked')
                check.assert_called_once_with()

    def test_go_environment_record_probe_is_local(self):
        with mock.patch.object(common, 'run', return_value=(0, b'go version go1.27.1 darwin/arm64', b'', 0)) as run, \
                mock.patch.object(checkrun.deps, 'cargo_workspaces', return_value=[]), \
                mock.patch.object(common, 'hardware', return_value={}):
            record = checkrun.environment('fast', True)
        calls = [call for call in run.call_args_list if call.args[0] == ['go', 'version']]
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0].kwargs['env'], {'GOTOOLCHAIN': 'local'})
        self.assertIn('go1.27.1', record['tools']['go'])

    def test_explicit_goroot_matches_release_or_fails_closed(self):
        with mock.patch.dict(os.environ, {'GOROOT': self.root}):
            for version, matches in (('go1.27.1\ntime 2026-01-01\n', True), ('go1.27.2\n', False), ('', False)):
                helpers.write(self.root, 'VERSION', version)
                self.assertEqual(go.root_matches('1.27.1'), matches)
            os.remove(os.path.join(self.root, 'VERSION'))
            self.assertFalse(go.root_matches('1.27.1'))
        with mock.patch.dict(os.environ, {'GOROOT': ''}):
            self.assertTrue(go.root_matches('1.27.1'))


if __name__ == '__main__':
    unittest.main()
