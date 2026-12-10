"""STORE-HISTORY C5 keyed-trie vectors (design §1.7, §1.15), independent of Rust.

Drives the independent Python reference (store_trie_ref.py) and records
test-vectors/store-trie-v1.tsv: the format rows (tags, keys, entries, nibbles,
generation headers, heads, pages, sealed frames) and scripted scenarios
(copy-on-write batch inserts, dead-entry drops, insert-or-replace by identity, splits,
terminal collisions, exact compaction, bulk load, corruption). The Rust test replays
every row byte for byte.

Public synthetic inputs only. Scenario nonces: the k-th nonce of a scenario is k as
24 big-endian bytes, k counting from 0.
"""
import hashlib
import importlib.util
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / 'test-vectors/store-trie-v1.tsv'
SUMS = ROOT / 'test-vectors/store-trie-v1.sha384'
_spec = importlib.util.spec_from_file_location('store_trie_ref', Path(__file__).with_name('store_trie_ref.py'))
_ref = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_ref)
CONTEXT, IDENTITY_LEN, LIMIT, TAGS, Head, Trie = (
    _ref.CONTEXT, _ref.IDENTITY_LEN, _ref.LIMIT, _ref.TAGS, _ref.Head, _ref.Trie)
Reject, Corrupt, Invalid = _ref.Reject, _ref.Corrupt, _ref.Invalid
bulk_load, compact, find, insert, needs_compaction = (
    _ref.bulk_load, _ref.compact, _ref.find, _ref.insert, _ref.needs_compaction)
digest, entry_bytes, header, hmac_key, internal_plain, leaf_plain, nibble, seal, u32 = (
    _ref.digest, _ref.entry_bytes, _ref.header, _ref.hmac_key, _ref.internal_plain, _ref.leaf_plain,
    _ref.nibble, _ref.seal, _ref.u32)


class Targets:
    """Scenario oracle: (domain, index) -> (identity, live, consistent). Reading a
    target the scenario did not define (for example an evicted frame) is an error."""

    def __init__(self):
        self.table = {}

    def same(self, domain, index, identity):
        row = self.table.get((domain, index))
        if row is None:
            raise Corrupt()
        return (row[1], row[2]) if row[0] == identity else None


def ident(domain, i, salt=b''):
    full = hashlib.sha384(salt + domain.encode() + u32(i)).digest()
    return (full + full)[:IDENTITY_LEN[domain]]


def refusal_name(refusal):
    return 'corrupt' if isinstance(refusal, Corrupt) else 'invalid'


def items(batch):
    return ' '.join('%s:%s:%d' % (d, i.hex(), n) for d, i, n in batch) or '-'


