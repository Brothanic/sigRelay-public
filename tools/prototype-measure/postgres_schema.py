"""Strict retained schema for the hardened development smoke only."""
import json
from registry import digest, scenario
from sanitize import exact, number, validate_counts
from scanner import CATEGORIES, ROLES

RESOURCE = {'cpu_s','rss_kib','disk_logical_bytes','disk_allocated_bytes','sampling_overhead_ms',
            'client_cpu_s','client_rss_kib','edge_cpu_s','edge_rss_kib','engine_cpu_s','engine_rss_kib'}
UNAVAILABLE = ['render','energy','tls-wire-bytes','physical-expiry-deadline',
               'category-scan-attribution','association-qualification']


def validate_scan(row, phase):
    exact(row, {'adapter','phase','outcome','files','bytes','errors','hits','roles','qualification'})
    if (row['adapter'] != 'postgres' or row['phase'] != phase or
            row['outcome'] not in ('CLEAR','DETECTED','INCONCLUSIVE') or
            row['roles'] != ['expired'] or row['qualification'] is not False):
        raise ValueError('scan vocabulary')
    for key in ('files','bytes','errors'):
        number(row[key])
    if not isinstance(row['hits'],list) or len(row['hits']) > 200:
        raise ValueError('scan bound')
    for hit in row['hits']:
        exact(hit,{'category','role','encoding','view','count'})
        if (hit['category'] not in CATEGORIES or hit['role'] not in ROLES or
                hit['encoding'] not in ({'raw','hex-lower','hex-upper','base64','base64url'} |
                    {'base64-phase-'+str(i) for i in range(3)} |
                    {'base64url-phase-'+str(i) for i in range(3)} |
                    {'fragment-'+str(i) for i in (0,8,16)}) or
                hit['view'] not in ('file','base64-unwrapped','wal-deframed')):
            raise ValueError('scan vocabulary')
        number(hit['count'])


def sanitize(report):
    exact(report, {'listener_closed','schema','mode','adapter','registry_sha384','qualification','ordinary','stream',
                   'reconnect_requested','after_reconnect','injected_expiry_empty','admission_scan',
                   'expiry_scan','resources_before','resources_after','unavailable','lifecycle','outage','restart','counters','resources_periodic'})
    if (report['schema'] != 1 or report['mode'] != 'smoke' or report['adapter'] not in ('postgres','reference') or
            report['registry_sha384'] != digest() or report['qualification'] != {'postgres':'hardened-cabf6c7-development-smoke','reference':'reference-selfcheck'}[report['adapter']] or
            report['unavailable'] != UNAVAILABLE):
        raise ValueError('report vocabulary')
    for key in ('listener_closed','reconnect_requested','injected_expiry_empty'):
        if type(report[key]) is not bool:
            raise ValueError('report boolean')
    for key, scenario in [('ordinary','ordinary-baseline'),('stream','stream-normal'),('after_reconnect','ordinary-baseline'),('outage','reconnect'),('restart','stop-restart')]:
        row=report[key]
        validate_block(row,scenario)
    exact(report['counters'],{'sent','received','attempts','connected','closed','commits','commit_us','encrypt_n','encrypt_us','decrypt_n','decrypt_us'})
    for value in report['counters'].values():
        number(value)
    exact(report['resources_periodic'],{'interval_s','samples','unavailable','sampled_peak_rss_kib','overhead_ms'})
    for key,value in report['resources_periodic'].items():
        number(value,nullable=(key=='sampled_peak_rss_kib'))
    if len(report['lifecycle'])!=16:
        raise ValueError('incomplete lifecycle schema')
    for row in report['lifecycle']:
        validate_lifecycle(row)
    identities={(r['scenario'],r['state'],r['phase'],r['receiver']) for r in report['lifecycle']}
    expected={('reconnect','outage','post-resume',r) for r in ('A','B','W')}
    expected |= {('stop-restart',state,'post-resume',r) for state in ('suspension','os-death','force-stop') for r in ('A','B','W')}
    expected |= {('background-60',state,phase,r) for r,state in [('A','home'),('B','locked')] for phase in ('pre-resume','post-resume')}
    if identities!=expected:
        raise ValueError('incomplete lifecycle phases')
    for key in ('resources_before','resources_after'):
        exact(report[key], RESOURCE)
        for name,value in report[key].items():
            number(value,nullable=(report['adapter']=='reference' and name.startswith('engine_')))
    if report['adapter']=='postgres':
        validate_scan(report['admission_scan'],'post-admission')
        validate_scan(report['expiry_scan'],'post-expiry')
    elif report['admission_scan'] is not None or report['expiry_scan'] is not None:
        raise ValueError('reference has no engine scan')
    return json.loads(json.dumps(report,allow_nan=False))


