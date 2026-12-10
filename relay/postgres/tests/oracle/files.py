"""File predicates and special-file parsers for the inert C7 oracle."""
import re
import struct
from pathlib import PurePosixPath

RELATION = re.compile(r'([1-9][0-9]*)(?:_(fsm|vm|init))?(?:\.([1-9][0-9]*))?\Z')
CONTROL_EXCLUDED = ('times', 'LSNs', 'CRC', 'fields outside the six checkpoint counters')


def classify_file(path, inventory, states):
    """Inventory maps base relation paths (including mapped catalogs) to
    ('catalog', None), ('slot', slot_number), or ('relay', None).
    Unknown relation files are errors, including in template databases.
    """
    p = PurePosixPath(path)
    if p.is_absolute() or '..' in p.parts:
        raise ValueError('unsafe relative path')
    parent = str(p.parent)
    if not (parent == 'global' or re.fullmatch(r'base/[1-9][0-9]*', parent)):
        if 'pgsql_tmp' in p.parts:
            return 'temp'
        return 'outside'
    if p.name in ('pg_filenode.map', 'pg_internal.init') or path == 'global/pg_control':
        return p.name
    if p.name.startswith('pgsql_tmp'):
        return 'temp'
    if p.name == 'PG_VERSION':
        return 'outside'
    m = RELATION.fullmatch(p.name)
    if not m:
        raise ValueError('unknown database file')
    kind, slot = inventory.get(parent + '/' + m[1], ('unknown', None))
    if kind == 'slot':
        state = states.get(slot)
        if state not in ('FREE', 'ACTIVE', 'RETIRING'):
            raise ValueError('missing slot state')
        return 'free_slot' if state == 'FREE' else 'outside'
    if kind == 'relay':
        return 'outside'
    if kind != 'catalog':
        raise ValueError('unmapped relation')
    return 'catalog'


def file_sets(a, b, inventory_a, inventory_b, states):
    def selected(paths, inventory):
        out = {}
        for path in paths:
            kind = classify_file(path, inventory, states)
            if kind == 'temp':
                raise ValueError('pgsql_tmp must be empty')
            if kind != 'outside':
                out[path] = kind
        return out
    left, right = selected(a, inventory_a), selected(b, inventory_b)
    return inventory_a == inventory_b and left == right


def control(data):
    """PG18 ControlFileData / CheckPoint on little-endian LP64.

    Field offsets verified by abi.c. FullTransactionId retains its epoch.
    CRC is explicitly excluded by the design, not silently masked as a page.
    """
    if len(data) != 8192 or struct.unpack_from('<I', data, 8)[0] != 1800:
        raise ValueError('pg_control version/size')
    checkpoint = 40
    return {name: struct.unpack_from(fmt, data, checkpoint + off)[0]
            for name, fmt, off in (('nextXid', '<Q', 24), ('nextOid', '<I', 32),
                                  ('nextMulti', '<I', 36), ('nextMultiOffset', '<I', 40),
                                  ('oldestXid', '<I', 44), ('oldestMulti', '<I', 52))}


def compare_control(a, b, gap=None):
    left, right = control(a), control(b)
    if gap is not None:
        if gap < 0:
            raise ValueError('gap budget')
        # B's ongoing traffic may advance within the current gap only.
        if not 0 <= right['nextXid'] - left['nextXid'] <= gap:
            return False
        left.pop('nextXid')
        right.pop('nextXid')
    return left == right


def relmapper(data):
    """Parse PG18 RelMapFile (64 entries) while retaining whole-file equality."""
    if len(data) != 524:
        raise ValueError('relmapper size')
    magic, count = struct.unpack_from('<II', data)
    if magic != 0x592717 or count > 64:
        raise ValueError('relmapper header')
    from wal import crc32c
    if crc32c(data[:520]) != struct.unpack_from('<I', data, 520)[0]:
        raise ValueError('relmapper CRC')
    entries = [struct.unpack_from('<II', data, 8 + n * 8) for n in range(count)]
    if any(not oid or not node for oid, node in entries) or len(dict(entries)) != count:
        raise ValueError('relmapper entries')
    return dict(entries)


def parse_init(data, abi, catalog_oids, canaries=()):
    """Parse relcache.c write_item framing (Size=uint64, LP64).

    abi requires qualified RelationData/attribute sizes. Catalog-derived items
    compare as bytes, keyed by OID (writer hash order is unspecified). Excluded
    RelationData is scanned for every physical canary. No guessed sizes.
    """
    if len(data) < 4 or struct.unpack_from('<I', data)[0] != 0x573266:
        raise ValueError('init magic')
    if not canaries or any(not marker for marker in canaries):
        raise ValueError('excluded-byte canary control required')
    if set(abi) != {'relation_size', 'attribute_size'} or min(abi.values()) <= 0:
        raise ValueError('init ABI')
    cursor, result = 4, {}

    def item(expected=None):
        nonlocal cursor
        if cursor + 8 > len(data):
            raise ValueError('truncated item length')
        length, = struct.unpack_from('<Q', data, cursor)
        cursor += 8
        if cursor + length > len(data) or (expected is not None and length != expected):
            raise ValueError('init item size')
        blob = data[cursor:cursor + length]
        cursor += length
        return blob

    while cursor < len(data):
        excluded = item(abi['relation_size'])
        if any(marker in excluded for marker in canaries):
            raise ValueError('canary in excluded RelationData')
        form = item(144)
        oid, = struct.unpack_from('<I', form)
        if oid not in catalog_oids or oid in result:
            raise ValueError('non-catalog/duplicate init relation')
        natts, = struct.unpack_from('<h', form, 120)
        if not 0 <= natts <= 1600:
            raise ValueError('init attribute count')
        values = [form] + [item(abi['attribute_size']) for _ in range(natts)]
        values.append(item())  # rd_options
        if form[119:120] == b'i':
            # pg_index HeapTuple + data: write_item(rd_indextuple, HEAPTUPLESIZE + t_len). The HeapTupleData header's
            # t_data (bytes 16-23, LP64) is a process pointer: excluded and canary-scanned like RelationData
            # (META042 C5b binding finding: it differs between any two backends that write the file).
            tup = item()
            if len(tup) < 24:
                raise ValueError('init index tuple')
            if any(marker in tup[16:24] for marker in canaries):
                raise ValueError('canary in excluded index tuple pointer')
            values.append(tup[:16] + tup[24:])
            values.extend((item(natts * 4), item(natts * 4), item(),
                           item(natts * 4), item(natts * 2)))
            values.extend(item() for _ in range(natts))
        elif form[119:120] != b'r':
            raise ValueError('unexpected init relkind')
        result[oid] = tuple(values)
    return result
