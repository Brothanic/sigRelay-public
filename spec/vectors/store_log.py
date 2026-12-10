"""STORE-HISTORY C4 log vectors (design §1.3, §1.4, §1.15), generated independently of Rust.

Public synthetic inputs only, both wire profiles. Reuses the integer XChaCha20-Poly1305 of
protected_store.py and hashlib's SHA-384; this is a vector generator, never production crypto.
Namespace 08*32, incarnation 01*32, log key 42*32. Nonce k (k = 0, 1, ... per scenario) is the
first 24 bytes of SHA-384(b'SRV2TESTNONCE' || u64 k). Record i of length m has plaintext
bytes((31*i + 7*k + 1) % 256 for k in range(m)). Header kind bytes are the ASCII file letters
and views are 0/1/2 (manager clarification, 2026-11-21).

Rows (name, hex value), per profile prefix:
  segment_header_v2_e_7, meta_header_v1_q    the 120- and 128-byte headers
  leaf_digest, node_digest                   one SRV2LEAF and one SRV2NODE digest
  seal_record                                a kind-2 seal plaintext
  receive_frame_both, receive_frame_replay   kind-1 receive frame plaintexts (§1.5): contents
                                             0b11 (logical v1 ‖ u64 payload max ‖ replay v1)
                                             and the live replay-only 0b10
  receive_frame_mask_01, receive_frame_mask_00
                                             retired or unassigned contents; readers refuse
                                             them as corrupt (8)
  h7_head, h7_segment0, h7_meta              a 7-record h log, files in full
  e_head, e_seal_frame, e_evicted_head, e_file_<name>
                                             an e log through one rollover, then one eviction
  j_head, j_evicted, j_file_<name>           a j log past the 8 MiB window
  e_file_* and j_file_* hold u64 length || SHA-384 of each live file.
"""
import hashlib
from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from protected_store import encrypt  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / 'test-vectors/store-log-v1.tsv'
SUMS = ROOT / 'test-vectors/store-log-v1.sha384'
NAMESPACE = bytes([8]) * 32
INCARNATION = bytes([1]) * 32
KEY = bytes([0x42]) * 32
LIMIT = {'h': 64 << 20, 'q': 64 << 20, 'e': 1 << 20, 'j': 1 << 20}
WINDOW = 8 << 20
HORIZON = 31 * 86_400_000
SEAL = 73


def sha(*parts):
    return hashlib.sha384(b''.join(parts)).digest()


def plaintext(i, m):
    return bytes((31 * i + 7 * k + 1) % 256 for k in range(m))


class Nonces:
    def __init__(self):
        self.k = 0

    def next(self):
        value = sha(b'SRV2TESTNONCE', struct.pack('>Q', self.k))[:24]
        self.k += 1
        return value


def common(profile, magic, view, kind):
    return magic + struct.pack('>H', 1) + profile + NAMESPACE + INCARNATION + bytes([view, ord(kind)])


class Log:
    """The log as the design states it, with plain Python state instead of reads."""

    def __init__(self, profile, view, kind):
        self.profile, self.view, self.kind = profile, view, kind
        self.files = {}
        self.n = self.tail = self.tail_len = self.fls = self.fli = self.aux1 = self.aux2 = 0
        self.peaks = []
        self.where = []  # per record: (segment, offset, L, plaintext)
        self.nonces = Nonces()

    def seg_header(self, s):
        return common(self.profile, b'SRV2LOG\0', self.view, self.kind) + struct.pack('>I', s)

    def meta_header(self):
        return common(self.profile, b'SRV2META', self.view, self.kind) + bytes(12)

    def seg_name(self, s):
        return 'v%d-%s-%08x.seg' % (self.view, self.kind, s)

    def meta_name(self):
        return 'v%d-%s.meta' % (self.view, self.kind)

    def place(self, length, reserve):
        if self.n == 0:
            return 0, 120
        if self.tail_len + 4 + length + reserve <= LIMIT[self.kind]:
            return self.tail, self.tail_len
        return self.tail + 1, 120

    def put(self, segment, offset, plain):
        length = len(plain) + 40
        aad = self.seg_header(segment) + struct.pack('>QII', self.n, offset, length)
        nonce = self.nonces.next()
        frame = struct.pack('>I', length) + nonce + encrypt(KEY, nonce, aad, plain)
        name = self.seg_name(segment)
        if offset == 120:
            self.files[name] = bytearray(self.seg_header(segment))
        assert len(self.files[name]) == offset
        self.files[name] += frame
        leaf = sha(b'SRV2LEAF', bytes([self.view, ord(self.kind)]),
                   struct.pack('>QII', self.n, segment, offset), frame)[:32]
        entries = leaf + struct.pack('>IIII', segment, offset, length, 1)
        digest, m = leaf, self.n
        while m & 1:
            digest = sha(b'SRV2NODE', self.peaks.pop(), digest)[:32]
            entries += digest + bytes(16)
            m >>= 1
        self.peaks.append(digest)
        if self.n == 0:
            self.files[self.meta_name()] = bytearray(self.meta_header())
        self.files[self.meta_name()] += entries
        self.where.append((segment, offset, length, plain))
        self.n += 1
        self.tail, self.tail_len = segment, offset + 4 + length
        return frame

    def head(self):
        out = struct.pack('>QII', self.n, self.tail, self.tail_len)
        if self.kind in 'ej':
            out += struct.pack('>IQQQ', self.fls, self.fli, self.aux1, self.aux2)
        return out + b''.join(self.peaks)

    def append_receive(self, plain, deadline, y_per_record):
        """Returns the seal frame when this append sealed the tail first."""
        segment, offset = self.place(len(plain) + 40, SEAL)
        fresh = self.n == 0 or segment != self.tail
        sealed = None
        if self.n and segment != self.tail:
            first = next(i for i, w in enumerate(self.where) if w[0] == self.tail)
            records = self.n - first
            record = b'\x02' + struct.pack('>IQIQI', self.tail, first, records, self.aux1, y_per_record * records)
            sealed = self.put(self.tail, self.tail_len, record)
        self.put(segment, offset, plain)
        self.aux1 = deadline if fresh else max(self.aux1, deadline)
        return sealed

    def evict_receive(self, floor):
        if self.fls == self.tail:
            return None
        index = max(i for i, w in enumerate(self.where) if w[0] == self.fls)
        record = self.where[index][3]
        kind, segment, first, records, deadline, y_written = struct.unpack('>BIQIQI', record)
        assert (kind, segment, first, first + records) == (2, self.fls, self.fli, index)
        if deadline + HORIZON >= floor:
            return None
        self.fls, self.fli = self.fls + 1, index + 1
        return y_written

    def append_junk(self, plain):
        old = self.fls
        self.put(*self.place(len(plain) + 40, 0), plain)
        self.aux1 += 4 + len(plain) + 40
        evicted = 0
        while self.aux1 - self.aux2 > WINDOW and self.fli < self.n - 1:
            self.aux2 += 4 + self.where[self.fli][2]
            self.fli += 1
            evicted += 1
        if evicted:
            self.fls = self.where[self.fli][0]
        for s in range(old, self.fls):
            del self.files[self.seg_name(s)]
        return evicted


