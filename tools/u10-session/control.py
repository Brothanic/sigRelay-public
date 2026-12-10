"""Bounded private subprocess pipes. Operational bytes never become diagnostics."""
import os
import selectors
import signal
import subprocess
import time

OUTCOMES = {'complete', 'device', 'package_query', 'package_exists', 'build', 'artifact',
            'export', 'reverse_conflict', 'reverse_create', 'edge_setup', 'edge_ended',
            'peer', 'launch_timeout', 'app_not_resumed', 'oem_package_update', 'network_precondition', 'verifier_setting', 'install_timeout', 'install_verification_prompt', 'round_timeout', 'unknown_admission', 'deadline', 'interrupted', 'manual', 'protocol', 'io'}


class Failure(Exception):
    def __init__(self, outcome):
        if outcome not in OUTCOMES:
            outcome = 'protocol'
        self.outcome = outcome
        super().__init__(outcome)


class Cancellation:
    def __init__(self):
        self.cancelled = False
        self.tearing_down = False
        self.deadline = float('inf')

    def signal(self, *_):
        # Never raise from a handler: a signal at the first instruction of
        # finally must not skip cleanup or receipt serialization (U10P-N1).
        self.cancelled = True

    def check(self):
        if not self.tearing_down:
            if self.cancelled:
                raise Failure('interrupted')
            if time.monotonic() >= self.deadline:
                raise Failure('deadline')


class Child:
    def __init__(self, argv, cancel, outcome, cwd=None):
        self.cancel, self.outcome = cancel, outcome
        self.proc = subprocess.Popen(argv, cwd=cwd, stdin=subprocess.PIPE,
                                     stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                     start_new_session=True, bufsize=0)
        self.buffer = bytearray()
        os.set_blocking(self.proc.stdin.fileno(), False)

    def write(self, data, timeout=30):
        end = time.monotonic() + timeout
        view = memoryview(data)
        while view:
            self.cancel.check()
            if time.monotonic() >= end:
                raise Failure(self.outcome)
            with selectors.DefaultSelector() as ready:
                ready.register(self.proc.stdin, selectors.EVENT_WRITE)
                if not ready.select(.1):
                    continue
            try:
                n = os.write(self.proc.stdin.fileno(), view)
            except OSError:
                raise Failure(self.outcome) from None
            view = view[n:]

    def read(self, n, timeout=30):
        end = time.monotonic() + timeout
        while len(self.buffer) < n:
            self.cancel.check()
            if time.monotonic() >= end:
                raise Failure(self.outcome)
            with selectors.DefaultSelector() as ready:
                ready.register(self.proc.stdout, selectors.EVENT_READ)
                if not ready.select(.1):
                    continue
            chunk = os.read(self.proc.stdout.fileno(), n - len(self.buffer))
            if not chunk:
                raise Failure(self.outcome)
            self.buffer.extend(chunk)
        result = bytes(self.buffer[:n])
        del self.buffer[:n]
        return result

    def line(self, maximum=64):
        result = bytearray()
        while len(result) < maximum:
            value = self.read(1)
            result.extend(value)
            if value == b'\n':
                return bytes(result)
        raise Failure(self.outcome)

    def stop(self, marker=b''):
        graceful = False
        try:
            if self.proc.poll() is None:
                if marker:
                    self.write(marker, 2)
                self.proc.stdin.close()
                try:
                    self.proc.wait(timeout=30)
                    graceful = self.proc.returncode == 0
                except subprocess.TimeoutExpired:
                    os.killpg(self.proc.pid, signal.SIGTERM)
                    self.proc.wait(timeout=10)
            else:
                graceful = self.proc.returncode == 0
        except (OSError, Failure, subprocess.TimeoutExpired):
            if self.proc.poll() is None:
                try:
                    os.killpg(self.proc.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                try:
                    self.proc.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    return False
        finally:
            if self.proc.poll() is not None:
                self.proc.stdin.close()
                self.proc.stdout.close()
        return self.proc.poll() is not None


def command(argv, cancel, outcome, maximum=65536, timeout=30, data=None, allowed=(0,),
            timeout_outcome=None, on_idle=None, idle_interval=10, on_tick=None, tick_interval=5):
    child = Child(argv, cancel, outcome)
    try:
        if data:
            child.write(data, timeout)
        child.proc.stdin.close()
        result = bytearray()
        end = time.monotonic() + timeout
        last_activity = last_probe = last_tick = time.monotonic()
        while True:
            cancel.check()
            now = time.monotonic()
            if now >= end:
                raise Failure(timeout_outcome or outcome)
            if on_tick is not None and now-last_tick >= tick_interval:
                last_tick = now
                on_tick()
                continue
            if on_idle is not None and now-max(last_activity, last_probe) >= idle_interval:
                last_probe = now
                on_idle()
                continue
            with selectors.DefaultSelector() as ready:
                ready.register(child.proc.stdout, selectors.EVENT_READ)
                if not ready.select(.1):
                    continue
            chunk = os.read(child.proc.stdout.fileno(), min(4096, maximum + 1 - len(result)))
            if not chunk:
                break
            last_activity = time.monotonic()
            result.extend(chunk)
            if len(result) > maximum:
                raise Failure(outcome)
        child.proc.wait(timeout=max(.01, end-time.monotonic()))
        if child.proc.returncode not in allowed:
            raise Failure(outcome)
        return bytes(result)
    except subprocess.TimeoutExpired:
        raise Failure(timeout_outcome or outcome) from None
    except OSError:
        raise Failure(outcome) from None
    finally:
        if child.proc.poll() is None:
            try:
                os.killpg(child.proc.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                child.proc.wait(timeout=30)
            except subprocess.TimeoutExpired:
                child.proc.kill()
                child.proc.wait(timeout=5)
        child.proc.stdin.close()
        child.proc.stdout.close()
