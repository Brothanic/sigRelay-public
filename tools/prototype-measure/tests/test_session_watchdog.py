"""Compilation stays outside the session watchdog; process cleanup stays bounded."""
import os
import subprocess
import unittest
from unittest import mock

import test_session


class SessionWatchdog(unittest.TestCase):
    def test_prebuild_precedes_tls_and_cluster_setup(self):
        session = test_session.NativeSession()
        tree = mock.Mock(returncode=0, stdout=b'')
        with mock.patch.object(test_session.subprocess, 'run', return_value=tree), \
                mock.patch.object(session, 'run_session') as run, \
                mock.patch.object(test_session.tempfile, 'TemporaryDirectory',
                                  side_effect=RuntimeError('stop before TLS setup')):
            with self.assertRaisesRegex(RuntimeError, 'stop before TLS setup'):
                session.test_public_only_bidirectional_restart()
        run.assert_called_once_with(
            ['cargo', 'test', '--offline', '--locked', '--manifest-path',
             'client/native/Cargo.toml', '--lib', '--no-default-features',
             '--features', 'proto-network', '--no-run'], dict(os.environ), timeout=None)

    def test_preparation_and_execution_watchdogs(self):
        for timeout in (None, 300):
            process = mock.MagicMock(returncode=0)
            process.__enter__.return_value = process
            process.communicate.return_value = (b'', b'')
            with self.subTest(timeout=timeout), \
                    mock.patch.object(test_session.subprocess, 'Popen', return_value=process):
                session = test_session.NativeSession()
                if timeout is None:
                    session.run_session(['cargo', 'test', '--no-run'], {}, timeout=None)
                else:
                    session.run_session(['cargo', 'test'], {})
            process.communicate.assert_called_once_with(timeout=timeout)

    def test_run_timeout_terminates_process_group(self):
        process = mock.MagicMock(pid=123, returncode=-15)
        process.__enter__.return_value = process
        process.communicate.side_effect = [subprocess.TimeoutExpired('cargo', 300), (b'', b'')]
        with mock.patch.object(test_session.subprocess, 'Popen', return_value=process), \
                mock.patch.object(test_session.os, 'killpg') as kill:
            with self.assertRaises(subprocess.TimeoutExpired):
                test_session.NativeSession().run_session(['cargo', 'test'], {})
        kill.assert_called_once_with(123, test_session.signal.SIGTERM)
        self.assertEqual(process.communicate.call_args_list,
                         [mock.call(timeout=300), mock.call(timeout=10)])
