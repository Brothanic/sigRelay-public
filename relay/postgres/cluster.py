"""Bounded, private test cluster lifecycle; no ambient credential configuration."""
from contextlib import contextmanager
import fcntl
import getpass
import hashlib
import json
import os
from pathlib import Path
import resource
import secrets
import select
import re
import socket
import subprocess
import sys
import shutil

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import build
from build import prefix

CACHE = build.STATE.parent


def environment(folder):
    return {'PATH': str(prefix() / 'bin') + ':/usr/bin:/bin', 'HOME': str(folder),
            'TMPDIR': str(folder), 'LC_ALL': 'C', 'PGCONNECT_TIMEOUT': '5'}


# Only fixed lifecycle phrases are emitted, never arbitrary log lines, SQL, paths or payloads.
LIFECYCLE_PHRASES = (
    'could not bind', 'Address already in use', 'Permission denied', 'No space left on device',
    'could not create any TCP/IP sockets', 'could not create lock file', 'could not open lock file',
    'could not create', 'could not open', 'could not access',
    'database system was interrupted', 'database system is ready to accept connections',
    'database system is shut down', 'invalid value for parameter', 'unrecognized configuration parameter',
    'could not start server', 'stopped waiting', 'server started', 'server stopped',
    'server did not start in time', 'server does not shut down', 'syntax error', 'out of memory',
)

# Variable paths and PIDs are matched but never emitted.
LIFECYCLE_PATTERNS = (
    (re.compile(r'lock file "[^"\n]+" already exists'), 'lock file already exists'),
    (re.compile(r'Is another postmaster \(PID [0-9]+\) (?:running in data directory|using socket file) "'), 'another postmaster running'),
)
CLEANUP_PHRASES = ('PostgreSQL listener still accepts connections', 'PostgreSQL listener refusal unconfirmed',
                   'PostgreSQL startup still unconfirmed', 'PostgreSQL shutdown unconfirmed')


def lifecycle_tail(data):
    """A bounded, allowlisted projection of the last log lines; unknown content stays private."""
    lines = data[-8192:].decode('utf-8', errors='replace').splitlines()[-20:]
    labels = [phrase for line in lines for phrase in LIFECYCLE_PHRASES if phrase in line]
    labels += [label for line in lines for pattern, label in LIFECYCLE_PATTERNS if pattern.search(line)]
    return '; '.join(labels) or 'no recognized lifecycle message'


def lifecycle_failure(args, folder, result, timed_out=False):
    stage = Path(args[0]).name
    stage = stage if stage in {'initdb', 'pg_ctl'} else 'unknown'
    status = 'command timeout' if timed_out else 'exit %d' % result.returncode
    message = 'PostgreSQL lifecycle command failed: %s (%s)' % (stage, status)
    if stage == 'pg_ctl':
        output = result.stdout + result.stderr
        message += '\npg_ctl tail: ' + lifecycle_tail(output)
        try:
            with (folder / 'server.log').open('rb') as log:
                log.seek(0, 2)
                log.seek(max(0, log.tell() - 8192))
                message += '\npostmaster tail: ' + lifecycle_tail(log.read(8192))
        except OSError:
            message += '\npostmaster tail: unavailable'
    return RuntimeError(message)


class IdentityMismatch(Exception):
    """The server answering a supervisor connection is not this cluster's own (C8-ASTRA-R3-01)."""


