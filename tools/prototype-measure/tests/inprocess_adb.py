"""Run only the task-owned adb program in-process for state/parsing tests.

The same PROGRAM is executed by the subprocess fixture. Timer, idle callback,
signal and pipe tests explicitly retain control.command and a real child.
"""
import io
from pathlib import Path
import sys
from types import SimpleNamespace
from unittest import mock

from u10_fake import PROGRAM

CODE = compile(PROGRAM, '<u10-fake-adb>', 'exec')

# Reviewed state/parsing faults only. New faults must opt in after checking that
# no timeout, signal, idle/tick callback or child-lifetime boundary is under test.
STATE_FAULTS = frozenset((
    'profile-debug-listener', 'uid-unavailable', 'large-unix', 'abstract-loss', 'reverse-mismatch', 'reverse-duplicate', 'abstract-occupied', 'abstract-ip', 'unix-unavailable', 'scope-unavailable', '', 'device', 'empty-packages', 'package-exists', 'build', 'apk-build',
    'edge-before-bound', 'bound-malformed', 'edge-before-serving', 'edge-after-serving',
    'export-missing', 'export-oversized', 'export-malformed', 'export-test', 'export-remove',
    'reverse-conflict', 'reverse-create', 'reverse-remove', 'install', 'peer',
    'uninstall', 'uninstall-ambiguous', 'cleanup-loss', 'cleanup-swap',
    'wlan', 'vpn', 'wlan-vpn', 'cellular', 'network-unavailable',
    'scope-loopback', 'verifier-on', 'verifier-default', 'verifier-bad',
    'delayed-pid', 'oem-update',
))


class InProcessAdb:
    def __init__(self, path, command):
        self.path = str(path)
        self.command = command
        self.real = False

    def __call__(self, argv, cancel, outcome, maximum=65536, timeout=30,
                 data=None, allowed=(0,), timeout_outcome=None, on_idle=None,
                 idle_interval=10, on_tick=None, tick_interval=5):
        if self.real:
            return self.command(argv, cancel, outcome, maximum=maximum, timeout=timeout,
                                data=data, allowed=allowed, timeout_outcome=timeout_outcome,
                                on_idle=on_idle, idle_interval=idle_interval,
                                on_tick=on_tick, tick_interval=tick_interval)
        # Never fall through to an ambient adb or pretend to test a real timer.
        assert str(argv[0]) == self.path and Path(self.path).name == 'adb'
        import os
        assert os.environ.get('U10_FAULT', '') in STATE_FAULTS, 'fault requires real transport'
        cancel.check()
        output = io.BytesIO()
        code = None
        # PROGRAM uses binary stdout and sys.exit; each invocation gets a fresh
        # namespace, exactly as the executable does. State remains in its file.
        with mock.patch.object(sys, 'argv', list(argv)), \
                mock.patch.object(sys, 'stdout', SimpleNamespace(buffer=output)):
            try:
                exec(CODE, {})
            except SystemExit as error:
                code = error.code
        assert code is not None, 'fake must exit explicitly'
        cancel.check()
        from control import Failure
        value = output.getvalue()
        if len(value) > maximum or code not in allowed:
            raise Failure(outcome)
        return value
