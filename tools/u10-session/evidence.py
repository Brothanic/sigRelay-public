"""Closed local-only U10 receipt; aggregates/fixed codes only, seven-day expiry."""
import datetime
import json
import math
import os
import re
from control import OUTCOMES, Failure

CLEANUP = {'install_settled', 'app_stopped', 'package_absent', 'process_absent', 'export_removed',
           'reverse_removed', 'peer_stopped', 'edge_stopped', 'cluster_stopped',
           'listener_closed', 'owned_files_removed'}
OWNED = {'install_attempted', 'reverse_created', 'reverse_uncertain', 'peer_started', 'edge_started', 'cluster_started'}
LOGIN_CODES = {'success', 'connect_tls', 'challenge_exchange', 'exporter',
               'proof_preparation', 'proof_submission', 'local_storage', 'ffi_decode',
               'no_native_host', 'account_busy', 'key_missing', 'native_panic_or_internal',
               'wrapper_error', 'budget_clock', 'budget_expired', 'challenge_validation'}

COUNTS = ('committed', 'duplicate', 'conflict', 'expired', 'rejected')


def aggregate(values):
    if len(values) != 5 or any(type(v) is not int or not 0 <= v <= 2**63-1 for v in values):
        raise Failure('protocol')
    n, minimum, median, p95, maximum = values
    if (not n and any(values)) or (n and not minimum <= median <= p95 <= maximum):
        raise Failure('protocol')
    return dict(zip(('n', 'min_ms', 'median_ms', 'p95_ms', 'max_ms'),
                    [n, *(v / 1000 if n else None for v in values[1:])]))


def side(values):
    if len(values) != 24:
        raise Failure('protocol')
    attempted, admitted, unknown = values[5:8]
    if attempted != admitted + unknown:
        raise Failure('protocol')
    return {'receive': dict(zip(COUNTS, values[:5])),
            'submit': dict(attempted=attempted, admitted=admitted, unknown_or_rejected=unknown,
                           timing=aggregate(values[8:13]), unknown_or_rejected_timing=aggregate(values[19:24])),
            'login': aggregate(values[13:18]), 'open_ms': values[18] / 1000 if values[18] else None}


def metrics(values):
    if len(values) != 57 or any(type(v) is not int or not 0 <= v <= 2**63-1 for v in values):
        raise Failure('protocol')
    if values[56] not in (0, 1):
        raise Failure('protocol')
    started, completed, timeout = values[:3]
    if not 0 <= completed <= started <= 23 or timeout > started - completed or values[3] != max(0, completed-3):
        raise Failure('protocol')
    return dict(rounds_started=started, rounds_completed=completed, rounds_timeout=timeout,
                warmup_rounds=3, timed_rounds=20, poll_interval_ms=100, bucket_bytes=256,
                round_trip=aggregate(values[3:8]), mac=side(values[8:32]),
                phone=side(values[32:56]) if values[56] == 1 else None,
                resources='not_measured')


def new():
    now = datetime.datetime.now(datetime.timezone.utc)
    return dict(schema=3, transport='usb', coverage='PROTO synthetic registration; no enrollment, Genesis, generation-1 binding, grants, background or subscription; all profile APKs debuggable: adb host controls app',
                outcome='io', launch_outcome='not_started', oem_update_seen=False, oem_relaunches=0, reverse_listener_scope='unknown', reverse_endpoint_kind='android_abstract', reverse_endpoint_check='not_checked', reverse_peer_check='not_checked', wlan_address='unknown', vpn_tunnel='unknown',
                non_loopback_network='unknown', reverse_network_path='unknown', link_data='unknown', interface_classes=[], network_overrides=[],
                verifier_verify_adb_installs=None, install_verification='not_checked', install_outcome=None, round_requests=0, cleanup={k: True for k in CLEANUP}, owned={k: False for k in OWNED}, steps=[],
                model=None, android=None, openssl_version=None, source_commit=None, apk_sha384=None,
                config_sha384=None, metrics=None, lifecycle={}, login_diagnostics=[],
                diagnostics_expire_at=(now + datetime.timedelta(days=7)).replace(hour=0, minute=0, second=0, microsecond=0).isoformat())


def record_login(row, answer):
    # Operator transcription only; never retain free text, timestamps or device UI.
    if not answer.startswith(b'login '):
        return None
    code = bytes(answer[6:])
    if code not in {v.encode('ascii') for v in LOGIN_CODES}:
        return 'invalid'
    if len(row['login_diagnostics']) >= 32:
        return 'full'
    row['login_diagnostics'].append(code.decode('ascii'))
    return 'recorded'


