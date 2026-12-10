"""Process lifecycle regression tests use fake tools, never rustup timing."""
import io
import os
import signal
import subprocess
import sys
import time
import unittest
from unittest import mock

import helpers
from lib import common


class ProcessBounds(unittest.TestCase):
    def test_default_bound_and_invalid_bounds(self):
        for bound in (None, 0, -1, float('inf'), float('nan')):
            with self.assertRaises(ValueError):
                common.run([sys.executable, '-V'], timeout=bound)
        with mock.patch.object(common.command, 'spawn') as launch, mock.patch.object(common, 'kill_group'), mock.patch.object(common.command, 'release'):
            launch.return_value.communicate.return_value = (b'', b'')
            common.run(['fake'])
            self.assertEqual(launch.return_value.communicate.call_args.kwargs['timeout'], common.RUN_TIMEOUT)

    def test_version_timeout_is_short_and_explicit(self):
        with mock.patch.object(common, 'VERSION_TIMEOUT', 0.1):
            self.assertEqual(common.tool_version([sys.executable, '-c', 'import time; time.sleep(60)']),
                             'unavailable (timeout)')

    def wait_ready(self, path, proc):
        end = time.monotonic() + 10
        while time.monotonic() < end:
            try:
                with open(path) as handle:
                    return int(handle.read())
            except (FileNotFoundError, ValueError):
                # Creation precedes write/close: an empty PID file is not ready.
                pass
            self.assertIsNone(proc.poll(), 'fake tool exited before publishing its PID')
            time.sleep(0.02)
        self.fail('fake tool did not publish a complete PID within 10s')

    def test_readiness_waits_for_complete_pid(self):
        proc = mock.Mock()
        proc.poll.return_value = None
        with mock.patch('builtins.open', side_effect=[io.StringIO(''), io.StringIO('123')]), \
                mock.patch.object(time, 'sleep'):
            self.assertEqual(self.wait_ready('fixture', proc), 123)

    def assert_dead(self, pid):
        end = time.monotonic() + 5
        while time.monotonic() < end:
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                return
            time.sleep(0.02)
        self.fail('fake tool survived cleanup')

    def test_timeout_kills_entire_child_group(self):
        root = helpers.tmpdir(self)
        pidfile = os.path.join(root, 'ready')
        code = ("import subprocess,sys,time,signal; "
                "p=subprocess.Popen([sys.executable,'-c','import time; time.sleep(60)']); "
                "open(sys.argv[1],'w').write(str(p.pid)); "
                "signal.signal(signal.SIGTERM,lambda *a: (p.wait(),sys.exit(0))); time.sleep(60)")
        status, _, _, _ = common.run([sys.executable, '-c', code, pidfile], timeout=0.5)
        self.assertEqual(status, 124)
        with open(pidfile) as handle:
            self.assert_dead(int(handle.read()))

    def test_entry_signals_reap_nested_sessions_and_merge_worktree(self):
        for entry in ('check', 'merge'):
            for signum in (signal.SIGTERM, signal.SIGINT):
                self.signal_entry(entry, signum)

    def test_term_ignoring_leaf_at_two_nested_levels(self):
        for timeout in (False, True):
            self.signal_entry('check', signal.SIGTERM, ignores_term=True, timeout=timeout)

    def signal_entry(self, entry, signum, ignores_term=False, timeout=False):
        root = helpers.scratch_repo(self, with_machinery=True)
        helpers.write(root, 'README.md', 'fixture\n')
        helpers.git(root, 'add', '-A')
        helpers.git(root, 'commit', '-qm', 'fixture')
        ready = os.path.join(root, 'ready')
        workdir = os.path.join(root, 'target', 'merge-fixture')
        slow = "import os,sys,time,signal; " + ("signal.signal(signal.SIGTERM,signal.SIG_IGN); " if ignores_term else "") + "open(sys.argv[1],'w').write(str(os.getpid())); time.sleep(60)"
        # Each common.run creates its own session. The outer gate must let the
        # nested gate handle TERM before enforcing KILL on its group.
        nested = ("import sys; sys.path.insert(0,'scripts'); from lib import common; "
                  "common.run([sys.executable,'-c',%r,%r],timeout=60)") % (slow, ready)
        setup = "import os,sys,runpy; sys.path.insert(0,'scripts'); from lib import common,checkrun; "
        call = "common.run([sys.executable,'-c',%r],timeout=%s)" % (nested, "5" if timeout else "60")
        if entry == 'check':
            setup += "checkrun.environment=lambda *a: " + call + "; sys.argv=['scripts/check','--fast']; "
            setup += "runpy.run_path('scripts/check',run_name='__main__')"
        else:
            setup += "scope=runpy.run_path('scripts/merge')['main'].__globals__; "
            setup += ("exec(%r,scope); scope['main'](['unused'])" % (
                "def run(args,state):\n    state['workdir']=%r\n    common.git('worktree','add','--detach',state['workdir'],'HEAD')\n    %s\n" % (workdir, call)))
        # Do not inherit the machinery runner's already-halved grace: this
        # fixture deliberately adds two more session-owning runners.
        env = dict(os.environ, SIGRELAY_RUN_GRACE='6')
        proc = subprocess.Popen([sys.executable, '-c', setup], cwd=root, env=env, start_new_session=True,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            child = self.wait_ready(ready, proc)
            start = time.monotonic()
            if not timeout:
                proc.send_signal(signum)
                self.assertEqual(proc.wait(timeout=10), 128 + signum,
                                 "entry=%s signal=%s" % (entry, signum))
            else:
                proc.wait(timeout=10)
            self.assertLess(time.monotonic() - start, 10)
            self.assert_dead(child)
            if entry == 'merge':
                self.assertFalse(os.path.exists(workdir))
                self.assertNotIn(workdir, helpers.git(root, 'worktree', 'list', '--porcelain'))
        finally:
            # Allow nested common.run sessions to unwind on assertion failures too.
            common.kill_group(proc)

    def test_killed_gate_reaps_nested_hanging_probe(self):
        root = helpers.tmpdir(self)
        ready = os.path.join(root, 'ready')
        slow = ("import os,sys,time,signal; signal.signal(signal.SIGTERM,signal.SIG_IGN); "
                "open(sys.argv[1],'w').write(str(os.getpid())); time.sleep(60)")
        nested = ("import sys; sys.path.insert(0,%r); from lib import common; "
                  "common.tool_version([sys.executable,'-c',%r,%r])") % (
                      os.path.join(common.ROOT, 'scripts'), slow, ready)
        setup = ("import sys; sys.path.insert(0,%r); from lib import common; "
                 "common.run([sys.executable,'-c',%r])") % (
                     os.path.join(common.ROOT, 'scripts'), nested)
        proc = subprocess.Popen([sys.executable, '-c', setup], start_new_session=True,
                                env=dict(os.environ, SIGRELAY_RUN_GRACE='1'),
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            child = self.wait_ready(ready, proc)
            proc.kill()  # No signal handler/finally can run in the dead gate.
            proc.wait(timeout=5)
            self.assert_dead(child)
        finally:
            common.kill_group(proc)

    def test_hanging_rust_pin_probe_uses_version_deadline(self):
        from lib import rust
        root = helpers.tmpdir(self)
        probe = helpers.write(root, 'rustc', '#!%s\nimport time\ntime.sleep(60)\n' % sys.executable)
        os.chmod(probe, 0o700)
        start = time.monotonic()
        with mock.patch.dict(os.environ, PATH=root + os.pathsep + os.environ['PATH']), \
                mock.patch.object(common, 'VERSION_TIMEOUT', 0.2):
            result = rust.toolchain()
        self.assertEqual(result.status, 'fail')
        self.assertLess(time.monotonic() - start, 5)

    def test_supervisor_preserves_command_signal_exit(self):
        for signum in (signal.SIGTERM, signal.SIGKILL):
            code, _, _, _ = common.run([sys.executable, '-c',
                                       'import os; os.kill(os.getpid(), %d)' % signum])
            self.assertEqual(code, -signum)

    def test_waits_for_output_from_exited_leaders_helpers(self):
        code, out, _, _ = common.run(['sh', '-c', '(sleep 0.2; echo late) & echo early'], timeout=3)
        self.assertEqual(code, 0)
        self.assertEqual(out, b'early\nlate\n')

    def test_one_watchdog_for_many_commands(self):
        common.run(['true'])
        watchdog = common.command._watchdog
        for _ in range(5):
            common.run(['true'])
        self.assertIs(common.command._watchdog, watchdog)
        self.assertIsNone(watchdog.poll())

    def test_stopped_watchdog_does_not_prevent_gate_kill(self):
        root = helpers.tmpdir(self)
        ready = os.path.join(root, 'ready')
        slow = ("import os,sys,time,signal; signal.signal(signal.SIGTERM,signal.SIG_IGN); "
                "open(sys.argv[1],'w').write(str(os.getpid())); time.sleep(60)")
        setup = ("import sys,os,signal; sys.path.insert(0,%r); from lib import common; "
                 "common.command._start(); os.kill(common.command._watchdog.pid,signal.SIGSTOP); "
                 "common.run([sys.executable,'-c',%r,%r],timeout=0.5); "
                 "os.kill(common.command._watchdog.pid,signal.SIGCONT)") % (
                     os.path.join(common.ROOT, 'scripts'), slow, ready)
        proc = subprocess.Popen([sys.executable, '-c', setup], start_new_session=True,
                                env=dict(os.environ, SIGRELAY_RUN_GRACE='0.2'))
        try:
            child = self.wait_ready(ready, proc)
            self.assertEqual(proc.wait(timeout=5), 0)
            self.assert_dead(child)
        finally:
            common.kill_group(proc)

    def test_killed_gate_reaps_rustfmt_launcher(self):
        root = helpers.tmpdir(self)
        ready = os.path.join(root, 'ready')
        source = helpers.write(root, 'source.rs', 'fn main() {}\n')
        slow = ("import os,sys,time,signal; signal.signal(signal.SIGTERM,signal.SIG_IGN); "
                "open(sys.argv[1],'w').write(str(os.getpid())); time.sleep(60)")
        setup = ("import sys; sys.path.insert(0,%r); from lib import common,rustfmt; "
                 "common.ROOT=%r; rustfmt.check_file('source.rs','2021', "
                 "command=[sys.executable,'-c',%r,%r])") % (
                     os.path.join(common.ROOT, 'scripts'), root, slow, ready)
        # The formatter's config resolver requires a tracked local snapshot.
        helpers.write(root, 'rustfmt.toml', 'edition = "2021"\n')
        proc = subprocess.Popen([sys.executable, '-c', setup], start_new_session=True,
                                env=dict(os.environ, SIGRELAY_RUN_GRACE='0.2'))
        try:
            child = self.wait_ready(ready, proc)
            proc.kill()
            proc.wait(timeout=5)
            self.assert_dead(child)
        finally:
            common.kill_group(proc)

    def test_failed_exec_does_not_break_watchdog(self):
        root = helpers.tmpdir(self)
        self.assertEqual(common.run([os.path.join(root, 'absent')])[0], 127)
        self.assertEqual(common.run(['true'])[0], 0)
        self.assertIsNone(common.command._watchdog.poll())


class WatchdogCleanupTests(unittest.TestCase):
    def test_permission_error_does_not_skip_other_groups_or_escalation(self):
        from lib import command
        calls = []
        def kill(pid, sig):
            calls.append((pid, sig))
            if pid == 101:
                raise PermissionError('unreaped group')
        with mock.patch.object(command.os, 'read', side_effect=[b'+1:101\n+2:102\n', b'']), \
                mock.patch.object(command.os, 'close'), mock.patch.object(command.signal, 'signal'), \
                mock.patch.object(command.os, 'killpg', side_effect=kill), \
                mock.patch.object(command.time, 'sleep'):
            command.watch(999)
        self.assertEqual(calls, [(101, signal.SIGTERM), (102, signal.SIGTERM),
                                 (101, signal.SIGKILL), (102, signal.SIGKILL)])

    def test_failed_kill_still_releases_registration_and_closes_pipes(self):
        proc = mock.Mock()
        proc.communicate.return_value = (b'', b'')
        with mock.patch.object(common.command, 'spawn', return_value=proc), \
                mock.patch.object(common, 'kill_group', side_effect=RuntimeError('kill failed')), \
                mock.patch.object(common.command, 'release') as release:
            with self.assertRaisesRegex(RuntimeError, 'kill failed'):
                common.run(['fake'])
        release.assert_called_once_with(proc)
        for stream in (proc.stdin, proc.stdout, proc.stderr):
            stream.close.assert_called_once_with()
