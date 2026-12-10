"""A denied group signal is safe only after the owned child is reaped."""
import errno
import signal
import subprocess
import sys
import unittest
from unittest import mock

import helpers
from lib import common, rustfmt


class CleanupPermissionTests(unittest.TestCase):
    def test_group_denial_waits_for_exit_at_both_escalation_steps(self):
        for sig in (signal.SIGTERM, signal.SIGKILL):
            with self.subTest(sig=sig):
                proc = mock.Mock(pid=123, returncode=None)
                def signal_group(pid, sent):
                    self.assertEqual(pid, proc.pid)
                    if sent == sig:
                        self.assertIsNone(proc.returncode)
                        raise PermissionError(errno.EPERM, 'exiting')
                def reap(timeout):
                    self.assertIn(timeout, (3, 5))
                    proc.returncode = 0
                    return 0
                # For KILL denial, the TERM wait must first expire.
                proc.wait.side_effect = ([subprocess.TimeoutExpired('child', 3), 0, 0]
                                         if sig == signal.SIGKILL else reap)
                with mock.patch.object(common.os, 'killpg', side_effect=signal_group) as kill, \
                        mock.patch.dict(common.os.environ, SIGRELAY_RUN_GRACE='3'):
                    common.kill_group(proc)
                self.assertEqual(kill.call_args_list,
                                 [mock.call(123, signal.SIGTERM), mock.call(123, signal.SIGKILL)])
                self.assertIn(mock.call(timeout=5), proc.wait.call_args_list)

    def test_live_group_denial_propagates_original_error(self):
        for sig in (signal.SIGTERM, signal.SIGKILL):
            proc = mock.Mock(pid=123)
            denied = PermissionError(errno.EPERM, 'live')
            proc.wait.side_effect = subprocess.TimeoutExpired('child', 5)
            def signal_group(pid, sent):
                if sent == sig:
                    raise denied
            with mock.patch.object(common.os, 'killpg', side_effect=signal_group):
                with self.assertRaises(PermissionError) as caught:
                    common.kill_group(proc)
            self.assertIs(caught.exception, denied)
            self.assertEqual(proc.wait.call_args_list[-1], mock.call(timeout=5))

    def test_completed_command_preserves_output_and_releases_after_denial(self):
        proc = mock.Mock(pid=123, returncode=0, stdin=None, stdout=None, stderr=None)
        proc.communicate.return_value = (b'output', b'diagnostic')
        with mock.patch.object(common.command, 'spawn', return_value=proc), \
                mock.patch.object(common.command, 'release') as release, \
                mock.patch.dict(common.os.environ, SIGRELAY_RUN_GRACE='3'), \
                mock.patch.object(common.os, 'killpg', side_effect=PermissionError(errno.EPERM, 'exiting')):
            self.assertEqual(common.run(['fake'])[:3], (0, b'output', b'diagnostic'))
        release.assert_called_once_with(proc)
        self.assertTrue(all(c == mock.call(timeout=5) or c == mock.call(timeout=3)
                            for c in proc.wait.call_args_list))

    def test_real_child_reaped_when_denial_precedes_visible_exit(self):
        proc = subprocess.Popen([sys.executable, '-c', 'import sys; sys.stdin.buffer.read(1)'],
                                stdin=subprocess.PIPE, start_new_session=True)
        def deny(pid, sig):
            if not proc.stdin.closed:
                # The child cannot exit before the first injected denial. Release
                # it only here, then require cleanup to wait for and reap that exit.
                self.assertIsNone(proc.poll())
                proc.stdin.write(b'x')
                proc.stdin.close()
            raise PermissionError(errno.EPERM, 'exiting')
        try:
            with mock.patch.object(common.os, 'killpg', side_effect=deny):
                common.kill_group(proc)
            self.assertEqual(proc.returncode, 0)
        finally:
            proc.stdin.close()
            if proc.poll() is None:
                proc.kill()
            proc.wait(timeout=5)

    def test_formatter_direct_kill_denial_waits_then_still_cleans_group(self):
        for exits in (True, False):
            proc = mock.Mock(pid=123, returncode=None)
            denied = PermissionError(errno.EPERM, 'exiting')
            proc.kill.side_effect = denied
            if not exits:
                proc.wait.side_effect = subprocess.TimeoutExpired('child', 5)
            with mock.patch.object(rustfmt.os, 'killpg') as kill:
                if exits:
                    rustfmt._kill(proc)
                    kill.assert_called_once_with(123, signal.SIGKILL)
                else:
                    with self.assertRaises(PermissionError) as caught:
                        rustfmt._kill(proc)
                    self.assertIs(caught.exception, denied)
                    kill.assert_not_called()
            proc.wait.assert_any_call(timeout=5)
