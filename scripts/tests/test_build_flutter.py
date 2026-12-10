"""Cleanup failure must preserve the useful build error and log its own failure."""
import contextlib
import io
from pathlib import Path
import runpy
import subprocess
import unittest
from unittest import mock

import helpers


class FlutterCleanup(unittest.TestCase):
    def test_stop_failure_preserves_original_exception(self):
        stop = runpy.run_path(str(Path(helpers.SCRIPTS) / 'build-flutter'))['stop_gradle']
        for error in (RuntimeError('stop'), OSError('spawn'), subprocess.TimeoutExpired('gradle', 60)):
            with self.subTest(error=type(error).__name__):
                run = mock.Mock(side_effect=error)
                original = RuntimeError('apk failed')
                with contextlib.redirect_stderr(io.StringIO()) as stderr:
                    try:
                        try:
                            raise original
                        finally:
                            stop(run, Path('/synthetic/android'))
                    except RuntimeError as observed:
                        self.assertIs(observed, original)
                self.assertIn('gradle-stop.log', stderr.getvalue())
                run.assert_called_once_with('gradle-stop', ['./gradlew', '--stop'],
                                            Path('/synthetic/android'), timeout=60)
