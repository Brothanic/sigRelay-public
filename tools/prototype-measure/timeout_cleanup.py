"""Last-resort cleanup from local ownership receipts after the smoke was killed."""
import json
import os
from pathlib import Path
import shutil
import signal
import sys
from receipts import edge_exited, process_identity, validate_receipt, write_receipt

ROOT = Path(__file__).resolve().parents[2]


def cleanup_host(output):
    path = output/'owned-host.json'
    if not path.exists():
        return True
    host = validate_receipt(path.name, json.loads(path.read_text()))
    pid = host['client_pid']
    identity = process_identity(pid)
    if identity is not None:
        if identity != host['identity']:
            raise ValueError('host ownership mismatch')
        try:
            os.killpg(pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    # The recorded group is now stopped; never leave its pid eligible for reuse.
    path.unlink(missing_ok=True)
    exited = edge_exited(host['edge_pid'] or None)
    write_receipt(output/'host-cleanup.json', {'edge_exited': exited})
    if not exited:
        raise ValueError('edge process did not exit')
    return exited


def cleanup_cluster(output, exited):
    path = output/'owned-cluster.json'
    if not path.exists():
        return
    info = validate_receipt(path.name, json.loads(path.read_text()))
    folder, sock = Path(info['folder']), Path(info['socket'])
    if folder.exists():
        if json.loads((folder/'cluster.json').read_text()) != info:
            raise ValueError('cluster ownership mismatch')
        sys.path.insert(0, str(ROOT/'relay/postgres'))
        import cluster
        cluster.stop(folder, 'immediate')
        receipt = json.loads((folder/'refused.json').read_text())
        if sock.exists():
            sock.rmdir()
        shutil.rmtree(folder)
        receipt.update(folder=str(folder), socket=str(sock), folder_removed=True,
                       socket_removed=True, edge_exited=exited)
        write_receipt(output/'cluster-cleanup.json', receipt)


def cleanup_owned(output):
    output = Path(output)
    try:
        exited = cleanup_host(output)
    except BaseException as error:
        # No stale host-cleanup receipt can turn a failed host cleanup into success.
        try:
            cleanup_cluster(output, False)
        except BaseException as cluster_error:
            raise error from cluster_error
        raise
    else:
        cleanup_cluster(output, exited)
