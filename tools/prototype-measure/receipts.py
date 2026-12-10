"""Strict local ownership receipts, separate from portable sanitized results."""
import json
from pathlib import Path
import subprocess
import time
from sanitize import exact


def validate_receipt(name, row):
    fields={
        'owned-cluster.json':{'folder','socket','port','role'},
        'owned-host.json':{'client_pid','edge_pid','identity'},
        'host-cleanup.json':{'edge_exited'},
        'cluster-cleanup.json':{'port','connect_errno','stopped','folder','socket',
                                'folder_removed','socket_removed','edge_exited'},
    }
    exact(row,fields[name])
    for key,value in row.items():
        if key in ('folder','socket'):
            if not isinstance(value,str) or not Path(value).is_absolute() or '\n' in value:
                raise ValueError('receipt path')
        elif key=='identity':
            if not isinstance(value,str) or not value or '\n' in value:
                raise ValueError('receipt identity')
        elif key=='role':
            if not isinstance(value,str) or not value or not all(c.isalnum() or c in '_-' for c in value):
                raise ValueError('receipt role')
        elif key in ('edge_exited','stopped','folder_removed','socket_removed'):
            if type(value) is not bool:
                raise ValueError('receipt boolean')
        elif type(value) is not int or value<0 or (key=='port' and not 0<value<65536):
            raise ValueError('receipt number')
    return row


def write_receipt(path,row):
    validate_receipt(path.name,row)
    path.write_text(json.dumps(row,allow_nan=False)+'\n')


def edge_exited(pid, timeout=10):
    if pid is None:
        return True  # no ready edge was recorded
    deadline=time.monotonic()+timeout
    while True:
        result=subprocess.run(['ps','-p',str(pid),'-o','stat='],capture_output=True,timeout=2,check=False)
        if result.returncode==1 or (result.returncode==0 and result.stdout.strip().startswith(b'Z')):
            return True
        if result.returncode!=0 or time.monotonic()>=deadline:
            return False
        time.sleep(.02)


def process_identity(pid):
    """Capture group, start time and command together; never accept a bare pid."""
    if type(pid) is not int or pid <= 1:
        raise ValueError('host process group')
    result=subprocess.run(['ps','-p',str(pid),'-o','pgid=','-o','lstart=','-o','command='],
                          capture_output=True,text=True,timeout=3,check=False)
    if result.returncode==1:
        return None
    row=result.stdout.strip()
    if result.returncode!=0 or not row or int(row.split()[0])!=pid:
        raise ValueError('host process identity')
    return row
