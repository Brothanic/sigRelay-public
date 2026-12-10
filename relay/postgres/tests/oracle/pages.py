"""Strict PostgreSQL 18, little-endian, 8 KiB heap-page decoder.

Only synthetic fixtures are exercised in C7a. Malformed input fails closed.
"""
import struct
from dataclasses import dataclass

BLOCK = 8192
UNUSED, NORMAL, REDIRECT, DEAD = range(4)


@dataclass(frozen=True)
class Item:
    number: int
    offset: int
    flags: int
    length: int


class Page:
    def __init__(self, data, *, heap=True):
        if len(data) != BLOCK:
            raise ValueError('page size')
        self.data = bytes(data)
        hi, lo, self.checksum, self.flags, self.lower, self.upper, self.special, version, self.prune = struct.unpack_from('<IIHHHHHHI', data)
        self.lsn = (hi << 32) | lo
        self.version = version
        self.raw_lp = tuple(struct.unpack_from('<I', data, off)[0] for off in range(24, self.lower, 4)) if 24 <= self.lower <= BLOCK else ()
        if version != BLOCK | 4 or not 24 <= self.lower <= self.upper <= self.special <= BLOCK or (self.lower - 24) % 4:
            raise ValueError('page header')
        self.items = []
        occupied = set()
        for n in range((self.lower - 24) // 4):
            value, = struct.unpack_from('<I', data, 24 + n * 4)
            off, flags, length = value & 32767, (value >> 15) & 3, value >> 17
            item = Item(n + 1, off, flags, length)
            if flags == NORMAL:
                if length < (23 if heap else 1) or off % 8 or off < self.upper or off + length > self.special:
                    raise ValueError('tuple extent')
                extent = set(range(off, off + length))
                if occupied & extent:
                    raise ValueError('overlapping tuples')
                occupied |= extent
            elif length:
                raise ValueError('non-normal item length')
            self.items.append(item)
        for item in self.items:
            if item.flags == REDIRECT and not 1 <= item.offset <= len(self.items):
                raise ValueError('redirect target')
        self.occupied = occupied

    def tuple(self, item):
        if item.flags != NORMAL:
            raise ValueError('not a tuple')
        xmin, xmax, cid, hi, lo, pos, mask2, mask, hoff = struct.unpack_from('<IIIHHHHHB', self.data, item.offset)
        if hoff < 23 or hoff % 8 or hoff > item.length:
            raise ValueError('tuple header')
        return {'xmin': xmin, 'xmax': xmax, 'ctid': ((hi << 16) | lo, pos),
                'mask2': mask2, 'mask': mask, 'hoff': hoff,
                # HEAP_XMIN_FROZEN is XMIN_COMMITTED | XMIN_INVALID (0x0300): frozen, valid. Only XMIN_INVALID alone
                # marks an aborted inserter (META042 C5b binding finding on the frozen bootstrap slot rows).
                'live': (mask & 0x0300) != 0x0200 and (xmax == 0 or bool(mask & 0x0800))}

    def free(self, offset):
        return self.lower <= offset < self.special and offset not in self.occupied

    @property
    def insertable(self):
        return max(0, self.upper - self.lower - 4)


def masked(data):
    if len(data) != BLOCK:
        raise ValueError('page size')
    # All storage pages, including zero/new and non-heap forks.
    return bytearray(b'\0' * 10 + data[10:])


FIELDS = {'relpages': (96, 4), 'reltuples': (100, 4), 'relallvisible': (104, 4),
          'relallfrozen': (108, 4), 'relfrozenxid': (136, 4)}


def mask_live(data, live_heap_oids, fields=FIELDS):
    """pg_class main fork ONLY; caller supplies ACTIVE/RETIRING heap OIDs.

    Fixed offsets are PostgreSQL 18.6 FormData_pg_class (verified by abi.c).
    Nulls are allowed only beyond the fixed 31-attribute prefix.
    """
    if fields != FIELDS:
        raise ValueError('unqualified pg_class layout')
    page, result = Page(data), masked(data)
    for item in page.items:
        if item.flags != NORMAL:
            continue
        head = page.tuple(item)
        start = item.offset + head['hoff']
        if head['mask'] & 1:
            natts = head['mask2'] & 0x07ff
            if natts < 31 or head['hoff'] < ((23 + (natts + 7) // 8 + 7) & ~7):
                raise ValueError('short null bitmap')
            if any(not (data[item.offset + 23 + n // 8] & (1 << (n % 8))) for n in range(31)):
                raise ValueError('null fixed pg_class attribute')
        if start + 4 > item.offset + item.length:
            raise ValueError('missing oid')
        oid, = struct.unpack_from('<I', data, start)
        if oid not in live_heap_oids or not head['live']:
            continue
        if head['mask2'] & 0xc000 or data[start + 119:start + 120] != b'r':
            raise ValueError('unqualified live heap row')
        for offset, length in fields.values():
            if start + offset + length > item.offset + item.length:
                raise ValueError('short pg_class row')
            result[start + offset:start + offset + length] = b'\0' * length
    return result


def check_l(images, slot_oids, system_oids, min_later_aligned, facts=None):
    from lcheck import check_l as check
    return check(images, slot_oids, system_oids, min_later_aligned, facts)


def lsn_diagnostic(images, round_start_lsn):
    """Report old page LSNs only; never changes the oracle verdict.
    Caller labels the relation/fork and supplies the previous round boundary.
    """
    old = []
    for block, data in enumerate(images):
        if len(data) != BLOCK:
            raise ValueError('page size')
        hi, lo = struct.unpack_from('<II', data)
        lsn = (hi << 32) | lo
        if lsn < round_start_lsn:
            old.append({'block': block, 'lsn': lsn, 'distance': round_start_lsn - lsn})
    return old