def validate(row):
    if set(row) != set(new()) or row['schema'] != 3 or row['transport'] != 'usb':
        raise Failure('protocol')
    if (type(row['login_diagnostics']) is not list or len(row['login_diagnostics']) > 32 or
            any(type(v) is not str or v not in LOGIN_CODES for v in row['login_diagnostics'])):
        raise Failure('protocol')
    for key, allowed in [('reverse_listener_scope', {'loopback', 'all_interfaces', 'no_ip_listener', 'unknown'}),
                         ('reverse_endpoint_kind', {'tcp', 'android_abstract'}),
                         ('reverse_endpoint_check', {'not_checked', 'verified', 'failed', 'unknown'}),
                         ('reverse_peer_check', {'not_checked', 'expected_adbd', 'rejected', 'unknown'}),
                         ('link_data', {'available', 'unknown'}),
                         ('wlan_address', {'present', 'absent', 'unknown'}), ('vpn_tunnel', {'up', 'down', 'unknown'}),
                         ('non_loopback_network', {'present', 'absent', 'unknown'}),
                         ('reverse_network_path', {'present', 'absent', 'unknown'}),
                         ('verifier_verify_adb_installs', {None, 'off', 'on', 'default'}),
                         ('install_verification', {'not_checked', 'detected', 'not_detected', 'unknown'})]:
        if row[key] not in allowed:
            raise Failure('protocol')
    if row['reverse_peer_check'] != 'not_checked':
        raise Failure('protocol')
    if row['reverse_endpoint_kind'] == 'android_abstract':
        verified = row['reverse_endpoint_check'] == 'verified' and row['reverse_listener_scope'] == 'no_ip_listener'
        if (row['reverse_listener_scope'] not in {'no_ip_listener', 'unknown'} or
                (row['reverse_endpoint_check'] == 'verified') != verified or
                row['reverse_network_path'] != ('absent' if verified else 'unknown') or row['network_overrides']):
            raise Failure('protocol')
    elif row['reverse_listener_scope'] == 'no_ip_listener' or row['reverse_endpoint_check'] != 'not_checked':
        raise Failure('protocol')
    if row['launch_outcome'] not in {'not_started', 'complete', 'oem_package_update', 'oem_package_update_recovered', 'launch_timeout', 'app_not_resumed'} or type(row['oem_update_seen']) is not bool or type(row['oem_relaunches']) is not int or not 0 <= row['oem_relaunches'] <= 3:
        raise Failure('protocol')
    if (not isinstance(row['interface_classes'], list) or any(v not in {'wlan', 'vpn', 'mobile', 'wifi_calling', 'other'} for v in row['interface_classes']) or
            not isinstance(row['network_overrides'], list) or any(v not in {'accept_network_exposure', 'accept_unknown_network_state'} for v in row['network_overrides']) or
            (row['install_outcome'] is not None and row['install_outcome'] not in OUTCOMES)):
        raise Failure('protocol')
    if type(row['round_requests']) is not int or not 0 <= row['round_requests'] <= 23:
        raise Failure('protocol')
    if row['coverage'] != new()['coverage'] or row['outcome'] not in OUTCOMES:
        raise Failure('protocol')
    if set(row['owned']) != OWNED or any(type(v) is not bool for v in row['owned'].values()):
        raise Failure('protocol')
    if set(row['cleanup']) != CLEANUP or any(type(v) is not bool for v in row['cleanup'].values()):
        raise Failure('protocol')
    if any(v not in {'create', 'login', 'lifecycle', 'manual', 'workload', 'build_approved'} for v in row['steps']):
        raise Failure('protocol')
    for key in ('model', 'android'):
        if row[key] is not None and not re.fullmatch(r'[A-Za-z0-9 ._()-]{1,160}', row[key]):
            raise Failure('protocol')
    if row['openssl_version'] is not None and not re.fullmatch(r'[A-Za-z0-9 ._():+-]{1,160}', row['openssl_version']):
        raise Failure('protocol')
    for key, size in [('source_commit', 40), ('apk_sha384', 96), ('config_sha384', 96)]:
        if row[key] is not None and not re.fullmatch('[0-9a-f]{%d}' % size, row[key]):
            raise Failure('protocol')
    expiry = datetime.datetime.fromisoformat(row['diagnostics_expire_at'])
    if expiry.tzinfo is None or expiry > datetime.datetime.now(datetime.timezone.utc)+datetime.timedelta(days=7, seconds=1):
        raise Failure('protocol')
    if not isinstance(row['lifecycle'], dict) or not set(row['lifecycle']) <= {'initial', 'reopen', 'force_stop', 'same_apk'}:
        raise Failure('protocol')
    for value in row['lifecycle'].values():
        validate_metrics(value)
    if row['metrics'] is not None:
        # Compare against reconstruction from the closed, numeric protocol shape.
        validate_metrics(row['metrics'])
    return row


def validate_metrics(m):
    expected = metrics([0]*57)
    def shape(value, pattern):
        if isinstance(pattern, dict):
            if not isinstance(value, dict) or set(value) != set(pattern):
                raise Failure('protocol')
            for k in pattern:
                shape(value[k], pattern[k])
        elif pattern is None:
            if value is not None and (type(value) not in (int, float) or not math.isfinite(value) or value < 0):
                raise Failure('protocol')
        elif isinstance(pattern, (int, float)):
            if type(value) not in (int, float) or not math.isfinite(value) or value < 0:
                raise Failure('protocol')
        elif value != pattern:
            raise Failure('protocol')
    phone = m.get('phone') if isinstance(m, dict) else None
    if phone is not None:
        expected['phone'] = side([0]*24)
    shape(m, expected)


def write(path, row):
    data = json.dumps(validate(row), allow_nan=False, indent=2) + '\n'
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), 'w') as f:
        f.write(data)
