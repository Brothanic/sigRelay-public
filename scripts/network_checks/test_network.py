"""Compile feature boundaries, strict linting and independent fixture reproduction."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import cacheenv, common, sessionbuild

ROOT = Path(__file__).resolve().parents[2]


class NetworkBuilds(unittest.TestCase):
    def run_cargo(self, args, cwd, extra_env=None):
        env = cacheenv.environment(ROOT)
        env['CARGO_TARGET_DIR'] = str(ROOT / 'target/network-probes')
        env.update(extra_env or {})
        code, out, err, _ = common.run(
            ['cargo', *args] + ([] if os.environ.get('SIGRELAY_CHECK_ONLINE') == '1'
                                else ['--offline']),
            cwd=cwd, env=env, timeout=300)
        # Compiler diagnostics describe public types/source, never account data.
        return code, (out + (err or b'')).decode(errors='replace')

    def lint(self, workspace, package):
        # Keep Cargo flags before `--`, where rustc/Clippy arguments begin.
        args = ['clippy', '--locked', '-p', package, '--all-targets',
                '--no-default-features', '--features', 'proto-network']
        if os.environ.get('SIGRELAY_CHECK_ONLINE') != '1':
            args.append('--offline')
        code, out, err, _ = common.run(
            ['cargo', *args, '--', '-D', 'warnings', '-A', 'clippy::disallowed_methods',
             '-A', 'clippy::disallowed_types'], cwd=ROOT / workspace,
            env=cacheenv.environment(ROOT), timeout=300)
        self.assertEqual(code, 0, (out + (err or b'')).decode(errors='replace'))

    def test_store_strict_clippy(self):
        self.lint('core', 'sigrelay-store')

    def test_native_strict_clippy(self):
        self.lint('client/native', 'sigrelay-native')

    def test_crypto_feature_matrix(self):
        # Primary workspace package: -D warnings reaches crypto itself. Exercise
        # client-only and validator-only without feature unification from users.
        # The relay-only pair is registered separately as crypto-relay-only.
        for profile in ('v2-dev-2', 'v2-dev-2-proto'):
            for role in ('', ',client'):
                features = profile + role
                for command, extra in (
                        ('test', ['--lib']),
                        ('clippy', ['--all-targets', '--', '-D', 'warnings',
                                    '-A', 'clippy::disallowed_methods',
                                    '-A', 'clippy::disallowed_types'])):
                    with self.subTest(features=features, command=command):
                        args = [command, '--locked', '-p', 'sigrelay-crypto',
                                '--no-default-features', '--features', features]
                        if os.environ.get('SIGRELAY_CHECK_ONLINE') != '1':
                            args.append('--offline')
                        code, out, err, _ = common.run(
                            ['cargo', *args, *extra], cwd=ROOT / 'core',
                            env=cacheenv.environment(ROOT), timeout=300)
                        self.assertEqual(code, 0, (out + (err or b'')).decode(errors='replace'))

    def isolation(self, workspace, package, profiles, probe, diagnostic, extra_env=None):
        # Temporary projects are removed even on assertion/compile failure.
        for features, visible in profiles:
            with self.subTest(features=features), tempfile.TemporaryDirectory(
                    prefix='network-isolation-') as tmp:
                project = Path(tmp)
                (project / 'src').mkdir()
                dependency = {'path': str(ROOT / workspace)}
                if features is not None:
                    dependency.update({'default-features': False, 'features': features})
                manifest = ('[workspace]\n[package]\nname="network-probe"\n'
                            'version="0.0.0"\nedition="2021"\n[dependencies]\n')
                # JSON inline objects become TOML inline tables via key separators.
                fields = ', '.join(k + '=' + json.dumps(v) for k, v in dependency.items())
                (project / 'Cargo.toml').write_text(manifest + package + '={' + fields + '}\n')
                lock = 'core/Cargo.lock' if workspace == 'core/store' else 'client/native/Cargo.lock'
                shutil.copyfile(ROOT / lock, project / 'Cargo.lock')
                source = project / 'src/main.rs'
                source.write_text('fn main() { let _ = std::mem::size_of::<' + package.replace('-', '_') + '::Error>(); }\n')
                code, output = self.run_cargo(['check'], project, extra_env)
                self.assertEqual(code, 0, output)  # Positive control precedes negative probe.
                for use in probe:
                    source.write_text(use)
                    code, output = self.run_cargo(['check', '--locked'], project, extra_env)
                    self.assertEqual(code, 0 if visible else 101, output)
                    if not visible:
                        self.assertTrue(any(d in output for d in diagnostic), output)

    def test_store_api_isolation(self):
        self.isolation('core/store', 'sigrelay-store',
                       [(None, False), (['v2-dev-2-proto', 'proto-authority'], False),
                        (['proto-network'], True)],
                       ['fn main() { let _ = std::mem::size_of::<sigrelay_store::network_authority::NetworkAuthority>(); }\n',
                        'fn main() { let _ = std::mem::size_of::<sigrelay_store::protected::network::NetworkStore<(),(),()>>(); }\n'],
                       ['could not find `network_authority`', 'could not find `network`'])

    def test_relay_postgres_test_hooks_isolation(self):
        # META042 C4B-SOL-02: the admission fault hook, its stage type and the Q3 fault exist only with the
        # `test-hooks` feature (the adapter's own test builds); a production consumer cannot name them.
        probes = [
            'fn main() { let _ = sigrelay_relay_postgres::Store::set_admission_hook; }\n',
            'fn main() { let _ = std::mem::size_of::<sigrelay_relay_postgres::custody::Stage>(); }\n',
            'fn main() { let _ = sigrelay_relay_postgres::maintenance::Maintenance::fail_next_map_q3; }\n',
            # META042 C5a: the round fixtures (fault injection, elapsed-clock advance, record view) likewise.
            'fn main() { let _ = sigrelay_relay_postgres::maintenance::Maintenance::inject; }\n',
            'fn main() { let _ = sigrelay_relay_postgres::maintenance::Maintenance::advance_elapsed; }\n',
            'fn main() { let _ = std::mem::size_of::<sigrelay_relay_postgres::maintenance::RecordView>(); }\n',
        ]
        for features, defaults, visible in ((None, True, False), (['v2-dev-2-proto'], False, False),
                                            (['test-hooks'], True, True)):
            with self.subTest(features=features), tempfile.TemporaryDirectory(
                    prefix='relay-hooks-isolation-') as tmp:
                project = Path(tmp)
                (project / 'src').mkdir()
                dependency = {'path': str(ROOT / 'relay/postgres')}
                if features is not None:
                    dependency.update({'default-features': defaults, 'features': features})
                fields = ', '.join(k + '=' + json.dumps(v) for k, v in dependency.items())
                (project / 'Cargo.toml').write_text(
                    '[workspace]\n[package]\nname="relay-hooks-probe"\nversion="0.0.0"\nedition="2021"\n'
                    '[dependencies]\nsigrelay-relay-postgres={' + fields + '}\n')
                shutil.copyfile(ROOT / 'relay/Cargo.lock', project / 'Cargo.lock')
                source = project / 'src/main.rs'
                source.write_text('fn main() { let _ = sigrelay_relay_postgres::Store::connect; }\n')
                code, output = self.run_cargo(['check'], project)
                self.assertEqual(code, 0, output)  # Positive control precedes the negative probes.
                for use in probes:
                    source.write_text(use)
                    code, output = self.run_cargo(['check', '--locked'], project)
                    self.assertEqual(code, 0 if visible else 101, output)
                    if not visible:
                        self.assertTrue(any(d in output for d in ('E0599', 'E0412', 'E0425', 'E0433',
                                                                  'cannot find')), output)

    def test_store_network_share_pin_construction_is_private(self):
        # No client/relay role: proto-network must not unseal SharePin (U3c).
        with tempfile.TemporaryDirectory(prefix='network-share-pin-') as tmp:
            project = Path(tmp)
            (project / 'src').mkdir()
            manifest = ('[workspace]\n[package]\nname="share-pin-probe"\n'
                        'version="0.0.0"\nedition="2021"\n[dependencies]\n')
            for package, path, features in (
                    ('sigrelay-store', 'core/store', ['proto-network']),
                    ('sigrelay-crypto', 'core/crypto', ['v2-dev-2-proto'])):
                manifest += (package + '={path=' + json.dumps(str(ROOT / path))
                             + ', default-features=false, features='
                             + json.dumps(features) + '}\n')
            (project / 'Cargo.toml').write_text(manifest)
            shutil.copyfile(ROOT / 'core/Cargo.lock', project / 'Cargo.lock')
            source = project / 'src/main.rs'
            source.write_text('fn main() { let _ = std::mem::size_of::<'
                              'sigrelay_crypto::login::SharePin>(); }\n')
            code, output = self.run_cargo(['check'], project)
            self.assertEqual(code, 0, output)
            source.write_text(
                'fn main() { let _ = sigrelay_crypto::login::SharePin { '
                'device: [0; 32], key_id: [0; 32], generation: 1, '
                'public_key: [0; 1216], binding_digest: [0; 48] }; }\n')
            code, output = self.run_cargo(['check', '--locked'], project)
            self.assertEqual(code, 101, output)
            self.assertIn('E0639', output)
            self.assertIn('non-exhaustive', output)

    def test_native_api_isolation(self):
        self.isolation('client/native', 'sigrelay-native',
                       [(None, False), (['proto-app'], False), (['proto-network'], True)],
                       ['fn main() { let _ = sigrelay_native::lifecycle::network::NETWORK_NAMESPACE; }\n',
                        'fn main() { let _ = std::mem::size_of::<sigrelay_native::lifecycle::network::NetworkAccount<()>>(); }\n'],
                       ['could not find `lifecycle`', 'could not find `network`'])

    def test_benchmark_api_isolation(self):
        self.isolation('client/native', 'sigrelay-native',
                       [(None, False), (['proto-app'], False), (['proto-network'], True)],
                       ['fn main() { let _ = sigrelay_native::benchmark::PREFIX; }\n'],
                       ['could not find `benchmark`'])

    def test_compiled_app_api_isolation(self):
        self.isolation('client/native', 'sigrelay-native',
                       [(None, False), (['proto-app'], False), (['proto-network'], False)],
                       ['fn main() { let _ = sigrelay_native::network_app::Config::compiled(); }\n'],
                       ['could not find `network_app`'])

    def test_compiled_app_api_is_visible_with_public_config(self):
        code, out, err, _ = common.run(
            ['cargo', 'build', '--offline', '--locked', '--manifest-path',
             'client/native/Cargo.toml', '--bin', 'proto-peer', '--no-default-features',
             '--features', 'proto-network,proto-cli'], timeout=300)
        self.assertEqual(code, 0, (out + err).decode(errors='replace'))
        with sessionbuild.fixture(ROOT / 'target/session-config') as config:
            self.isolation('client/native', 'sigrelay-native',
                           [(['proto-network-app'], True)],
                           ['fn main() { let _ = sigrelay_native::network_app::Config::compiled(); }\n'],
                           [], {'SIGRELAY_NETWORK_CONFIG': str(config)})

    def test_default_and_reference_dependency_isolation(self):
        for features in (None, 'proto-app'):
            args = ['tree', '--locked', '--manifest-path', 'client/native/Cargo.toml', '-e', 'normal']
            if features: args += ['--no-default-features', '--features', features]
            code, output = self.run_cargo(args, ROOT)
            self.assertEqual(code, 0, output)
            self.assertNotIn('sigrelay-session-public', output)

    def test_release_exclusion(self):
        code, output = self.run_cargo(
            ['check', '--locked', '--release', '-p', 'sigrelay-store',
             '--no-default-features', '--features', 'proto-network'], ROOT / 'core')
        self.assertEqual(code, 101, output)
        self.assertIn('PROTO network storage is release-excluded', output)

    def test_independent_fixture(self):
        code, out, err, _ = common.run(
            [sys.executable, '-I', 'core/store/src/protected/network/generate_fixture.py', '--check'],
            cwd=ROOT, timeout=30)
        self.assertEqual(code, 0, (out + (err or b'')).decode(errors='replace'))
