"""Build and lint the exact binaries used by Full measurement tests."""
from pathlib import Path
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]


class MeasurementBuilds(unittest.TestCase):
    def test_native_session_targets(self):
        commands = [
            ['cargo', 'build', '--manifest-path', 'relay/Cargo.toml', '-p',
             'sigrelay-measure-host', '--bin', 'session-edge', '--no-default-features',
             '--features', 'session-edge'],
            ['cargo', 'build', '--manifest-path', 'client/native/Cargo.toml', '--bin',
             'proto-peer', '--no-default-features', '--features', 'proto-network,proto-cli'],
        ]
        for command in commands:
            lint = command.copy()
            lint[1] = 'clippy'
            result = subprocess.run(lint + ['--offline', '--locked', '--', '-D', 'warnings',
                                            '-A', 'clippy::disallowed_methods',
                                            '-A', 'clippy::disallowed_types'],
                                    cwd=ROOT, capture_output=True, timeout=900)
            self.assertEqual(result.returncode, 0, 'native session target lint failed')
            result = subprocess.run(command + ['--offline', '--locked'], cwd=ROOT,
                                    capture_output=True, timeout=900)
            self.assertEqual(result.returncode, 0, 'native session target build failed')
        # Compile the test harness inside the build budget, before either session
        # clock/cluster starts. The later 300 s bound covers execution with warm artifacts.
        result = subprocess.run(['cargo', 'test', '--offline', '--locked', '--no-run',
                                 '--manifest-path', 'client/native/Cargo.toml', '--lib',
                                 '--no-default-features', '--features', 'proto-network'],
                                cwd=ROOT, capture_output=True, timeout=900)
        self.assertEqual(result.returncode, 0, 'native session test build failed')

    def test_production_builds_exclude_the_relay_test_hooks(self):
        """META042 CLOCK (decision CLOCK-D3): the adapter's labelled test relay clock and test host exist only under
        its `test-hooks` feature. Neither the adapter's own configurations nor the session edge (production relay
        time) resolve that feature; only the proto fixture host enables it, labelled."""
        def features(args):
            result = subprocess.run(
                ['cargo', 'tree', '--offline', '--locked', '--manifest-path', 'relay/Cargo.toml',
                 '-e', 'normal,features', '-i', 'sigrelay-relay-postgres', '--depth', '1'] + args,
                cwd=ROOT, capture_output=True, timeout=120)
            self.assertEqual(result.returncode, 0, 'feature resolution failed')
            return result.stdout.decode()
        for args in (['-p', 'sigrelay-relay-postgres'],
                     ['-p', 'sigrelay-relay-postgres', '--no-default-features', '--features', 'v2-dev-2-proto'],
                     ['-p', 'sigrelay-measure-host', '--no-default-features', '--features', 'session-edge']):
            out = features(args)
            self.assertIn('sigrelay-relay-postgres v', out)
            self.assertNotIn('"test-hooks"', out, ' '.join(args))
        fixture = features(['-p', 'sigrelay-measure-host', '--no-default-features', '--features',
                            'v2-dev-2-proto'])
        self.assertIn('"test-hooks"', fixture, 'the probe no longer sees the feature')

    def test_native_sender(self):
        command = ['cargo', 'build', '--locked', '--offline', '--manifest-path',
                   'client/native/Cargo.toml', '--no-default-features', '--features',
                   'proto-cli', '--bin', 'proto-sender']
        result = subprocess.run(command, cwd=ROOT, capture_output=True, timeout=300)
        self.assertEqual(result.returncode, 0, 'native smoke build failed (details suppressed)')

    def test_postgres_host(self):
        command = ['cargo', 'build', '--locked', '--offline', '--manifest-path',
                   'relay/Cargo.toml', '-p', 'sigrelay-measure-host',
                   '--no-default-features', '--features', 'v2-dev-2-proto']
        result = subprocess.run(command, cwd=ROOT, capture_output=True, timeout=300)
        self.assertEqual(result.returncode, 0, 'development host build failed')
