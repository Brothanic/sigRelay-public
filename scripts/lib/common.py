"""Shared helpers for scripts/check, scripts/merge and scripts/health."""

import contextlib
import datetime
import hashlib
import json
import math
import os
import platform
import signal
import subprocess
import sys
import time

from . import cacheenv, command

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GATES = os.path.join(ROOT, "gates")
RUN_TIMEOUT = 300
VERSION_TIMEOUT = 30


def utc_now():
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def today():
    return datetime.date.today()


_deferred_signals = 0
_pending_signal = None


def _terminate_gate(signum, frame):
    global _pending_signal
    if _deferred_signals:
        _pending_signal = signum
        return
    raise SystemExit(128 + signum)


def install_signal_handlers():
    """Install before any child is started; SystemExit unwinds merge/worktree cleanup."""
    for signum in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        if signal.getsignal(signum) is not signal.SIG_IGN:
            signal.signal(signum, _terminate_gate)


@contextlib.contextmanager
def blocked_signals():
    """Defer termination across spawn/registration and cleanup, including repeated signals."""
    global _deferred_signals, _pending_signal
    _deferred_signals += 1
    try:
        yield
    finally:
        _deferred_signals -= 1
        if not _deferred_signals and _pending_signal is not None:
            signum, _pending_signal = _pending_signal, None
            _terminate_gate(signum, None)


def _signal_group(proc, sig):
    try:
        os.killpg(proc.pid, sig)
    except ProcessLookupError:
        pass
    except PermissionError as denied:
        # macOS may refuse an all-exiting group before waitpid can reap its
        # leader. Only a confirmed, reaped exit makes this denial tolerable.
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            raise denied from None


def kill_group(proc, cleanup_grace=None):
    """Give nested gates time to unwind their own sessions, then kill the group and reap.

    Always signal the group even if its leader exited: descendants can still hold pipes.
    Children that deliberately escape their session are outside this ownership model.
    """
    with blocked_signals():
        _signal_group(proc, signal.SIGTERM)
        # Each nested runner has half its parent's grace, leaving time to
        # escalate and unwind before the parent kills the intermediary.
        grace = float(cleanup_grace if cleanup_grace is not None else os.environ.get("SIGRELAY_RUN_GRACE", "3"))
        if not math.isfinite(grace) or grace <= 0:
            grace = 3
        try:
            proc.wait(timeout=grace)
        except subprocess.TimeoutExpired:
            pass
        _signal_group(proc, signal.SIGKILL)
        proc.wait(timeout=5)


def run(cmd, cwd=None, env=None, timeout=RUN_TIMEOUT, input_bytes=None, merge_stderr=False, cleanup_grace=None):
    """Return (exit_code, stdout, stderr, seconds); missing tool 127, timeout 124.

    None values in env remove inherited variables. Every command owns a session
    and a finite deadline. Exceptions and gate signals
    terminate the whole child group before propagating. One gate-wide lifetime watchdog
    also cleans up if this gate dies without unwinding. Raw output stays with callers.
    """
    install_signal_handlers()  # library callers (including machinery intermediaries) own cleanup too
    if timeout is None or not math.isfinite(timeout) or timeout <= 0:
        raise ValueError("subprocess timeout must be finite and positive")
    start = time.monotonic()
    full_env = dict(os.environ)
    full_env.update(cacheenv.environment(ROOT))
    for key, value in (env or {}).items():
        if value is None:
            full_env.pop(key, None)
        else:
            full_env[key] = value
    grace = float(cleanup_grace if cleanup_grace is not None else os.environ.get("SIGRELAY_RUN_GRACE", "3"))
    if not math.isfinite(grace) or grace <= 0:
        raise ValueError("subprocess cleanup grace must be finite and positive")
    full_env["SIGRELAY_RUN_GRACE"] = str(grace / 2)
    proc = None
    try:
        with blocked_signals():
            proc = command.spawn(
                cmd, cwd=cwd or ROOT, env=full_env,
                stdin=subprocess.PIPE if input_bytes is not None else subprocess.DEVNULL,
                stdout=subprocess.PIPE, stderr=subprocess.STDOUT if merge_stderr else subprocess.PIPE)
        try:
            out, err = proc.communicate(input=input_bytes, timeout=timeout)
        except subprocess.TimeoutExpired:
            kill_group(proc, cleanup_grace=grace)
            out, err = proc.communicate(timeout=5)
            return 124, out or b"", (err or b"") + b"\n[timeout]", time.monotonic() - start
        return proc.returncode, out, err, time.monotonic() - start
    except (FileNotFoundError, PermissionError) as err:
        return 127, b"", str(err).encode(), time.monotonic() - start
    finally:
        if proc is not None:
            # Direct ownership keeps escalation independent of watchdog scheduling.
            try:
                kill_group(proc, cleanup_grace=grace)
            finally:
                command.release(proc)
                for stream in (proc.stdin, proc.stdout, proc.stderr):
                    if stream is not None:
                        stream.close()


