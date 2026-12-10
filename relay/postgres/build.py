"""Provision one pinned PostgreSQL test engine per build identity."""
import datetime
import fcntl
from functools import lru_cache
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shlex
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import urllib.request

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
from lib import cacheenv, tomlmini

STATE = Path(cacheenv.cache_root(ROOT)).resolve() / 'postgres'
SHARED = os.environ.get('SIGRELAY_PG_ENGINE')
if SHARED and not Path(SHARED).is_absolute():
    raise ValueError('SIGRELAY_PG_ENGINE must be an absolute path')
ENGINES = Path(SHARED).resolve() if SHARED else STATE / 'engines'
PIN = tomlmini.load(HERE.parents[1] / 'gates/postgres-pin.toml')
FLAGS = ('--without-icu', '--without-readline', '--without-zlib')
TOOL_ENV = {'PATH': '/usr/bin:/bin:/usr/sbin:/sbin', 'LC_ALL': 'C'}
ENV = dict(TOOL_ENV, HOME=str(STATE / 'home'), TMPDIR=str(STATE / 'tmp'),
           XDG_CONFIG_HOME=str(STATE / 'config'))


@lru_cache(maxsize=1)
def toolchain():
    commands = {'cc': ('cc', '--version'), 'make': ('make', '--version')}
    identity = {'system': platform.system(), 'os_major': platform.release().partition('.')[0],
                'machine': platform.machine()}
    if sys.platform == 'darwin':
        commands.update(xcode=('xcode-select', '-p'),
                        sdk=('xcrun', '--no-cache', '--show-sdk-version'),
                        sdk_build=('xcrun', '--no-cache', '--show-sdk-build-version'))
    elif sys.platform.startswith('linux'):
        identity['libc'] = list(platform.libc_ver())
    # Identity reads can stall under Full-tier load; 120 s bounds a hung tool while allowing a slow cluster start.
    for name, args in commands.items():
        identity[name] = subprocess.check_output(args, env=TOOL_ENV, stderr=subprocess.DEVNULL,
                                                 timeout=120).decode().strip()
    if sys.platform == 'darwin':
        identity['cc'] = re.sub(r'(?m)(^Target: [^\n]*-apple-darwin[0-9]+)(?:\.[0-9]+)+$',
                                r'\1', identity['cc'])
    return identity


def build_identity():
    return {'build_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
            'configure_flags': list(FLAGS), 'source': PIN, 'toolchain': toolchain()}


def identity_key():
    return hashlib.sha256(json.dumps(build_identity(), sort_keys=True).encode()).hexdigest()


def engine_dir():
    return ENGINES / identity_key()


def prefix():
    return engine_dir() / 'prefix'


def pg_config(location):
    return subprocess.check_output([str(location / 'bin/pg_config'), '--configure'],
                                   env=TOOL_ENV, timeout=10).decode().strip()


def cached_build_valid(*, allow_unsealed=False):
    try:
        record = json.loads((engine_dir() / 'build-complete.json').read_text())
        if (not isinstance(record, dict) or record.get('success') is not True
                or record.get('identity') != build_identity()):
            return False
        if SHARED and not allow_unsealed and engine_dir().stat().st_mode & 0o222:
            return False
        configured = pg_config(prefix())
        # This is an install-location check, separate from the build key.
        # The runtime linker can use absolute paths configured at build time.
        return (record.get('pg_config_configure') == configured
                and shlex.split(configured) == ['--prefix=' + str(prefix()), *FLAGS]
                and (engine_dir() / 'xlogreader.c').is_file()
                and (engine_dir() / 'provenance.json').is_file())
    except (OSError, ValueError, subprocess.SubprocessError):
        return False


def run(args, cwd=STATE, limit=1800, *, lock_fd):
    with (STATE / 'build.log').open('ab') as log:
        log.write(('COMMAND ' + repr(args) + '\n').encode())
        log.flush()
        # Keep the key locked even if the Python provisioner is killed while
        # a detached build command (or one of its children) still uses staging.
        child = subprocess.Popen(args, cwd=cwd, env=ENV, stdout=log, stderr=log, start_new_session=True,
                                 pass_fds=(lock_fd,))
        try:
            code = child.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGKILL)
            child.wait()
            raise
        if code:
            raise RuntimeError((args, code))


def download(url, destination):
    # Three bounded attempts; a partial response never becomes the final archive.
    partial = destination.with_suffix(destination.suffix + '.partial')
    for attempt in range(3):
        try:
            with urllib.request.urlopen(url, timeout=60) as response, partial.open('wb') as archive:
                expected = int(response.headers.get('Content-Length') or '0')
                if expected <= 0:
                    raise ValueError('invalid PostgreSQL Content-Length')
                total = 0
                while True:
                    chunk = response.read(1048576)
                    if not chunk:
                        break
                    total += len(chunk)
                    if total > expected:
                        raise ValueError('PostgreSQL response exceeds Content-Length')
                    archive.write(chunk)
                if total != expected:
                    raise ValueError('truncated PostgreSQL download')
            partial.replace(destination)
            return
        except (OSError, ValueError):
            partial.unlink(missing_ok=True)
            if attempt == 2:
                raise


