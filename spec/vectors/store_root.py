"""STORE-ACTIVATION L5 root vectors (design §1.2, §1.9, §1.15; API freeze §9), independent of Rust.

Public synthetic inputs only, both wire profiles. HKDF-SHA-384 is written out from RFC 5869 over
hashlib/hmac; XChaCha20-Poly1305 is protected_store.py's integer implementation. This is a vector
generator, never production crypto.

Inputs: namespace 08*32, incarnation 01*32, data root R 42*32. The test key provider wraps R as
SHA-384(wrap context)[:16] || R. Nonce k (k = 0 for S, then 1 for H) is the first 24 bytes of
SHA-384(b'SRV2TESTNONCE' || u64 k). Subkey labels carry the ASCII kind letter and the numeric view
byte. H holds SHA-384 of the stored S frame (nonce || u32 length || ciphertext and tag).

Rows (name, hex value), per profile prefix:
  subkey_root, subkey_log_h0, subkey_log_e2, subkey_idx_x1, subkey_idx_y2, subkey_pnd0, subkey_fp1
  guard                       the 82-byte state.next guard
  reference_empty_root        SRV2ENC v3, empty view 0 (context 01*32, direction 0x8300)
  reference_populated_root    the same with populated heads, two pending entries and counters
  network_empty_root          SRV2ENC v4, Local authority, empty views 1 and 2
"""
import hashlib
import hmac
from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from protected_store import encrypt  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / 'test-vectors/store-root-v1.tsv'
SUMS = ROOT / 'test-vectors/store-root-v1.sha384'
NAMESPACE = bytes([8]) * 32
INCARNATION = bytes([1]) * 32
R = bytes([0x42]) * 32
EMPTY_FRAME = bytes([0, 1, 0, 0, 0, 0])


def sha(*parts):
    return hashlib.sha384(b''.join(parts)).digest()


def hkdf(ikm, salt, info, length=32):
    prk = hmac.new(salt, ikm, hashlib.sha384).digest()
    out, block, counter = b'', b'', 1
    while len(out) < length:
        block = hmac.new(prk, block + info + bytes([counter]), hashlib.sha384).digest()
        out += block
        counter += 1
    return out[:length]


def subkey(label):
    return hkdf(R, INCARNATION, b'SRV2STORE v3 ' + label + NAMESPACE)


def nonce(k):
    return sha(b'SRV2TESTNONCE', struct.pack('>Q', k))[:24]


def u16(v):
    return struct.pack('>H', v)


def u32(v):
    return struct.pack('>I', v)


def u64(v):
    return struct.pack('>Q', v)


def log_head(evictable, n=0, tail_segment=0, tail_length=0, first_segment=0, first_index=0,
             aux1=0, aux2=0, peaks=()):
    out = u64(n) + u32(tail_segment) + u32(tail_length)
    if evictable:
        out += u32(first_segment) + u64(first_index) + u64(aux1) + u64(aux2)
    return out + b''.join(peaks)


def trie_head(generation=0, committed=0, live=0, entries=0, dangling=0, offset=0, length=0,
              digest=bytes(32)):
    return u32(generation) + u64(committed) + u64(live) + u64(entries) + u64(dangling) + u64(offset) \
        + u32(length) + digest


def pending_head(generation=0, committed=0, live=0):
    return u32(generation) + u64(committed) + u64(live)


EMPTY_HEADS = log_head(False) * 2 + log_head(True) * 2 + trie_head() * 2 + pending_head()


def populated_heads():
    h = log_head(False, 3, 0, 400, peaks=(bytes([0x31]) * 32, bytes([0x32]) * 32))
    e = log_head(True, 5, 1, 300, 1, 2, 777, 0, (bytes([0x51]) * 32, bytes([0x52]) * 32))
    x = trie_head(2, 5000, 1000, 7, 1, 300, 200, bytes([0x61]) * 32)
    y = trie_head(0, 240, 240, 3, 0, 120, 116, bytes([0x62]) * 32)
    p = pending_head(1, 120 + 2 * 1004, 120 + 2 * 1004)  # live = 120 + sum(4 + L)
    return h + log_head(False) + e + log_head(True) + x + y + p


def view_state(profile, context, direction, revision=0, floor=0, processed=(0, 0), cursor=(0, 0),
               directory=(), counters=(0, 0, 0, 0, 0, 0)):
    out = b'SRV2MSG\0' + u16(2) + profile + u64(revision) + context + u16(direction) + u64(floor)
    out += u64(processed[0]) + u64(processed[1]) + u64(cursor[0]) + u64(cursor[1])
    out += u16(len(directory))
    for logical, payload, deadline, offset, length, digest in directory:
        out += logical + payload + u64(deadline) + u64(offset) + u32(length) + digest
    q, j, unrecorded, day, records, day_bytes = counters
    return out + u64(q) + u64(j) + u64(unrecorded) + u32(day) + u16(records) + u32(day_bytes)


