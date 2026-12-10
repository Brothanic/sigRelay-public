"""Startup diagnostics must identify lifecycle causes without printing operational bytes."""
from concurrent.futures import ThreadPoolExecutor
import errno
import fcntl
import importlib.util
import io
from contextlib import redirect_stderr
import os
from pathlib import Path
import subprocess
import tempfile
import threading
import unittest
from unittest import mock

spec = importlib.util.spec_from_file_location('cluster_lifecycle', Path(__file__).parents[2] / 'cluster.py')
cluster = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cluster)


class Lifecycle(unittest.TestCase):
    def test_failure_projects_both_tails_without_payload(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'server.log').write_bytes(b'private-canary\nFATAL: could not create any TCP/IP sockets\nSTATEMENT: private-payload\n')
            result = subprocess.CompletedProcess([], 1, b'pg_ctl: could not start server\n', b'private-canary')
            with mock.patch.object(cluster.subprocess, 'run', return_value=result):
                with self.assertRaises(RuntimeError) as caught:
                    cluster.run(['pg_ctl', 'start'], folder)
            message = str(caught.exception)
            self.assertIn('exit 1', message)
            self.assertIn('pg_ctl tail: could not start server', message)
            self.assertIn('postmaster tail: could not create any TCP/IP sockets', message)
            self.assertNotIn('private', message)

    def test_startup_resource_is_named_without_variable_details(self):
        for phrase in ('could not create any TCP/IP sockets', 'could not create lock file', 'could not open lock file'):
            message = cluster.lifecycle_tail(('FATAL: ' + phrase + ': private-canary').encode())
            self.assertIn(phrase, message)
            self.assertNotIn('private-canary', message)

    def test_timeout_preserves_partial_output_and_bounded_tail(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'server.log').write_bytes(b'Address already in use\n' + b'x' * 9000)
            error = subprocess.TimeoutExpired([], 30, output=b'pg_ctl: stopped waiting\nprivate')
            with mock.patch.dict(os.environ, SIGRELAY_TEST_PG_SCOPE='item-scope'), \
                    mock.patch.object(cluster, 'environment', return_value={}), \
                    mock.patch.object(cluster, '_scoped_start') as supervised, \
                    mock.patch.object(cluster.subprocess, 'run', side_effect=error) as command:
                with self.assertRaises(RuntimeError) as caught:
                    cluster.run(['pg_ctl', 'start'], folder)
                command.assert_called_once_with(['pg_ctl', 'start'], env={}, cwd=folder,
                                                stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                                timeout=30, check=False)
                supervised.assert_not_called()
            self.assertIn('(command timeout)', str(caught.exception))
            self.assertNotIn('exit -1', str(caught.exception))
            self.assertIn('stopped waiting', str(caught.exception))
            self.assertNotIn('Address already in use', str(caught.exception))
            self.assertNotIn('private', str(caught.exception))

    def test_postgresql_18_6_lifecycle_messages(self):
        # pg_ctl.c:998/1067; miscinit.c:1360/1366/1371, rendered with private substitutions.
        cases = [
            ('pg_ctl: server did not start in time', 'server did not start in time'),
            ('pg_ctl: server does not shut down', 'server does not shut down'),
            ('FATAL: lock file "private-canary/postmaster.pid" already exists', 'lock file already exists'),
            ('HINT: Is another postmaster (PID 87654321) running in data directory "private-canary"?', 'another postmaster running'),
            ('HINT: Is another postmaster (PID 87654321) using socket file "private-canary"?', 'another postmaster running'),
        ]
        for text, label in cases:
            with self.subTest(label=label):
                message = cluster.lifecycle_tail(text.encode())
                self.assertIn(label, message)
                self.assertNotIn('private-canary', message)
                self.assertNotIn('87654321', message)

    def test_cleanup_failure_keeps_primary_and_sanitized_secondary_cause(self):
        for cleanup in (RuntimeError('PostgreSQL listener still accepts connections private-canary'),
                        OSError('private-canary')):
            with tempfile.TemporaryDirectory() as tmp:
                output = io.StringIO()
                with mock.patch.multiple(cluster, CACHE=Path(tmp), SOCKET_ROOT=Path(tmp)), \
                        mock.patch.object(cluster, 'ensure_engine'), \
                        mock.patch.object(cluster, 'stop', side_effect=cleanup), redirect_stderr(output):
                    with self.assertRaises(RuntimeError) as caught:
                        with cluster._private(12345, None) as (folder, _sock, _port):
                            (folder / 'cluster.json').write_text('{}')
                            primary = RuntimeError('startup sentinel')
                            raise primary
                    self.assertIs(caught.exception, primary)
                    self.assertTrue(folder.exists())
                    self.assertIn('PostgreSQL startup cleanup failed', output.getvalue())
                    self.assertNotIn('private-canary', output.getvalue())
                    if isinstance(cleanup, RuntimeError):
                        self.assertIn('PostgreSQL listener still accepts connections', output.getvalue())

    def test_startup_exception_before_metadata_removes_both_directories(self):
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch.multiple(cluster, CACHE=Path(tmp), SOCKET_ROOT=Path(tmp)), \
                    mock.patch.object(cluster, 'ensure_engine'):
                with self.assertRaises(KeyboardInterrupt):
                    with cluster._private(12345, None) as (folder, sock, _port):
                        self.assertTrue(folder.is_dir() and sock.is_dir())
                        raise KeyboardInterrupt
                self.assertFalse(folder.exists() or sock.exists())

    def test_destroy_confirms_stop_before_removing_both_directories(self):
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch.multiple(cluster, CACHE=Path(tmp), SOCKET_ROOT=Path(tmp)), \
                    mock.patch.object(cluster, 'ensure_engine'):
                with cluster._private(12345, None) as (folder, sock, _port):
                    pass
                with mock.patch.object(cluster, 'stop', side_effect=RuntimeError('shutdown unconfirmed')):
                    with self.assertRaises(RuntimeError):
                        cluster.destroy(folder, 12345)
                self.assertTrue(folder.is_dir() and sock.is_dir())
                with mock.patch.object(cluster, 'stop') as stop:
                    cluster.destroy(folder, 12345)
                stop.assert_called_once_with(folder, port=12345)
                self.assertFalse(folder.exists() or sock.exists())

    def test_sweep_reclaims_only_dead_owned_clusters(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            with mock.patch.multiple(cluster, CACHE=root, SOCKET_ROOT=root), \
                    mock.patch.object(cluster, 'live', side_effect=lambda pid: pid == os.getpid()):
                def fixture(index, owner=11, creator=12):
                    folder = root / f'pg-{owner}-{creator}-{index:016x}'
                    (folder / 'data').mkdir(parents=True)
                    (folder / 'postmaster.lease').touch()
                    cluster.socket_dir(folder).mkdir()
                    return folder

                stale = fixture(1)
                (stale / 'data/postmaster.pid').write_text('13\n')
                live_owner = fixture(2, owner=os.getpid())
                live_creator = fixture(3, creator=os.getpid())
                live_postmaster = fixture(4)
                (live_postmaster / 'data/postmaster.pid').write_text(str(os.getpid()))
                active_lease = fixture(5)
                pending = fixture(6)
                (pending / 'unscoped-start').touch()
                legacy = root / 'pg-legacy'
                legacy.mkdir()
                alias = root / 'pg-11-12-0000000000000007'
                alias.symlink_to(legacy, target_is_directory=True)
                interrupted_alloc = root / 'pg-11-12-0000000000000008'
                interrupted_alloc.mkdir()
                with (active_lease / 'postmaster.lease').open('rb') as lease:
                    fcntl.flock(lease, fcntl.LOCK_SH)
                    cluster.sweep()
                self.assertFalse(stale.exists() or cluster.socket_dir(stale).exists())
                self.assertFalse(interrupted_alloc.exists())
                for folder in (live_owner, live_creator, live_postmaster, active_lease, pending, legacy, alias):
                    self.assertTrue(folder.exists())

    def test_failed_unscoped_child_is_removed_but_in_flight_start_is_retained(self):
        for reason, error_type, retained in (
                (b'pg_ctl: could not start server\nExamine the log output.\n',
                 cluster.PostmasterExited, False),
                (b'pg_ctl: server did not start in time\n', RuntimeError, True)):
            with self.subTest(reason=reason), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                with mock.patch.multiple(cluster, CACHE=root, SOCKET_ROOT=root), \
                        mock.patch.dict(os.environ, SIGRELAY_TEST_PG_SCOPE=''), \
                        mock.patch.object(cluster, 'ensure_engine'), \
                        mock.patch.object(cluster, 'environment', return_value={}), \
                        mock.patch.object(cluster, 'stop') as stop, \
                        mock.patch.object(cluster.subprocess, 'run', return_value=(
                            subprocess.CompletedProcess([], 1, b'', reason))), \
                        redirect_stderr(io.StringIO()):
                    with self.assertRaises(error_type):
                        with cluster._private(12345, None) as (folder, sock, _port):
                            (folder / 'cluster.json').write_text('{}')
                            (folder / 'refused.json').touch()  # receipt from the previous stop
                            cluster.run(['pg_ctl', 'start'], folder)
                    self.assertEqual(folder.exists(), retained)
                    self.assertEqual(sock.exists(), retained)
                    stop.assert_not_called()
                    if retained:
                        with mock.patch.object(cluster, 'live', return_value=False):
                            cluster.sweep()
                            self.assertTrue(folder.exists())  # the prior receipt was cleared
                            (folder / 'refused.json').touch()
                            cluster.sweep()
                            self.assertFalse(folder.exists())

    def test_concurrent_sweeps_remove_dead_cluster(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            folder = root / 'pg-11-12-0000000000000001'
            folder.mkdir()
            (folder / 'postmaster.lease').touch()
            # Both sweepers must see the same entry before competing for its lock.
            barrier = threading.Barrier(2, timeout=5)
            inspect = cluster.sweep_entry

            def concurrent(path):
                barrier.wait()
                inspect(path)

            output = io.StringIO()
            with mock.patch.multiple(cluster, CACHE=root, SOCKET_ROOT=root), \
                    mock.patch.object(cluster, 'live', return_value=False), \
                    mock.patch.object(cluster, 'sweep_entry', side_effect=concurrent), redirect_stderr(output):
                with ThreadPoolExecutor(max_workers=2) as pool:
                    list(pool.map(lambda _: cluster.sweep(), range(2)))
            self.assertFalse(folder.exists())
            self.assertEqual(output.getvalue(), '')

    def test_sweep_skips_io_failure_and_reclaims_partial_removal(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            bad = root / 'pg-11-12-0000000000000001'
            partial = root / 'pg-11-12-0000000000000002'
            bad.mkdir()
            partial.mkdir()
            (partial / 'cluster.json').touch()
            remove = cluster.remove_cluster

            def failing_remove(path):
                if path == bad:
                    raise PermissionError(errno.EACCES, 'private path')
                remove(path)

            output = io.StringIO()
            with mock.patch.multiple(cluster, CACHE=root, SOCKET_ROOT=root), \
                    mock.patch.object(cluster, 'live', return_value=False), \
                    mock.patch.object(cluster, 'remove_cluster', side_effect=failing_remove), redirect_stderr(output):
                cluster.sweep()
            self.assertTrue(bad.exists())
            self.assertFalse(partial.exists())
            self.assertIn('startup sweep skipped cluster', output.getvalue())
            self.assertNotIn('private path', output.getvalue())

    def test_destroy_command_refuses_unowned_or_missing_folders(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cache = root / 'cache'
            cache.mkdir()
            outside = root / 'pg-11-12-0000000000000001'
            outside.mkdir()
            alias = cache / outside.name
            alias.symlink_to(outside, target_is_directory=True)
            legacy = cache / 'pg-legacy'
            legacy.mkdir()
            missing = cache / 'pg-11-12-0000000000000002'
            with mock.patch.object(cluster, 'CACHE', cache), mock.patch.object(cluster, 'stop') as stop:
                for folder in (outside, alias, legacy, missing):
                    with self.subTest(folder=folder.name), \
                            mock.patch.object(cluster.sys, 'argv', ['cluster.py', 'destroy', str(folder), '12345']):
                        with self.assertRaisesRegex(ValueError, 'not an owned'):
                            cluster.main()
                stop.assert_not_called()
            self.assertTrue(outside.exists() and alias.is_symlink() and legacy.exists())

    def test_live_pid_treats_unknown_as_alive(self):
        with mock.patch.object(cluster.os, 'kill', side_effect=PermissionError) as kill:
            self.assertTrue(cluster.live(12))
            self.assertTrue(cluster.live(2**31))
            self.assertTrue(cluster.live(0))
            kill.assert_called_once_with(12, 0)

    def test_session_owner_accepts_wrapped_ancestor_only(self):
        with mock.patch.object(cluster.os, 'getppid', return_value=30), \
                mock.patch.object(cluster, 'live', return_value=True), \
                mock.patch.object(cluster.subprocess, 'run', side_effect=[
                    subprocess.CompletedProcess([], 0, '20\n'), subprocess.CompletedProcess([], 0, '20\n'),
                    subprocess.CompletedProcess([], 0, '1\n')]):
            self.assertEqual(cluster.session_owner(20), 20)
            with self.assertRaisesRegex(ValueError, 'must be an ancestor'):
                cluster.session_owner(42)

    def test_stop_receipt_needs_a_removed_pid_file_and_a_refused_listener(self):
        # B4-opus-02, SH-ASTRA-05/07: restart_after_crash=off makes a crashed cluster's postmaster exit by itself,
        # before or during pg_ctl stop. A stopped receipt needs the PID file gone and the listener probe refused
        # (injected results), whichever way the PID file went away.
        import errno
        failure = RuntimeError('PostgreSQL lifecycle command failed: pg_ctl (exit 1)')

        class Probe:
            def __init__(self, rc):
                self.rc = rc

            def __enter__(self):
                return self

            def __exit__(self, *_):
                return False

            def settimeout(self, _):
                pass

            def connect_ex(self, _):
                return self.rc

        accepts = 'PostgreSQL listener still accepts connections'
        unconfirmed = 'PostgreSQL listener refusal unconfirmed'
        refused, timeout, busy, files = errno.ECONNREFUSED, errno.ETIMEDOUT, errno.EAGAIN, errno.EMFILE
        cases = [('exits', refused, None), ('exits', 0, accepts), ('exits', timeout, failure), ('exits', busy, failure),
                 ('exits', files, failure), ('kept', refused, failure),
                 ('absent', refused, None), ('absent', 0, accepts), ('absent', timeout, unconfirmed),
                 ('absent', busy, unconfirmed), ('clean', refused, None), ('clean', timeout, unconfirmed)]
        for mode, rc, raised in cases:
            with self.subTest(mode=mode, rc=rc), tempfile.TemporaryDirectory() as tmp:
                folder = Path(tmp)
                (folder / 'data').mkdir()
                pid = folder / 'data/postmaster.pid'
                if mode != 'absent':
                    pid.touch()
                (folder / 'cluster.json').write_text('{"port": 9}')

                def pg_ctl(*_):
                    self.assertNotEqual(mode, 'absent', 'pg_ctl runs only with a PID file')
                    if mode != 'kept':
                        pid.unlink()
                    if mode != 'clean':
                        raise failure
                with mock.patch.object(cluster, 'run', side_effect=pg_ctl), \
                        mock.patch.object(cluster.socket, 'socket', return_value=Probe(rc)):
                    if raised is None:
                        cluster.stop(folder, 'immediate')
                        self.assertTrue((folder / 'refused.json').exists())
                        continue
                    with self.assertRaises(RuntimeError) as caught:
                        cluster.stop(folder, 'immediate')
                if isinstance(raised, str):
                    self.assertEqual(str(caught.exception), raised)
                else:
                    self.assertIs(caught.exception, raised)
                self.assertFalse((folder / 'refused.json').exists())
