"""Fake adb/edge/peer failure boundaries; never invokes the actual SDK."""
import hashlib
import importlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
from types import SimpleNamespace
from u10_fake import PROGRAM
from inprocess_adb import InProcessAdb

TOOLS = Path(__file__).resolve().parents[2]/'u10-session'
sys.path.insert(0, str(TOOLS))
device = importlib.import_module('device')
network = importlib.import_module('network')
evidence = importlib.import_module('evidence')
control = importlib.import_module('control')
from u10_install_fixture import ReadyInstallChild


class NetworkTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.bin = self.root/'bin'
        self.bin.mkdir()
        for name in ('adb','apkanalyzer','git','cargo','heavy-slot','build-flutter','session-edge','proto-peer'):
            p=self.bin/name;p.write_text(PROGRAM);p.chmod(0o700)
        for part, name in [('relay-target','session-edge'),('native-target','proto-peer')]:
            target=self.root/part/'debug';target.mkdir(parents=True)
            (target/name).symlink_to(self.bin/name)
        (self.root/'scripts').mkdir()
        (self.root/'scripts/build-flutter').symlink_to(self.bin/'build-flutter')
        pg=self.root/'relay/postgres';pg.mkdir(parents=True)
        (pg/'cluster.py').write_text("import json,sys\nfrom pathlib import Path\np=Path(__file__).parents[2]\nif sys.argv[1]=='start':\n f=p/'cluster';f.mkdir();s=p/'socket';s.mkdir();print(json.dumps(dict(folder=str(f),socket=str(s),port=123,role='fixture')))\n")
        (self.root/'adb-state').write_text(json.dumps({'calls':[]}))
        self.output=self.root/'out';self.output.mkdir()
        self.runtime=self.output/'runtime';self.runtime.mkdir()
        self.receipt=evidence.new()
        self.cancel=control.Cancellation()
        self.fake_command = InProcessAdb(self.bin/'adb', control.command)
        patch = mock.patch.object(device, 'command', side_effect=self.fake_command)
        patch.start(); self.addCleanup(patch.stop)
        delay = mock.patch.object(device, 'CLEANUP_RETRY_DELAY', 0)
        delay.start(); self.addCleanup(delay.stop)
        self.args=SimpleNamespace(legacy_tcp_reverse=True,adb=str(self.bin/'adb'),serial='fixture',transport='usb',heavy_slot=str(self.bin/'heavy-slot'),apkanalyzer=str(self.bin/'apkanalyzer'))

    def exercise(self, fault='', override=False, real_adb=False, abstract=False):
        def issue(path):
            path.mkdir(mode=0o700)
            for name in ('ca.der','leaf.der','leaf-key.der','openssl-version.txt'):
                p=path/name;p.write_bytes(b'synthetic');p.chmod(0o600)
        self.args.legacy_tcp_reverse=not abstract
        self.args.accept_network_exposure=override
        self.args.accept_unknown_network_state=override
        env=dict(U10_FAKE_ROOT=str(self.root),U10_FAKE_PARENT_PID=str(os.getpid()),U10_FAULT=fault,PATH=str(self.bin)+os.pathsep+os.environ['PATH'])
        with mock.patch.object(self.fake_command, 'real', real_adb), \
                mock.patch.dict(os.environ,env), mock.patch.object(network,'ROOT',self.root), \
                mock.patch.object(network.trust,'issue_tls',side_effect=issue):
            runner=network.Network(self.args,self.cancel,self.receipt,self.runtime)
            # Edge/peer pipe frames remain real; real_adb retains the device
            # subprocess boundary where tested. Operator acceptance is replaced;
            # this fixture never establishes device performance.
            runner.checkpoint=lambda name,*_,**__:self.receipt['steps'].append(name)
            try:
                runner.prepare();runner.workload()
            except control.Failure as error:
                self.receipt['outcome']=error.outcome
            finally:
                self.cancel.tearing_down=True
                runner.cleanup()
                evidence.write(self.output/'receipt.json',self.receipt)
        row=json.loads((self.output/'receipt.json').read_text())
        state=json.loads((self.root/'adb-state').read_text())
        self.assertNotIn('fixture',json.dumps(row))
        self.assertNotIn('tcp:',json.dumps(row))
        return row,state

    def test_complete_uses_same_reserved_port_owned_export_and_cleanup(self):
        row,state=self.exercise(real_adb=True)
        self.assertEqual(row['outcome'],'complete')
        self.assertEqual(row['schema'],3)
        self.assertEqual(row['reverse_endpoint_kind'],'tcp')
        self.assertEqual(row['reverse_endpoint_check'],'not_checked')
        self.assertEqual(row['reverse_peer_check'],'not_checked')
        self.assertTrue(all(row['cleanup'].values()))
        self.assertFalse(state['installed']);self.assertFalse(state['reverse'])
        self.assertEqual(row['metrics']['round_trip']['n'],20)
        address='tcp:'+(self.root/'reserved-port').read_text()
        self.assertIn(['-s','fixture','reverse','--no-rebind',address,address],state['calls'])

    def test_failures_preserve_fixed_outcome_and_cleanup(self):
        # Each fixture gets fresh ownership; no failure can borrow another's app.
        cases={'device':'device','empty-packages':'package_query','package-exists':'package_exists',
               'build':'build','apk-build':'build','edge-before-bound':'edge_setup',
               'bound-malformed':'edge_setup','edge-before-serving':'edge_setup','edge-after-serving':'edge_ended',
               'export-missing':'export','export-oversized':'export','export-malformed':'export',
               'reverse-conflict':'reverse_conflict','reverse-create':'reverse_create','install':'artifact','peer':'peer'}
        for fault,outcome in cases.items():
            with self.subTest(fault=fault):
                case=NetworkTests();case.setUp()
                try:
                    row,state=case.exercise(fault)
                    self.assertEqual(row['outcome'],outcome)
                    self.assertTrue(row['cleanup']['owned_files_removed'])
                    self.assertFalse(state.get('installed',False))
                    if fault=='reverse-conflict':
                        self.assertFalse(any('--remove' in c for c in state['calls']))
                    if fault=='reverse-create':self.assertFalse(row['cleanup']['reverse_removed'])
                finally:case.doCleanups()

    def test_deadline_is_fixed_and_no_mutation(self):
        self.cancel.deadline=0
        row,state=self.exercise()
        self.assertEqual(row['outcome'],'deadline')
        self.assertEqual(state['calls'],[])

    def test_closed_schema_rejects_raw_data_recursively(self):
        for field in ('serial','exception','port','text'):
            row=evidence.new();row[field]='planted-private-canary'
            with self.assertRaises(control.Failure):evidence.validate(row)
        row=evidence.new();row['metrics']=evidence.metrics([0]*57)
        row['metrics']['mac']['receive']['raw']='planted-private-canary'
        with self.assertRaises(control.Failure):evidence.validate(row)
        self.assertEqual(evidence.aggregate([20,1000,2000,3000,4000])['p95_ms'],3)

    def test_failed_peer_frames_retain_rounds_and_unknown_admissions(self):
        for timeout, unknown, outcome in [(1, 0, 'round_timeout'), (0, 1, 'unknown_admission')]:
            with self.subTest(outcome=outcome):
                runner=network.Network(self.args,self.cancel,self.receipt,self.runtime)
                self.receipt['round_requests']=1
                runner.edge=mock.Mock();runner.edge.proc.poll.return_value=None
                runner.peer=mock.Mock()
                values=[0]*57
                values[:3]=[1,0,timeout]
                values[13:16]=[unknown,0,unknown]
                import struct
                runner.peer.read.return_value=b'U10R\2\4\0'+struct.pack('>57Q',*values)
                with self.assertRaises(control.Failure) as failed:runner.peer_command(4)
                self.assertEqual(failed.exception.outcome,outcome)
                self.assertEqual(self.receipt['metrics']['rounds_started'],1)
                self.assertEqual(self.receipt['metrics']['rounds_completed'],0)
                self.assertEqual(self.receipt['metrics']['round_trip']['n'],0)

    def test_host_cleanup_error_cannot_skip_other_owned_resources(self):
        runner=network.Network(self.args,self.cancel,self.receipt,self.runtime)
        runner.peer=mock.Mock();runner.peer.stop.side_effect=OSError()
        runner.edge=mock.Mock();runner.edge.stop.return_value=True
        self.cancel.tearing_down=True
        runner.cleanup()
        runner.edge.stop.assert_called_once()
        self.assertFalse(self.receipt['cleanup']['peer_stopped'])
        self.assertTrue(self.receipt['cleanup']['edge_stopped'])
        self.assertFalse(self.receipt['cleanup']['owned_files_removed'])

    def test_uninstall_and_reverse_removal_failure_remain_incomplete(self):
        for fault,key in [('uninstall','package_absent'),('reverse-remove','reverse_removed')]:
            with self.subTest(fault=fault):
                case=NetworkTests();case.setUp()
                try:
                    row,_=case.exercise(fault)
                    self.assertEqual(row['outcome'],'complete')
                    self.assertFalse(row['cleanup'][key])
                finally:case.doCleanups()

    def test_real_signal_while_main_enters_teardown_still_writes_receipt(self):
        output=self.root/'main-output'
        saved={sig:signal.getsignal(sig) for sig in (signal.SIGINT,signal.SIGTERM,signal.SIGHUP,signal.SIGQUIT)}
        def factory(args,cancel,receipt,runtime):
            def fail():raise control.Failure('manual')
            def cleanup():
                os.kill(os.getpid(),signal.SIGTERM)
                cancel.check()  # handler cannot raise while finally runs
                import shutil
                shutil.rmtree(runtime)
            return SimpleNamespace(prepare=fail,workload=lambda:None,cleanup=cleanup)
        argv=['network.py','--serial','fixture','--apkanalyzer','unused','--heavy-slot','unused','--output',str(output)]
        try:
            with mock.patch.object(sys,'argv',argv),mock.patch.object(network,'Network',side_effect=factory):
                self.assertEqual(network.main(),1)
            self.assertEqual(json.loads((output/'receipt.json').read_text())['outcome'],'manual')
        finally:
            for sig,handler in saved.items():signal.signal(sig,handler)

    def test_network_precondition_refuses_wlan_vpn_cellular_and_unknown(self):
        for fault in ('wlan','vpn','wlan-vpn','cellular','network-unavailable'):
            with self.subTest(fault=fault):
                case=NetworkTests();case.setUp()
                try:
                    row,state=case.exercise(fault)
                    self.assertEqual(row['outcome'],'network_precondition')
                    self.assertFalse(state.get('installed',False))
                    self.assertNotIn('192.0.2.1',json.dumps(row))
                    self.assertNotIn('tun0',json.dumps(row))
                    self.assertFalse(any('set' in c or 'put' in c or 'disable' in c for c in state['calls']))
                finally:case.doCleanups()

    def test_explicit_documented_override_records_risk_without_changing_settings(self):
        for fault in ('wlan-vpn','network-unavailable'):
            with self.subTest(fault=fault):
                case=NetworkTests();case.setUp()
                try:
                    row,_=case.exercise(fault,override=True)
                    self.assertEqual(row['outcome'],'complete')
                    self.assertTrue(row['network_overrides'])
                    self.assertIn(row['reverse_network_path'],('present','unknown'))
                    if fault=='wlan-vpn':
                        self.assertEqual(row['reverse_listener_scope'],'all_interfaces')
                        self.assertEqual(row['wlan_address'],'present')
                        self.assertEqual(row['vpn_tunnel'],'up')
                finally:case.doCleanups()

    def test_scope_loopback_and_no_external_paths_are_recorded(self):
        row,_=self.exercise('scope-loopback')
        self.assertEqual(row['reverse_listener_scope'],'loopback')
        self.assertEqual(row['reverse_network_path'],'absent')
        self.assertFalse(row['network_overrides'])

    def test_verifier_preflight_records_off_on_and_default(self):
        for fault,value in [('verifier-on','on'),('verifier-default','default')]:
            with self.subTest(value=value):
                case=NetworkTests();case.setUp()
                try:
                    row,_=case.exercise(fault)
                    self.assertEqual(row['verifier_verify_adb_installs'],value)
                    self.assertEqual(row['outcome'],'complete')
                finally:case.doCleanups()

    def test_unknown_verifier_setting_refuses_before_install(self):
        row,state=self.exercise('verifier-bad')
        self.assertEqual(row['outcome'],'verifier_setting')
        self.assertIsNone(row['verifier_verify_adb_installs'])
        self.assertFalse(state.get('installed',False))

    def test_separate_install_bound_and_stopped_reinstall(self):
        # Scaled real subprocess delay: longer than ordinary operations, shorter
        # than install allowance. No 120-second sleeps or real adb.
        transport = self.fake_command.command
        install_limits = []
        def install_boundary(argv, *args, **kwargs):
            if argv[3:4] == ['install']:
                install_limits.append(kwargs['timeout'])
            else:
                # Keep incidental real subprocess queries out of this scaled
                # install-budget assertion; install itself retains the real cap.
                kwargs['timeout'] = 30
            return transport(argv, *args, **kwargs)
        with mock.patch.object(device,'ORDINARY_TIMEOUT',1),mock.patch.object(device,'INSTALL_TIMEOUT',2), mock.patch.object(self.fake_command,'command',side_effect=install_boundary):
            row,state=self.exercise('slow-reinstall', real_adb=True)
        self.assertEqual(install_limits, [2, 2])
        self.assertEqual(row['outcome'],'complete')
        self.assertTrue(row['cleanup']['install_settled'])
        installs=[i for i,c in enumerate(state['calls']) if len(c)>2 and c[2]=='install']
        self.assertEqual(len(installs),2)
        replacement=installs[-1]
        self.assertIn(['-s','fixture','shell','am','force-stop','--user','0','dev.sigrelay.sigrelay_memory'],state['calls'][:replacement])
        self.assertTrue(all(row['cleanup'].values()))

    def test_install_timeout_and_verification_prompt_fail_closed_with_cleanup(self):
        for fault,outcome,idle in [('reinstall-timeout','install_timeout',10),('verification-prompt','install_verification_prompt',10),('verification-prompt-idle','install_verification_prompt',.1)]:
            with self.subTest(fault=fault):
                case=NetworkTests();case.setUp()
                try:
                    # Readiness excludes child scheduling from the scaled timeout.
                    # Idle detection has a generous test-only allowance for its own
                    # subprocess queries; the timeout cases retain the short bound.
                    transport = case.fake_command.command
                    probes = []
                    def boundary(argv, *args, **kwargs):
                        if argv[3:4] == ['install'] and '-r' in argv:
                            inspect = kwargs['on_idle']
                            def probe():
                                try:
                                    inspect()
                                except control.Failure as error:
                                    probes.append(error.outcome)
                                    raise
                            kwargs['on_idle'] = probe
                        return transport(argv, *args, **kwargs)
                    allowance = 30 if fault == 'verification-prompt-idle' else .5
                    with mock.patch.object(control,'Child',lambda *a, **kw: ReadyInstallChild(*a, owner=case, **kw)), \
                            mock.patch.object(case.fake_command,'command',side_effect=boundary), \
                            mock.patch.object(device,'INSTALL_TIMEOUT',allowance), \
                            mock.patch.object(device,'VERIFIER_IDLE_INTERVAL',idle):
                        row,state=case.exercise(fault, real_adb=True)
                    self.assertEqual(probes, ['install_verification_prompt'] if fault == 'verification-prompt-idle' else [])
                    self.assertEqual(row['outcome'],outcome)
                    self.assertEqual(row['install_outcome'],outcome)
                    self.assertFalse(row['cleanup']['install_settled'])
                    self.assertTrue(row['cleanup']['package_absent'])
                    self.assertFalse(state['installed'])
                    self.assertFalse(any('input' in c for c in state['calls']))
                    self.assertNotIn('com.android.vending',json.dumps(row))
                    if 'verification' in fault:self.assertEqual(row['install_verification'],'detected')
                finally:case.doCleanups()

    def test_delayed_pid_and_oem_update_relaunch_are_bounded(self):
        for fault in ('delayed-pid','oem-update'):
            with self.subTest(fault=fault):
                case=NetworkTests();case.setUp()
                try:
                    row,state=case.exercise(fault)
                    self.assertEqual(row['outcome'],'complete')
                    self.assertTrue(all(row['cleanup'].values()))
                    self.assertEqual(row['oem_update_seen'],fault=='oem-update')
                    self.assertEqual(row['oem_relaunches'],int(fault=='oem-update'))
                    self.assertFalse(any('input' in c for c in state['calls']))
                finally:case.doCleanups()

    def test_absent_pid_wrong_foreground_and_repeated_oem_update_fail_closed(self):
        for fault,outcome in [('never-pid','launch_timeout'),('not-resumed','app_not_resumed'),('oem-update-stuck','oem_package_update')]:
            with self.subTest(fault=fault):
                case=NetworkTests();case.setUp()
                try:
                    with mock.patch.object(device,'LAUNCH_TIMEOUT',1):row,state=case.exercise(fault, real_adb=True)
                    self.assertEqual(row['outcome'],outcome)
                    self.assertTrue(row['cleanup']['package_absent'])
                    self.assertFalse(state.get('installed'))
                    self.assertLessEqual(state.get('starts',0),2)
                finally:case.doCleanups()
