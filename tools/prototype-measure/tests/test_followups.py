"""Pre-device harness regressions; synthetic clocks and loopback-free pipes."""
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from accounting import Observation, summarize
from diagnostics import failure_summary
from postgres_smoke import Host, block
from sanitize import validate_counts
from registry import scenario


class FollowupTests(unittest.TestCase):
    def test_transient_answers_keep_separate_denominators(self):
        rows=[Observation(i,'ordinary',256,'A-B','B',True,False,True,answer=answer)
              for i,answer in enumerate(('try_later','stale_refresh','rejected'))]
        counts=summarize(rows,1000)
        self.assertEqual([counts[k] for k in ('scheduled','attempted','rejected','try_later','stale_refresh')],[3,3,1,1,1])
        validate_counts(counts)
        counts['try_later']=0
        with self.assertRaises(ValueError):
            validate_counts(counts)

    def test_extra_deliveries_do_not_end_drain_before_current_sequence(self):
        with tempfile.TemporaryDirectory() as folder:
            polls=[]
            counts=[]
            clock=[0.0]
            def command(value):
                if value.startswith('activate'):
                    return {}
                if value=='counts':
                    counts.append(1)
                    return {'committed':[0 if len(counts)==1 else 10]*12}
                if value=='events':
                    polls.append(1)
                    batch=[[98,1],[99,1]] if clock[0]<20 else [[7,20000000]]
                    return {'events':[[9,batch],[10,batch]]}
                raise AssertionError(value)
            host=SimpleNamespace(failed=False,block_index=0,output=Path(folder),canary=None,
                                 calibration=lambda:[],command=command,configure=lambda *args:None)
            result=dict(attempted=True,admitted=True,seq=7,submit_us=1)
            transient=[(0,'ordinary',256,'X-P',4,result,0)]
            calibration=SimpleNamespace(valid=True,error_ms=0,latency=lambda s,r:r-s)
            with patch('postgres_smoke.send_schedule',return_value=(transient,[0]*9+[1,1,0],1,1,[])), \
                 patch('postgres_smoke.schedule',return_value=[None]), \
                 patch('postgres_smoke.calibrate',return_value=calibration), \
                 patch('postgres_smoke.time.monotonic',side_effect=lambda:clock[0]), \
                 patch('postgres_smoke.time.sleep',side_effect=lambda _:clock.__setitem__(0,clock[0]+10)):
                report=block(host,'background-900')
            self.assertGreaterEqual(len(polls),2)
            self.assertTrue(report['delivery_complete'])
            self.assertEqual(report['counts']['missing'],0)

    def test_buffered_frames_are_checked_before_select_and_partial_reads_are_bounded(self):
        with tempfile.TemporaryDirectory() as folder:
            host=Host('unused',folder)
            read,write=os.pipe()
            host.proc=SimpleNamespace(stdout=os.fdopen(read,'rb',buffering=0))
            try:
                os.write(write,b'{"a":1}\n{"b":2}\n')
                self.assertEqual(host.reply(.1),{'a':1})
                with patch('postgres_smoke.selectors.DefaultSelector',side_effect=AssertionError):
                    self.assertEqual(host.reply(.1),{'b':2})
                os.write(write,b'{"partial":')
                with self.assertRaises(TimeoutError):
                    host.reply(.01)
                os.write(write,b'3}\n')
                self.assertEqual(host.reply(.1),{'partial':3})
                host.reply_limit=8
                os.write(write,b'12345678')
                with self.assertRaises(ValueError):
                    host.reply(.1)
            finally:
                host.proc.stdout.close()
                os.close(write)

    def test_startup_stall_is_sanitized_and_unknown_scenario_does_not_escape(self):
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            host=Host('unused',folder)
            host.reply=lambda timeout:(_ for _ in ()).throw(TimeoutError())
            with self.assertRaises(TimeoutError):
                host.startup()
            self.assertEqual(failure_summary(output)['startup_waiting_step'],1)
            (output/'block-001.json').write_text(json.dumps({'scenario':'unregistered'}))
            with patch('diagnostics.validate_block'):
                self.assertEqual(failure_summary(output)['blocks'],[{'error':'invalid-block-receipt'}])
            (output/'startup.json').write_text('{"waiting_step":"private"}')
            self.assertIsNone(failure_summary(output)['startup_waiting_step'])

    def test_every_startup_stall_has_a_fixed_step_name(self):
        from diagnostics import STARTUP_STEPS
        for stalled in range(1,16):
            with tempfile.TemporaryDirectory() as folder:
                host=Host('unused',folder)
                host.proc=SimpleNamespace(pid=123)
                host.identity="fixture"
                replies=[dict(startup_step=i,**({'edge_pid':456} if i==2 else {}))
                         for i in range(1,stalled)]
                def reply(timeout):
                    if replies:
                        return replies.pop(0)
                    raise TimeoutError()
                host.reply=reply
                with self.assertRaises(TimeoutError):
                    host.startup()
                summary=failure_summary(Path(folder))
                self.assertEqual(summary['startup_waiting_step'],stalled)
                self.assertEqual(summary['startup_waiting_name'],STARTUP_STEPS[stalled-1])

    def test_startup_error_retains_cleanup_error_class(self):
        with tempfile.TemporaryDirectory() as folder:
            host=Host('unused',folder,backend='reference')
            original=TimeoutError('original')
            with patch('postgres_smoke.subprocess.Popen',return_value=SimpleNamespace(pid=123)), \
                 patch('postgres_smoke.process_identity',return_value='fixture'), \
                 patch.object(Host,'startup',side_effect=original), \
                 patch.object(Host,'__exit__',side_effect=OSError('private')):
                try:
                    with host:
                        pass
                except TimeoutError as error:
                    self.assertIs(error,original)
                    self.assertEqual(error.cleanup_error_class,'os')
                    self.assertEqual(failure_summary(Path(folder))['startup_cleanup_error_class'],'os')
                else:
                    self.fail('original error lost')
            host.errors.close()

    def test_outer_timeout_requests_cleanup_before_summary(self):
        from test_postgres import run_smoke
        proc=SimpleNamespace(returncode=-2,communicate=unittest.mock.Mock(side_effect=[subprocess.TimeoutExpired('smoke',360),(b'',b'')]),
                             send_signal=unittest.mock.Mock())
        context=unittest.mock.MagicMock()
        context.__enter__.return_value=proc
        with patch('test_postgres.subprocess.Popen',return_value=context):
            with self.assertRaises(subprocess.TimeoutExpired):
                run_smoke(['unused'],Path('unused'))
        import signal
        proc.send_signal.assert_called_once_with(signal.SIGINT)
        self.assertEqual(proc.communicate.call_count,2)