def validate_block(row,scenario):
    exact(row,{'groups','fanout','duration_s','pacing_lag_sum_ms','pacing_lag_max_ms','failure','scenario','scheduled','attempted','admitted','expected','completed','clock_valid',
               'clock_error_ms','counts','submit_total_ms','submit_n','delivery_complete'})
    if row['failure'] not in ('none','transport'):
        raise ValueError('block failure vocabulary')
    if row['scenario'] != scenario or any(type(row[k]) is not bool for k in ('clock_valid','delivery_complete')):
        raise ValueError('block vocabulary')
    for key2 in ('duration_s','pacing_lag_sum_ms','pacing_lag_max_ms','scheduled','attempted','admitted','clock_error_ms','submit_total_ms','submit_n'):
        number(row[key2])
    for key2 in ('expected','completed'):
        if type(row[key2]) is not list or len(row[key2]) != 12:
            raise ValueError('receiver bound')
        for value in row[key2]:
            number(value)
    validate_counts(row['counts'], unmeasured=True)
    if row['counts']['scheduled'] != row['scheduled']:
        raise ValueError('block denominator')

    if not isinstance(row['groups'],list) or len(row['groups'])>200:
        raise ValueError('group bound')
    for group in row['groups']:
        exact(group,{'kind','bucket','direction','receiver','counts'})
        if (group['kind'] not in ('ordinary','update') or group['bucket'] not in (256,1024,4096,8192,16384)
                or group['direction'] not in ('A-B','B-A','M-Y','X-P') or group['receiver'] not in ('A','B','W')):
            raise ValueError('group vocabulary')
        validate_counts(group['counts'], unmeasured=True)
    if row['fanout'] is not None:
        f=row['fanout']
        exact(f,{'admitted','all_completed','missing','timeout','completed_only'})
        for k in ('admitted','all_completed','missing','timeout'):
            number(f[k])
        exact(f['completed_only'],{'n','p50_ms','p95_ms','p99_ms'})
        for k,v in f['completed_only'].items():
            number(v,nullable=(k!='n'))
        if (f['all_completed']+f['missing']!=f['admitted'] or f['completed_only']['n']!=f['all_completed'] or
                (f['completed_only']['n']<100 and f['completed_only']['p99_ms'] is not None)):
            raise ValueError('fanout denominator')


def validate_lifecycle(row):
    exact(row,{'scenario','repeat','simulation','phase','state','receiver','counts','duration_s','rate_hz','clock_valid','clock_error_ms'})
    if (row['scenario'] not in ('reconnect','stop-restart','background-60','background-300','background-900') or row['repeat'] not in range(scenario(row['scenario'])['repeats']) or
            row['simulation'] is not True or row['phase'] not in ('pre-resume','post-resume') or
            row['state'] not in ('outage','suspension','os-death','force-stop','home','locked') or row['receiver'] not in ('A','B','W')):
        raise ValueError('lifecycle vocabulary')
    if row['duration_s']!=2 or row['rate_hz']!=1 or type(row['clock_valid']) is not bool:
        raise ValueError('lifecycle smoke scope')
    number(row['clock_error_ms'])
    validate_counts(row['counts'], unmeasured=True)
