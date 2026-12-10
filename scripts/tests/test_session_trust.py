"""Fresh transport-only credentials, private modes, destructive key handoff."""
import importlib.util
from pathlib import Path
import stat
import tempfile
import unittest
from unittest import mock
import helpers
spec = importlib.util.spec_from_file_location('trust', Path(helpers.REPO) / 'tools/u10-session/trust.py')
trust = importlib.util.module_from_spec(spec)
spec.loader.exec_module(trust)

class SessionTrust(unittest.TestCase):
    def test_fresh_ca_one_leaf_private_modes_and_take_key(self):
        with tempfile.TemporaryDirectory() as temp:
            a, b = Path(temp) / 'a', Path(temp) / 'b'
            trust.issue_tls(a)
            trust.issue_tls(b)
            self.assertNotEqual((a / 'ca.der').read_bytes(), (b / 'ca.der').read_bytes())
            self.assertFalse((a / 'ca-key.pem').exists())
            self.assertFalse((a / 'leaf-key.pem').exists())
            self.assertEqual(stat.S_IMODE(a.stat().st_mode), 0o700)
            for file in a.iterdir():
                self.assertEqual(stat.S_IMODE(file.stat().st_mode), 0o600)
            with trust.take_leaf_key(a) as key:
                self.assertFalse((a / 'leaf-key.der').exists())
                self.assertTrue(0 < len(key.read(16385)) <= 16384)
            with self.assertRaises(FileNotFoundError):
                with trust.take_leaf_key(a):
                    pass
            with self.assertRaises(FileExistsError):
                trust.issue_tls(a)

    def test_issuance_failure_removes_all_private_keys(self):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp) / 'failure'
            original = trust.subprocess.run
            def fail_leaf(command, **kwargs):
                if 'ca' in command and '-batch' in command:
                    return mock.Mock(returncode=1)
                return original(command, **kwargs)
            with mock.patch.object(trust.subprocess, 'run', side_effect=fail_leaf):
                with self.assertRaises(RuntimeError):
                    trust.issue_tls(directory)
            for name in ('ca-key.pem', 'leaf-key.pem', 'leaf-key.der'):
                self.assertFalse((directory / name).exists())
