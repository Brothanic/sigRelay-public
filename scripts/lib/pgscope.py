"""Item-owned lifetimes for test postmasters that outlive their fixture runner."""

import contextlib
import fcntl
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

ENV = "SIGRELAY_TEST_PG_SCOPE"
POLL = 0.1
START_TIMEOUT = 20
CLEANUP_TIMEOUT = 18


def try_lock(file, mode):
    try:
        fcntl.flock(file, mode | fcntl.LOCK_NB)
    except BlockingIOError:
        return False
    return True


@contextlib.contextmanager
def item_scope():
    """Closing the lease (including on SIGKILL) asks all supervisors to stop.

    The shared supervisors lock covers starting the server, reaping it and
    writing its receipt. Taking that lock exclusively drains those operations.
    """
    with tempfile.TemporaryDirectory(prefix="sigrelay-pg-item-") as temp:
        folder = Path(temp)
        result = {"complete": False, "stops": []}
        with (folder / "supervisors").open("xb") as supervisors:
            try:
                with (folder / "lease").open("xb") as lease:
                    fcntl.flock(lease, fcntl.LOCK_EX)
                    yield {ENV: temp}, result
            finally:
                deadline = time.monotonic() + CLEANUP_TIMEOUT
                while not try_lock(supervisors, fcntl.LOCK_EX):
                    if time.monotonic() >= deadline:
                        break
                    time.sleep(POLL)
                else:
                    result["complete"] = True
                for receipt in sorted(folder.glob("stop-*.json")):
                    result["stops"].append(json.loads(receipt.read_text()))


def ready(data, pid):
    # Same lock-file readiness markers as pg_ctl. Check that it is our child.
    try:
        lines = (data / "postmaster.pid").read_bytes().splitlines()
    except FileNotFoundError:
        return False
    return len(lines) >= 8 and lines[0] == str(pid).encode() and lines[7].strip() in (b"ready", b"standby")


def announce(status):
    print(status, flush=True)
    os.close(sys.stdout.fileno())


def stop(server, scope):
    # Only this supervisor can reap its child. While it is unreaped, the PID
    # cannot be recycled. No signal target comes from a PID file or a port.
    if server.poll() is not None:
        return
    server.send_signal(signal.SIGQUIT)  # the signal used by pg_ctl stop -m immediate
    status = "stopped"
    try:
        server.wait(timeout=10)
    except subprocess.TimeoutExpired:
        server.kill()
        status = "killed"
        try:
            server.wait(timeout=5)
        except subprocess.TimeoutExpired:
            status = "failed"
    receipt = scope / ("stop-%d.json" % os.getpid())
    tmp = receipt.with_suffix(".tmp")
    tmp.write_text(json.dumps({"pid": server.pid, "status": status}))
    tmp.replace(receipt)


def supervise(scope, postgres, data, options, env):
    # Start in a private session. Acquire the shared lock *before* checking
    # the lease, so an item can close even while this process is being spawned.
    with contextlib.ExitStack() as stack:
        # Cluster fixtures have a per-directory lease. A sweeper may already
        # hold it, or have removed the directory after we opened the file.
        cluster_lease = data.parent / "postmaster.lease"
        if os.environ.get("SIGRELAY_PG_DIRECTORY_LEASE") == "1":
            locked = stack.enter_context(cluster_lease.open("rb"))
            if not try_lock(locked, fcntl.LOCK_SH) or not cluster_lease.exists():
                return
        supervisors = stack.enter_context((scope / "supervisors").open("rb"))
        lease = stack.enter_context((scope / "lease").open("rb"))
        fcntl.flock(supervisors, fcntl.LOCK_SH)
        if try_lock(lease, fcntl.LOCK_SH):
            return
        with (data.parent / "server.log").open("ab") as log:
            server = subprocess.Popen([postgres, "-D", str(data), *options], stdin=subprocess.DEVNULL,
                                      stdout=log, stderr=log, env=env)
        try:
            deadline = time.monotonic() + START_TIMEOUT
            while server.poll() is None and not try_lock(lease, fcntl.LOCK_SH):
                if ready(data, server.pid):
                    announce("ready")
                    break
                if time.monotonic() >= deadline:
                    announce("server did not start in time")
                    return
                time.sleep(POLL)
            else:
                announce("could not start server")
                return
            while server.poll() is None and not try_lock(lease, fcntl.LOCK_SH):
                time.sleep(POLL)
        finally:
            stop(server, scope)


if __name__ == "__main__":
    scope, postgres, data, *options = sys.argv[1:]
    try:
        supervise(Path(scope), postgres, Path(data), options, json.load(sys.stdin))
    except FileNotFoundError:
        # The scope can disappear before this supervisor acquires its locks.
        sys.exit(1)
