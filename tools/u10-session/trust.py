"""Fresh session-only TLS and compiled public config. No device/orchestration code.

Call issue_tls() only after BOUND_READY and retain that edge's reserved socket until
teardown. After starting the peer with the CA, call compile_config(). P is the port from that socket, never a configured/probed/rebound port.
All files are operational input, never evidence; remove the directory at teardown.
"""
import contextlib
import datetime
import shutil
import os
from pathlib import Path
import secrets
import re
import stat
import struct
import subprocess
import time


def _write(path, data):
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), 'wb') as f:
        f.write(data)


def issue_tls(directory):
    """Create a new owned 0700 folder and one 24-hour localhost leaf."""
    directory = Path(directory)
    directory.mkdir(mode=0o700)  # refuse existing paths, including symlinks
    def openssl(*args):
        result = subprocess.run(['openssl', *args], cwd=directory, umask=0o077,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=30)
        if result.returncode:
            raise RuntimeError('session TLS generation failed')
    version = subprocess.run(['openssl', 'version'], capture_output=True, timeout=5, check=True).stdout
    if len(version) > 160 or not version.isascii():
        raise ValueError('invalid openssl version')
    _write(directory / 'openssl-version.txt', version)
    try:
        openssl('req', '-new', '-newkey', 'rsa:2048', '-nodes', '-subj', '/CN=localhost',
                '-keyout', 'leaf-key.pem', '-out', 'leaf.csr')
        openssl('req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2',
                '-subj', '/CN=sigRelay session CA', '-keyout', 'ca-key.pem', '-out', 'ca.pem',
                '-addext', 'basicConstraints=critical,CA:TRUE,pathlen:0',
                '-addext', 'keyUsage=critical,keyCertSign,cRLSign')
        (directory / 'issued').mkdir(mode=0o700)
        _write(directory / 'index', b'')
        _write(directory / 'serial', (('%032x' % (secrets.randbits(128) or 1))+'\n').encode())
        _write(directory / 'ca.cnf', b'[ca]\ndefault_ca=session\n[session]\ndatabase=index\nserial=serial\nnew_certs_dir=issued\ncertificate=ca.pem\nprivate_key=ca-key.pem\ndefault_md=sha256\npolicy=names\nx509_extensions=leaf\n[names]\ncommonName=supplied\n[leaf]\nsubjectAltName=DNS:localhost\nbasicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\n')
        now = datetime.datetime.now(datetime.timezone.utc)
        start = (now-datetime.timedelta(minutes=5)).strftime('%Y%m%d%H%M%SZ')
        end = (now+datetime.timedelta(hours=24)).strftime('%Y%m%d%H%M%SZ')
        try:
            openssl('ca', '-batch', '-notext', '-config', 'ca.cnf', '-in', 'leaf.csr',
                    '-out', 'leaf.pem', '-startdate', start, '-enddate', end)
        finally:
            (directory / 'ca-key.pem').unlink(missing_ok=True)
        for name in ('ca', 'leaf'):
            openssl('x509', '-in', name + '.pem', '-outform', 'DER', '-out', name + '.der')
        openssl('pkcs8', '-topk8', '-nocrypt', '-in', 'leaf-key.pem', '-outform', 'DER', '-out', 'leaf-key.der')
        (directory / 'leaf-key.pem').unlink()
        for name in ('ca.pem', 'leaf.pem', 'leaf.csr', 'ca.cnf', 'index', 'index.old', 'index.attr', 'index.attr.old', 'serial', 'serial.old'):
            (directory / name).unlink(missing_ok=True)
        shutil.rmtree(directory / 'issued')
    except BaseException:
        # Remove only exact names created in this newly owned directory.
        for name in ('ca-key.pem', 'leaf-key.pem', 'leaf-key.der'):
            (directory / name).unlink(missing_ok=True)
        raise


def compile_config(directory, endpoint, peer_record, incoming_descriptor, route, queue, session):
    """Native decoder additionally checks all peer proofs/tuple/key associations."""
    if type(endpoint) is int and 0 < endpoint < 65536:
        endpoint_bytes = b'\1' + struct.pack('>I', 6) + b'\x7f\0\0\1' + struct.pack('>H', endpoint)
    elif isinstance(endpoint, str) and re.fullmatch(r'sr-u10-[0-9a-f]{32}', endpoint):
        endpoint_bytes = b'\2' + struct.pack('>I', len(endpoint)) + endpoint.encode('ascii')
    else:
        raise ValueError('invalid session endpoint')
    if (not 50 <= len(peer_record) <= 16384
            or peer_record[:10] != b'SRNETPUB\0\1' or len(incoming_descriptor) != 116
            or any(len(v) != 32 or not any(v) for v in (route, queue, session))):
        raise ValueError('invalid bounded public session input')
    directory = Path(directory)
    if directory.is_symlink() or directory.stat().st_uid != os.getuid() or stat.S_IMODE(directory.stat().st_mode) != 0o700:
        raise ValueError('private session directory required')
    ca = (directory / 'ca.der').read_bytes()
    def block(b):
        return struct.pack('>I', len(b)) + b
    config = (b'SRNETCFG\0\2' + peer_record[10:50] + b'localhost' + endpoint_bytes
              + session + struct.pack('>Q', time.time_ns() // 1_000_000)
              + incoming_descriptor + route + queue + block(peer_record) + block(ca))
    if len(ca) > 4096 or len(config) > 32768:
        raise ValueError('oversized public config')
    _write(directory / 'network-config.bin', config)
    return directory / 'network-config.bin'


@contextlib.contextmanager
def take_leaf_key(directory):
    """Open owned 0600 key, then unlink before handing its descriptor to the edge.

    Caller frames key bytes over the edge's inherited private stdin, never argv,
    logs or environment. The edge already accepts a bounded PKCS8 DER blob.
    """
    directory = Path(directory)
    if directory.is_symlink() or directory.stat().st_uid != os.getuid() or stat.S_IMODE(directory.stat().st_mode) != 0o700:
        raise ValueError('private session directory required')
    path = directory / 'leaf-key.der'
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), 'rb') as f:
        m = os.fstat(f.fileno())
        if (not stat.S_ISREG(m.st_mode) or stat.S_IMODE(m.st_mode) != 0o600
                or m.st_nlink != 1 or m.st_uid != os.getuid() or not 0 < m.st_size <= 16384):
            raise ValueError('owned private leaf key required')
        path.unlink()
        yield f