class GitError(RuntimeError):
    """A failed git command. The message names the subcommand and exit code only; git's
    own output can carry paths, URLs or file contents and is never echoed (process 2.2)."""


def git(*args, cwd=None):
    code, out, _, _ = run(["git"] + list(args), cwd=cwd, env={"GIT_OPTIONAL_LOCKS": "0"})
    if code != 0:
        raise GitError("git %s failed (exit %d)" % (args[0] if args else "", code))
    return out.decode()


def sha384_file(path):
    digest = hashlib.sha384()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def sha384_bytes(data):
    return hashlib.sha384(data).hexdigest()


def tool_version(cmd, env=None):
    code, out, err, _ = run(cmd, env=env, timeout=VERSION_TIMEOUT)
    if code == 124:
        return "unavailable (timeout)"
    text = (out or err).decode(errors="replace").strip().splitlines()
    return text[0] if code == 0 and text else "unavailable (exit %d)" % code


def hardware():
    info = {
        "system": platform.system(), "release": platform.release(), "machine": platform.machine(),
        "cpu_count": os.cpu_count(), "python": platform.python_version(),
    }
    if platform.system() == "Darwin":
        code, out, _, _ = run(["sysctl", "-n", "machdep.cpu.brand_string"])
        if code == 0:
            info["cpu"] = out.decode().strip()
        code, out, _, _ = run(["sysctl", "-n", "hw.memsize"])
        if code == 0:
            info["memory_bytes"] = int(out.decode().strip() or 0)
    elif os.path.exists("/proc/cpuinfo"):
        with open("/proc/cpuinfo") as handle:
            for line in handle:
                if line.startswith("model name"):
                    info["cpu"] = line.split(":", 1)[1].strip()
                    break
    return info


class Result(object):
    """One check's outcome. status: pass, fail, debt (quarantined failures: never a pass),
    skip (only when not applicable). summary and details hold structured outcomes and
    fixed diagnostics only, never raw command, test or exception output (process 2.2, 4)."""

    def __init__(self, name, status, summary, details=None, seconds=0.0):
        self.name, self.status, self.summary = name, status, summary
        self.details, self.seconds = details or {}, seconds

    def as_dict(self):
        return {"name": self.name, "status": self.status, "summary": self.summary,
                "seconds": round(self.seconds, 2), "details": self.details}


def log_dir():
    path = os.environ.get("SIGRELAY_CHECK_LOG_DIR") or os.path.join(ROOT, "target", "gates", "logs")
    os.makedirs(path, exist_ok=True)
    return path


class RawLogs(object):
    """Raw command output for one check run, kept apart from the JSON record.

    Files live next to the record (under target/gates/, ignored) and are never printed.
    scripts/merge stores them in the evidence store only after a redacted secret scan.
    """

    def __init__(self, folder):
        self.folder = folder

    def save(self, name, data, *, exclusive=False):
        os.makedirs(self.folder, exist_ok=True)
        data = data.encode("utf-8", errors="replace") if isinstance(data, str) else data
        safe = "".join(c if c.isalnum() or c in "._-" else "_" for c in name)
        path = os.path.join(self.folder, safe)
        with open(path, "xb" if exclusive else "ab") as handle:
            handle.write(data)
        return {"file": os.path.join(os.path.basename(self.folder), safe), "sha384": sha384_file(path)}


def fsync_file(path):
    with open(path, "rb") as handle:
        os.fsync(handle.fileno())


def fsync_dir(path):
    fd = os.open(path, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def write_json(path, data):
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as handle:
        json.dump(data, handle, indent=2, sort_keys=True)
        handle.write("\n")
    os.replace(tmp, path)


def eprint(*args):
    print(*args, file=sys.stderr)