def populated_view(profile):
    directory = (
        (bytes([0x71]) * 32, bytes([0x72]) * 32, 5000, 120, 1000, bytes([0x73]) * 32),
        (bytes([0x74]) * 32, bytes([0x75]) * 32, 6000, 1124, 1000, bytes([0x76]) * 32),
    )
    return view_state(profile, bytes([1]) * 32, 0x8300, 9, 123456, (5, 4), (3, 2), directory,
                      (1, 2, 3, 4, 5, 335))


def dev_authority():
    return b'SRDEVKEY\0\x01' + bytes([7]) * 384


def network_authority(profile):
    out = b'SRNETKEY\0\x01' + profile + u16(0) + u16(0) + bytes([10]) * 32 + bytes([11]) * 32
    out += u64(100) + bytes([1]) * 32 + bytes([2]) * 64 + bytes([3]) * 64 + bytes([4]) * 32
    for b in (5, 6, 7, 8, 9):
        out += bytes([b]) * 32
    for c, direction in ((1, 0x8300), (2, 0x8301)):
        out += bytes([c]) * 32 + u16(direction) + bytes([c + 5]) * 48 + bytes([c + 6]) * 32 + u16(0)
    out += bytes([12]) * 32 + bytes([13]) * 32
    assert len(out) == 774
    return out


def root(profile, version, views, s_plain):
    context = b'SRV2ENC\0' + u16(version) + profile + NAMESPACE + INCARNATION
    wrapped = sha(context)[:16] + R
    header = context + u32(len(wrapped)) + wrapped
    key = subkey(b'root')

    def frame(letter, k, plain):
        n, length = nonce(k), u32(len(plain) + 16)
        return n + length + encrypt(key, n, header + letter + n + length, plain)

    s_frame = frame(b'S', 0, s_plain)
    h_plain = u16(1) + bytes([len(views)]) + b''.join(bytes([v]) + heads for v, heads in views)
    h_plain += sha(s_frame)
    return header + frame(b'H', 1, h_plain) + s_frame


def reference_root(profile, heads, view):
    authority = dev_authority()
    s_plain = u16(2) + u32(len(authority)) + authority + view + EMPTY_FRAME
    return root(profile, 3, [(0, heads)], s_plain)


def network_root(profile):
    authority = network_authority(profile)
    s_plain = b'SRNETBND\0\x02' + profile + u64(0) + u32(len(authority)) + authority
    for c, direction in ((1, 0x8300), (2, 0x8301)):
        v = view_state(profile, bytes([c]) * 32, direction)
        s_plain += u32(len(v)) + v
    return root(profile, 4, [(1, EMPTY_HEADS), (2, EMPTY_HEADS)], s_plain + EMPTY_FRAME)


def scenarios(profile):
    rows = [
        ('subkey_root', subkey(b'root')),
        ('subkey_log_h0', subkey(b'log-h\x00')),
        ('subkey_log_e2', subkey(b'log-e\x02')),
        ('subkey_idx_x1', subkey(b'idx-x\x01')),
        ('subkey_idx_y2', subkey(b'idx-y\x02')),
        ('subkey_pnd0', subkey(b'pnd\x00')),
        ('subkey_fp1', subkey(b'fp\x01')),
        ('guard', b'SRV2GRD\0' + u16(1) + profile + NAMESPACE),
        ('reference_empty_root',
         reference_root(profile, EMPTY_HEADS, view_state(profile, bytes([1]) * 32, 0x8300))),
        ('reference_populated_root', reference_root(profile, populated_heads(), populated_view(profile))),
        ('network_empty_root', network_root(profile)),
    ]
    assert len(rows[7][1]) == 82
    return rows


def vectors():
    out = []
    for line in (ROOT / 'test-vectors/store-v1.tsv').read_text().splitlines():
        name, value = line.split('\t')
        if name.endswith('_populated'):
            continue
        profile = bytes.fromhex(value)[10:50]
        for row, data in scenarios(profile):
            out.append('%s_%s\t%s\n' % (name, row, data.hex()))
    return ''.join(out).encode()


if __name__ == '__main__':
    value = vectors()
    sums = (hashlib.sha384(value).hexdigest() + '  store-root-v1.tsv\n').encode()
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if DEST.read_bytes() == value and SUMS.read_bytes() == sums else 1)
    if sys.argv[1:]:
        raise SystemExit('usage: store_root.py [--check]')
    DEST.write_bytes(value)
    SUMS.write_bytes(sums)
