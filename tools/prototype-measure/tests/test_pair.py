import tempfile
from pathlib import Path
import sys
import unittest
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from paired_smoke import paired_smoke
from registry import scenario


class PairOrderTests(unittest.TestCase):
    def test_registered_ba_closes_first_backend_before_second_enters(self):
        cell=scenario('ordinary-baseline')
        repeat=next(i for i,o in enumerate(cell['backend_order']) if o=='BA')
        trace=[]
        class Target:
            def __init__(self,binary,folder,backend):
                self.backend=backend
                self.closed=False
            def __enter__(self):
                trace.append(('enter',self.backend))
                return self
            def __exit__(self,*_):
                self.closed=True
                trace.append(('exit',self.backend))
        with tempfile.TemporaryDirectory() as folder:
            with patch('paired_smoke.Host',Target),patch('paired_smoke.validate_block'),patch('paired_smoke.validate_pair'),patch(
                    'paired_smoke.block',return_value={'delivery_complete':True,'clock_valid':True,'admitted':2,'scheduled':2}):
                report=paired_smoke(Path('unused'),Path(folder),'ordinary-baseline',repeat)
        self.assertEqual(trace,[('enter','postgres'),('exit','postgres'),
                                ('enter','reference'),('exit','reference')])
        self.assertEqual(report['order'],'BA')

    def test_restart_state_is_required_before_starting_any_host(self):
        with patch('paired_smoke.Host') as host:
            with self.assertRaises(ValueError):
                paired_smoke(Path('unused'),Path('unused'),'stop-restart')
            host.assert_not_called()


    def test_matched_lifecycle_keeps_phase_records(self):
        records=[{'phase':'post-resume','state':'os-death','receiver':'A'}]
        class Target:
            closed=False
            def __init__(self,*_):
                pass
            def __enter__(self):
                return self
            def __exit__(self,*_):
                self.closed=True
        with tempfile.TemporaryDirectory() as folder:
            with patch('paired_smoke.Host',Target),patch('paired_smoke.validate_block'),patch('paired_smoke.validate_pair'),patch(
                    'paired_smoke.lifecycle_smoke',return_value=(
                        {'delivery_complete':True,'clock_valid':True,'admitted':2,'scheduled':2},records)):
                result=paired_smoke(Path('unused'),Path(folder),'stop-restart',0,'os-death')
        self.assertTrue(all(r['lifecycle']==records for r in result['results']))
