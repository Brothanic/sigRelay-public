"""STORE-HISTORY C5 keyed-trie reference (design §1.7, §1.15), independent of Rust.

The trie format and algorithms in plain Python: frozen tag bytes, HMAC keys, entries,
leaf/internal pages, the 120-byte generation header, the 80-byte head, sealed page
frames and digests, copy-on-write batch inserts (dead-entry drops, insert-or-replace
by identity, splits, terminal collisions), lookups, exact compaction and bulk load.
store_trie.py drives it to produce test-vectors/store-trie-v1.tsv.

AEAD is the integer XChaCha20-Poly1305 of protected_store.py (a vector generator,
never production crypto); SHA-384 and HMAC come from hashlib/hmac.
"""
import hashlib
import hmac
import importlib.util
from pathlib import Path
import struct

_spec = importlib.util.spec_from_file_location('protected_store', Path(__file__).with_name('protected_store.py'))
_aead = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_aead)

TAGS = {'pid': 1, 'qdg': 2, 'lid': 3, 'lpl': 4, 'rpl': 5, 'jnk': 6}
DOMAIN_OF = {v: k for k, v in TAGS.items()}
KIND_OF = {'pid': b'x', 'qdg': b'x', 'lid': b'y', 'lpl': b'y', 'rpl': b'y', 'jnk': b'y'}
LOG_OF = {'pid': 'h', 'qdg': 'q', 'lid': 'e', 'lpl': 'e', 'rpl': 'e', 'jnk': 'j'}
IDENTITY_LEN = {'pid': 32, 'qdg': 48, 'lid': 32, 'lpl': 32, 'rpl': 64, 'jnk': 48}
HEADER = 120
# One encoded entry (key, tag, u56 index): every entry occupies at least this many live bytes.
ENTRY = 24
LIMIT = 2 ** 56
VIEWS = (0, 1, 2)  # reference, network outgoing, network incoming (design §1.1)
CONTEXT = (bytes([0x11]) * 8, bytes([0x22]) * 32, bytes([0x08]) * 32, bytes([0x01]) * 32)


class Reject(Exception):
    """A refusal of the trie."""


class Corrupt(Reject):
    """Stored data fails a bound, layout, digest, AEAD or count check."""


class Invalid(Reject):
    """The caller's input breaks a format limit or an identity rule; nothing written."""


def u16(n): return struct.pack('>H', n)
def u32(n): return struct.pack('>I', n)
def u64(n): return struct.pack('>Q', n)


