"""Real TLS/PostgreSQL development integration, plus strict retention checks."""
import copy
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from postgres_schema import sanitize
from resources import cpu_seconds
from diagnostics import failure_summary
ROOT=Path(__file__).resolve().parents[3]


def run_smoke(command,output,timeout=360,cleanup_timeout=60):
    import signal
    with subprocess.Popen(command,cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.PIPE) as proc:
        try:
            stdout,stderr=proc.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            # Let the context manager clean up its owned host and cluster first.
            proc.send_signal(signal.SIGINT)
            try:
                proc.communicate(timeout=cleanup_timeout)
            except subprocess.TimeoutExpired:
                try:
                    proc.kill()
                    proc.communicate(timeout=5)
                finally:
                    from timeout_cleanup import cleanup_owned
                    cleanup_owned(output)
            raise
        return subprocess.CompletedProcess(command,proc.returncode,stdout,stderr)


class PostgresSmokeTests(unittest.TestCase):
    def test_real_tls_subscribe_fanout_reconnect_expiry_and_scan(self):
        (ROOT/'target/gates').mkdir(parents=True,exist_ok=True)
        output=Path(tempfile.mkdtemp(prefix='measure-smoke-',dir=ROOT/'target/gates'))
        command=[sys.executable,'tools/prototype-measure/postgres_smoke.py',
                 '--binary','relay/target/debug/sigrelay-measure-host','--output',str(output)]
        try:
            result=run_smoke(command,output)
        except subprocess.TimeoutExpired:
            self.fail('development smoke outer timeout; '+json.dumps(failure_summary(output),sort_keys=True))
        self.assertEqual(result.returncode,0,'development smoke failed; owned output retained; '+json.dumps(failure_summary(output),sort_keys=True))
        report=json.loads((output/'smoke.json').read_text())
        self.assertEqual(sanitize(report),report)
        cleanup=json.loads((output/'cluster-cleanup.json').read_text())
        self.assertTrue(cleanup['stopped'] and cleanup['folder_removed'] and cleanup['socket_removed'])
        self.assertTrue(cleanup['edge_exited'])
        self.assertFalse(Path(cleanup['folder']).exists())
        self.assertEqual(report['qualification'],'hardened-cabf6c7-development-smoke')
        self.assertEqual(report['stream']['counts']['completed'],126)
        self.assertEqual(report['stream']['counts']['scheduled'],42)
        self.assertTrue(report['injected_expiry_empty'])
        self.assertEqual(report['counters']['encrypt_n'],56)
        self.assertEqual(report['counters']['decrypt_n'],148)
        self.assertEqual(len(report['lifecycle']),16)
        self.assertGreater(report['resources_periodic']['samples'],1)
        self.assertEqual(report['admission_scan']['outcome'],'INCONCLUSIVE')
        self.assertTrue(report['admission_scan']['hits'])
        for mutation in ({'private':'forbidden'}, {'qualification':'qualified'}):
            changed=copy.deepcopy(report)
            changed.update(mutation)
            with self.assertRaises(ValueError):
                sanitize(changed)
        # Not even a nested raw identifier or free-form error may be retained.
        changed=copy.deepcopy(report)
        changed['ordinary']['identifier']='forbidden'
        with self.assertRaises(ValueError):
            sanitize(changed)

    def test_platform_cpu_units(self):
        self.assertAlmostEqual(cpu_seconds('01:02.50'),62.5)
        self.assertAlmostEqual(cpu_seconds('1:02:03'),3723)
        for value in ('invalid','-1:00'):
            with self.assertRaises(ValueError):
                cpu_seconds(value)


class FailureAccountingTests(unittest.TestCase):
    def test_failed_send_retains_unknown_and_unattempted_ordinals(self):
        from types import SimpleNamespace
        from unittest.mock import patch
        from postgres_smoke import block
        with tempfile.TemporaryDirectory() as folder:
            def command(value):
                if value.startswith('activate '):
                    return {'activated':True}
                if value=='counts':
                    return {'committed':[0]*12}
                raise OSError('synthetic transport failure')
            host=SimpleNamespace(failed=False,block_index=0,output=Path(folder),canary=None,
                                 calibration=lambda:[],command=command,configure=lambda *args:None)
            with patch('postgres_smoke.time.sleep'):
                result=block(host,'ordinary-baseline')
            counts=result['counts']
            self.assertEqual((counts['scheduled'],counts['attempted'],counts['admission_unknown'],
                              counts['unattempted']),(2,1,1,1))
            self.assertEqual(result['failure'],'transport')
            self.assertFalse(result['delivery_complete'])
            self.assertTrue((Path(folder)/'block-001.json').exists())


    def test_repeated_expiry_ack_does_not_move_the_deadline(self):
        import io
        from types import SimpleNamespace
        from unittest.mock import patch
        from postgres_smoke import Host
        with tempfile.TemporaryDirectory() as folder:
            host=Host(Path('unused'),Path(folder))
            host.proc=SimpleNamespace(stdin=io.BytesIO())
            host.reply=lambda timeout:{'injected_expiry_empty':True}
            with patch('postgres_smoke.time.monotonic',side_effect=[100,200]) as clock:
                host.command('expire')
                host.command('expire')
            self.assertEqual(host.expiry_end,100)
            self.assertEqual(clock.call_count,1)