class Scenario:
    """Runs a scripted scenario on the reference and records every step as rows."""

    def __init__(self, rows, name, kind, view, kfp=None):
        self.rows, self.targets, self.table = rows, Targets(), {}
        kidx = hashlib.sha384(b'kidx' + name.encode()).digest()[:32]
        if kfp is None:
            keyfn = self.table_key
            mode = 'table'
        else:
            keyfn = (lambda d, i: hmac_key(kfp, d, i))
            mode = 'hmac:' + kfp.hex()
        self.trie = Trie(kind, view, kidx, keyfn)
        self.head = Head()
        self.ranges = {'h': (0, 0), 'q': (0, 0), 'e': (0, 0), 'j': (0, 0)}
        self.emit('begin', name, kind.decode(), view, kidx.hex(), mode)

    def emit(self, *fields):
        self.rows.append('sc\t' + ' '.join(str(f) for f in fields) + '\n')

    def table_key(self, domain, identity):
        if (domain, identity) not in self.table:
            raise Invalid()
        return self.table[(domain, identity)]

    def keymap(self, domain, identity, key):
        self.table[(domain, identity)] = key
        self.emit('keymap', domain, identity.hex(), key.hex())

    def set_ranges(self, **ranges):
        self.ranges.update(ranges)
        self.emit('ranges', *[v for log in 'hqej' for v in self.ranges[log]])

    def target(self, domain, index, identity, is_live=True, consistent=True):
        self.targets.table[(domain, index)] = (identity, is_live, consistent)
        self.emit('target', domain, index, identity.hex(), int(is_live), int(consistent))

    def untarget(self, domain, index):
        self.targets.table.pop((domain, index), None)
        self.emit('untarget', domain, index)

    def attempt(self, op, fn, *fields):
        try:
            self.head = fn()
            outcome = 'ok'
        except Reject as refusal:
            outcome = refusal_name(refusal)
        self.emit(op, outcome, *fields)
        self.expect()
        return outcome

    def insert(self, batch):
        return self.attempt('insert', lambda: insert(self.trie, self.head, self.ranges, batch, self.targets),
                            items(batch))

    def compact(self):
        self.emit('needs', int(needs_compaction(self.head)))
        return self.attempt('compact', lambda: compact(self.trie, self.head, self.ranges))

    def bulk(self, entries):
        self.trie.files = {}
        listing = ' '.join('%s:%d:%d' % (k.hex(), t, i) for k, t, i in entries) or '-'
        return self.attempt('bulk', lambda: bulk_load(self.trie, self.ranges, entries), listing)

    def dangling(self, n):
        self.head.dangling += n
        self.emit('dangling', n)

    def find(self, domain, identity):
        try:
            hit = find(self.trie, self.head, self.ranges, domain, identity, self.targets)
            result = 'absent' if hit is None else '%d:%d:%d' % (hit[0], int(hit[1][0]), int(hit[1][1]))
        except Reject as refusal:
            result = refusal_name(refusal)
        self.emit('find', domain, identity.hex(), result)
        return result

    def corrupt(self, generation, offset, xor):
        self.trie.files[generation][offset] ^= xor
        self.emit('corrupt', self.trie.name(generation), offset, xor)

    def expect(self):
        files = ' '.join('%s:%d:%s' % (self.trie.name(g), len(d), hashlib.sha384(bytes(d)).hexdigest())
                         for g, d in sorted(self.trie.files.items())) or '-'
        self.emit('expect', self.head.encode().hex(), files)

    def file(self, generation):
        self.emit('file', self.trie.name(generation), bytes(self.trie.files[generation]).hex())

    def end(self):
        self.emit('end')


KFP = hashlib.sha384(b'public fp key fixture').digest()[:32]


def scenario_x_basic(rows):
    s = Scenario(rows, 'x-basic', b'x', 0, KFP)
    s.set_ranges(h=(0, 20), q=(0, 5))
    for i in range(20):
        s.target('pid', i, ident('pid', i))
    for i in range(5):
        s.target('qdg', i, ident('qdg', i))
    s.insert([])
    for i in range(10):
        s.insert([('pid', ident('pid', i), i)])
    s.insert([('pid', ident('pid', 10), 10), ('pid', ident('pid', 11), 11), ('qdg', ident('qdg', 0), 0)])
    for i in (3, 10, 15):
        s.find('pid', ident('pid', i))
    s.find('qdg', ident('qdg', 0))
    s.insert([('pid', ident('pid', 3), 12)])        # present: a repeat, refused
    s.insert([('pid', ident('pid', 13), 25)])       # beyond n
    s.insert([('lid', ident('lid', 1), 1)])         # not an x domain
    s.insert([('pid', ident('pid', 1)[:31], 13)])   # wrong key-data length
    s.file(0)
    s.end()


def scenario_y_split(rows):
    s = Scenario(rows, 'y-split', b'y', 2, KFP)
    s.set_ranges(e=(0, 400))
    for i in range(400):
        s.target('lid', i, ident('lid', i))
    i, size = 0, 1
    while i < 300:
        s.insert([('lid', ident('lid', k), k) for k in range(i, min(i + size, 300))])
        i, size = i + size, size % 7 + 1
    for k in (0, 128, 150, 299, 350):
        s.find('lid', ident('lid', k))
    s.compact()
    for k in (0, 299):
        s.find('lid', ident('lid', k))
    s.insert([('lid', ident('lid', 300), 300), ('lid', ident('lid', 301), 301)])
    s.find('lid', ident('lid', 301))
    s.end()


