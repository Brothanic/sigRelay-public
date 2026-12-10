"""Fast/Full overlap preserves real outcomes, order, deadlines and child ownership."""
from pathlib import Path
import json
import os
import subprocess
import time
import tempfile
import unittest
from unittest import mock

from lib import capacity, common, itemparallel, testcheck


class ItemOverlapTests(unittest.TestCase):
    def setUp(self):
        self.cpus = mock.patch.object(capacity, 'cpus', return_value=10)
        self.cpus.start()
        self.addCleanup(self.cpus.stop)
        setting = mock.patch.dict(os.environ, {capacity.ENV: '1'})
        setting.start()
        self.addCleanup(setting.stop)

    def test_small_or_scaled_full_is_entirely_serial(self):
        items = [dict(id=name, tier='full', kind='python-unittest') for name in
                 ('machinery', 'prototype-measure-pure', 'prototype-measure-session', 'prototype-measure-full')]
        for cpus, scale in [(2, '1'), (10, '2.5'), (7, '1')]:
            with self.subTest(cpus=cpus, scale=scale), mock.patch.object(capacity, 'cpus', return_value=cpus), \
                    mock.patch.dict(os.environ, {capacity.ENV: scale}), \
                    mock.patch.object(itemparallel.command, 'spawn') as spawn, \
                    mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=lambda i,*a:i['id']):
                self.assertEqual(itemparallel.run_items(items, True, overlap=True), [i['id'] for i in items])
                spawn.assert_not_called()

    def test_session_timeout_finishes_slow_cleanup_of_detached_groups(self):
        with tempfile.TemporaryDirectory() as root:
            ready, done = str(Path(root, 'pids')), str(Path(root, 'cleaned'))
            body = (' def test_wait(self):\n'
                    '  import subprocess, sys, signal\n'
                    '  children = [subprocess.Popen([sys.executable,"-c","import time; time.sleep(60)"], start_new_session=True) for _ in range(2)]\n'
                    '  try:\n'
                    '   open(%r,"w").write(" ".join(str(p.pid) for p in children))\n'
                    '   time.sleep(60)\n'
                    '  finally:\n'
                    '   time.sleep(2)\n'
                    '   for p in children: os.killpg(p.pid, signal.SIGTERM); p.wait(timeout=5)\n'
                    '   open(%r,"w").close()\n') % (ready, done)
            item = self.fixture(root, 'session_fixture', body, timeout=1)
            item.update(id='prototype-measure-session', tier='full', identity_prefix='prototype-measure',
                        include=['test_fixture.T.'], cleanup_grace=60)
            product = self.fixture(root, 'smoke_fixture', ' def test_ok(self): pass\n')
            product.update(id='prototype-measure-full', tier='full', identity_prefix='prototype-measure')
            try:
                rows = itemparallel.run_items([item, product], True, overlap=True)
                self.assertTrue(rows[0]['timed_out'])
                self.assertTrue(Path(done).exists(), 'TERM cleanup was pre-empted')
                for pid in Path(ready).read_text().split():
                    with self.assertRaises(ProcessLookupError): os.kill(int(pid), 0)
            finally:
                if Path(ready).exists():
                    import signal
                    for pid in Path(ready).read_text().split():
                        try: os.killpg(int(pid), signal.SIGKILL)
                        except ProcessLookupError: pass

    def fixture(self, root, label, body, timeout=10):
        folder = Path(root, label)
        folder.mkdir()
        (folder / 'test_fixture.py').write_text('import os, time, unittest\nclass T(unittest.TestCase):\n' + body)
        return {'id': label, 'tier': 'fast', 'kind': 'python-unittest', 'start': str(folder), 'timeout': timeout}

    def test_serial_parallel_results_failures_subtests_and_order_match(self):
        with tempfile.TemporaryDirectory() as root:
            machinery = self.fixture(root, 'machinery',
                ' def test_bad(self):\n  for i in (1,2):\n   with self.subTest(i=i): self.fail("synthetic")\n')
            product = self.fixture(root, 'product', ' def test_ok(self): pass\n')
            rows = [list(itemparallel.run_items([machinery, product], True, overlap=mode)) for mode in (False, True)]
            for key in ('id', 'config', 'command', 'cwd', 'exit_code', 'timed_out', 'counts', 'results', 'harness_problems'):
                self.assertEqual([r[key] for r in rows[0]], [r[key] for r in rows[1]])
            self.assertEqual(rows[1][0]['counts']['failed'], 2)
            self.assertTrue(testcheck.item_problems(machinery, rows[1][0], set()))

    def test_machinery_really_overlaps_product_and_raw_evidence_is_retained(self):
        with tempfile.TemporaryDirectory() as root:
            marker = str(Path(root, 'product-started'))
            machinery = self.fixture(root, 'machinery',
                ' def test_wait(self):\n  deadline = time.monotonic() + 8\n'
                '  while not os.path.exists(%r) and time.monotonic() < deadline: time.sleep(.01)\n'
                '  self.assertTrue(os.path.exists(%r))\n' % (marker, marker))
            product = self.fixture(root, 'product', ' def test_start(self): open(%r, "w").close()\n' % marker)
            raw = common.RawLogs(str(Path(root, 'raw')))
            rows = list(itemparallel.run_items([machinery, product], True, raw, overlap=True))
            self.assertEqual([r['id'] for r in rows], ['machinery', 'product'])
            for row in rows:
                self.assertEqual(row['exit_code'], 0)
                self.assertEqual(row['harness_problems'], [])
                path = Path(root, row['raw_log']['file'])
                self.assertEqual(common.sha384_file(path), row['raw_log']['sha384'])

    def test_timeout_and_abrupt_test_death_are_never_lost(self):
        with tempfile.TemporaryDirectory() as root:
            product = self.fixture(root, 'product', ' def test_ok(self): pass\n')
            for label, body, timeout in (
                    ('timeout', ' def test_wait(self): time.sleep(20)\n', .2),
                    ('death', ' def test_die(self): os._exit(7)\n', 10)):
                item = self.fixture(root, label, body, timeout)
                item['id'] = 'machinery'
                rows = list(itemparallel.run_items([item, product], True, overlap=True))
                self.assertEqual(rows[0]['exit_code'], 124 if label == 'timeout' else 7)
                self.assertTrue(testcheck.item_problems(item, rows[0], set()))
                self.assertEqual(rows[1]['exit_code'], 0)

    def test_intermediary_crash_fails_and_preserves_diagnostic(self):
        with tempfile.TemporaryDirectory() as root:
            item = self.fixture(root, 'machinery', ' def test_ok(self): pass\n')
            product = dict(item, id='product')
            raw = common.RawLogs(str(Path(root, 'raw')))
            with mock.patch.object(itemparallel, '_CHILD', 'raise RuntimeError("synthetic")'):
                with self.assertRaisesRegex(RuntimeError, 'intermediary failed'):
                    list(itemparallel.run_items([item, product], True, raw, overlap=True))
            self.assertIn('synthetic', Path(raw.folder, 'machinery-intermediary.log').read_text())

    def test_product_only_and_non_fast_modes_use_the_serial_runner(self):
        items = [{'id': 'machinery', 'kind': 'python-unittest'}, {'id': 'product'}]
        with mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=lambda item, *a: item['id']) as run:
            self.assertEqual(list(itemparallel.run_items(items, True)), ['machinery', 'product'])
            self.assertEqual(list(itemparallel.run_items(items[1:], True, overlap=True)), ['product'])
            self.assertEqual(list(itemparallel.run_items(items[:1], True, overlap=True)), ['machinery'])
            self.assertEqual(run.call_count, 4)

    def test_long_keeps_machinery_and_products_serial(self):
        for tier in ('long',):
            with self.subTest(tier=tier):
                items = [{'id': 'machinery', 'kind': 'python-unittest', 'tier': tier},
                         {'id': 'product', 'kind': 'cargo', 'tier': tier},
                         {'id': 'prototype-measure', 'kind': 'python-unittest', 'tier': tier}]
                def record(item, *args):
                    return dict(id=item['id'], results={item['id'] + '::ok': 'ok'},
                                exit_code=0, timed_out=False, harness_problems=[])
                with mock.patch.object(testcheck.testsrun, 'load_items', return_value=items), \
                        mock.patch.object(testcheck.knownfail, 'load', return_value=[]), \
                        mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=record) as run, \
                        mock.patch.object(itemparallel.command, 'spawn') as spawn:
                    result = testcheck.tests_check(tier, True)
                spawn.assert_not_called()
                self.assertEqual([call.args[0]['id'] for call in run.call_args_list],
                                 ['machinery', 'product', 'prototype-measure'])
                self.assertEqual(result.status, 'pass', result.summary)

    def test_product_abort_reaps_intermediary_and_nested_child_before_release(self):
        with tempfile.TemporaryDirectory() as root:
            ready = Path(root, 'ready')
            child = ("import os,time; open(%r,'w').write(str(os.getpid())); time.sleep(60)"
                     % str(ready))
            intermediary = ("import sys; sys.path.insert(0,'scripts'); from lib import common; "
                            "common.run([sys.executable,'-c',%r],timeout=60)" % child)
            spawned = []
            spawn = itemparallel.command.spawn
            cleanup_order = []
            kill_group = common.kill_group
            release_proc = itemparallel.command.release
            def clean(proc):
                kill_group(proc)
                cleanup_order.append('cleaned')
            def retire(proc):
                self.assertEqual(cleanup_order, ['cleaned'])
                self.assertIsNotNone(proc.poll())
                release_proc(proc)
                cleanup_order.append('released')
            def capture(*args, **kwargs):
                proc = spawn(*args, **kwargs)
                spawned.append(proc)
                return proc
            def abort(*args):
                end = time.monotonic() + 10
                while time.monotonic() < end:
                    if ready.exists() and ready.read_text():
                        raise RuntimeError('product aborted')
                    time.sleep(.01)
                self.fail('nested child never became ready')
            items = [{'id': 'machinery', 'kind': 'python-unittest', 'timeout': 60},
                     {'id': 'product'}]
            try:
                with mock.patch.object(itemparallel, '_CHILD', intermediary), \
                        mock.patch.object(itemparallel.command, 'spawn', side_effect=capture), \
                        mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=abort), \
                        mock.patch.object(itemparallel.common, 'kill_group', side_effect=clean), \
                        mock.patch.object(itemparallel.command, 'release', side_effect=retire) as release:
                    with self.assertRaisesRegex(RuntimeError, 'product aborted'):
                        itemparallel.run_items(items, True, overlap=True)
                    release.assert_called_once_with(spawned[0])
                    self.assertEqual(cleanup_order, ['cleaned', 'released'])
                    self.assertIsNotNone(spawned[0].poll())
                    pid = int(ready.read_text())
                    with self.assertRaises(ProcessLookupError):
                        os.kill(pid, 0)
            finally:
                # Keep the regression safe even when cleanup is deliberately mutated.
                for proc in spawned:
                    common.kill_group(proc)

    def test_hung_intermediary_has_outer_deadline_and_is_cleaned_up(self):
        items = [{'id': 'machinery', 'kind': 'python-unittest', 'timeout': 10},
                 {'id': 'product'}]
        proc = mock.Mock()
        # Model a hung intermediary without spending the real 30-second allowance.
        # Requiring the argument also catches replacement with an unbounded wait.
        def hung_wait(*, timeout):
            self.assertEqual(timeout, 22)
            raise subprocess.TimeoutExpired('intermediary', timeout)
        proc.wait.side_effect = hung_wait
        with mock.patch.object(itemparallel.command, 'spawn', return_value=proc), \
                mock.patch.object(itemparallel.testsrun, 'run_item', return_value={}), \
                mock.patch.object(itemparallel, 'time', mock.Mock(monotonic=mock.Mock(side_effect=[100, 108]))), \
                mock.patch.object(itemparallel.common, 'kill_group') as kill, \
                mock.patch.object(itemparallel.command, 'release') as release:
            with self.assertRaises(subprocess.TimeoutExpired):
                itemparallel.run_items(items, True, overlap=True)
        proc.wait.assert_called_once_with(timeout=22)
        kill.assert_called_once_with(proc)
        release.assert_called_once_with(proc)

    def test_fast_measurement_runs_alone_after_every_other_item_in_config_order(self):
        with tempfile.TemporaryDirectory() as root:
            done = {name: str(Path(root, name + '-done')) for name in ('machinery', 'before', 'after')}
            started = str(Path(root, 'measure-started'))
            def finishing(name, wait=0):
                return (' def test_work(self):\n  time.sleep(%r)\n'
                        '  self.assertFalse(os.path.exists(%r))\n'
                        '  open(%r, "w").close()\n' % (wait, started, done[name]))
            machinery = self.fixture(root, 'machinery', finishing('machinery', 1.5))
            before = self.fixture(root, 'before', finishing('before'))
            measurement = self.fixture(root, 'prototype-measure',
                ' def test_alone(self):\n  open(%r, "w").close()\n'
                '  self.assertTrue(all(os.path.exists(p) for p in %r))\n' % (started, sorted(done.values())))
            after = self.fixture(root, 'after', finishing('after'))
            spawned = []
            spawn = itemparallel.command.spawn
            def capture(argv, *args, **kwargs):
                if argv[1:3] == ['-c', itemparallel._CHILD]:  # intermediaries, not item commands
                    spawned.append(json.loads(argv[-1])[0]['id'])
                return spawn(argv, *args, **kwargs)
            with mock.patch.object(itemparallel.command, 'spawn', side_effect=capture):
                rows = itemparallel.run_items([machinery, before, measurement, after], True, overlap=True)
            self.assertEqual(spawned, ['machinery'])
            self.assertEqual([r['id'] for r in rows], ['machinery', 'before', 'prototype-measure', 'after'])
            self.assertEqual([r['exit_code'] for r in rows], [0, 0, 0, 0])
            self.assertTrue(all(not r['harness_problems'] for r in rows))
            self.assertEqual(list(rows[2]['results']), ['prototype-measure::test_fixture.T.test_alone'])

    def test_fast_measurement_alone_still_runs_without_other_items(self):
        with mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=lambda item, *a: item['id']) as run, \
                mock.patch.object(itemparallel.command, 'spawn') as spawn:
            items = [dict(id='prototype-measure', kind='python-unittest', tier='fast')]
            self.assertEqual(itemparallel.run_items(items, True, overlap=True), ['prototype-measure'])
            spawn.assert_not_called()
            self.assertEqual(run.call_count, 1)

    def test_aborted_products_never_start_the_fast_measurement(self):
        items = [dict(id='machinery', kind='python-unittest', tier='fast', timeout=60),
                 dict(id='product', kind='cargo', tier='fast'),
                 dict(id='prototype-measure', kind='python-unittest', tier='fast')]
        started = []
        def run(item, *args):
            started.append(item['id'])
            raise RuntimeError('product aborted')
        with tempfile.TemporaryDirectory() as root:
            machinery = self.fixture(root, 'machinery', ' def test_ok(self): pass\n')
            items[0] = machinery
            with mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=run):
                with self.assertRaisesRegex(RuntimeError, 'product aborted'):
                    itemparallel.run_items(items, True, overlap=True)
        self.assertEqual(started, ['product'])

    def test_solo_measurement_timeout_and_crash_remain_failures(self):
        with tempfile.TemporaryDirectory() as root:
            machinery = self.fixture(root, 'machinery', ' def test_ok(self): pass\n')
            product = self.fixture(root, 'product', ' def test_ok(self): pass\n')
            for label, body, timeout in (
                    ('timeout', ' def test_wait(self): time.sleep(20)\n', .2),
                    ('death', ' def test_die(self): os._exit(7)\n', 10)):
                measurement = self.fixture(root, label, body, timeout)
                measurement['id'] = 'prototype-measure'
                rows = itemparallel.run_items([machinery, product, measurement], True, overlap=True)
                self.assertEqual([r['id'] for r in rows], ['machinery', 'product', 'prototype-measure'])
                self.assertEqual([r['exit_code'] for r in rows[:2]], [0, 0])
                self.assertEqual(rows[2]['exit_code'], 124 if label == 'timeout' else 7)
                self.assertTrue(testcheck.item_problems(measurement, rows[2], set()))

    def test_product_abort_reaps_both_intermediaries_and_their_nested_children(self):
        with tempfile.TemporaryDirectory() as root:
            # Each intermediary has a separately observable real grandchild.
            child = "import os,time; open(%r,'w').write(str(os.getpid())); time.sleep(60)"
            intermediary = (
                "import json,sys; sys.path.insert(0,'scripts'); from lib import common; "
                "name=json.loads(sys.argv[1])[0]['id']; "
                "common.run([sys.executable,'-c',%r %% (%r + '/' + name)],timeout=60)"
                % (child, root))
            spawned = []
            spawn = itemparallel.command.spawn
            def capture(*args, **kwargs):
                proc = spawn(*args, **kwargs)
                spawned.append(proc)
                return proc
            def abort(*args):
                end = time.monotonic() + 10
                while time.monotonic() < end:
                    if all(Path(root, name).exists() and Path(root, name).read_text()
                           for name in ('machinery', 'prototype-measure-pure')):
                        raise RuntimeError('product aborted')
                    time.sleep(.01)
                self.fail('both nested children never became ready')
            items = [dict(id=name, kind='python-unittest', tier='full', timeout=60)
                     for name in ('machinery', 'prototype-measure-pure')] + [dict(id='product', tier='full')]
            try:
                with mock.patch.object(itemparallel, '_CHILD', intermediary), \
                        mock.patch.object(itemparallel.command, 'spawn', side_effect=capture), \
                        mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=abort):
                    with self.assertRaisesRegex(RuntimeError, 'product aborted'):
                        itemparallel.run_items(items, True, overlap=True)
                self.assertEqual(len(spawned), 2)
                self.assertTrue(all(proc.poll() is not None for proc in spawned))
                for name in ('machinery', 'prototype-measure-pure'):
                    with self.assertRaises(ProcessLookupError):
                        os.kill(int(Path(root, name).read_text()), 0)
            finally:
                for proc in spawned:
                    common.kill_group(proc)

    def test_fast_relay_partitions_run_serially(self):
        items = [item for item in testcheck.testsrun.load_items() if
                 item["tier"] == "fast" and item.get("workspace") == "relay"]
        self.assertEqual(len(items), 8)
        with mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=lambda item, *args: item['id']) as run, \
                mock.patch.object(itemparallel.command, 'spawn') as spawn:
            self.assertEqual(itemparallel.run_items(items, True, overlap=True), [item['id'] for item in items])
            self.assertEqual([call.args[0] for call in run.call_args_list], items)
            spawn.assert_not_called()

    def test_full_independent_suites_overlap_products_in_configured_order(self):
        with tempfile.TemporaryDirectory() as root:
            marker = str(Path(root, 'product-started'))
            body = (' def test_wait(self):\n  deadline = time.monotonic() + 8\n'
                    '  while not os.path.exists(%r) and time.monotonic() < deadline: time.sleep(.01)\n'
                    '  self.assertTrue(os.path.exists(%r))\n' % (marker, marker))
            items = [self.fixture(root, 'machinery', body),
                     self.fixture(root, 'product', ' def test_start(self): open(%r, "w").close()\n' % marker),
                     self.fixture(root, 'hpke-independent-go', body)]
            for item in items:
                item['tier'] = 'full'
            # Fixture registries in the real repository root: the required-item guard is not under test here.
            with mock.patch.object(testcheck.testsrun, 'load_items', return_value=items), \
                    mock.patch.object(testcheck.testsrun, 'required_item_problems', return_value=[]), \
                    mock.patch.object(testcheck.knownfail, 'load', return_value=[]):
                result = testcheck.tests_check('full', True)
            self.assertEqual(result.status, 'pass', result.summary)
            self.assertEqual([r['id'] for r in result.details['items']], [i['id'] for i in items])

    def test_full_overlap_still_refuses_duplicate_test_identities(self):
        with tempfile.TemporaryDirectory() as root:
            items = [self.fixture(root, name, ' def test_ok(self): pass\n')
                     for name in ('machinery', 'hpke-independent-go')]
            for item in items:
                item.update(tier='full', identity_prefix='same')
            with mock.patch.object(testcheck.testsrun, 'load_items', return_value=items), \
                    mock.patch.object(testcheck.testsrun, 'required_item_problems', return_value=[]), \
                    mock.patch.object(testcheck.knownfail, 'load', return_value=[]):
                result = testcheck.tests_check('full', True)
            self.assertEqual(result.status, 'fail')
            self.assertIn('duplicate test identity across items', result.summary)

    def test_full_builds_and_integration_measurements_keep_the_serial_barrier(self):
        items = [dict(id='prototype-measure-builds', kind='python-unittest', tier='full'),
                 dict(id='prototype-measure-full', kind='python-unittest', tier='full'),
                 dict(id='network-build-boundaries', kind='python-unittest', tier='full')]
        with mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=lambda i,*a: i['id']), \
                mock.patch.object(itemparallel.command, 'spawn') as spawn:
            self.assertEqual(itemparallel.run_items(items, True, overlap=True), [i['id'] for i in items])
            spawn.assert_not_called()

    def test_full_pure_measurement_partitions_overlap_with_stable_prefix(self):
        with tempfile.TemporaryDirectory() as root:
            marker = str(Path(root, 'product-started'))
            body = (' def test_wait(self):\n  deadline = time.monotonic() + 8\n'
                    '  while not os.path.exists(%r) and time.monotonic() < deadline: time.sleep(.01)\n'
                    '  self.assertTrue(os.path.exists(%r))\n' % (marker, marker))
            items = [self.fixture(root, name, body) for name in
                     ('hpke-independent-go', 'prototype-measure-pure')]
            for item in items:
                item.update(tier='full', identity_prefix='prototype-measure')
            items.append(self.fixture(root, 'product',
                         ' def test_start(self): open(%r, "w").close()\n' % marker))
            rows = itemparallel.run_items(items, True, overlap=True)
            self.assertEqual([r['id'] for r in rows], [i['id'] for i in items])
            self.assertEqual([r['exit_code'] for r in rows], [0, 0, 0])
            for row in rows[:2]:
                self.assertEqual(list(row['results']), ['prototype-measure::test_fixture.T.test_wait'])

    def test_full_integration_pair_overlaps_after_builds_and_finishes_before_next_item(self):
        with tempfile.TemporaryDirectory() as root:
            built = str(Path(root, 'built'))
            build = self.fixture(root, 'prototype-measure-builds',
                                 ' def test_build(self): open(%r, "w").close()\n' % built)
            pair = []
            for label, other in (('session', 'full'), ('full', 'session')):
                body = (' def test_ready(self):\n  self.assertTrue(os.path.exists(%r))\n'
                        '  open(%r,"w").close()\n  end=time.monotonic()+8\n'
                        '  while not os.path.exists(%r) and time.monotonic()<end: time.sleep(.01)\n'
                        '  self.assertTrue(os.path.exists(%r))\n  open(%r,"w").close()\n' %
                        (built, str(Path(root,label+'-started')), str(Path(root,other+'-started')),
                         str(Path(root,other+'-started')), str(Path(root,label+'-done'))))
                item = self.fixture(root, 'prototype-measure-' + label, body)
                item.update(tier='full', identity_prefix='prototype-measure')
                pair.append(item)
            after = self.fixture(root, 'network-build-boundaries',
                ' def test_done(self):\n  self.assertTrue(all(os.path.exists(p) for p in %r))\n' %
                [str(Path(root,label+'-done')) for label in ('session','full')])
            build['tier'] = after['tier'] = 'full'
            items = [build] + pair + [after]
            raw = common.RawLogs(str(Path(root, 'raw')))
            rows = itemparallel.run_items(items, True, raw, overlap=True)
            self.assertEqual([r['id'] for r in rows], [i['id'] for i in items])
            for row in rows:
                self.assertEqual(row['exit_code'], 0)
                self.assertEqual(row['harness_problems'], [])
                self.assertEqual(common.sha384_file(Path(root,row['raw_log']['file'])), row['raw_log']['sha384'])
            self.assertFalse(itemparallel._measurement_pair(pair[::-1]))
            self.assertFalse(itemparallel._measurement_pair([dict(pair[0],tier='long'), pair[1]]))

    def test_full_integration_intermediary_timeout_and_death_remain_failures(self):
        with tempfile.TemporaryDirectory() as root:
            product = self.fixture(root, 'prototype-measure-full', ' def test_ok(self): pass\n')
            product.update(tier='full', identity_prefix='prototype-measure')
            for label, body, limit in (
                    ('wait', ' def test_wait(self): time.sleep(20)\n', .2),
                    ('death', ' def test_die(self): os._exit(7)\n', 10)):
                item = self.fixture(root, label, body, limit)
                item.update(id='prototype-measure-session', tier='full', identity_prefix='prototype-measure')
                rows = itemparallel.run_items([item, product], True, overlap=True)
                self.assertEqual(rows[0]['exit_code'], 124 if label=='wait' else 7)
                self.assertTrue(testcheck.item_problems(item, rows[0], set()))
                self.assertEqual(rows[1]['exit_code'], 0)

    def test_full_relay_profiles_stay_serial_with_four_cluster_test_threads(self):
        # META042 C5b: the -maint items (the maintenance-heavy conformance modules) follow the same budget, as do
        # the -capacity items split from them (GATE-COVERAGE r2 MAINT-SPLIT) and the -maint-recovery halves
        # (MAINT-MARGIN-2).
        items = [i for i in testcheck.testsrun.load_items() if i['id'] in
                 ('relay-default-full', 'relay-proto-full', 'relay-default-full-maint', 'relay-proto-full-maint',
                  'relay-default-full-maint-recovery', 'relay-proto-full-maint-recovery',
                  'relay-default-full-capacity', 'relay-proto-full-capacity')]
        self.assertEqual(len(items), 8)
        for item in items:
            self.assertEqual(item['test_threads'], 4)
            self.assertIn('--test-threads=4', testcheck.testsrun.command(item, True)[0])
        with mock.patch.object(itemparallel.testsrun, 'run_item', side_effect=lambda i,*a: i['id']), \
                mock.patch.object(itemparallel.command, 'spawn') as spawn:
            self.assertEqual(itemparallel.run_items(items, True, overlap=True), [i['id'] for i in items])
            spawn.assert_not_called()