def file_rows(prefix, log):
    return [(prefix + name, struct.pack('>Q', len(data)) + sha(bytes(data)))
            for name, data in sorted(log.files.items())]


def receive_frames():
    deadline = 0x0102030405060708
    logical = (bytes([0x31]) * 32 + bytes([0x32]) * 32 + struct.pack('>H', 0x8000)
               + bytes([0x33]) * 48 + struct.pack('>Q', deadline))
    replay = bytes([0x34]) * 32 + bytes([0x35]) * 32 + struct.pack('>Q', deadline)
    payload_max = struct.pack('>Q', deadline + 1)
    assert len(logical) == 122 and len(replay) == 72
    return [
        ('receive_frame_both', bytes([1, 3]) + logical + payload_max + replay),
        ('receive_frame_replay', bytes([1, 2]) + replay),
        ('receive_frame_mask_01', bytes([1, 1]) + logical + payload_max),
        ('receive_frame_mask_00', bytes([1, 0])),
    ]


def scenarios(profile):
    rows = [
        ('segment_header_v2_e_7', Log(profile, 2, 'e').seg_header(7)),
        ('meta_header_v1_q', Log(profile, 1, 'q').meta_header()),
        ('leaf_digest', sha(b'SRV2LEAF', bytes([1, ord('q')]), struct.pack('>QII', 5, 3, 1234),
                            bytes(range(200)))[:32]),
        ('node_digest', sha(b'SRV2NODE', bytes([0x11]) * 32, bytes([0x22]) * 32)[:32]),
        ('seal_record', b'\x02' + struct.pack('>IQIQI', 3, 0x0102030405060708, 4227, 2**63 + 5, 12681)),
    ] + receive_frames()
    h = Log(profile, 0, 'h')
    for i, m in enumerate([1, 2, 100, 16423, 3, 4096, 257]):
        h.put(*h.place(m + 40, 0), plaintext(i, m))
    rows += [('h7_head', h.head()), ('h7_segment0', bytes(h.files[h.seg_name(0)])),
             ('h7_meta', bytes(h.files[h.meta_name()]))]
    e = Log(profile, 2, 'e')
    seal = None
    while seal is None:  # until the append that seals segment 0, then two more
        seal = e.append_receive(plaintext(e.n, 204), 1_000_000 + (e.n * 7919) % 5000, 3)
    for _ in range(2):
        assert e.append_receive(plaintext(e.n, 204), 1_000_000 + (e.n * 7919) % 5000, 3) is None
    rows += [('e_head', e.head()), ('e_seal_frame', seal)] + file_rows('e_file_', e)
    seal_index = max(i for i, w in enumerate(e.where) if w[0] == 0)
    floor = struct.unpack('>BIQIQI', e.where[seal_index][3])[4] + HORIZON + 1
    assert e.evict_receive(floor - 1) is None  # horizon equal to the floor: kept
    y = e.evict_receive(floor)
    rows += [('e_evicted_head', e.head() + struct.pack('>I', y))]
    j = Log(profile, 1, 'j')
    evicted = 0
    for i in range(420):
        evicted += j.append_junk(plaintext(i, 32790 - (i * 4099) % 20000))
    rows += [('j_head', j.head()), ('j_evicted', struct.pack('>Q', evicted))] + file_rows('j_file_', j)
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
    sums = (hashlib.sha384(value).hexdigest() + '  store-log-v1.tsv\n').encode()
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if DEST.read_bytes() == value and SUMS.read_bytes() == sums else 1)
    if sys.argv[1:]:
        raise SystemExit('usage: store_log.py [--check]')
    DEST.write_bytes(value)
    SUMS.write_bytes(sums)