def _scoped_start(folder, scope, timeout, options=()):
    """Start through the gate's lease supervisor, preserving the fixture's environment."""
    # PostgreSQL must report the supplied data_directory even on a restart
    # through a symlink. Make it absolute without dereferencing the alias.
    data = (folder / 'data').absolute()
    cmd = [sys.executable, '-B', str(ROOT / 'scripts/lib/pgscope.py'), scope,
           str((prefix() / 'bin/postgres').resolve()), str(data), *options]
    # Send the postmaster environment through a pipe so a protected Python
    # launcher on macOS cannot strip the interposer's DYLD settings.
    env = {'LC_ALL': 'C'}
    if (folder / 'postmaster.lease').exists():
        env['SIGRELAY_PG_DIRECTORY_LEASE'] = '1'
    supervisor = subprocess.Popen(cmd, cwd=folder, env=env, start_new_session=True,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    with supervisor.stdin, supervisor.stdout:
        supervisor.stdin.write(json.dumps(environment(folder)).encode())
        supervisor.stdin.close()
        if not select.select([supervisor.stdout], [], [], timeout)[0]:
            raise subprocess.TimeoutExpired(cmd, timeout)
        status = supervisor.stdout.readline().strip()
    supervisor.poll()
    if status == b'ready':
        return subprocess.CompletedProcess(cmd, 0, b'server started', b'')
    message = status if status == b'server did not start in time' else b'could not start server'
    return subprocess.CompletedProcess(cmd, 1, b'', message)


class PostmasterExited(RuntimeError):
    """pg_ctl confirmed its own child exited during startup."""


def run(args, folder, timeout=30):
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    scope = os.environ.get('SIGRELAY_TEST_PG_SCOPE')
    try:
        executable = Path(args[0])
        starting = executable.name == 'pg_ctl' and args[-1] == 'start'
        if scope and starting and executable.is_absolute() and executable == prefix() / 'bin/pg_ctl':
            result = _scoped_start(folder, scope, timeout)
        else:
            pending = folder / 'unscoped-start' if starting and OWNED_CLUSTER.fullmatch(folder.name) else None
            if pending:
                (folder / 'refused.json').unlink(missing_ok=True)
                pending.touch()
            result = subprocess.run([str(a) for a in args], env=environment(folder),
                                    cwd=folder, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                    timeout=timeout, check=False)
            if pending:
                # PostgreSQL's POSTMASTER_FAILED branch confirms the child
                # exited. A watchdog or STILL_STARTING result leaves it unknown.
                if (result.returncode == 1
                        and result.stderr.endswith(b'pg_ctl: could not start server\nExamine the log output.\n')
                        and not postmaster_live(folder)):
                    pending.unlink()
                    raise PostmasterExited(str(lifecycle_failure(args, folder, result)))
                if not result.returncode:
                    pending.unlink()
    except subprocess.TimeoutExpired as error:
        result = subprocess.CompletedProcess(args, -1, error.stdout or b'', error.stderr or b'')
        raise lifecycle_failure(args, folder, result, timed_out=True) from None
    if result.returncode:
        # Only `_session`'s identity guard emits this fixed marker (C8-ASTRA-R3-01); `run` keeps its signature.
        if IDENTITY_GUARD_MARKER in result.stderr:
            raise IdentityMismatch()
        raise lifecycle_failure(args, folder, result)
    return result.stdout.decode().strip()


# Naming records the fixture owner and the launcher before the directory can be discovered.
# The socket path is derived, never followed from mutable test metadata.
OWNED_CLUSTER = re.compile(r'pg-([1-9][0-9]*)-([1-9][0-9]*)-([a-f0-9]{16})')
SOCKET_ROOT = Path('/tmp')


def socket_dir(folder):
    return SOCKET_ROOT / ('srpg-' + folder.name[3:])


def live(pid):
    if not 0 < pid <= 2**31 - 1:
        return True
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        pass
    return True  # A reused PID conservatively delays cleanup.


def postmaster_live(folder):
    try:
        with (folder / 'data/postmaster.pid').open('rb') as pidfile:
            return live(abs(int(pidfile.readline(32))))
    except FileNotFoundError:
        return False
    except (OSError, ValueError):
        return True


def missing_during_removal(_function, _path, error):
    if not isinstance(error[1], FileNotFoundError):
        raise error[1]


def remove_cluster(folder):
    for path in (socket_dir(folder), folder):
        try:
            if not path.is_symlink() and path.stat().st_uid == os.getuid():
                shutil.rmtree(path, onerror=missing_during_removal)
        except FileNotFoundError:
            pass


def sweep():
    """Reclaim positively owned trees without signaling any process."""
    try:
        folders = list(CACHE.glob('pg-*'))
    except OSError as error:
        print('PostgreSQL startup sweep could not list cache (errno %s)' % error.errno, file=sys.stderr)
        return
    for folder in folders:
        try:
            sweep_entry(folder)
        except OSError as error:
            print('PostgreSQL startup sweep skipped cluster (errno %s)' % error.errno, file=sys.stderr)


def sweep_entry(folder):
    match = OWNED_CLUSTER.fullmatch(folder.name)
    if not match or folder.is_symlink() or not folder.is_dir():
        return
    try:
        if folder.stat().st_uid != os.getuid() or any(live(int(pid)) for pid in match.groups()[:2]):
            return
    except FileNotFoundError:
        return
    # An unscoped pg_ctl launch killed before writing a PID can still be in flight.
    if (folder / 'unscoped-start').exists() and not (folder / 'refused.json').is_file():
        return
    try:
        lease = (folder / 'postmaster.lease').open('rb')
    except FileNotFoundError:
        # An interrupted allocation or removal may leave no lease. A late
        # supervisor requires that file and can no longer start a postmaster.
        if not postmaster_live(folder):
            remove_cluster(folder)
        return
    with lease:
        try:
            fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return
        if not postmaster_live(folder):
            remove_cluster(folder)


def destroy(folder, port):
    folder = Path(folder)
    if (folder.parent.resolve() != CACHE.resolve() or not OWNED_CLUSTER.fullmatch(folder.name)
            or folder.is_symlink() or not folder.is_dir() or folder.stat().st_uid != os.getuid()):
        raise ValueError('not an owned PostgreSQL test cluster')
    stop(folder, port=port)
    if postmaster_live(folder):
        raise RuntimeError('PostgreSQL shutdown unconfirmed')
    remove_cluster(folder)


def ensure_engine():
    if not build.cached_build_valid():
        subprocess.run([sys.executable, '-B', str(Path(__file__).parent / 'build.py')], check=True, timeout=1800)
    if not build.cached_build_valid():
        raise RuntimeError('PostgreSQL build identity mismatch')


@contextmanager
def _private(reserved_port, owner):
    sweep()
    ensure_engine()
    owner = os.getpid() if owner is None else owner
    folder = CACHE / ('pg-%d-%d-%s' % (owner, os.getpid(), secrets.token_hex(8)))
    sock = socket_dir(folder)
    CACHE.mkdir(parents=True, exist_ok=True)
    folder.mkdir(mode=0o700)
    socket_created = False
    try:
        (folder / 'postmaster.lease').touch(mode=0o600)
        # Use a short Unix socket path to fit the platform's sockaddr.
        sock.mkdir(mode=0o700)
        socket_created = True
        if reserved_port is None:
            with socket.socket() as probe:
                probe.bind(('127.0.0.1', 0))
                port = probe.getsockname()[1]
        else:
            port = int(reserved_port)
            if not 1 <= port <= 65535:
                raise ValueError('invalid reserved test port')
        yield folder, sock, port
    except BaseException as failure:
        try:
            if (folder / 'cluster.json').exists() and not isinstance(failure, PostmasterExited):
                if (folder / 'unscoped-start').exists() and not (folder / 'data/postmaster.pid').exists():
                    raise RuntimeError('PostgreSQL startup still unconfirmed')
                stop(folder, 'immediate', port=port)
            # The scoped launcher may still be in flight even if it has not
            # published postmaster.pid yet. Leave the tree for the next sweep.
            if not socket_created:
                shutil.rmtree(folder)
            else:
                with (folder / 'postmaster.lease').open('rb') as lease:
                    fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    if postmaster_live(folder):
                        raise RuntimeError('PostgreSQL shutdown unconfirmed')
                    remove_cluster(folder)
        except Exception as cleanup:
            labels = [label for label in CLEANUP_PHRASES if label in str(cleanup)]
            if isinstance(cleanup, RuntimeError):
                labels.append(lifecycle_tail(str(cleanup).encode()))
            reason = '; '.join(labels) if labels else 'unrecognized cleanup exception'
            print('PostgreSQL startup cleanup failed: ' + reason, file=sys.stderr)
        raise


def _configure_and_start(folder, sock, port, roles):
    config = (Path(__file__).parent / 'postgresql.conf').read_text()
    (folder / 'data/postgresql.conf').write_text(config + "\nport=%d\nunix_socket_directories='%s'\n" % (port, sock))
    info = {'folder': str(folder), 'socket': str(sock), 'port': port, 'role': getpass.getuser()}
    (folder / 'cluster.json').write_text(json.dumps(info))
    run([prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-l', folder / 'server.log',
         '-w', '-t', '20', 'start'], folder)
    if roles:
        setup_roles(info)
    return info


def start(reserved_port=None, *, owner=None):
    with _private(reserved_port, owner) as (folder, sock, port):
        run([prefix() / 'bin/initdb', '-D', folder / 'data', '--no-locale', '--encoding=UTF8',
             '--auth-local=peer', '--auth-host=reject', '-U', getpass.getuser()], folder)
        return _configure_and_start(folder, sock, port, True)


# Verified bootstrapped-cluster templates (META-042 C4A-TEST-TIME). A template is the data directory of one cleanly
# stopped cluster on which the test support ran `initialize` and the startup R1 checks. It is keyed by profile,
# template format, the PostgreSQL build identity, the operator and a digest of this adapter's sources and SQL, and
# carries a byte manifest. Each test gets its own copy-on-write clone with its own data directory, socket and port;
# configuration, roles and every stop/refusal/delete receipt stay as for a fresh cluster.
TEMPLATE_FORMAT = 2
PROFILES = ('default', 'proto')


def template_key(profile):
    if profile not in PROFILES:
        raise ValueError('unknown template profile')
    here = Path(__file__).resolve().parent
    files = [p for p in here.iterdir() if p.is_file()] + sorted((here / 'src').rglob('*.rs'))
    files.append(here / 'tests/support/mod.rs')
    digest = hashlib.sha256(('format=%d\nprofile=%s\nuser=%s\n' % (TEMPLATE_FORMAT, profile, getpass.getuser())).encode())
    for path in sorted(set(files)):
        digest.update(str(path.relative_to(here)).encode() + b'\0' + hashlib.sha256(path.read_bytes()).digest())
    digest.update(build.identity_key().encode())
    return digest.hexdigest()


def template_dir(profile, override=None):
    if profile not in PROFILES:
        raise ValueError('unknown template profile')
    return Path(override) if override else CACHE / ('pool-template-' + profile)


def _manifest(data, digest=True):
    """Every directory and regular file below data: size, mtime and (with digest) SHA-256. Any other file type is
    refused."""
    out = {}
    for path in sorted(data.rglob('*')):
        rel = str(path.relative_to(data))
        if path.is_symlink():
            raise RuntimeError('template contains a symbolic link')
        if path.is_dir():
            out[rel] = ['dir']
        elif path.is_file():
            st = path.stat()
            out[rel] = [st.st_size, st.st_mtime_ns, hashlib.sha256(path.read_bytes()).hexdigest() if digest else None]
        else:
            raise RuntimeError('template contains an unsupported file')
    return out


def _walk_shape(data, mtimes):
    """Names, sizes (and with mtimes, timestamps) of every entry below data, by os.scandir: the per-clone check."""
    out = {}
    stack = ['']
    while stack:
        rel = stack.pop()
        with os.scandir(os.path.join(str(data), rel)) as it:
            for e in it:
                name = os.path.join(rel, e.name) if rel else e.name
                if e.is_symlink():
                    raise RuntimeError('template contains a symbolic link')
                if e.is_dir(follow_symlinks=False):
                    out[name] = ['dir']
                    stack.append(name)
                elif e.is_file(follow_symlinks=False):
                    st = e.stat(follow_symlinks=False)
                    out[name] = [st.st_size, st.st_mtime_ns if mtimes else None]
                else:
                    raise RuntimeError('template contains an unsupported file')
    return out


def _shape(files, mtimes):
    """The manifest without digests (and without mtimes for a clone, whose timestamps are new)."""
    return {k: (v if v == ['dir'] else [v[0], v[1] if mtimes else None]) for k, v in files.items()}


def _clone(src, dst):
    """Copy-on-write clone of a whole tree: one clonefile(2) call on macOS (APFS); elsewhere a reflink copy."""
    if sys.platform == 'darwin':
        import ctypes
        libc = ctypes.CDLL(None, use_errno=True)
        if libc.clonefile(os.fsencode(str(src)), os.fsencode(str(dst)), 0) != 0:
            raise RuntimeError('template clone failed')
        return
    result = subprocess.run(['cp', '-a', '--reflink=auto', str(src), str(dst)], stdout=subprocess.DEVNULL,
                            stderr=subprocess.DEVNULL, timeout=300, check=False)
    if result.returncode:
        raise RuntimeError('template clone failed')


def _read_manifest(d):
    try:
        manifest = json.loads((d / 'manifest.json').read_text())
        key, files, fmt = manifest['key'], manifest['files'], manifest['format']
        if not isinstance(files, dict) or not isinstance(key, str) or not (d / 'data').is_dir():
            raise ValueError
    except (OSError, ValueError, KeyError, TypeError):
        raise RuntimeError('partial or corrupt template')
    return fmt, key, files


def template_state(profile, override=None):
    """ready, or absent (after removing a template of another format or built from other sources). A template
    directory without a manifest, or with a malformed one, is corrupt: refuse, never repair."""
    d = template_dir(profile, override)
    if not d.exists():
        return 'absent'
    fmt, key, _ = _read_manifest(d)
    if fmt != TEMPLATE_FORMAT or key != template_key(profile):
        shutil.rmtree(d)
        return 'absent'
    return 'ready'


def template_verify(profile, override=None):
    """Full check: every template file's bytes equal the manifest digests (the test support runs it once per
    process); each clone then checks names, sizes and the template's timestamps."""
    d = template_dir(profile, override)
    if template_state(profile, override) != 'ready':
        raise RuntimeError('template not ready')
    if _manifest(d / 'data') != _read_manifest(d)[2]:
        raise RuntimeError('template differs from its manifest')


def template_publish(profile, folder, override=None):
    """Publish a cleanly stopped, verified cluster's data directory atomically; tmp copies never become ready."""
    folder = Path(folder)
    d = template_dir(profile, override)
    if (folder / 'data/postmaster.pid').exists() or not (folder / 'refused.json').exists():
        raise RuntimeError('template source is not cleanly stopped')
    for stale in d.parent.glob(d.name + '.tmp-*'):
        shutil.rmtree(stale)
    tmp = d.parent / ('%s.tmp-%d' % (d.name, os.getpid()))
    tmp.mkdir(mode=0o700)
    _clone(folder / 'data', tmp / 'data')
    manifest = {'format': TEMPLATE_FORMAT, 'key': template_key(profile), 'files': _manifest(tmp / 'data')}
    with (tmp / 'manifest.json').open('w') as f:
        json.dump(manifest, f)
        f.flush()
        os.fsync(f.fileno())
    os.rename(tmp, d)


def start_template(profile, reserved_port=None, override=None, *, owner=None):
    d = template_dir(profile, override)
    if template_state(profile, override) != 'ready':
        raise RuntimeError('template not ready')
    files = _read_manifest(d)[2]
    # Unchanged template (names, sizes, timestamps); the byte digests are checked by template-verify.
    if _walk_shape(d / 'data', True) != _shape(files, True):
        raise RuntimeError('template differs from its manifest')
    with _private(reserved_port, owner) as (folder, sock, port):
        _clone(d / 'data', folder / 'data')
        # The copy the test will use has exactly the template's files and sizes.
        if _walk_shape(folder / 'data', False) != _shape(files, False):
            raise RuntimeError('template copy differs from its manifest')
        (folder / 'data').chmod(0o700)
        return _configure_and_start(folder, sock, port, False)


def setup_roles(info):
    folder = Path(info['folder'])
    args = [prefix() / 'bin/psql', '-X', '-v', 'ON_ERROR_STOP=1', '-h', info['socket'],
            '-p', str(info['port']), '-U', info['role']]
    sql = """CREATE ROLE relay_maintenance LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION;
CREATE ROLE relay_serving LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION;
GRANT pg_maintain, pg_checkpoint, pg_signal_backend TO relay_maintenance;
ALTER ROLE relay_maintenance SET temp_file_limit = 0;
GRANT EXECUTE ON FUNCTION pg_switch_wal(), pg_ls_dir(text), pg_stat_file(text) TO relay_maintenance;
GRANT SELECT ON pg_statistic TO relay_maintenance;
"""
    run([*args, '-d', 'postgres', '-c', sql], folder)
    for template in ('template0', 'template1'):
        run([*args, '-d', 'postgres', '-c', 'ALTER DATABASE ' + template + ' IS_TEMPLATE false'], folder)
        run([*args, '-d', 'postgres', '-c', 'DROP DATABASE ' + template], folder)
    helper = """GRANT EXECUTE ON FUNCTION pg_switch_wal(), pg_ls_dir(text), pg_stat_file(text) TO relay_maintenance;
GRANT SELECT ON pg_statistic TO relay_maintenance;
CREATE FUNCTION public.relay_passwords_present() RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path=pg_catalog,pg_temp
AS 'SELECT EXISTS(SELECT 1 FROM pg_authid WHERE rolpassword IS NOT NULL)';
REVOKE ALL ON FUNCTION public.relay_passwords_present() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.relay_passwords_present() TO relay_serving,relay_maintenance;
CREATE FUNCTION public.relay_preload() RETURNS text
LANGUAGE sql SECURITY DEFINER SET search_path=pg_catalog,pg_temp
AS 'SELECT current_setting(''shared_preload_libraries'')';
REVOKE ALL ON FUNCTION public.relay_preload() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION public.relay_preload() TO relay_serving,relay_maintenance;
GRANT CREATE ON SCHEMA public TO relay_maintenance;
"""
    helper += (Path(__file__).parent / 'backend-horizons.sql').read_text()
    helper += (Path(__file__).parent / 'heap-row-pages.sql').read_text()
    for db in ('postgres',):
        run([*args, '-d', db, '-c', helper + 'REVOKE TEMPORARY ON DATABASE ' + db + ' FROM PUBLIC, relay_serving;'], folder)
    run([*args, '-d', 'postgres', '-c', 'GRANT CREATE ON DATABASE postgres TO relay_maintenance'], folder)
    # Map this local operator only, with no trust/password fallback.
    (folder / 'data/pg_ident.conf').write_text('relay ' + info['role'] + ' relay_serving\nrelay ' + info['role'] + ' relay_maintenance\n')
    hba = folder / 'data/pg_hba.conf'
    hba.write_text('local all relay_serving,relay_maintenance peer map=relay\n' + hba.read_text())
    run([prefix() / 'bin/pg_ctl', '-D', folder / 'data', 'reload'], folder)


def cluster_info(folder):
    """The cluster's own metadata, validated for recovery (folder, socket, port, role); raises ValueError."""
    folder = Path(folder)
    info = json.loads((folder / 'cluster.json').read_text())
    valid = (isinstance(info, dict) and isinstance(info.get('folder'), str) and
             Path(info['folder']).resolve() == folder.resolve() and
             isinstance(info.get('socket'), str) and info['socket'] and
             type(info.get('port')) is int and 0 < info['port'] < 65536 and
             isinstance(info.get('role'), str) and info['role'])
    if not valid:
        raise ValueError('invalid cluster metadata')
    return info


def stop(folder, mode='fast', *, port=None):
    folder = Path(folder)
    failure = None
    if (folder / 'data/postmaster.pid').exists():
        try:
            run([prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-w', '-t', '20', 'stop', '-m', mode], folder)
        except RuntimeError as error:
            # B4-opus-02: with restart_after_crash=off a backend crash makes the postmaster exit by itself, and
            # pg_ctl can then miss its PID file or process. Only a postmaster that removed its PID file and a
            # refused listener (below) count as stopped.
            if (folder / 'data/postmaster.pid').exists():
                raise
            failure = error
    if port is None:
        port = json.loads((folder / 'cluster.json').read_text())['port']
    with socket.socket() as probe:
        probe.settimeout(2)
        rc = probe.connect_ex(('127.0.0.1', port))
    if rc == 0:
        raise RuntimeError('PostgreSQL listener still accepts connections')
    import errno
    if rc != errno.ECONNREFUSED:
        # SH-ASTRA-05/07: a timed-out or otherwise inconclusive probe cannot confirm the exit, also when the PID file
        # was already gone before pg_ctl could run; the pg_ctl failure is kept where there was one.
        raise failure or RuntimeError('PostgreSQL listener refusal unconfirmed')
    (folder / 'refused.json').write_text(json.dumps({'port': port, 'connect_errno': rc, 'stopped': True}))


# Accepted design 1.4 R3/R4 (META042 C6): a fixed relation-file name, split into (relfilenode, fork, segment).
RELFILE = re.compile(r'^([0-9]+)(?:_(fsm|vm|init))?(?:\.([0-9]+))?$')

R3_LISTING = r"""CHECKPOINT;
CHECKPOINT;
WITH dirs AS (SELECT 'base/'||oid AS d FROM pg_database WHERE datname=current_database() UNION ALL SELECT 'global'),
files AS (SELECT d,pg_ls_dir(d) f FROM dirs),
named AS (SELECT d,f,pg_stat_file(d||'/'||f, true) s FROM files WHERE f ~ '^[0-9]+(_(fsm|vm|init))?([.][0-9]+)?$')
SELECT 'f', d||'/'||f, coalesce((s).size,-1), coalesce(extract(epoch FROM (s).modification)::bigint,-1) FROM named
UNION ALL
SELECT 'c', p, 0, 0 FROM (SELECT pg_relation_filepath(oid) p FROM pg_class WHERE relkind IN ('r','i','t','m','S')) c
WHERE p IS NOT NULL;"""

R3_DATABASES = r"""SELECT 'oid', oid::text FROM pg_database
UNION ALL SELECT 'dir', d FROM pg_ls_dir('base') d WHERE d ~ '^[0-9]+$';"""


class RecoveryRefusal(RuntimeError):
    """An R3/R4 refusal: the cluster stays stopped for the operator (fixed status, no paths or contents)."""


def r3_problems(listing, database_oids, base_dirs):
    """Pure R3 checks over an online listing {path: (size, mtime, uncataloged)}: the base/ directories equal the
    database set, no `_init` fork, no unreadable file, and every segment k > 0 has segment k - 1. Returns fixed labels."""
    problems = set()
    if set(database_oids) != set(base_dirs):
        problems.add('base directories differ from the database set')
    present = set()
    for path, (size, mtime, _) in listing.items():
        directory, name = path.rsplit('/', 1)
        m = RELFILE.fullmatch(name)
        if not m:
            problems.add('unexpected relation file name')
            continue
        if m.group(2) == 'init':
            problems.add('unexpected init fork')
        if size < 0 or mtime < 0:
            problems.add('unreadable relation file')
        present.add((directory, m.group(1), m.group(2), int(m.group(3) or 0)))
    for directory, node, fork, seg in present:
        if seg > 0 and (directory, node, fork, seg - 1) not in present:
            problems.add('segment discontinuity')
    return sorted(problems)


def r4_offline_problems(listing, offline):
    """Pure R4 check: the offline listing {path: (size, mtime)} of the same directories names exactly the online
    files (nothing new or missing), and every candidate (uncataloged) file is unchanged in size and mtime."""
    problems = set()
    if set(offline) != set(listing):
        problems.add('offline listing differs from the online listing')
    for path, (size, mtime, uncataloged) in listing.items():
        if uncataloged and offline.get(path) != (size, mtime):
            problems.add('candidate changed before removal')
    return sorted(problems)


def _psql(info):
    return [prefix() / 'bin/psql', '-X', '-At', '-v', 'ON_ERROR_STOP=1',
            '-h', info['socket'], '-p', str(info['port']), '-U', info['role']]


IDENTITY_QUERY = 'SHOW data_directory'
IDENTITY_GUARD_MARKER = b'c8 supervisor identity guard'
IDENTITY_GUARD = ("DO $c8$ BEGIN IF current_setting('data_directory') IS DISTINCT FROM %s "
                  "THEN RAISE EXCEPTION 'c8 supervisor identity guard'; END IF; END $c8$")


def _literal(text):
    return "'" + text.replace("'", "''") + "'"


def _session(info, db, sql, served):
    """C8-ASTRA-R3-01: the only way the supervisor connects for recovery (R3 and R4, before and after R4's restart).

    One psql session. Unless it is the identity probe itself, its first statement is a server-side guard that aborts
    the session (ON_ERROR_STOP) unless this server reports `served`, the data directory `_identity` verified for this
    server lifetime; only then does `sql` run, on the same connection. Another server can therefore never run a
    checkpoint or contribute a listing row: its guard fails first and raises `IdentityMismatch`."""
    args = [*_psql(info), '-q', '-d', db]
    if served is None:
        if sql != IDENTITY_QUERY:
            raise ValueError('an unguarded supervisor session may only read the identity')
    else:
        args += ['-c', IDENTITY_GUARD % _literal(served)]
    return run([*args, '-c', sql], Path(info['folder']))


def _identity(info):
    """At the start of each server lifetime (entry, and after R4's restart): the data directory reported by the server
    at the endpoint, if its normalized real path is this cluster's own `data/`; else `IdentityMismatch`."""
    served = _session(info, 'postgres', IDENTITY_QUERY, None)
    if not served or os.path.realpath(served) != os.path.realpath(Path(info['folder']) / 'data'):
        raise IdentityMismatch()
    return served


def r3_listing(info, served):
    """R3 online, read-only apart from two checkpoints per database: every relation file in base/<db> and global,
    with size, mtime and whether it is uncataloged; plus the database and base-directory sets. Every connection is an
    identity-guarded `_session` for the server `_identity` verified as `served`."""
    databases = _session(info, 'postgres', 'SELECT datname FROM pg_database WHERE datallowconn', served).splitlines()
    listing = {}
    for db in databases:
        files, cataloged = {}, set()
        for line in _session(info, db, R3_LISTING, served).splitlines():
            parts = line.split('|')
            if len(parts) != 4 or '/' not in parts[1]:
                continue
            if parts[0] == 'f':
                files[parts[1]] = (int(parts[2]), int(parts[3]))
            elif parts[0] == 'c':
                cataloged.add(parts[1])
        # Uncataloged as in the unchanged inventory: no relation's filepath equals the file's directory/relfilenode.
        for path, (size, mtime) in files.items():
            directory, name = path.rsplit('/', 1)
            m = RELFILE.fullmatch(name)
            node = directory + '/' + (m.group(1) if m else name)
            entry = (size, mtime, node not in cataloged)
            if listing.setdefault(path, entry)[2] != entry[2]:
                raise RecoveryRefusal('inconsistent catalog listing')
    oids, dirs = [], []
    for line in _session(info, 'postgres', R3_DATABASES, served).splitlines():
        kind, value = line.split('|')
        (oids if kind == 'oid' else dirs).append(value)
    return listing, oids, dirs


def offline_listing(data, listing):
    """The offline listing of the directories the online listing covered (stopped cluster)."""
    out = {}
    for directory in sorted({path.rsplit('/', 1)[0] for path in listing}):
        base = Path(data) / directory
        for name in os.listdir(base):
            if RELFILE.fullmatch(name):
                st = (base / name).stat()
                out[directory + '/' + name] = (st.st_size, int(st.st_mtime))
    return out


def _write_receipt(folder, label):
    """Atomic: a complete receipt replaces the old one, or neither a partial nor a stale receipt remains."""
    receipt, partial = folder / 'recovery-refusal.json', folder / 'recovery-refusal.json.tmp'
    try:
        partial.write_text(json.dumps({'refused': label}))
        os.replace(partial, receipt)
        return True
    except Exception:
        for leftover in (partial, receipt):
            try:
                leftover.unlink()
            except Exception:
                pass
        return False


def _refuse(folder, label):
    shutdown_failed = False
    receipt_written = _write_receipt(folder, label)
    try:
        stop(folder)
    except Exception:
        shutdown_failed = True
    # Raise outside the handlers: neither the observation nor an I/O payload is chained.
    status = 'recovery refused: ' + label
    if not receipt_written:
        status += '; receipt unavailable'
    if shutdown_failed:
        status += '; shutdown failed'
    raise RecoveryRefusal(status)


def _observe(folder, label, observation, *args):
    """C6-SOL-03: an observation that fails (a psql timeout or error, an unreadable file) is a refusal with a fixed
    label: the cluster is stopped and no SQL, path or exception payload is kept or chained."""
    mismatch = False
    try:
        return observation(*args)
    except IdentityMismatch:
        mismatch = True
    except Exception:
        pass
    _refuse(folder, 'cluster identity mismatch' if mismatch else label)


def recover_empty(info):
    """Accepted design 1.4, after R0 (the engine finished crash recovery and accepts connections) and before any relay
    session: R3 records the candidates online; R4 (only if there are any) stops the cluster, requires the offline
    listing to equal the online one with every candidate unchanged, runs the unchanged `recovery.remove_empty`,
    restarts, and requires R3 to find zero. Any refusal leaves the cluster stopped for the operator."""
    folder = Path(info['folder'])
    # C8-ASTRA-R3-01: before any check, the endpoint must be this cluster's own server; every later connection is
    # guarded against the data directory verified here (`_session`).
    served = _observe(folder, 'online observation failed', _identity, info)
    listing, oids, dirs = _observe(folder, 'online observation failed', r3_listing, info, served)
    problems = r3_problems(listing, oids, dirs)
    if problems:
        _refuse(folder, problems[0])
    candidates = sorted(path for path, (_, _, uncataloged) in listing.items() if uncataloged)
    receipt = {'r3_files': len(listing), 'r3_candidates': len(candidates)}
    if not candidates:
        (folder / 'recovery-r3-r4.json').write_text(json.dumps(receipt))
        return
    (folder / 'orphan-candidates.json').write_text(json.dumps(candidates))
    stop(folder)
    offline = _observe(folder, 'offline observation failed', offline_listing, folder / 'data', listing)
    problems = r4_offline_problems(listing, offline)
    if problems:
        _refuse(folder, problems[0])
    from recovery import remove_empty
    # C8-ASTRA-02: the unchanged remover refuses a data-bearing or changed candidate; a fixed refusal, never its text.
    count = _observe(folder, 'offline removal failed', remove_empty, folder / 'data', candidates)
    (folder / 'empty-orphans.json').write_text(json.dumps({'removed_zero_only_files': count}))
    run([prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-l', folder / 'server.log', '-w', '-t', '20', 'start'], folder)
    # A new server lifetime after R4's restart: verified again before its first check.
    served = _observe(folder, 'online observation failed after removal', _identity, info)
    listing, oids, dirs = _observe(folder, 'online observation failed after removal', r3_listing, info, served)
    problems = r3_problems(listing, oids, dirs)
    if problems or any(uncataloged for (_, _, uncataloged) in listing.values()):
        _refuse(folder, problems[0] if problems else 'candidates remain after removal')
    receipt.update({'r4_removed': count, 'r3_after_files': len(listing)})
    (folder / 'recovery-r3-r4.json').write_text(json.dumps(receipt))


def session_owner(pid):
    """Accept only a live ancestor of this launcher."""
    if not 1 < pid <= 2**31 - 1:
        raise ValueError('invalid PostgreSQL session owner')
    ancestor = os.getppid()
    while ancestor > 1:
        if ancestor == pid and live(pid):
            return pid
        result = subprocess.run(['/bin/ps', '-p', str(ancestor), '-o', 'ppid='],
                                capture_output=True, text=True, timeout=5, check=False)
        if result.returncode or not result.stdout.strip().isdigit():
            break
        parent = int(result.stdout)
        if parent == ancestor:
            break
        ancestor = parent
    raise ValueError('PostgreSQL session owner must be an ancestor')


def main():
    if sys.argv[1] == 'start':
        owner = session_owner(int(sys.argv[2])) if len(sys.argv) > 2 else os.getppid()
        print(json.dumps(start(owner=owner)))
    elif sys.argv[1] == 'start-lines':
        info = start(sys.argv[2] if len(sys.argv) > 2 else None, owner=os.getppid())
        print('\n'.join(str(info[k]) for k in ['folder', 'socket', 'port', 'role']))
    elif sys.argv[1] == 'start-template-lines':
        info = start_template(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None,
                              owner=os.getppid())
        print('\n'.join(str(info[k]) for k in ['folder', 'socket', 'port', 'role']))
    elif sys.argv[1] == 'template-state':
        print(template_state(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None))
    elif sys.argv[1] == 'template-verify':
        template_verify(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
    elif sys.argv[1] == 'template-publish':
        template_publish(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
    elif sys.argv[1] == 'template-lock':
        CACHE.mkdir(parents=True, exist_ok=True)
        print(template_dir(sys.argv[2]).parent / ('pool-template-%s.lock' % sys.argv[2]))
    elif sys.argv[1] == 'template-copy':
        # Test-only: an independent clone of a template directory (negative fixtures).
        _clone(template_dir(sys.argv[2]), Path(sys.argv[3]))
    elif sys.argv[1] == 'stop':
        stop(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else 'fast')
    elif sys.argv[1] == 'destroy':
        destroy(sys.argv[2], int(sys.argv[3]))
    elif sys.argv[1] == 'restart':
        folder = Path(sys.argv[2])
        # C8-ASTRA-01: unusable metadata refuses before the engine starts, never after it listens.
        info = cluster_info(folder)
        run([prefix() / 'bin/pg_ctl', '-D', folder / 'data', '-l', folder / 'server.log', '-w', '-t', '20', 'start'], folder)
        recover_empty(info)


if __name__ == '__main__':
    main()
