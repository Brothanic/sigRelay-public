#!/usr/bin/env python3
"""One separately authorized foreground USB session. Never discovers a serial."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import selectors
import shutil
import signal
import socket
import struct
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
from control import Cancellation, Child, command, Failure
from device import Device
import evidence
import exposure
import trust

ROOT = Path(__file__).resolve().parents[2]


def blob(value):
    if not 0 < len(value) <= 16384:
        raise Failure('protocol')
    return struct.pack('>I', len(value)) + value


def descriptor(direction):
    return os.urandom(32) + struct.pack('>H', direction) + os.urandom(48) + os.urandom(32) + bytes(2)


class Network:
    def __init__(self, args, cancel, receipt, runtime):
        self.args, self.cancel, self.receipt, self.runtime = args, cancel, receipt, runtime
        self.device = Device(args.adb, args.serial, args.transport, cancel, receipt)
        self.receipt['network_overrides'] = []
        self.edge = self.peer = self.cluster = self.port = None
        self.abstract = not getattr(args, 'legacy_tcp_reverse', False)
        self.endpoint = 'sr-u10-' + os.urandom(16).hex() if self.abstract else None
        self.receipt['reverse_endpoint_kind'] = 'android_abstract' if self.abstract else 'tcp'
        self.peer_v2 = False
        self.device.keepalive = self.keepalive
        self.prompt_buffer = bytearray()

    def keepalive(self):
        if self.peer_v2:
            self.network_guard()
            self.peer_command(3)

    def network_guard(self, preflight=False):
        if self.abstract:
            if preflight:
                return
            try:
                check = self.device.verify_abstract()
            except Failure:
                self.receipt['reverse_endpoint_check'] = 'unknown'
                self.receipt['reverse_listener_scope'] = 'unknown'
                self.receipt['reverse_network_path'] = 'unknown'
                raise
            self.receipt['reverse_endpoint_check'] = check
            self.receipt['reverse_listener_scope'] = 'no_ip_listener' if check == 'verified' else 'unknown'
            self.receipt['reverse_network_path'] = 'absent' if check == 'verified' else 'unknown'
            if check != 'verified':
                raise Failure('network_precondition')
            return
        state = self.device.network_state()
        state['interface_classes'] = sorted(set(self.receipt['interface_classes']) | set(state.get('interface_classes', [])))
        self.receipt.update(state)
        scope = self.receipt['reverse_listener_scope']
        self.receipt['reverse_network_path'] = exposure.reverse_path(scope, state['non_loopback_network'])
        path = state['non_loopback_network'] if preflight else self.receipt['reverse_network_path']
        if path != 'absent':
            override = 'accept_network_exposure' if path == 'present' else 'accept_unknown_network_state'
            if not getattr(self.args, override, False):
                raise Failure('network_precondition')
            if override not in self.receipt['network_overrides']:
                self.receipt['network_overrides'].append(override)

    def heavy(self, argv, timeout=1800):
        return command([self.args.heavy_slot, '--label', 'u10-session', '--', *map(str, argv)],
                       self.cancel, 'build', maximum=65536, timeout=timeout)

    def peer_command(self, op):
        if self.edge.proc.poll() is not None:
            raise Failure('edge_ended')
        try:
            self.peer.write(bytes([op]))
            frame = self.peer.read(463, timeout=40)
        except Failure as error:
            if self.edge.proc.poll() is not None:
                raise Failure('edge_ended') from None
            raise error
        if frame[:6] != b'U10R\x02' + bytes([op]) or frame[6] not in (0, 1):
            raise Failure('peer')
        values = list(struct.unpack('>57Q', frame[7:]))
        measured = evidence.metrics(values)
        if measured['rounds_started'] > self.receipt['round_requests']:
            raise Failure('protocol')
        self.receipt['metrics'] = measured
        if frame[6] == 0:
            if self.edge.proc.poll() is not None:
                raise Failure('edge_ended')
            if self.receipt['metrics']['rounds_timeout']:
                raise Failure('round_timeout')
            if self.receipt['metrics']['mac']['submit']['unknown_or_rejected']:
                raise Failure('unknown_admission')
            raise Failure('peer')
        return self.receipt['metrics']

    def manual_count(self, measured, expected, *, force=False):
        # Before rounds start, the peer receives only ordinary phone sends and
        # one reporting response per completed lifecycle snapshot. Peer commits
        # confirm relay admission without requesting extra reporting messages
        # (which would themselves change the workload's closed reconciliation).
        count = measured['mac']['receive']['committed'] - len(self.receipt['lifecycle'])
        if count < 0:
            raise Failure('protocol')
        progress = (count, expected)
        if force or progress != getattr(self, '_manual_progress', None):
            print(f'Phone manual sends confirmed by peer: {count}; expected: {expected} '
                  '(cumulative across app restarts).', flush=True)
            self._manual_progress = progress
        if count > expected:
            raise Failure('manual')
        return count == expected

    def login_remaining(self):
        print(f"Login code slots remaining: {32-len(self.receipt['login_diagnostics'])}.", flush=True)

    def checkpoint(self, name, message, approval=None, expected_manual=None, login_check=False):
        # Poll the peer while the operator is busy (edge idle limit is 60 s).
        # No raw free-text response is retained. No worker/input thread survives.
        print(message, flush=True)
        print('For each Login attempt, type login CODE from the app (or login success); then continue. '
              'No timestamps or other text. Up to 32 codes per session.', flush=True)
        print('Type '+(approval or 'done')+' to continue; login CODE records or re-prompts; other input aborts.', flush=True)
        self.login_remaining()
        login_before = len(self.receipt['login_diagnostics'])
        next_poll = time.monotonic()
        discarding = False
        while True:
            self.cancel.check()
            if self.edge is not None and self.edge.proc.poll() is not None:
                raise Failure('edge_ended')
            if self.peer_v2 and time.monotonic() >= next_poll:
                self.network_guard()
                measured = self.peer_command(3)
                if expected_manual is not None:
                    self.manual_count(measured, expected_manual)
                next_poll = time.monotonic() + 5
            if b'\n' in self.prompt_buffer:
                answer, _, remaining = self.prompt_buffer.partition(b'\n')
                self.prompt_buffer = bytearray(remaining)
                if discarding:
                    discarding = False
                    print('Line too long; nothing recorded. Re-enter login CODE or done.', flush=True)
                    self.login_remaining()
                    continue
                recorded = evidence.record_login(self.receipt, answer.strip())
                if recorded is not None:
                    print({'recorded': 'Login classification recorded (operator transcription).',
                           'invalid': 'Unknown Login code; nothing recorded. Re-enter login CODE or done.',
                           'full': 'Login code limit reached; nothing recorded. Type done to continue.'}[recorded], flush=True)
                    self.login_remaining()
                    continue
                if answer.strip() != (approval or 'done').encode('ascii'):
                    raise Failure('manual')
                if login_check and login_before < 32 and len(self.receipt['login_diagnostics']) == login_before:
                    print('Record each Login result with login CODE before done.', flush=True)
                    continue
                if expected_manual is not None:
                    self.network_guard()
                    if not self.manual_count(self.peer_command(3), expected_manual, force=True):
                        print('Count not reached. Wait for confirmation; do not resend an unknown admission. '
                              'Type done to check again; anything else aborts.', flush=True)
                        continue
                self.receipt['steps'].append(name)
                return
            if len(self.prompt_buffer) >= 256:
                self.prompt_buffer.clear()
                discarding = True
            with selectors.DefaultSelector() as ready:
                ready.register(sys.stdin, selectors.EVENT_READ)
                if not ready.select(.1):
                    continue
            chunk = os.read(sys.stdin.fileno(), 256-len(self.prompt_buffer))
            if not chunk:
                raise Failure('manual')
            self.prompt_buffer.extend(chunk)

    def prepare(self):
        # First device step: confirm real all-users package output before build
        # or any device mutation. Existing packages are always preserved.
        if self.device.packages():
            raise Failure('package_exists')
        self.device.verifier_setting()
        self.network_guard(preflight=True)
        for key, prop in [('model', 'ro.product.model'), ('android', 'ro.build.version.release')]:
            value = self.device.call('shell', 'getprop', prop).decode('ascii').strip()
            if not re.fullmatch(r'[A-Za-z0-9 ._()-]{1,80}', value):
                raise Failure('device')
            self.receipt[key] = value
        evidence.validate(self.receipt)
        source = command(['git', '-C', str(ROOT), 'rev-parse', 'HEAD'], self.cancel, 'artifact').decode().strip()
        if command(['git', '-C', str(ROOT), 'status', '--porcelain'], self.cancel, 'artifact'):
            raise Failure('artifact')
        if not re.fullmatch(r'[0-9a-f]{40}', source):
            raise Failure('artifact')
        self.receipt['source_commit'] = source
        for manifest, binary, features in [('relay/Cargo.toml', 'session-edge', 'session-edge'),
                ('client/native/Cargo.toml', 'proto-peer', 'proto-network,proto-cli')]:
            self.heavy(['cargo', 'build', '--offline', '--locked', '--manifest-path', manifest,
                        '--bin', binary, '--no-default-features', '--features', features])
        # Build paths are resolved from Cargo metadata, never an ambient peer.
        metadata = command(['cargo', 'metadata', '--offline', '--no-deps', '--format-version', '1',
                            '--manifest-path', str(ROOT/'client/native/Cargo.toml')], self.cancel, 'build')
        self.peer_binary = Path(json.loads(metadata)['target_directory'])/'debug/proto-peer'
        self.receipt['cleanup']['cluster_stopped'] = False
        raw = self.heavy([sys.executable, ROOT/'relay/postgres/cluster.py', 'start', os.getpid()])
        self.cluster = json.loads(raw)
        if set(self.cluster) != {'folder', 'socket', 'port', 'role'}:
            raise Failure('protocol')
        metadata = command(['cargo', 'metadata', '--offline', '--no-deps', '--format-version', '1',
                            '--manifest-path', str(ROOT/'relay/Cargo.toml')], self.cancel, 'build')
        edge_binary = Path(json.loads(metadata)['target_directory'])/'debug/session-edge'
        self.receipt['cleanup']['edge_stopped'] = self.receipt['cleanup']['listener_closed'] = False
        self.edge = Child([str(edge_binary), self.cluster['socket'], str(self.cluster['port'])], self.cancel, 'edge_setup', ROOT)
        match = re.fullmatch(rb'BOUND_READY ([1-9][0-9]{0,4})\n', self.edge.line())
        if not match or not 0 < int(match[1]) < 65536:
            raise Failure('edge_setup')
        self.port = int(match[1])
        tls = self.runtime/'tls'
        trust.issue_tls(tls)
        version = (tls/'openssl-version.txt').read_text().strip()
        if not re.fullmatch(r'[A-Za-z0-9 ._():+-]{1,160}', version):
            raise Failure('build')
        self.receipt['openssl_version'] = version
        incoming, outgoing = descriptor(0x8301), descriptor(0x8300)
        self.receipt['cleanup']['peer_stopped'] = False
        self.peer = Child([str(self.peer_binary)], self.cancel, 'peer', ROOT)
        self.peer.write(struct.pack('>H', self.port) + blob((tls/'ca.der').read_bytes()) + blob(incoming) + blob(outgoing))
        n = struct.unpack('>I', self.peer.read(4))[0]
        if not 50 <= n <= 16384:
            raise Failure('peer')
        public = self.peer.read(n)
        config = trust.compile_config(tls, self.endpoint if self.abstract else self.port, public, incoming, os.urandom(32), os.urandom(32), os.urandom(32))
        self.receipt['config_sha384'] = hashlib.sha384(config.read_bytes()).hexdigest()
        build = self.runtime/'android'
        self.heavy([str(ROOT/'scripts/build-flutter'), '--output', build, '--network-config', config])
        record = json.loads((build/'apk.json').read_text())
        apk = build/'app-profile.apk'
        if (record.get('network_profile') is not True or record.get('debuggable') is not True or
                record.get('config_sha256') != hashlib.sha256(config.read_bytes()).hexdigest() or
                record.get('sha256') != hashlib.sha256(apk.read_bytes()).hexdigest()):
            raise Failure('artifact')
        self.receipt['apk_sha384'] = hashlib.sha384(apk.read_bytes()).hexdigest()
        current = command(['git', '-C', str(ROOT), 'rev-parse', 'HEAD'], self.cancel, 'artifact').decode().strip()
        dirty = command(['git', '-C', str(ROOT), 'status', '--porcelain'], self.cancel, 'artifact')
        if current != source or dirty or record.get('source_commit') != source:
            raise Failure('artifact')
        self.checkpoint('build_approved', 'Review source, APK and configuration hashes: '+json.dumps({k:self.receipt[k] for k in ('source_commit','apk_sha384','config_sha384')}),
                        'approve '+self.receipt['apk_sha384'])
        if command(['git', '-C', str(ROOT), 'rev-parse', 'HEAD'], self.cancel, 'artifact').decode().strip() != source or command(['git', '-C', str(ROOT), 'status', '--porcelain'], self.cancel, 'artifact'):
            raise Failure('artifact')
        self.cancel.deadline = time.monotonic()+1200
        # Hash immutable private stage immediately before install; package is
        # checked again because build/approval may have taken many minutes.
        staged = self.runtime/'test.apk'
        shutil.copyfile(apk, staged)
        staged.chmod(0o600)
        if hashlib.sha384(staged.read_bytes()).hexdigest() != self.receipt['apk_sha384']:
            raise Failure('artifact')
        from session import stage_apk, Refused
        try:
            stage_apk(staged, self.receipt['apk_sha384'], self.runtime/'verified.apk', self.args.apkanalyzer)
        except Refused:
            raise Failure('artifact') from None
        if self.device.packages():
            raise Failure('package_exists')
        self.device.install(self.runtime/'verified.apk')
        self.device.launch()
        self.checkpoint('create', 'Create once. If Create reports any failure, abort: the next reconciled attempt requires explicit Reset then Create, never Open. Do not background the app before export.')
        phone = self.device.export()
        if command([str(self.peer_binary), '--validate-public'], self.cancel, 'export', data=blob(phone), maximum=32) != b'PUBLIC_VALID\n':
            raise Failure('export')
        with trust.take_leaf_key(tls) as key:
            self.edge.write(blob((tls/'leaf.der').read_bytes()) + blob(key.read(16385)) + blob(phone) + blob(public) + b'SERVE\n')
        if self.edge.line() != b'SERVING_READY\n':
            raise Failure('edge_setup')
        self.edge.outcome = 'edge_ended'
        self.peer.write(blob(phone))
        phone = public = b''
        self.device.remove_export()
        self.network_guard(preflight=True)
        self.device.reverse(self.port, self.endpoint)
        if not self.abstract:
            self.receipt['reverse_listener_scope'] = self.device.listener_scope(self.port)
        self.network_guard()
        self.peer.write(b'\x05U10P\x02')
        frame = self.peer.read(463)
        if frame[:7] != b'U10R\x02\0\1':
            raise Failure('peer')
        self.peer_command(1)
        self.peer_v2 = True
        self.checkpoint('login', 'Explicitly Login on phone. Keep foreground. Notification shade/inactive only pauses polling; paused/detached closes the host and requires Open then Login.', login_check=True)
        self.peer_command(2)
        self.checkpoint('lifecycle', 'Verify one seed message in phone history and send exactly one ordinary seed response. This seeds persistence checks before Close/Open and restarts.', expected_manual=1)
        seed_deadline = time.monotonic()+30
        while time.monotonic() < seed_deadline:
            self.cancel.check()
            self.network_guard()
            received = self.peer_command(3)['mac']['receive']['committed']
            if received == 1:
                break
            if received > 1:
                raise Failure('manual')
            time.sleep(.1)
        else:
            raise Failure('manual')
        self.receipt['lifecycle']['initial'] = self.peer_command(6)
        self.lifecycle(self.runtime/'verified.apk')

    def lifecycle(self, apk):
        self.checkpoint('lifecycle', 'Close/Open and Login; confirm the seeded synthetic history and identity survive.', login_check=True)
        self.receipt['lifecycle']['reopen'] = self.peer_command(6)
        before = self.device.pid()
        self.checkpoint('lifecycle', 'Use Back at root, then manually relaunch and Open/Login; keep the process alive. Confirm seeded history and identity survive the Activity-only restart.', login_check=True)
        if not before or self.device.pid() != before:
            raise Failure('device')
        self.device.call('shell', 'am', 'force-stop', '--user', '0', 'dev.sigrelay.sigrelay_memory')
        if self.device.pid():
            raise Failure('device')
        self.device.launch()
        self.checkpoint('lifecycle', 'Open existing account and Login after force-stop; verify identity/history. Do not Create.', login_check=True)
        self.receipt['lifecycle']['force_stop'] = self.peer_command(6)
        self.device.install(apk, replace=True)
        self.device.launch()
        self.checkpoint('lifecycle', 'Open and Login after same-APK replacement; verify state survives. No cross-version migration claim.', login_check=True)
        self.receipt['lifecycle']['same_apk'] = self.peer_command(6)

    def workload(self):
        for _ in range(3):
            self.peer_command(2)
        self.checkpoint('manual', 'Verify three Mac messages in phone UI; send exactly three ordinary manual messages back. Record each UI subcheck as pass/fail/pending in the owner sheet. The cumulative target includes the one seed reply.', expected_manual=4)
        self.peer_command(3)
        for _ in range(23):
            self.cancel.check()
            self.network_guard()
            self.receipt['round_requests'] += 1
            self.peer_command(4)
            self.network_guard()
        self.network_guard()
        result = self.peer_command(5)
        if (result['rounds_completed'] != 23 or result['round_trip']['n'] != 20 or
                result['phone'] is None or result['mac']['receive']['committed'] != 32 or
                result['phone']['receive']['committed'] != 28 or
                result['phone']['submit']['admitted'] != 27):
            raise Failure('protocol')
        self.network_guard()
        self.receipt['steps'].append('workload')
        self.receipt['outcome'] = 'complete'

    def cleanup(self):
        checks = self.receipt['cleanup']
        self.receipt['owned'] = dict(install_attempted=self.device.install_attempted, reverse_created=self.device.reverse_owned, reverse_uncertain=self.device.reverse_uncertain, peer_started=self.peer is not None, edge_started=self.edge is not None, cluster_started=self.cluster is not None)
        try:
            self.device.cleanup(self.receipt)
        except Exception:
            for key in ('app_stopped', 'package_absent', 'process_absent', 'export_removed', 'reverse_removed'):
                checks[key] = False
        for child, key, marker in [(self.peer, 'peer_stopped', b'\0'), (self.edge, 'edge_stopped', b'STOP\n')]:
            if child:
                try:
                    checks[key] = child.stop(marker)
                except Exception:
                    checks[key] = False
        if self.receipt['outcome'] == 'complete':
            if self.peer and self.peer.proc.returncode != 0:
                self.receipt['outcome'] = 'peer'
            elif self.edge and self.edge.proc.returncode != 0:
                self.receipt['outcome'] = 'edge_ended'
        if self.port:
            try:
                with socket.socket() as probe:
                    probe.settimeout(2)
                    checks['listener_closed'] = probe.connect_ex(('127.0.0.1', self.port)) != 0
            except OSError:
                checks['listener_closed'] = False
        elif self.edge and checks['edge_stopped']:
            checks['listener_closed'] = True
        if self.cluster:
            try:
                command([sys.executable, str(ROOT/'relay/postgres/cluster.py'), 'destroy',
                         self.cluster['folder'], str(self.cluster['port'])], self.cancel, 'io', timeout=45)
                checks['cluster_stopped'] = True
            except (OSError, Failure):
                pass
        quiescent = all(checks[k] for k in ('edge_stopped', 'peer_stopped', 'cluster_stopped'))
        if quiescent:
            shutil.rmtree(self.runtime)
            checks['owned_files_removed'] = not self.runtime.exists()
        else:
            checks['owned_files_removed'] = False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--serial', default=os.environ.get('SIGRELAY_DEVICE_SERIAL'))
    parser.add_argument('--transport', choices=('usb',), default='usb')
    parser.add_argument('--accept-unknown-network-state', action='store_true',
                        help='legacy TCP route only: accept unknown network evidence; recorded when used')
    parser.add_argument('--accept-network-exposure', action='store_true',
                        help='legacy TCP route only: accept known network exposure; recorded when used')
    parser.add_argument('--legacy-tcp-reverse', action='store_true', help='use the older TCP reverse (phone listener on all interfaces) for sessions already accepted on it; never chosen automatically')
    parser.add_argument('--adb', default='adb')
    parser.add_argument('--apkanalyzer', required=True)
    parser.add_argument('--heavy-slot', required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if not args.serial:
        parser.error('set SIGRELAY_DEVICE_SERIAL or pass --serial')
    if not args.legacy_tcp_reverse and (args.accept_network_exposure or args.accept_unknown_network_state):
        parser.error('--accept-* flags apply only with --legacy-tcp-reverse; nothing was started.')
    os.umask(0o077)
    args.output.mkdir(mode=0o700, parents=True, exist_ok=False)
    runtime = args.output/'runtime'
    runtime.mkdir(mode=0o700)
    cancel, receipt = Cancellation(), evidence.new()
    runner = None
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGQUIT):
        signal.signal(sig, cancel.signal)
    cancel.deadline = time.monotonic()+1800
    try:
        runner = Network(args, cancel, receipt, runtime)
        runner.prepare()
        runner.workload()
    except Failure as error:
        receipt['outcome'] = error.outcome
    except Exception:
        receipt['outcome'] = 'io'
    finally:
        # Handlers only set a flag, including before this first assignment.
        cancel.tearing_down = True
        try:
            if runner:
                runner.cleanup()
            else:
                shutil.rmtree(runtime)
        except Exception:
            receipt['cleanup']['owned_files_removed'] = False
        finally:
            evidence.write(args.output/'receipt.json', receipt)
    return 0 if receipt['outcome'] == 'complete' and all(receipt['cleanup'].values()) else 1


if __name__ == '__main__':
    raise SystemExit(main())
