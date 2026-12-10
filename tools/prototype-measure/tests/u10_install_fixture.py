"""Readiness and owned-session cleanup for stalled synthetic installers only."""
import os
import signal
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'u10-session'))
import control


class ReadyInstallChild(control.Child):
    def __init__(self, argv, *args, owner, **kwargs):
        super().__init__(argv, *args, **kwargs)
        if argv[3:4] == ['install'] and '-r' in argv:
            owner.addCleanup(self.stop_owned_session)
            try:
                owner.assertEqual(self.read(14, timeout=30), b'INSTALL_READY\n')
            except BaseException:
                self.stop_owned_session()
                raise

    def stop_owned_session(self):
        # Child creates a new session, whose id is its Popen pid. Stop it before
        # Child.stop's graceful wait, including readiness failures and test errors.
        if self.proc.poll() is None:
            try:
                os.killpg(self.proc.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
        self.stop()
