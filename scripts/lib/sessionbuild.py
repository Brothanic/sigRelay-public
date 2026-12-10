"""Build-only public config fixture; owns loopback reservation and fresh TLS scratch.

The real session's edge owns the socket; this fixture never accepts a connection.
No operational public record is logged or archived. No device or adb commands.
"""
import contextlib
import hashlib
import importlib.util
import os
from pathlib import Path
import socket
import struct
import subprocess
import tempfile
from . import common

ROOT = Path(common.ROOT)
spec = importlib.util.spec_from_file_location('session_trust', ROOT / 'tools/u10-session/trust.py')
trust = importlib.util.module_from_spec(spec)
spec.loader.exec_module(trust)


def descriptor(direction):
    return (os.urandom(32) + struct.pack('>H', direction) + os.urandom(48)
            + os.urandom(32) + bytes(2))


def usage_fixture(directory):
    """A clientAuth-only leaf under a separate valid CA for TLS rejection tests."""
    scratch = directory / 'usage'
    scratch.mkdir(mode=0o700)
    def run(*args):
        subprocess.run(['openssl', *args], cwd=scratch, check=True, timeout=30,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, umask=0o077)
    run('req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2',
        '-subj', '/CN=usage test CA', '-keyout', 'ca-key.pem', '-out', 'ca.pem',
        '-addext', 'basicConstraints=critical,CA:TRUE', '-addext', 'keyUsage=critical,keyCertSign')
    run('pkey', '-inform', 'DER', '-in', str(directory/'leaf-key.der'), '-out', 'leaf-key.pem')
    run('req', '-new', '-key', 'leaf-key.pem', '-subj', '/CN=localhost', '-out', 'leaf.csr')
    (scratch/'usage.cnf').write_text('subjectAltName=DNS:localhost\nextendedKeyUsage=clientAuth\nbasicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature,keyEncipherment\n')
    run('x509', '-req', '-in', 'leaf.csr', '-CA', 'ca.pem', '-CAkey', 'ca-key.pem',
        '-set_serial', '1', '-days', '1', '-extfile', 'usage.cnf', '-out', 'leaf.pem')
    for name in ('ca', 'leaf'):
        run('x509', '-in', name+'.pem', '-outform', 'DER', '-out', str(directory/('usage-'+name+'.der')))
    # Owned temporary fixture only; CA key never enters a test diagnostic or config.
    import shutil
    shutil.rmtree(scratch)


@contextlib.contextmanager
def fixture(parent):
    parent = Path(parent)
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent, prefix='session-') as temp, socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        directory = Path(temp) / 'private'
        trust.issue_tls(directory)
        usage_fixture(directory)
        wrong = Path(temp) / 'wrong'
        trust.issue_tls(wrong)
        (directory / 'wrong-ca.der').write_bytes((wrong / 'ca.der').read_bytes())
        (directory / 'wrong-ca.der').chmod(0o600)
        ca = (directory / 'ca.der').read_bytes()
        incoming, outgoing = descriptor(0x8301), descriptor(0x8300)
        def block(b):
            return struct.pack('>I', len(b)) + b
        # Existing peer emits only public data, then fails closed on missing phone
        # input. Capture it in memory. No need to create a second client authority tool.
        import json
        metadata = subprocess.run(['cargo', 'metadata', '--offline', '--no-deps', '--format-version', '1', '--manifest-path', str(ROOT/'client/native/Cargo.toml')], capture_output=True, timeout=30, check=True)
        peer = Path(json.loads(metadata.stdout)['target_directory'])/'debug/proto-peer'
        result = subprocess.run([str(peer)],
                                input=struct.pack('>H', listener.getsockname()[1]) + block(ca)
                                + block(incoming) + block(outgoing), capture_output=True, timeout=30)
        if result.returncode != 1 or len(result.stdout) < 4:
            raise RuntimeError('public config fixture failed')
        n = struct.unpack('>I', result.stdout[:4])[0]
        if n > 16384 or n != len(result.stdout) - 4:
            raise RuntimeError('bounded public config fixture failed')
        config = trust.compile_config(directory, "sr-u10-" + os.urandom(16).hex(), result.stdout[4:], incoming,
                                      os.urandom(32), os.urandom(32), os.urandom(32))
        # Emit a real Python kind-1 config, plus independent digest vectors for
        # Rust's decode/canonicalization checks. Public setup and trust are shared.
        tcp_dir = directory / 'tcp'
        tcp_dir.mkdir(mode=0o700)
        (tcp_dir/'ca.der').write_bytes(ca)
        config_bytes = config.read_bytes()
        token = config_bytes[103:135]
        route, queue = config_bytes[259:291], config_bytes[291:323]
        port = listener.getsockname()[1]
        tcp = trust.compile_config(tcp_dir, port, result.stdout[4:], incoming, route, queue, token)
        (directory/'tcp-config.bin').write_bytes(tcp.read_bytes())
        def digest(kind, endpoint):
            # Peer frame has four length bytes before its SRNETPUB header and tuple.
            return hashlib.sha256(b'sigRelay U10 session trust v2\0' + result.stdout[14:54]
                                  + block(b'localhost') + bytes([kind]) + block(endpoint) + block(ca)).digest()
        tcp_bytes = b'\x7f\0\0\1' + struct.pack('>H', port)
        vectors = struct.pack('>H', port) + digest(1, tcp_bytes) + digest(2, config_bytes[64:103])
        (directory/'trust-vectors.bin').write_bytes(vectors)
        yield config
    if listener.fileno() != -1 or directory.exists():
        raise RuntimeError('session fixture cleanup incomplete')