class StartupSourceTests(unittest.TestCase):
    def test_names_follow_rust_startup_order(self):
        import re
        from diagnostics import STARTUP_STEPS
        source=(Path(__file__).resolve().parents[3]/'relay/measure/src/smoke.rs').read_text()
        run=source.split('pub fn run() -> Result<(), Error> {',1)[1].split('use std::io::Read;',1)[0]
        # Fail closed if the startup control flow changes; update this source
        # contract together with the diagnostic vocabulary in that case.
        pattern=(r'startup_step\(1\)\?;.*?let mut server = Server::start.*?startup_step\\?":2'
                 r'.*?let mut step = 2usize;.*?for route in 1\.\.=4u8 \{'
                 r'.*?senders.push\(\s*Factory::new.*?step = step.checked_add\(1\).ok_or\(Error::Rejected\)\?;\s*startup_step\(step\)\?;'
                 r'\s*for slot in 1\.\.=match route \{(.*?)\} \{'
                 r'.*?Receiver::start\(Factory::new.*?step = step.checked_add\(1\).ok_or\(Error::Rejected\)\?;\s*startup_step\(step\)\?;'
                 r'.*?ready\\?":true')
        match=re.search(pattern,run,re.S)
        self.assertIsNotNone(match,'Rust startup layout changed; reconcile diagnostic names')
        self.assertEqual(run.count('startup_step('),3)
        counts=[int(v) for v in re.findall(r'(?:\d+|_) => (\d+),',match[1])]
        self.assertEqual(len(counts),4)
        roles=(('B','W'),('A',),('A','B','W'),('A','B'))
        names=['fixture','edge']
        for route,(count,slots) in enumerate(zip(counts,roles),1):
            self.assertEqual(count,len(slots))
            names.append('sender-%d'%route)
            names.extend('receiver-%d-%s'%(route,role) for role in slots)
        self.assertEqual(tuple(names+['ready']),STARTUP_STEPS)


