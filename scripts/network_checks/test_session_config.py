"""Compiled config/normal TLS verifier and missing-config build rejection."""
import os
from pathlib import Path
import sys
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import common, sessionbuild


class SessionConfig(unittest.TestCase):
    def test_compiled_config_and_tls_fail_closed(self):
        root = Path(common.ROOT)
        command = ['cargo', 'build', '--offline', '--locked', '--manifest-path', 'client/native/Cargo.toml',
                   '--bin', 'proto-peer', '--no-default-features', '--features', 'proto-network,proto-cli']
        code, out, err, _ = common.run(command, timeout=300)
        self.assertEqual(code, 0, (out + err).decode(errors='replace'))
        with sessionbuild.fixture(root / 'target/session-config') as config:
            env = {'SIGRELAY_NETWORK_CONFIG': str(config), 'SIGRELAY_TEST_TLS': str(config.parent)}
            args = ['cargo', 'test', '--offline', '--locked', '--manifest-path', 'client/native/Cargo.toml',
                    '--lib', '--no-default-features', '--features', 'proto-network-app', 'network_app']
            code, out, err, _ = common.run(args, env=env, timeout=300)
            self.assertEqual(code, 0, (out + err).decode(errors='replace'))
            output = out.decode(errors='replace')
            for name in ('config_rejects_truncation_mutation_and_trailing_bytes', 'create_open_login_state_and_no_reference_fallback', 'association_binds_whole_public_config_and_shared_trust_digest', 'phone_host_rejects_an_endpoint_different_from_compiled', 'python_cross_encoding_and_kind_one_decode'):
                self.assertIn('network_app::tests::network_app_'+name+' ... ok', output)
            for name in ('positive', 'wrong_ca', 'wrong_name', 'leaf_expired_under_valid_ca', 'not_yet_valid', 'plaintext'):
                self.assertIn('transport::network_app_tls::network_app_tls_'+name+' ... ok', output)
            self.assertIn('16 passed; 0 failed', output)
            args[1] = 'clippy'
            args.remove('network_app')
            code, out, err, _ = common.run(args + ['--', '-D', 'warnings',
                '-A', 'clippy::disallowed_methods', '-A', 'clippy::disallowed_types'], env=env, timeout=300)
            self.assertEqual(code, 0, (out + err).decode(errors='replace'))
        # Empty value rejects independently of an inherited ambient build config.
        command = ['cargo', 'check', '--offline', '--locked', '--manifest-path', 'client/native/Cargo.toml',
                   '--no-default-features', '--features', 'proto-network-app']
        code, out, err, _ = common.run(command, env={'SIGRELAY_NETWORK_CONFIG': ''}, timeout=300)
        self.assertEqual(code, 101)
        self.assertIn(b'network APK requires readable public config; no default or fallback', out + err)
