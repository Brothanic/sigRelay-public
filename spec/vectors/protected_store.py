"""Frozen SRV2ENC v1 fixtures, generated independently of Rust and its AEAD.

Public synthetic inputs only. Integer ChaCha20/HChaCha20/Poly1305 per RFC 8439
and XChaCha construction; this is a vector generator, never production crypto.
The opaque test wrapping provider returns b'public root handle' and opens root
02*32 regardless of context. RNG calls return incarnation 01*32, root 02*32,
nonce 03*24. Namespace 08*32; authority b'public authority fixture'.
"""
import hashlib
from pathlib import Path
import struct
import sys

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / 'test-vectors/protected-v1.tsv'
SUMS = ROOT / 'test-vectors/protected-v1.sha384'


def words(value):
    return list(struct.unpack('<' + 'I' * (len(value) // 4), value))


def rounds(state):
    x = list(state)
    for _ in range(10):
        for a, b, c, d in [(0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15),
                           (0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14)]:
            for u, v, w, rotation in [(a, b, d, 16), (c, d, b, 12), (a, b, d, 8), (c, d, b, 7)]:
                x[u] = (x[u] + x[v]) & 0xffffffff
                n = x[w] ^ x[u]
                x[w] = ((n << rotation) | (n >> (32 - rotation))) & 0xffffffff
    return x


def block(key, nonce, counter):
    state = words(b'expand 32-byte k' + key) + [counter] + words(nonce)
    return struct.pack('<16I', *[(a + b) & 0xffffffff for a, b in zip(rounds(state), state)])


def encrypt(key, nonce, aad, plain):
    h = rounds(words(b'expand 32-byte k' + key + nonce[:16]))
    subkey = struct.pack('<8I', *[h[i] for i in (0, 1, 2, 3, 12, 13, 14, 15)])
    iv = bytes(4) + nonce[16:]
    stream = b''.join(block(subkey, iv, i + 1) for i in range((len(plain) + 63) // 64))
    ciphertext = bytes(a ^ b for a, b in zip(plain, stream))
    polykey = block(subkey, iv, 0)[:32]
    r = int.from_bytes(polykey[:16], 'little') & 0x0ffffffc0ffffffc0ffffffc0fffffff
    s = int.from_bytes(polykey[16:], 'little')
    mac = aad + bytes(-len(aad) % 16) + ciphertext + bytes(-len(ciphertext) % 16)
    mac += struct.pack('<QQ', len(aad), len(ciphertext))
    accumulator = 0
    for i in range(0, len(mac), 16):
        accumulator = ((accumulator + int.from_bytes(mac[i:i + 16] + b'\x01', 'little')) * r) % (2**130 - 5)
    return ciphertext + ((accumulator + s) % 2**128).to_bytes(16, 'little')


def vectors():
    rows = []
    # Consume only the independently specified, frozen empty SRV2MSG v1 inputs.
    for line in (ROOT / 'test-vectors/store-v1.tsv').read_text().splitlines():
        name, value = line.split('\t')
        if name.endswith('_populated'):
            continue
        snapshot = bytes.fromhex(value)
        authority = b'public authority fixture'
        plain = struct.pack('>HI', 1, len(authority)) + authority + snapshot
        wrapped = b'public root handle'
        aad = b'SRV2ENC\0' + snapshot[8:50] + bytes([8]) * 32 + bytes([1]) * 32
        aad += struct.pack('>I', len(wrapped)) + wrapped + bytes([3]) * 24 + struct.pack('>I', len(plain) + 16)
        blob = aad + encrypt(bytes([2]) * 32, bytes([3]) * 24, aad, plain)
        rows.append(name + '\t' + blob.hex() + '\n')
    return ''.join(rows).encode()


if __name__ == '__main__':
    value = vectors()
    sums = (hashlib.sha384(value).hexdigest() + '  protected-v1.tsv\n').encode()
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if DEST.read_bytes() == value and SUMS.read_bytes() == sums else 1)
    if sys.argv[1:]:
        raise SystemExit('usage: protected_store.py [--check]')
    DEST.write_bytes(value)
    SUMS.write_bytes(sums)