def nibble(key, depth):
    return key[depth // 2] >> 4 if depth % 2 == 0 else key[depth // 2] & 15


def capacity(depth):
    return 16 if depth >= 32 else 128


def hmac_key(kfp, domain, identity):
    return hmac.new(kfp, domain.encode() + identity, hashlib.sha384).digest()[:16]


def entry_bytes(e):
    """key(16) || u8 tag || u56 index. An index of 2^56 or more does not fit: Invalid,
    never encoded with its high byte dropped (IMPLB-ASTRA-03)."""
    key, tag, index = e
    if not 0 <= index < LIMIT:
        raise Invalid()
    return key + bytes([tag]) + u64(index)[1:]


def check_view(view):
    """Only the views of §1.1 can be named, written or read (IMPLB-ASTRA-05)."""
    if view not in VIEWS:
        raise Invalid()


def check_ranges(ranges):
    """Every live range has first <= n, and the permanent logs h and q start at 0; a
    malformed range is refused before anything is read or written."""
    if any(first > n for first, n in ranges.values()) or ranges['h'][0] or ranges['q'][0]:
        raise Invalid()


def header(view, kind, generation):
    check_view(view)
    tup, env, ns, inc = CONTEXT
    return b'SRV2IDX\0' + u16(1) + tup + env + ns + inc + bytes([view]) + kind + u32(generation)


def leaf_plain(depth, entries):
    return bytes([0, depth]) + u16(len(entries)) + b''.join(entry_bytes(e) for e in entries)


def internal_plain(depth, children):
    bitmap, body = 0, b''
    for c, ref in enumerate(children):
        if ref is not None:
            bitmap |= 1 << c
            body += u64(ref[0]) + u32(ref[1]) + ref[2]
    return bytes([1, depth]) + u16(bitmap) + body


def aad(hdr, offset, length):
    return hdr + u64(offset) + u32(length)


def seal(kidx, hdr, offset, nonce, plain):
    length = len(plain) + 40
    return u32(length) + nonce + _aead.encrypt(kidx, nonce, aad(hdr, offset, length), plain)


def digest(kind, view, generation, offset, frame):
    check_view(view)
    return hashlib.sha384(b'SRV2PAGE' + kind + bytes([view]) + u32(generation) + u64(offset) + frame).digest()[:32]


_OPENED = {}


def open_frame(kidx, hdr, offset, frame):
    """Decrypt by keystream XOR, then authenticate by resealing; memoized by input."""
    memo = hashlib.sha384(kidx + hdr + u64(offset) + frame).digest()
    if memo not in _OPENED:
        length = struct.unpack('>I', frame[:4])[0]
        nonce, sealed = frame[4:28], frame[28:]
        if len(sealed) < 16:
            raise Corrupt()
        a = aad(hdr, offset, length)
        plain = _aead.encrypt(kidx, nonce, a, sealed[:-16])[:-16]
        if _aead.encrypt(kidx, nonce, a, plain) != sealed:
            raise Corrupt()
        _OPENED[memo] = plain
    return _OPENED[memo]


class Head:
    FIELDS = ('generation', 'committed', 'live', 'entries', 'dangling', 'root_offset', 'root_length', 'root_digest')

    def __init__(self, *values):
        values = values or (0, 0, 0, 0, 0, 0, 0, bytes(32))
        for name, value in zip(self.FIELDS, values):
            setattr(self, name, value)

    def encode(self):
        return (u32(self.generation) + u64(self.committed) + u64(self.live) + u64(self.entries)
                + u64(self.dangling) + u64(self.root_offset) + u32(self.root_length) + self.root_digest)

    def empty(self):
        return self.committed == 0

    def root(self):
        return (self.root_offset, self.root_length, self.root_digest)

    def validate(self):
        if self.empty():
            if self.encode() != bytes(80):
                raise Corrupt()
            return
        if (self.root_offset < HEADER or not 44 <= self.root_length <= 3116
                or self.root_offset + 4 + self.root_length > self.committed
                or self.live < HEADER + 4 + self.root_length or self.live > self.committed
                or self.entries > (self.live - HEADER) // ENTRY):
            raise Corrupt()

    def copy(self):
        return Head(*[getattr(self, f) for f in self.FIELDS])


def same_prefix(a, b, depth):
    return all(nibble(a, d) == nibble(b, d) for d in range(min(depth, 32)))


def check_collisions(entries, error):
    run, previous = 0, None
    for key, _, _ in entries:
        run = run + 1 if key == previous else 1
        previous = key
        if run > 16:
            raise error()


def decode_page(plain, depth, path, kind, ranges):
    if len(plain) < 2 or plain[1] != depth or depth > 32:
        raise Corrupt()
    body = plain[4:]
    if plain[0] == 0 and len(plain) >= 4:
        count = struct.unpack('>H', plain[2:4])[0]
        if count > capacity(depth) or len(body) != 24 * count or (count == 0 and depth != 0):
            raise Corrupt()
        entries = []
        for i in range(count):
            raw = body[24 * i:24 * i + 24]
            e = (raw[:16], raw[16], int.from_bytes(raw[17:], 'big'))
            domain = DOMAIN_OF.get(e[1])
            if (domain is None or KIND_OF[domain] != kind or e[2] >= ranges[LOG_OF[domain]][1]
                    or not same_prefix(e[0], path, depth) or (entries and entries[-1] >= e)):
                raise Corrupt()
            entries.append(e)
        check_collisions(entries, Corrupt)
        return ('leaf', entries)
    if plain[0] == 1 and depth < 32 and len(plain) >= 4:
        bitmap = struct.unpack('>H', plain[2:4])[0]
        if bitmap == 0 or len(body) != 44 * bin(bitmap).count('1'):
            raise Corrupt()
        children, at = [None] * 16, 0
        for c in range(16):
            if bitmap >> c & 1:
                children[c] = (int.from_bytes(body[at:at + 8], 'big'), int.from_bytes(body[at + 8:at + 12], 'big'),
                               body[at + 12:at + 44])
                at += 44
        return ('internal', children)
    raise Corrupt()


def live(ranges, e):
    first, n = ranges[LOG_OF[DOMAIN_OF[e[1]]]]
    return first <= e[2] < n


class Trie:
    """One trie of one view, over an in-memory generation store."""

    def __init__(self, kind, view, kidx, keyfn):
        check_view(view)
        self.kind, self.view, self.kidx, self.keyfn = kind, view, kidx, keyfn
        self.files = {}
        self.nonces = 0

    def key(self, domain, identity):
        if KIND_OF[domain] != self.kind or len(identity) != IDENTITY_LEN[domain]:
            raise Invalid()
        return self.keyfn(domain, identity)

    def nonce(self):
        self.nonces += 1
        return (self.nonces - 1).to_bytes(24, 'big')

    def load(self, head, ranges, ref, depth, path):
        offset, length, want = ref
        if offset < HEADER or offset + 4 + length > head.committed or not 44 <= length <= 3116:
            raise Corrupt()
        data = self.files.get(head.generation, b'')
        frame = bytes(data[offset:offset + 4 + length])
        if len(frame) != 4 + length or frame[:4] != u32(length):
            raise Corrupt()
        if digest(self.kind, self.view, head.generation, offset, frame) != want:
            raise Corrupt()
        plain = open_frame(self.kidx, header(self.view, self.kind, head.generation), offset, frame)
        return decode_page(plain, depth, path, self.kind, ranges)

    def name(self, generation):
        return 'v%d-%s-%08x.idx' % (self.view, self.kind.decode(), generation)

    def create(self, generation):
        if generation in self.files:
            raise AssertionError('scenario bug')
        self.files[generation] = bytearray(header(self.view, self.kind, generation))


class Writer:
    """Frames at increasing offsets of one generation; pages post-order."""

    def __init__(self, trie, generation, start):
        self.trie, self.generation, self.cursor, self.written = trie, generation, start, 0
        self.hdr = header(trie.view, trie.kind, generation)
        self.out = b''
        self.start = start

    def page(self, plain):
        frame = seal(self.trie.kidx, self.hdr, self.cursor, self.trie.nonce(), plain)
        ref = (self.cursor, len(frame) - 4, digest(self.trie.kind, self.trie.view, self.generation, self.cursor, frame))
        self.cursor += len(frame)
        self.written += len(frame)
        self.out += frame
        return ref

    def node(self, node, depth):
        if node[0] == 'stored':
            return node[1]
        if node[0] == 'leaf':
            return self.page(leaf_plain(depth, node[1]))
        refs = [None if child is None else self.node(child, depth + 1) for child in node[1]]
        return self.page(internal_plain(depth, refs))

    def flush(self):
        data = self.trie.files[self.generation]
        if self.start > len(data):
            raise AssertionError('scenario bug')
        data[self.start:self.start + len(self.out)] = self.out


def shape(entries, depth):
    if len(entries) <= capacity(depth):
        return ['leaf', entries]
    if depth >= 32:
        raise Corrupt()
    groups = [[] for _ in range(16)]
    for e in entries:
        groups[nibble(e[0], depth)].append(e)
    return ['inner', [shape(g, depth + 1) if g else None for g in groups]]


class Batch:
    """One copy-on-write batch: touched pages loaded, rewritten in memory, written once."""

    def __init__(self, trie, head, ranges, targets):
        self.trie, self.head, self.ranges, self.targets = trie, head, ranges, targets
        self.entries, self.dropped, self.freed = head.entries, 0, 0

    def open(self, ref, depth, path):
        page = self.trie.load(self.head, self.ranges, ref, depth, path)
        self.freed += 4 + ref[1]
        if page[0] == 'internal':
            return ['inner', [None if r is None else ['stored', r] for r in page[1]]]
        kept = [e for e in page[1] if live(self.ranges, e)]
        dropped = len(page[1]) - len(kept)
        if dropped > self.entries:
            raise Corrupt()
        self.dropped += dropped
        self.entries -= dropped
        return ['leaf', kept]

    def insert(self, node, depth, entry, domain, identity):
        if node[0] == 'stored':
            node[:] = self.open(node[1], depth, entry[0])
        if node[0] == 'inner':
            c = nibble(entry[0], depth)
            if node[1][c] is None:
                node[1][c] = ['leaf', [entry]]
                self.entries += 1
            else:
                self.insert(node[1][c], depth + 1, entry, domain, identity)
            return
        self.leaf(node[1], entry, domain, identity)
        if len(node[1]) > capacity(depth):
            node[:] = shape(node[1], depth)

    def leaf(self, entries, entry, domain, identity):
        found = None
        for i, e in enumerate(entries):
            if e[0] == entry[0] and e[1] == entry[1]:
                status = self.targets.same(domain, e[2], identity)
                if status is not None:
                    if found is not None:
                        raise Corrupt()
                    found = (i, status)
        if found is None:
            self.entries += 1
        else:
            is_live, consistent = found[1]
            if (domain in ('pid', 'qdg', 'jnk') or (domain in ('lid', 'rpl') and is_live)
                    or (domain == 'lpl' and is_live and not consistent)):
                raise Invalid()
            del entries[found[0]]
        if entry in entries:
            raise Invalid()
        entries.append(entry)
        entries.sort()
        check_collisions(entries, Invalid)


def insert(trie, head, ranges, batch, targets):
    check_ranges(ranges)
    head.validate()
    if not batch:
        return head
    work = Batch(trie, head, ranges, targets)
    root = None if head.empty() else ['stored', head.root()]
    for domain, identity, index in batch:
        entry = (trie.key(domain, identity), TAGS[domain], index)
        first, n = ranges[LOG_OF[domain]]
        if index >= LIMIT or not first <= index < n:
            raise Invalid()
        if root is None:
            root = ['leaf', [entry]]
            work.entries += 1
        else:
            work.insert(root, 0, entry, domain, identity)
    if head.empty():
        trie.create(0)
        start, live_bytes = HEADER, HEADER
    else:
        start, live_bytes = head.committed, head.live
    writer = Writer(trie, head.generation, start)
    ref = writer.node(root, 0)
    writer.flush()
    if live_bytes < work.freed:
        raise Corrupt()
    out = Head(head.generation, writer.cursor, live_bytes - work.freed + writer.written, work.entries,
               max(head.dangling - work.dropped, 0), *ref)
    out.validate()
    return out


def find(trie, head, ranges, domain, identity, targets):
    check_ranges(ranges)
    key = trie.key(domain, identity)
    head.validate()
    if head.empty():
        return None
    ref, depth = head.root(), 0
    first, n = ranges[LOG_OF[domain]]
    while True:
        page = trie.load(head, ranges, ref, depth, key)
        if page[0] == 'internal':
            ref = page[1][nibble(key, depth)]
            if ref is None:
                return None
            depth += 1
            continue
        hit = None
        for e in page[1]:
            if e[0] == key and e[1] == TAGS[domain] and first <= e[2] < n:
                status = targets.same(domain, e[2], identity)
                if status is not None:
                    if hit is not None:
                        raise Corrupt()
                    hit = (e[2], status)
        return hit


def rebuild(trie, generation, entries):
    root = shape(entries, 0)
    trie.create(generation)
    writer = Writer(trie, generation, HEADER)
    ref = writer.node(root, 0)
    writer.flush()
    out = Head(generation, writer.cursor, writer.cursor, len(entries), 0, *ref)
    out.validate()
    return out


def bulk_load(trie, ranges, entries):
    # Every check runs before the generation is created: a refusal writes nothing.
    check_ranges(ranges)
    for e in entries:
        domain = DOMAIN_OF.get(e[1])
        if domain is None or KIND_OF[domain] != trie.kind or e[2] >= LIMIT or not live(ranges, e):
            raise Invalid()
    entries = sorted(entries)
    if len(set(entries)) != len(entries):
        raise Invalid()
    check_collisions(entries, Invalid)
    if not entries:
        return Head()
    return rebuild(trie, 0, entries)


def compact(trie, head, ranges):
    check_ranges(ranges)
    head.validate()
    if head.empty():
        return head
    kept, dropped = [], [0]

    def walk(ref, depth, path):
        page = trie.load(head, ranges, ref, depth, path)
        if page[0] == 'leaf':
            for e in page[1]:
                if live(ranges, e):
                    kept.append(e)
                else:
                    dropped[0] += 1
            return
        for c, child in enumerate(page[1]):
            if child is not None:
                p = bytearray(path)
                p[depth // 2] = (p[depth // 2] & 0x0f) | (c << 4) if depth % 2 == 0 else (p[depth // 2] & 0xf0) | c
                walk(child, depth + 1, bytes(p))

    walk(head.root(), 0, bytes(16))
    if len(kept) + dropped[0] != head.entries:
        raise Corrupt()
    return rebuild(trie, head.generation + 1, kept)


def needs_compaction(head):
    return head.committed > 2 * head.live + 4 * 1024 * 1024 or head.dangling > head.entries // 2