def extract_source(work):
    url = 'https://ftp.postgresql.org/pub/source/v{0}/postgresql-{0}.tar.bz2'.format(PIN['version'])
    source = work / ('postgresql-' + PIN['version'])
    archive = source.with_name(source.name + '.tar.bz2')
    download(url, archive)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    if digest != PIN['sha256']:
        raise RuntimeError('PostgreSQL source checksum mismatch')
    with urllib.request.urlopen(url + '.sha256', timeout=60) as response:
        checksum = response.read().decode()
    if digest not in checksum:
        raise RuntimeError('PostgreSQL official checksum mismatch')
    with tarfile.open(archive) as tar:
        for member in tar.getmembers():
            assert not member.name.startswith('/') and '..' not in PurePosixPath(member.name).parts
            if member.issym() or member.islnk():
                assert not member.linkname.startswith('/') and '..' not in PurePosixPath(member.linkname).parts
        tar.extractall(work)
    provenance = {'url': url, 'sha256': digest, 'official_checksum': checksum,
                  'compiler': toolchain()['cc'], 'verified_utc': utc()}
    return source, provenance


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def make_readonly(directory):
    for path in directory.rglob('*'):
        if not path.is_symlink():
            path.chmod(path.stat().st_mode & ~0o222)


def remove_stage(stage):
    # Never chmod through an install symlink.
    for directory, _, _ in os.walk(stage):
        path = Path(directory)
        path.chmod(path.stat().st_mode | 0o700)
    shutil.rmtree(stage)


def reap_stages(engine):
    # The caller holds the key lock. Build children inherit it across exec.
    for root, prefix in ((ENGINES, '.install-'), (STATE / 'tmp', 'build-')):
        for stage in root.glob(prefix + engine.name + '-*'):
            if stage.is_dir() and not stage.is_symlink() and stage.stat().st_uid == os.getuid():
                remove_stage(stage)


def install(engine, lock_fd):
    # Configure for the final absolute prefix so linked binaries work in
    # place, but stage installation on the engine filesystem before publishing.
    with tempfile.TemporaryDirectory(prefix='build-' + engine.name + '-', dir=STATE / 'tmp') as work, \
            tempfile.TemporaryDirectory(prefix='.install-' + engine.name + '-', dir=ENGINES) as dest:
        source, provenance = extract_source(Path(work))
        flags = ['--prefix=' + str(engine / 'prefix'), *FLAGS]
        run(['./configure', *flags], source, lock_fd=lock_fd)
        run(['make', '-j2'], source, lock_fd=lock_fd)
        run(['make', 'install', 'DESTDIR=' + dest], source, lock_fd=lock_fd)
        contrib = source / 'contrib/pageinspect'
        run(['make', '-j2'], contrib, lock_fd=lock_fd)
        run(['make', 'install', 'DESTDIR=' + dest], contrib, lock_fd=lock_fd)

        staged = Path(dest) / engine.relative_to(engine.anchor)
        configured = pg_config(staged / 'prefix')
        if shlex.split(configured) != flags:
            raise RuntimeError('PostgreSQL configure flags mismatch')
        shutil.copyfile(source / 'src/backend/access/transam/xlogreader.c', staged / 'xlogreader.c')
        (staged / 'provenance.json').write_text(json.dumps(provenance, indent=2))
        record = {'identity': build_identity(), 'utc': utc(), 'success': True, 'pg_config_configure': configured}
        (staged / 'build-complete.json').write_text(json.dumps(record))
        if SHARED:
            # Keep the temporary install removable if publication fails.
            try:
                make_readonly(staged)
                staged.rename(engine)
            except BaseException:
                if staged.exists():
                    for folder in (staged, *staged.rglob('*')):
                        if folder.is_dir() and not folder.is_symlink():
                            folder.chmod(folder.stat().st_mode | 0o700)
                raise
        else:
            staged.rename(engine)


def provision():
    engine = engine_dir()
    for path in (ENGINES, STATE / 'home', STATE / 'tmp', STATE / 'config'):
        path.mkdir(parents=True, exist_ok=True)
    with engine.with_suffix('.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        reap_stages(engine)
        if not cached_build_valid(allow_unsealed=True):
            if engine.exists():
                raise RuntimeError('invalid PostgreSQL engine for current build identity')
            install(engine, lock.fileno())
        if SHARED:
            # macOS requires a writable directory to move it across parents.
            # All descendants were sealed before rename; a retry can finish this step.
            engine.chmod(engine.stat().st_mode & ~0o222)
        run([str(prefix() / 'bin/postgres'), '--version'], lock_fd=lock.fileno())
        # Keep gate evidence in the lane, including on an explicit shared hit.
        for name in ('provenance.json', 'build-complete.json'):
            with tempfile.NamedTemporaryFile(dir=STATE, delete=False) as receipt:
                temporary = Path(receipt.name)
                try:
                    receipt.write((engine / name).read_bytes())
                    receipt.close()
                    temporary.replace(STATE / name)
                finally:
                    temporary.unlink(missing_ok=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['prefix']:
        print(prefix())
    elif sys.argv[1:] == ['key']:
        print(identity_key())
    else:
        provision()
