"""Crash exception prefilter and image provenance; never counted as equality."""
from dataclasses import dataclass
from pages import BLOCK, Page, masked


@dataclass(frozen=True)
class CrashState:
    """One run value shared by comparison and verdict; bounds are (A, B).
    Missing per-twin checkpoint REDO bounds make crash evidence unusable.
    C5b must fail a one-twin crash explicitly before comparison: this value
    cannot encode that state, and both_crashed=False also means a healthy run.
    """
    both_crashed: bool = False
    wal_complete: bool = False
    redo_lsn: tuple = (None, None)

    @property
    def ready(self):
        return (self.both_crashed and self.wal_complete and len(self.redo_lsn) == 2
                and all(isinstance(lsn, int) and lsn >= 0 for lsn in self.redo_lsn))

    def redo(self, twin):
        return self.redo_lsn[0 if twin == 'a' else 1]


@dataclass(frozen=True)
class Image:
    twin: str
    relation: str
    fork: str
    block: int
    lsn: int
    apply: bool
    hole_offset: int
    hole_length: int


def decode_image(twin, relation, fork, block, lsn, header):
    """Decode XLogRecordBlockImageHeader's uncompressed 5-byte header.

    PostgreSQL 18 xlogrecord.h: uint16 length, uint16 hole_offset,
    uint8 bimg_info. Compression hole_length comes from the following uint16;
    without compression it is BLCKSZ minus image length. Input is an image
    header, not arbitrary pg_waldump text (which omits required information).
    """
    import struct
    if len(header) < 5:
        raise ValueError('short image header')
    length, offset, info = struct.unpack_from('<HHB', header)
    if info & ~31:
        raise ValueError('unknown image flags')
    compressed = info & 28
    if compressed and compressed not in (4, 8, 16):
        raise ValueError('multiple compression methods')
    has_hole = bool(info & 1)
    if compressed and has_hole:
        if len(header) != 7:
            raise ValueError('missing compressed hole length')
        hole, = struct.unpack_from('<H', header, 5)
    else:
        if len(header) != 5:
            raise ValueError('extra image header bytes')
        hole = BLOCK - length if has_hole else 0
    if (not 0 < length <= BLOCK or offset + hole > BLOCK
            or (not has_hole and offset) or (has_hole and (not hole or not offset or length == BLOCK))
            or (compressed and length == BLOCK) or (not compressed and not has_hole and length != BLOCK)):
        raise ValueError('invalid image hole')
    return Image(twin, relation, fork, block, lsn, bool(info & 2), offset, hole)


def classify(a, b, key, crash, catalog, images, ranges, *, page_type=None):
    """key=(relation,fork,block); ranges=(twin,start,end,maintenance_name).

    crash.wal_complete must attest the retained pre-restart WAL decoded from REDO
    through end. No provenance => refusal. Per differing byte, the zero side
    must have an applicable image with an omitted hole. Later compaction can
    move the free space; differences need not remain in the original hole.
    """
    if not crash.ready or not catalog or key[1] != 'main' or page_type not in ('heap', 'btree'):
        return None
    pa, pb = Page(a, heap=page_type == 'heap'), Page(b, heap=page_type == 'heap')
    if (pa.lower, pa.special) != (pb.lower, pb.special):
        return None
    ma, mb = masked(a), masked(b)
    diff = [i for i in range(BLOCK) if ma[i] != mb[i]]
    if not diff or any(not pa.free(i) or not pb.free(i) for i in diff):
        return None
    required = set()
    for i in diff:
        if ma[i] and mb[i]:
            return None
        required.add('a' if ma[i] == 0 else 'b')
    evidence = []
    for twin in sorted(required):
        matches = []
        for image in images:
            if (image.twin, image.relation, image.fork, image.block) != (twin, *key):
                continue
            if image.lsn < crash.redo(twin):
                continue
            if not image.apply or image.hole_length <= 0 or image.hole_offset < 0 or image.hole_offset + image.hole_length > BLOCK:
                continue
            names = [name for side, start, end, name in ranges if side == twin and start <= image.lsn < end]
            if len(names) == 1:
                matches.append((image, names[0]))
        if not matches:
            return None
        evidence.extend(matches)
    return {'page': key, 'images': evidence, 'differing_bytes': len(diff)}
