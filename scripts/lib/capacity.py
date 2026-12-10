"""Host capacity policy: item watchdog allowance and bounded Full scheduling."""

import os
import re
from decimal import Decimal

ENV = "SIGRELAY_CAPACITY_SCALE"


def scale():
    """Plain decimal 1–3, default 1. Reject whitespace, signs and exponents."""
    value = os.environ.get(ENV, "1")
    if not re.fullmatch(r"[1-3](?:\.[0-9]+)?", value) or Decimal(value) > 3:
        raise ValueError(ENV + " must be a plain decimal from 1 to 3")
    return Decimal(value)


def timeout(seconds):
    """Scale an item/obligation watchdog, never product or in-test timeouts."""
    return seconds * float(scale())


def cpus():
    """Use the process affinity on Linux; missing CPU information means one."""
    try:
        return max(1, len(os.sched_getaffinity(0)))
    except (AttributeError, OSError):
        return max(1, os.cpu_count() or 1)


def test_threads(limit, concurrency=None):
    """Derive the cap from this process, or the recorded producer environment."""
    if concurrency is None:
        available, setting = cpus(), os.environ.get('RUST_TEST_THREADS')
    else:
        available = concurrency.get('available_cpus', concurrency.get('cpu_count'))
        setting = concurrency.get('RUST_TEST_THREADS')
    if type(available) is not int or available <= 0:
        raise ValueError('available CPU count must be positive')
    inherited = int(setting) if setting is not None else available
    if inherited <= 0:
        raise ValueError('RUST_TEST_THREADS must be positive')
    return min(limit, available, inherited)


def full_overlap():
    return scale() == 1 and cpus() >= 8


def require_unscaled():
    if scale() != 1:
        raise ValueError("merges require " + ENV + "=1")


def unscaled_record(record, *, explicit=False):
    """Legacy records default to 1; new records also retain the exact decimal."""
    scale = record.get("capacity_scale", None if explicit else 1)
    decimal = record.get("capacity_scale_decimal", None if explicit else "1")
    return (type(scale) in (int, float) and scale == 1 and isinstance(decimal, str)
            and bool(re.fullmatch(r"1(?:\.0+)?", decimal)))
