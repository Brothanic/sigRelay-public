"""Read-only phone exposure classification. Raw addresses/names never leave helpers."""
import ipaddress
import re

STATES = {'present', 'absent', 'unknown'}
TCP_TABLE_CAP = 256 * 1024
UNIX_TABLE_CAP = 2 * 1024 * 1024
SCOPES = {'loopback', 'all_interfaces', 'unknown'}
TUNNEL = re.compile(r'(?:tun|tap|tailscale|vpn|wg|ppp|ipsec|vti)[A-Za-z0-9_.-]*')


def _proc_address(encoded):
    """Pinned Android ABI: proc addresses are little-endian 32-bit words."""
    raw = bytes.fromhex(encoded)
    return ipaddress.ip_address(b''.join(raw[n:n+4][::-1] for n in range(0, len(raw), 4)))


def _is_loopback(address):
    return address.is_loopback or (address.version == 6 and address.ipv4_mapped is not None
                                   and address.ipv4_mapped.is_loopback)


def listener_scope(port, tcp, tcp6):
    """Linux proc addresses use little-endian 32-bit words on the pinned Android ABI."""
    found, uncertain = [], False
    for raw, width in ((tcp, 8), (tcp6, 32)):
        if raw is None:
            uncertain = True
            continue
        try:
            lines = raw.decode('ascii').splitlines()
            head = lines[0].split()
            if head[:2] != ['sl', 'local_address'] or head[2] not in ('rem_address', 'remote_address') or head[3] != 'st':
                raise ValueError()
            for line in lines[1:]:
                if not line.strip():
                    continue
                fields = line.split()
                if len(fields) < 4 or not re.fullmatch(r'[0-9]+:', fields[0]):
                    raise ValueError()
                match = re.fullmatch(r'([0-9A-Fa-f]{%d}):([0-9A-Fa-f]{4})' % width, fields[1])
                if not match or not re.fullmatch(r'[0-9A-Fa-f]{2}', fields[3]):
                    raise ValueError()
                if int(match[2], 16) != port or int(fields[3], 16) != 10:
                    continue
                address = _proc_address(match[1])
                if address.is_unspecified:
                    found.append('all_interfaces')
                elif _is_loopback(address):
                    found.append('loopback')
                else:
                    uncertain = True
        except (ValueError, IndexError, UnicodeError):
            uncertain = True
    if 'all_interfaces' in found:
        return 'all_interfaces'
    if found and not uncertain:
        return 'loopback'
    return 'unknown'


def network_state(addresses, links):
    """Fail closed on empty/unrecognized queries; cellular/USB IP paths count too."""
    unknown = dict(wlan_address='unknown', vpn_tunnel='unknown', non_loopback_network='unknown', interface_classes=[], link_data='unknown')
    if addresses is None:
        return unknown
    try:
        interfaces = {}
        for line in links.decode('ascii').splitlines() if links is not None else []:
            match = re.fullmatch(r'\s*[0-9]+: ([A-Za-z0-9_.:@-]+): <([A-Z0-9_,]*)>.*', line)
            if not match:
                raise ValueError()
            name = match[1].split('@')[0]
            if name in interfaces:
                raise ValueError()
            interfaces[name] = set(match[2].split(','))
        if links is not None and ('lo' not in interfaces or 'LOOPBACK' not in interfaces['lo']):
            raise ValueError()
        loopback_seen = wlan = network = False
        classes = set()
        for line in addresses.decode('ascii').splitlines():
            fields = line.split()
            if len(fields) < 4 or not re.fullmatch(r'[0-9]+:', fields[0]) or fields[2] not in ('inet', 'inet6'):
                raise ValueError()
            name = fields[1].rstrip(':').split('@')[0]
            if not re.fullmatch(r'[A-Za-z0-9_.:-]+', name) or (links is not None and name not in interfaces):
                raise ValueError()
            address = ipaddress.ip_interface(fields[3]).ip
            if address.is_loopback:
                loopback_seen = True
            elif not name.startswith('dummy') and not address.is_link_local and not address.is_unspecified:
                if 'scope' not in fields or fields[fields.index('scope')+1] != 'global':
                    raise ValueError()
                kind = ('wlan' if name.startswith(('wlan', 'wifi')) else
                        'vpn' if TUNNEL.fullmatch(name) or 'POINTOPOINT' in interfaces.get(name, set()) else
                        'mobile' if name.startswith('rmnet') else
                        'wifi_calling' if name.startswith('epdg') else 'other')
                classes.add(kind)
                network = True
                wlan |= kind == 'wlan'
        if not loopback_seen:
            raise ValueError()
        vpn = 'vpn' in classes
        return dict(wlan_address='present' if wlan else 'absent', vpn_tunnel='up' if vpn else 'down',
                    non_loopback_network='present' if network else 'absent', interface_classes=sorted(classes),
                    link_data='available' if links is not None else 'unknown')
    except (ValueError, IndexError, UnicodeError):
        return unknown


