"""PG18 assembled WAL-record decoder, including CRC and image flags.

The integration binding obtains complete records from retained WAL with the
pinned XLogReader/pg_waldump framing. Textual pg_waldump alone is insufficient:
feed original assembled record bytes. No WAL is opened by this module.
"""
import struct
from crash import decode_image


def crc32c(data):
    crc = 0xffffffff
    for value in data:
        crc ^= value
        for _ in range(8):
            crc = (crc >> 1) ^ (0x82f63b78 if crc & 1 else 0)
    return crc ^ 0xffffffff


def relation_path(locator):
    tablespace, database, node = locator
    if not node:
        raise ValueError('zero relfilenode')
    if tablespace == 1664 and database == 0:
        return 'global/' + str(node)
    if tablespace == 1663 and database:
        return 'base/' + str(database) + '/' + str(node)
    raise ValueError('unqualified tablespace')


def decode_record(record, twin, lsn, resolve=relation_path):
    """Decode block refs of one assembled XLogRecord (xlogrecord.h).

    Rejects truncation, CRC errors, out-of-order refs, inconsistent payload
    lengths and unsupported forks/locators. Includes non-applicable and no-hole
    images in the result so classification, rather than parsing, rejects them.
    LSN/continuation/page-header correctness is the framing reader's duty.
    """
    if len(record) < 24 or struct.unpack_from('<I', record)[0] != len(record):
        raise ValueError('WAL record length')
    if crc32c(record[24:] + record[:20]) != struct.unpack_from('<I', record, 20)[0]:
        raise ValueError('WAL record CRC')
    cursor, payload, last_id, locator = 24, 0, -1, None
    result = []

    def take(length):
        nonlocal cursor
        if cursor + length > len(record):
            raise ValueError('short WAL header')
        data = record[cursor:cursor + length]
        cursor += length
        return data

    while len(record) - cursor > payload:
        block_id = take(1)[0]
        if block_id in (255, 254):
            payload += struct.unpack('<B' if block_id == 255 else '<I', take(1 if block_id == 255 else 4))[0]
            break
        if block_id in (253, 252):
            take(2 if block_id == 253 else 4)
            continue
        if block_id > 32 or block_id <= last_id:
            raise ValueError('WAL block ID')
        last_id = block_id
        flags, data_length = struct.unpack('<BH', take(3))
        fork = flags & 15
        if fork > 3 or bool(flags & 32) != bool(data_length):
            raise ValueError('WAL fork/data flags')
        payload += data_length
        image_header = None
        if flags & 16:
            image_header = take(5)
            length, _, info = struct.unpack('<HHB', image_header)
            if info & 1 and info & 28:
                image_header += take(2)
            payload += length
        if not flags & 128:
            locator = struct.unpack('<III', take(12))
        if locator is None:
            raise ValueError('WAL SAME_REL without relation')
        block, = struct.unpack('<I', take(4))
        if image_header is not None:
            result.append(decode_image(twin, resolve(locator), ('main', 'fsm', 'vm', 'init')[fork],
                                       block, lsn, image_header))
    if len(record) - cursor != payload:
        raise ValueError('WAL payload length')
    return result
