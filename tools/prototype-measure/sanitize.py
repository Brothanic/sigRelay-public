"""INV-6/7: strict output schema, no free-form strings or raw state in evidence."""
import json
import math
from registry import load, digest

COUNTS = {'scheduled','attempted','admitted','rejected','try_later','stale_refresh','admission_unknown','unattempted','eligible','completed','on_time',
          'timeout','late','missing','uncalibrated','duplicates','conflicts'}


def number(value, nullable=False):
    if nullable and value is None:
        return None
    if type(value) not in (int, float) or not math.isfinite(value) or not 0 <= value <= 1e15:
        raise ValueError('invalid report number')
    return value


def exact(row, fields):
    if not isinstance(row, dict) or set(row) != set(fields):
        raise ValueError('invalid report schema')


def sanitize(report):
    exact(report, {'schema','mode','adapter','scenario','registry_sha384','duration_s',
                   'receiver_count','clock_valid','clock_error_ms','counts','groups','listener_closed',
                   'metrics_unavailable','failure'})
    if (type(report['schema']) is not int or report['schema'] != 1 or report['mode'] != 'smoke' or report['adapter'] != 'reference' or
            report['scenario'] not in {s['id'] for s in load()['scenarios']} or
            report['registry_sha384'] != digest() or
            report['failure'] not in ('none','transport','native','closure') or
            type(report['clock_valid']) is not bool or type(report['listener_closed']) is not bool or
            report['metrics_unavailable'] != ['tls-login','durability','render','resources','three-devices']):
        raise ValueError('invalid report vocabulary')
    for key in ('duration_s','receiver_count','clock_error_ms'):
        number(report[key])
    validate_counts(report['counts'])
    if type(report['groups']) is not list or len(report['groups']) > 100:
        raise ValueError('invalid report groups')
    for group in report['groups']:
        exact(group, {'kind','bucket','direction','receiver','counts'})
        if (group['kind'] not in ('ordinary','update') or group['bucket'] not in (256,1024,4096,8192,16384)
                or group['direction'] not in ('A-B','B-A','M-Y') or group['receiver'] not in ('A','B','W','M','R')):
            raise ValueError('invalid report vocabulary')
        validate_counts(group['counts'])
    # Round-trip to sever references; NaN never serializes as valid evidence.
    return json.loads(json.dumps(report, allow_nan=False))


def validate_counts(counts, unmeasured=False):
    exact(counts, COUNTS | {'completed_only'})
    for key in COUNTS:
        if unmeasured and key in ('duplicates','conflicts'):
            if counts[key] is not None:
                raise ValueError('receive outcome not measured')
            continue
        if type(counts[key]) is not int:
            raise ValueError('invalid count')
        number(counts[key])
    p = counts['completed_only']
    exact(p, {'n','p50_ms','p95_ms','p99_ms'})
    if p['n'] + counts['uncalibrated'] != counts['completed'] or type(p['n']) is not int:
        raise ValueError('invalid percentile denominator')
    for key in ('p50_ms','p95_ms','p99_ms'):
        number(p[key], nullable=True)
    if p['n'] < 100 and p['p99_ms'] is not None:
        raise ValueError('sparse p99 forbidden')
    if not (counts['admitted'] <= counts['attempted'] <= counts['scheduled'] and
            counts['completed'] <= counts['eligible'] and
            counts['admitted'] + counts['rejected'] + counts['try_later'] + counts['stale_refresh'] + counts['admission_unknown'] == counts['attempted'] and
            counts['unattempted'] + counts['attempted'] == counts['scheduled'] and
            counts['timeout'] + counts['on_time'] == counts['eligible'] and
            counts['late'] + counts['on_time'] + counts['uncalibrated'] == counts['completed'] and
            counts['missing'] + counts['completed'] == counts['eligible']):
        raise ValueError('invalid denominators')
