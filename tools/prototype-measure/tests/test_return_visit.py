import unittest
from pathlib import Path
import sys
from types import SimpleNamespace
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from return_visit import ReturnVisit


class ReturnVisitTests(unittest.TestCase):
    def test_real_window_is_not_shortened_and_binding_survives(self):
        now=[100.0]
        host=SimpleNamespace(backend='postgres',info={'folder':'owned'},canary=bytes(range(32)),expiry_end=100,
                             proc=SimpleNamespace(returncode=None,pid=123),
                             canary_scan=lambda phase:{'phase':phase,'outcome':'INCONCLUSIVE'})
        with patch('return_visit.time.monotonic',side_effect=lambda:now[0]), \
             patch('return_visit.edge_exited',return_value=False):
            ticket=ReturnVisit(host)
            now[0]=3699.99
            self.assertEqual(ticket.visit()['state'],'not-due')
            now[0]=3700
            self.assertEqual(ticket.visit()['state'],'visited')
            host.canary=bytes(range(1,33))
            with self.assertRaises(ValueError):
                ticket.visit()

    def test_reopened_or_terminated_host_is_not_same_binding(self):
        host=SimpleNamespace(backend='postgres',info={'folder':'owned'},canary=bytes(range(32)),expiry_end=100,
                             proc=SimpleNamespace(returncode=1,pid=123))
        with patch('return_visit.time.monotonic',return_value=3700):
            ticket=ReturnVisit(host)
            with self.assertRaises(ValueError):
                ticket.visit()
        host.expiry_end=None
        with self.assertRaises(ValueError):
            ReturnVisit(host)
        with self.assertRaises(TypeError):
            ReturnVisit(host,clock=lambda:3700)
