"""Two independent native endpoint processes over the public-only TLS/PG edge."""
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'relay/postgres'))


class NativeSession(unittest.TestCase):
    def test_public_only_bidirectional_restart(self):
        import cluster
        # This also guards future feature drift: the edge must have no client/store.
        tree = subprocess.run(['cargo', 'tree', '--offline', '--locked', '--manifest-path',
                               'relay/Cargo.toml', '-p', 'sigrelay-measure-host',
                               '--no-default-features', '--features', 'session-edge',
                               '-e', 'normal'], cwd=ROOT, capture_output=True, timeout=30)
        self.assertEqual(tree.returncode, 0)
        for forbidden in (b'sigrelay-native', b'sigrelay-store', b'sigrelay-ffi',
                          b'sigrelay-relay-conformance'):
            self.assertNotIn(forbidden, tree.stdout)
        features = subprocess.run(['cargo', 'tree', '--offline', '--locked', '--manifest-path',
                                   'relay/Cargo.toml', '-p', 'sigrelay-measure-host',
                                   '--no-default-features', '--features', 'session-edge',
                                   '-e', 'features'], cwd=ROOT, capture_output=True, timeout=30)
        self.assertEqual(features.returncode, 0)
        self.assertNotIn(b'sigrelay-crypto feature "client"', features.stdout)
        # Compile before the 300 s session watchdog and before starting PostgreSQL.
        # The outer gate item watchdog still bounds this preparation step.
        self.run_session(['cargo', 'test', '--offline', '--locked', '--manifest-path',
                          'client/native/Cargo.toml', '--lib', '--no-default-features',
                          '--features', 'proto-network', '--no-run'], dict(os.environ),
                         timeout=None)
        info = None
        with tempfile.TemporaryDirectory(prefix='session-tls-') as temp:
            tls = Path(temp)
            tls.chmod(0o700)
            def openssl(args):
                result = subprocess.run(['openssl', *args], cwd=tls,
                                        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                        timeout=30)
                self.assertEqual(result.returncode, 0, 'synthetic TLS setup failed')
                for path in tls.iterdir():
                    path.chmod(0o600)
            openssl(['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '1',
                     '-subj', '/CN=U10 test CA', '-keyout', 'ca-key.pem', '-out', 'ca.pem',
                     '-addext', 'basicConstraints=critical,CA:TRUE'])
            openssl(['req', '-new', '-newkey', 'rsa:2048', '-nodes', '-subj', '/CN=localhost',
                     '-keyout', 'leaf-key.pem', '-out', 'leaf.csr'])
            (tls / 'extensions').write_text('subjectAltName=DNS:localhost\nbasicConstraints=critical,CA:FALSE\nextendedKeyUsage=serverAuth\n')
            openssl(['x509', '-req', '-in', 'leaf.csr', '-CA', 'ca.pem', '-CAkey', 'ca-key.pem',
                     '-CAcreateserial', '-days', '1', '-extfile', 'extensions', '-out', 'leaf.pem'])
            (tls / 'ca-key.pem').unlink()
            openssl(['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '1',
                     '-subj', '/CN=Wrong CA', '-keyout', 'wrong-key.pem', '-out', 'wrong.pem',
                     '-addext', 'basicConstraints=critical,CA:TRUE'])
            openssl(['x509', '-in', 'wrong.pem', '-outform', 'DER', '-out', 'wrong.der'])
            (tls / 'wrong-key.pem').unlink()
            for name in ('ca', 'leaf'):
                openssl(['x509', '-in', name + '.pem', '-outform', 'DER', '-out', name + '.der'])
            openssl(['pkcs8', '-topk8', '-nocrypt', '-in', 'leaf-key.pem', '-outform', 'DER',
                     '-out', 'leaf-key.der'])
            name = 'lifecycle::network::tests::session::'
            cap = name + 'failures::live_connection_cap_reports_without_stop'
            pending = name + 'pending_restart::sender_exit_then_reopen_on_an_independent_pair'
            # Each edge boot initializes a fresh PostgreSQL namespace: one cluster per serving invocation.
            for label, only in (('main', None), ('connection-cap', cap), ('pending-restart', pending)):
                try:
                    info = cluster.start()
                    env = dict(os.environ, SR_SESSION_SOCKET=info['socket'],
                               SR_SESSION_PGPORT=str(info['port']), SR_SESSION_TLS=str(tls),
                               SR_SESSION_EDGE=str(ROOT / 'relay/target/debug/session-edge'),
                               SR_SESSION_PEER=str(ROOT / 'client/native/target/debug/proto-peer'))
                    command = ['cargo', 'test', '--offline', '--locked', '--manifest-path',
                               'client/native/Cargo.toml', '--lib', '--no-default-features',
                               '--features', 'proto-network', only or name,
                               '--', '--ignored', '--test-threads=1']
                    command += ['--exact'] if only else ['--skip', cap, '--skip', pending]
                    self.run_session(command, env, label=label)
                finally:
                    if info:
                        cluster.stop(info['folder'])
                        shutil.rmtree(info['folder'])
                        shutil.rmtree(info['socket'])
                        info = None

    def run_session(self, command, env, timeout=300, label=None):
        started = time.monotonic()
        with subprocess.Popen(command, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, start_new_session=True) as process:
            try:
                stdout, stderr = process.communicate(timeout=timeout)
            except BaseException:
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.communicate(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.communicate(timeout=5)
                raise
            # Rust assertions never format records, text or private data.
            self.assertEqual(process.returncode, 0, stdout.decode(errors='replace') +
                             stderr.decode(errors='replace'))
        if label:
            # Each invocation's own time against the watchdog that bounds it, for the gate's raw log.
            elapsed = time.monotonic() - started
            print('\nsession invocation %s: %.1f s of the %d s watchdog (%.0f%%)'
                  % (label, elapsed, timeout, 100 * elapsed / timeout), file=sys.stderr, flush=True)
