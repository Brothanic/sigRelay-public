import copy
import json
import math
from pathlib import Path
import sys
import unittest
from unittest import mock
from dataclasses import replace
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from accounting import Observation, summarize, fanout, lifecycle_counts
from clock import Exchange, calibrate
import qualification
import registry
import sanitize


class RegistryTests(unittest.TestCase):
    def test_canonical_fast_full_preflight_equality(self):
        fast, full = qualification.plan('fast'), qualification.plan('full')
        self.assertEqual(fast, full)
        self.assertTrue(qualification.parity([p['id'] for p in fast],[p['id'] for p in full]))
        with self.assertRaises(ValueError):
            qualification.parity([p['id'] for p in fast[:-1]],[p['id'] for p in full])
        with self.assertRaises(ValueError):
            qualification.plan('fast',['made-up'])

    def test_ordinary_joint_balance_denominators_and_rate(self):
        for network in ('baseline','normal','poor'):
            cell = registry.scenario('ordinary-'+network)
            rows = registry.schedule(cell)
            self.assertEqual(len(rows),300)
            self.assertEqual(cell['warmup_s'],300)
            combos = {(b,d):0 for _,_,_,b,d in rows}
            for t,ordinal,kind,b,d in rows:
                combos[b,d] += 1
                self.assertEqual(t,ordinal*1000000000)
            self.assertEqual(len(combos),10)
            self.assertEqual(set(combos.values()),{30})

    def test_background_sparse_and_stream_interference(self):
        for seconds in (60,300,900):
            cell = registry.scenario('background-'+str(seconds))
            self.assertEqual(len(registry.schedule(cell)),10)
            self.assertEqual(cell['deadline_s'],seconds+10)
        for net in ('normal','poor'):
            cell = registry.scenario('stream-'+net)
            rows = registry.schedule(cell)
            self.assertEqual(sum(r[2]=='update' for r in rows),3600)
            self.assertEqual(sum(r[2]=='ordinary' for r in rows),180)
            self.assertEqual(cell['receivers'],['A','B','W'])
            updates=[r[0] for r in rows if r[2]=='update']
            self.assertTrue(all(b-a==50000000 for a,b in zip(updates,updates[1:])))

    def test_tier_omission_is_detected_and_order_is_frozen(self):
        data = registry.load()
        data['scenarios'][0]['tiers'] = ['full']
        with mock.patch.object(qualification, 'load', return_value=data):
            fast = qualification.plan('fast')
            full = qualification.plan('full')
            self.assertNotEqual(fast, full)
            with self.assertRaises(ValueError):
                qualification.parity([p['id'] for p in fast], [p['id'] for p in full])
        orders = [c['backend_order'] for c in registry.load()['scenarios']]
        self.assertEqual(orders[:3], [['AB','BA','AB'], ['BA','AB','BA'], ['AB','BA','AB']])

    def test_lifecycle_receivers_states_and_resume_counts(self):
        for seconds in (60,300,900):
            cell = registry.scenario('background-'+str(seconds))
            rows = []
            for _,i,k,b,d in registry.schedule(cell):
                self.assertEqual(registry.receivers(d,cell), ('A','B'))
                for r in registry.receivers(d,cell):
                    state = registry.load()['background_states'][r][0]
                    for phase in cell['phases']:
                        done = phase == 'post-resume'
                        rows.append(Observation(i,k,b,d,r,True,True,True,10 if done else None,
                                                processed=done,phase=phase,state=state))
            groups = lifecycle_counts(rows,cell,0)
            self.assertEqual([g['counts']['completed'] for g in groups], [0,0,10,10])
            self.assertEqual([g['state'] for g in groups], ['home','locked','home','locked'])
            with self.assertRaises(ValueError):
                lifecycle_counts(rows[:-1],cell,0)
        for name in ('reconnect','stop-restart'):
            cell = registry.scenario(name)
            self.assertEqual({r[4] for r in registry.schedule(cell)}, {'A-B','B-A'})
            for state in cell.get('states',['outage']):
                rows = [Observation(i,k,b,d,r,True,True,True,10,processed=True,
                                    phase='post-resume',state=state)
                        for _,i,k,b,d in registry.schedule(cell) for r in registry.receivers(d,cell)]
                counts = lifecycle_counts(rows,cell,0,state)
                self.assertEqual(sum(g['counts']['completed'] for g in counts),90)