def scenario_replace(rows):
    s = Scenario(rows, 'replace', b'y', 2, KFP)
    s.set_ranges(e=(0, 50), j=(0, 10))
    a, r, p, junk = ident('lid', 0), ident('rpl', 0), ident('lpl', 0), ident('jnk', 0)
    for n in range(8):
        s.target('lid', n, a)
        s.target('rpl', n, r)
        s.target('lpl', n, p)
    s.target('jnk', 0, junk)
    s.insert([('lid', a, 0)])
    s.insert([('lid', a, 1)])                       # live record: refused
    s.target('lid', 0, a, is_live=False)
    s.insert([('lid', a, 1)])                       # expired: replaced
    s.find('lid', a)
    s.insert([('rpl', r, 2)])
    s.insert([('rpl', r, 3)])
    s.target('rpl', 2, r, is_live=False)
    s.insert([('rpl', r, 3)])
    s.insert([('lpl', p, 3)])
    s.target('lpl', 3, p, consistent=False)
    s.insert([('lpl', p, 4)])                       # live, inconsistent: refused
    s.target('lpl', 3, p)
    s.insert([('lpl', p, 4)])                       # live, consistent: replaced
    s.target('lpl', 4, p, is_live=False, consistent=False)
    s.insert([('lpl', p, 5)])                       # not live: replaced without the check
    s.find('lpl', p)
    s.insert([('jnk', junk, 0)])
    s.target('jnk', 1, junk)
    s.insert([('jnk', junk, 1)])                    # retained junk: a repeat, refused
    s.insert([('lid', ident('lid', 9), 60)])        # beyond n
    s.end()


def scenario_dead_junk(rows):
    """SH-DES-ASTRA-26: no e traffic; one junk identity evicted and re-admitted."""
    s = Scenario(rows, 'dead-junk', b'y', 1, KFP)
    junk = ident('jnk', 7)
    for k in range(40):
        if k:
            s.untarget('jnk', k - 1)
            s.dangling(1)
        s.set_ranges(j=(k, k + 1))
        s.target('jnk', k, junk)
        s.insert([('jnk', junk, k)])
        s.find('jnk', junk)
        if k in (13, 29):
            s.compact()
    s.end()


def scenario_dead_bulk(rows):
    """Dead entries in leaves not rewritten accumulate in dangling_bound until compaction."""
    s = Scenario(rows, 'dead-bulk', b'y', 1, KFP)
    s.set_ranges(j=(0, 200))
    for k in range(200):
        s.target('jnk', k, ident('jnk', k))
    i = 0
    while i < 200:
        s.insert([('jnk', ident('jnk', k), k) for k in range(i, i + 20)])
        i += 20
    for k in range(100):
        s.untarget('jnk', k)
    s.set_ranges(j=(100, 201))
    s.dangling(100)
    s.target('jnk', 200, ident('jnk', 0))
    s.insert([('jnk', ident('jnk', 0), 200)])        # re-admitted after eviction
    s.find('jnk', ident('jnk', 5))                  # dead entry: absent, never read
    s.find('jnk', ident('jnk', 0))
    s.compact()
    s.find('jnk', ident('jnk', 150))
    s.end()


