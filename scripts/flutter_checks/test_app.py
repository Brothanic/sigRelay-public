"""Real Flutter checks integrated into Fast and Full, bounded and secret-safe."""
import os
import sys
import subprocess
import unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from lib import common


class FlutterApp(unittest.TestCase):
    def run_tool(self, argv, timeout=180):
        env = dict(os.environ)
        env.setdefault('PUB_CACHE', str(Path(common.cacheenv.cache_root(common.ROOT)) / 'pub'))
        proc = subprocess.run(argv, env=env, cwd=str(Path(common.ROOT) / 'app/flutter'),
                              capture_output=True, timeout=timeout)
        code, out, err = proc.returncode, proc.stdout, proc.stderr
        log = Path(common.ROOT) / 'target/flutter-checks'
        log.mkdir(parents=True, exist_ok=True)
        (log / (argv[1] + '.log')).write_bytes(out + err)
        self.assertEqual(code, 0, 'Flutter check failed; see target/flutter-checks')

    @classmethod
    def setUpClass(cls):
        # A clean tree must resolve the current lock, never stale package_config.
        case = cls()
        case.run_tool(['flutter', 'pub', 'get', '--offline', '--enforce-lockfile'])

    def test_analyzer(self):
        self.run_tool(['flutter', 'analyze', '--no-pub'])

    def test_unit_and_widget(self):
        self.run_tool(['flutter', 'test', '--no-pub', '--reporter', 'expanded'])
