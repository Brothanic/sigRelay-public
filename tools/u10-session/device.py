"""Fixed U10 USB allowlist. No arbitrary shell/control commands or raw output logs."""
import re
import time
import exposure
from control import command, Failure

PACKAGE = 'dev.sigrelay.sigrelay_memory'
LAUNCH_TIMEOUT = 10
INSTALL_TIMEOUT = 120
ORDINARY_TIMEOUT = 30
VERIFIER_IDLE_INTERVAL = 10
CLEANUP_ATTEMPTS = 3
CLEANUP_RETRY_DELAY = 1
ACTIVITY_QUERY = "dumpsys activity activities | grep -E '^[[:space:]]*(topResumedActivity|mResumedActivity|ResumedActivity)[[:space:]]*[:=]'"
EXPORT = 'no_backup/sigrelay-proto-network-export/session-public.bin'


class Device:
    def __init__(self, adb, serial, transport, cancel, telemetry=None):
        if transport != 'usb' or not re.fullmatch(r'[A-Za-z0-9_-]{1,128}', serial):
            raise Failure('device')
        self.adb, self.serial, self.cancel = adb, serial, cancel
        self.install_attempted = self.reverse_owned = self.reverse_uncertain = False
        self.port = None
        self.remote = self.local = self.abstract_name = self.reverse_baseline = None
        self.reverse_checked = False
        self.app_uid = None
        self.telemetry = telemetry if telemetry is not None else {}
        self.install_settled = True
        self.keepalive = None
        self.telemetry.setdefault('launch_outcome', 'not_started')
        self.telemetry.setdefault('oem_update_seen', False)
        self.telemetry.setdefault('oem_relaunches', 0)

    def guard(self, timeout=30):
        output = command([self.adb, 'devices', '-l'], self.cancel, 'device', timeout=timeout).decode('ascii')
        rows = [line.split() for line in output.splitlines()[1:] if line.strip()]
        if (len(rows) != 1 or rows[0][:2] != [self.serial, 'device'] or
                not any(re.fullmatch(r'usb:[A-Za-z0-9._:-]+', f) for f in rows[0][2:])):
            raise Failure('device')

    def call(self, *args, outcome='device', maximum=65536, allowed=(0,), timeout=None,
             timeout_outcome=None, on_idle=None, on_tick=None, deadline=None):
        allowance = ORDINARY_TIMEOUT if timeout is None else timeout
        if deadline is not None and time.monotonic() >= deadline:
            raise Failure(outcome)
        guard_limit = min(ORDINARY_TIMEOUT, deadline-time.monotonic()) if deadline is not None else ORDINARY_TIMEOUT
        self.guard(timeout=max(.001, guard_limit))
        if deadline is not None:
            allowance = min(allowance, deadline-time.monotonic())
            if allowance <= 0:
                raise Failure(outcome)
        return command([self.adb, '-s', self.serial, *args], self.cancel, outcome,
                       maximum=maximum, allowed=allowed, timeout=allowance,
                       timeout_outcome=timeout_outcome, on_idle=on_idle, idle_interval=VERIFIER_IDLE_INTERVAL, on_tick=on_tick)

    def packages(self):
        # U10-S23-CHECK: an unfiltered all-user query must produce at least one
        # actual package row. Empty success can never mean the test app is absent.
        output = self.call('shell', 'pm', 'list', 'packages', '--user', 'all', outcome='package_query', maximum=262144).decode('ascii').splitlines()
        if not output or any(not re.fullmatch(r'package:[A-Za-z0-9_.]+', line) for line in output):
            raise Failure('package_query')
        return PACKAGE in [line[8:] for line in output]

    def pid(self, deadline=None):
        value = self.call('shell', 'pidof', PACKAGE, allowed=(0, 1), deadline=deadline).decode('ascii').strip()
        if value and not re.fullmatch(r'[0-9]+(?: [0-9]+)*', value):
            raise Failure('device')
        return value

    def launch(self):
        recovered = False
        for attempt in range(2):
            if self.keepalive:
                self.keepalive()
            self.call('shell', 'am', 'start', '--user', '0', '-W', '-n', PACKAGE+'/.MainActivity')
            deadline = time.monotonic()+LAUNCH_TIMEOUT
            last_tick = time.monotonic()
            seen_pid = False
            retry = False
            while time.monotonic() < deadline:
                self.cancel.check()
                if self.keepalive and time.monotonic()-last_tick >= 5:
                    self.keepalive()
                    last_tick = time.monotonic()
                try:
                    present = bool(self.pid(deadline=deadline))
                    foreground = self.foreground(deadline=deadline)
                except Failure as error:
                    if time.monotonic() >= deadline and error.outcome == 'device':
                        break
                    raise
                seen_pid |= present
                if foreground == 'package_update':
                    self.telemetry['oem_update_seen'] = True
                    self.telemetry['launch_outcome'] = 'oem_package_update'
                    if attempt:
                        raise Failure('oem_package_update')
                    self.telemetry['oem_relaunches'] += 1
                    retry = recovered = True
                    break  # one bounded am-start retry, never a system-UI tap
                if foreground == 'install_verifier':
                    self.telemetry['install_verification'] = 'detected'
                    self.settled(False)
                    raise Failure('install_verification_prompt')
                if present and foreground == 'app':
                    self.telemetry['launch_outcome'] = 'oem_package_update_recovered' if recovered else 'complete'
                    return
                time.sleep(min(.1, max(0, deadline-time.monotonic())))
            if retry:
                continue
            outcome = 'app_not_resumed' if seen_pid else 'launch_timeout'
            self.telemetry['launch_outcome'] = outcome
            raise Failure(outcome)

    def foreground(self, deadline=None):
        return exposure.foreground_activity(self.read_optional('shell', ACTIVITY_QUERY,
                                                               maximum=262144, deadline=deadline))

    def read_optional(self, *args, maximum=65536, timeout=None, deadline=None):
        try:
            return self.call(*args, outcome='protocol', maximum=maximum, timeout=timeout, deadline=deadline)
        except Failure as error:
            if error.outcome != 'protocol':
                raise
            return None

    def verifier_setting(self):
        raw = self.call('shell', 'settings', 'get', 'global', 'verifier_verify_adb_installs',
                        outcome='verifier_setting', maximum=128).strip()
        value = {b'0': 'off', b'1': 'on', b'null': 'default'}.get(raw)
        if value is None:
            raise Failure('verifier_setting')
        self.telemetry['verifier_verify_adb_installs'] = value
        return value

    def network_state(self):
        addresses = self.read_optional('shell', 'ip', '-o', 'addr', 'show')
        links = self.read_optional('shell', 'ip', '-o', 'link', 'show')
        return exposure.network_state(addresses, links)

    def listener_scope(self, port):
        return exposure.listener_scope(port, self.read_optional('shell', 'cat', '/proc/net/tcp'),
                                       self.read_optional('shell', 'cat', '/proc/net/tcp6'))

    def verification_prompt(self, deadline=None):
        result = exposure.verification_prompt(self.read_optional('shell', ACTIVITY_QUERY, maximum=262144, timeout=3, deadline=deadline))
        self.telemetry['install_verification'] = result
        return result

    def settled(self, value):
        self.install_settled = value
        if isinstance(self.telemetry.get('cleanup'), dict):
            self.telemetry['cleanup']['install_settled'] = value
        else:
            self.telemetry['install_settled'] = value

    def install(self, apk, replace=False):
        if replace:
            self.call('shell', 'am', 'force-stop', '--user', '0', PACKAGE)
            if self.pid():
                raise Failure('device')
        self.install_attempted = True
        self.settled(False)  # timeout/prompt may leave an unresolved installer session
        args = ('-r',) if replace else ()
        install_deadline = time.monotonic()+INSTALL_TIMEOUT
        def inspect():
            if self.verification_prompt(deadline=install_deadline) == 'detected':
                raise Failure('install_verification_prompt')
        try:
            result = self.call('install', '--user', '0', *args, str(apk), outcome='artifact',
                               timeout=INSTALL_TIMEOUT, timeout_outcome='install_timeout', on_idle=inspect, on_tick=self.keepalive)
            if result.splitlines()[-1:] != [b'Success']:
                raise Failure('artifact')
        except Failure as error:
            if error.outcome == 'install_timeout' and self.verification_prompt() == 'detected':
                error = Failure('install_verification_prompt')
            self.telemetry['install_outcome'] = error.outcome
            raise error
        self.settled(True)
        self.telemetry['install_outcome'] = 'complete'

    def export(self):
        # shell parses the quoted format and preserves remote stat failure status.
        stat = self.call('shell', 'run-as', PACKAGE, 'stat', '-c', "'%a %s %h %F'", EXPORT,
                         outcome='export', maximum=128).decode('ascii').strip()
        match = re.fullmatch(r'600 ([0-9]+) 1 regular file', stat)
        if not match or not 1 <= int(match[1]) <= 16384:
            raise Failure('export')
        value = self.call('exec-out', 'run-as', PACKAGE, 'cat', EXPORT, outcome='export', maximum=16384)
        if len(value) != int(match[1]):
            raise Failure('export')
        return value

    def remove_export(self):
        self.call('shell', 'run-as', PACKAGE, 'rm', '-f', EXPORT, outcome='export')
        # shell carries remote status; test ! -e succeeds only when absent.
        self.call('shell', 'run-as', PACKAGE, 'test', '!', '-e', EXPORT, outcome='export')

    def socket_snapshot(self):
        return exposure.socket_snapshot(*(self.read_optional('shell', 'cat', path, maximum=exposure.UNIX_TABLE_CAP if path.endswith('/unix') else exposure.TCP_TABLE_CAP)
            for path in ('/proc/net/tcp', '/proc/net/tcp6', '/proc/net/unix')))

    def package_uid(self):
        try:
            raw = self.call('shell', 'run-as', PACKAGE, 'id', '-u', maximum=32,
                            outcome='network_precondition').strip()
            if not re.fullmatch(rb'[0-9]{1,10}', raw) or not 10000 <= int(raw) <= 2**32-1:
                raise Failure('network_precondition')
        except Failure:
            self.telemetry['reverse_endpoint_check'] = 'unknown'
            raise
        return int(raw)

    def reverses(self):
        raw = self.call('reverse', '--list', outcome='reverse_create').decode('ascii')
        result = {}
        def valid(token):
            if re.fullmatch(r'tcp:[1-9][0-9]{0,4}', token):
                return int(token[4:]) <= 65535
            return bool(re.fullmatch(r'local(?:abstract|reserved|filesystem):[A-Za-z0-9_./-]{1,107}', token))
        for line in raw.splitlines():
            parts = line.split()
            if not parts:
                continue
            if (len(parts) != 3 or not re.fullmatch(r'[A-Za-z0-9_.:-]{1,128}', parts[0])
                    or not valid(parts[1]) or not valid(parts[2]) or parts[1] in result):
                raise Failure('reverse_create')
            result[parts[1]] = parts[2]
        return result

    def reverse(self, port, name=None):
        if type(port) is not int or not 0 < port < 65536 or (name is not None and not re.fullmatch(r'sr-u10-[0-9a-f]{32}', name)):
            raise Failure('reverse_create')
        self.port, self.abstract_name = port, name
        self.remote = 'localabstract:' + name if name is not None else 'tcp:%d' % port
        self.local = 'tcp:%d' % port
        if self.remote in self.reverses():
            raise Failure('reverse_conflict')
        if name is not None:
            self.app_uid = self.package_uid()
            self.reverse_baseline = self.socket_snapshot()
            if self.reverse_baseline is None:
                self.telemetry['reverse_endpoint_check'] = 'unknown'
                raise Failure('network_precondition')
            if '@' + name in self.reverse_baseline[1]:
                self.telemetry['reverse_endpoint_check'] = 'failed'
                raise Failure('reverse_conflict')
        self.reverse_uncertain = True
        self.call('reverse', '--no-rebind', self.remote, self.local, outcome='reverse_create')
        self.reverse_owned, self.reverse_uncertain = True, False
        if self.reverses().get(self.remote) != self.local:
            raise Failure('reverse_create')

    def verify_abstract(self):
        if not self.reverse_owned or self.reverses().get(self.remote) != self.local:
            return 'failed'
        result = exposure.abstract_check(self.abstract_name, self.port, self.reverse_baseline,
                                        self.socket_snapshot(), first=not self.reverse_checked, app_uid=self.app_uid)
        if result == 'verified':
            self.reverse_checked = True
        return result

    def cleanup(self, receipt):
        checks = receipt['cleanup']
        if not self.install_attempted:
            return
        if self.reverse_owned or self.reverse_uncertain:
            checks['reverse_removed'] = False
        checks.update({k: False for k in ('app_stopped', 'package_absent', 'process_absent', 'export_removed')})
        # Retry the same guarded serial only. Each failed action remains independent;
        # no reconnect can adopt another device, package or reverse mapping.
        for attempt in range(CLEANUP_ATTEMPTS):
            self.cleanup_pass(checks)
            if all(checks[k] for k in ('app_stopped', 'package_absent', 'process_absent',
                                       'export_removed', 'reverse_removed')):
                break
            if attempt + 1 < CLEANUP_ATTEMPTS:
                time.sleep(CLEANUP_RETRY_DELAY)

    def stop_app(self):
        self.call('shell', 'am', 'force-stop', '--user', '0', PACKAGE)
        if self.pid():
            raise Failure('device')

    def cleanup_pass(self, checks):
        for key, action in [
                ('app_stopped', self.stop_app),
                ('export_removed', self.remove_export)]:
            if checks[key]:
                continue
            try:
                action()
                checks[key] = True
            except Exception:
                pass
        if self.reverse_owned and (self.abstract_name is None or checks['app_stopped']) and not checks['reverse_removed']:
            try:
                address = self.remote
                mapping = self.reverses().get(address)
                if mapping == self.local:
                    self.call('reverse', '--remove', address, outcome='reverse_create')
                elif mapping is not None:
                    raise Failure('reverse_create')
                checks['reverse_removed'] = address not in self.reverses()
                if self.abstract_name is not None:
                    snapshot = self.socket_snapshot()
                    checks['reverse_removed'] &= snapshot is not None and '@' + self.abstract_name not in snapshot[1]
            except Exception:
                pass
        # An ambiguous no-rebind cannot establish ownership, even on retry.
        if self.reverse_uncertain:
            checks['reverse_removed'] = False
        if not checks['package_absent']:
            try:
                self.call('uninstall', '--user', '0', PACKAGE)
            except Exception:
                pass
        # Uninstall status/output is not evidence of absence. Query independently
        # even after failure, timeout, or an install that never landed.
        for key, query in [('package_absent', self.packages), ('process_absent', self.pid)]:
            try:
                checks[key] = not bool(query())
            except Exception:
                checks[key] = False
        if checks['package_absent']:
            checks['export_removed'] = True
        if checks['process_absent']:
            checks['app_stopped'] = True