def reverse_path(scope, network):
    if scope == 'loopback' or network == 'absent':
        return 'absent'
    if scope == 'all_interfaces' and network == 'present':
        return 'present'
    return 'unknown'


def foreground_activity(raw):
    """Return only a fixed classification, preferring explicit top-resumed rows."""
    if raw is None:
        return 'unknown'
    top, resumed = [], []
    verifiers = {'com.android.vending', 'com.android.packageinstaller',
                 'com.google.android.packageinstaller', 'com.samsung.android.packageinstaller',
                 'com.android.packageverifier', 'com.google.android.packageverifier', 'com.google.android.gms'}
    for line in raw.decode('utf-8', errors='replace').splitlines():
        marker = re.match(r'\s*(topResumedActivity|mResumedActivity|ResumedActivity)\s*[:=]', line)
        if not marker:
            continue
        component = re.search(r'([A-Za-z][A-Za-z0-9_.]*)/([A-Za-z0-9_.$]+)', line)
        if not component:
            continue
        package, activity = component.groups()
        user = re.search(r'\bu([0-9]+)\b', line)
        if user and user[1] != '0':
            value = 'other'
        elif package in verifiers or package.endswith('.packageverifier'):
            value = 'install_verifier'
        elif package == 'com.android.systemui' and activity.endswith('.PackageUpdateActivity'):
            value = 'package_update'
        elif package == 'dev.sigrelay.sigrelay_memory' and activity.endswith('.MainActivity'):
            value = 'app'
        else:
            value = 'other'
        (top if marker[1] == 'topResumedActivity' else resumed).append(value)
    values = top or resumed
    for priority in ('install_verifier', 'package_update', 'other', 'app'):
        if priority in values:
            return priority
    return 'unknown'


def verification_prompt(raw):
    value = foreground_activity(raw)
    return 'detected' if value == 'install_verifier' else 'unknown' if value == 'unknown' else 'not_detected'


def socket_snapshot(tcp, tcp6, unix):
    """Bounded strict proc snapshot, retained in memory only; None means unknown."""
    try:
        listeners = set()
        for raw, width in ((tcp, 8), (tcp6, 32)):
            if raw is None or len(raw) > TCP_TABLE_CAP:
                return None
            lines = raw.decode('ascii').splitlines()
            if lines[0].split()[:2] != ['sl', 'local_address']:
                return None
            for line in lines[1:]:
                if not line.strip():
                    continue
                f = line.split()
                if (len(f) < 8 or not re.fullmatch(r'[0-9]+:', f[0]) or
                        not re.fullmatch(r'[0-9A-Fa-f]{%d}:[0-9A-Fa-f]{4}' % width, f[1]) or
                        not re.fullmatch(r'[0-9A-Fa-f]{2}', f[3]) or not re.fullmatch(r'[0-9]{1,10}', f[7]) or int(f[7]) > 2**32-1):
                    return None
                if f[3].upper() == '0A':
                    listeners.add((width, f[1].upper(), int(f[7])))
        if unix is None or len(unix) > UNIX_TABLE_CAP:
            return None
        lines = unix.decode('ascii').splitlines()
        if lines[0].split() != ['Num', 'RefCount', 'Protocol', 'Flags', 'Type', 'St', 'Inode', 'Path']:
            return None
        sockets = {}
        for line in lines[1:]:
            f = line.split()
            if (len(f) < 7 or not re.fullmatch(r'[0-9a-fA-F]+:', f[0]) or
                    any(not re.fullmatch(r'[0-9a-fA-F]+', v) for v in f[1:6]) or not f[6].isdigit()):
                return None
            if len(f) >= 8:
                sockets.setdefault(' '.join(f[7:]), []).append((int(f[3], 16), int(f[4], 16), int(f[5], 16)))
        return listeners, sockets
    except (UnicodeError, IndexError, ValueError):
        return None


def abstract_check(name, port, before, after, *, first=True, app_uid=None):
    if before is None or after is None:
        return 'unknown'
    old_ip, old_unix = before
    new_ip, new_unix = after
    key = '@' + name
    # First check binds creation to the pre-reverse IP baseline. Every check
    # rejects non-loopback app listeners, including ones already in the baseline.
    entries = new_unix.get(key, [])
    if (key in old_unix or entries.count((0x10000, 1, 1)) != 1 or
            any(row not in {(0x10000, 1, 1), (0, 1, 3)} for row in entries)):
        return 'failed'
    if any(int(address.rsplit(':', 1)[1], 16) == port for _, address, _ in new_ip):
        return 'failed'
    if type(app_uid) is not int:
        return 'unknown'
    try:
        if any(uid == app_uid and not _is_loopback(_proc_address(address.rsplit(':', 1)[0]))
               for _, address, uid in new_ip):
            return 'failed'
    except ValueError:
        return 'unknown'
    return 'verified' if not first or old_ip == new_ip else 'unknown'
