"""Real synthetic installer lifetime: deadline, owned cleanup and interrupted runner."""
import json
import os
from pathlib import Path
import selectors
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock
from u10_fake import PROGRAM
from u10_install_fixture import ReadyInstallChild, control

# This runner intentionally has default SIGTERM handling: unittest cleanups
# cannot run on death, and the install fixture must detect its missing parent.
RUNNER = """import os,sys,time,unittest
sys.path.insert(0,sys.argv[1])
from u10_install_fixture import ReadyInstallChild,control
os.environ['U10_FAKE_PARENT_PID']=str(os.getpid())
c=ReadyInstallChild([sys.argv[2],'-s','fixture','install','-r','synthetic.apk'],control.Cancellation(),'artifact',owner=unittest.TestCase())
print(c.proc.pid,flush=True)
time.sleep(60)
"""


def owned_live(pid, executable):
    # An exited orphan may briefly be a zombie (or remain so under a container's
    # PID 1). A reused PID is not ours and must never be signalled by cleanup.
    row = subprocess.run(['ps', '-p', str(pid), '-o', 'stat=', '-o', 'args='],
                         capture_output=True, text=True, timeout=5).stdout.split(None, 1)
    return len(row) == 2 and not row[0].startswith('Z') and str(executable) in row[1]


class InstallLifetime(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.exe = self.root / 'adb'
        self.exe.write_text(PROGRAM)
        self.exe.chmod(0o700)
        (self.root / 'adb-state').write_text(json.dumps({'calls': [], 'installed': False}))
        env = dict(U10_FAKE_ROOT=str(self.root), U10_FAULT='verification-prompt-idle',
                   U10_FAKE_PARENT_PID=str(os.getpid()))
        patch = mock.patch.dict(os.environ, env)
        patch.start(); self.addCleanup(patch.stop)
        # Parent-death checks must use the default, even if the caller overrides it.
        os.environ.pop('U10_FAKE_INSTALL_DEADLINE', None)

    def child(self, owner):
        return ReadyInstallChild([str(self.exe), '-s', 'fixture', 'install', '-r', 'synthetic.apk'],
                                 control.Cancellation(), 'artifact', owner=owner)

    def test_hard_deadline_exits_without_installing(self):
        # Exercise the real deadline path without adding 35 s to serial Fast.
        # Other lifetime tests leave the 35 s default intact: their 5 s parent-
        # death check cannot pass merely by waiting for this shortened deadline.
        started = time.monotonic()
        with mock.patch.dict(os.environ, U10_FAKE_INSTALL_DEADLINE='1.5'):
            child = self.child(self)
        self.assertEqual(child.proc.wait(timeout=6), 73)
        self.assertGreaterEqual(time.monotonic() - started, 1.5)
        self.assertFalse(json.loads((self.root / 'adb-state').read_text())['installed'])

    def test_test_cleanup_terminates_owned_session(self):
        owner = unittest.TestCase()
        child = self.child(owner)
        self.addCleanup(child.stop_owned_session)
        self.assertEqual(os.getpgid(child.proc.pid), child.proc.pid)
        with mock.patch.object(os, 'killpg', wraps=os.killpg) as stop:
            owner.doCleanups()
        stop.assert_called_with(child.proc.pid, signal.SIGTERM)
        self.assertIsNotNone(child.proc.poll())

    def test_runner_sigterm_leaves_no_live_install_child(self):
        runner = subprocess.Popen([sys.executable, '-u', '-c', RUNNER,
                                   str(Path(__file__).parent), str(self.exe)],
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, start_new_session=True)
        pid = None
        try:
            with selectors.DefaultSelector() as ready:
                ready.register(runner.stdout, selectors.EVENT_READ)
                self.assertTrue(ready.select(30), 'runner did not publish child readiness')
                pid = int(runner.stdout.readline())
            self.assertTrue(owned_live(pid, self.exe))
            os.killpg(runner.pid, signal.SIGTERM)
            self.assertEqual(runner.wait(timeout=10), -signal.SIGTERM)
            end = time.monotonic() + 5
            while owned_live(pid, self.exe) and time.monotonic() < end:
                time.sleep(.05)
            self.assertFalse(owned_live(pid, self.exe), 'install child survived runner SIGTERM')
            self.assertFalse(json.loads((self.root / 'adb-state').read_text())['installed'])
        finally:
            if runner.poll() is None:
                os.killpg(runner.pid, signal.SIGTERM)
                runner.wait(timeout=10)
            runner.stdout.close()
            if pid is not None and owned_live(pid, self.exe):
                os.killpg(pid, signal.SIGTERM)
                end = time.monotonic() + 5
                while owned_live(pid, self.exe) and time.monotonic() < end:
                    time.sleep(.05)
                self.assertFalse(owned_live(pid, self.exe), 'owned fallback cleanup failed')