class DiagnosticsTests(unittest.TestCase):
    def test_failure_summary_never_copies_raw_diagnostics(self):
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            (output/'host.console').write_text('forbidden-private-data')
            (output/'commands.jsonl').write_text(json.dumps({'operation':'send','ok':False})+'\n')
            (output/'failure.json').write_text(json.dumps({'error_class':'timeout'}))
            summary=failure_summary(output)
            self.assertEqual(summary,{'blocks':[],'first_failed_command':{'operation':'send','ok':False},'last_command':{'operation':'send','ok':False},'error_class':'timeout','startup_waiting_step':None,'startup_cleanup_error_class':None,'startup_waiting_name':None})
            (output/'failure.json').write_text(json.dumps({'error_class':'forbidden-private-data'}))
            (output/'commands.jsonl').write_text(json.dumps({'operation':'forbidden-private-data','ok':False}))
            (output/'block-001.json').write_text(json.dumps({'scenario':'forbidden-private-data'}))
            summary=failure_summary(output)
            self.assertNotIn('forbidden-private-data',json.dumps(summary))
            self.assertEqual(summary['blocks'],[{'error':'invalid-block-receipt'}])


class StartupTests(unittest.TestCase):
    def test_each_initialization_has_its_own_bounded_response(self):
        from postgres_smoke import Host
        from types import SimpleNamespace
        with tempfile.TemporaryDirectory() as folder:
            host=Host(Path('unused'),Path(folder))
            host.proc=SimpleNamespace(pid=123)
            host.identity="fixture"
            replies=[dict(startup_step=i,**({'edge_pid':456} if i==2 else {})) for i in range(1,15)]
            replies.append({'ready':True,'edge_pid':456})
            limits=[]
            def reply(timeout):
                limits.append(timeout)
                return replies.pop(0)
            host.reply=reply
            self.assertEqual(host.startup(),{'ready':True,'edge_pid':456})
            self.assertEqual(limits,[45]*15)
            self.assertEqual(host.edge_pid,456)
            self.assertEqual(json.loads((Path(folder)/'owned-host.json').read_text()),{'client_pid':123,'edge_pid':456,'identity':'fixture'})
            host.reply=lambda timeout:{'startup_step':2,'edge_pid':456}
            with self.assertRaises(ValueError):
                host.startup()
            host.reply=lambda timeout:(_ for _ in ()).throw(TimeoutError())
            with self.assertRaises(TimeoutError):
                host.startup()

    def test_receipt_retired_before_edge_cleanup_and_reaped_host_not_signaled(self):
        from postgres_smoke import Host
        from unittest.mock import Mock, patch
        from receipts import write_receipt
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            host=Host(Path('unused'),output)
            host.proc=Mock(returncode=1)
            host.proc.poll.return_value=1
            write_receipt(output/'owned-host.json',dict(client_pid=123,edge_pid=0,identity='fixture'))
            def edge_check(pid):
                self.assertFalse((output/'owned-host.json').exists())
                return True
            with patch('postgres_smoke.edge_exited',side_effect=edge_check), \
                 patch('postgres_smoke.os.killpg') as kill:
                with self.assertRaisesRegex(ValueError,'host-exit'):
                    host.__exit__(None,None,None)
                kill.assert_not_called()
            host.proc.wait.assert_not_called()

    def test_crashed_host_group_is_swept_before_leader_reap(self):
        from postgres_smoke import Host
        from receipts import edge_exited
        from unittest.mock import patch
        import signal
        # The edge deliberately ignores EOF and outlives the crashed host.
        parent_code = ('import subprocess,sys; p=subprocess.Popen([sys.executable,"-c",'
                       '"import time; time.sleep(60)"]); print(p.pid,flush=True); sys.exit(1)')
        with tempfile.TemporaryDirectory() as folder:
            host=Host(Path('unused'),Path(folder))
            host.proc=subprocess.Popen([sys.executable,'-c',parent_code],stdin=subprocess.PIPE,
                                       stdout=subprocess.PIPE,start_new_session=True)
            try:
                host.edge_pid=int(host.proc.stdout.readline())
                from return_visit import ReturnVisit
                host.backend='postgres'
                host.info={'folder':folder}
                host.canary=bytes(range(32))
                host.expiry_end=100
                self.assertTrue(edge_exited(host.proc.pid, timeout=5))
                with patch('return_visit.time.monotonic',return_value=4000):
                    ticket=ReturnVisit(host)
                    with self.assertRaisesRegex(ValueError,'return-visit binding lost'):
                        ticket.visit()
                self.assertIsNone(host.proc.returncode)  # visit must not reap before the sweep
                host.info=None  # this synthetic process owns no PostgreSQL cluster
                kill=os.killpg
                def sweep(pid, sig):
                    self.assertIsNone(host.proc.returncode)
                    kill(pid, sig)
                with patch('postgres_smoke.os.killpg',side_effect=sweep) as swept:
                    with self.assertRaisesRegex(ValueError,'host-exit'):
                        host.__exit__(None,None,None)
                    swept.assert_called_once_with(host.proc.pid,signal.SIGKILL)
                self.assertEqual(host.proc.returncode,1)
                self.assertTrue(edge_exited(host.edge_pid))
                self.assertFalse((Path(folder)/'owned-host.json').exists())
            finally:
                if not edge_exited(host.edge_pid, timeout=0):
                    os.killpg(host.proc.pid,signal.SIGKILL)
                if host.proc.returncode is None:
                    host.proc.kill()
                    host.proc.wait(timeout=5)
                host.proc.stdin.close()
                host.proc.stdout.close()

    def test_abnormal_stop_reaps_the_owned_process_group(self):
        from postgres_smoke import Host
        from receipts import edge_exited
        import signal
        child_code='import time; time.sleep(60)'
        parent_code=('import subprocess,sys,time; p=subprocess.Popen([sys.executable,"-c",'+
                     repr(child_code)+']); print(p.pid,flush=True); time.sleep(60)')
        with tempfile.TemporaryDirectory() as folder:
            host=Host(Path('unused'),Path(folder))
            host.proc=subprocess.Popen([sys.executable,'-c',parent_code],stdin=subprocess.PIPE,
                                       stdout=subprocess.PIPE,start_new_session=True)
            try:
                host.edge_pid=int(host.proc.stdout.readline())
                host.reply=lambda timeout:(_ for _ in ()).throw(TimeoutError())
                with self.assertRaises(TimeoutError):
                    host.__exit__(None,None,None)
                self.assertIsNotNone(host.proc.poll())
                self.assertTrue(edge_exited(host.edge_pid))
                self.assertEqual(json.loads((Path(folder)/'host-cleanup.json').read_text()),{'edge_exited':True})
            finally:
                try:
                    os.killpg(host.proc.pid,signal.SIGKILL)
                except ProcessLookupError:
                    pass
                host.proc.wait(timeout=5)


