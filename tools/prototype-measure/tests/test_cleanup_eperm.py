"""Measurement children must be reaped before ignoring a denied cleanup signal."""
import errno
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from driver import ReferenceDriver
from postgres_smoke import Host


class CleanupPermissionTests(unittest.TestCase):
    def test_reference_driver_denial_waits_for_exit_or_fails_closed(self):
        for exits in (True, False):
            driver = ReferenceDriver('unused')
            proc = driver.proc = Mock(returncode=None)
            denied = PermissionError(errno.EPERM, 'exiting')
            proc.kill.side_effect = denied
            proc.wait.side_effect = [subprocess.TimeoutExpired('child', 5),
                                    0 if exits else subprocess.TimeoutExpired('child', 5), 0]
            if exits:
                driver.__exit__(None, None, None)
            else:
                with self.assertRaises(PermissionError) as caught:
                    driver.__exit__(None, None, None)
                self.assertIs(caught.exception, denied)
            proc.wait.assert_any_call(timeout=5)

    def test_host_denial_waits_before_retiring_ownership(self):
        for exits in (True, False):
            with tempfile.TemporaryDirectory() as folder:
                host = Host(Path('unused'), Path(folder))
                proc = host.proc = Mock(pid=123, returncode=None)
                proc.poll.return_value = None
                # The command failure enters forced cleanup before normal wait.
                host.command = Mock(side_effect=ValueError('stop failed'))
                denied = PermissionError(errno.EPERM, 'exiting')
                receipt = Path(folder)/'owned-host.json'
                receipt.write_text('owned')
                def reap(timeout):
                    self.assertTrue(receipt.exists())
                    self.assertEqual(timeout, 5)
                    if not exits:
                        raise subprocess.TimeoutExpired('child', 5)
                    proc.returncode = 0
                    return 0
                proc.wait.side_effect = reap
                with patch('postgres_smoke.os.killpg', side_effect=denied), \
                        patch('postgres_smoke.edge_exited', side_effect=lambda pid, **kw: pid is None):
                    with self.assertRaises(ValueError if exits else PermissionError) as caught:
                        host.__exit__(None, None, None)
                if not exits:
                    self.assertIs(caught.exception, denied)
                self.assertEqual(receipt.exists(), not exits)
                proc.wait.assert_any_call(timeout=5)