class TimeoutFallbackTests(unittest.TestCase):
    def test_stale_receipt_never_signals_live_unrelated_process(self):
        from receipts import process_identity, write_receipt
        from timeout_cleanup import cleanup_owned
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            with subprocess.Popen([sys.executable,'-c','import time; time.sleep(60)'],
                                  start_new_session=True) as unrelated:
                try:
                    identity=process_identity(unrelated.pid)
                    # Simulate a reused pid with the same command but another start time.
                    write_receipt(output/'owned-host.json',dict(client_pid=unrelated.pid,
                                  edge_pid=0,identity=identity+' stale-start'))
                    with patch('timeout_cleanup.os.killpg') as kill:
                        with self.assertRaisesRegex(ValueError,'host ownership mismatch'):
                            cleanup_owned(output)
                        kill.assert_not_called()
                    self.assertIsNone(unrelated.poll())
                finally:
                    unrelated.kill()
                    unrelated.wait(timeout=5)

    def test_mismatched_cluster_receipt_does_not_stop_real_cluster(self):
        from receipts import write_receipt
        from timeout_cleanup import cleanup_owned
        sys.path.insert(0,str(Path(__file__).resolve().parents[3]/'relay/postgres'))
        import cluster
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            data=output/'cluster'
            pidfile=data/'data/postmaster.pid'
            pidfile.parent.mkdir(parents=True)
            pidfile.write_text('12345\n')
            info=dict(folder=str(data),socket=str(output/'socket'),port=12345,role='fixture')
            (data/'cluster.json').write_text(json.dumps(info))
            write_receipt(output/'owned-cluster.json',dict(info,role='unrelated'))
            with patch.object(cluster,'stop') as stop:
                with self.assertRaisesRegex(ValueError,'cluster ownership mismatch'):
                    cleanup_owned(output)
                stop.assert_not_called()
            self.assertTrue(pidfile.exists())

    def test_host_error_preserved_and_cluster_removed_with_missing_socket(self):
        from receipts import write_receipt
        from timeout_cleanup import cleanup_owned
        sys.path.insert(0,str(Path(__file__).resolve().parents[3]/'relay/postgres'))
        import cluster
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            data=output/'cluster'
            data.mkdir()
            sock=output/'already-removed-socket'
            info=dict(folder=str(data),socket=str(sock),port=12345,role='fixture')
            (data/'cluster.json').write_text(json.dumps(info))
            write_receipt(output/'owned-cluster.json',info)
            # Validation fails before host-cleanup can be written. Exercise both
            # absent and stale cleanup outputs; neither may mask the original.
            for stale in (False,True):
                if stale:
                    data.mkdir()
                    (data/'cluster.json').write_text(json.dumps(info))
                    write_receipt(output/'host-cleanup.json',dict(edge_exited=True))
                (output/'owned-host.json').write_text('{}')
                def stop(path, mode):
                    self.assertEqual((path,mode),(data,'immediate'))
                    (data/'refused.json').write_text(json.dumps(dict(port=12345,connect_errno=61,stopped=True)))
                with patch.object(cluster,'stop',side_effect=stop) as stopped:
                    with self.assertRaisesRegex(ValueError,'invalid report schema') as caught:
                        cleanup_owned(output)
                    self.assertNotIsInstance(caught.exception,FileNotFoundError)
                    stopped.assert_called_once()
                self.assertFalse(data.exists())
                receipt=json.loads((output/'cluster-cleanup.json').read_text())
                self.assertTrue(receipt['stopped'] and receipt['folder_removed'] and receipt['socket_removed'])
                self.assertFalse(receipt['edge_exited'])

    def test_cluster_error_does_not_replace_host_error(self):
        from timeout_cleanup import cleanup_owned
        original=ValueError('original host error')
        with patch('timeout_cleanup.cleanup_host',side_effect=original), \
             patch('timeout_cleanup.cleanup_cluster',side_effect=OSError('cluster error')) as cleanup:
            with self.assertRaisesRegex(ValueError,'original host error') as caught:
                cleanup_owned('unused')
            self.assertIs(caught.exception,original)
            cleanup.assert_called_once_with(Path('unused'),False)

    def test_short_outer_and_cleanup_timeouts_stop_host_and_real_cluster(self):
        import signal
        import os
        import time
        from receipts import write_receipt, edge_exited, process_identity
        from test_postgres import run_smoke
        sys.path.insert(0,str(Path(__file__).resolve().parents[3]/'relay/postgres'))
        import cluster
        info=cluster.start()
        child='import time; time.sleep(60)'
        code=('import subprocess,sys,time; p=subprocess.Popen([sys.executable,"-c",'+
              repr(child)+']); print(p.pid,flush=True); time.sleep(60)')
        host=subprocess.Popen([sys.executable,'-c',code],stdout=subprocess.PIPE,start_new_session=True)
        try:
            import selectors
            with selectors.DefaultSelector() as selector:
                selector.register(host.stdout,selectors.EVENT_READ)
                self.assertTrue(selector.select(10),'fixture host readiness')
            edge=int(host.stdout.readline())
            from contextlib import nullcontext
            root=Path(__file__).resolve().parents[3]/'target/gates'
            root.mkdir(parents=True,exist_ok=True)
            with nullcontext(tempfile.mkdtemp(prefix='timeout-fallback-',dir=root)) as folder:
                output=Path(folder)
                write_receipt(output/'owned-host.json',dict(client_pid=host.pid,edge_pid=edge,identity=process_identity(host.pid)))
                write_receipt(output/'owned-cluster.json',info)
                # Both deadlines expire: SIGINT deliberately cannot unwind cleanup.
                command=[sys.executable,'-c',
                         'import signal,time; signal.signal(signal.SIGINT,signal.SIG_IGN); print("ready",flush=True); time.sleep(60)']
                real_popen=subprocess.Popen
                def launch(*args,**kwargs):
                    proc=real_popen(*args,**kwargs)
                    if args[0] != command:
                        return proc
                    with selectors.DefaultSelector() as selector:
                        selector.register(proc.stdout,selectors.EVENT_READ)
                        self.assertTrue(selector.select(10),'fixture parent readiness')
                    proc.stdout.readline()
                    return proc
                with patch('test_postgres.subprocess.Popen',side_effect=launch):
                    with self.assertRaises(subprocess.TimeoutExpired):
                        run_smoke(command,output,timeout=.05,cleanup_timeout=.05)
                host.wait(timeout=5)
                self.assertTrue(edge_exited(edge))
                receipt=json.loads((output/'cluster-cleanup.json').read_text())
                self.assertTrue(all(receipt[k] for k in ('stopped','folder_removed','socket_removed','edge_exited')))
                self.assertNotEqual(receipt['connect_errno'],0)
                self.assertFalse(Path(info['folder']).exists())
                self.assertFalse(Path(info['socket']).exists())
        finally:
            try:
                os.killpg(host.pid,signal.SIGKILL)
            except ProcessLookupError:
                pass
            host.wait(timeout=5)
            host.stdout.close()
            if Path(info['folder']).exists():
                cluster.stop(info['folder'],'immediate')
                import shutil
                shutil.rmtree(info['folder'])
                Path(info['socket']).rmdir()
