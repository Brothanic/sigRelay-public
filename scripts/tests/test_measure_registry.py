"""The Full partitions cover discovery exactly once with stable test identities."""
import json
import subprocess
import sys
import unittest
from lib import common, testsrun


class MeasurementRegistryTests(unittest.TestCase):
    def test_full_partitions_preserve_all_discovered_identities_once(self):
        full = testsrun.items_for('full', testsrun.load_items())
        partitions = [i for i in full if i.get('identity_prefix') == 'prototype-measure']
        self.assertEqual([i['id'] for i in partitions],
                         ['prototype-measure-pure', 'prototype-measure-session', 'prototype-measure-full'])
        code = """import json, unittest
def cases(suite):
 for case in suite:
  if isinstance(case, unittest.TestSuite): yield from cases(case)
  else: yield case
print(json.dumps([t.id() for t in cases(unittest.defaultTestLoader.discover('tools/prototype-measure/tests'))]))
"""
        result = subprocess.run([sys.executable, '-B', '-c', code], cwd=common.ROOT,
                                capture_output=True, timeout=30, check=True)
        identities = json.loads(result.stdout)
        self.assertTrue(identities)
        self.assertEqual(len(identities), len(set(identities)))
        self.assertFalse(any(name.startswith("unittest.loader._FailedTest.") for name in identities))
        def matches(name, patterns):
            return any(name == p or (p.endswith('.') and name.startswith(p)) for p in patterns)
        ownership = {name: [] for name in identities}
        for item in partitions:
            self.assertEqual(item['start'], 'tools/prototype-measure/tests')
            self.assertEqual(item['identity_prefix'], 'prototype-measure')
            for name in identities:
                if (not item.get('include') or matches(name, item['include'])) and not matches(name, item.get('exclude', [])):
                    ownership[name].append(item['id'])
            for pattern in item.get('include', []) + item.get('exclude', []):
                self.assertTrue(any(matches(name, [pattern]) for name in identities), pattern)
        self.assertTrue(all(len(owners) == 1 for owners in ownership.values()),
                        {name: owners for name, owners in ownership.items() if len(owners) != 1})
        fast = next(i for i in testsrun.load_items() if i['id'] == 'prototype-measure')
        pure = next(i for i in partitions if i['id'] == 'prototype-measure-pure')
        integrations = [i for i in partitions if i['id'] != 'prototype-measure-pure']
        self.assertEqual(pure['exclude'], fast['exclude'])
        self.assertEqual([p for i in integrations for p in i['include']], fast['exclude'])

    def test_full_builds_precede_integration_execution(self):
        full = testsrun.items_for('full', testsrun.load_items())
        ids = [item['id'] for item in full]
        builds = next(i for i in full if i['id'] == 'prototype-measure-builds')
        self.assertEqual(builds['start'], 'scripts/measure_builds')
        self.assertLess(ids.index(builds['id']), ids.index('prototype-measure-session'))
        self.assertEqual(ids.index('prototype-measure-full'), ids.index('prototype-measure-session') + 1)
        self.assertNotIn(builds, testsrun.items_for('fast', testsrun.load_items()))