def scenario_collide(rows):
    """Test-only key function: 16- and 17-way collisions, mixed tags, depth-32 terminals."""
    s = Scenario(rows, 'collide', b'y', 2)
    s.set_ranges(e=(0, 1000), j=(0, 1000))
    same = bytes([0xa5]) * 16
    for n in range(17):
        s.keymap('lid', ident('lid', n), same)
        s.target('lid', n, ident('lid', n))
    for n in range(16):
        s.insert([('lid', ident('lid', n), n)])
    s.find('lid', ident('lid', 5))
    s.insert([('lid', ident('lid', 16), 16)])       # the 17th entry of one key: refused
    # 16 keys sharing 31 nibbles, 9 identities each: 144 entries, so the leaf splits
    # down a chain of 31 internal pages to depth-32 terminal leaves.
    deep = []
    for c in range(16):
        key = bytes([0x3c]) * 15 + bytes([0x70 | c])
        for m in range(9):
            n = 100 + 16 * c + m
            s.keymap('lid', ident('lid', n), key)
            s.target('lid', n, ident('lid', n))
            deep.append(('lid', ident('lid', n), n))
    for b in range(0, len(deep), 16):
        s.insert(deep[b:b + 16])
    s.find('lid', ident('lid', 100 + 16 * 3 + 4))
    key0 = bytes([0x3c]) * 15 + bytes([0x70])
    for m in range(9, 17):
        n = 400 + m
        s.keymap('rpl' if m == 15 else 'lid', ident('rpl' if m == 15 else 'lid', n), key0)
        s.target('rpl' if m == 15 else 'lid', n, ident('rpl' if m == 15 else 'lid', n))
    for m in range(9, 17):                          # 16 per key across tags, then refused
        d = 'rpl' if m == 15 else 'lid'
        s.insert([(d, ident(d, 400 + m), 400 + m)])
    s.find('rpl', ident('rpl', 415))
    s.compact()
    s.find('lid', ident('lid', 409))
    s.end()


def scenario_bulk(rows):
    s = Scenario(rows, 'bulk', b'y', 2, KFP)
    s.set_ranges(e=(10, 400), j=(5, 60))
    entries = []
    for n in range(10, 300):
        s.target('lid', n, ident('lid', n))
        entries.append((hmac_key(KFP, 'lid', ident('lid', n)), 3, n))
    for n in range(10, 200):
        s.target('rpl', n, ident('rpl', n))
        entries.append((hmac_key(KFP, 'rpl', ident('rpl', n)), 5, n))
    for n in range(5, 60):
        s.target('jnk', n, ident('jnk', n))
        entries.append((hmac_key(KFP, 'jnk', ident('jnk', n)), 6, n))
    first = entries[0]
    s.bulk([(first[0], 3, 3)] + entries[1:])        # below the live range
    s.bulk(entries + [first])                       # a duplicate entry
    s.bulk(entries + [(first[0], 1, 20)])           # an x tag
    s.bulk([(bytes(16), 3, n) for n in range(10, 27)])   # 17 entries of one key
    s.bulk([])
    s.bulk(entries)
    for d, n in (('lid', 10), ('lid', 299), ('rpl', 100), ('jnk', 59), ('lid', 300)):
        s.find(d, ident(d, n))
    for n in range(10, 150):
        s.untarget('lid', n)
        if n < 200:
            s.untarget('rpl', n)
    s.set_ranges(e=(150, 400))
    s.dangling(280)
    s.find('lid', ident('lid', 20))                 # evicted: absent with no read
    s.compact()
    s.find('lid', ident('lid', 150))
    s.find('rpl', ident('rpl', 160))
    s.end()


def scenario_corrupt(rows):
    s = Scenario(rows, 'corrupt', b'x', 0, KFP)
    s.set_ranges(h=(0, 300), q=(0, 1))
    entries = []
    for n in range(300):
        s.target('pid', n, ident('pid', n))
        entries.append((hmac_key(KFP, 'pid', ident('pid', n)), 1, n))
    s.bulk(entries)
    first = s.trie.load(s.head, s.ranges, s.head.root(), 0, bytes(16))
    victim = next(r for r in first[1] if r is not None)
    s.corrupt(0, victim[0] + 60, 0x01)              # inside the first leaf's ciphertext
    for n in range(0, 300, 23):
        s.find('pid', ident('pid', n))
    s.target('pid', 299, ident('pid', 299))
    blocked = next(n for n in range(300) if s.find('pid', ident('pid', n)) == 'corrupt')
    s.insert([('pid', ident('pid', blocked), 299)])
    s.compact()                                     # aborted: head unchanged, no G1
    s.corrupt(0, victim[0] + 60, 0x01)              # repaired
    s.corrupt(0, s.head.root_offset + 30, 0x80)     # inside the root frame
    s.find('pid', ident('pid', 1))
    s.end()


