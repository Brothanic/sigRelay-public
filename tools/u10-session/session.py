#!/usr/bin/env python3
"""Foreground reference-app checklist only; no relay or adb reverse until network wiring exists."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import selectors
import sys
import signal
import subprocess
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from control import Failure as DeviceFailure
from device import Device

PACKAGE = 'dev.sigrelay.sigrelay_memory'
ACTIVITY = PACKAGE + '/.MainActivity'
cancelled = False
tearing_down = False


def check_cancel():
    if cancelled and not tearing_down:
        raise Refused("session interrupted")


CANCEL_SIGNALS = (signal.SIGINT, signal.SIGTERM, signal.SIGHUP, signal.SIGALRM, signal.SIGQUIT)


class Refused(Exception):
    pass


def run(argv, allowed=(0,)):
    check_cancel()
    try:
        proc = subprocess.run(argv, capture_output=True, timeout=30, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise Refused('command unavailable or timed out') from error
    if proc.returncode not in allowed:
        raise Refused('command failed')
    return proc.stdout.decode('utf-8', errors='strict').strip()


class LegacyCancellation:
    def check(self):
        check_cancel()


class Session:
    def __init__(self, adb, serial, transport='usb'):
        if transport != 'usb':
            raise Refused('only USB is supported for the first session')
        if not re.fullmatch(r'[A-Za-z0-9_-]{1,128}', serial):
            raise Refused('invalid serial argument')
        self.adb, self.serial, self.transport = adb, serial, transport
        self.receipt = {'transport': transport, 'network': 'blocked: app uses reference relay',
                        'reverse': 'not created', 'relay_host': 'not started',
                        'verifier_verify_adb_installs': None, 'install_verification': 'not_checked',
                        'install_outcome': None, 'install_settled': True, 'steps': [], 'cleanup': 'not needed', 'result': 'incomplete'}
        self.install_attempted = False
        self.prompt_buffer = bytearray()
        self.installer = Device(adb, serial, transport, LegacyCancellation(), self.receipt)

    def guard(self):
        # Includes offline/unauthorized devices: extra attached devices also refuse.
        lines = run([self.adb, 'devices', '-l']).splitlines()
        rows = [line.split() for line in lines[1:] if line.strip()]
        if (len(rows) != 1 or rows[0][:2] != [self.serial, 'device']
                or not any(re.fullmatch(r'usb:[A-Za-z0-9._:-]+', field) for field in rows[0][2:])):
            raise Refused('exactly one matching authorized USB device required')

    def command(self, *args, allowed=(0,)):
        self.guard()
        return run([self.adb, '-s', self.serial, *args], allowed)

    def installed(self):
        output = self.command('shell', 'pm', 'list', 'packages', '--user', 'all')
        lines = output.splitlines()
        if not lines or any(not re.fullmatch(r'package:[A-Za-z0-9_.]+', line) for line in lines):
            raise Refused('unrecognized package query')
        return 'package:' + PACKAGE in lines

    def pid(self):
        output = self.command('shell', 'pidof', PACKAGE, allowed=(0, 1))
        if output and not re.fullmatch(r'[0-9]+(?: [0-9]+)*', output):
            raise Refused('unrecognized process query')
        return output

    def start(self):
        try:
            self.installer.launch()
        except DeviceFailure as error:
            raise Refused(error.outcome) from None

    def checkpoint(self, label):
        # Never retain free-text operator input or raw adb diagnostics.
        print(label + '\nType done after the manual checks, or abort: ', flush=True)
        while b'\n' not in self.prompt_buffer:
            check_cancel()
            if len(self.prompt_buffer) >= 256:
                raise Refused('manual checkpoint incomplete')
            with selectors.DefaultSelector() as ready:
                ready.register(sys.stdin, selectors.EVENT_READ)
                if not ready.select(.1):
                    continue
            chunk = os.read(sys.stdin.fileno(), 256-len(self.prompt_buffer))
            if not chunk:
                break
            self.prompt_buffer.extend(chunk)
        answer, _, remaining = self.prompt_buffer.partition(b'\n')
        self.prompt_buffer = bytearray(remaining)
        if answer.strip() != b'done':
            raise Refused('manual checkpoint incomplete')
        self.receipt['steps'].append(label)

    def install(self, apk, replace=False):
        self.install_attempted = True
        try:
            self.installer.install(apk, replace=replace)
        except DeviceFailure as error:
            raise Refused(error.outcome) from None

    def execute(self, apk):
        self.guard()
        for key, prop in [('model', 'ro.product.model'), ('android', 'ro.build.version.release')]:
            value = self.command('shell', 'getprop', prop)
            if not re.fullmatch(r'[A-Za-z0-9 ._()-]{1,80}', value):
                raise Refused('unrecognized device metadata')
            self.receipt[key] = value
        if self.installed():
            raise Refused('test package already exists; preserve it and stop')
        try:
            self.installer.verifier_setting()
        except DeviceFailure as error:
            raise Refused(error.outcome) from None
        self.install(apk)
        self.start()
        self.checkpoint('1–2: inspect placement/modes and Create, send/fetch, Close/Open persistence')
        before = self.pid()
        self.checkpoint('3: use Back at root then relaunch manually; keep the process alive')
        after = self.pid()
        same = bool(before) and before == after
        self.receipt['activity_pid_preserved'] = same
        if not same:
            raise Refused('activity-only restart was not demonstrated')
        self.command('shell', 'am', 'force-stop', '--user', '0', PACKAGE)
        if self.pid():
            raise Refused('process stop not confirmed')
        self.start()
        self.checkpoint('2–3: explicit Open after process restart; check synthetic history and cleared UI')
        # Same immutable staged APK => same signing key; never uninstall to fix an upgrade.
        self.install(apk, replace=True)
        self.start()
        self.checkpoint('4: explicit Open after same-key reinstall; verify state survives')
        self.checkpoint('5–7: record pending/manual outcomes on the step sheet; no personal settings changes')
        self.receipt['result'] = 'local lifecycle completed; manual coverage not certified'

    def cleanup(self):
        if not self.install_attempted:
            return
        self.receipt['cleanup'] = 'incomplete'
        # Each independent action is attempted even if another fails.
        for name, args in [('stop', ('shell', 'am', 'force-stop', '--user', '0', PACKAGE)),
                           ('uninstall', ('uninstall', '--user', '0', PACKAGE))]:
            try:
                output = self.command(*args)
                self.receipt[name] = output == 'Success' if name == 'uninstall' else True
            except (Refused, UnicodeError):
                self.receipt[name] = False
        try:
            self.receipt['package_absent'] = not self.installed()
            self.receipt['process_absent'] = not bool(self.pid())
        except (Refused, UnicodeError):
            self.receipt['package_absent'] = self.receipt['process_absent'] = False
        if all(self.receipt.get(k) for k in ('uninstall', 'package_absent', 'process_absent', 'install_settled')):
            self.receipt['cleanup'] = 'verified; reverse/host not created'


def stage_apk(source, digest, target, analyzer):
    if not re.fullmatch(r'[0-9a-fA-F]{96}', digest):
        raise Refused('SHA384 must be 96 hex characters')
    # Freeze bytes before verification, inspection and both installs (avoid path replacement).
    hashed, total = hashlib.sha384(), 0
    with open(source, 'rb') as src, open(target, 'xb') as dst:
        while block := src.read(1024 * 1024):
            total += len(block)
            if total > 256 * 1024 * 1024:
                raise Refused('APK exceeds 256 MiB bound')
            hashed.update(block)
            dst.write(block)
    if hashed.hexdigest() != digest.lower():
        raise Refused('APK hash mismatch')
    if run([analyzer, 'manifest', 'application-id', str(target)]) != PACKAGE:
        raise Refused('APK package refused')


def ignore_cancellation():
    # Block the whole set while changing dispositions: a second cancellation cannot
    # raise between the first handler and bounded teardown (POSIX session host).
    previous = signal.pthread_sigmask(signal.SIG_BLOCK, CANCEL_SIGNALS)
    try:
        for sig in CANCEL_SIGNALS:
            signal.signal(sig, signal.SIG_IGN)
    finally:
        signal.pthread_sigmask(signal.SIG_SETMASK, previous)


def main():
    global cancelled, tearing_down
    cancelled = tearing_down = False
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--serial', default=os.environ.get('SIGRELAY_DEVICE_SERIAL'),
                        help='runtime only; never written to receipts')
    parser.add_argument('--transport', choices=('usb',), default='usb',
                        help='first session supports USB only; wireless is future work')
    parser.add_argument('--apk', required=True, help='manager-approved debug/profile APK')
    parser.add_argument('--sha384', required=True)
    parser.add_argument('--adb', default='adb')
    parser.add_argument('--apkanalyzer', default='apkanalyzer')
    parser.add_argument('--output', required=True, help='new private session directory')
    args = parser.parse_args()
    if not args.serial:
        parser.error('set SIGRELAY_DEVICE_SERIAL or pass --serial')
    output = Path(args.output)
    output.mkdir(mode=0o700, parents=True, exist_ok=False)
    session = Session(args.adb, args.serial, args.transport)
    def interrupted(_signum, _frame):
        global cancelled
        cancelled = True  # Never raise across finally's first instruction.
    for sig in CANCEL_SIGNALS:
        signal.signal(sig, interrupted)
    signal.alarm(1200)
    try:
        with tempfile.TemporaryDirectory(prefix='sigrelay-u10-') as tmp:
            apk = Path(tmp) / 'test.apk'
            stage_apk(args.apk, args.sha384, apk, args.apkanalyzer)
            session.receipt['apk_sha384'] = args.sha384.lower()
            session.execute(apk)
    except (Refused, EOFError, UnicodeError, OSError):
        session.receipt['result'] = 'incomplete/refused; no raw diagnostics retained'
    finally:
        tearing_down = True
        ignore_cancellation()
        signal.alarm(0)
        session.cleanup()
        path = output / 'receipt.json'
        path.write_text(json.dumps(session.receipt, indent=2) + '\n')
        os.chmod(path, 0o600)
    return 0 if session.receipt['result'].startswith('local lifecycle completed') and session.receipt['cleanup'].startswith('verified') else 1


if __name__ == '__main__':
    raise SystemExit(main())