class TimingTests(unittest.TestCase):
    @staticmethod
    def exchanges(offset=500, up=4, down=4, t=0):
        return [Exchange(t+i*20,t+i*20+up+offset,t+i*20+up+offset+1,
                         t+i*20+up+1+down) for i in range(8)]

    def test_known_skew_delay_and_asymmetric_error(self):
        for skew in (-1000,0,700):
            c = calibrate(self.exchanges(skew),self.exchanges(skew,t=1000),1000)
            self.assertTrue(c.valid)
            self.assertAlmostEqual(c.offset_ms,skew)
            self.assertEqual(c.latency(100,150+skew),50)
        c = calibrate(self.exchanges(500,2,10),self.exchanges(500,2,10,t=1000),1000)
        self.assertTrue(c.valid)
        self.assertLessEqual(abs(c.latency(100,650)-50),c.error_ms)

    def test_registry_length_interpolation_and_drift_bound(self):
        for duration in (300000,900000):
            for ppm in (0,40,-60):
                delta = duration * ppm / 1e6
                c = calibrate(self.exchanges(500),self.exchanges(500+delta,t=duration),duration)
                self.assertTrue(c.valid)
                for fraction in (.1,.5,.9):
                    sent = c.pre_ms + fraction*(c.post_ms-c.pre_ms)
                    received = sent + 500 + fraction*delta + 15
                    self.assertAlmostEqual(c.latency(sent,received),15)
                self.assertLessEqual(c.error_ms,5)
            self.assertFalse(calibrate(self.exchanges(),self.exchanges(500+duration*.0002,t=duration),duration).valid)
            self.assertIsNone(c.latency(c.post_ms+1,c.post_ms+2))

    def test_registry_clock_settings_and_management_path(self):
        cfg = dict(registry.load()['clock'],exchanges=9,max_error_ms=2)
        with mock.patch.object(registry,'load',return_value={'clock':cfg}):
            self.assertFalse(calibrate(self.exchanges(),self.exchanges(t=1000),1000).valid)
            samples = self.exchanges()+self.exchanges()[:1]
            self.assertFalse(calibrate(samples,[replace(e,t0=e.t0+1000,t1=e.t1+1000,t2=e.t2+1000,t3=e.t3+1000) for e in samples],1000).valid)
        with self.assertRaises(ValueError):
            calibrate([],[],1000,management_path='poor')

    def test_bad_exchange_loss_drift_and_reset_fail_closed(self):
        before = self.exchanges()
        after = self.exchanges(t=1000)
        self.assertFalse(calibrate(before[:7],after,1000).valid)
        self.assertFalse(calibrate(before,self.exchanges(800,t=1000),1000).valid)
        self.assertFalse(calibrate(before,[Exchange(5,6,3,2)]*8,1000).valid)
        self.assertFalse(calibrate(before,[Exchange(0,1,1,math.nan)]*8,1000).valid)
        self.assertFalse(calibrate(before,self.exchanges(500,40,40,t=1000),1000).valid)
        self.assertIsNone(calibrate([],[],1).latency(0,1))
        self.assertIsNone(calibrate(before,after,1000).latency(0,400))

    def test_known_loss_timeout_and_sparse_percentiles(self):
        rows=[Observation(i,'ordinary',256,'A-B','R',True,True,True,
                          20 if i<8 else 150 if i==8 else None,processed=i<9) for i in range(10)]
        r=summarize(rows,100)
        self.assertEqual([r[k] for k in ('scheduled','admitted','eligible','completed','timeout','late','missing')],
                         [10,10,10,9,2,1,1])
        self.assertEqual(r['completed_only']['n'],9)
        self.assertIsNone(r['completed_only']['p99_ms'])
        with self.assertRaises(ValueError):
            summarize(rows+rows,100)
        rows=[Observation(0,'ordinary',256,'A-B','R',True,True,True,processed=True)]
        r=summarize(rows,100)
        self.assertEqual(r['uncalibrated'],1)
        self.assertEqual(r['completed'],1)
        self.assertEqual(r['timeout'],1)  # no valid latency is never an on-time pass

    def test_all_three_fanout_preserves_missing_peer(self):
        rows=[Observation(i,'update',256,'M-Y',r,True,True,True,
                          10 if i==0 else None,processed=i==0) for i in range(2) for r in ('A','B','W')]
        result=fanout(rows,registry.receivers('M-Y'),100)
        self.assertEqual((result['admitted'],result['all_completed'],result['missing']), (2,1,1))
        self.assertEqual(result['timeout'],1)
        self.assertEqual(registry.receivers('A-B'),('B','W'))

    def test_rejection_and_three_receiver_denominators(self):
        rows=[Observation(i,'update',256,'M-Y',r,True,i!=2,True,
                          10 if i==0 else None,processed=i==0) for i in range(3) for r in ('A','B','W')]
        c=summarize(rows,100)
        self.assertEqual((c['scheduled'],c['admitted'],c['eligible'],c['completed'],c['timeout']), (3,2,6,3,3))


class SanitizerTests(unittest.TestCase):
    def report(self):
        return dict(schema=1,failure='none',mode='smoke',adapter='reference',scenario='ordinary-baseline',
                    registry_sha384=registry.digest(),duration_s=2,receiver_count=1,clock_valid=True,
                    clock_error_ms=1,counts=summarize([],100),groups=[],listener_closed=True,
                    metrics_unavailable=['tls-login','durability','render','resources','three-devices'])

    def test_allowlist_rejects_private_data_at_every_string_boundary(self):
        report=self.report()
        self.assertEqual(sanitize.sanitize(report),report)
        for key in ('mode','adapter','scenario','registry_sha384','metrics_unavailable','duration_s'):
            row=copy.deepcopy(report); row[key]='private@example.invalid 192.0.2.1 serial credential'
            with self.assertRaises(ValueError):
                sanitize.sanitize(row)
        row=copy.deepcopy(report);row['raw_state']='private'
        with self.assertRaises(ValueError):
            sanitize.sanitize(row)
        for bad in (math.nan, math.inf, -1, True):
            row=copy.deepcopy(report);row['clock_error_ms']=bad
            with self.assertRaises(ValueError):
                sanitize.sanitize(row)

    def test_nested_fields_and_denominators_are_checked(self):
        for key,value in [('account','private'),('completed',4),('completed_only',{'n':0,'raw':'private'})]:
            r=self.report();r['counts'][key]=value
            with self.assertRaises(ValueError):
                sanitize.sanitize(r)
