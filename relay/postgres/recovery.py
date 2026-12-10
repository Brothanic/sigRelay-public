"""Offline removal of verified zero-only crash-create remnants; never erase data.

The caller must stop PostgreSQL after taking the catalog snapshot, and must not
allow another start or filesystem writer during verification/removal.
"""
from pathlib import Path
import re
import stat
import struct

NAME = re.compile(r'^[0-9]+(_(fsm|vm|init))?(\.[0-9]+)?$')


def empty_btree_meta(page):
    # PostgreSQL 18.6 nbtree.h / bufpage.h, native endian, BLCKSZ=8192.
    # A newly built empty btree has ONLY its metapage: no root/data pages.
    # Match every byte, including padding and unused space. Only LSN/checksum
    # vary; neither field holds tuple data. Unknown formats remain alarms.
    if len(page) != 8192:
        return False
    expected = bytearray(8192)
    expected[:10] = page[:10]
    struct.pack_into('=HHHHHI', expected, 10, 0, 72, 8176, 8176, 8196, 0)
    struct.pack_into('=II', expected, 24, 0x053162, 4)
    struct.pack_into('=d', expected, 56, -1.0)
    expected[64] = page[64] if page[64] in (0, 1) else 255
    struct.pack_into('=H', expected, 8188, 8)  # BTP_META, no sibling/root flags
    return page[64] in (0, 1) and page == expected


def identity(value):
    # Reading may update atime. It cannot change identity, size, mtime or ctime.
    return (value.st_dev, value.st_ino, value.st_mode, value.st_nlink,
            value.st_size, value.st_mtime_ns, value.st_ctime_ns)


def remove_empty(data, candidates):
    data = Path(data).resolve()
    if (data / 'postmaster.pid').exists():
        raise RuntimeError('orphan recovery requires a stopped cluster')
    paths = []
    for relative in candidates:
        parts = Path(relative).parts
        if not ((len(parts) == 3 and parts[0] == 'base' and parts[1].isdigit()) or
                (len(parts) == 2 and parts[0] == 'global')) or not NAME.fullmatch(parts[-1]):
            raise RuntimeError('invalid orphan path')
        path = data / relative
        if any(parent.is_symlink() for parent in (path, path.parent, path.parent.parent)):
            raise RuntimeError('orphan symlink refused')
        before = path.stat()
        if not stat.S_ISREG(before.st_mode) or before.st_nlink != 1:
            raise RuntimeError('orphan is not an owned regular file')
        with path.open('rb') as stream:
            first = stream.read(8192)
            if empty_btree_meta(first):
                if stream.read(1):
                    raise RuntimeError('orphan index contains additional pages')
            else:
                chunk = first
                while chunk:
                    if any(chunk):
                        raise RuntimeError('data-bearing or unknown orphan requires investigation')
                    chunk = stream.read(1048576)
        if identity(path.stat()) != identity(before):
            raise RuntimeError('orphan changed during verification')
        paths.append((path, before))
    # Verify the ENTIRE set before removing any member. No data-bearing group
    # is partially erased. A crash during unlink leaves only verified zeros.
    for path, before in paths:
        if identity(path.stat()) != identity(before):
            raise RuntimeError('orphan changed before removal')
    for path, _ in paths:
        path.unlink()
    return len(paths)
