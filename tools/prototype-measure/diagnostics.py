"""Allowlisted smoke failure details for uploaded gate logs; no raw subprocess output."""
import json
import subprocess
from postgres_schema import validate_block

ERRORS={'timeout','value','os','subprocess','unexpected','host-eof','host-frame-bound','host-json','host-exit','host-pipe'}


class HostError(ValueError):
    def __init__(self, category):
        if category not in {'host-eof','host-frame-bound','host-json','host-exit'}:
            raise ValueError('host error vocabulary')
        self.category=category
        super().__init__(category)

STARTUP_STEPS=('fixture','edge','sender-1','receiver-1-B','receiver-1-W',
               'sender-2','receiver-2-A','sender-3','receiver-3-A','receiver-3-B',
               'receiver-3-W','sender-4','receiver-4-A','receiver-4-B','ready')

OPERATIONS={'limits','clock','counts','events','send','activate','reconnect','pause','resume','restart','metrics','expire','stop'}


def error_category(error):
    return (error.category if isinstance(error,HostError) else
            'host-pipe' if isinstance(error,BrokenPipeError) else
            'timeout' if isinstance(error,TimeoutError) else
            'value' if isinstance(error,ValueError) else
            'os' if isinstance(error,OSError) else
            'subprocess' if isinstance(error,subprocess.SubprocessError) else 'unexpected')


def failure_summary(output):
    result={'blocks':[], 'last_command':None, 'first_failed_command':None, 'error_class':'unavailable', 'startup_waiting_step':None, 'startup_cleanup_error_class':None, 'startup_waiting_name':None}
    try:
        row=json.loads((output/'failure.json').read_text())
        if set(row)=={'error_class'} and row['error_class'] in ERRORS:
            result.update(row)
    except (ValueError,KeyError,TypeError,OSError):
        pass
    try:
        row=json.loads((output/'startup.json').read_text())
        if set(row)=={'waiting_step'} and type(row['waiting_step']) is int and 1<=row['waiting_step']<=15:
            result['startup_waiting_step']=row['waiting_step']
            result['startup_waiting_name']=STARTUP_STEPS[row['waiting_step']-1]
    except (ValueError,KeyError,TypeError,OSError):
        pass
    try:
        row=json.loads((output/'startup-cleanup.json').read_text())
        if set(row)=={'error_class'} and row['error_class'] in ERRORS:
            result['startup_cleanup_error_class']=row['error_class']
    except (ValueError,KeyError,TypeError,OSError):
        pass
    for path in sorted(output.glob('block-*.json')):
        try:
            row=json.loads(path.read_text())
            validate_block(row,row['scenario'])
            from registry import scenario
            scenario(row['scenario'])
            result['blocks'].append({k:row[k] for k in ('scenario','scheduled','attempted','admitted','completed','expected','clock_valid','delivery_complete','failure')})
        except (ValueError,KeyError,TypeError,OSError,StopIteration):
            result['blocks'].append({'error':'invalid-block-receipt'})
    try:
        rows=(output/'commands.jsonl').read_text().splitlines()
        row=json.loads(rows[-1])
        def safe(row):
            return (set(row) in ({'operation','ok'},{'operation','ok','error_class'}) and
                    row['operation'] in OPERATIONS and type(row['ok']) is bool and
                    ('error_class' not in row or row['error_class'] in ERRORS))
        if safe(row):
            result['last_command']=row
        for line in rows:
            row=json.loads(line)
            if safe(row) and not row['ok']:
                result['first_failed_command']=row
                break
    except (ValueError,IndexError,KeyError,TypeError,OSError):
        pass
    return result
