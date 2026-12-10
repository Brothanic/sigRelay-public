"""Fail-closed formatting and bounded child lifetime; real rustfmt uses tiny inputs only."""

import ctypes
import datetime
import errno
import json
import os
import signal
import subprocess
import sys
import time
import unittest
from unittest import mock

import helpers
from lib import common, reviews, rust, rustfmt


def _wait_for_zombie(pid, timeout):
    """True once pid has exited but is not yet reaped (macOS libproc, Linux /proc); bounded."""
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        state = None
        if sys.platform == 'darwin':
            class BsdInfo(ctypes.Structure):
                _fields_ = [('pbi_flags', ctypes.c_uint32), ('pbi_status', ctypes.c_uint32)] + \
                           [('pad%d' % i, ctypes.c_uint64) for i in range(40)]
            info = BsdInfo()
            lib = ctypes.CDLL('/usr/lib/libproc.dylib')
            if lib.proc_pidinfo(pid, 3, 0, ctypes.byref(info), ctypes.sizeof(info)) > 0:  # PROC_PIDTBSDINFO
                state = 'Z' if info.pbi_status == 5 else 'R'  # SZOMB
            else:
                state = 'Z'  # macOS returns no BSD info for a zombie
        elif os.path.exists('/proc/%d/stat' % pid):
            with open('/proc/%d/stat' % pid) as handle:
                state = handle.read().rsplit(')', 1)[1].split()[0]
        if state == 'Z':
            return True
        time.sleep(0.01)
    return False


