"""One lifetime watchdog per gate, including direct rustfmt launches (POSIX).

The child registers its session before exec, while holding the pipe writer. Thus
caller SIGKILL between fork and Popen's return cannot lose a child registration.
Only an atomic write and close run after fork; no Python locks or imports there.
Normal deadlines/reaping remain the caller's job. EOF handles caller SIGKILL.
"""
import atexit
import math
import os
import signal
import subprocess
import sys
import time

_watchdog = None
_writer = None
_owner = None
_serial = 0


def _close():
    global _writer
    if _writer is not None:
        os.close(_writer)
        _writer = None
    if _watchdog is not None:
        _watchdog.wait(timeout=10)


def _start():
    global _watchdog, _writer, _owner
    if _owner == os.getpid() and _writer is not None:
        if _watchdog.poll() is not None:
            raise RuntimeError("gate watchdog exited")
        return _writer
    reader, writer = os.pipe()
    try:
        _watchdog = subprocess.Popen(
            [sys.executable, "-S", os.path.abspath(__file__), str(reader)],
            pass_fds=(reader,), start_new_session=True,
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except BaseException:
        os.close(writer)
        raise
    finally:
        os.close(reader)
    _owner, _writer = os.getpid(), writer
    atexit.register(_close)
    return writer


def spawn(cmd, **kwargs):
    """Start a directly owned session, registered before user code can execute.

    Call with gate termination signals deferred across spawn/registration. The
    non-inherited writer closes on exec; the fork child passes only its PID.
    """
    global _serial
    writer = _start()
    _serial += 1
    token = _serial

    def register():
        os.write(writer, ("+%d:%d\n" % (token, os.getpid())).encode("ascii"))
        os.close(writer)

    try:
        proc = subprocess.Popen(cmd, start_new_session=True, pass_fds=(writer,),
                                preexec_fn=register, **kwargs)
    except BaseException:
        # Popen reaps failed execs; forget their pre-exec registration as well.
        os.write(writer, ("-%d\n" % token).encode("ascii"))
        raise
    proc.watchdog_token = token
    return proc


def release(proc):
    """Forget only after the caller has killed leftovers and reaped the leader."""
    os.write(_writer, ("-%d\n" % proc.watchdog_token).encode("ascii"))


def watch(reader):
    groups, pending = {}, b""
    # The pipe, rather than a signal, owns shutdown. Ignore terminal signals so
    # only the owning gate's writer lifetime decides when to clean up.
    for sig in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(sig, signal.SIG_IGN)
    try:
        while True:
            data = os.read(reader, 4096)
            if not data:
                break
            pending += data
            while b"\n" in pending:
                row, pending = pending.split(b"\n", 1)
                if row[:1] == b"+":
                    token, pid = map(int, row[1:].split(b":"))
                    groups[token] = pid
                else:
                    groups.pop(int(row[1:]), None)
    finally:
        os.close(reader)
        for sig in (signal.SIGTERM, signal.SIGKILL):
            for pid in groups.values():
                try:
                    os.killpg(pid, sig)
                except (ProcessLookupError, PermissionError):
                    # macOS may refuse signals to an all-zombie group. Continue
                    # through every registration and both escalation passes.
                    pass
            if sig == signal.SIGTERM and groups:
                grace = float(os.environ.get("SIGRELAY_RUN_GRACE", "3"))
                time.sleep(grace if math.isfinite(grace) and grace > 0 else 3)


if __name__ == "__main__":
    watch(int(sys.argv[1]))
