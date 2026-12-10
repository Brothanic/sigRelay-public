"""Count-only per-adapter canary scan; an inventory assertion is not qualification.

Adapted from A0 r4 scan() / U6 residual tests. No compressed physical-page decoder.
No filenames, byte offsets, canaries or exception strings are emitted.
"""
import base64
from dataclasses import dataclass
import os
from pathlib import Path
import re
import stat
import time

CATEGORIES = {'data','history','snapshots','logs','temp-crash','sdk-edge','swap'}
ADAPTERS = {'reference','postgres','spacetimedb'}
ROLES = {'submitter','network','login','expired','public-control'}


@dataclass(frozen=True)
class Artifact:
    category: str
    root: Path


@dataclass(frozen=True)
class Inventory:
    adapter: str
    artifacts: tuple
    not_applicable: frozenset
    codecs_known: bool
    associations_checked: bool
    protection_checked: bool


def patterns(token):
    if not isinstance(token, bytes) or len(token) < 32 or len(token) > 256:
        raise ValueError('invalid synthetic canary')
    out = {'raw': token, 'hex-lower': token.hex().encode(),
           'hex-upper': token.hex().upper().encode(), 'base64': base64.b64encode(token)}
    # Embedded base64: drop incomplete triples for each possible start alignment.
    for phase in range(3):
        part = token[phase:]
        out['base64-phase-'+str(phase)] = base64.b64encode(part[:len(part)//3*3])
        out['base64url-phase-'+str(phase)] = base64.urlsafe_b64encode(part[:len(part)//3*3])
    out['base64url'] = base64.urlsafe_b64encode(token)
    # BSATN vectors/strings and PostgreSQL bytea retain contiguous payload bytes;
    # serialized length/type prefixes do not hide these needles.
    for offset in (0, 8, 16):
        out['fragment-'+str(offset)] = token[offset:offset+16]
    return out


def wal_payload(data):
    """8KiB WAL pages, standard 24B headers or 40B long headers (xlp_info bit 2).

    Do not assume every file starts at the beginning of a segment. This is a
    search view only, not a WAL parser/CRC/record reconstruction proof.
    """
    pages = []
    for offset in range(0, len(data), 8192):
        page = data[offset:offset+8192]
        if len(page) < 24:
            raise ValueError('incomplete WAL page')
        header = 40 if int.from_bytes(page[2:4], 'little') & 2 else 24
        if len(page) < header:
            raise ValueError('incomplete WAL header')
        pages.append(page[header:])
    return b''.join(pages)


def _forbidden(path):
    # Do not open .env*, credentials or private/memory directories, even in a
    # caller-supplied root. Missing coverage makes the outcome inconclusive.
    return any(p.startswith('.env') or p.lower() in
               {'.ssh','credentials','private','memory'} for p in path.parts)


def _open_beneath(root_fd, path, flags):
    """Walk only relative components from an already opened allowlisted root."""
    if path.is_absolute() or '..' in path.parts or _forbidden(path):
        raise ValueError('outside scan root')
    fd = os.dup(root_fd)
    try:
        for i, part in enumerate(path.parts):
            mode = flags if i == len(path.parts)-1 else os.O_RDONLY | os.O_DIRECTORY
            child = os.open(part, mode | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=fd)
            os.close(fd)
            fd = child
        return fd
    except BaseException:
        os.close(fd)
        raise


def _root_fd(root):
    # Roots are resolved exactly once by scan(). /private is macOS infrastructure;
    # other forbidden ancestors and all forbidden names below the root still fail.
    policy_parts = root.parts[2:] if root.parts[:2] == ('/', 'private') else root.parts[1:]
    if _forbidden(Path(*policy_parts)):
        raise ValueError('forbidden root')
    fd = os.open('/', os.O_RDONLY | os.O_DIRECTORY)
    try:
        parts = root.parts[1:]
        if parts and parts[0] == 'private':
            child = os.open('private', os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
            os.close(fd)
            fd = child
            parts = parts[1:]
        return _open_beneath(fd, Path(*parts), os.O_RDONLY | os.O_DIRECTORY)
    finally:
        os.close(fd)


def _files(root_fd, deadline, limit):
    pending, found = [Path('.')], []
    while pending:
        if time.monotonic() > deadline or len(found) + len(pending) > limit:
            raise ValueError('inventory bounds')
        path = pending.pop()
        fd = _open_beneath(root_fd, path, os.O_RDONLY | os.O_DIRECTORY)
        try:
            with os.scandir(fd) as entries:
                for entry in entries:
                    child = path / entry.name
                    if _forbidden(child):
                        raise ValueError('forbidden path')
                    mode = entry.stat(follow_symlinks=False).st_mode
                    if stat.S_ISDIR(mode):
                        pending.append(child)
                    elif stat.S_ISREG(mode):
                        found.append(child)
                    else:
                        raise ValueError('symlink or special file')
                    if len(found) + len(pending) > limit:
                        raise ValueError('inventory bounds')
        finally:
            os.close(fd)
    return found


def _read(root_fd, path, cap):
    fd = _open_beneath(root_fd, path, os.O_RDONLY)
    with os.fdopen(fd, 'rb') as f:
        before = os.fstat(f.fileno())
        if not stat.S_ISREG(before.st_mode) or before.st_size > cap:
            raise ValueError('unscannable file')
        data = f.read(cap+1)
        after = os.fstat(f.fileno())
        current_fd = _open_beneath(root_fd, path, os.O_RDONLY)
        try:
            current = os.fstat(current_fd)
        finally:
            os.close(current_fd)
    identity = lambda s: (s.st_dev, s.st_ino, s.st_size, s.st_mtime_ns, s.st_ctime_ns)
    if len(data) > cap or identity(before) != identity(after) or identity(after) != identity(current):
        raise ValueError('changed file')
    return data, (after.st_dev, after.st_ino)


def scan(inventory, tokens, phase, cap=256*1024*1024, max_files=10000, timeout_s=60):
    """Caller owns engine lifecycle and legitimate canary placement, never this tool.

    not_applicable must be justified in adapter review. Unknown codecs/swap or
    association coverage means INCONCLUSIVE even when no token was detected.
    Positive-control comparison is required separately for eligibility.
    """
    if (inventory.adapter not in ADAPTERS or phase not in ('positive','post-admission','post-expiry') or
            not tokens or set(tokens) - ROLES or len(set(tokens.values())) != len(tokens) or cap <= 0 or max_files <= 0 or not 0 < timeout_s <= 300):
        raise ValueError('invalid scan configuration')
    ps = {role: patterns(token) for role, token in tokens.items()}
    covered = {a.category for a in inventory.artifacts}
    gaps = (covered | set(inventory.not_applicable)) != CATEGORIES
    gaps |= bool(covered & set(inventory.not_applicable))
    gaps |= not (inventory.codecs_known and inventory.associations_checked and inventory.protection_checked)
    # Real durable engines cannot wave away their history/data/logs as N/A.
    gaps |= inventory.adapter != 'reference' and bool({'data','history','logs'} & inventory.not_applicable)
    hit_counts, files, total, errors, seen = {}, 0, 0, int(gaps), set()
    deadline = time.monotonic() + timeout_s
    # The resolved caller-supplied roots are the entire scan allowlist. Never
    # resolve a discovered child (which could escape through a symlink).
    roots = []
    for artifact in inventory.artifacts:
        try:
            root = Path(artifact.root)
            if not root.is_absolute() or '..' in root.parts or root.is_symlink():
                raise ValueError('invalid root')
            roots.append(root.resolve(strict=True))
        except (OSError, ValueError, RuntimeError):
            roots.append(None)
    for artifact, root in zip(inventory.artifacts, roots):
        if artifact.category not in CATEGORIES:
            errors += 1
            continue
        root_fd = None
        try:
            if root is None:
                raise ValueError('invalid root')
            root_fd = _root_fd(root)
            paths = _files(root_fd, deadline, max_files)
            for path in paths:
                if files >= max_files or time.monotonic() > deadline:
                    raise ValueError('scan bounds')
                data, key = _read(root_fd, path, cap)
                if key in seen:
                    raise ValueError('overlapping inventory')
                seen.add(key)
                files += 1
                total += len(data)
                streams = {'file':data}
                # Only normalize files that need it; retain only additional base64
                # hits, not duplicate raw/hex/fragments or unwrapped occurrences.
                if re.search(rb'[ \t\r\n]', data):
                    streams['base64-unwrapped'] = re.sub(rb'[ \t\r\n]', b'', data)
                if (inventory.adapter == 'postgres' and path.parent.name == 'pg_wal' and
                        re.fullmatch('[0-9A-F]{24}',path.name)):
                    streams['wal-deframed'] = wal_payload(data)
                for role, encs in ps.items():
                    for view, value in streams.items():
                        for encoding, needle in encs.items():
                            if view == 'base64-unwrapped' and not encoding.startswith('base64'):
                                continue
                            count = value.count(needle)
                            if view == 'base64-unwrapped':
                                count = max(0, count - data.count(needle))
                            if count:
                                key = (artifact.category,role,encoding,view)
                                hit_counts[key] = hit_counts.get(key,0) + count
            # Changes to directory membership cannot turn into a clean scan.
            if set(paths) != set(_files(root_fd, deadline, max_files)):
                raise ValueError('changed inventory')
        except (OSError, ValueError):
            errors += 1
        finally:
            if root_fd is not None:
                os.close(root_fd)
    hits = [dict(category=c,role=r,encoding=e,view=v,count=n)
            for (c,r,e,v),n in sorted(hit_counts.items())]
    forbidden = sum(h['count'] for h in hits if h['role'] != 'public-control')
    return dict(adapter=inventory.adapter, phase=phase,
                outcome='INCONCLUSIVE' if errors else 'DETECTED' if forbidden else 'CLEAR',
                files=files, bytes=total, errors=errors, hits=hits, roles=sorted(tokens),
                qualification=False)


def residual_gate(positive, final, roles):
    """Positive coverage and final zero at a declared phase; not a timing SLA."""
    if (positive['phase'] != 'positive' or final['phase'] not in ('post-admission','post-expiry') or
            positive['adapter'] != final['adapter'] or positive['errors'] or final['errors'] or
            not roles or set(roles)-ROLES or 'public-control' in roles or
            positive['roles'] != final['roles'] or not set(roles) <= set(final['roles'])):
        return 'INCONCLUSIVE'
    detected = {h['role'] for h in positive['hits'] if h['count'] > 0}
    if not set(roles) <= detected:
        return 'INCONCLUSIVE'
    if any(h['role'] != 'public-control' and h['count'] for h in final['hits']):
        return 'FAIL'
    return 'PASS'
