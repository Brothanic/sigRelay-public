"""STORE-ACTIVATION L4 pending-row vectors (design §1.8, §1.15; API freeze §2), independent of Rust.

Records test-vectors/store-pending-v1.tsv: the 120-byte generation header, the 20-byte head,
the 116-byte directory entry and the SRV2PEND digest, then per wire profile a scripted
scenario on view 1 (three puts, a refresh in place, a remove plus put, a remove, a
compaction to generation 1) with each step's head, directory and generation-file digest.
The Rust test replays every row byte for byte.

Public synthetic inputs only. Rows have the shape of spec/vectors/store.py's populated
pending row. Scenario nonces: the k-th nonce is k as 24 big-endian bytes, k counting from 0.
AEAD is the integer XChaCha20-Poly1305 of protected_store.py (a vector generator, never
production crypto).
"""
import hashlib
import importlib.util
from pathlib import Path
import struct
import sys

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / 'test-vectors/store-pending-v1.tsv'
SUMS = ROOT / 'test-vectors/store-pending-v1.sha384'
_spec = importlib.util.spec_from_file_location('protected_store', Path(__file__).with_name('protected_store.py'))
_aead = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_aead)

CONTEXT = (bytes([0x11]) * 8, bytes([0x22]) * 32, bytes([0x08]) * 32, bytes([0x01]) * 32)
BINDING, DIRECTION, KEY, HEADER = bytes([1]) * 32, 0x8300, bytes([0x5a]) * 32, 120
PROFILES = (('V2_DEV_2', 3), ('V2_DEV_2_PROTO', 0x8004))


def u16(n):
    return struct.pack('>H', n)


def u32(n):
    return struct.pack('>I', n)


def u64(n):
    return struct.pack('>Q', n)


def ident(l, k):
    return u16(l) + u16(k) + bytes([0xa5]) * 28


def header(view, generation):
    assert view in (0, 1, 2)
    return b'SRV2PND\0' + u16(1) + b''.join(CONTEXT) + bytes([view]) + b'p' + u32(generation)


def head(generation, committed, live):
    return u32(generation) + u64(committed) + u64(live)


def entry(e):
    logical, payload, deadline, offset, length, digest = e
    return logical + payload + u64(deadline) + u64(offset) + u32(length) + digest


def digest(view, generation, offset, frame):
    return hashlib.sha384(b'SRV2PEND' + bytes([view]) + u32(generation) + u64(offset) + frame).digest()[:32]


def seal(view, generation, offset, nonce, plain):
    length = len(plain) + 40
    aad = header(view, generation) + u64(offset) + u32(length)
    return u32(length) + nonce + _aead.encrypt(KEY, nonce, aad, plain)


def obj(kind, schema, body):
    return b'SRB1' + u16(1) + u16(kind) + u16(kind) + u16(schema) + u32(len(body)) + body


def row(tuple_, l, attempts, text, deadline):
    """(identity, plaintext) of a row valid for BINDING/DIRECTION: `u8(1)` and the legacy row."""
    logical, payload = ident(l, 0), ident(l, 1)
    content = obj(0x8012, 0x8001, tuple_ + u16(0x8000) + payload + u64(1) + u32(1) + u16(0x8700)
                  + u32(text) + b'p' + bytes(text - 1))
    hdr = (tuple_ + BINDING + u16(DIRECTION) + bytes([9]) * 48 + u16(0) + bytes([10]) * 32 + u64(11) + u64(12)
           + u64(1) + logical + attempts[-1] + u64(deadline) + u16(0x8001) + u16(0x8700))
    sealed = len(content) + 16
    env = obj(0x8106, 0x8000, hdr + bytes([14]) * 1120 + u32(sealed) + bytes([15]) * sealed + bytes(48))
    env = env[:-48] + hashlib.sha384(env[:-48]).digest()
    plain = (b'\x01' + logical + payload + u64(deadline) + u32(len(content)) + content + u32(len(attempts))
             + b''.join(attempts) + u32(len(env)) + env)
    return (logical, payload, deadline), plain


def simple(tuple_, l, attempts=None):
    return row(tuple_, l, attempts or [ident(l, 2)], 256, 2000 + l)


