"""Remote allowance changes item watchdogs and evidence, never merge authority."""
import importlib.machinery
import importlib.util
import json
import os
import sys
import unittest
from unittest import mock

import helpers
from lib import capacity, common, itemparallel, longev, mergeflow, testsrun


def entry(name):
    loader = importlib.machinery.SourceFileLoader("capacity_" + name, os.path.join(helpers.SCRIPTS, name))
    spec = importlib.util.spec_from_loader(loader.name, loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


class CapacityTests(unittest.TestCase):
    def test_full_overlap_policy_and_cpu_thread_caps(self):
        for cpus, scale, allowed in [(2, '1', False), (10, '2.5', False), (8, '1', True)]:
            with mock.patch.object(capacity, 'cpus', return_value=cpus), mock.patch.dict(os.environ, {capacity.ENV: scale, 'RUST_TEST_THREADS': str(cpus)}):
                self.assertEqual(capacity.full_overlap(), allowed)
                self.assertEqual(capacity.test_threads(4), min(4, cpus))
                item = dict(id='relay', kind='cargo', workspace='relay', test_threads=4)
                self.assertIn('--test-threads=%d' % min(4, cpus), testsrun.command(item, True)[0])
        with mock.patch.object(capacity, 'cpus', return_value=2), mock.patch.dict(os.environ, {'RUST_TEST_THREADS':'1'}):
            self.assertEqual(capacity.test_threads(4), 1)

    def test_remote_command_is_validated_against_producer_cpu_budget(self):
        item = dict(id='relay', kind='cargo', workspace='relay', test_threads=4)
        producer = dict(cpu_count=2, available_cpus=2, RUST_TEST_THREADS=None)
        with mock.patch.object(capacity, 'cpus', return_value=10):
            argv, cwd = testsrun.command(item, True, concurrency=producer)
            self.assertIn('--test-threads=2', argv)
            self.assertEqual(longev.command_problems(item, dict(command=argv,cwd=cwd), True, producer), [])
            bad = [v.replace('--test-threads=2','--test-threads=4') for v in argv]
            self.assertTrue(longev.command_problems(item, dict(command=bad,cwd=cwd), True, producer))
        self.assertEqual(capacity.test_threads(4, dict(cpu_count=2, RUST_TEST_THREADS=None)), 2)

    def test_session_outer_window_preserves_inner_timeout_and_cleanup(self):
        item = next(i for i in testsrun.load_items() if i['id']=='prototype-measure-session')
        self.assertEqual(item['timeout'], 600)
        self.assertEqual(item['cleanup_grace'], 60)
        with mock.patch.dict(os.environ, {capacity.ENV:'2.5'}), mock.patch.object(common, 'run', return_value=(1,b'',b'',350)) as run:
            testsrun.run_item(item, True)
        self.assertEqual(run.call_args.kwargs['timeout'], 1500)
        self.assertEqual(run.call_args.kwargs['cleanup_grace'], 60)
        self.assertEqual(testsrun.item_config(item)['cleanup_grace'], 60)

    def test_default_and_valid_plain_decimals(self):
        with mock.patch.dict(os.environ, {}, clear=True):
            self.assertEqual(capacity.scale(), 1)
        for value in ("1", "1.0", "1.25", "2", "2.5", "3", "3.000"):
            with self.subTest(value=value), mock.patch.dict(os.environ, {capacity.ENV: value}):
                self.assertEqual(float(capacity.scale()), float(value))

    def test_invalid_values_fail_closed(self):
        for value in ("", "0", ".5", "0.99", "3.01", "4", "-1", "+2", " 2", "2 ",
                      "2e0", "NaN", "Infinity", "1_0", "2.", "01", "２", "3.0000000000000001"):
            with self.subTest(value=value), mock.patch.dict(os.environ, {capacity.ENV: value}):
                with self.assertRaises(ValueError):
                    capacity.scale()

    def test_item_watchdogs_scaled_in_all_tiers_without_config_changes(self):
        for tier in ("fast", "full", "long"):
            item = dict(id="fixture", kind="python-unittest", start="fixtures", tier=tier, timeout=420)
            with self.subTest(tier=tier), mock.patch.dict(os.environ, {capacity.ENV: "2.5"}), \
                    mock.patch.object(common, "run", return_value=(124, b"", b"", 1050)) as run:
                result = testsrun.run_item(item, True)
            self.assertEqual(run.call_args.kwargs["timeout"], 1050)
            self.assertEqual(run.call_args.kwargs["env"][capacity.ENV], "1")
            self.assertEqual(result["timeout_seconds"], 1050)
            self.assertEqual(result["config"]["timeout"], 420)
            self.assertTrue(result["timed_out"])
            self.assertEqual(item["timeout"], 420)

    def test_gate_records_scale_for_every_mode(self):
        check = entry("check")
        root = helpers.tmpdir(self)
        policy = check.gatepolicy.read(check.sources.Source("tree"))
        for flag in ("--fast", "--full", "--long", "--staged", "--outgoing"):
            log = os.path.join(root, flag[2:] + ".json")
            argv = [flag] + (["HEAD..HEAD"] if flag == "--outgoing" else []) + ["--log", log]
            steps = [(step, lambda ctx, name=name: common.Result(name, "pass", "stubbed scope"))
                     for step, name in policy.steps.get(flag[2:], [])]
            with self.subTest(flag=flag), mock.patch.dict(os.environ, {capacity.ENV: "2.5"}), \
                    mock.patch.object(check.checkrun, "source_state", return_value={"head": "fixture"}), \
                    mock.patch.object(check.checkrun, "config_digests", return_value={}), \
                    mock.patch.object(check.checkrun, "environment", return_value={"tools": {}}), \
                    mock.patch.object(check.pathtriggers, "resolve_base", return_value="b" * 40), \
                    mock.patch.object(check.checkrun, "plan", return_value=steps):
                self.assertEqual(check.main(argv), 0)
            record = json.loads(helpers.read(log))
            self.assertEqual(record["capacity_scale"], 2.5)
            if flag[2:] in policy.steps:
                self.assertEqual(record["check_base"], "b" * 40)

    def test_invalid_gate_scale_refuses_before_any_checks(self):
        check = entry("check")
        with mock.patch.dict(os.environ, {capacity.ENV: "bad"}), \
                mock.patch.object(check.checkrun, "source_state") as source:
            self.assertEqual(check.main(["--fast"]), 2)
            source.assert_not_called()

    def test_merge_refuses_before_preparation_or_evidence_store(self):
        merge = entry("merge")
        for value in ("2.5", "3", "bad", "1.000000000000000000001"):
            with self.subTest(value=value), mock.patch.dict(os.environ, {capacity.ENV: value}), \
                    mock.patch.object(mergeflow, "evidence_store") as store, \
                    mock.patch.object(mergeflow, "prepare") as prepare:
                self.assertEqual(merge.main(["unused"]), 2)
                store.assert_not_called()
                prepare.assert_not_called()
        with mock.patch.dict(os.environ, {capacity.ENV: "1.00"}):
            capacity.require_unscaled()

    def test_scaled_full_and_supplied_long_evidence_cannot_satisfy_merge(self):
        record = {"capacity_scale": 2.5}
        with self.assertRaisesRegex(mergeflow.Refused, "capacity_scale=1"):
            mergeflow._check_record(record, {}, "full", 0)
        bundle = mock.Mock(record=record)
        with mock.patch.object(mergeflow, "load_bundle", return_value=bundle), \
                self.assertRaisesRegex(mergeflow.Refused, "capacity_scale=1"):
            mergeflow._long({}, "unused", [], {}, "supplied.json", [])


    def test_exact_decimal_evidence_does_not_round_down_to_unscaled(self):
        self.assertFalse(capacity.unscaled_record({
            "capacity_scale": 1.0, "capacity_scale_decimal": "1.000000000000000000001"}))
        self.assertTrue(capacity.unscaled_record({
            "capacity_scale": 1.0, "capacity_scale_decimal": "1.00000"}))


    def test_parallel_intermediary_uses_scaled_item_deadline(self):
        item = dict(id="machinery", kind="python-unittest", timeout=10)
        product = dict(id="product", kind="cargo", timeout=10)
        process = mock.Mock(returncode=0)
        with mock.patch.dict(os.environ, {capacity.ENV: "2.5"}), \
                mock.patch.object(itemparallel.command, "spawn", return_value=process), \
                mock.patch.object(itemparallel.command, "release"), \
                mock.patch.object(itemparallel.common, "kill_group"), \
                mock.patch.object(itemparallel.testsrun, "run_item", return_value={"id": "product"}), \
                mock.patch.object(itemparallel.time, "monotonic", side_effect=[100, 108]), \
                mock.patch.object(itemparallel.json, "loads", return_value={"id": "machinery"}):
            self.assertEqual(itemparallel.run_items([item, product], True, overlap=True),
                             [{"id": "machinery"}, {"id": "product"}])
        process.wait.assert_called_once_with(timeout=37)