class HostFailureTests(unittest.TestCase):
    def test_eof_and_frame_bounds_are_distinct_fixed_categories(self):
        from postgres_smoke import Host
        from diagnostics import HostError, error_category
        from types import SimpleNamespace
        import io
        with tempfile.TemporaryDirectory() as folder:
            host=Host(Path('unused'),Path(folder))
            host.reply_buffer=bytearray(b'x'*host.reply_limit)
            with self.assertRaises(HostError) as caught:
                host.reply()
            self.assertEqual(error_category(caught.exception),'host-frame-bound')
            host.reply_buffer=bytearray(b'{invalid}\n')
            with self.assertRaises(HostError) as caught:
                host.reply()
            self.assertEqual(error_category(caught.exception),'host-json')
            read,write=os.pipe()
            os.close(write)
            with os.fdopen(read,'rb') as stream:
                host.proc=SimpleNamespace(stdout=stream,stdin=io.BytesIO())
                with self.assertRaises(HostError) as caught:
                    host.command('stop')
            self.assertEqual(error_category(caught.exception),'host-eof')
            summary=failure_summary(Path(folder))
            self.assertEqual(summary['last_command'],dict(operation='stop',ok=False,error_class='host-eof'))

    def test_cleanup_cannot_mask_the_first_command_failure(self):
        with tempfile.TemporaryDirectory() as folder:
            output=Path(folder)
            first=dict(operation='activate',ok=False,error_class='host-eof')
            last=dict(operation='stop',ok=False,error_class='host-exit')
            (output/'commands.jsonl').write_text('\n'.join(map(json.dumps,[first,last]))+'\n')
            result=failure_summary(output)
            self.assertEqual(result['first_failed_command'],first)
            self.assertEqual(result['last_command'],last)
            (output/'commands.jsonl').write_text(json.dumps(dict(operation='stop',ok=False,error_class='private-data')))
            self.assertNotIn('private-data',json.dumps(failure_summary(output)))

    def test_broken_stop_pipe_is_recorded_with_a_fixed_category(self):
        from postgres_smoke import Host
        from types import SimpleNamespace
        class ClosedPipe:
            def write(self, _):
                raise BrokenPipeError('private subprocess diagnostic')
        with tempfile.TemporaryDirectory() as folder:
            host=Host(Path('unused'),Path(folder))
            host.proc=SimpleNamespace(stdin=ClosedPipe())
            with self.assertRaises(BrokenPipeError):
                host.command('stop')
            result=failure_summary(Path(folder))
            self.assertEqual(result['last_command'],dict(operation='stop',ok=False,error_class='host-pipe'))
            self.assertNotIn('private subprocess diagnostic',json.dumps(result))
