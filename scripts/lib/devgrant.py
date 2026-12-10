"""Verify the workspace lease for a live dev operation."""

import fcntl
import json
import os
from pathlib import Path
import stat

from . import common, devmerge, fileio, mergeflow

GRANT_ENV = "SIGRELAY_WORKSPACE_DEV_GRANT"
LOCK_FD_ENV = "SIGRELAY_MERGE_LOCK_FD"
MAX_GRANT_BYTES = 64 * 1024


def read(argv, protocol):
    """Consume the exact invocation grant; keep the lease in this process only."""
    data = os.environ.pop(GRANT_ENV, "")
    fd = os.environ.pop(LOCK_FD_ENV, "")
    try:
        if not data or len(data.encode()) > MAX_GRANT_BYTES:
            raise ValueError
        grant = json.loads(data)
        if grant["protocol"] != protocol or grant["argv"] != argv or grant["pid"] != os.getpid():
            raise ValueError
        descriptor = int(fd)
        if descriptor <= 2:
            raise ValueError
        os.set_inheritable(descriptor, False)
        return grant, descriptor
    except (OSError, ValueError, TypeError, KeyError) as err:
        raise mergeflow.Refused("live dev operations require a workspace merge-queue grant") from err


def require_lock(fd):
    """Prove the inherited descriptor is the held merge workflow lease."""
    path = os.environ.get("SIGRELAY_MERGE_LOCK") or Path.home() / "Library/Caches/sigrelay-merge/workflow.lock"
    probe = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        info = os.fstat(probe)
        if not stat.S_ISREG(info.st_mode) or not os.path.samestat(info, os.fstat(fd)):
            raise ValueError
        try:
            fcntl.flock(probe, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            pass
        else:
            raise ValueError
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    finally:
        os.close(probe)


def hold_digest(store):
    try:
        return common.sha384_bytes(fileio.read(store, "dev-hold.json", 16 * 1024 * 1024))
    except FileNotFoundError:
        return None


def require(grant_and_fd, frozen, store):
    """Bind the grant to the operation, and recheck activation and hold before the CAS."""
    grant, fd = grant_and_fd
    mode, base = frozen["mode"], frozen["main"]
    promoting = mode == "promote-dev"
    main_pin = base if promoting else frozen["verify_refs"][mergeflow.MAIN_REF]
    live_dev = frozen["verify_refs"][mergeflow.DEV_REF] if promoting else None
    expected = {"mode": mode, "target": frozen["target_ref"], "base": base, "candidate": frozen["candidate"],
                "main_pin": main_pin, "live_dev": live_dev, "evidence": store, "repo": os.path.realpath(common.ROOT)}
    try:
        if any(grant[key] != value for key, value in expected.items()) or grant["slot_owner"] != os.getppid():
            raise ValueError
        require_lock(fd)
        parent, name = os.path.split(grant["ledger"])
        data = fileio.read(parent, name, 16 * 1024 * 1024)
        ledger = json.loads(data)
        cutover = ledger["cutover"]
        if (common.sha384_bytes(data) != grant["ledger_sha384"] or not devmerge.SHA.fullmatch(cutover or "")
                or cutover not in ledger["endpoints"] or not mergeflow._ancestor(cutover, main_pin)):
            raise ValueError
        if hold_digest(store) != grant["hold_sha384"]:
            raise ValueError
    except (OSError, ValueError, TypeError, KeyError, common.GitError) as err:
        raise mergeflow.Refused("workspace dev grant no longer proves the frozen pins, activation and hold") from err
