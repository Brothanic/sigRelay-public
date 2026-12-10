"""Review regressions: unknown admissions, honest counts and registry-sized bounds."""
import copy
import json
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from registry import load, scenario, schedule
from postgres_smoke import Host, observation_rows, summarize, drain_deadline
from sanitize import validate_counts
from receipts import validate_receipt, edge_exited
from paired_smoke import validate_pair


class ReviewFixTests(unittest.TestCase):
    def test_pending_retains_denominator_and_unmeasured_receive_fields(self):
        cell=scenario('ordinary-baseline')
        pending=dict(admitted=None,attempted=True,seq=0,submit_us=1)
        rows,_=observation_rows([(0,'ordinary',256,'A-B',1,pending,100)],{},cell,None)
        counts=summarize(rows,10000)
        self.assertEqual((counts['scheduled'],counts['attempted'],counts['admission_unknown'],counts['rejected']),(1,1,1,0))
        self.assertIsNone(counts['duplicates'])
        self.assertIsNone(counts['conflicts'])
        validate_counts(counts,unmeasured=True)
        counts['duplicates']=0
        with self.assertRaises(ValueError):
            validate_counts(counts,unmeasured=True)

    def test_all_registry_cells_fit_and_repeated_blocks_accumulate_capacity(self):
        host=Host(Path('unused'),Path('unused'))
        commands=[]
        host.command=lambda value: commands.append(value) or {'configured':True}
        total=0
        for cell in load()['scenarios']:
            n=len(schedule(cell))
            host.configure(cell,cell['duration_s'])
            total+=n
            self.assertEqual(commands[-1],'limits %d'%total)
            # Worst case: 12 receiver slots, each event <= two u64/u128 decimal
            # values and framing (64 bytes). Three full stream receivers fit.
            self.assertGreaterEqual(host.reply_limit,12*total*64)
            self.assertEqual(drain_deadline(cell,100)-100,cell['deadline_s'])
        self.assertEqual(len(schedule(scenario('stream-normal'))),3780)
        self.assertGreater(total,4096)

    def test_delayed_background_delivery_is_late_not_missing(self):
        cell=scenario('background-900')
        admitted=dict(admitted=True,attempted=True,seq=1,submit_us=1)
        calibration=SimpleNamespace(latency=lambda sent,received:received-sent)
        rows,_=observation_rows([(0,'ordinary',256,'X-P',4,admitted,0)],
            {9:[[1,911000000]],10:[[1,20000000]]},cell,calibration)
        counts=summarize(rows,cell['deadline_s']*1000)
        self.assertEqual((counts['late'],counts['on_time'],counts['missing']),(1,1,0))
        self.assertGreater(drain_deadline(cell,0),20)

    def test_receipts_reject_extra_fields_and_wrong_types(self):
        good={'folder':'/tmp/synthetic','socket':'/tmp/socket','port':1234,'role':'synthetic'}
        self.assertEqual(validate_receipt('owned-cluster.json',good),good)
        for delta in ({'extra':'forbidden'},{'port':False},{'socket':'relative'}):
            with self.assertRaises(ValueError):
                validate_receipt('owned-cluster.json',dict(good,**delta))
        with patch('receipts.subprocess.run',return_value=SimpleNamespace(returncode=1,stdout=b'')):
            self.assertTrue(edge_exited(123))
        with patch('receipts.subprocess.run',return_value=SimpleNamespace(returncode=0,stdout=b'S')):
            self.assertFalse(edge_exited(123,timeout=0))

    def test_pair_rejects_unvalidated_lifecycle(self):
        # Invalid nested records must fail before retaining paired.json.
        report=dict(schema=1,mode='smoke',registry_sha384=__import__('registry').digest(),
                    scenario='stop-restart',repeat=0,state='os-death',order='BA',qualification=False,
                    results=[dict(adapter=b,block={},lifecycle=[{'secret':'forbidden'}]*3,listener_closed=True)
                             for b in ('postgres','reference')])
        with patch('paired_smoke.validate_block'):
            with self.assertRaises(ValueError):
                validate_pair(report)