def scenario_empty_compact(rows):
    s = Scenario(rows, 'empty-compact', b'y', 1, KFP)
    s.set_ranges(j=(0, 5))
    for n in range(5):
        s.target('jnk', n, ident('jnk', n))
    s.insert([('jnk', ident('jnk', n), n) for n in range(5)])
    for n in range(5):
        s.untarget('jnk', n)
    s.set_ranges(j=(5, 5))
    s.dangling(5)
    s.compact()
    s.find('jnk', ident('jnk', 2))
    s.set_ranges(j=(5, 6))
    s.target('jnk', 5, ident('jnk', 9))
    s.insert([('jnk', ident('jnk', 9), 5)])
    s.find('jnk', ident('jnk', 9))
    s.file(1)
    s.end()


def scenario_receive(rows):
    """Processed receives: lid, lpl and rpl of one e frame in one batch."""
    s = Scenario(rows, 'receive', b'y', 2, KFP)
    s.set_ranges(e=(0, 1))
    lid0, lid1, pay, r0, r1 = ident('lid', 0), ident('lid', 1), ident('lpl', 0), ident('rpl', 0), ident('rpl', 1)
    s.target('lid', 0, lid0)
    s.target('lpl', 0, pay)
    s.target('rpl', 0, r0)
    s.insert([('lid', lid0, 0), ('lpl', pay, 0), ('rpl', r0, 0)])
    s.set_ranges(e=(0, 2))
    s.target('lid', 1, lid1)
    s.target('lpl', 1, pay)
    s.target('rpl', 1, r1)
    s.insert([('lid', lid1, 1), ('lpl', pay, 1), ('rpl', r1, 1)])
    s.find('lpl', pay)
    s.find('lid', lid0)
    s.end()


def static_rows():
    rows = ['context\t%s\n' % ' '.join(v.hex() for v in CONTEXT)]
    for domain, tag in TAGS.items():
        rows.append('tag\t%s %02x\n' % (domain, tag))
    for domain in TAGS:
        identity = ident(domain, 1, b'key')
        rows.append('key\t%s %s %s %s\n' % (domain, KFP.hex(), identity.hex(), hmac_key(KFP, domain, identity).hex()))
    samples = [(bytes(range(16)), 1, 0), (bytes([0xff]) * 16, 6, LIMIT - 1), (bytes([0x80]) + bytes(15), 4, 0x0102030405)]
    for key, tag, index in samples:
        rows.append('entry\t%s %d %d %s\n' % (key.hex(), tag, index, entry_bytes((key, tag, index)).hex()))
    key = bytes([0x12, 0x34]) + bytes(13) + bytes([0xef])
    for depth in (0, 1, 2, 3, 31):
        rows.append('nibble\t%s %d %d\n' % (key.hex(), depth, nibble(key, depth)))
    for view, kind, generation in ((0, b'x', 0), (1, b'y', 7), (2, b'y', 0xfffffffe)):
        rows.append('header\t%d %s %d %s\n' % (view, kind.decode(), generation, header(view, kind, generation).hex()))
    heads = [Head(), Head(3, 5000, 4000, 161, 12, 4200, 748, bytes([9]) * 32),
             Head(0, 120 + 48, 168, 0, 0, 120, 44, bytes([1]) * 32)]
    for h in heads:
        values = ' '.join(str(getattr(h, f)) for f in Head.FIELDS[:-1])
        rows.append('head\t%s %s %s %d\n' % (values, h.root_digest.hex(), h.encode().hex(), int(needs_compaction(h))))
    rows += page_rows()
    return rows