class Pending:
    """One view's generation files, head and directory, written as the design describes."""

    def __init__(self, view):
        self.view, self.files, self.nonces = view, {}, 0
        self.generation, self.committed, self.directory = 0, 0, []

    def nonce(self):
        self.nonces += 1
        return bytes(16) + u64(self.nonces - 1)

    def live(self):
        return HEADER + sum(4 + e[4] for e in self.directory) if self.committed else 0

    def frame(self, generation, offset, identity, plain):
        f = seal(self.view, generation, offset, self.nonce(), plain)
        return f, identity + (offset, len(f) - 4, digest(self.view, generation, offset, f))

    def apply(self, removes, put=None):
        self.directory = [e for e in self.directory if e[0] not in removes]
        if put is None:
            return
        if not self.committed:
            self.files[0], self.committed = header(self.view, 0), HEADER
        f, e = self.frame(self.generation, self.committed, *put)
        self.files[self.generation] += f
        self.committed += len(f)
        slots = [i for i, old in enumerate(self.directory) if old[0] == e[0]]
        if slots:
            self.directory[slots[0]] = e
        else:
            self.directory.append(e)

    def compact(self, plains):
        g = self.generation + 1
        data, out = header(self.view, g), []
        for e in self.directory:
            f, n = self.frame(g, len(data), e[:3], plains[e[0]])
            data += f
            out.append(n)
        self.files[g], self.generation, self.committed, self.directory = data, g, len(data), out

    def state(self):
        file = hashlib.sha384(self.files[self.generation]).hexdigest()
        return '%s %s %s' % (head(self.generation, self.committed, self.live()).hex(),
                             b''.join(entry(e) for e in self.directory).hex() or '-', file)


def scenario(name, version):
    t = struct.pack('>4H', 1, version, 0x8003, 1)
    rows, p = [], Pending(1)
    plains = {}

    def put(identity_plain):
        identity, plain = identity_plain
        plains[identity[0]] = plain
        return identity, plain

    steps = [
        ('put0', lambda: p.apply(set(), put(simple(t, 0)))),
        ('put1', lambda: p.apply(set(), put(simple(t, 1)))),
        ('put2', lambda: p.apply(set(), put(simple(t, 2)))),
        ('refresh1', lambda: p.apply(set(), put(simple(t, 1, [ident(1, 2), ident(1, 9)])))),
        ('remove0put3', lambda: p.apply({ident(0, 0)}, put(simple(t, 3)))),
        ('remove2', lambda: p.apply({ident(2, 0)})),
        ('compact', lambda: p.compact(plains)),
    ]
    for step, action in steps:
        action()
        rows.append('%s_step\t%s %s\n' % (name, step, p.state()))
    identity, plain = simple(t, 0)
    rows.append('%s_row\t0 %d %s\n' % (name, len(plain), hashlib.sha384(plain).hexdigest()))
    return rows


def static_rows():
    rows = []
    for view, generation in ((0, 0), (1, 7), (2, 0xfedcba98)):
        rows.append('header\t%d %d %s\n' % (view, generation, header(view, generation).hex()))
    rows.append('head\t%s\n' % head(0x01020304, 0x10078, 0x9abc).hex())
    e = (bytes([0x11]) * 32, bytes([0x22]) * 32, 0x19300000001, 0x78, 0x10629, bytes([0x33]) * 32)
    rows.append('entry\t%s\n' % entry(e).hex())
    frame = seal(2, 5, 0x1234, bytes(range(24)), b'\x01pending')
    rows.append('frame\t2 5 4660 %s %s\n' % (frame.hex(), digest(2, 5, 0x1234, frame).hex()))
    return rows


def vectors():
    rows = static_rows()
    for name, version in PROFILES:
        rows += scenario(name, version)
    return ''.join(rows).encode()


if __name__ == '__main__':
    value = vectors()
    sums = (hashlib.sha384(value).hexdigest() + '  store-pending-v1.tsv\n').encode()
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if DEST.read_bytes() == value and SUMS.read_bytes() == sums else 1)
    if sys.argv[1:]:
        raise SystemExit('usage: store_pending.py [--check]')
    DEST.write_bytes(value)
    SUMS.write_bytes(sums)