class RssReaderTests(unittest.TestCase):
    @unittest.skipUnless(sys.platform == 'darwin' or sys.platform.startswith('linux'), 'RSS platform unsupported')
    def test_native_reader_does_not_spawn_processes(self):
        with mock.patch.object(subprocess, 'run') as run, mock.patch.object(subprocess, 'Popen') as launch:
            self.assertGreater(rustfmt._rss(os.getpid()), 0)
        run.assert_not_called()
        launch.assert_not_called()

    def test_darwin_rusage_layout_and_max_resident_or_footprint(self):
        self.assertEqual(ctypes.sizeof(rustfmt._RusageInfoV2), 160)
        self.assertEqual(rustfmt._RusageInfoV2.ri_resident_size.offset, 64)
        self.assertEqual(rustfmt._RusageInfoV2.ri_phys_footprint.offset, 72)
        for resident, footprint in ((50 * 1024 * 1024 + 1, 1), (1, 80 * 1024 * 1024 + 1)):
            def read(pid, flavor, buffer):
                self.assertEqual((pid, flavor), (123, 2))
                info = ctypes.cast(buffer, ctypes.POINTER(rustfmt._RusageInfoV2)).contents
                info.ri_resident_size = resident
                info.ri_phys_footprint = footprint
                return 0

            with self.subTest(resident=resident, footprint=footprint), \
                    mock.patch.object(sys, 'platform', 'darwin'), \
                    mock.patch.object(rustfmt, '_proc_pid_rusage', return_value=read):
                self.assertEqual(rustfmt._rss(123), (max(resident, footprint) + 1023) // 1024)

    def test_darwin_missing_or_denied_readings(self):
        for error in (errno.ESRCH, errno.EPERM, 0, errno.EIO):
            def read(*args):
                ctypes.set_errno(error)
                return -1

            with self.subTest(error=error), mock.patch.object(sys, 'platform', 'darwin'), \
                    mock.patch.object(rustfmt, '_proc_pid_rusage', return_value=read):
                if error == errno.ESRCH:
                    self.assertIsNone(rustfmt._rss(123))
                else:
                    with self.assertRaises(OSError):
                        rustfmt._rss(123)

    def test_darwin_library_or_symbol_unavailable_fails(self):
        for failure in (OSError(), AttributeError()):
            with self.subTest(failure=type(failure)), mock.patch.object(sys, 'platform', 'darwin'), \
                    mock.patch.object(ctypes, 'CDLL', side_effect=failure):
                rustfmt._proc_pid_rusage.cache_clear()
                try:
                    with self.assertRaises(OSError):
                        rustfmt._rss(123)
                finally:
                    rustfmt._proc_pid_rusage.cache_clear()

    def test_linux_reads_resident_plus_swap_not_virtual_size(self):
        status = ('Name:\tfixture\nVmSize:\t999999 kB\nVmRSS:\t51201 kB\n'
                  'RssAnon:\t50000 kB\nVmSwap:\t10000 kB\n')
        with mock.patch.object(sys, 'platform', 'linux'), mock.patch('builtins.open', mock.mock_open(
                read_data=status)) as read:
            self.assertEqual(rustfmt._rss(123), 61201)
        read.assert_called_once_with('/proc/123/status', encoding='ascii')

    def test_linux_malformed_incomplete_or_duplicate_readings_fail(self):
        for field, other in (('VmRSS', 'VmSwap'), ('VmSwap', 'VmRSS')):
            for value in ('', '-1 kB', 'abc kB', '50000 MB', '50000', '50000 kB extra'):
                with self.subTest(field=field, value=value), mock.patch.object(sys, 'platform', 'linux'), \
                        mock.patch('builtins.open', mock.mock_open(
                            read_data=field + ':\t' + value + '\n' + other + ':\t0 kB\n')):
                    with self.assertRaises(ValueError):
                        rustfmt._rss(123)
        for status in ('VmRSS:\t1 kB\n', 'VmSwap:\t1 kB\n',
                       'VmRSS:\t1 kB\nVmSwap:\t0 kB\nVmSwap:\t0 kB\n'):
            with self.subTest(status=status), mock.patch.object(sys, 'platform', 'linux'), \
                    mock.patch('builtins.open', mock.mock_open(read_data=status)):
                with self.assertRaises(ValueError):
                    rustfmt._rss(123)

    def test_linux_missing_status_or_memory_fields_requires_exit_check(self):
        with mock.patch.object(sys, 'platform', 'linux'):
            with mock.patch('builtins.open', side_effect=FileNotFoundError()):
                self.assertIsNone(rustfmt._rss(123))
            with mock.patch('builtins.open', mock.mock_open(read_data='State:\tZ (zombie)\n')):
                self.assertIsNone(rustfmt._rss(123))
            with mock.patch('builtins.open', side_effect=PermissionError()):
                with self.assertRaises(OSError):
                    rustfmt._rss(123)

    def test_unsupported_platform_fails(self):
        with mock.patch.object(sys, 'platform', 'unsupported'), \
                mock.patch.object(subprocess, 'Popen') as launch:
            with self.assertRaises(OSError):
                rustfmt._rss(123)
        launch.assert_not_called()


class RustfmtTests(unittest.TestCase):
    def setUp(self):
        self.root = helpers.scratch_repo(self)
        self.path = 'ws/src/lib.rs'
        helpers.write(self.root, self.path, 'fn main() {}\n')
        helpers.write(self.root, 'ws/Cargo.toml', '[package]\nname = "fixture"\nversion = "0.1.0"\nedition = "2021"\n')
        helpers.write(self.root, 'gates/fmt-debt.toml', 'file = []\n')
        helpers.git(self.root, 'add', '.')
        for obj, name, value in ((common, 'ROOT', self.root),
                                 (common, 'GATES', os.path.join(self.root, 'gates')),
                                 (rustfmt.deps, 'cargo_workspaces', lambda: ['ws'])):
            patch = mock.patch.object(obj, name, value)
            patch.start()
            self.addCleanup(patch.stop)

    def fake(self, body):
        script = helpers.write(self.root, 'formatter.py', body)
        return [sys.executable, script]

    def run_file(self, body, **kwargs):
        return rustfmt.check_file(self.path, '2021', command=self.fake(body), **kwargs)

    def test_diff_with_exit_zero_fails_on_either_stream(self):
        for stream in ('stdout', 'stderr'):
            with self.subTest(stream=stream):
                row = self.run_file('import sys\nprint("Diff in <stdin>:1:", file=sys.%s)\n' % stream)
                self.assertEqual(row['outcome'], 'diff')
                self.assertEqual(row['exit_code'], 0)
                self.assertEqual(row['path'], self.path)

    def test_pass_requires_zero_exit_and_empty_output(self):
        for stream in ('stdout', 'stderr'):
            for text in ('unexpected diagnostic', ' ', '\n'):
                with self.subTest(stream=stream, text=text):
                    row = self.run_file('import sys\nsys.%s.write(%r)\n' % (stream, text))
                    self.assertEqual(row['exit_code'], 0)
                    self.assertEqual(row['outcome'], 'error')
                    self.assertIn('unexpected output', row['reason'])
        self.assertEqual(self.run_file('')['outcome'], 'pass')
        self.assertEqual(self.run_file('import sys\nsys.exit(1)\n')['outcome'], 'error')

    def test_diff_marker_across_chunk_boundary_fails(self):
        row = self.run_file('import sys\nsys.stdout.write("x" * 65533 + "Diff in <stdin>:1:")\n')
        self.assertEqual(row['outcome'], 'diff')

    def test_signal_is_failure_without_output(self):
        row = self.run_file('import os, signal\nos.kill(os.getpid(), signal.SIGKILL)\n')
        self.assertEqual(row['outcome'], 'killed')
        self.assertEqual(row['exit_code'], -signal.SIGKILL)

    def test_timeout_kills_and_reaps_formatter(self):
        pidfile = os.path.join(self.root, 'pid')
        row = self.run_file('import os, time\nopen(%r, "w").write(str(os.getpid()))\ntime.sleep(30)\n' % pidfile,
                            timeout=0.3)
        self.assertEqual(row['outcome'], 'exceeded')
        self.assertIn('timeout', row['reason'])
        self.assertLess(row['seconds'], 3)
        with open(pidfile) as handle:
            pid = int(handle.read())
        with self.assertRaises(ProcessLookupError):
            os.kill(pid, 0)

    def test_gate_group_kill_and_gate_sigterm_leave_no_running_formatter(self):
        for group, signum in ((True, signal.SIGTERM), (False, signal.SIGTERM), (False, signal.SIGINT)):
            with self.subTest(group=group, signum=signum):
                pidfile = os.path.join(self.root, 'formatter-pid.json')
                command = self.fake('import json, os, time\n'
                                    'with open(%r, "w") as f:\n'
                                    '    json.dump([os.getpid(), os.getppid(), os.getpgrp()], f)\n'
                                    'time.sleep(30)\n' % pidfile)
                code = ('import sys\nsys.path.insert(0, %r)\nfrom lib import common, rustfmt\n'
                        'common.ROOT = %r\nrustfmt.check_file(%r, "2021", command=%r, '
                        'memory_kib=128 * 1024, timeout=10)\n' %
                        (helpers.SCRIPTS, self.root, self.path, command))
                gate = subprocess.Popen([sys.executable, '-c', code], start_new_session=True,
                                        env=dict(os.environ, TMPDIR=self.root),
                                        stdout=subprocess.PIPE, stderr=subprocess.PIPE)
                child = None
                try:
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        if os.path.exists(pidfile):
                            try:
                                child, parent, group_id = json.loads(helpers.read(pidfile))
                                break
                            except ValueError:
                                pass  # The bounded writer may not have closed its file yet.
                        self.assertIsNone(gate.poll(), 'gate exited before formatter readiness')
                        time.sleep(0.01)
                    self.assertIsNotNone(child, 'formatter readiness timed out')
                    self.assertEqual(parent, gate.pid)
                    self.assertEqual(group_id, child)
                    (os.killpg if group else os.kill)(gate.pid, signum)
                    gate.communicate(timeout=5)
                    self.assertNotEqual(gate.returncode, 0)
                    # An exited orphan may briefly await the system reaper (especially in
                    # Linux containers). Verify exit using native process state, never ps.
                    gone = False
                    deadline = time.monotonic() + 5
                    while time.monotonic() < deadline:
                        try:
                            os.kill(child, 0)
                        except ProcessLookupError:
                            gone = True
                            break
                        if _wait_for_zombie(child, 0.02):
                            gone = True
                            break
                    self.assertTrue(gone, 'formatter survived gate termination')
                    if not group:  # SIGTERM handler must kill AND reap its direct child.
                        with self.assertRaises(ProcessLookupError):
                            os.kill(child, 0)
                    child = None  # Confirmed exited; do not signal a potentially reused PID.
                finally:
                    if gate.poll() is None:
                        os.killpg(gate.pid, signal.SIGKILL)
                    gate.communicate(timeout=5)
                    if child is not None:
                        try:
                            os.kill(child, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                    if os.path.exists(pidfile):
                        os.remove(pidfile)

    def test_signal_handlers_are_restored_after_file_check(self):
        signals = (signal.SIGTERM, signal.SIGHUP, signal.SIGINT)
        before = [signal.getsignal(s) for s in signals]
        self.assertEqual(self.run_file('')['outcome'], 'pass')
        self.assertEqual([signal.getsignal(s) for s in signals], before)

    def test_memory_ceiling_without_allocating_memory(self):
        with mock.patch.object(rustfmt, '_rss', return_value=rustfmt.MEMORY_KIB + 1):
            row = self.run_file('import time\ntime.sleep(30)\n')
        self.assertEqual(row['outcome'], 'exceeded')
        self.assertIn('memory ceiling', row['reason'])
        self.assertEqual(row['peak_rss_kib'], rustfmt.MEMORY_KIB + 1)
        self.assertEqual(row['exit_code'], -signal.SIGKILL)

    def test_reader_measures_real_child_with_small_allocation(self):
        row = self.run_file('import time\npayload = bytearray(50 * 1024 * 1024)\ntime.sleep(0.3)\n',
                            memory_kib=256 * 1024, timeout=5)
        self.assertEqual(row['outcome'], 'pass')
        self.assertGreaterEqual(row['peak_rss_kib'], 50 * 1024)
        self.assertLess(row['peak_rss_kib'], 256 * 1024)

    def test_missing_rss_for_live_child_is_not_a_pass(self):
        with mock.patch.object(rustfmt, '_rss', return_value=None):
            row = self.run_file('import time\ntime.sleep(30)\n')
        self.assertEqual(row['outcome'], 'error')
        self.assertIn('watchdog unavailable', row['reason'])
        self.assertEqual(row['exit_code'], -signal.SIGKILL)

    def test_absent_reading_waits_boundedly_for_exiting_child(self):
        proc = mock.Mock(pid=123, returncode=0)
        proc.poll.return_value = None  # exit is not waitable yet
        proc.wait.return_value = 0
        row = {"outcome": "error", "peak_rss_kib": 0}
        with mock.patch.object(rustfmt, '_rss', return_value=None):
            rustfmt._watch(proc, row, time.monotonic(), 5, rustfmt.MEMORY_KIB)
        proc.wait.assert_called_once_with(timeout=rustfmt.POLL_SECONDS)
        proc.kill.assert_not_called()
        rustfmt._classify(row, 0, True, True)
        self.assertEqual(row['outcome'], 'diff')

    def test_absent_reading_cannot_wait_past_remaining_deadline(self):
        proc = mock.Mock(pid=123)
        proc.poll.return_value = None
        proc.wait.side_effect = [subprocess.TimeoutExpired('formatter', 0.01), 0]
        row = {"outcome": "error", "peak_rss_kib": 0}
        with mock.patch.object(rustfmt, '_rss', return_value=None), \
                mock.patch.object(rustfmt.time, 'monotonic', return_value=4.99), \
                mock.patch.object(rustfmt.os, 'killpg'):
            rustfmt._watch(proc, row, 0, 5, rustfmt.MEMORY_KIB)
        self.assertAlmostEqual(proc.wait.call_args_list[0].kwargs['timeout'], 0.01)
        proc.kill.assert_called_once_with()
        self.assertEqual(row['outcome'], 'error')
        self.assertIn('watchdog unavailable', row['reason'])

    def test_kill_of_exited_formatter_tolerates_permission_error(self):
        # Deterministic: a process object that has definitely exited.
        proc = mock.Mock(pid=12345, returncode=None)
        proc.poll.return_value = 0
        proc.wait.side_effect = lambda **kw: setattr(proc, 'returncode', 0) or 0
        with mock.patch.object(proc, 'kill', side_effect=PermissionError(errno.EPERM, 'zombie')), \
                mock.patch.object(rustfmt.os, 'killpg'):
            rustfmt._kill(proc)
        self.assertEqual(proc.wait.call_args_list, [mock.call(timeout=5), mock.call(timeout=5)])
        self.assertEqual(proc.returncode, 0)

    def test_group_permission_error_waits_for_exit_not_yet_pollable(self):
        proc = mock.Mock(pid=12345, returncode=None)
        proc.poll.return_value = None  # old implementation mistakes this for a live group
        proc.wait.return_value = -signal.SIGKILL
        with mock.patch.object(rustfmt.os, 'killpg', side_effect=PermissionError(errno.EPERM, 'exiting')) as kill:
            rustfmt._kill(proc)
        proc.kill.assert_called_once_with()
        kill.assert_called_once_with(proc.pid, signal.SIGKILL)
        proc.wait.assert_called_once_with(timeout=5)

    def test_group_permission_error_for_unreapable_leader_still_fails(self):
        proc = mock.Mock(pid=12345, returncode=None)
        proc.poll.return_value = None  # fail-closed guard models a live leader
        denied = PermissionError(errno.EPERM, 'denied')
        proc.wait.side_effect = subprocess.TimeoutExpired('formatter', 5)
        with mock.patch.object(rustfmt.os, 'killpg', side_effect=denied) as kill:
            with self.assertRaises(PermissionError) as caught:
                rustfmt._kill(proc)
        self.assertIs(caught.exception, denied)
        kill.assert_called_once_with(proc.pid, signal.SIGKILL)
        proc.wait.assert_called_once_with(timeout=5)

    def test_group_permission_error_preserves_bound_and_watchdog_reasons(self):
        # Real child kill/reap with the macOS group-signal failure injected on every group signal.
        for rss in (rustfmt.MEMORY_KIB + 1, OSError(), ValueError()):
            reading = {'side_effect': rss} if isinstance(rss, Exception) else {'return_value': rss}
            with self.subTest(rss=type(rss).__name__), mock.patch.object(rustfmt, '_rss', **reading), \
                    mock.patch.object(rustfmt.os, 'killpg', side_effect=PermissionError(errno.EPERM, 'exiting')):
                row = self.run_file('import time\ntime.sleep(30)\n')
            self.assertEqual(row['exit_code'], -signal.SIGKILL)
            self.assertEqual(row['outcome'], 'error' if isinstance(rss, Exception) else 'exceeded')
            self.assertIn('watchdog unavailable' if isinstance(rss, Exception) else 'memory ceiling', row['reason'])

    def test_group_permission_error_preserves_real_child_timeout(self):
        with mock.patch.object(rustfmt, '_rss', return_value=1), \
                mock.patch.object(rustfmt.os, 'killpg', side_effect=PermissionError(errno.EPERM, 'exiting')):
            row = self.run_file('import time\ntime.sleep(30)\n', timeout=0.2)
        self.assertEqual(row['exit_code'], -signal.SIGKILL)
        self.assertEqual(row['outcome'], 'exceeded')
        self.assertIn('timeout', row['reason'])

    def test_kill_of_real_unreaped_zombie_is_not_a_crash(self):
        # Platform probe: kill an already-exited child before reaping it; bounded.
        proc = subprocess.Popen(['/usr/bin/true'], start_new_session=True)
        try:
            if not _wait_for_zombie(proc.pid, 5.0):
                self.skipTest('zombie state not observable on this platform')
            rustfmt._kill(proc)
            self.assertEqual(proc.returncode, 0)
        finally:
            if proc.returncode is None:
                proc.kill()
                proc.wait()

    def test_deliberately_ignored_signal_stays_ignored(self):
        # G-1: under nohup or as a background job, an ignored signal must not stop the gate.
        previous = signal.signal(signal.SIGHUP, signal.SIG_IGN)
        try:
            handlers = {}
            rustfmt._install_handlers(handlers)
            self.assertNotIn(signal.SIGHUP, handlers)
            self.assertIs(signal.getsignal(signal.SIGHUP), signal.SIG_IGN)
            self.assertIs(signal.getsignal(signal.SIGTERM), rustfmt._terminate_gate)
            rustfmt._restore_handlers(handlers)
            self.assertIsNot(signal.getsignal(signal.SIGTERM), rustfmt._terminate_gate)
        finally:
            signal.signal(signal.SIGHUP, previous)

    def test_interrupted_handler_installation_is_still_restored(self):
        # SOL-G-01: a signal arriving between installations must not leave gate handlers behind.
        noop = lambda signum, frame: None
        previous = {s: signal.signal(s, noop) for s in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT)}
        real, calls = signal.signal, []

        def interrupting(signum, handler):
            calls.append(signum)
            result = real(signum, handler)
            if len(calls) == 2 and handler is rustfmt._terminate_gate:
                raise SystemExit(143)
            return result
        try:
            with mock.patch.object(rustfmt.signal, 'signal', side_effect=interrupting):
                with self.assertRaises(SystemExit):
                    self.run_file('pass\n')
            for signum in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
                self.assertIs(signal.getsignal(signum), noop)
        finally:
            for signum, handler in previous.items():
                real(signum, handler)

    def test_restoring_a_non_python_handler_does_not_raise(self):
        current = signal.getsignal(signal.SIGTERM)
        rustfmt._restore_handlers({signal.SIGTERM: None})
        self.assertIs(signal.getsignal(signal.SIGTERM), current)

    def test_kill_refused_for_live_formatter_still_fails(self):
        proc = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(30)'], start_new_session=True)
        try:
            with mock.patch.object(proc, 'kill', side_effect=PermissionError(errno.EPERM, 'denied')):
                with self.assertRaises(PermissionError):
                    rustfmt._kill(proc)
        finally:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()

    def test_watchdog_failure_is_not_a_pass(self):
        for failure in (OSError(), ValueError()):
            with self.subTest(failure=type(failure)):
                with mock.patch.object(rustfmt, '_rss', side_effect=failure):
                    row = self.run_file('import time\ntime.sleep(30)\n')
                self.assertEqual(row['outcome'], 'error')
                self.assertIn('watchdog unavailable', row['reason'])
                self.assertEqual(row['exit_code'], -signal.SIGKILL)

    def test_missing_rustfmt_fails(self):
        row = rustfmt.check_file(self.path, '2021', command=[os.path.join(self.root, 'missing-rustfmt')])
        self.assertEqual(row['outcome'], 'error')
        self.assertIn('missing', row['reason'])

    def test_nonzero_error_is_not_a_diff_or_pass(self):
        row = self.run_file('import sys\nsys.exit(2)\n')
        self.assertEqual(row['outcome'], 'error')
        self.assertIn('exit 2', row['reason'])

    def test_raw_output_is_capped_and_not_in_structured_result(self):
        raw = mock.Mock()
        row = self.run_file('import sys\nsys.stdout.write("x" * 1100000 + "Diff in <stdin>:1: private-output")\n',
                            raw=raw)
        self.assertEqual(row['outcome'], 'diff')
        self.assertEqual(len(raw.save.call_args[0][1]), rustfmt.RAW_LIMIT)
        self.assertNotIn('private-output', json.dumps(row))

    def test_invalid_bounds_fail_before_launch(self):
        for kwargs in ({'timeout': 0}, {'timeout': float('nan')}, {'timeout': float('inf')},
                       {'memory_kib': 0}, {'memory_kib': True}):
            with self.subTest(kwargs=kwargs), mock.patch.object(subprocess, 'Popen') as launch:
                row = rustfmt.check_file(self.path, '2021', **kwargs)
                self.assertEqual(row['outcome'], 'error')
                launch.assert_not_called()

    def entry(self, **changes):
        entry = dict(path=self.path, sha384=common.sha384_file(os.path.join(self.root, self.path)),
                     expires=(common.today() + datetime.timedelta(days=1)).isoformat(), reason='reviewed fixture debt')
        entry.update(changes)
        return entry

    def write_debt(self, entries):
        helpers.write(self.root, 'gates/fmt-debt.toml', '\n'.join(
            '[[file]]\n' + '\n'.join('%s = %s' % (key, json.dumps(value)) for key, value in entry.items())
            for entry in entries))

    def gate(self):
        with mock.patch.object(rustfmt, 'inputs', return_value=[(self.path, '2021')]):
            return rust.fmt()

    def test_valid_debt_is_reported_and_never_formatted(self):
        self.write_debt([self.entry()])
        with mock.patch.object(rustfmt, 'check_file') as formatter:
            result = self.gate()
        formatter.assert_not_called()
        self.assertEqual(result.status, 'debt')
        self.assertEqual(result.details['files'][0]['outcome'], 'debt')

    def test_expired_distant_changed_missing_duplicate_and_out_of_scope_debt_fail(self):
        entries = [self.entry(expires=(common.today() - datetime.timedelta(days=1)).isoformat()),
                   self.entry(expires=(common.today() + datetime.timedelta(days=31)).isoformat()),
                   self.entry(sha384='a' * 96), self.entry(path='ws/missing.rs'),
                   self.entry(path='../outside.rs'), self.entry(reason='')]
        for entry in entries:
            with self.subTest(entry=entry['path'], expiry=entry['expires']):
                self.write_debt([entry])
                with mock.patch.object(rustfmt, 'check_file') as formatter:
                    self.assertEqual(self.gate().status, 'fail')
                    formatter.assert_not_called()
        self.write_debt([self.entry(), self.entry()])
        self.assertEqual(self.gate().status, 'fail')
        self.write_debt([self.entry()])
        os.remove(os.path.join(self.root, self.path))
        self.assertEqual(self.gate().status, 'fail')

    def test_absent_or_malformed_debt_fails(self):
        for text in ('', 'file = "wrong"', '[[file]]\npath =', 'file = []\nother = []'):
            helpers.write(self.root, 'gates/fmt-debt.toml', text)
            self.assertEqual(self.gate().status, 'fail')
        os.remove(os.path.join(self.root, 'gates/fmt-debt.toml'))
        self.assertEqual(self.gate().status, 'fail')

    def test_empty_workspace_scope_with_empty_debt_passes_without_formatter(self):
        with mock.patch.object(rustfmt.deps, 'cargo_workspaces', return_value=[]), \
                mock.patch.object(rustfmt, 'check_file') as formatter:
            self.assertEqual(rust.fmt().status, 'pass')
            formatter.assert_not_called()

    def test_untrusted_configuration_error_does_not_reach_record(self):
        with mock.patch.object(rustfmt.deps, 'cargo_workspaces', side_effect=ValueError('untrusted-value')):
            result = rust.fmt()
        self.assertEqual(result.status, 'fail')
        self.assertNotIn('untrusted-value', json.dumps(result.as_dict()))

    def test_synthetic_machinery_repositories_include_empty_fmt_debt(self):
        root = helpers.scratch_repo(self, with_machinery=True)
        self.assertEqual(helpers.read(os.path.join(root, 'gates/fmt-debt.toml')), 'file = []\n')

    def test_gate_names_failed_file_and_continues_sequentially(self):
        other = 'ws/src/other.rs'
        with mock.patch.object(rustfmt, 'inputs', return_value=[(self.path, '2021'), (other, '2018')]), \
                mock.patch.object(rustfmt, 'check_file', side_effect=[
                    dict(path=self.path, outcome='diff', reason='formatting differences'),
                    dict(path=other, outcome='pass')]) as formatter:
            result = rust.fmt()
        self.assertEqual(result.status, 'fail')
        self.assertIn(self.path, result.summary)
        self.assertEqual(formatter.call_count, 2)
        self.assertEqual(result.details['concurrency'], 1)

    @unittest.skipUnless(helpers.have('cargo'), 'cargo not installed')
    def test_metadata_resolves_inherited_and_excluded_crate_editions_and_all_tracked_files(self):
        helpers.write(self.root, 'ws/Cargo.toml', '[workspace]\nmembers = ["a"]\nexclude = ["vendor"]\n'
                      '[workspace.package]\nedition = "2021"\n')
        helpers.write(self.root, 'ws/a/Cargo.toml', '[package]\nname = "a"\nversion = "0.1.0"\n'
                      'edition.workspace = true\n')
        helpers.write(self.root, 'ws/a/src/lib.rs', 'mod missing;\n')
        helpers.write(self.root, 'ws/a/unreferenced.rs', 'fn sample() {}\n')
        helpers.write(self.root, 'ws/a/untracked.rs', 'fn sample() {}\n')
        helpers.write(self.root, 'ws/vendor/Cargo.toml', '[package]\nname = "vendor"\nversion = "0.1.0"\n'
                      'edition = "2018"\n')
        helpers.write(self.root, 'ws/vendor/src/lib.rs', '')
        helpers.git(self.root, 'rm', '--cached', self.path)
        helpers.git(self.root, 'add', 'ws/Cargo.toml', 'ws/a/Cargo.toml', 'ws/a/src/lib.rs',
                    'ws/a/unreferenced.rs', 'ws/vendor')
        self.assertEqual(dict(rustfmt.inputs()), {'ws/a/src/lib.rs': '2021',
                                                 'ws/a/unreferenced.rs': '2021',
                                                 'ws/vendor/src/lib.rs': '2018'})

    def test_owner_walk_never_uses_a_manifest_above_workspace(self):
        helpers.write(self.root, 'Cargo.toml', '[package]\nname = "outside"\n')
        helpers.git(self.root, 'add', 'Cargo.toml')
        helpers.git(self.root, 'rm', '--cached', 'ws/Cargo.toml')
        with mock.patch.object(rustfmt, '_metadata') as metadata:
            with self.assertRaisesRegex(rustfmt.FmtError, 'no tracked workspace manifest'):
                rustfmt.inputs()
        metadata.assert_not_called()

    def test_workspace_root_crate_is_a_valid_owner(self):
        def metadata(manifest, editions):
            self.assertEqual(manifest, 'ws/Cargo.toml')
            editions[os.path.realpath(os.path.join(self.root, manifest))] = '2021'

        with mock.patch.object(rustfmt, '_metadata', side_effect=metadata) as resolve:
            self.assertEqual(rustfmt.inputs(), [(self.path, '2021')])
        resolve.assert_called_once()

    def test_metadata_failure_fails_closed(self):
        original = common.run

        def run(cmd, **kwargs):
            if cmd[0] == 'cargo':
                return 127, b'', b'untrusted', 0
            return original(cmd, **kwargs)

        with mock.patch.object(common, 'run', side_effect=run):
            result = rust.fmt()
        self.assertEqual(result.status, 'fail')
        self.assertIn('metadata failed', result.summary)
        self.assertNotIn('untrusted', result.summary)

    def test_rustfmt_configs_require_cross_family_review_at_every_depth(self):
        patterns = reviews.load_patterns(os.path.join(helpers.REPO, 'gates/review-paths.txt'))
        paths = ['rustfmt.toml', '.rustfmt.toml', 'app/rustfmt.toml', 'nested/crate/.rustfmt.toml']
        self.assertEqual(set(reviews.sensitive(paths, patterns)), set(paths))

    def test_explicit_config_snapshot_and_digest_bind_the_executed_bytes(self):
        config_path = 'ws/rustfmt.toml'
        text = 'tab_spaces = 2\n'
        helpers.write(self.root, config_path, text)
        original_launch = subprocess.Popen
        snapshots = []

        def launch(cmd, **kwargs):
            self.assertIn('--config-path', cmd)
            snapshot = cmd[cmd.index('--config-path') + 1]
            snapshots.append(snapshot)
            self.assertEqual(helpers.read(snapshot), text)
            # Mutating the original after selection must not affect the invocation.
            helpers.write(self.root, config_path, 'disable_all_formatting = true\n')
            return original_launch(self.fake(''), **kwargs)

        with mock.patch.object(subprocess, 'Popen', side_effect=launch):
            row = rustfmt.check_file(self.path, '2021')
        self.assertEqual(row['outcome'], 'pass')
        self.assertEqual(row['config_path'], config_path)
        self.assertEqual(row['config_sha384'], common.sha384_bytes(text.encode()))
        self.assertTrue(all(not os.path.exists(p) for p in snapshots))

    def test_empty_explicit_config_prevents_global_lookup(self):
        original_launch = subprocess.Popen
        snapshots = []

        def launch(cmd, **kwargs):
            snapshot = cmd[cmd.index('--config-path') + 1]
            snapshots.append(snapshot)
            self.assertEqual(helpers.read(snapshot), '')
            return original_launch(self.fake(''), **kwargs)

        with mock.patch.object(subprocess, 'Popen', side_effect=launch):
            row = rustfmt.check_file(self.path, '2021')
        self.assertEqual(row['outcome'], 'pass')
        self.assertIsNone(row['config_path'])
        self.assertEqual(row['config_sha384'], common.sha384_bytes(b''))
        self.assertTrue(all(not os.path.exists(p) for p in snapshots))

    def test_disabled_ignored_malformed_or_symlink_config_fails_before_launch(self):
        for text in ('disable_all_formatting = true\n', 'disable_all_formatting = false\n',
                     'ignore = []\n', '"ignore" = ["src"]\n',
                     r'"\u0069gnore" = []', r'"disable_all_\u0066ormatting" = true',
                     'tab_spaces = invalid\n'):
            with self.subTest(text=text):
                helpers.write(self.root, 'ws/rustfmt.toml', text)
                with mock.patch.object(subprocess, 'Popen') as launch:
                    row = rustfmt.check_file(self.path, '2021')
                self.assertEqual(row['outcome'], 'error')
                launch.assert_not_called()
        os.remove(os.path.join(self.root, 'ws/rustfmt.toml'))
        os.symlink('missing', os.path.join(self.root, 'ws/rustfmt.toml'))
        with mock.patch.object(subprocess, 'Popen') as launch:
            self.assertEqual(rustfmt.check_file(self.path, '2021')['outcome'], 'error')
        launch.assert_not_called()

    def test_config_search_stops_at_project_and_selects_nearest(self):
        # ROOT may be nested in an unrelated checkout; never consult its ancestors.
        nested = os.path.join(self.root, 'project')
        helpers.write(nested, 'src/lib.rs', '')
        helpers.write(self.root, 'rustfmt.toml', 'ignore = ["project"]\n')
        with mock.patch.object(common, 'ROOT', nested):
            self.assertEqual(rustfmt._config('src/lib.rs'), (None, b''))
            helpers.write(nested, '.rustfmt.toml', 'tab_spaces = 2\n')
            self.assertEqual(rustfmt._config('src/lib.rs'), ('.rustfmt.toml', b'tab_spaces = 2\n'))
            helpers.write(nested, 'rustfmt.toml', 'tab_spaces = 4\n')
            self.assertEqual(rustfmt._config('src/lib.rs'), ('.rustfmt.toml', b'tab_spaces = 2\n'))
            helpers.write(nested, 'src/rustfmt.toml', 'tab_spaces = 3\n')
            self.assertEqual(rustfmt._config('src/lib.rs'), ('src/rustfmt.toml', b'tab_spaces = 3\n'))
            for path in ('../ws/src/lib.rs', '.'):
                with self.assertRaises(rustfmt.FmtError):
                    rustfmt._config(path)

    @unittest.skipUnless(helpers.have('rustfmt'), 'rustfmt not installed')
    def test_stdin_does_not_follow_modules_or_change_bytes(self):
        helpers.write(self.root, self.path, 'mod absent;\n')
        before = common.sha384_file(os.path.join(self.root, self.path))
        row = rustfmt.check_file(self.path, '2021')
        self.assertEqual(row['outcome'], 'pass')
        self.assertEqual(common.sha384_file(os.path.join(self.root, self.path)), before)

    @unittest.skipUnless(helpers.have('rustfmt'), 'rustfmt not installed')
    def test_real_stdin_diff_is_failure_and_edition_is_used(self):
        helpers.write(self.root, self.path, 'async fn example(){ }\n')
        self.assertEqual(rustfmt.check_file(self.path, '2021')['outcome'], 'diff')
        self.assertEqual(rustfmt.check_file(self.path, '2015')['outcome'], 'error')

    @unittest.skipUnless(helpers.have('rustfmt'), 'rustfmt not installed')
    def test_real_formatter_cannot_fall_back_to_config_outside_project(self):
        helpers.write(self.root, 'rustfmt.toml', 'tab_spaces = 2\n')
        nested = os.path.join(self.root, 'project')
        helpers.write(nested, 'src/lib.rs', 'fn example() {\n    let _value = 1;\n}\n')
        with mock.patch.object(common, 'ROOT', nested):
            row = rustfmt.check_file('src/lib.rs', '2021', memory_kib=128 * 1024, timeout=5)
        self.assertEqual(row['outcome'], 'pass')
        self.assertIsNone(row['config_path'])

    @unittest.skipUnless(helpers.have('rustfmt'), 'rustfmt not installed')
    def test_hidden_config_takes_precedence_in_same_directory(self):
        helpers.write(self.root, self.path, 'fn example() {\n  let _value = 1;\n}\n')
        helpers.write(self.root, 'ws/rustfmt.toml', 'tab_spaces = 4\n')
        helpers.write(self.root, 'ws/.rustfmt.toml', 'tab_spaces = 2\n')
        row = rustfmt.check_file(self.path, '2021', memory_kib=128 * 1024, timeout=5)
        self.assertEqual(row['outcome'], 'pass')
        self.assertEqual(row['config_path'], 'ws/.rustfmt.toml')

    @unittest.skipUnless(helpers.have('rustfmt'), 'rustfmt not installed')
    def test_ancestor_config_is_used_for_stdin(self):
        helpers.write(self.root, self.path, 'fn example() {\n  let _value = 1;\n}\n')
        self.assertEqual(rustfmt.check_file(self.path, '2021')['outcome'], 'diff')
        helpers.write(self.root, 'ws/rustfmt.toml', 'tab_spaces = 2\n')
        self.assertEqual(rustfmt.check_file(self.path, '2021')['outcome'], 'pass')


class RegistrationCleanupTests(unittest.TestCase):
    def test_failed_formatter_kill_still_releases_watchdog(self):
        root = helpers.tmpdir(self)
        path = os.path.join(root, 'fixture.rs')
        with open(path, 'w') as handle:
            handle.write('fn main() {}\n')
        proc = mock.Mock(returncode=0)
        with mock.patch.object(common.command, 'spawn', return_value=proc), \
                mock.patch.object(rustfmt, '_config', return_value=('rustfmt.toml', b'')), \
                mock.patch.object(rustfmt, '_watch'), \
                mock.patch.object(rustfmt, '_kill', side_effect=RuntimeError('kill failed')), \
                mock.patch.object(common.command, 'release') as release:
            with self.assertRaisesRegex(RuntimeError, 'kill failed'):
                rustfmt.check_file(path, '2021')
        release.assert_called_once_with(proc)


if __name__ == '__main__':
    unittest.main()