def page_rows():
    rows = []
    entries = sorted([(bytes([0x50 + i]) + bytes(15), 3 + i % 3, 1000 + i) for i in range(3)])
    plains = [('leaf', 0, leaf_plain(0, entries)), ('leaf', 0, leaf_plain(0, [])),
              ('leaf', 32, leaf_plain(32, [(bytes([7]) * 16, 3, 1), (bytes([7]) * 16, 5, 2)]))]
    children = [None] * 16
    children[0] = (120, 3116, bytes([1]) * 32)
    children[9] = (3240, 44, bytes([2]) * 32)
    children[15] = (2 ** 40, 748, bytes([3]) * 32)
    plains.append(('internal', 5, internal_plain(5, children)))
    for kind_name, depth, plain in plains:
        rows.append('page\t%s %d %s\n' % (kind_name, depth, plain.hex()))
    kidx = hashlib.sha384(b'kidx static').digest()[:32]
    for view, kind, generation, offset, (_, _, plain) in ((2, b'y', 0, 120, plains[0]), (0, b'x', 4, 9000, plains[3])):
        nonce = bytes(range(24))
        frame = seal(kidx, header(view, kind, generation), offset, nonce, plain)
        rows.append('frame\t%s %d %d %d %s %s %s %s %s\n' % (
            kind.decode(), view, generation, offset, kidx.hex(), nonce.hex(), plain.hex(), frame.hex(),
            digest(kind, view, generation, offset, frame).hex()))
    return rows


def scenario_index_limit(rows):
    """IMPLB-ASTRA-03: with a live range wide enough to expose truncation, index 2^56 - 1 is
    stored and found; 2^56 is refused before any write, by bulk load and by insert."""
    s = Scenario(rows, 'index-limit', b'y', 2, KFP)
    s.set_ranges(j=(0, LIMIT + 1))
    top, over = LIMIT - 1, LIMIT
    junk = ident('jnk', 11)
    key = hmac_key(KFP, 'jnk', junk)
    s.target('jnk', top, junk)
    s.target('jnk', over, junk)
    s.bulk([(key, 6, over)])                        # does not fit u56: invalid, no files
    s.bulk([(key, 6, top)])
    s.find('jnk', junk)
    s.insert([('jnk', ident('jnk', 12), over)])     # the insert path refuses it too
    s.end()


def scenario_ranges(rows):
    """Round 3: malformed live ranges (first > n, or a permanent log h or q starting above 0)
    are refused before anything is read or written; head and files stay unchanged."""
    s = Scenario(rows, 'ranges', b'y', 1, KFP)
    junk = [ident('jnk', 20 + i) for i in range(4)]
    key = hmac_key(KFP, 'jnk', junk[0])
    s.set_ranges(h=(1, 4), j=(0, 8))
    s.bulk([(key, 6, 0)])                           # h starts above 0: invalid, no files
    s.set_ranges(h=(0, 0))
    for i, identity in enumerate(junk):
        s.target('jnk', i, identity)
    s.insert([('jnk', junk[i], i) for i in range(3)])
    s.set_ranges(j=(5, 3))                          # first > n
    s.insert([('jnk', junk[3], 3)])
    s.find('jnk', junk[0])
    s.compact()
    s.set_ranges(j=(0, 8), q=(2, 4))                # q starts above 0
    s.insert([('jnk', junk[3], 3)])
    s.find('jnk', junk[0])
    s.compact()
    s.set_ranges(q=(0, 0))
    s.find('jnk', junk[0])
    s.end()


def view_rows():
    """Round 3 (IMPLB-ASTRA-05): which views a file context may hold, and header byte 114."""
    rows = []
    for view in (0, 1, 2, 3, 255):
        try:
            Trie(b'y', view, bytes(32), None)
            outcome = 'ok %02x' % header(view, b'y', 0)[114]
        except Invalid:
            outcome = 'invalid'
        rows.append('view\t%d %s\n' % (view, outcome))
    return rows


SCENARIOS = (scenario_x_basic, scenario_y_split, scenario_replace, scenario_dead_junk, scenario_dead_bulk,
             scenario_collide, scenario_bulk, scenario_corrupt, scenario_empty_compact, scenario_receive, scenario_index_limit,
             scenario_ranges)


def vectors():
    rows = static_rows()
    for scenario in SCENARIOS:
        scenario(rows)
    return ''.join(rows + view_rows()).encode()


if __name__ == '__main__':
    value = vectors()
    sums = (hashlib.sha384(value).hexdigest() + '  store-trie-v1.tsv\n').encode()
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if DEST.read_bytes() == value and SUMS.read_bytes() == sums else 1)
    if sys.argv[1:]:
        raise SystemExit('usage: store_trie.py [--check]')
    DEST.write_bytes(value)
    SUMS.write_bytes(sums)
