"""Both gate tiers exercise only shortened loopback reference observations."""
import os
from pathlib import Path
import subprocess
import sys
import unittest
from unittest import mock
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from driver import smoke, ReferenceDriver

ROOT=Path(__file__).resolve().parents[3]


class NativeSmokeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # Built by the preceding measurement-builds Full item.
        cls.binary=ROOT/'client/native/target/debug/proto-sender'

    def test_ordinary_loopback_smoke_denominators_and_closure(self):
        r=smoke(self.binary,'ordinary-baseline',2)
        self.assertEqual((r['counts']['scheduled'],r['counts']['completed']), (2,2))
        self.assertEqual(r['counts']['timeout'],0)
        self.assertTrue(r['listener_closed'])
        self.assertTrue(r['clock_valid'])
        self.assertEqual(r['mode'],'smoke')

    def test_stream_20hz_with_ordinary_interference_and_closure(self):
        r=smoke(self.binary,'stream-normal',1)
        self.assertEqual((r['counts']['scheduled'],r['counts']['completed']), (21,21))
        self.assertEqual(r['counts']['timeout'],0)
        self.assertTrue(r['listener_closed'])
        self.assertEqual(r['receiver_count'],1)
        self.assertTrue(r['clock_valid'])

    def test_transport_failure_keeps_all_scheduled_rows(self):
        with mock.patch.object(ReferenceDriver,'sample',side_effect=OSError):
            r=smoke(self.binary,'ordinary-baseline',2)
        self.assertEqual(r['failure'],'transport')
        self.assertEqual((r['counts']['scheduled'],r['counts']['attempted'],
                          r['counts']['admission_unknown'],r['counts']['unattempted']), (2,1,1,1))
        self.assertTrue(r['listener_closed'])

    def test_failed_child_closes_listener(self):
        d=ReferenceDriver('/usr/bin/false')
        with self.assertRaises((OSError,ValueError)):
            with d:
                pass
        self.assertTrue(d.closed)
