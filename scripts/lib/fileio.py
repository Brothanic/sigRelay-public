"""Bounded regular-file reads relative to pinned directories."""

from contextlib import contextmanager
import errno
import os
import stat


class NotRegular(OSError):
    pass


class TooLarge(OSError):
    pass


def _parts(path):
    parts = os.fspath(path).split("/")
    if any(part in ("", ".", "..") for part in parts):
        raise ValueError("file path must use normalized relative components")
    return parts


@contextmanager
def directory(root, path=None):
    """Pin each component using openat. Root is an absolute path or a directory fd."""
    if isinstance(root, int):
        fd = os.dup(root)
    else:
        root = os.fspath(root)
        if not root.startswith("/"):
            raise ValueError("directory root must be absolute")
        fd = os.open("/", os.O_RDONLY | os.O_DIRECTORY)
    try:
        parts = [] if isinstance(root, int) or root == "/" else _parts(root[1:])
        if path is not None:
            parts.extend(_parts(path))
        for part in parts:
            child = os.open(part, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
            os.close(fd)
            fd = child
        yield fd
    finally:
        os.close(fd)


def read(root, rel, limit, *, prefix=False):
    """Read from one validated descriptor. Nonblocking open keeps FIFOs from hanging."""
    parts = _parts(rel)
    with directory(root, "/".join(parts[:-1]) or None) as parent:
        try:
            fd = os.open(parts[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=parent)
        except OSError as err:
            if err.errno in (errno.ELOOP, errno.ENXIO):
                raise NotRegular("input is not a regular file") from err
            raise
        with os.fdopen(fd, "rb") as handle:
            info = os.fstat(handle.fileno())
            if not stat.S_ISREG(info.st_mode):
                raise NotRegular("input is not a regular file")
            if prefix:
                return handle.read(limit)
            if info.st_size > limit:
                raise TooLarge("input exceeds its byte limit")
            data = handle.read(limit + 1)
            if len(data) > limit:
                raise TooLarge("input exceeds its byte limit")
            return data
